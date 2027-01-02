// AURA: ported from Darner (TrustNo1, git.gtahub.st/TrustNo1/Darner, GPL-3.0-or-later),
// adapted to the AURA engine (vodka base) and its software ray tracing (`LARP_SOFT_RT`).
//! The draws' and dispatches' share of the stand-ins for traced light (Darner's F1 Lighting
//! rows, `crate::ambient` and `crate::mirror`): which title program a dispatch or draw is,
//! the views of its tables the stand-in's passes read and write, and the reflections' miss
//! program left out when the title's rays find nothing.
//!
//! As Darner's `draw.rs` has them, with what this base does otherwise:
//! - the views are found by the program's tables only (`t.used`): a pass of ours reads only
//!   what the title's program just used, so every texture is in a layout the title's own
//!   barriers made for that use (`crate::barriers`: the layer changes no title texture's
//!   layout). Darner's last look for the picture's depth, at places of the frame's table the
//!   miss program does not read, is not taken: nothing says that texture is readable there;
//! - a mirror's light is added only where the list's own record says the lit image is a
//!   render target and the colour readable by shaders, or where it cannot tell
//!   (`HostList::layout_now` knows textures of one subresource).

use std::sync::atomic::{AtomicU64, Ordering};

use larp_shader::{ResourceType, RootType};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D12::*;

use super::{Root, State};
use crate::ambient::{
    AIR, ALPHA, CAMERAS, DEPTH, LIGHT, LIGHT_FURTHER, MISS_CAMERAS, MISS_DEPTH, MISS_LIGHT, MISS_RAYS, MissNote, RADIANCE, Role, Views,
};
use crate::descriptor::View;
use crate::host::HostList;
use crate::object::This;
use crate::pipeline::host::HostPipeline;

macro_rules! once {
    ($($arg:tt)*) => {{
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| tracing::info!($($arg)*));
    }};
}

/// Whether the reflections' miss program for opaque surfaces is left out: `keep` is
/// `LARP_RAYMISS_KEEP` (`1` runs it always, `0` never); unset, it is left out while the
/// title's rays find nothing, unless the reflection stand-in follows it (`estimated`).
fn miss_left_out(keep: Option<bool>, rays_found: bool, estimated: impl FnOnce() -> bool) -> bool {
    match keep {
        Some(keep) => !keep,
        None => !rays_found && !estimated(),
    }
}

/// Whether the programs that shade ray hits are left out ([`State::ray_hits_left_out`]).
fn hits_left_out(keep: bool, rays_found: bool) -> bool {
    !keep && !rays_found
}

/// `LARP_MIRROR_RESTORE=0` (on by default): after the mirror light only the compute state is
/// set again, as Fireball 0.9.5 did.
fn mirror_restore_asked() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_MIRROR_RESTORE").is_ok_and(|v| v.trim() == "0"))
}

/// The picture's depth for reflection rays with an image of size `rays`; `find` gives the first
/// depth whose size fits. Twice that size each way (a pixel off for odd sizes) where the rays
/// are traced on half the grid; the same where on all of it (Ultra, or the option
/// `full_reflections`). Twice first: beside half the grid a depth of the rays' own size may be
/// bound too, and is not the picture's.
fn depth_for_rays<T>(rays: [u64; 2], find: impl Fn(&dyn Fn([u64; 2]) -> bool) -> Option<T>) -> Option<T> {
    find(&|depth| depth.iter().zip(rays).all(|(&d, r)| d.abs_diff(r * 2) <= 1)).or_else(|| find(&|depth| depth == rays))
}

/// `LARP_RAYMISS_ESTIMATED=1` (off by default): the miss program runs with ray tracing off
/// too, while the reflection stand-in follows it.
fn miss_estimated_asked() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_RAYMISS_ESTIMATED").is_ok_and(|v| v.trim() == "1"))
}

/// Mirror lights recorded and held back because a texture was in another layout.
static MIRROR_HELD: AtomicU64 = AtomicU64::new(0);

/// Whether a pass of ours may use title texture `resource` in `list` now in a way the
/// layouts `ok` hold: the list's record of its layout says so, or it has no record of it
/// (a texture of several subresources; as Darner, the title's order is trusted).
fn layout_holds(list: &HostList, resource: usize, ok: &[D3D12_BARRIER_LAYOUT]) -> bool {
    let Some(copy) = crate::resource::host_copy(resource as This) else { return false };
    // (The base's `layout_of_now` by subresource: a texture of one subresource only.)
    let layout = (copy.shape() == [1, 1, 1]).then(|| list.layout_of_now(&copy, 0)).flatten();
    match layout {
        Some(layout) => ok.iter().any(|l| l.0 as u32 == layout),
        None => true,
    }
}

