//! The passes of `crate::surround` on a card: a camera in a world made up here, turned and moved.

use super::*;
use crate::surround::{Bound, Camera, Given};

type V = [f32; 3];
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn add(a: V, b: V, by: f32) -> V {
    std::array::from_fn(|k| a[k] + by * b[k])
}
fn unit(a: V) -> V {
    a.map(|v| v / dot(a, a).sqrt())
}

/// A hall 16 m wide and long and 8 m high about the origin: the wall to the north green, to the south
/// red, to the east and west, above and below grey.
fn hall(eye: V, way: V) -> (f32, V) {
    walls([8.0, 8.0, 4.0], eye, way)
}
/// A small room of the same colours.
fn room(eye: V, way: V) -> (f32, V) {
    walls([3.0, 3.0, 1.5], eye, way)
}
fn walls(half: V, eye: V, way: V) -> (f32, V) {
    let (mut off, mut side) = (f32::MAX, 0);
    for (k, half) in half.into_iter().enumerate() {
        if way[k].abs() > 1e-6 {
            let t = (half * way[k].signum() - eye[k]) / way[k];
            if t < off {
                (off, side) = (t, k * 2 + usize::from(way[k] > 0.0));
            }
        }
    }
    (off, match side { 2 => [1.0, 0.1, 0.1], 3 => [0.1, 0.5, 0.1], _ => [0.1, 0.1, 0.1] })
}

/// Looking along the world's floor, `yaw` turned to the right from north (+y).
fn camera(eye: V, yaw: f32) -> Camera {
    let (s, c) = yaw.to_radians().sin_cos();
    Camera { axes: [[c, -s, 0.0], [0.0, 0.0, 1.0], [-s, -c, 0.0]], near: 0.1, half: [0.8, 0.45], eye }
}

/// A word of the title's rays: the normal.
fn word_of(n: V) -> u32 {
    let sum = n.iter().map(|v| v.abs()).sum::<f32>();
    let mut e = [n[0] / sum, n[1] / sum];
    if n[2] < 0.0 {
        let sign = |v: f32| if v >= 0.0 { 1.0 } else { -1.0 };
        e = [(1.0 - e[1].abs()) * sign(e[0]), (1.0 - e[0].abs()) * sign(e[1])];
    }
    let [x, y] = e.map(|v| ((v + 1.0) * 2047.5).round() as u32);
    x | y << 12
}

impl Rig {
    /// A stencil whose every texel is `value` (the stencil in its upper byte).
    fn show_stencil(&mut self, to: &ID3D12Resource, [w, h]: [u32; 2], value: u16) {
        let pitch = (w as usize * 2).next_multiple_of(256);
        let mut at = std::ptr::null_mut();
        // SAFETY: our idle upload buffer; an open list, a live texture.
        unsafe {
            self.up.Map(0, None, Some(&mut at)).unwrap();
            std::slice::from_raw_parts_mut(at.cast::<u16>(), pitch / 2 * h as usize).fill(value);
            self.up.Unmap(0, None);
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&self.up),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: DXGI_FORMAT_R8G8_UINT, Width: w, Height: h, Depth: 1, RowPitch: pitch as u32 },
                    },
                },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(to),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            self.list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
        }
        self.run();
    }
}

struct Around {
    rig: Rig,
    views: ID3D12DescriptorHeap,
    rays: ID3D12Resource,
    image: ID3D12Resource,
    turn: u32,
    beyond: f32,
    /// The size of the rays' image.
    size: [u32; 2],
    /// The map of what stands still, how much cars keep at night, and the stencil (0x42: all is a car).
    map: Option<ID3D12Resource>,
    night: f32,
    stencil: ID3D12Resource,
}

const DT: f32 = 1.0 / 30.0;

