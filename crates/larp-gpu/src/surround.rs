//! What lies around the camera, as the last seconds showed it, for the stand-in of low-end mode
//! ([`crate::ambient`]). Parts are adapted from other projects under GPL-3.0-or-later:
//! LICENSE-NOTICES.md.
//!
//! The stand-in knew the picture alone: reflections got the light around with no direction, so
//! that a car looked like matte plastic, and the light of a room went with the camera as it turned.
//! Here the light and the distance of every direction of the world is kept ([`SIDES`] x [`SIDES`]
//! directions of an octahedron, each from a few texels of the whole picture), and goes two ways:
//!
//! - each ray of the title's reflections that found nothing takes what was seen where it goes, by
//!   the normal the title mirrored it at (`reflect_what_is_around`);
//! - what is not in the picture counts among the cells every point's light is gathered from
//!   (`beyond_it`).
//!
//! A wall between what was seen and the ray that goes there is found in low-end mode's 3D map of the
//! scene ([`crate::rtproxy`]), of which only what stands still is asked: what moves is behind itself in
//! it (`LARP_AMBIENT_SURROUND_WALLS=0`). At night the paint of cars shows no less than the light it
//! gets from all around, so that a car between two lamps is no black shape
//! (`LARP_AMBIENT_NIGHT_CARS=<share>`, unset: 1, `0`: none).
//!
//! What is missing falls back to the light without a direction: the title's camera or rays not where
//! they are looked for, a direction nobody has looked in, normals that are none (`judge`: nearly all of
//! them have to face the eye, or none is used).
//!
//! `LARP_AMBIENT_SURROUND=0` turns it all off. `LARP_AMBIENT_SURROUND_SHARP=0`: 32 x 32 directions.
//! `LARP_AMBIENT_SURROUND_LIGHT=<share>` (unset: 0.6, `0`: none): how much what is not in the picture
//! counts for the light of what is. `LARP_AMBIENT_SURROUND_SHINE=0`: reflections without direction.
//!
//! And the light the title measures at places of its choosing, by which it lights a phone's screen
//! ([`measured`], `LARP_AMBIENT_MEASURED=0`).

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::s;

use crate::host::HostList;

const SOURCE: &str = include_str!("surround.hlsl");
/// Patches of directions that `gather` takes as cells (`COARSE` squared in the shaders).
pub(crate) const PATCHES: u64 = 16 * 16;
const WORDS: usize = 24;
/// And the words after those: [`Given::rest`].
const REST: usize = 7;
/// The elements before the directions (`FINE`), and of how far off the picture is (`DISTANCES`).
const FIRST: u64 = 16;
const PICTURE: u64 = 320 * 180 / 4;
const fn memory_bytes(sides: u64) -> u64 {
    (FIRST + 2 * sides * sides + 3 * PATCHES + PICTURE) * 16
}

/// On unless its variable is `0` or `off`.
fn kept_on(name: &str) -> bool {
    std::env::var(name).map_or(true, |v| !matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off"))
}

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| kept_on("LARP_AMBIENT_SURROUND"))
}

fn shine() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| kept_on("LARP_AMBIENT_SURROUND_SHINE"))
}

pub(crate) fn measured_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| kept_on("LARP_AMBIENT_MEASURED"))
}

/// Whether what stands still keeps the light behind it from a reflection (`LARP_AMBIENT_SURROUND_WALLS=0`: not).
pub(crate) fn walls_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| on() && kept_on("LARP_AMBIENT_SURROUND_WALLS"))
}

const DEFAULT_NIGHT_CARS: f32 = 1.0;

fn night_cars_of(set: Option<&str>) -> f32 {
    match set.map(str::trim) {
        Some("off") => 0.0,
        set => set.and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).map_or(DEFAULT_NIGHT_CARS, |v| v.clamp(0.0, 2.0)),
    }
}

