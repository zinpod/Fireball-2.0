//! The depth given to AMD's frame generation, as each surface had it in the frame before.
//!
//! The runtime leaves out the earlier picture where a surface was hidden in it. It decides that
//! by the depths of the later frame alone: a surface counts as hidden where it lies behind what
//! covered its earlier place. While the camera moves forward the road comes nearer. The road
//! that was behind a car's bumper a frame ago is nearer than the bumper now, counts as seen,
//! and half the bumper is blended onto it: a second bumper that follows the car, taller the
//! faster it goes (`fsrfg::lab` measures it).
//!
//! So each texel is given the depth its surface had in the earlier camera. A motion vector says
//! how a surface moved against the camera: by all of the camera's own way (the still world), by
//! none (the car it follows) or by a part (traffic). `LARP_FG_PRIOR_DEPTH=0` leaves the depth as
//! the title drew it.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::s;

use super::{Frame, dims};

pub(super) const SOURCE: &str = r"
cbuffer Set : register(b0) {
    // The later camera's axes (right, up, forward) in the earlier one's; w: its place there.
    float4 row_x; float4 row_y; float4 row_z;
    float2 tangent; float2 planes;
    float2 size; float2 jitter;
    float2 scale; float2 vectors_size;
    uint inverted;
};
Texture2D<float> depth : register(t0);
Texture2D<float2> vectors : register(t1);
RWTexture2D<float> prior : register(u0);

[numthreads(8, 8, 1)]
void main(uint3 at : SV_DispatchThreadID) {
    if (at.x >= uint(size.x) || at.y >= uint(size.y)) return;
    float given = depth[at.xy];
    float near = planes.x, far = planes.y;
    float d = inverted ? given : 1.0 - given;
    float z = near * far / (d * (far - near) + near);
    prior[at.xy] = given;
    // The sky.
    if (!(d > 0.0) || z > 0.5 * far) return;
    float2 uv = (float2(at.xy) + 0.5 - jitter) / size;
    float3 v = float3((uv.x * 2.0 - 1.0) * tangent.x, (1.0 - uv.y * 2.0) * tangent.y, 1.0) * z;
    // What goes with the camera is at `with`, what stands still at `with + way`.
    float3 with = float3(dot(row_x.xyz, v), dot(row_y.xyz, v), dot(row_z.xyz, v));
    float3 way = float3(row_x.w, row_y.w, row_z.w);
    uint2 texel = min(uint2((float2(at.xy) + 0.5) / size * vectors_size), uint2(vectors_size) - 1);
    float2 there = uv + vectors[texel] * scale;
    float2 seen = float2((there.x * 2.0 - 1.0) * tangent.x, (1.0 - there.y * 2.0) * tangent.y);
    // The part of `way` that puts the surface where its vector says it was.
    float2 a = way.xy - seen * way.z;
    float2 b = seen * with.z - with.xy;
    float2 texels = a / max(with.z, near) / tangent * size * 0.5;
    float moved = dot(texels, texels);
    float part = clamp(dot(a, b) / max(dot(a, a), 1e-12), 0.0, 2.0);
    // Where the way hardly shows, the surface is taken to stand still.
    part = lerp(1.0, part, moved / (moved + 0.25));
    float was = clamp(with.z + part * way.z, near * 1.01, 0.5 * far);
    float e = near * (far / was - 1.0) / (far - near);
    prior[at.xy] = inverted ? e : 1.0 - e;
}
";
/// Those of [`words`].
pub(super) const WORDS: usize = 24;
const CONSTANTS: usize = WORDS + 1;
/// Views a run uses: the depth, the vectors, the result.
const VIEWS: u32 = 3;
/// Runs whose views are kept: more than are on the card at once.
const RUNS: u32 = 16;
/// Farther than this (metres) in a frame is no drive but another place.
const FARTHEST: f32 = 30.0;

/// Whether the runtime is given this depth in place of the title's.
pub(crate) fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_FG_PRIOR_DEPTH").is_ok_and(|v| v.trim() == "0"))
}

/// The camera: right, up, forward and its place.
pub(super) type Axes = [[f32; 3]; 4];