impl Around {
    fn new() -> Option<Self> {
        let rig = Rig::new()?;
        assert!(rig.pass.surround.is_some(), "the passes");
        let size = [W as u32 / 4, H as u32 / 4];
        let texture = |format, flags, state| {
            let desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D, Width: size[0].into(), Height: size[1], DepthOrArraySize: 1, MipLevels: 1,
                Format: format, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Flags: flags, ..Default::default()
            };
            let home = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
            let mut made: Option<ID3D12Resource> = None;
            // SAFETY: a plain creation.
            unsafe { rig.device.CreateCommittedResource(&home, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut made) }.unwrap();
            made.unwrap()
        };
        let rays = texture(DXGI_FORMAT_R32_UINT, D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_COMMON);
        let image = texture(DXGI_FORMAT_R11G11B10_FLOAT, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COMMON);
        let stencil = texture(DXGI_FORMAT_R8G8_UINT, D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_COMMON);
        // SAFETY: plain creations; the heap holds the five.
        let views: ID3D12DescriptorHeap = unsafe {
            rig.device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: 5, Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, NodeMask: 0,
            })
        }.unwrap();
        // SAFETY: as above.
        unsafe {
            let mut cpu = views.GetCPUDescriptorHandleForHeapStart();
            rig.device.CreateUnorderedAccessView(&rig.picture, None::<&ID3D12Resource>, None, cpu);
            cpu.ptr += rig.step as usize;
            rig.device.CreateShaderResourceView(&rig.depth, None, cpu);
            cpu.ptr += rig.step as usize;
            rig.device.CreateShaderResourceView(&rays, None, cpu);
            cpu.ptr += rig.step as usize;
            rig.device.CreateUnorderedAccessView(&image, None::<&ID3D12Resource>, None, cpu);
            cpu.ptr += rig.step as usize;
            rig.device.CreateShaderResourceView(&stencil, None, cpu);
        }
        Some(Around { rig, views, rays, image, turn: 0, beyond: 1.0, size, map: None, night: 0.0, stencil })
    }

    /// A frame: the picture of `world` is resolved and remembered.
    fn frame(&mut self, c: Camera, world: impl Fn(V, V) -> (f32, V)) {
        let ray = |x: usize, y: usize| {
            let n = [(x as f32 + 0.5) / W as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / H as f32 * 2.0];
            add(add(c.axes[2].map(|v| -v), c.axes[0], n[0] * c.half[0]), c.axes[1], n[1] * c.half[1])
        };
        let (picture, depth) = (self.rig.picture.clone(), self.rig.depth.clone());
        // (Of every fourth texel: the software card's time is short.)
        let seen: Vec<(f32, V)> = (0..W * H / 16)
            .map(|i| {
                let way = ray(i % (W / 4) * 4 + 2, i / (W / 4) * 4 + 2);
                let (off, light) = world(c.eye, unit(way));
                // (Along the camera's axis.)
                (off / dot(way, way).sqrt(), light)
            })
            .collect();
        let at = |x: usize, y: usize| seen[y / 4 * (W / 4) + x / 4];
        self.rig.fill(&depth, |x, y| [0.1 / at(x, y).0, 0.0, 0.0]);
        self.rig.run();
        self.rig.fill(&picture, |x, y| at(x, y).1);
        self.rig.run();
        let given = Given { camera: Some(c), size: [W as u32, H as u32], dt: DT, turn: self.turn, beyond: self.beyond, ..Default::default() };
        self.turn += 1;
        let mut words = [0u32; WORDS];
        for (at, v) in [(4, c.near), (5, c.half[1]), (8, follow_of(DT))] {
            words[at] = v.to_bits();
        }
        (words[6], words[7]) = (W as u32, H as u32);
        words[HOLD_BY..STREET_AT].copy_from_slice(&estimator_words(Estimator::Stabilized, TUNE, DT, self.turn));
        let pass = &self.rig.pass;
        let l = &self.rig.list;
        let [picture, depth] = [0, 1].map(|n| self.view(n));
        let bound = Bound { depth: Some(depth), rays: None, stencil: None, image: Some(picture), cells: &pass.cells, points: &pass.points };
        // SAFETY: an open list; live views, buffers and pipelines.
        unsafe {
            l.SetDescriptorHeaps(&[Some(self.views.clone())]);
            let begin = || {
                l.SetComputeRootSignature(&pass.root);
                l.SetComputeRoot32BitConstants(0, WORDS as u32, words.as_ptr().cast(), 0);
                l.SetComputeRootDescriptorTable(1, depth);
                l.SetComputeRootDescriptorTable(2, picture);
                l.SetComputeRootUnorderedAccessView(3, pass.cells.GetGPUVirtualAddress());
                l.SetComputeRootUnorderedAccessView(4, pass.points.GetGPUVirtualAddress());
                l.SetComputeRootShaderResourceView(5, pass.points.GetGPUVirtualAddress());
                l.SetComputeRootShaderResourceView(6, pass.points.GetGPUVirtualAddress());
            };
            let run = |pso: &ID3D12PipelineState, x, y| {
                crate::pipeline::host::set_own_pipeline(l, pso);
                l.Dispatch(x, y, 1);
                uav_barrier(l);
            };
            let surround = pass.surround.as_ref().unwrap();
            surround.look(l, &given, &bound);
            begin();
            run(&pass.place, 8, 9);
            run(pass.ready.as_ref().unwrap(), 8, 9);
            run(&pass.gather, 20, 45);
            run(&pass.keep, 8, 9);
            run(&pass.mean, 1, 1);
            surround.remember(l, &given, &bound);
        }
        self.rig.run();
    }

    fn view(&self, n: u64) -> D3D12_GPU_DESCRIPTOR_HANDLE {
        // SAFETY: a live heap.
        D3D12_GPU_DESCRIPTOR_HANDLE { ptr: unsafe { self.views.GetGPUDescriptorHandleForHeapStart() }.ptr + n * self.rig.step }
    }

    /// The reflections of this camera, every ray mirrored as `word` says by its place; the title gave all
    /// the light `was`. What the middle texel gets.
    fn reflect(&mut self, c: Camera, sky: f32, was: V, word: impl Fn(u32, u32) -> u32) -> [f32; 4] {
        let pitch = (self.size[0] as usize * 4).next_multiple_of(256);
        let pack = |v: V| {
            // (Powers of two: R11G11B10's exponents, no mantissa.)
            let e = |v: f32| if v <= 0.0 { 0 } else { (v.log2().round() as i32 + 15) as u32 };
            e(v[0]) << 6 | e(v[1]) << 17 | e(v[2]) << 27
        };
        let mut at = std::ptr::null_mut();
        let [w, h] = self.size;
        let given = Given { camera: Some(c), size: self.size, undirected: 1.0, share: 1.0, sky, night: self.night, map: self.map.as_ref().map(|m| unsafe { m.GetGPUVirtualAddress() }), ..Default::default() };
        // SAFETY: our idle upload buffer; an open list, live views and buffers.
        unsafe {
            self.rig.up.Map(0, None, Some(&mut at)).unwrap();
            for y in 0..h {
                for x in 0..w {
                    let to = at.cast::<u8>().add(y as usize * pitch + x as usize * 4).cast::<u32>();
                    to.write(word(x, y));
                    to.byte_add(pitch * h as usize).write(pack(was));
                }
            }
            self.rig.up.Unmap(0, None);
            let l = &self.rig.list;
            let place = |offset, format| D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                Offset: offset,
                Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: format, Width: w, Height: h, Depth: 1, RowPitch: pitch as u32 },
            };
            let buffer = |b: &ID3D12Resource, offset, format| D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(b),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: place(offset, format) },
            };
            let texture = |t: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(t),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            l.CopyTextureRegion(&texture(&self.rays), 0, 0, 0, &buffer(&self.rig.up, 0, DXGI_FORMAT_R32_UINT), None);
            let second = (pitch * h as usize) as u64;
            l.CopyTextureRegion(&texture(&self.image), 0, 0, 0, &buffer(&self.rig.up, second, DXGI_FORMAT_R11G11B10_FLOAT), None);
            self.rig.run();
            let l = &self.rig.list;
            l.SetDescriptorHeaps(&[Some(self.views.clone())]);
            let pass = &self.rig.pass;
            let bound = Bound { depth: None, rays: Some(self.view(2)), stencil: (self.night > 0.0).then(|| self.view(4)), image: Some(self.view(3)), cells: &pass.cells, points: &pass.points };
            pass.surround.as_ref().unwrap().reflect(l, &given, &bound, self.size);
            self.rig.run();
            self.rig.list.CopyTextureRegion(&buffer(&self.rig.back, 0, DXGI_FORMAT_R11G11B10_FLOAT), 0, 0, 0, &texture(&self.image), None);
            self.rig.run();
        }
        let v = self.rig.read::<u32>((h as usize / 2 * pitch + w as usize / 2 * 4) as u64, 1)[0];
        let float = |v: u32, bits: u32| {
            let (e, m) = (v >> bits, (v & ((1 << bits) - 1)) as f32 / (1 << bits) as f32);
            if e == 0 { m * 2f32.powi(-14) } else { (1.0 + m) * 2f32.powi(e as i32 - 15) }
        };
        [float(v & 0x7ff, 6), float(v >> 11 & 0x7ff, 6), float(v >> 22, 5), 1.0]
    }

    /// How red the light is that the points get.
    fn mean_of_points(&mut self) -> f32 {
        // SAFETY: as in `Rig::frame`.
        unsafe { self.rig.list.CopyBufferRegion(&self.rig.back, 0, &self.rig.pass.points, 0, POINT_BYTES) };
        self.rig.run();
        let points = self.rig.read::<[f32; 4]>(0, 160 * 90 * 3);
        points.chunks_exact(3).map(|p| p[0][3]).sum::<f32>() / (160.0 * 90.0)
    }

    /// Looks around once and ends up looking north.
    fn look_around(&mut self, eye: V, world: fn(V, V) -> (f32, V)) {
        for yaw in [180.0, 120.0, 60.0, 0.0] {
            for _ in 0..3 {
                self.frame(camera(eye, yaw), world);
            }
        }
    }
}

