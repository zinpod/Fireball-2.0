//! The wet film and the clear coat for the guides of the ordinary Ray Reconstruction.
//!
//! The G-buffer holds a rough asphalt or a car's paint; the film of rain on the one and the lacquer over the
//! other are what mirrors. `CS_GenerateMaterialMasks` picks, for each pixel and frame, which layer the title's
//! reflections come from, and leaves for its rays that layer's normal and roughness and a word on the choice.
//! Told of the material below instead, the network takes a sharp reflection for that of a rough surface.
//!
//! In the title's program (read in its own code): entry 3 of the table of root parameter 1 takes the normal in
//! 24 bits with the roughness in alpha, entry 6 the word: the layer in bits 4 and 5 (0 the material, 1 what is
//! under the skin, 2 the coat, 3 the film), and in the bits below how it is lit, never all zero but where the
//! program did nothing, for which it writes a whole zero.
//!
//! Both are kept right behind that dispatch, in one texture of ours. The word lies in a stencil plane for the
//! title and in its colour twin for us ([`crate::resource::Twin`]), which the title's next barrier copies away:
//! hence no other place to read it.
//!
//! - The lists are recorded on several threads, a conversion as likely before its frame's masks or behind the
//!   next one's; the card runs them in the title's order. So the card says which finish is of a frame: what is
//!   kept is marked with 1, or with 2 where nobody took the one before; the conversion shows what is marked 1
//!   and has the marks wiped behind it ([`wipe`]). A frame in which two views have some shows none.
//! - Only the size that Ray Reconstruction last had is kept.
//! - The conversion is on the graphics queue. A finish is taken only once a list that kept one was seen to run
//!   there, and never again once one ran on the other queue, whose writes could meet the conversion's reads.
//!
//! Adapted on 2027-01-02 from Suspect 3.3.1 (rrraw/guides/kept_finish.rs and kept_water.rs, commit 17ab41e),
//! after 808squigg's Fidelity 1.7.2 (cb89e71) and Kelvaroq's build 19, all GPL-3.0-or-later.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use crate::descriptor::View;
use crate::host::HostList;
use crate::object::This;
use crate::resource::{HostTexture, Made, Twin};

use super::super::energy::{ComputePass, OutputState, Prepared, ReadView, WriteView, cached_pass, check_extent, groups, texture_desc};
use super::surfaces::{Lookup, SURFACE_FORMATS, Slot};
use super::{ROOM, texture};

const FINISH: Slot = (1, 24);
const CHOICE: Slot = (1, 48);

/// The title's packed colour: the normal in 24 bits, and the roughness in the low 6 of alpha. Ours has the
/// mark in the two above.
pub(crate) const SURFACE: DXGI_FORMAT = DXGI_FORMAT_R8G8B8A8_UNORM;

/// Frames after the last conversion for which something is still kept, and after the last that was kept for which
/// a conversion still looks.
const FRESH_FRAMES: u64 = 4;

/// The mark of what is about to be written over `kept`: how many passes wrote since the last conversion, 2 for more.
/// In the two high bits of an alpha of 8.
const MARK: &str = r#"
uint mark_over(float4 kept) {
    uint before = uint(round(saturate(kept.a) * 255.0)) >> 6u;
    return (before == 0u ? 1u : 2u) << 6u;
}
"#;

const WIPE_ROOT: &str = "RootConstants(num32BitConstants=2, b0), DescriptorTable(UAV(u0))";
static WIPE: OnceLock<Result<ComputePass, &'static str>> = OnceLock::new();

const WIPE_SOURCE: &str = r#"
cbuffer Constants : register(b0) {
    uint2 size;
};
RWTexture2D<unorm float4> kept : register(u0);

[RootSignature(RS)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= size)) return;
    kept[id.xy] = 0.0;
}
"#;

const ROOT: &str = "RootConstants(num32BitConstants=2, b0), DescriptorTable(UAV(u0, numDescriptors=3))";
static PASS: OnceLock<Result<ComputePass, &'static str>> = OnceLock::new();

const SOURCE: &str = r#"
cbuffer Constants : register(b0) {
    uint2 size;
};
RWTexture2D<unorm float4> finish_in : register(u0);
RWTexture2D<uint> choice_in : register(u1);
RWTexture2D<unorm float4> finish_out : register(u2);