/// The numbers of the shader (all but its last) for `f` after a frame seen by `before`; `None` if
/// the two are not of one drive.
pub(super) fn words(f: &Frame, before: &Axes, vectors_at_output: bool) -> Option<[u32; WORDS]> {
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let way: [f32; 3] = std::array::from_fn(|i| f.position[i] - before[3][i]);
    if !(dot(way, way) < FARTHEST * FARTHEST) || dot(f.forward, before[2]) < 0.5 {
        return None;
    }
    let (near, far) = (f.planes[0].min(f.planes[1]), f.planes[0].max(f.planes[1]));
    let tan = (f.fov / 2.0).tan();
    if !(near > 0.0 && far > near && far.is_finite() && tan > 0.0) {
        return None;
    }
    let vectors_size = if vectors_at_output { f.size } else { f.render }.map(|v| v as f32);
    let scale: [f32; 2] = std::array::from_fn(|i| if f.vectors_scale[i] == 0.0 { 1.0 } else { f.vectors_scale[i] } / vectors_size[i]);
    let mut out = Vec::with_capacity(WORDS);
    for axis in &before[..3] {
        out.extend([dot(*axis, f.right), dot(*axis, f.up), dot(*axis, f.forward), dot(*axis, way)]);
    }
    out.extend([tan * f.size[0] as f32 / f.size[1] as f32, tan, near, far]);
    out.extend(f.render.map(|v| v as f32));
    out.extend(f.jitter);
    out.extend(scale);
    out.extend(vectors_size);
    out.as_slice().try_into().ok().map(|out: [f32; WORDS]| out.map(f32::to_bits))
}

/// The format a texture of `format` is read in.
pub(super) fn read_as(format: DXGI_FORMAT) -> DXGI_FORMAT {
    match format {
        DXGI_FORMAT_R32_TYPELESS | DXGI_FORMAT_D32_FLOAT => DXGI_FORMAT_R32_FLOAT,
        DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT => DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS,
        DXGI_FORMAT_R24G8_TYPELESS | DXGI_FORMAT_D24_UNORM_S8_UINT => DXGI_FORMAT_R24_UNORM_X8_TYPELESS,
        DXGI_FORMAT_R16_TYPELESS | DXGI_FORMAT_D16_UNORM => DXGI_FORMAT_R16_UNORM,
        DXGI_FORMAT_R16G16_TYPELESS => DXGI_FORMAT_R16G16_FLOAT,
        DXGI_FORMAT_R32G32_TYPELESS => DXGI_FORMAT_R32G32_FLOAT,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => DXGI_FORMAT_R16G16B16A16_FLOAT,
        other => other,
    }
}

/// The root signature of a pass of ours: `constants` at b0, then a table of `read` textures from t0
/// and `written` ones from u0, and a linear sampler that clamps at s0.
pub(super) fn root(device: &ID3D12Device, constants: usize, read: u32, written: u32) -> windows::core::Result<ID3D12RootSignature> {
    let range = |kind, count, at| D3D12_DESCRIPTOR_RANGE {
        RangeType: kind,
        NumDescriptors: count,
        BaseShaderRegister: 0,
        RegisterSpace: 0,
        OffsetInDescriptorsFromTableStart: at,
    };
    let ranges = [range(D3D12_DESCRIPTOR_RANGE_TYPE_SRV, read, 0), range(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, written, read)];
    let params = [
        crate::host::root_param_constants(0, constants as u32),
        D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
            Anonymous: D3D12_ROOT_PARAMETER_0 {
                DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                    NumDescriptorRanges: ranges.len() as u32,
                    pDescriptorRanges: ranges.as_ptr(),
                },
            },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        },
    ];
    let sampler = D3D12_STATIC_SAMPLER_DESC {
        Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
        AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
        MaxLOD: f32::MAX,
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        ..Default::default()
    };
    let desc = D3D12_ROOT_SIGNATURE_DESC {
        NumParameters: params.len() as u32,
        pParameters: params.as_ptr(),
        NumStaticSamplers: 1,
        pStaticSamplers: &sampler,
        ..Default::default()
    };
    // SAFETY: a description that lives through the calls that read it, and the blob's own bytes.
    unsafe {
        let mut blob: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
        D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)?;
        let blob = blob.ok_or_else(windows::core::Error::empty)?;
        device.CreateRootSignature(0, std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize()))
    }
}