/// How much of the light around the paint of cars keeps now: by night and out of doors.
pub(crate) fn night_cars(outdoors: Option<f32>) -> f32 {
    static SHARE: OnceLock<f32> = OnceLock::new();
    let share = *SHARE.get_or_init(|| night_cars_of(std::env::var("LARP_AMBIENT_NIGHT_CARS").ok().as_deref()));
    share * night_at(hour::now()) * outdoors.unwrap_or(0.0).clamp(0.0, 1.0)
}

/// 1 by night, 0 by day, and by the minute in the hour between. (Without an hour it is day.)
fn night_at(hour: Option<f32>) -> f32 {
    hour.map_or(0.0, |h| 1.0 - (h - 5.5).min(20.5 - h).clamp(0.0, 1.0))
}

fn sides() -> u64 {
    if kept_on("LARP_AMBIENT_SURROUND_SHARP") { 128 } else { 32 }
}

const DEFAULT_LIGHT: f32 = 0.6;

fn light_of(set: Option<&str>) -> f32 {
    set.and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite()).map_or(DEFAULT_LIGHT, |v| v.clamp(0.0, 1.0))
}

fn light() -> f32 {
    static SHARE: OnceLock<f32> = OnceLock::new();
    *SHARE.get_or_init(|| light_of(std::env::var("LARP_AMBIENT_SURROUND_LIGHT").ok().as_deref()))
}

/// The camera a program of the title works for: its axes in the world (it looks along -`back`), its
/// near plane, half the picture's width and height at a distance of one, where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Camera {
    pub(crate) axes: [[f32; 3]; 3],
    pub(crate) near: f32,
    pub(crate) half: [f32; 2],
    pub(crate) eye: [f32; 3],
}

impl Camera {
    /// From the 480 bytes of a program's camera constants; `None` if they are not one's.
    pub(crate) fn of_bytes(bytes: &[u8; 480]) -> Option<Self> {
        let c = crate::rrraw::hit::Camera::of_bytes(bytes)?;
        let [x, y, z, _] = c.view_to_world;
        let camera = Camera {
            axes: [x, y, z].map(|a| [a[0], a[1], a[2]]),
            near: c.projection[3][2],
            half: [1.0 / c.projection[0][0], 1.0 / c.projection[1][1]],
            eye: c.position,
        };
        camera.fits().then_some(camera)
    }

    /// The title's camera at its last upscaler dispatch, a frame old, with the usual lens.
    pub(crate) fn last(size: [u32; 2]) -> Option<Self> {
        let (axes, eye) = crate::rtproxy::eye()?;
        let camera = Camera { axes, near: 0.1, half: [0.45 * size[0] as f32 / size[1].max(1) as f32, 0.45], eye };
        camera.fits().then_some(camera)
    }

    fn fits(&self) -> bool {
        let numbers = self.axes.iter().flatten().chain(&self.half).chain(&self.eye).chain([&self.near]).all(|v| v.is_finite());
        numbers && (1e-3..=2.0).contains(&self.near) && self.half.iter().all(|h| (0.01..=4.0).contains(h))
    }
}

/// What a pass is told besides the camera.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Given {
    pub(crate) camera: Option<Camera>,
    /// Of the picture.
    pub(crate) size: [u32; 2],
    pub(crate) dt: f32,
    pub(crate) turn: u32,
    /// Of reflections: the light around without a direction and with one, the title's own sky, and the
    /// least of the light far away.
    pub(crate) undirected: f32,
    pub(crate) share: f32,
    pub(crate) sky: f32,
    pub(crate) far: f32,
    /// As the stand-in's own constants have them.
    pub(crate) hold_by: f32,
    pub(crate) once: f32,
    pub(crate) beyond: f32,
    pub(crate) night: f32,
    /// Where the map of the scene is on the card.
    pub(crate) map: Option<u64>,
}

impl Given {
    fn words(&self) -> [u32; WORDS] {
        let mut words = [0u32; WORDS];
        if let Some(c) = &self.camera {
            let rows = c.axes.into_iter().chain([c.eye]).zip([c.near, c.half[0], c.half[1], 0.0]);
            for (to, ([x, y, z], w)) in words.chunks_exact_mut(4).zip(rows) {
                to.copy_from_slice(&[x, y, z, w].map(f32::to_bits));
            }
        }
        words[15] = self.dt.clamp(0.0, 1.0).to_bits();
        words[16..18].copy_from_slice(&self.size);
        let floats = [self.undirected, self.share, self.sky, self.far, self.hold_by, self.once];
        words[18..24].copy_from_slice(&floats.map(f32::to_bits));
        words
    }