const EYE: V = [0.0, 0.0, 0.0];

/// The normal that mirrors what the texel sees along `to`.
fn towards(c: Camera, size: [u32; 2], to: V) -> impl Fn(u32, u32) -> u32 {
    move |x, y| {
        let n = [(x as f32 + 0.5) / size[0] as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / size[1] as f32 * 2.0];
        let way = unit(add(add(c.axes[2].map(|v| -v), c.axes[0], n[0] * c.half[0]), c.axes[1], n[1] * c.half[1]));
        word_of(unit(add(to, way, -1.0)))
    }
}

#[test]
fn a_surface_shows_what_is_behind_the_camera() {
    let Some(mut a) = Around::new() else { return };
    a.look_around(EYE, hall);
    let (c, size) = (camera(EYE, 0.0), a.size);
    let south = unit([0.05, -1.0, 0.05]);
    // Until the normals have proved to be normals: the light around.
    let first = a.reflect(c, 0.0, [0.0; 3], towards(c, size, south));
    let mut last = first;
    for _ in 0..12 {
        last = a.reflect(c, 0.0, [0.0; 3], towards(c, size, south));
    }
    // Red, as the wall behind, though the picture shows the green one.
    assert!((last[0] - 1.0).abs() < 0.12 && last[1] < 0.2, "{last:?} after {first:?}");
    assert!(first[0] < 0.6 * last[0], "{first:?}");
    // To the north, what the picture has.
    let north = a.reflect(c, 0.0, [0.0; 3], towards(c, size, unit([0.9, 0.5, 0.0])));
    assert!(north[0] < 0.2, "{north:?}");
    // Three metres on, the wall is still where it was.
    for step in 1..=6 {
        a.frame(camera([0.0, step as f32 * 0.5, 0.0], 0.0), |eye, way| {
            let (off, light) = hall(eye, way);
            (off, light.map(|v| v * 1.3f32.powi(step)))
        });
    }
    // (Driven under lamps that make all ahead brighter in each frame: what is behind stays as it was.)
    let c = camera([0.0, 3.0, 0.0], 0.0);
    let moved = a.reflect(c, 0.0, [0.0; 3], towards(c, size, south));
    assert!((moved[0] - 1.0).abs() < 0.15 && moved[1] < 0.25, "{moved:?}");
    // Words that are no normals: after a few frames nothing goes by them any more.
    let mut noise = [0.0; 4];
    for n in 0..8u32 {
        noise = a.reflect(c, 0.0, [0.0; 3], |x, y| (x * 7919 + y * 104_729 + n * 15_485_863).wrapping_mul(2_654_435_761) >> 8 | 1);
    }
    let plain = a.reflect(c, 0.0, [0.0; 3], |_, _| u32::MAX);
    assert!((0..3).all(|k| (noise[k] - plain[k]).abs() < 0.02), "{noise:?} {plain:?}");
}