[RootSignature(RS)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= size)) return;
    uint choice = choice_in[id.xy];
    // The mark goes on every pixel, or a second view's film would pass for this one's.
    uint mark = mark_over(finish_out[id.xy]);
    float3 normal = 0.0;
    // A coat or a film, and a pixel the program went through: the normal of any other is not to be read.
    [branch] if ((choice & 7u) != 0u && (choice & 32u) != 0u) {
        float4 finish = finish_in[id.xy];
        normal = finish.rgb;
        mark |= uint(round(saturate(finish.a) * 63.0));
    }
    finish_out[id.xy] = float4(normal, float(mark) / 255.0);
}
"#;

/// `LARP_RR_FINISH_GUIDE=0` leaves the material below in the guides. Not with the raw reflections.
pub(crate) fn wanted() -> bool {
    static WANTED: OnceLock<bool> = OnceLock::new();
    *WANTED.get_or_init(|| {
        let on = !std::env::var("LARP_RR_FINISH_GUIDE").is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"));
        tracing::info!(on, "DLSS Ray Reconstruction: wet films and clear coats in the guides (LARP_RR_FINISH_GUIDE)");
        on
    }) && !crate::rrraw::armed()
}

/// Whether lists may keep a finish now, and ask to be told when they ran ([`RanOn::watch`]).
pub(crate) fn keeps() -> bool {
    wanted() && crate::rr::ready()
}

/// Makes the pass, on the thread that made the guides' own: no frame waits for the compiler.
pub(crate) fn prepare() {
    if wanted()
        && let Err(why) = wiping().and_then(|_| cached_pass(&PASS, ROOT, MARK, SOURCE))
    {
        tracing::warn!(why, "DLSS Ray Reconstruction: the pass that keeps wet films and clear coats was not made");
    }
}

/// The pass that [`wipe`] records. Whoever keeps something makes it before their own, and keeps nothing without it.
fn wiping() -> Result<&'static ComputePass, &'static str> {
    cached_pass(&WIPE, WIPE_ROOT, "", WIPE_SOURCE)
}

/// What a conversion of a view of `size` records behind itself: the marks of the `surface` it showed go, so that no
/// later conversion shows it.
pub(crate) fn wipe(surface: &ID3D12Resource, size: [u32; 2]) -> Result<Prepared<'_, 0, 1, 2>, &'static str> {
    let pass = WIPE.get().ok_or("the marks cannot be wiped yet")?.as_ref().map_err(|why| *why)?;
    pass.plan([], [WriteView::texture(surface, size, SURFACE)?], size, groups(size, 8), OutputState::Read)
}

/// The view of the last conversion, and when something was last kept for it.
struct Views {
    /// Its size and its frame.
    view: Option<([u32; 2], u64)>,
    kept: Option<u64>,
}

impl Views {
    const fn new() -> Self {
        Self { view: None, kept: None }
    }

    /// The size to keep of a prepass whose textures are `size` in frame `now`: that of the view Ray
    /// Reconstruction has, where it fits in them.
    fn wanted(&self, size: [u32; 2], now: u64) -> Option<[u32; 2]> {
        let (view, frame) = self.view?;
        (view[0] <= size[0] && view[1] <= size[1] && now.saturating_sub(frame) <= FRESH_FRAMES).then_some(view)
    }

    /// A conversion of a view of `size` in frame `now`: whether it is to look at what is kept. Which frame's that will
    /// be when it runs is not known here: its own may be recorded only later.
    fn take(&mut self, size: [u32; 2], now: u64) -> bool {
        let same = self.view.replace((size, now)).is_some_and(|(view, _)| view == size);
        same && self.kept.is_some_and(|kept| now.saturating_sub(kept) <= FRESH_FRAMES)
    }

    /// Something was recorded for the view in frame `now`.
    fn leave(&mut self, now: u64) {
        self.kept = Some(now);
    }

    /// The view is gone, and what was kept for it.
    fn forget(&mut self) {
        *self = Self::new();
    }
}

