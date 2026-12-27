//! A drive drawn by the CPU, with its true depth and motion vectors, generated to by AMD's
//! runtime through [`Context`] and compared with the true picture half a frame earlier.
//!
//! A car keeps its place on the screen while the road runs out from under it. The road just
//! below its bumper was hidden the frame before: a generated picture that takes it from there
//! shows a second bumper on the road.
//!
//! `LARP_FSR_PATH=<folder> LARP_LAB_OUT=<folder> cargo test -p larp-gpu --release -- --ignored fsrfg::lab --nocapture`
//!
//! `LARP_LAB_RUNS=<n>` makes each drive `n` times for its times on the card.

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_EFFECT_FLIP_DISCARD,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIFactory2,
};
use windows::core::Interface;

use super::{Context, Frame, flags};

const SIZE: [usize; 2] = [1920, 1080];
const RENDER: [usize; 2] = [1120, 624];
const FOV: f32 = 0.87;
const EYE: f32 = 2.1;
const PITCH: f32 = -0.2;
/// The car about the camera: least and most corners, metres.
const CAR: [[f32; 3]; 2] = [[-0.95, 0.3, 5.0], [0.95, 1.45, 9.4]];
/// The one that comes the other way, half a frame before the last.
const OTHER: [[f32; 3]; 2] = [[-4.4, 0.3, 8.0], [-2.5, 1.45, 12.4]];
const FRAMES: usize = 14;

/// One way to draw the drive and to describe it to the runtime.
#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    /// Metres a frame.
    speed: f32,
    /// Radians a frame the camera turns to the right.
    turn: f32,
    /// Metres a frame another car comes the other way, if one does.
    oncoming: Option<f32>,
    /// A dashboard close to the camera, and a map drawn over the picture: both keep their place.
    fixed: bool,
    shadow: bool,
    inverted: bool,
    /// The flag says the other order of depth than the texture has.
    wrong_order: bool,
    planes: [f32; 2],
    /// The car's vectors are those of a still world.
    car_as_world: bool,
    /// The depth and vectors are those of the frame before.
    late: bool,
    jitter: bool,
    /// With the depth of the frame before ([`super::prior`]).
    prior: bool,
    /// By our own generator ([`super::own`]).
    own: bool,
}

const BASE: Case = Case {
    name: "as given",
    speed: 1.0,
    turn: 0.0,
    oncoming: None,
    fixed: false,
    shadow: true,
    inverted: true,
    wrong_order: false,
    planes: [10000.0, 0.1],
    car_as_world: false,
    late: false,
    jitter: true,
    prior: true,
    own: false,
};

const CASES: &[Case] = &[
    BASE,
    Case { name: "depth as drawn", prior: false, ..BASE },
    Case { name: "slow, depth as drawn", speed: 0.3, prior: false, ..BASE },
    Case { name: "fast, depth as drawn", speed: 1.6, prior: false, ..BASE },
    Case { name: "own", own: true, ..BASE },
    Case { name: "own, slow", speed: 0.3, own: true, ..BASE },
    Case { name: "own, fast", speed: 1.6, own: true, ..BASE },
    Case { name: "own, no jitter", jitter: false, own: true, ..BASE },
    Case { name: "own, not inverted", inverted: false, own: true, ..BASE },
    Case { name: "own, turning", turn: 0.03, own: true, ..BASE },
    Case { name: "own, turning in place", speed: 0.0, turn: 0.03, own: true, ..BASE },
    Case { name: "own, oncoming", oncoming: Some(0.8), own: true, ..BASE },
    Case { name: "own, backwards", speed: -0.5, own: true, ..BASE },
    Case { name: "own, fixed", turn: 0.03, fixed: true, own: true, ..BASE },
    Case { name: "turning", turn: 0.03, ..BASE },
    Case { name: "oncoming", oncoming: Some(0.8), ..BASE },
    Case { name: "slow", speed: 0.3, ..BASE },
    Case { name: "fast", speed: 1.6, ..BASE },
    Case { name: "no shadow", shadow: false, ..BASE },
    Case { name: "no jitter", jitter: false, ..BASE },
    Case { name: "planes near first", planes: [0.1, 10000.0], ..BASE },
    Case { name: "near 0.02", planes: [10000.0, 0.02], ..BASE },
    Case { name: "depth not inverted", inverted: false, ..BASE },
    Case { name: "wrong depth order", wrong_order: true, ..BASE },
    Case { name: "car vectors of the world", car_as_world: true, ..BASE },
    Case { name: "inputs a frame late", late: true, ..BASE },
];