    /// `stencil`: whether there is one.
    fn rest(&self, stencil: bool) -> [u32; REST] {
        let flags = u32::from(self.camera.is_some()) | u32::from(stencil) << 1 | u32::from(self.map.is_some()) << 2;
        // (The map goes by the camera of the last upscaler dispatch.)
        let last = crate::rtproxy::eye().map(|e| e.1);
        let [x, y, z] = match (&self.camera, last) {
            (Some(c), Some(last)) if self.map.is_some() => std::array::from_fn(|k| c.eye[k] - last[k]),
            _ => [0.0; 3],
        };
        [self.beyond.to_bits(), self.turn, flags, self.night.to_bits(), x.to_bits(), y.to_bits(), z.to_bits()]
    }
}

pub(crate) struct Passes {
    root: ID3D12RootSignature,
    see: ID3D12PipelineState,
    beyond: ID3D12PipelineState,
    remember: ID3D12PipelineState,
    surround: ID3D12PipelineState,
    settle: ID3D12PipelineState,
    glow: ID3D12PipelineState,
    reflect: ID3D12PipelineState,
    judge: ID3D12PipelineState,
    /// `None`: it did not compile (the others stand all the same).
    measured: Option<ID3D12PipelineState>,
    pub(crate) memory: ID3D12Resource,
    sides: u64,
}

/// In order: `Set` b0, t0 to t2, u0, u1 to u4, t3.
fn make_root(device: &ID3D12Device) -> windows::core::Result<ID3D12RootSignature> {
    use crate::ambient::{one, table};
    use crate::host::{root_param_constants, root_param_descriptor, root_signature_from_params};
    let (depth, image) = (one(D3D12_DESCRIPTOR_RANGE_TYPE_SRV), one(D3D12_DESCRIPTOR_RANGE_TYPE_UAV));
    let rays = D3D12_DESCRIPTOR_RANGE { BaseShaderRegister: 1, ..depth };
    let stencil = D3D12_DESCRIPTOR_RANGE { BaseShaderRegister: 2, ..depth };
    let uav = |n| root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, n);
    root_signature_from_params(device, &[
        root_param_constants(0, (WORDS + REST) as u32),
        table(&depth),
        table(&rays),
        table(&stencil),
        table(&image),
        uav(1),
        uav(2),
        uav(3),
        uav(4),
        root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_SRV, 3),
    ])
}

pub(crate) fn make(device: &ID3D12Device, buffer: impl Fn(u64) -> Option<ID3D12Resource>) -> windows::core::Result<Passes> {
    make_with(device, sides(), buffer)
}

/// The text of a pass for so many directions a side.
fn source_of(part: &str, sides: u64) -> String {
    use larp_shader::emit::{VOXEL_CELL, VOXELS_X, VOXELS_Y, VOXELS_Z};
    // (As many texels of the picture for the same part of it.)
    let rays = if sides > 64 { 4 } else { 8 };
    let still = crate::rtproxy::STILL_AT;
    format!(
        "#define {part}\n#define SIDES {sides}\n#define RAYS_EACH {rays}\n#define MAP_CELL {VOXEL_CELL:?}\n#define MAP_STILL {still}\n\
         #define MAP_X {VOXELS_X}\n#define MAP_Y {VOXELS_Y}\n#define MAP_Z {VOXELS_Z}\n{SOURCE}"
    )
}