/// Where the lists that kept something ran, as far as it was seen.
struct RanOn(AtomicU8);

const UNSEEN: u8 = 0;
const GRAPHICS: u8 = 1;
const OTHER: u8 = 2;

impl RanOn {
    const fn new() -> Self {
        Self(AtomicU8::new(UNSEEN))
    }

    /// One of them ran on `queue`.
    fn seen(&self, queue: usize) {
        let _ = self.0.fetch_update(Relaxed, Relaxed, |known| Some(seen_on(known, queue)));
    }

    /// `list` keeps something: where it runs is noted once it does.
    fn watch(&'static self, list: &HostList) {
        list.after_signal(|fence| self.seen(fence.queue));
    }

    /// All that were seen ran where the conversion does.
    fn graphics(&self) -> bool {
        self.0.load(Relaxed) == GRAPHICS
    }

    /// One ran elsewhere: nothing is to be kept any more.
    fn elsewhere(&self) -> bool {
        self.0.load(Relaxed) == OTHER
    }
}

/// What is known after such a list ran on `queue`.
fn seen_on(known: u8, queue: usize) -> u8 {
    if known != OTHER && queue == crate::queues::GRAPHICS { GRAPHICS } else { OTHER }
}

struct Finish {
    views: Views,
    /// Ours, of this size and at rest readable by shaders.
    kept: Option<([u32; 2], ID3D12Resource)>,
}
// SAFETY: D3D12 resources are free-threaded; reached under `KEPT`'s lock.
unsafe impl Send for Finish {}

static KEPT: Mutex<Finish> = Mutex::new(Finish { views: Views::new(), kept: None });
static RAN_ON: RanOn = RanOn::new();

fn finish() -> MutexGuard<'static, Finish> {
    KEPT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Lets the texture go: each list that names it has its share.
pub(crate) fn clear() {
    let mut finish = finish();
    finish.views.forget();
    let kept = finish.kept.take();
    drop(finish);
    drop(kept);
}

/// The format and the plane of the view `words` (as [`View::Unordered`]'s), if it is of a 2D texture's first mip.
fn whole(words: &[u32; 10]) -> Option<(u32, u32)> {
    (words[1] == D3D12_UAV_DIMENSION_TEXTURE2D.0 as u32 && words[2] == 0)
        .then(|| (crate::resource::pc_format(words[0]), words[3]))
}

/// What the title's program wrote through `view`: the host's side of the texture, the view's format (0 for the
/// texture's own) and its plane.
fn written(view: Option<View>) -> Result<(Made, u32, u32), &'static str> {
    let Some(View::Unordered(resource, _, words)) = view else {
        return Err("one of its outputs is not bound");
    };
    let (format, plane) = match words.as_ref() {
        None => (0, 0),
        Some(words) => whole(words).ok_or("one of its outputs is bound in part")?,
    };
    let made = crate::resource::host_side(resource as This).ok_or("one of its outputs has no host copy")?;
    Ok((made, format, plane))
}

/// Whether a view of plane `plane` in `format` is one of a stencil plane, as `crate::descriptor` tells them.
fn of_stencil(format: u32, plane: u32) -> bool {
    plane == 1 || matches!(format, 22 | 47)
}

/// The texture the word on the choice was written to: that of the stencil plane's twin, or one of its own.
fn choice(((copy, twin), format, plane): (Made, u32, u32)) -> Result<(Arc<HostTexture>, Option<Arc<Twin>>), &'static str> {
    match twin {
        Some(twin) if twin.has_plane() && of_stencil(format, plane) => Ok((twin.colour.clone(), Some(twin))),
        Some(_) => Err("its choice of a layer is written to a depth"),
        None => Ok((copy, None)),
    }
}

/// Right behind the title's `CS_GenerateMaterialMasks` on `list`: records the copy of what it wrote, found with
/// `lookup`. Whether it did, and so left the list in a state of its own.
pub(crate) fn dispatched(list: &HostList, lookup: Lookup<'_>) -> bool {
    if !keeps() || RAN_ON.elsewhere() {
        return false;
    }
    let Some(Ok(pass)) = PASS.get() else {
        return false;
    };
    match keep(list, pass, lookup) {
        Ok(kept) => kept,
        Err(why) => {
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::info!(why, "DLSS Ray Reconstruction: a view's wet films and clear coats are left out of the guides (said once)");
            }
            false
        }
    }
}