fn noise(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    ((h ^ (h >> 13)) & 0xffff) as f32 / 65535.0
}

fn grain(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let at = |dx: i32, dy: i32| noise(ix as i32 + dx, iy as i32 + dy);
    let row = |dy: i32| at(0, dy) * (1.0 - fx) + at(1, dy) * fx;
    row(0) * (1.0 - fy) + row(1) * fy
}

struct Hit {
    /// Distance along the view, metres.
    depth: f32,
    /// About the camera.
    at: [f32; 3],
    /// Metres a frame it moves down the road.
    speed: f32,
    /// Goes and turns with the camera.
    fixed: bool,
    colour: [f32; 3],
}

/// Parts of the picture that keep their place, across and down.
const DASHBOARD: [std::ops::Range<f32>; 2] = [0.62..0.98, 0.8..1.0];
const MAP: [std::ops::Range<f32>; 2] = [0.03..0.2, 0.7..0.95];

/// What is drawn on them: lines and patches.
fn marks(uv: [f32; 2]) -> [f32; 3] {
    let line = |v: f32| v.rem_euclid(0.02) < 0.003;
    if line(uv[0]) || line(uv[1]) { [0.9, 0.85, 0.3] } else { [0.1 + 0.3 * grain(uv[0] * 40.0, uv[1] * 40.0); 3] }
}

/// `p` as the camera of `frame` turns it, from its own axes to the road's.
fn turned(case: &Case, frame: f32, [x, y, z]: [f32; 3]) -> [f32; 3] {
    let (s, c) = (case.turn * (frame - (FRAMES as f32 - 1.5))).sin_cos();
    [x * c + z * s, y, z * c - x * s]
}

/// The ray through `uv` of the camera of `frame`.
fn trace(uv: [f32; 2], case: &Case, frame: f32, shadow: bool) -> Hit {
    let z = frame * case.speed;
    let tan = (FOV / 2.0).tan();
    let (vx, vy) = ((uv[0] * 2.0 - 1.0) * tan * SIZE[0] as f32 / SIZE[1] as f32, (1.0 - uv[1] * 2.0) * tan);
    let (s, c) = PITCH.sin_cos();
    let dir = turned(case, frame, [vx, vy * c + s, c - vy * s]);
    let point = |t: f32| [dir[0] * t, EYE + dir[1] * t, dir[2] * t];
    let mut best = Hit { depth: 4000.0, at: point(4000.0), speed: 0.0, fixed: false, colour: [0.55, 0.7, 0.9] };
    if dir[1] < 0.0 {
        let t = -EYE / dir[1];
        let at = point(t);
        let (x, w) = (at[0], at[2] + z);
        let mut g = 0.28 + 0.16 * grain(x * 24.0, w * 24.0) + 0.1 * grain(x * 3.0, w * 3.0);
        if (x.abs() - 1.9).abs() < 0.07 && w.rem_euclid(9.0) < 3.0 {
            g = 0.85;
        }
        if shadow && x.abs() < 1.05 && at[2] > CAR[0][2] - 0.15 && at[2] < CAR[1][2] {
            g *= 0.3;
        }
        if t < best.depth {
            best = Hit { depth: t, at, speed: 0.0, fixed: false, colour: [g, g * 0.97, g * 0.92] };
        }
    }
    for side in [-9.0f32, 9.0] {
        let t = side / dir[0];
        let at = point(t);
        if t > 0.0 && t < best.depth && at[1] > 0.0 && at[1] < 9.0 {
            let w = at[2] + z;
            let lit = if w.rem_euclid(4.0) < 1.6 && at[1].rem_euclid(3.0) > 1.2 { 0.2 } else { 0.6 };
            let g = lit + 0.2 * grain(w * 6.0, at[1] * 6.0);
            best = Hit { depth: t, at, speed: 0.0, fixed: false, colour: [g, g * 0.8, g * 0.6] };
        }
    }
    if case.fixed && DASHBOARD.iter().zip(uv).all(|(range, v)| range.contains(&v)) {
        return Hit { depth: 0.7, at: point(0.7), speed: 0.0, fixed: true, colour: marks(uv) };
    }
    let origin = [0.0, EYE, 0.0];
    let other = case.oncoming.map(|speed| (OTHER, -speed, (FRAMES as f32 - 1.5 - frame) * (speed + case.speed)));
    for ([least, most], speed, ahead) in [(CAR, case.speed, 0.0)].into_iter().chain(other) {
        let (mut near, mut far, mut face) = (0.0f32, f32::MAX, 0);
        for a in 0..3 {
            let from = origin[a] - [0.0, 0.0, ahead][a];
            let (p, q) = ((least[a] - from) / dir[a], (most[a] - from) / dir[a]);
            if p.min(q) > near {
                (near, face) = (p.min(q), a);
            }
            far = far.min(p.max(q));
        }
        if near < far && near > 0.0 && near < best.depth {
            let at = point(near);
            let across = at[0] - (least[0] + most[0]) / 2.0;
            let mut colour = [[0.62, 0.63, 0.66], [0.78, 0.8, 0.82], [0.88, 0.88, 0.86]][face];
            if face == 2 {
                if across.abs() < 0.26 && (at[1] - 0.8).abs() < 0.08 {
                    colour = if (across * 40.0).rem_euclid(2.0) < 1.0 { [0.1, 0.1, 0.4] } else { [0.9, 0.95, 0.9] };
                } else if across.abs() > 0.65 && (at[1] - 0.95).abs() < 0.12 {
                    colour = [0.8, 0.08, 0.08];
                }
            }
            best = Hit { depth: near, at, speed, fixed: false, colour };
        }
    }
    best
}