fn make_with(device: &ID3D12Device, sides: u64, buffer: impl Fn(u64) -> Option<ID3D12Resource>) -> windows::core::Result<Passes> {
    let root = make_root(device)?;
    let pipeline = |part: &str, entry| -> windows::core::Result<ID3D12PipelineState> {
        let code = crate::host::compile(&source_of(part, sides), entry, s!("cs_5_1"))?;
        // SAFETY: the root signature and the code live through the creation.
        unsafe {
            let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            };
            crate::host::own_pipeline(device, &desc)
        }
    };
    Ok(Passes {
        see: pipeline("SEE", s!("see"))?,
        beyond: pipeline("BEYOND", s!("beyond_it"))?,
        remember: pipeline("REMEMBER", s!("remember"))?,
        surround: pipeline("REMEMBER", s!("surround"))?,
        settle: pipeline("REMEMBER", s!("settle"))?,
        glow: pipeline("REMEMBER", s!("glow"))?,
        reflect: pipeline("REFLECT", s!("reflect_what_is_around"))?,
        judge: pipeline("REFLECT", s!("judge"))?,
        measured: pipeline("MEASURED", s!("measured"))
            .inspect_err(|e| tracing::warn!(error = %e, "a phone's screen keeps the light the title measured"))
            .ok(),
        memory: buffer(memory_bytes(sides)).ok_or_else(windows::core::Error::empty)?,
        root,
        sides,
    })
}

/// The views a pass may need, and our other buffers.
pub(crate) struct Bound<'a> {
    pub(crate) depth: Option<D3D12_GPU_DESCRIPTOR_HANDLE>,
    pub(crate) rays: Option<D3D12_GPU_DESCRIPTOR_HANDLE>,
    pub(crate) stencil: Option<D3D12_GPU_DESCRIPTOR_HANDLE>,
    pub(crate) image: Option<D3D12_GPU_DESCRIPTOR_HANDLE>,
    pub(crate) cells: &'a ID3D12Resource,
    pub(crate) points: &'a ID3D12Resource,
}

fn uav_barrier(l: &ID3D12GraphicsCommandList) {
    let barrier = D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() };
    // SAFETY: an open list; the barrier names no resource.
    unsafe { l.ResourceBarrier(&[barrier]) };
}

impl Passes {
    fn begin(&self, l: &ID3D12GraphicsCommandList, given: &Given, bound: &Bound) {
        let (words, rest) = (given.words(), given.rest(bound.stencil.is_some()));
        // SAFETY: an open list with the heap of the views set; live buffers.
        unsafe {
            uav_barrier(l);
            l.SetComputeRootSignature(&self.root);
            l.SetComputeRoot32BitConstants(0, WORDS as u32, words.as_ptr().cast(), 0);
            l.SetComputeRoot32BitConstants(0, REST as u32, rest.as_ptr().cast(), WORDS as u32);
            // (Without a stencil the shader does not use it, but the compiler may still read it: another view
            // stands there, since a table must not be left unset.)
            let stencil = bound.stencil.or(bound.depth).or(bound.rays);
            for (n, view) in [bound.depth, bound.rays, stencil, bound.image].into_iter().enumerate() {
                if let Some(view) = view {
                    l.SetComputeRootDescriptorTable(1 + n as u32, view);
                }
            }
            for (n, b) in [bound.cells, bound.points, &self.memory].into_iter().enumerate() {
                l.SetComputeRootUnorderedAccessView(5 + n as u32, b.GetGPUVirtualAddress());
            }
            // (Its buffers are never released; without one the shader does not ask.)
            l.SetComputeRootShaderResourceView(9, given.map.unwrap_or(bound.points.GetGPUVirtualAddress()));
        }
    }

    fn run(&self, l: &ID3D12GraphicsCommandList, pso: &ID3D12PipelineState, [x, y]: [u32; 2]) {
        // SAFETY: an open list after [`Passes::begin`].
        unsafe {
            crate::pipeline::host::set_own_pipeline(l, pso);
            l.Dispatch(x, y, 1);
        }
    }

    /// Before the cells are placed: the camera and how far off the picture is, and what is not in it as
    /// more cells. (Without a camera: that there is none.)
    pub(crate) fn look(&self, l: &ID3D12GraphicsCommandList, given: &Given, bound: &Bound) {
        self.begin(l, given, bound);
        self.run(l, &self.see, [10, 23]);
        uav_barrier(l);
        self.run(l, &self.beyond, [PATCHES.div_ceil(64) as u32, 1]);
        uav_barrier(l);
    }