impl State {
    /// Which surfaces a dispatch of the reflections' miss program is of: its first root
    /// constant (`crate::ambient::MISS_OPAQUE`, `MISS_ALPHA`, then water's); `u32::MAX` if
    /// unknown.
    fn miss_layer(&self, p: &HostPipeline) -> u32 {
        p.stages
            .first()
            .map(|s| s.translated())
            .and_then(|t| t.used.iter().find(|u| u.root == RootType::Constants))
            .and_then(|u| match self.roots_ref(true).get(usize::from(u.slot)) {
                Some(Root::Constants(c)) => c.first().copied(),
                _ => None,
            })
            .unwrap_or(u32::MAX)
    }

    /// Whether this dispatch of `p` is the reflections' miss program for opaque surfaces, left
    /// out when the title's rays find nothing (ray tracing off in F1,
    /// [`crate::rt::rays_found`]). Then nearly every ray the screen-space march does not
    /// resolve reaches it, and it gives each the sky's light: on floors seen at a grazing
    /// angle, a white grain the title's denoiser cannot smooth, and tunnels lit as if open to
    /// the sky. Left out, those rays keep what the screen-space passes found. Water's are kept.
    /// With ray tracing on, a ray that reaches it missed for real: it runs.
    pub(super) fn sky_miss_left_out(&self, p: &HostPipeline) -> bool {
        static KEEP: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
        let Some(Role::Miss) = p.stages.first().and_then(|s| s.shader.lighting.ambient) else {
            return false;
        };
        self.miss_layer(p) == crate::ambient::MISS_OPAQUE
            && miss_left_out(
                *KEEP.get_or_init(|| std::env::var_os("LARP_RAYMISS_KEEP").map(|v| v != "0")),
                crate::rt::rays_found(),
                || {
                    (miss_estimated_asked() && crate::ambient::specular_on() || crate::ambient::fill_asked())
                        && crate::ambient::on(Role::Miss)
                },
            )
    }

    /// Whether this dispatch of `p` shades what the title's rays hit, left out in low-end mode,
    /// where they find nothing ([`crate::rt::rays_found`]) and there is nothing to shade. Its
    /// group counts and hits are read on the card: where no pass wrote them this frame, they are
    /// what the memory held before. `LARP_RT_HITS_KEEP=1` runs them. (From AURA 1.1.6,
    /// nogueiraaaabb/aura `cfe9f74`, GPL-3.0-or-later. `lighting.hits` is only found in low-end
    /// mode, `crate::pipeline`.)
    pub(super) fn ray_hits_left_out(&self, p: &HostPipeline) -> bool {
        static KEEP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        p.stages.first().is_some_and(|s| s.shader.lighting.hits)
            && hits_left_out(
                *KEEP.get_or_init(|| std::env::var("LARP_RT_HITS_KEEP").is_ok_and(|v| v.trim() == "1")),
                crate::rt::rays_found(),
            )
    }

    /// After a dispatch of `p` of `role` (`crate::ambient`): the stand-in's passes, if they
    /// recorded anything; the next dispatch sets the title's root signature and pipeline again.
    pub(super) fn after_lighting(&mut self, list: &HostList, p: &HostPipeline, role: Role) {
        if !crate::ambient::on(role) {
            crate::ambient::note_role(role, crate::ambient::RoleNote::Off);
            return;
        }
        if self.ambient(list, p, role) {
            self.host_compute_lost();
        }
    }