/// Where a point about the camera of `frame` is on the screen.
fn project(p: [f32; 3], case: &Case, frame: f32) -> [f32; 2] {
    // Turned back into the camera's axes.
    let p = turned(&Case { turn: -case.turn, ..*case }, frame, p);
    let tan = (FOV / 2.0).tan();
    let (s, c) = PITCH.sin_cos();
    let (y, z) = (p[1] - EYE, p[2]);
    let (vy, vz) = (y * c - z * s, y * s + z * c);
    let aspect = SIZE[0] as f32 / SIZE[1] as f32;
    [(p[0] / vz / tan / aspect + 1.0) / 2.0, (1.0 - vy / vz / tan) / 2.0]
}

/// Runs `texel` over a picture of `size`, on every core.
fn draw<T: Copy + Default + Send>(size: [usize; 2], texel: impl Fn(usize, usize) -> T + Sync) -> Vec<T> {
    let mut out = vec![T::default(); size[0] * size[1]];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let rows = size[1].div_ceil(threads);
    std::thread::scope(|scope| {
        for (part, texels) in out.chunks_mut(rows * size[0]).enumerate() {
            let texel = &texel;
            scope.spawn(move || {
                for (i, t) in texels.iter_mut().enumerate() {
                    *t = texel(i % size[0], part * rows + i / size[0]);
                }
            });
        }
    });
    out
}

fn picture(case: &Case, frame: f32) -> Vec<[u8; 4]> {
    draw(SIZE, |x, y| {
        let mut sum = [0.0f32; 3];
        for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
            let uv = [(x as f32 + dx) / SIZE[0] as f32, (y as f32 + dy) / SIZE[1] as f32];
            let map = case.fixed && MAP.iter().zip(uv).all(|(range, v)| range.contains(&v));
            let colour = if map { marks(uv) } else { trace(uv, case, frame, case.shadow).colour };
            for (s, c) in sum.iter_mut().zip(colour) {
                *s += c / 4.0;
            }
        }
        let [r, g, b] = sum.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
        [r, g, b, 255]
    })
}

fn halton(mut i: u32, base: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= base as f32;
        r += f * (i % base) as f32;
        i /= base;
    }
    r
}