#[test]
fn what_is_out_of_the_picture_lights_and_follows_its_brightness() {
    let Some(mut a) = Around::new() else { return };
    let eye = EYE;
    a.beyond = 0.0;
    a.look_around(eye, room);
    a.frame(camera(eye, 0.0), room);
    let without = a.mean_of_points();
    a.beyond = 1.0;
    a.frame(camera(eye, 0.0), room);
    a.frame(camera(eye, 0.0), room);
    let with = a.mean_of_points();
    eprintln!("red light {without} {with}");
    assert!(with > 1.05 * without && with < 3.0 * without, "{with} against {without}");
    // All gets four times darker while the wall is out of sight: so does what is remembered of it.
    for _ in 0..12 {
        a.reflect(camera(eye, 0.0), 0.0, [0.0; 3], towards(camera(eye, 0.0), [W as u32 / 4, H as u32 / 4], unit([0.05, -1.0, 0.05])));
    }
    let south = unit([0.05, -1.0, 0.05]);
    let (c, size) = (camera(eye, 0.0), a.size);
    let bright = a.reflect(c, 0.0, [0.0; 3], towards(c, size, south));
    for _ in 0..20 {
        a.frame(c, |eye, way| { let (off, light) = room(eye, way); (off, light.map(|v| v / 4.0)) });
    }
    let dark = a.reflect(c, 0.0, [0.0; 3], towards(c, size, south));
    assert!((dark[0] * 4.0 / bright[0] - 1.0).abs() < 0.2, "{dark:?} {bright:?}");
}