    /// The stand-in for the indirect light after a dispatch of `p` (`crate::ambient`).
    /// Whether it recorded anything.
    fn ambient(&self, list: &HostList, p: &HostPipeline, role: Role) -> bool {
        let Some(t) = p.stages.first().map(|s| s.translated()) else {
            return false;
        };
        // Which surfaces the miss program's rays are of (its first root constant): water's
        // reflections are left as they are (the depth here is of what lies under it).
        let layer = match role {
            Role::Miss => self.miss_layer(p),
            _ => 0,
        };
        // The alpha layer too unless `LARP_AMBIENT_SPECULAR_ALPHA=0`.
        let alpha_too = !std::env::var("LARP_AMBIENT_SPECULAR_ALPHA").is_ok_and(|v| v.trim() == "0");
        let water = role == Role::Miss && !(layer == crate::ambient::MISS_OPAQUE || (alpha_too && layer == crate::ambient::MISS_ALPHA));
        if water {
            crate::ambient::note_miss(MissNote::Water);
            if layer == crate::ambient::MISS_ALPHA {
                return false;
            }
        }
        if self.heaps[0] == 0 {
            return false;
        }
        let title_heap = crate::descriptor::heap(self.heaps[0] as This);
        let Some(heap) = title_heap.host() else {
            return false;
        };
        // A view of the program's tables at a place it declares, as the title placed it.
        let entry = |kind: ResourceType, (slot, offset): (u8, u32)| {
            t.used.iter().find(|u| u.kind == kind && u.root == RootType::Table && (u.slot, u.table_offset_dwords) == (slot, offset))?;
            let Some(Root::Table(table)) = self.roots_ref(true).get(usize::from(slot)) else {
                return None;
            };
            // A view of a texture the title placed in its memory is a placed record; its host
            // texture is the one `placed_texture` names.
            let view = crate::descriptor::view(table + u64::from(offset) * 4)?;
            let view = crate::descriptor::host::placed_texture(&view).unwrap_or(view);
            let resource = match view {
                View::Shader(r, _) | View::Unordered(r, ..) => r,
                _ => return None,
            };
            let host = crate::resource::host_resource(resource as This)?;
            // SAFETY: a live resource.
            let desc = unsafe { host.GetDesc() };
            // The host slot the title's program read this entry at: its tables are read through
            // lists of host slots (`State::table_lists`), which name the record's staged view
            // (`crate::descriptor::stage`); the host slot of the same index as the title's is
            // made by nothing else, and the title's heap is larger than the host's. A pass bound
            // there wrote through a null view: with ray tracing off rooms stayed black whatever
            // the estimate. A record not staged: that slot, made from the record now.
            let handle = table + u64::from(offset) * 4;
            if let Some(r) = crate::descriptor::staged_record(handle)
                && let Some(taken) = crate::descriptor::stage::find(&r, &self.live)
            {
                return Some((desc, heap.gpu_handle(taken.index())));
            }
            let index = title_heap.index(handle)?;
            heap.mirror(index, handle, true)?;
            Some((desc, heap.gpu_handle(index)))
        };
        let at = match role {
            Role::Resolve => LIGHT,
            Role::Radiance => RADIANCE,
            Role::Air => AIR,
            Role::Alpha => ALPHA,
            Role::Miss => MISS_LIGHT,
        };
        // A depth-stencil texture's view of its stencil plane is no depth: the estimate made
        // of it puts every point far away with its normal to the camera. (The description's
        // words are D3D12_SHADER_RESOURCE_VIEW_DESC's: a 2D view's plane is word 6.)
        fn stencil_view(view: Option<View>) -> bool {
            let view = view.map(|v| crate::descriptor::host::placed_texture(&v).unwrap_or(v));
            match view {
                Some(View::Shader(_, Some(d))) => matches!(crate::resource::pc_format(d[0]), 22 | 47) || (d[1] == 4 && d[6] == 1),
                _ => false,
            }
        }
        let stencil_at = |(slot, offset): (u8, u32)| {
            let Some(Root::Table(table)) = self.roots_ref(true).get(usize::from(slot)) else {
                return false;
            };
            stencil_view(crate::descriptor::view(table + u64::from(offset) * 4))
        };
        let depth_like = |d: &D3D12_RESOURCE_DESC| {
            use windows::Win32::Graphics::Dxgi::Common::{
                DXGI_FORMAT_D24_UNORM_S8_UINT, DXGI_FORMAT_D32_FLOAT, DXGI_FORMAT_D32_FLOAT_S8X24_UINT, DXGI_FORMAT_R24G8_TYPELESS,
                DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32G8X24_TYPELESS,
            };
            d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
                && matches!(
                    d.Format,
                    DXGI_FORMAT_R32_TYPELESS
                        | DXGI_FORMAT_D32_FLOAT
                        | DXGI_FORMAT_R32G8X24_TYPELESS
                        | DXGI_FORMAT_D32_FLOAT_S8X24_UINT
                        | DXGI_FORMAT_R24G8_TYPELESS
                        | DXGI_FORMAT_D24_UNORM_S8_UINT
                )
        };
        // Variants of a program bind their views at other places of their tables than the
        // one found first: the first declared entry of that kind that fits.
        let scan = |kind: ResourceType, fits: &dyn Fn(&D3D12_RESOURCE_DESC) -> bool| {
            t.used
                .iter()
                .filter(|u| u.kind == kind && u.root == RootType::Table)
                .filter(|u| kind != ResourceType::Srv || !stencil_at((u.slot, u.table_offset_dwords)))
                .filter_map(|u| entry(kind, (u.slot, u.table_offset_dwords)))
                .find(|(desc, _)| fits(desc))
        };
        const R11G11B10_FLOAT: i32 = 26;
        const R32_UINT: i32 = 42;
        let image = match role {
            Role::Miss => entry(ResourceType::Uav, at).or_else(|| {
                scan(ResourceType::Uav, &|d| d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D && d.Format.0 == R11G11B10_FLOAT)
            }),
            Role::Resolve => {
                let packed = |found: &(D3D12_RESOURCE_DESC, D3D12_GPU_DESCRIPTOR_HANDLE)| found.0.Format.0 == R32_UINT;
                let usual = entry(ResourceType::Uav, at);
                if !crate::surround::on() || usual.as_ref().is_some_and(packed) { usual } else { entry(ResourceType::Uav, LIGHT_FURTHER).filter(packed).or(usual) }
            }
            _ => entry(ResourceType::Uav, at),
        };
        if water {
            // Its light stays the title's; only the empty texels at its edges are filled.
            return image.is_some_and(|(of, image)| {
                of.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
                    && of.Format.0 == R11G11B10_FLOAT
                    && crate::ambient::spread_water(
                        list,
                        &Views { image, depth: image, size: [of.Width as u32, of.Height], slices: 1, depth_size: [of.Width as u32, of.Height], exposed: Err("not asked for"), camera: None, rays: None, stencil: None },
                    )
            });
        }
        // The neutral probe light has no depth dependency.
        let neutral_view = || {
            let Some(Root::Table(table)) = self.roots_ref(true).get(usize::from(at.0)) else { return false };
            let Some(view) = crate::descriptor::view(table + u64::from(at.1) * 4) else { return false };
            match crate::descriptor::host::placed_texture(&view).unwrap_or(view) {
                View::Unordered(_, _, words) => crate::ambient::neutral_uav(words.as_ref()),
                _ => false,
            }
        };
        if role == Role::Resolve
            && crate::ambient::neutral_level().is_some()
            && neutral_view()
            && let Some((desc, handle)) = image.as_ref()
            && crate::ambient::neutral_after(list, role, desc, *handle)
        {
            return true;
        }
        let usual_depth = |at: (u8, u32)| if stencil_at(at) { None } else { entry(ResourceType::Srv, at) };
        // The stencil plane of the picture's depth, which says what is a vehicle, if the program reads it.
        let stencil = |width: u64, height: u32| {
            let of_stencil = t.used.iter().filter(|u| u.kind == ResourceType::Srv && u.root == RootType::Table).map(|u| (u.slot, u.table_offset_dwords)).filter(|&u| stencil_at(u));
            // (Of a picture's odd size half is rounded up.)
            let near = |(d, _): &(D3D12_RESOURCE_DESC, D3D12_GPU_DESCRIPTOR_HANDLE)| d.Width.abs_diff(width) <= 1 && d.Height.abs_diff(height) <= 1;
            let found = of_stencil.filter_map(|u| entry(ResourceType::Srv, u)).find(near);
            if found.is_some() {
                once!(?role, "which parts of the picture are vehicles is known, for their light at night");
            }
            found.map(|f| f.1)
        };
        let depth = match role {
            Role::Resolve => usual_depth(DEPTH).or_else(|| {
                let size = image.as_ref().map(|(d, _)| (d.Width, d.Height));
                scan(ResourceType::Srv, &|d| depth_like(d) && size == Some((d.Width, d.Height)))
            }),
            Role::Miss => image.as_ref().and_then(|(rays, _)| {
                use windows::Win32::Graphics::Dxgi::Common::{
                    DXGI_FORMAT_D32_FLOAT, DXGI_FORMAT_D32_FLOAT_S8X24_UINT, DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32G8X24_TYPELESS,
                };
                depth_for_rays([rays.Width, rays.Height.into()], |size_fits| {
                    let fits = |d: &D3D12_RESOURCE_DESC| size_fits([d.Width, d.Height.into()]);
                    usual_depth(MISS_DEPTH).filter(|(d, _)| fits(d)).or_else(|| {
                        scan(ResourceType::Srv, &|d| {
                            depth_like(d)
                                && matches!(
                                    d.Format,
                                    DXGI_FORMAT_R32_TYPELESS | DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT
                                )
                                && fits(d)
                        })
                    })
                })
            }),
            Role::Radiance | Role::Air | Role::Alpha => image,
        };
        let stencil_of_rays = |of: &D3D12_RESOURCE_DESC| {
            crate::surround::on().then(|| stencil(of.Width * 2, of.Height * 2).or_else(|| stencil(of.Width, of.Height))).flatten()
        };
        // The rays' image alone, for a miss program whose tables hold no depth of the picture
        // (`crate::ambient::without_depth`).
        let without_depth = |of: &D3D12_RESOURCE_DESC, image: D3D12_GPU_DESCRIPTOR_HANDLE| {
            role == Role::Miss
                && of.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
                && of.Format.0 == R11G11B10_FLOAT
                && {
                    let size = [of.Width as u32, of.Height];
                    let rays = |d: &D3D12_RESOURCE_DESC| d.Dimension == of.Dimension && d.Format.0 == R32_UINT && (d.Width, d.Height) == (of.Width, of.Height);
                    let (camera, rays) = if crate::surround::on() {
                        let rays = entry(ResourceType::Srv, MISS_RAYS).filter(|(d, _)| rays(d)).or_else(|| scan(ResourceType::Srv, &rays));
                        (self.camera_of(t, &MISS_CAMERAS, size), rays.map(|r| r.1))
                    } else {
                        (None, None)
                    };
                    once!(camera = camera.is_some(), rays = rays.is_some(), "what the reflections' rays have to go by");
                    crate::ambient::without_depth(
                        list,
                        &Views { image, depth: image, size, slices: 1, depth_size: size, exposed: Err("not asked for"), camera, rays, stencil: stencil_of_rays(of) },
                    )
                }
        };
        // The light around in every texel of the rays' image, whatever depth the tables hold
        // (`LARP_AMBIENT_SPECULAR_FILL=1`).
        if role == Role::Miss && crate::ambient::fill_asked() && image.as_ref().is_some_and(|(of, image)| without_depth(of, *image)) {
            crate::ambient::note_miss(MissNote::Bound);
            return true;
        }
        let (Some((of, image)), Some((seen, depth))) = (image, depth) else {
            once!(?role, "no stand-in for the indirect light: other tables");
            crate::ambient::note_role(role, crate::ambient::RoleNote::NoViews);
            let bound = image.is_some_and(|(of, image)| without_depth(&of, image));
            if role == Role::Miss {
                crate::ambient::note_miss(if bound { MissNote::Bound } else { MissNote::NotReady });
            }
            return bound;
        };
        // (R32_UINT holding R9G9B9E5; R11G11B10_FLOAT.)
        let format = if role == Role::Resolve { 42 } else { R11G11B10_FLOAT };
        let volume = of.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D;
        // The miss program's image is of half the picture's size or, with full-detail reflections,
        // of the whole; its depth (32-bit) is of the whole.
        let sizes = match role {
            Role::Miss => {
                use windows::Win32::Graphics::Dxgi::Common::{
                    DXGI_FORMAT_D32_FLOAT, DXGI_FORMAT_D32_FLOAT_S8X24_UINT, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32_TYPELESS,
                    DXGI_FORMAT_R32G8X24_TYPELESS,
                };
                matches!(
                    seen.Format,
                    DXGI_FORMAT_R32_TYPELESS | DXGI_FORMAT_R32_FLOAT | DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT
                ) && seen.Width >= of.Width
                    && seen.Height >= of.Height
                    && seen.Width <= of.Width * 4
            }
            _ => (seen.Width, seen.Height) == (of.Width, of.Height),
        };
        if of.Format.0 != format || !sizes || volume != matches!(role, Role::Air | Role::Alpha) {
            once!(?role, format = of.Format.0, "no stand-in for the indirect light: another image");
            crate::ambient::note_role(role, crate::ambient::RoleNote::OtherImage);
            if without_depth(&of, image) {
                crate::ambient::note_miss(MissNote::Bound);
                return true;
            }
            if role == Role::Miss {
                crate::ambient::note_miss(MissNote::NotReady);
            }
            return false;
        }
        let exposed = if role == Role::Resolve {
            let found = p.stages.first().ok_or("no program").and_then(|s| self.exposed(list, s, crate::ambient::EXPOSED, true));
            crate::ambient::exposure::note_resolve(found.map(|f| f.1));
            found.map(|f| f.0)
        } else {
            Err("not asked for")
        };
        let ran = crate::ambient::after(
            list,
            role,
            &Views {
                image,
                depth,
                size: [of.Width as u32, of.Height],
                slices: u32::from(of.DepthOrArraySize),
                depth_size: [seen.Width as u32, seen.Height],
                exposed,
                camera: if role == Role::Resolve { self.camera_of(t, &CAMERAS, [seen.Width as u32, seen.Height]) } else { None },
                rays: None,
                stencil: if role == Role::Resolve && crate::surround::on() { stencil(seen.Width, seen.Height) } else { None },
            },
        );
        if ran && role == Role::Miss {
            crate::ambient::note_miss(MissNote::Ran(layer));
        }
        crate::ambient::note_role(role, if ran { crate::ambient::RoleNote::Ran } else { crate::ambient::RoleNote::Off });
        ran
    }