fn jitter(case: &Case, frame: usize) -> [f32; 2] {
    if !case.jitter {
        return [0.0; 2];
    }
    let i = frame as u32 % 24 + 1;
    [halton(i, 2) - 0.5, halton(i, 3) - 0.5]
}

/// The depth and the vectors (to the frame before, in parts of the picture) of a frame.
fn inputs(case: &Case, frame: usize) -> (Vec<f32>, Vec<[f32; 2]>) {
    let [jx, jy] = jitter(case, frame);
    let frame = frame as f32;
    let (near, far) = (case.planes[0].min(case.planes[1]), case.planes[0].max(case.planes[1]));
    let both = draw(RENDER, |x, y| {
        let uv = [(x as f32 + 0.5 - jx) / RENDER[0] as f32, (y as f32 + 0.5 - jy) / RENDER[1] as f32];
        let hit = trace(uv, case, frame, false);
        let inverted = near * (far / hit.depth - 1.0) / (far - near);
        let depth = if case.inverted { inverted } else { 1.0 - inverted };
        let mut before = hit.at;
        before[2] += if case.car_as_world { case.speed } else { case.speed - hit.speed };
        let there = if hit.fixed { uv } else { project(before, case, frame - 1.0) };
        [depth, there[0] - uv[0], there[1] - uv[1]]
    });
    (both.iter().map(|t| t[0]).collect(), both.iter().map(|t| [t[1], t[2]]).collect())
}

struct Rig {
    device: ID3D12Device,
    queue: ID3D12CommandQueue,
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    fence: ID3D12Fence,
    done: u64,
    held: Vec<ID3D12Resource>,
    /// The card's clock before and after a generation, and where it is read.
    clock: ID3D12QueryHeap,
    ticks: ID3D12Resource,
}

fn texture_desc(size: [usize; 2], format: DXGI_FORMAT, flags: D3D12_RESOURCE_FLAGS) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: size[0] as u64,
        Height: size[1] as u32,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: flags,
        ..Default::default()
    }
}

fn barrier(texture: &ID3D12Resource, from: D3D12_RESOURCE_STATES, to: D3D12_RESOURCE_STATES) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                // SAFETY: the texture outlives the call that reads the barrier.
                pResource: unsafe { std::mem::transmute_copy(texture) },
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: from,
                StateAfter: to,
            }),
        },
        ..Default::default()
    }
}

fn placed(buffer: &ID3D12Resource, size: [usize; 2], format: DXGI_FORMAT, pitch: usize) -> D3D12_TEXTURE_COPY_LOCATION {
    D3D12_TEXTURE_COPY_LOCATION {
        // SAFETY: the buffer outlives the call that reads the location.
        pResource: unsafe { std::mem::transmute_copy(buffer) },
        Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
            PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                Offset: 0,
                Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                    Format: format,
                    Width: size[0] as u32,
                    Height: size[1] as u32,
                    Depth: 1,
                    RowPitch: pitch as u32,
                },
            },
        },
    }
}

fn whole(texture: &ID3D12Resource) -> D3D12_TEXTURE_COPY_LOCATION {
    D3D12_TEXTURE_COPY_LOCATION {
        // SAFETY: the texture outlives the call that reads the location.
        pResource: unsafe { std::mem::transmute_copy(texture) },
        Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
    }
}

const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;

fn resource(device: &ID3D12Device, heap: D3D12_HEAP_TYPE, desc: &D3D12_RESOURCE_DESC, state: D3D12_RESOURCE_STATES) -> ID3D12Resource {
    let mut made = None;
    let heap = D3D12_HEAP_PROPERTIES { Type: heap, ..Default::default() };
    // SAFETY: a plain creation.
    unsafe { device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, desc, state, None, &mut made) }.unwrap();
    made.unwrap()
}

fn buffer(device: &ID3D12Device, heap: D3D12_HEAP_TYPE, bytes: usize, state: D3D12_RESOURCE_STATES) -> ID3D12Resource {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: bytes as u64,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    resource(device, heap, &desc, state)
}