/// A wall between what was seen and the surface: the ray does not take the light from behind it.
#[test]
fn a_wall_between_keeps_the_light_behind_it() {
    let Some(mut a) = Around::new() else { return };
    a.look_around(EYE, hall);
    let (c, size) = (camera(EYE, 0.0), a.size);
    let south = towards(c, size, unit([0.05, -1.0, 0.05]));
    let mut with = |a: &mut Around, map: Option<ID3D12Resource>| {
        a.map = map;
        (0..12).map(|_| a.reflect(c, 0.0, [0.0; 3], &south)).last().unwrap()
    };
    let free = with(&mut a, None);
    // The hall's own walls in the map change nothing.
    let (own, _) = solid_map(&mut a.rig, |p| p[1] < -7.6 || p[1] > 7.9);
    let same = with(&mut a, Some(own));
    assert!((free[0] - same[0]).abs() < 0.03 && free[0] > 0.8, "{free:?} {same:?}");
    let (wall, _) = solid_map(&mut a.rig, |p| (-4.0..-3.0).contains(&p[1]));
    let hidden = with(&mut a, Some(wall));
    assert!(hidden[0] < 0.5 * free[0], "{hidden:?}");
}

/// Under a black sky a car between lamps keeps some of their light, and nothing else does.
#[test]
fn a_car_between_lamps_is_no_black_shape() {
    let Some(mut a) = Around::new() else { return };
    // The sky is black, the lit street lies to the south.
    let street = |_: V, way: V| {
        let light = if way[2] > 0.0 { [0.0; 3] } else if way[1] < 0.0 { [1.0, 0.5, 0.25] } else { [0.02; 3] };
        if way[1] > 0.7 { (10.0 / way[1], light) } else { (if way[2] > 0.02 { 5000.0 } else { 2.0 / way[2].abs().max(1e-3) }, light) }
    };
    // (What nobody looked at, straight above, takes a while to be what is beside it.)
    for (yaw, frames) in [(180.0, 3), (90.0, 3), (270.0, 3), (0.0, 30)] {
        for _ in 0..frames {
            a.frame(camera(EYE, yaw), street);
        }
    }
    let (c, size) = (camera(EYE, 0.0), a.size);
    let up = towards(c, size, unit([0.0, -0.3, 1.0]));
    a.night = 1.0;
    for (vehicle, least, most) in [(0x0200u16, 0.0, 0.05), (0x4200, 0.03, 0.6)] {
        a.rig.show_stencil(&a.stencil.clone(), a.size, vehicle);
        let got = (0..12).map(|_| a.reflect(c, 1.0, [0.0; 3], &up)).last().unwrap();
        assert!(got[0] >= least && got[0] <= most, "{vehicle:#x}: {got:?}");
    }
}

