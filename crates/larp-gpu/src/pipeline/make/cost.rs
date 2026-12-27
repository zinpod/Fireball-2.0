//! What keeping a graphics pipeline costs in the PC's memory, for the rule
//! that keeps the previously drawn ones ([`super::drawn`]).
//!
//! The pipelines are made up: a pixel shader of `reads` texture reads with
//! math between, each its own program, over one vertex shader. It says
//! nothing of the title's own shaders but the size they are compared by.
//!
//! `cargo test -p larp-gpu --lib -- --ignored --exact pipeline::make::cost::a_kept_pipeline_in_memory --nocapture`

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

const EACH: usize = 120;

fn source(seed: usize, reads: usize) -> String {
    let mut body = String::new();
    for i in 0..reads {
        let k = (seed * 131 + i * 17) % 9973;
        body += &format!(
            "c = c * {:.4} + t[{}].Sample(s, uv * {:.4} + c.yx * 0.01); c.xyz = normalize(sin(c.xyz * {:.4}) + b[{}].xyz);\n",
            0.5 + k as f32 / 20000.0, k % 8, 1.0 + k as f32 / 999.0, 1.0 + k as f32 / 777.0, k % 16
        );
    }
    format!(
        "#define R \"DescriptorTable(SRV(t0, numDescriptors = 8)), CBV(b0), StaticSampler(s0)\"\n\
         Texture2D t[8] : register(t0); SamplerState s : register(s0); cbuffer B : register(b0) {{ float4 b[16]; }};\n\
         [RootSignature(R)] float4 vs(uint i : SV_VertexID, out float2 uv : TEXCOORD) : SV_Position {{ uv = float2(i & 1, i >> 1); return float4(uv, 0, 1); }}\n\
         [RootSignature(R)] float4 ps(float4 p : SV_Position, float2 uv : TEXCOORD) : SV_Target {{ float4 c = {seed}.0 / 9973.0;\n{body}return c; }}"
    )
}

/// The process' commit and its private memory in RAM, in bytes.
fn memory() -> [i64; 2] {
    [commit_bytes() as i64, crate::host::private_resident() as i64]
}

fn commit_bytes() -> usize {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
    // SAFETY: our own process and a structure of the size given.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    c.PagefileUsage
}

#[test]
#[ignore = "makes 360 pipelines on the card and prints what they take"]
fn a_kept_pipeline_in_memory() {
    let Some(device) = crate::testcard::device() else { return };
    println!("reads  shader bytes  commit KB each  RAM KB each  after release: commit, RAM KB each");
    for reads in [8, 40, 160] {
        let shaders: Vec<Vec<u8>> = (0..EACH)
            .map(|seed| crate::host::compile(&source(seed, reads), windows::core::s!("ps"), windows::core::s!("ps_5_1")).unwrap())
            .collect();
        let vs = crate::host::compile(&source(0, reads), windows::core::s!("vs"), windows::core::s!("vs_5_1")).unwrap();
        let bytes = shaders.iter().map(Vec::len).sum::<usize>() / EACH;
        let code = |b: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: b.as_ptr().cast(), BytecodeLength: b.len() };
        // SAFETY: the blob carries the root signature its source names.
        let root: ID3D12RootSignature = unsafe { device.CreateRootSignature(0, &vs).unwrap() };
        let mut blend = D3D12_BLEND_DESC::default();
        blend.RenderTarget[0].RenderTargetWriteMask = 0xf;
        let mut formats = [DXGI_FORMAT(0); 8];
        formats[0] = DXGI_FORMAT_R16G16B16A16_FLOAT;
        let make = |ps: &[u8]| {
            // SAFETY: the description points at live data and never releases its pointer.
            unsafe {
                let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    VS: code(&vs),
                    PS: code(ps),
                    BlendState: blend,
                    SampleMask: u32::MAX,
                    RasterizerState: D3D12_RASTERIZER_DESC {
                        FillMode: D3D12_FILL_MODE_SOLID,
                        CullMode: D3D12_CULL_MODE_NONE,
                        ..Default::default()
                    },
                    PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                    NumRenderTargets: 1,
                    RTVFormats: formats,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    ..Default::default()
                };
                device.CreateGraphicsPipelineState::<ID3D12PipelineState>(&desc).unwrap()
            }
        };
        // The compiler's own set-up is not a pipeline's.
        let settle = || std::thread::sleep(std::time::Duration::from_secs(2));
        let first: Vec<_> = shaders[..20].iter().map(|s| make(s)).collect();
        settle();
        let before = memory();
        let kept: Vec<_> = shaders[20..].iter().map(|s| make(s)).collect();
        settle();
        let with = memory();
        let n = kept.len() as i64;
        drop(kept);
        settle();
        let after = memory();
        let each = |now: [i64; 2]| [0, 1].map(|i| (now[i] - before[i]) as f64 / 1024.0 / n as f64);
        let ([commit, ram], [commit_left, ram_left]) = (each(with), each(after));
        println!("{reads:5}  {bytes:12}  {commit:14.1}  {ram:11.1}  {commit_left:14.1} {ram_left:8.1}");
        drop(first);
    }
}