    /// After the mean of the light the picture sends out.
    pub(crate) fn remember(&self, l: &ID3D12GraphicsCommandList, given: &Given, bound: &Bound) {
        let all = (self.sides * self.sides).div_ceil(64) as u32;
        self.begin(l, given, bound);
        self.run(l, &self.remember, [all, 1]);
        uav_barrier(l);
        self.run(l, &self.surround, [all, 1]);
        self.run(l, &self.settle, [PATCHES.div_ceil(64) as u32, 1]);
        uav_barrier(l);
        self.run(l, &self.glow, [PATCHES.div_ceil(16) as u32, 1]);
        uav_barrier(l);
    }

    /// Each texel of the reflections' image (of `size`).
    pub(crate) fn reflect(&self, l: &ID3D12GraphicsCommandList, given: &Given, bound: &Bound, size: [u32; 2]) {
        self.begin(l, given, bound);
        self.run(l, &self.reflect, size.map(|s| s.div_ceil(8)));
        uav_barrier(l);
        self.run(l, &self.judge, [1, 1]);
        uav_barrier(l);
    }

    pub(crate) fn measure(&self, l: &ID3D12GraphicsCommandList, words: [u32; 3], bound: &Bound, places: u64) -> bool {
        let Some(pso) = &self.measured else { return false };
        let [count, least, past] = words.map(f32::from_bits);
        let given = Given { size: [count.to_bits(), 1], share: least, beyond: past, ..Default::default() };
        self.begin(l, &given, bound);
        // SAFETY: an open list; the buffer the title's program just wrote, which the list holds.
        unsafe { l.SetComputeRootUnorderedAccessView(8, places) };
        self.run(l, pso, [count.to_bits().div_ceil(32), 1]);
        uav_barrier(l);
        true
    }
}

/// What the stand-in tells the passes of this frame.
pub(crate) fn given(views: &crate::ambient::Views, hold_by: f32, once: f32, dt: f32, turn: u32) -> Given {
    Given { camera: views.camera, size: views.depth_size, dt, turn, hold_by, once, beyond: light(), ..Default::default() }
}

/// Whether reflections take what is around, by these views.
pub(crate) fn shines(views: &crate::ambient::Views) -> Option<(Camera, D3D12_GPU_DESCRIPTOR_HANDLE)> {
    shine().then_some(())?;
    Some((views.camera?, views.rays?))
}

// ---- The light the title measures at places ----

/// The program that measures it, and where it writes: root parameter and place in its table, in dwords. How
/// many places there are is its first root constant.
pub(crate) const MEASURES: &str = "b957ea3d24638c72";
pub(crate) const MEASURED: (u8, u32) = (1, 24);
/// The bytes of one place's light, and by how much more than the light around it is lit: with less a
/// phone's screen is dark.
const MEASURED_BYTES: u64 = 56;
const MEASURED_TIMES: f32 = 3.0;
/// The part of the light around that such a place has at night. Not all of it: lamps of the title go by
/// the same places, and are off where it is light. The light around is the picture's mean, with the lamps
/// in it, so at night a lamp would put itself out by it.
const AT_NIGHT: f32 = 0.125;
/// And by day, when lamps are off anyway: a place out of doors has the sun and the sky, which the light
/// around, sent out by what they fall on, is a small part of.
const BY_DAY: f32 = 10.0;

/// How many times the light around a place has at the least at this hour. Between day and night it goes by
/// the same factor each minute. (Without an hour it is night.)
fn part_measured(hour: Option<f32>) -> f32 {
    let day = hour.map_or(0.0, |h| (h - 6.0).min(20.0 - h).clamp(0.0, 1.0));
    AT_NIGHT * (BY_DAY / AT_NIGHT).powf(day)
}

/// For how long what we gave a place before the hour lowered it is told from the title's own light: the
/// title mixes it into what it measures next, so that after a jump of the clock lamps stayed off.
const PAST_FOR: Duration = Duration::from_secs(1);

/// The greatest [`part_measured`] of the last one to two [`PAST_FOR`].
struct Past {
    since: Option<Instant>,
    before: f32,
    most: f32,
}