fn keep(list: &HostList, pass: &'static ComputePass, lookup: Lookup<'_>) -> Result<bool, &'static str> {
    let of = |slot: Slot| written(lookup(slot.0, slot.1));
    let ((surface, None), 0 | 28, 0) = of(FINISH)? else {
        return Err("its normals are not written to a colour texture");
    };
    let (choice, twin) = choice(of(CHOICE)?)?;
    // SAFETY: a live texture's description.
    let desc = unsafe { surface.texture.GetDesc() };
    let now = crate::queue::presented();
    let mut finish = finish();
    let Some(size) = finish.views.wanted([u32::try_from(desc.Width).unwrap_or(0), desc.Height], now) else {
        return Ok(false);
    };
    let reads = reads(&surface.texture, &choice.texture, size)?;
    if finish.kept.as_ref().is_none_or(|(kept, _)| *kept != size) {
        finish.kept = None;
        finish.kept = Some((size, ROOM.ask(now, || texture(size, SURFACE))?));
        tracing::info!(
            view = ?size, title = ?[desc.Width, u64::from(desc.Height)], stencil = twin.is_some(),
            "DLSS Ray Reconstruction: wet films and clear coats join the guides"
        );
    }
    let (_, kept) = finish.kept.as_ref().ok_or("no texture to keep it in")?;
    let copy = pass.plan(reads, [WriteView::texture(kept, size, SURFACE)?], size, groups(size, 8), OutputState::Read)?;
    // Both are still written: the title's own barrier comes after this.
    crate::barriers::compute_wait(list);
    copy.record(list);
    finish.views.leave(now);
    drop(finish);
    if let Some(twin) = &twin {
        list.holds_twin(twin);
    }
    list.hold(Box::new((surface, choice)));
    RAN_ON.watch(list);
    Ok(true)
}

/// Both as the title's program has them, in unordered access.
fn reads<'a>(surface: &'a ID3D12Resource, choice: &'a ID3D12Resource, size: [u32; 2]) -> Result<[ReadView<'a>; 2], &'static str> {
    check_extent(size)?;
    let (of_surface, of_choice) = (texture_desc(surface, size)?, texture_desc(choice, size)?);
    if ![of_surface, of_choice].iter().all(|desc| desc.Flags.contains(D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)) {
        return Err("one of its outputs cannot be written");
    }
    if !SURFACE_FORMATS.contains(&of_surface.Format) {
        return Err("its normals have an unexpected format");
    }
    if !matches!(of_choice.Format, DXGI_FORMAT_R8_UINT | DXGI_FORMAT_R8_TYPELESS) {
        return Err("its choice of a layer has an unexpected format");
    }
    Ok([ReadView::Unordered(surface, SURFACE), ReadView::Unordered(choice, DXGI_FORMAT_R8_UINT)])
}