    /// The camera the program works for: of its constants at `places`, else of any of its own that are a
    /// camera's, else the last frame's. (`crate::surround`; `None` with it off.)
    fn camera_of(&self, t: &crate::pipeline::Translated, places: &[(u8, u32)], size: [u32; 2]) -> Option<crate::surround::Camera> {
        if !crate::surround::on() {
            return None;
        }
        let read = |(slot, offset): (u8, u32)| {
            let Some(Root::Table(table)) = self.roots_ref(true).get(usize::from(slot)) else { return None };
            let Some(View::Constant(address, size)) = crate::descriptor::view(table + u64::from(offset) * 4) else { return None };
            let mut bytes = [0u8; 480];
            (u64::from(size) >= 480 && crate::host::read_into(address as *const u8, &mut bytes)).then_some(())?;
            crate::surround::Camera::of_bytes(&bytes)
        };
        let of_tables = || t.used.iter().filter(|u| u.kind == ResourceType::Cbv && u.root == RootType::Table).map(|u| (u.slot, u.table_offset_dwords));
        let used = |place: &(u8, u32)| of_tables().any(|u| u == *place);
        let found = places.iter().copied().filter(used).find_map(read).or_else(|| of_tables().find_map(read));
        once!(known = found.is_some(), camera = ?found, "the camera of the title's light");
        found.or_else(|| crate::surround::Camera::last(size))
    }