impl Rig {
    fn new(device: ID3D12Device) -> Rig {
        // SAFETY: plain creations.
        unsafe {
            let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
            let queue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: kind, ..Default::default() }).unwrap();
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind).unwrap();
            let list = device.CreateCommandList(0, kind, &allocator, None).unwrap();
            let fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            let mut clock = None;
            let desc = D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0 };
            device.CreateQueryHeap(&desc, &mut clock).unwrap();
            let ticks = buffer(&device, D3D12_HEAP_TYPE_READBACK, 16, D3D12_RESOURCE_STATE_COPY_DEST);
            Rig { device, queue, allocator, list, fence, done: 0, held: Vec::new(), clock: clock.unwrap(), ticks }
        }
    }

    /// Notes the card's clock, before (0) or after (1) a generation.
    fn tick(&self, which: u32) {
        // SAFETY: an open list of ours and our own queries.
        unsafe {
            self.list.EndQuery(&self.clock, D3D12_QUERY_TYPE_TIMESTAMP, which);
            if which == 1 {
                self.list.ResolveQueryData(&self.clock, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &self.ticks, 0);
            }
        }
    }

    /// The milliseconds between the two clocks of the last run.
    fn between(&self) -> f64 {
        // SAFETY: a readback buffer of two numbers that the card has written.
        unsafe {
            let mut at = std::ptr::null_mut();
            self.ticks.Map(0, None, Some(&mut at)).unwrap();
            let [from, to] = *at.cast::<[u64; 2]>();
            self.ticks.Unmap(0, None);
            to.saturating_sub(from) as f64 * 1000.0 / self.queue.GetTimestampFrequency().unwrap() as f64
        }
    }

    /// Fills `texture`, in the state [`READ`], with `texels`.
    fn fill<T: Copy>(&mut self, texture: &ID3D12Resource, size: [usize; 2], format: DXGI_FORMAT, texels: &[T]) {
        let row = size[0] * size_of::<T>();
        let pitch = row.next_multiple_of(256);
        let up = buffer(&self.device, D3D12_HEAP_TYPE_UPLOAD, pitch * size[1], D3D12_RESOURCE_STATE_GENERIC_READ);
        assert_eq!(texels.len(), size[0] * size[1]);
        // SAFETY: a new upload buffer of `pitch * size[1]` bytes; an open list.
        unsafe {
            let mut at = std::ptr::null_mut();
            up.Map(0, None, Some(&mut at)).unwrap();
            for (y, texels) in texels.chunks_exact(size[0]).enumerate() {
                std::ptr::copy_nonoverlapping(texels.as_ptr().cast::<u8>(), at.cast::<u8>().add(y * pitch), row);
            }
            up.Unmap(0, None);
            self.list.ResourceBarrier(&[barrier(texture, READ, D3D12_RESOURCE_STATE_COPY_DEST)]);
            self.list.CopyTextureRegion(&whole(texture), 0, 0, 0, &placed(&up, size, format, pitch), None);
            self.list.ResourceBarrier(&[barrier(texture, D3D12_RESOURCE_STATE_COPY_DEST, READ)]);
        }
        self.held.push(up);
    }

    /// Runs the list and waits for it.
    fn run(&mut self) {
        // SAFETY: our own list, queue and fence.
        unsafe {
            self.list.Close().unwrap();
            self.queue.ExecuteCommandLists(&[Some(self.list.cast().unwrap())]);
            self.done += 1;
            self.queue.Signal(&self.fence, self.done).unwrap();
            self.fence.SetEventOnCompletion(self.done, windows::Win32::Foundation::HANDLE::default()).unwrap();
            self.device.GetDeviceRemovedReason().unwrap();
            self.allocator.Reset().unwrap();
            self.list.Reset(&self.allocator, None).unwrap();
        }
        self.held.clear();
    }

    /// The texels of `texture`, in the state of unordered access.
    fn read(&mut self, texture: &ID3D12Resource) -> Vec<[u8; 4]> {
        let pitch = (SIZE[0] * 4).next_multiple_of(256);
        let back = buffer(&self.device, D3D12_HEAP_TYPE_READBACK, pitch * SIZE[1], D3D12_RESOURCE_STATE_COPY_DEST);
        let (rest, from) = (D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE);
        // SAFETY: an open list; the buffer is read once the list has run.
        unsafe {
            self.list.ResourceBarrier(&[barrier(texture, rest, from)]);
            let to = placed(&back, SIZE, DXGI_FORMAT_R8G8B8A8_UNORM, pitch);
            self.list.CopyTextureRegion(&to, 0, 0, 0, &whole(texture), None);
            self.list.ResourceBarrier(&[barrier(texture, from, rest)]);
            self.run();
            let mut at = std::ptr::null_mut();
            back.Map(0, None, Some(&mut at)).unwrap();
            let bytes = std::slice::from_raw_parts(at.cast::<u8>(), pitch * SIZE[1]);
            let texels = bytes
                .chunks_exact(pitch)
                .flat_map(|row| row[..SIZE[0] * 4].as_chunks::<4>().0.iter().copied())
                .collect();
            back.Unmap(0, None);
            texels
        }
    }
}