static PAST: Mutex<Past> = Mutex::new(Past::NONE);

impl Past {
    const NONE: Past = Past { since: None, before: 0.0, most: 0.0 };

    /// The part is `part` at `at`: up to how many times the light around may be of an earlier one; 0 where
    /// none was greater.
    fn over(&mut self, part: f32, at: Instant) -> f32 {
        if self.since.is_none_or(|since| at.duration_since(since) >= PAST_FOR) {
            *self = Past { since: Some(at), before: self.most, most: part };
        }
        self.most = self.most.max(part);
        let over = self.before.max(self.most) - part;
        // (Twice as far over it: the light around goes down after a jump of the clock too, but slowly.)
        if over > 0.0 { part + 2.0 * over } else { 0.0 }
    }
}

fn measured_words(count: u32, level: f32, hour: Option<f32>, past: &mut Past, at: Instant) -> [u32; 3] {
    let (part, by) = (part_measured(hour), level * MEASURED_TIMES);
    [count, (by * part).to_bits(), (by * past.over(part, at)).to_bits()]
}

/// After the program that measures light at `count` places: each has no less than a part of the light
/// around, by the hour. `places`: where its output is on the card, and its bytes.
pub(crate) fn measure(list: &HostList, pass: &Passes, cells: &ID3D12Resource, points: &ID3D12Resource, level: f32, count: u32, places: (u64, u64)) -> bool {
    let count = count.min((places.1 / MEASURED_BYTES).min(1 << 16) as u32);
    if count == 0 || !places.0.is_multiple_of(4) || level <= 0.0 {
        return false;
    }
    let words = measured_words(count, level, hour::now(), &mut PAST.lock().unwrap_or_else(|e| e.into_inner()), Instant::now());
    for b in [cells, points, &pass.memory] {
        list.keep(b);
    }
    crate::cardzones::own(list, "layer: the light measured at places");
    pass.measure(&list.list, words, &Bound { depth: None, rays: None, stencil: None, image: None, cells, points }, places.0)
}

/// The hour of the title's day, read where the title keeps its clock.
pub(crate) mod hour {
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Where the clock is (0: not known).
    static CLOCK: AtomicUsize = AtomicUsize::new(0);

    /// The part of the title's clock that is read: the day of the week, the day, the month and the year,
    /// then the time.
    #[repr(C)]
    struct Clock {
        date: [i32; 4],
        hour: i32,
        minute: i32,
    }

    /// The title's clock is at `at`.
    ///
    /// # Safety
    /// `at` is the clock of the title's image, which stays mapped for the run.
    pub unsafe fn title_clock_at(at: usize) {
        CLOCK.store(at, Ordering::Release);
    }

    /// The hour, 13.5 at half past one in the afternoon; `None` before the title has a time.
    pub(crate) fn now() -> Option<f32> {
        let at = CLOCK.load(Ordering::Acquire);
        if at == 0 {
            return None;
        }
        // SAFETY: by [`title_clock_at`]. The title's threads write it: each part is read once, and one that
        // is a moment older than the other is an hour as good.
        let (year, hour, minute) = unsafe {
            let clock = at as *const Clock;
            ((&raw const (*clock).date[3]).read_volatile(), (&raw const (*clock).hour).read_volatile(), (&raw const (*clock).minute).read_volatile())
        };
        of(year, hour, minute)
    }