/// Where a frame's finish is when its conversion runs. To be asked by every conversion for a view of `size`: what is
/// kept is kept for the size that asked last. Whoever shows it records its [`wipe`] too.
pub(crate) fn take(size: [u32; 2]) -> Option<ID3D12Resource> {
    if !wanted() {
        return None;
    }
    let mut finish = finish();
    if !finish.views.take(size, crate::queue::presented()) || !RAN_ON.graphics() {
        return None;
    }
    finish.kept.as_ref().filter(|(kept, _)| *kept == size).map(|(_, kept)| kept.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rrraw::energy::{GUIDES_READ, tests::Fixture};

    #[test]
    fn only_whole_textures_and_the_stencils_twin_are_read() {
        // Format, dimension, mip, plane.
        let view = |words: [u32; 4]| {
            let mut all = [0; 10];
            all[..4].copy_from_slice(&words);
            whole(&all)
        };
        assert_eq!(view([28, 4, 0, 0]), Some((28, 0)));
        assert_eq!(view([62, 4, 0, 1]), Some((62, 1)));
        // The console's 16-bit depth with stencil, by its stencil's format.
        assert_eq!(view([120, 4, 0, 0]), Some((47, 0)));
        assert_eq!(view([28, 4, 1, 0]), None, "a smaller mip");
        assert_eq!(view([28, 5, 0, 0]), None, "an array");
        assert!(of_stencil(62, 1) && of_stencil(47, 0) && of_stencil(22, 0));
        assert!(!of_stencil(62, 0) && !of_stencil(46, 0) && !of_stencil(0, 0));
        assert!(written(None).is_err());
    }

    #[test]
    fn the_card_keeps_the_layer_that_reflects_where_it_is_a_coat_or_a_film() {
        const UAV: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let mut f = Fixture::new();
        let pass = f.pass(ROOT, MARK, SOURCE);
        let (title, view) = ([20, 10], [17, 9]);
        // Every word the program can write, in turn: the pixels left out are among them.
        let choice = |x: u32, y: u32| ((x + y * 20) * 11 % 256) as u8;
        let normal = |x: u32, y: u32| [x as u8 * 7 + 1, y as u8 * 9, 77, (x * 12 + y) as u8];
        let every = |size: [u32; 2]| (0..size[1]).flat_map(move |y| (0..size[0]).map(move |x| (x, y)));
        let texels: Vec<u8> = every(title).flat_map(|(x, y)| normal(x, y)).collect();
        let surface = f.texture(title, SURFACE, 4, &texels, UAV, true);
        let words_of: Vec<u8> = every(title).map(|(x, y)| choice(x, y)).collect();
        let choices = f.texture(title, DXGI_FORMAT_R8_TYPELESS, 1, &words_of, UAV, true);
        let kept = f.texture(view, SURFACE, 4, &vec![0; (view[0] * view[1] * 4) as usize], GUIDES_READ, true);
        // Twice without a conversion in between.
        let read = [1, 2].map(|mark: u8| {
            let reads = reads(&surface, &choices, view).unwrap();
            let writes = [WriteView::texture(&kept, view, SURFACE).unwrap()];
            f.dispatch(&pass, &reads, &writes, &view, groups(view, 8), OutputState::Read);
            (mark, f.read(&kept, 4, GUIDES_READ))
        });
        f.run();
        let mut layers = [0; 4];
        for (mark, read) in &read {
            let got = read.u32_words();
            for (at, (x, y)) in every(view).enumerate() {
                let (word, [r, g, b, a]) = (choice(x, y), normal(x, y));
                let layer = usize::from(word >> 4 & 3);
                let expected = if word & 7 != 0 && layer >= 2 {
                    layers[layer] += 1;
                    let roughness = (f32::from(a) / 255.0 * 63.0).round() as u8;
                    [r, g, b, roughness | mark << 6]
                } else {
                    layers[0] += 1;
                    [0, 0, 0, mark << 6]
                };
                assert_eq!(got[at].to_le_bytes(), expected, "mark {mark}, word {word:#x} at {x}, {y}");
            }
        }
        assert!(layers[0] > 0 && layers[2] > 0 && layers[3] > 0, "{layers:?}");
    }

    #[test]
    fn outputs_of_another_kind_are_refused() {
        const UAV: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let mut f = Fixture::new();
        let mut made = |format, bpp: usize, size: [u32; 2], uav| {
            f.texture(size, format, bpp, &vec![0; (size[0] * size[1]) as usize * bpp], if uav { UAV } else { GUIDES_READ }, uav)
        };
        let surface = made(SURFACE, 4, [8, 4], true);
        let choice = made(DXGI_FORMAT_R8_UINT, 1, [8, 4], true);
        let small = made(DXGI_FORMAT_R8_UINT, 1, [4, 4], true);
        let read_only = made(SURFACE, 4, [8, 4], false);
        let wide = made(DXGI_FORMAT_R32_UINT, 4, [8, 4], true);
        assert!(reads(&surface, &choice, [8, 4]).is_ok());
        assert!(reads(&surface, &choice, [7, 3]).is_ok(), "a view may be smaller than the title's textures");
        for (surface, choice) in [(&surface, &small), (&read_only, &choice), (&wide, &choice), (&surface, &wide)] {
            assert!(reads(surface, choice, [8, 4]).is_err());
        }
    }
}
