//! Fireball's own frame generation: the picture between the last two of the title's, from the later
//! one's depth, motion vectors and camera (`own.hlsl`). It needs no runtime of a card's maker.
//!
//! Each surface of the later picture is put where it was in between, the nearest kept (SPLAT,
//! SETTLE); a texel no surface came to takes the vector of what lies behind (FILL). There the two
//! pictures are read along the vector, each only where the surface was to be seen in it: compared
//! with the depth the surface had then (`super::prior`), so that the road behind a followed car
//! takes nothing of its bumper. What keeps its place on the screen while the surface under it
//! moves, as the followed car's shadow, is taken from where it stands (STILL).
//!
//! `fsrfg::lab` compares it with the true picture and with AMD's.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::s;

use super::prior::{self, Axes};
use super::{DEPTH_INVERTED, Frame, MOTION_VECTORS_AT_OUTPUT, dims};

const SOURCE: &str = include_str!("own.hlsl");
/// The passes, in the order they run.
const PASSES: [&str; 6] = ["CLEAR", "SPLAT", "SETTLE", "FILL", "STILL", "SHOW"];
const CONSTANTS: usize = prior::WORDS + 5;
const READ: u32 = 8;
const WRITTEN: u32 = 6;
/// Runs whose views are kept: more than are on the card at once.
const RUNS: u32 = 16;
const REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
const WRITE: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;

/// What the next frame takes of this one.
struct Earlier {
    camera: Axes,
    /// [`Own::then`] is without the title's interface.
    hudless: bool,
}

/// The passes and their textures, of one context. The context outlives every list that names it.
pub(super) struct Own {
    device: ID3D12Device,
    root: ID3D12RootSignature,
    passes: [ID3D12PipelineState; PASSES.len()],
    views: ID3D12DescriptorHeap,
    step: u32,
    next: AtomicU32,
    /// Always written, never read as textures.
    middle: ID3D12Resource,
    before: ID3D12Resource,
    /// At rest in [`REST`].
    field: ID3D12Resource,
    filled: ID3D12Resource,
    still: ID3D12Resource,
    then: ID3D12Resource,
    earlier: Mutex<Option<Earlier>>,
    /// Card memory, bytes.
    pub(super) memory: u64,
}

// SAFETY: free-threaded D3D12 objects; `earlier` is behind its lock.
unsafe impl Send for Own {}
// SAFETY: as above.
unsafe impl Sync for Own {}

fn texture(size: [u32; 2], format: DXGI_FORMAT, state: D3D12_RESOURCE_STATES, written: bool) -> windows::core::Result<ID3D12Resource> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(size[0]),
        Height: size[1],
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: if written { D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS } else { D3D12_RESOURCE_FLAG_NONE },
        ..Default::default()
    };
    crate::dlssfg::texture(&desc, state).ok_or_else(windows::core::Error::empty)
}

type Programs = (ID3D12RootSignature, [ID3D12PipelineState; PASSES.len()]);

/// The passes, compiled once: a context is made again whenever a size changes.
fn programs(device: &ID3D12Device) -> windows::core::Result<Programs> {
    static MADE: Mutex<Option<Programs>> = Mutex::new(None);
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(programs) = &*made {
        return Ok(programs.clone());
    }
    let root = prior::root(device, CONSTANTS, READ, WRITTEN)?;
    let passes = PASSES
        .iter()
        .map(|pass| {
            let code = crate::host::compile(&format!("#define {pass}\n{SOURCE}"), s!("main"), s!("cs_5_1"))?;
            // SAFETY: the description points at the live code and root signature.
            unsafe {
                device.CreateComputePipelineState::<ID3D12PipelineState>(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                })
            }
        })
        .collect::<windows::core::Result<Vec<_>>>()?;
    let passes = passes.try_into().map_err(|_| windows::core::Error::empty())?;
    Ok(made.insert((root, passes)).clone())
}

/// The size of [`Own::still`] for inputs of `render`.
fn halved(render: [u32; 2]) -> [u32; 2] {
    render.map(|v| v.div_ceil(2))
}