/// Places the title measured no light at have a part of the light around; brighter ones keep theirs.
#[test]
fn a_phones_screen_has_the_light_around() {
    let Some(mut a) = Around::new() else { return };
    for _ in 0..3 {
        a.frame(camera(EYE, 0.0), |_, _| (3.0, [0.25; 3]));
    }
    let bytes = 56 * 40;
    let places = resource(&a.rig.device, D3D12_HEAP_TYPE_DEFAULT, false, bytes);
    let half = |v: f32| if v == 0.0 { 0u32 } else { ((v.log2() as i32 + 15) as u32) << 10 };
    let mut at = std::ptr::null_mut();
    // SAFETY: our idle upload buffer, an open list, live buffers.
    unsafe {
        a.rig.up.Map(0, None, Some(&mut at)).unwrap();
        at.cast::<u8>().write_bytes(0, bytes as usize);
        // (The third place is bright, and its other coefficients are not touched.)
        let third = at.cast::<u8>().add(2 * 56).cast::<u32>();
        third.write(half(8.0) | half(8.0) << 16);
        third.add(1).write(half(8.0) | half(2.0) << 16);
        a.rig.up.Unmap(0, None);
        a.rig.list.CopyBufferRegion(&places, 0, &a.rig.up, 0, bytes);
        a.rig.run();
        let pass = &a.rig.pass;
        let bound = Bound { depth: None, rays: None, stencil: None, image: None, cells: &pass.cells, points: &pass.points };
        assert!(pass.surround.as_ref().unwrap().measure(&a.rig.list, [39, 2.0f32.to_bits(), 0], &bound, places.GetGPUVirtualAddress()));
        a.rig.run();
        a.rig.list.CopyBufferRegion(&a.rig.back, 0, &places, 0, bytes);
    }
    a.rig.run();
    let found = a.rig.read::<u32>(0, 14 * 40);
    let least = 0.25 * 3.544_907_7 * 2.0f32;
    let red = |place: usize| {
        let v = found[place * 14] & 0xffff;
        2f32.powi((v >> 10) as i32 - 15) * (1.0 + (v & 1023) as f32 / 1024.0)
    };
    assert!((red(0) / least - 1.0).abs() < 0.05 && (red(38) / least - 1.0).abs() < 0.05, "{} {least}", red(0));
    assert_eq!([red(2), f32::from_bits(found[39 * 14])], [8.0, 0.0], "a brighter place, and one past the count");
    assert_eq!(found[2 * 14 + 1] >> 16, half(2.0));
}

#[test]
fn the_sky_stays_the_titles_where_nothing_hides_it() {
    let Some(mut a) = Around::new() else { return };
    // A street under an open sky, a house at its north end.
    let street = |_: V, way: V| if way[1] > 0.7 { (10.0 / way[1], [0.1; 3]) } else if way[2] > 0.02 { (5000.0, [0.5, 0.5, 1.0]) } else { (2.0 / way[2].abs().max(1e-3), [0.1; 3]) };
    for yaw in [180.0, 90.0, 270.0, 0.0] {
        for _ in 0..3 {
            a.frame(camera(EYE, yaw), street);
        }
    }
    let (c, size) = (camera(EYE, 0.0), a.size);
    let aside = towards(c, size, unit([0.1, -1.0, 0.3]));
    let mut got = [0.0; 4];
    for _ in 0..12 {
        got = a.reflect(c, 1.0, [0.5, 0.25, 0.25], &aside);
    }
    assert!((got[0] - 0.5).abs() < 0.05 && (got[1] - 0.25).abs() < 0.05, "the title's sky: {got:?}");
    // A ray it did not trace has no sky of its own: what was seen of it.
    for _ in 0..2 {
        got = a.reflect(c, 1.0, [0.5, 0.25, 0.25], |x, y| aside(x, y) | 1 << 29);
    }
    assert!(got[2] > 0.8 && got[2] < 1.2, "the sky as it was seen: {got:?}");
}