    pub(super) fn of(year: i32, hour: i32, minute: i32) -> Option<f32> {
        ((1970..2600).contains(&year) && (0..24).contains(&hour) && (0..60).contains(&minute)).then(|| hour as f32 + minute as f32 / 60.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_passes_compile() {
        for (part, entry) in [
            ("SEE", s!("see")),
            ("BEYOND", s!("beyond_it")),
            ("REMEMBER", s!("remember")),
            ("REMEMBER", s!("surround")),
            ("REMEMBER", s!("settle")),
            ("REMEMBER", s!("glow")),
            ("REFLECT", s!("reflect_what_is_around")),
            ("REFLECT", s!("judge")),
            ("MEASURED", s!("measured")),
        ] {
            for sides in [32, 128] {
                let code = crate::host::compile(&source_of(part, sides), entry, s!("cs_5_1"));
                assert!(code.is_ok(), "{part}: {:?}", code.err());
            }
        }
    }

    #[test]
    fn the_cameras_constants_are_a_camera() {
        let mut words = [0f32; 120];
        // Looking along +y, z up.
        let (right, up, back) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
        for (c, axis) in [right, up, back].iter().enumerate() {
            for r in 0..3 {
                words[r * 4 + c] = axis[r];
                words[32 + c * 4 + r] = axis[r];
            }
        }
        (words[15], words[47]) = (1.0, 1.0);
        (words[16], words[21], words[27], words[30]) = (1.25, 2.0, -1.0, 0.1);
        words[48..51].copy_from_slice(&[-10.0, -20.0, -3.0]);
        let bytes: [u8; 480] = std::array::from_fn(|i| words[i / 4].to_le_bytes()[i % 4]);
        let found = Camera::of_bytes(&bytes).unwrap();
        assert_eq!(found, Camera { axes: [right, up, back], near: 0.1, half: [0.8, 0.5], eye: [10.0, 20.0, 3.0] });
        assert_eq!(Camera::of_bytes(&[0; 480]), None);
        let given = Given { camera: Some(found), size: [640, 360], dt: 0.5, ..Default::default() }.words();
        assert_eq!(given[..4], [1.0f32, 0.0, 0.0, 0.1].map(f32::to_bits));
        assert_eq!(given[12..18], [10.0f32.to_bits(), 20.0f32.to_bits(), 3.0f32.to_bits(), 0.5f32.to_bits(), 640, 360]);
    }

    #[test]
    fn what_is_not_in_the_picture_counts_as_asked() {
        assert_eq!(light_of(None), DEFAULT_LIGHT);
        assert_eq!(light_of(Some("0")), 0.0);
        assert_eq!(light_of(Some(" 0.25 ")), 0.25);
        assert_eq!(light_of(Some("9")), 1.0);
        assert_eq!(light_of(Some("NaN")), DEFAULT_LIGHT);
    }

    #[test]
    fn cars_keep_light_at_night_alone() {
        for (hour, night) in [(None, 0.0), (Some(13.0), 0.0), (Some(0.5), 1.0), (Some(23.0), 1.0), (Some(6.0), 0.5), (Some(20.0), 0.5)] {
            assert!((night_at(hour) - night).abs() < 1e-5, "{hour:?}");
        }
        assert_eq!([None, Some("0"), Some("off"), Some("0.5"), Some("x")].map(night_cars_of), [1.0, 0.0, 0.0, 0.5, 1.0]);
        assert_eq!(night_cars(Some(1.0)), 0.0, "no clock here");
    }

    #[test]
    fn measured_places_go_by_the_hour() {
        for (hour, part) in [(None, 0.125), (Some(2.0), 0.125), (Some(13.0), 10.0), (Some(22.0), 0.125)] {
            assert!((part_measured(hour) - part).abs() < 1e-5, "{hour:?}");
        }
        let dawn = part_measured(Some(6.5));
        assert!(dawn > 0.125 && dawn < 10.0);
        // From noon to midnight at once: what we gave at noon is told from the title's for a while.
        let (mut past, start) = (Past::NONE, Instant::now());
        assert_eq!(past.over(10.0, start), 0.0);
        assert!(past.over(0.125, start + Duration::from_millis(500)) > 10.0);
        past.over(0.125, start + Duration::from_millis(1100));
        past.over(0.125, start + Duration::from_millis(2200));
        assert_eq!(past.over(0.125, start + Duration::from_millis(3300)), 0.0);
        assert_eq!(hour::of(2026, 13, 30), Some(13.5));
        for (year, hour, minute) in [(0, 0, 0), (2026, 24, 0), (2026, 3, 60)] {
            assert_eq!(hour::of(year, hour, minute), None);
        }
        assert_eq!(hour::now(), None, "no title's clock in the tests");
    }
}