impl Own {
    /// For pictures of `size` and `format` from inputs of `render`.
    pub(super) fn new(device: &ID3D12Device, size: [u32; 2], format: DXGI_FORMAT, render: [u32; 2]) -> windows::core::Result<Own> {
        let (root, passes) = programs(device)?;
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        // SAFETY: plain creations.
        let (views, step): (ID3D12DescriptorHeap, u32) = unsafe {
            let views = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: kind,
                NumDescriptors: (READ + WRITTEN) * RUNS,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })?;
            (views, device.GetDescriptorHandleIncrementSize(kind))
        };
        let made = [
            texture(render, DXGI_FORMAT_R32_UINT, WRITE, true)?,
            texture(render, DXGI_FORMAT_R32_UINT, WRITE, true)?,
            texture(render, DXGI_FORMAT_R16G16B16A16_FLOAT, REST, true)?,
            texture(render, DXGI_FORMAT_R16G16B16A16_FLOAT, REST, true)?,
            texture(halved(render), DXGI_FORMAT_R16_FLOAT, REST, true)?,
            texture(size, format, REST, false)?,
        ];
        // SAFETY: live textures.
        let memory = made.iter().map(|t| unsafe { device.GetResourceAllocationInfo(0, &[t.GetDesc()]) }.SizeInBytes).sum();
        let [middle, before, field, filled, still, then] = made;
        Ok(Own {
            device: device.clone(),
            root,
            passes,
            views,
            step,
            next: AtomicU32::new(0),
            middle,
            before,
            field,
            filled,
            still,
            then,
            earlier: Mutex::new(None),
            memory,
        })
    }

    /// The views of a run, and where they start for the card.
    fn bind(&self, f: &Frame) -> D3D12_GPU_DESCRIPTOR_HANDLE {
        let first = self.next.fetch_add(1, Relaxed) % RUNS * (READ + WRITTEN);
        // SAFETY: descriptors of our heap that no list on the card reads any more; live textures.
        unsafe {
            let cpu = self.views.GetCPUDescriptorHandleForHeapStart().ptr;
            let slot = |i: usize| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: cpu + (first as usize + i) * self.step as usize };
            let read = [f.depth, f.vectors, f.hudless.unwrap_or(f.picture), &self.then, f.picture, &self.field, &self.filled, &self.still];
            const _: () = assert!(READ == 8 && WRITTEN == 6);
            for (i, texture) in read.into_iter().enumerate() {
                let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: prior::read_as(texture.GetDesc().Format),
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
                };
                self.device.CreateShaderResourceView(texture, Some(&desc), slot(i));
            }
            let written = [&self.middle, &self.before, &self.field, &self.filled, &self.still, f.output];
            for (i, texture) in written.into_iter().enumerate() {
                self.device.CreateUnorderedAccessView(texture, None, None, slot(READ as usize + i));
            }
            D3D12_GPU_DESCRIPTOR_HANDLE { ptr: self.views.GetGPUDescriptorHandleForHeapStart().ptr + u64::from(first * self.step) }
        }
    }

    /// Records the generation of the frame half way before `f`'s picture on `list`. With nothing
    /// before it the picture itself is given.
    pub(super) fn record(&self, list: &ID3D12GraphicsCommandList, f: &Frame, flags: u32) -> Result<(), String> {
        if f.render != dims(&self.middle) {
            return Err(format!("inputs of {}x{} are not of the size it was made for", f.render[0], f.render[1]));
        }
        let at_output = flags & MOTION_VECTORS_AT_OUTPUT != 0;
        let vectors = dims(f.vectors);
        if at_output && (vectors[0] < f.size[0] || vectors[1] < f.size[1]) {
            return Err(format!("motion vectors of {}x{} for pictures of {}x{}", vectors[0], vectors[1], f.size[0], f.size[1]));
        }
        let now = Earlier { camera: [f.right, f.up, f.forward, f.position], hudless: f.hudless.is_some() };
        let earlier = self.earlier.lock().unwrap_or_else(|e| e.into_inner()).replace(now);
        let words = earlier
            .filter(|e| !f.reset && e.hudless == f.hudless.is_some())
            .and_then(|e| prior::words(f, &e.camera, at_output));
        let step = |texture: &ID3D12Resource, from, to| crate::host::transition(texture, from, to);
        let picture = f.hudless.unwrap_or(f.picture);
        // SAFETY: an open list of ours; live textures in the states `Frame` and `Own` name, left so.
        unsafe {
            if let Some(words) = words {
                let mut constants = [0u32; CONSTANTS];
                constants[..prior::WORDS].copy_from_slice(&words);
                constants[prior::WORDS..].copy_from_slice(&[
                    (f.size[0] as f32).to_bits(),
                    (f.size[1] as f32).to_bits(),
                    u32::from(flags & DEPTH_INVERTED != 0),
                    u32::from(f.hudless.is_some()),
                    0.5f32.to_bits(),
                ]);
                let table = self.bind(f);
                list.SetDescriptorHeaps(&[Some(self.views.clone())]);
                list.SetComputeRootSignature(&self.root);
                list.SetComputeRoot32BitConstants(0, CONSTANTS as u32, constants.as_ptr().cast(), 0);
                list.SetComputeRootDescriptorTable(1, table);
                let written = D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() };
                let [clear, splat, settle, fill, still, show] = &self.passes;
                let run = |pass: &ID3D12PipelineState, size: [u32; 2]| {
                    crate::pipeline::host::set_own_pipeline(&list, pass);
                    list.Dispatch(size[0].div_ceil(8), size[1].div_ceil(8), 1);
                };
                list.ResourceBarrier(&[written.clone(), step(&self.field, REST, WRITE)]);
                run(clear, f.render);
                list.ResourceBarrier(&[written.clone()]);
                run(splat, f.render);
                list.ResourceBarrier(&[written.clone()]);
                run(settle, f.render);
                list.ResourceBarrier(&[written, step(&self.field, WRITE, REST), step(&self.filled, REST, WRITE)]);
                run(fill, f.render);
                list.ResourceBarrier(&[step(&self.filled, WRITE, REST), step(&self.still, REST, WRITE)]);
                run(still, halved(f.render));
                list.ResourceBarrier(&[step(&self.still, WRITE, REST)]);
                run(show, f.size);
                list.ResourceBarrier(&[
                    step(picture, REST, D3D12_RESOURCE_STATE_COPY_SOURCE),
                    step(&self.then, REST, D3D12_RESOURCE_STATE_COPY_DEST),
                ]);
                list.CopyResource(&self.then, picture);
                list.ResourceBarrier(&[
                    step(picture, D3D12_RESOURCE_STATE_COPY_SOURCE, REST),
                    step(&self.then, D3D12_RESOURCE_STATE_COPY_DEST, REST),
                ]);
                return Ok(());
            }
            let copied = |texture: &ID3D12Resource, back: bool| {
                let (rest, copy) = (REST, D3D12_RESOURCE_STATE_COPY_SOURCE);
                let (from, to) = if back { (copy, rest) } else { (rest, copy) };
                step(texture, from, to)
            };
            let mut there = vec![
                copied(f.picture, false),
                step(&self.then, REST, D3D12_RESOURCE_STATE_COPY_DEST),
                step(f.output, WRITE, D3D12_RESOURCE_STATE_COPY_DEST),
            ];
            there.extend(f.hudless.map(|t| copied(t, false)));
            list.ResourceBarrier(&there);
            list.CopyResource(f.output, f.picture);
            list.CopyResource(&self.then, picture);
            let mut back = vec![
                copied(f.picture, true),
                step(&self.then, D3D12_RESOURCE_STATE_COPY_DEST, REST),
                step(f.output, D3D12_RESOURCE_STATE_COPY_DEST, WRITE),
            ];
            back.extend(f.hudless.map(|t| copied(t, true)));
            list.ResourceBarrier(&back);
        }
        Ok(())
    }
}