fn save(name: &str, texels: &[[u8; 4]]) {
    let Ok(folder) = std::env::var("LARP_LAB_OUT") else { return };
    let mut file = Vec::with_capacity(54 + texels.len() * 4);
    file.extend_from_slice(b"BM");
    for v in [54 + texels.len() as u32 * 4, 0, 54, 40, SIZE[0] as u32, (-(SIZE[1] as i32)) as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
        file.extend_from_slice(&v.to_le_bytes());
    }
    file.extend(texels.iter().flat_map(|&[r, g, b, _]| [b, g, r, 255]));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(std::path::Path::new(&folder).join(format!("{}.bmp", name.replace(' ', "-"))), file).unwrap();
}

/// The mean difference of two pictures, 0 to 255, over the columns and rows given.
fn differ(a: &[[u8; 4]], b: &[[u8; 4]], x: std::ops::Range<usize>, y: std::ops::Range<usize>) -> f64 {
    let count = (x.len() * y.len() * 3) as f64;
    let mut sum = 0u64;
    for row in y {
        for i in row * SIZE[0] + x.start..row * SIZE[0] + x.end {
            sum += (0..3).map(|c| u64::from(a[i][c].abs_diff(b[i][c]))).sum::<u64>();
        }
    }
    sum as f64 / count
}

/// The generated pictures of `case`: the last one's differences from the true one on the road
/// just below the bumper, on the car's back and over the whole picture; and the card's
/// milliseconds for each generation that had a frame before it, in their order.
fn drive(rig: &mut Rig, swap_chain: *mut std::ffi::c_void, case: &Case) -> ([f64; 3], Vec<f64>) {
    let format = DXGI_FORMAT_R8G8B8A8_UNORM;
    let read = |size, format| resource(&rig.device, D3D12_HEAP_TYPE_DEFAULT, &texture_desc(size, format, D3D12_RESOURCE_FLAG_NONE), READ);
    let shown = read(SIZE, format);
    let depth = read(RENDER, DXGI_FORMAT_R32_FLOAT);
    let vectors = read(RENDER, DXGI_FORMAT_R32G32_FLOAT);
    let output = resource(
        &rig.device,
        D3D12_HEAP_TYPE_DEFAULT,
        &texture_desc(SIZE, format, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS),
        D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
    );
    let (size, render) = (SIZE.map(|v| v as u32), RENDER.map(|v| v as u32));
    let make = if case.own { Context::own } else { Context::make };
    let context = make(size, format, render, flags(case.inverted != case.wrong_order, false, false, format)).unwrap();
    println!("  {}", context.provider);
    let mut took = Vec::with_capacity(FRAMES - 1);
    for frame in 0..FRAMES {
        rig.fill(&shown, SIZE, format, &picture(case, frame as f32));
        let (d, v) = inputs(case, if case.late { frame.saturating_sub(1) } else { frame });
        rig.fill(&depth, RENDER, DXGI_FORMAT_R32_FLOAT, &d);
        rig.fill(&vectors, RENDER, DXGI_FORMAT_R32G32_FLOAT, &v);
        rig.run();
        let (s, c) = PITCH.sin_cos();
        rig.tick(0);
        context
            .generate(&rig.list, &Frame {
                hudless: None,
                swap_chain,
                depth: &depth,
                vectors: &vectors,
                picture: &shown,
                output: &output,
                size,
                format,
                render,
                jitter: jitter(case, frame),
                vectors_scale: RENDER.map(|v| v as f32),
                planes: case.planes,
                fov: FOV,
                frame_ms: 40.0,
                reset: frame == 0,
                prior_depth: case.prior,
                position: [0.0, EYE, frame as f32 * case.speed],
                up: turned(case, frame as f32, [0.0, c, -s]),
                right: turned(case, frame as f32, [1.0, 0.0, 0.0]),
                forward: turned(case, frame as f32, [0.0, s, c]),
            })
            .unwrap();
        rig.tick(1);
        rig.run();
        // The first has no frame before it.
        if frame > 0 {
            took.push(rig.between());
        }
    }
    let made = rig.read(&output);
    let truth = picture(case, FRAMES as f32 - 1.5);
    save(&format!("{}-made", case.name), &made);
    save(&format!("{}-true", case.name), &truth);
    let pixel = |p: [f32; 3]| [0, 1].map(|a| ((project(p, case, FRAMES as f32 - 1.5)[a] * SIZE[a] as f32).max(0.0) as usize).min(SIZE[a]));
    let [left, top] = pixel([CAR[0][0], CAR[1][1], CAR[0][2]]);
    let [right, bottom] = pixel([CAR[1][0], CAR[0][1], CAR[0][2]]);
    let differences = [
        differ(&made, &truth, left..right, bottom + 3..(bottom + 110).min(SIZE[1])),
        differ(&made, &truth, left..right, top..bottom - 3),
        differ(&made, &truth, 0..SIZE[0], 0..SIZE[1]),
    ];
    (differences, took)
}