    /// After the program that measures light at places (`crate::surround::MEASURES`).
    pub(super) fn after_measuring(&mut self, list: &HostList, p: &HostPipeline) {
        let (slot, offset) = crate::surround::MEASURED;
        let Some(Root::Table(table)) = self.roots_ref(true).get(usize::from(slot)) else { return };
        let Some(view @ View::Unordered(..)) = crate::descriptor::view(table + u64::from(offset) * 4) else { return };
        let Some((copy, address, len)) = crate::descriptor::host::buffer_copy(&view) else { return };
        let count = self.miss_layer(p);
        if count == u32::MAX {
            return;
        }
        // (The program's own bind holds the copy for the list.)
        if crate::ambient::measure(list, count, (copy.gpu(address), len.min(copy.left(address)))) {
            self.host_compute_lost();
        }
    }

    /// AURA: the buffer with one over the title's pre-exposure and the pre-exposure that `stage` reads at dword
    /// `offset` of the frame's table: where it is on the card and in the title's memory, or why it is not known.
    /// (A structure of 16 bytes, so a shader resource and no constant buffer, which is what v13 looked for.)
    fn exposed(&self, list: &HostList, stage: &crate::pipeline::host::Stage, offset: u32, compute: bool) -> Result<(u64, u64), &'static str> {
        const BYTES: u64 = 16;
        let u = stage
            .translated()
            .used
            .iter()
            .find(|u| u.kind == ResourceType::Srv && u.root == RootType::Table && u.table_offset_dwords == offset && u.dwords == 4 && u64::from(u.stride) == BYTES)
            .ok_or("the program has no such buffer")?;
        let Some(Root::Table(table)) = self.roots_ref(compute).get(usize::from(u.slot)) else { return Err("its table is not set") };
        let view = crate::descriptor::view(table + u64::from(offset) * 4).ok_or("its table has no view there")?;
        let (copy, address, len) = crate::descriptor::host::buffer_copy(&view).ok_or("its buffer is not on the card")?;
        if len < BYTES || copy.left(address) < BYTES {
            return Err("its buffer is too short");
        }
        let gpu = copy.gpu(address);
        if gpu % 4 != 0 {
            return Err("its buffer is not on four bytes");
        }
        // As the program's own bind asked for it a moment ago: held by the list, and brought up to date with it.
        copy.refresh(list, address, BYTES, crate::askwhy::Ask::sized(crate::askwhy::Who::TableSrv, BYTES));
        Ok((gpu, address))
    }

    /// AURA: after a draw that may be the exposure's or the final pass's (`crate::lighttrace`).
    pub(super) fn note_light(&mut self, list: &HostList) {
        use crate::ambient::exposure;
        let Some(stage) = crate::pipeline::peek_host_pipeline(self.pipeline as This).and_then(|p| p.stages.last()) else { return };
        let exposure = stage.shader.hash == exposure::PROGRAM;
        let pass = if exposure { None } else { crate::lighttrace::final_pass(&stage.shader.hash) };
        if !exposure && pass.is_none() {
            return;
        }
        let Some(target) = self.targets.first().and_then(|&t| crate::resource::host_resource(t as This)) else { return };
        let Some(program) = pass else { return exposure::note_texel(list, &target) };
        // The title's own constants, as far as the processor wrote them: the local exposure's in the one at
        // 0x540. (What is at 0x80 is no constant buffer: `exposed`.)
        let read = |entry: u32, from: u64| -> Option<[f32; 5]> {
            let t = stage.translated();
            let u = t.used.iter().find(|u| u.kind == ResourceType::Cbv && u.root == RootType::Table && u.table_offset_dwords == entry)?;
            let Some(Root::Table(table)) = self.roots_ref(false).get(usize::from(u.slot)) else { return None };
            let Some(View::Constant(address, size)) = crate::descriptor::view(table + u64::from(entry) * 4) else { return None };
            let mut bytes = [0u8; 20];
            (from + 20 <= u64::from(size) && crate::host::read_into((address + from) as *const u8, &mut bytes))
                .then(|| std::array::from_fn(|n| f32::from_le_bytes([bytes[n * 4], bytes[n * 4 + 1], bytes[n * 4 + 2], bytes[n * 4 + 3]])))
        };
        let pass = crate::lighttrace::Pass { program, local: read(336, 0x3c0).unwrap_or([f32::NAN; 5]) };
        let exposed = self.exposed(list, stage, crate::ambient::EXPOSED_FINAL, false);
        exposure::note_picture(list, &target, pass);
        if exposure::note_final(list, exposed) {
            self.host_compute_lost();
        }
    }

    /// Before a draw of `p` (`crate::mirror`): the draw that makes a mirror view's material
    /// mask names the image of its surfaces' colour; right before the sky is drawn into its
    /// lit image the light around is added there.
    pub(super) fn mirror_part(&mut self, list: &HostList, p: &HostPipeline) {
        let Some(part) = p.stages.iter().find_map(|s| s.shader.lighting.mirror) else { return };
        match part {
            crate::mirror::Part::Mask => self.mirror_colour(p),
            crate::mirror::Part::Sky => {
                if self.mirror_light(list) {
                    if mirror_restore_asked() {
                        // That pass draws, with heaps, a graphics root signature, a target, a
                        // viewport and a scissor of its own, and the title's sky is drawn next:
                        // all of the title's state is set again. (As AURA 1.1.6 does,
                        // nogueiraaaabb/aura `cfe9f74`, GPL-3.0-or-later.)
                        self.after_foreign(list);
                    } else {
                        self.host_compute_lost();
                    }
                }
            }
        }
    }

    /// The draw that makes a mirror view's material mask: the first 2D 8-bit colour texture
    /// among its stages' views is the view's colour.
    fn mirror_colour(&self, p: &HostPipeline) {
        for stage in &p.stages {
            let t = stage.translated();
            for u in t.used.iter().filter(|u| u.kind == ResourceType::Srv && u.root == RootType::Table) {
                let Some(Root::Table(table)) = self.roots_ref(false).get(usize::from(u.slot)) else {
                    continue;
                };
                let Some(view) = crate::descriptor::view(table + u64::from(u.table_offset_dwords) * 4) else {
                    continue;
                };
                let view = crate::descriptor::host::placed_texture(&view).unwrap_or(view);
                let View::Shader(resource, _) = view else {
                    continue;
                };
                let Some(texture) = crate::resource::host_resource(resource as This) else {
                    continue;
                };
                // SAFETY: a live resource.
                let d = unsafe { texture.GetDesc() };
                if d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D && matches!(d.Format.0, 27..=29) {
                    crate::mirror::note_colour(resource);
                    return;
                }
            }
        }
    }

    /// Before the sky is drawn into a mirror view's lit image (this draw's first target): the
    /// light around, added there within the draw's scissor. True if the pass was recorded (it
    /// leaves its own state on the host list).
    fn mirror_light(&self, list: &HostList) -> bool {
        let (Some(&lit), Some(colour)) = (self.targets.first(), crate::mirror::colour()) else {
            return false;
        };
        if crate::mirror::level() == 0.0 || colour == lit || crate::rt::rays_found() {
            return false;
        }
        let rect = match (self.scissors.first(), self.viewports.first()) {
            (Some(rect), _) => *rect,
            (None, Some(v)) => RECT {
                left: v.TopLeftX as i32,
                top: v.TopLeftY as i32,
                right: (v.TopLeftX + v.Width) as i32,
                bottom: (v.TopLeftY + v.Height) as i32,
            },
            (None, None) => return false,
        };
        // The title's barriers put the lit image in the render-target layout for the sky's
        // draw; the colour was read by the mask's draw. Not drawn where the list's record says
        // otherwise (counted).
        let readable = [
            D3D12_BARRIER_LAYOUT_COMMON,
            D3D12_BARRIER_LAYOUT_GENERIC_READ,
            D3D12_BARRIER_LAYOUT_SHADER_RESOURCE,
            D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COMMON,
            D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ,
            D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_SHADER_RESOURCE,
        ];
        if !layout_holds(list, lit, &[D3D12_BARRIER_LAYOUT_RENDER_TARGET]) || !layout_holds(list, colour, &readable) {
            if MIRROR_HELD.fetch_add(1, Ordering::Relaxed) == 0 {
                tracing::info!("mirror light: a texture is in another layout here; held back (counted once)");
            }
            return false;
        }
        crate::mirror::light(list, lit as This, colour as This, rect)
    }
}