/// The pass and its result, of one context. The context outlives every list that names it.
pub(super) struct Prior {
    device: ID3D12Device,
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
    views: ID3D12DescriptorHeap,
    step: u32,
    next: AtomicU32,
    /// In the state of a shader's read between lists.
    result: ID3D12Resource,
    size: [u32; 2],
    before: Mutex<Option<Axes>>,
}

// SAFETY: free-threaded D3D12 objects; `before` is behind its lock.
unsafe impl Send for Prior {}
// SAFETY: as above.
unsafe impl Sync for Prior {}

const REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;

impl Prior {
    /// For inputs of `size` at most.
    pub(super) fn new(device: &ID3D12Device, size: [u32; 2]) -> windows::core::Result<Prior> {
        let code = crate::host::compile(SOURCE, s!("main"), s!("cs_5_1"))?;
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        // SAFETY: descriptions that live through the calls that read them.
        unsafe {
            let root = root(device, CONSTANTS, 2, 1)?;
            let pso = device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            })?;
            let views = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: kind,
                NumDescriptors: VIEWS * RUNS,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })?;
            let desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: u64::from(size[0]),
                Height: size[1],
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: DXGI_FORMAT_R32_FLOAT,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
                ..Default::default()
            };
            let result = crate::dlssfg::texture(&desc, REST).ok_or_else(windows::core::Error::empty)?;
            Ok(Prior {
                step: device.GetDescriptorHandleIncrementSize(kind),
                device: device.clone(),
                root,
                pso,
                views,
                next: AtomicU32::new(0),
                result,
                size,
                before: Mutex::new(None),
            })
        }
    }

    /// Records the pass for `f` on `list`; the depth to give the runtime, or `None` for the
    /// title's: the first frame of a drive.
    pub(super) fn record(&self, list: &ID3D12GraphicsCommandList, f: &Frame, inverted: bool, vectors_at_output: bool) -> Option<&ID3D12Resource> {
        let now: Axes = [f.right, f.up, f.forward, f.position];
        let before = self.before.lock().unwrap_or_else(|e| e.into_inner()).replace(now).filter(|_| !f.reset)?;
        let mut constants = [u32::from(inverted); CONSTANTS];
        constants[..WORDS].copy_from_slice(&words(f, &before, vectors_at_output)?);
        let vectors = dims(f.vectors);
        if f.render[0] > self.size[0] || f.render[1] > self.size[1] || (vectors_at_output && (vectors[0] < f.size[0] || vectors[1] < f.size[1])) {
            return None;
        }
        let first = self.next.fetch_add(1, Relaxed) % RUNS * VIEWS;
        // SAFETY: descriptors of our heap that no list on the card reads any more; live textures;
        // an open list; the title's guides are readable by a compute shader and stay so.
        unsafe {
            let cpu = self.views.GetCPUDescriptorHandleForHeapStart().ptr;
            let slot = |i: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: cpu + ((first + i) * self.step) as usize };
            for (i, texture) in [(0, f.depth), (1, f.vectors)] {
                let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: read_as(texture.GetDesc().Format),
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
                };
                self.device.CreateShaderResourceView(texture, Some(&desc), slot(i));
            }
            self.device.CreateUnorderedAccessView(&self.result, None, None, slot(2));
            let write = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
            list.ResourceBarrier(&[crate::host::transition(&self.result, REST, write)]);
            list.SetDescriptorHeaps(&[Some(self.views.clone())]);
            list.SetComputeRootSignature(&self.root);
            crate::pipeline::host::set_own_pipeline(&list, &self.pso);
            list.SetComputeRoot32BitConstants(0, CONSTANTS as u32, constants.as_ptr().cast(), 0);
            let gpu = self.views.GetGPUDescriptorHandleForHeapStart().ptr + u64::from(first * self.step);
            list.SetComputeRootDescriptorTable(1, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: gpu });
            list.Dispatch(f.render[0].div_ceil(8), f.render[1].div_ceil(8), 1);
            list.ResourceBarrier(&[crate::host::transition(&self.result, write, REST)]);
        }
        Some(&self.result)
    }
}