/// The time that `share` of the times are not over (the nearest rank).
fn rank(times: &[f64], share: f64) -> f64 {
    let mut sorted = times.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted[((sorted.len() as f64 * share).ceil() as usize).clamp(1, sorted.len()) - 1]
}

#[test]
fn a_rank_is_one_of_the_times() {
    let times: Vec<f64> = (1..=20).rev().map(f64::from).collect();
    assert_eq!([0.0, 0.5, 0.95, 1.0].map(|share| rank(&times, share)), [1.0, 10.0, 19.0, 20.0]);
    assert_eq!(rank(&[3.0], 0.95), 3.0);
}

#[test]
#[ignore = "requires a D3D12 device and AMD's runtime (LARP_FSR_PATH)"]
fn the_road_behind_a_driven_car() {
    println!("{}", crate::ffx::prepare().unwrap());
    let host = crate::host::host().unwrap();
    let mut rig = Rig::new(host.device.cast().unwrap());
    // SAFETY: a swap chain without a window, kept until the test ends.
    let swap_chain = unsafe {
        let factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).unwrap();
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: SIZE[0] as u32,
            Height: SIZE[1] as u32,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            ..Default::default()
        };
        factory.CreateSwapChainForComposition(&rig.queue, &desc, None).unwrap()
    };
    // How often each drive is made again for its times; the pictures are the same each time.
    let runs = std::env::var("LARP_LAB_RUNS").ok().map_or(1, |v| v.trim().parse::<usize>().expect("LARP_LAB_RUNS: a number").max(1));
    println!("difference from the true picture: below the bumper, on the car, everywhere; ms: least, median, 95th percentile, most");
    for case in CASES {
        let ([below, car, all], mut took) = drive(&mut rig, swap_chain.as_raw(), case);
        for _ in 1..runs {
            took.extend(drive(&mut rig, swap_chain.as_raw(), case).1);
        }
        let [least, median, slow, most] = [0.0, 0.5, 0.95, 1.0].map(|share| rank(&took, share));
        println!("{:<28} {below:7.2} {car:7.2} {all:7.2} {least:6.2} {median:6.2} {slow:6.2} {most:6.2}  of {}", case.name, took.len());
        println!("  each: {}", took.iter().map(|ms| format!("{ms:.3}")).collect::<Vec<_>>().join(" "));
    }
}