#[cfg(test)]
mod tests {
    use super::{depth_for_rays, hits_left_out, miss_left_out};

    #[test]
    fn the_pictures_depth_is_found_for_rays_of_half_the_grid_and_of_all_of_it() {
        let found = |bound: &[[u64; 2]], rays| depth_for_rays(rays, |fits| bound.iter().copied().find(|&d| fits(d)));
        let (half, whole) = ([640, 360], [1280, 720]);
        assert_eq!(found(&[whole], half), Some(whole));
        assert_eq!(found(&[whole], whole), Some(whole));
        // Both bound: the picture's, in either order.
        assert_eq!(found(&[half, whole], half), Some(whole));
        assert_eq!(found(&[whole, half], half), Some(whole));
        assert_eq!(found(&[half, whole], whole), Some(whole));
        // Odd sizes, rounded either way.
        for rays in [[640, 360], [641, 361]] {
            assert_eq!(found(&[[1281, 721]], rays), Some([1281, 721]), "{rays:?}");
        }
        // The 1x1 stand-in of the title's first minutes, a cascade, one side alone.
        assert_eq!(found(&[[1, 1], [2048, 2048], [1280, 360], [640, 720]], half), None);
    }

    #[test]
    fn hit_programs_are_left_out_only_without_rays_and_unless_kept() {
        assert!(hits_left_out(false, false));
        assert!(!hits_left_out(false, true));
        assert!(!hits_left_out(true, false));
        assert!(!hits_left_out(true, true));
    }

    #[test]
    fn an_explicit_keep_decides_and_the_estimate_is_not_asked() {
        assert!(!miss_left_out(Some(true), false, || panic!("not asked")));
        assert!(miss_left_out(Some(false), true, || panic!("not asked")));
    }

    #[test]
    fn unset_it_runs_with_rays_and_with_the_estimate() {
        assert!(!miss_left_out(None, true, || panic!("not asked with rays")));
        assert!(miss_left_out(None, false, || false));
        assert!(!miss_left_out(None, false, || true));
    }
}
