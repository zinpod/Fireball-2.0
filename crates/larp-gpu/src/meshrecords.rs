//! Fireball 0.9.1: mesh dispatches on a host without mesh shaders (D3D12
//! mesh shader tier 0: AMD RDNA 1, such as the RX 5700 XT, and NVIDIA before
//! Turing).
//!
//! Adapted from gabztoo/LumeGX-RDNA1 (GPL-3.0-or-later), "mesh records". The
//! title's mesh program runs as a compute program whose groups each write a
//! record of what they output (`larp_shader::emit::mesh_records`) into one
//! buffer of ours, then a draw of ours reads the records back: one instance a
//! group, three vertices a primitive (`crate::pipeline::host::MeshRecords`,
//! `crate::draw`).
//!
//! The buffer is used in generations (`HostList::records_place`,
//! `HostList::records_indirect`): within one, every part of a dispatch writes
//! at a place of its own, so only its own draw waits for it (an enhanced
//! buffer barrier from compute shading to vertex shading, [`written`]). A
//! list's first use, a direct part the first quarter (the direct parts'
//! region) has no room left for, and every [`EXECUTIONS_PER_GENERATION`]th
//! indirect execution start a new generation: the earlier draws' reads and
//! compute passes' writes are waited for first ([`reuse`]).
//!
//! An indirect execution of mesh dispatches is one compute pass of ours
//! ([`indirect_commands`]) that turns the title's records into a dispatch
//! and a draw each, every record's groups at a place of their own in the
//! rest of the buffer, the indirect region, after what the generation's
//! earlier executions took (a cursor the pass keeps on the card, at the end
//! of the buffer), then one indirect execution of the compute passes and one
//! of the draws, whose command signatures set the records' view of each
//! command ([`signature`]). Groups the region has no room left for run
//! nothing and are counted ([`stats`]).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::core::{Interface, s};

/// The records' buffer.
pub(crate) struct Records {
    pub(crate) buffer: ID3D12Resource,
    pub(crate) gpu: u64,
    pub(crate) bytes: u64,
}

// SAFETY: D3D12 resources are free-threaded.
unsafe impl Send for Records {}
// SAFETY: as above; nothing here changes after it is made.
unsafe impl Sync for Records {}

/// Bytes of the buffer: `LARP_MESH_RECORDS_MB` (32 to 1024), else 256 MiB
/// (LumeGX-RDNA1 runs two halves of 128 MiB: with 64 a quarter of a busy
/// street's parts were extra ones).
fn bytes() -> u64 {
    let mb = std::env::var("LARP_MESH_RECORDS_MB")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map_or(256, |mb| mb.clamp(32, 1024));
    mb << 20
}

/// The records' buffer, made on first use; none if the host gives no memory
/// for it (said once).
pub(crate) fn records() -> Option<&'static Records> {
    static MADE: OnceLock<Option<Records>> = OnceLock::new();
    MADE.get_or_init(|| {
        let host = crate::host::host()?;
        let size = bytes();
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut made: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a buffer (buffers have no layout; the
        // records' barriers are buffer barriers).
        let r = unsafe {
            host.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut made)
        };
        let buffer = match (r, made) {
            (Ok(()), Some(b)) => b,
            (r, _) => {
                tracing::warn!(error = ?r.err(), size, "mesh records: no buffer, mesh dispatches are dropped");
                return None;
            }
        };
        crate::hostmem::committed(crate::hostmem::Pool::Bind, &heap, &buffer);
        crate::host::note_buffer("mesh records", &buffer, size);
        crate::host::name(&buffer, || "mesh records".to_owned());
        // SAFETY: a plain query of a live buffer.
        let gpu = unsafe { buffer.GetGPUVirtualAddress() };
        tracing::info!(mib = size >> 20, "mesh records: buffer made");
        Some(Records { buffer, gpu, bytes: size })
    })
    .as_ref()
}

/// Bytes of the direct parts' region, the buffer's first quarter: the most
/// one part of a direct dispatch takes.
pub(crate) fn direct_bytes(r: &Records) -> u64 {
    r.bytes / 4
}

/// The indirect region (its GPU address and bytes): the rest of the buffer
/// but its last 256 bytes, the cursor's.
fn indirect_region(r: &Records) -> (u64, u64) {
    (r.gpu + direct_bytes(r), r.bytes - direct_bytes(r) - 256)
}

/// Indirect executions a generation takes at most. LumeGX-RDNA1 measured a
/// busy street's batches of 128 at 62 MB at most; 64 in 192 MB leaves room.
pub(crate) const EXECUTIONS_PER_GENERATION: u32 = 64;

/// What a host list took of the buffer since its last wait for it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Use {
    /// Bytes of the direct parts' region.
    pub(crate) direct: u64,
    /// Indirect executions.
    pub(crate) runs: u32,
    /// The card's cursor of the indirect region is still owed its reset.
    pub(crate) reset: bool,
}

impl Use {
    /// For the next part (`indirect` none: a direct one of `bytes`), the
    /// generation it fits in, else none (a new one is owed); then its place
    /// in the direct region and whether the cursor starts over.
    /// (`room`: bytes of the direct parts' region.)
    pub(crate) fn take(&mut self, room: u64, direct: Option<u64>) -> Option<(u64, bool)> {
        match direct {
            Some(bytes) => {
                if self.direct + bytes > room {
                    return None;
                }
                let at = self.direct;
                self.direct = (at + bytes).next_multiple_of(256);
                Some((at, false))
            }
            None => {
                if self.runs >= EXECUTIONS_PER_GENERATION {
                    return None;
                }
                self.runs += 1;
                Some((0, std::mem::take(&mut self.reset)))
            }
        }
    }
}

/// Before a part's compute pass writes a place the list used before (the
/// ring went round, or the list's first part): the earlier draws' reads and
/// compute passes' writes of the buffer are done.
pub(crate) fn reuse(list: &crate::host::HostList, r: &Records) {
    REUSES.fetch_add(1, Relaxed);
    crate::barriers::records(list, &r.buffer, false);
}

/// After a part's compute pass: its records written before its draw's vertex
/// shading reads them.
pub(crate) fn written(list: &crate::host::HostList, r: &Records) {
    crate::barriers::records(list, &r.buffer, true);
}

// ---------------------------------------------------------------------------
// Counts for the log and the Save report.

static MADE_PIPELINES: AtomicU64 = AtomicU64::new(0);
static DIRECT: AtomicU64 = AtomicU64::new(0);
static DIRECT_CUT: AtomicU64 = AtomicU64::new(0);
static INDIRECT: AtomicU64 = AtomicU64::new(0);
static INDIRECT_DROPPED: AtomicU64 = AtomicU64::new(0);
static REUSES: AtomicU64 = AtomicU64::new(0);
static REFUSED: std::sync::Mutex<Vec<(&'static str, u64)>> = std::sync::Mutex::new(Vec::new());

/// A mesh pipeline was made as records.
pub(crate) fn made() {
    MADE_PIPELINES.fetch_add(1, Relaxed);
}

/// A mesh pipeline got no records pipeline, for `reason`.
pub(crate) fn refused(reason: &'static str) {
    let mut r = REFUSED.lock().unwrap_or_else(|e| e.into_inner());
    match r.iter_mut().find(|(w, _)| *w == reason) {
        Some((_, n)) => *n += 1,
        None => r.push((reason, 1)),
    }
}

/// A direct mesh dispatch ran as records; `cut`: its groups past 65,535.
pub(crate) fn direct(cut: u32) {
    let n = DIRECT.fetch_add(1, Relaxed) + 1;
    DIRECT_CUT.fetch_add(u64::from(cut), Relaxed);
    if n == 1 {
        tracing::info!("mesh records: the first mesh dispatch run as records");
    }
}

/// An indirect execution of mesh dispatches ran as records; `dropped`: it
/// could not be recorded.
pub(crate) fn indirect(dropped: bool) {
    let n = INDIRECT.fetch_add(1, Relaxed) + 1;
    if dropped {
        INDIRECT_DROPPED.fetch_add(1, Relaxed);
    }
    if n == 1 {
        tracing::info!("mesh records: the first indirect mesh execution run as records");
    }
}

/// What mesh records did so far, for the Save report: `None` on a host that
/// runs mesh shaders.
pub(crate) fn report() -> Option<String> {
    if !larp_shader::emit::host_mesh_records() {
        return None;
    }
    let gpu = stats().map(|s| s.read()).unwrap_or_default();
    let refused = REFUSED.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut text = format!(
        "mesh records (no host mesh shaders): {} pipelines made, {} direct dispatches ({} groups past 65,535 cut), \
         {} indirect executions ({} not recorded), {} waits for the ring; on the card: {} records run, {} groups past \
         an execution's room left out, {} unfilled records (over 65,535 groups) run empty, largest record {} groups",
        MADE_PIPELINES.load(Relaxed),
        DIRECT.load(Relaxed),
        DIRECT_CUT.load(Relaxed),
        INDIRECT.load(Relaxed),
        INDIRECT_DROPPED.load(Relaxed),
        REUSES.load(Relaxed),
        gpu[0],
        gpu[1],
        gpu[3],
        gpu[2],
    );
    for (why, n) in refused {
        text.push_str(&format!("; not made or left out {n}x: {why}"));
    }
    Some(text)
}

/// [`report`] in the log, with the frame rate's line.
pub(crate) fn log_report() {
    if let Some(text) = report() {
        tracing::info!("{text}");
    }
}

/// Words the indirect pass counts in, CPU-visible: records run, groups left
/// out for want of room, the largest group count a record asked, and
/// records that asked more than 65,535 groups (unfilled: all ones).
pub(crate) struct Stats {
    buffer: ID3D12Resource,
    data: *mut u8,
    pub(crate) gpu: u64,
}

// SAFETY: a persistently mapped buffer the card writes by atomics and the CPU
// only reads.
unsafe impl Send for Stats {}
// SAFETY: as above.
unsafe impl Sync for Stats {}

impl Stats {
    fn read(&self) -> [u64; 4] {
        let mut out = [0u64; 4];
        for (k, o) in out.iter_mut().enumerate() {
            // SAFETY: the mapping holds 4 words; a racy read of a counter.
            *o = u64::from(unsafe { self.data.cast::<u32>().add(k).read_volatile() });
        }
        out
    }
}

pub(crate) fn stats() -> Option<&'static Stats> {
    static MADE: OnceLock<Option<Stats>> = OnceLock::new();
    MADE.get_or_init(|| {
        let (buffer, data) = crate::host::host()?.shared_buffer(crate::hostmem::Pool::Bind, 256)?;
        // SAFETY: the new mapping holds 256 bytes.
        unsafe { std::ptr::write_bytes(data, 0, 16) };
        crate::host::name(&buffer, || "mesh records: counts".to_owned());
        // SAFETY: a plain query of a live buffer.
        let gpu = unsafe { buffer.GetGPUVirtualAddress() };
        Some(Stats { buffer, data, gpu })
    })
    .as_ref()
}

// ---------------------------------------------------------------------------
// Indirect executions.

/// Bytes of one command the pass writes: the records' address (two words),
/// then a dispatch (three words and one unused) or a draw (four words).
pub(crate) const COMMAND_BYTES: u64 = 24;

/// The most records an indirect execution run as records takes; more are
/// dropped (said once). Their group counts' sum stays within 32 bits.
pub(crate) const MOST_RECORDS: u32 = 16_384;

const SOURCE: &str = r#"
cbuffer Args : register(b0) {
    uint stride_words;
    uint records;
    uint args_word;
    uint has_count;
    uint count_word;
    uint record_bytes;
    uint region_bytes;
    uint corners;
    uint base_lo;
    uint base_hi;
    uint draw_word;
    uint count_out_word;
    uint reset;
};
StructuredBuffer<uint> src : register(t0);
StructuredBuffer<uint> count_buf : register(t1);
RWStructuredBuffer<uint> dst : register(u0);
RWStructuredBuffer<uint> stats : register(u1);
RWStructuredBuffer<uint> cursor : register(u2);

static const uint THREADS = 256u;
static const uint MOST = 65535u;
groupshared uint sums[256];
groupshared uint place_base;
groupshared uint room;

// A record's groups: none past the count, none for an unfilled record (more
// than a dispatch runs: the title leaves all ones) or an empty one. The
// title's mesh programs are one-dimensional: y and z only say whether any
// group runs.
uint groups_of(uint i, uint n) {
    if (i >= n) {
        return 0u;
    }
    uint at = args_word + i * stride_words;
    uint x = src[at];
    uint y = src[at + 1u];
    uint z = src[at + 2u];
    if (x > MOST || y == 0u || z == 0u) {
        return 0u;
    }
    return x;
}

[numthreads(256, 1, 1)]
void main(uint t : SV_GroupIndex) {
    uint n = records;
    if (has_count != 0u) {
        n = min(n, count_buf[count_word]);
    }
    uint per = (records + THREADS - 1u) / THREADS;
    uint first = min(t * per, records);
    uint last = min(first + per, records);
    uint sum = 0u;
    uint unfilled = 0u;
    uint largest = 0u;
    for (uint i = first; i < last; i++) {
        uint g = groups_of(i, n);
        sum += g;
        largest = max(largest, g);
        if (i < n && src[args_word + i * stride_words] > MOST) {
            unfilled += 1u;
        }
    }
    sums[t] = sum;
    GroupMemoryBarrierWithGroupSync();
    for (uint d = 1u; d < THREADS; d <<= 1u) {
        uint v = t >= d ? sums[t - d] : 0u;
        GroupMemoryBarrierWithGroupSync();
        sums[t] += v;
        GroupMemoryBarrierWithGroupSync();
    }
    // The region's bytes the generation's earlier executions took (none
    // after a wait for the ring), then this execution's.
    if (t == 0u) {
        uint total = sums[THREADS - 1u];
        uint used = reset != 0u ? 0u : min(cursor[0], region_bytes);
        uint left = (region_bytes - used) / record_bytes;
        cursor[0] = used + min(total, left) * record_bytes;
        place_base = used;
        room = left;
    }
    GroupMemoryBarrierWithGroupSync();
    uint capacity = room;
    uint start = sums[t] - sum;
    uint dropped = 0u;
    for (uint j = first; j < last; j++) {
        uint g = groups_of(j, n);
        uint k = start < capacity ? min(g, capacity - start) : 0u;
        dropped += g - k;
        uint off = place_base + (k != 0u ? start * record_bytes : 0u);
        uint lo = base_lo + off;
        uint hi = base_hi + (lo < base_lo ? 1u : 0u);
        uint w = j * 6u;
        dst[w] = lo;
        dst[w + 1u] = hi;
        dst[w + 2u] = k;
        dst[w + 3u] = 1u;
        dst[w + 4u] = 1u;
        dst[w + 5u] = 0u;
        uint dw = draw_word + j * 6u;
        dst[dw] = lo;
        dst[dw + 1u] = hi;
        dst[dw + 2u] = corners;
        dst[dw + 3u] = k;
        dst[dw + 4u] = 0u;
        dst[dw + 5u] = 0u;
        start += g;
    }
    if (t == 0u) {
        dst[count_out_word] = n;
        uint was;
        InterlockedAdd(stats[0], n, was);
    }
    uint was2;
    if (dropped != 0u) {
        InterlockedAdd(stats[1], dropped, was2);
    }
    if (largest != 0u) {
        InterlockedMax(stats[2], largest, was2);
    }
    if (unfilled != 0u) {
        InterlockedAdd(stats[3], unfilled, was2);
    }
}
"#;

/// Words of the pass's constants.
const CONSTANTS: u32 = 13;

struct Pass {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Pass {}
// SAFETY: as above.
unsafe impl Sync for Pass {}

fn pass() -> Option<&'static Pass> {
    static MADE: OnceLock<Option<Pass>> = OnceLock::new();
    MADE.get_or_init(|| match make_pass() {
        Ok(p) => Some(p),
        Err(e) => {
            tracing::warn!(error = %e, "mesh records: no pass for indirect executions, they are dropped");
            None
        }
    })
    .as_ref()
}

fn make_pass() -> windows::core::Result<Pass> {
    let device = &crate::host::host().ok_or_else(windows::core::Error::empty)?.device;
    let mut code: Option<ID3DBlob> = None;
    let mut errors: Option<ID3DBlob> = None;
    // SAFETY: the source and names live through the call; out pointers ours.
    let compiled = unsafe {
        D3DCompile(
            SOURCE.as_ptr().cast(),
            SOURCE.len(),
            s!("meshrecords"),
            None,
            None,
            s!("main"),
            s!("cs_5_1"),
            0,
            0,
            &mut code,
            Some(&mut errors),
        )
    };
    if let Err(e) = compiled {
        if let Some(errors) = errors {
            // SAFETY: the blob's own bytes.
            let text = unsafe { std::slice::from_raw_parts(errors.GetBufferPointer().cast::<u8>(), errors.GetBufferSize()) };
            tracing::warn!("mesh records: the indirect pass did not compile: {}", String::from_utf8_lossy(text));
        }
        return Err(e);
    }
    let code = code.ok_or_else(windows::core::Error::empty)?;
    let root = crate::host::root_signature_from_params(
        device,
        &[
            crate::host::root_param_constants(0, CONSTANTS),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_SRV, 0),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_SRV, 1),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 0),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 1),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 2),
        ],
    )?;
    // SAFETY: the blob's own bytes, and a live root signature.
    unsafe {
        let bytes = std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize());
        let pso = crate::host::own_pipeline(device, &D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::transmute_copy(&root),
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: bytes.as_ptr().cast(), BytecodeLength: bytes.len() },
            ..Default::default()
        })?;
        crate::host::name(&pso, || "mesh records: indirect pass".to_owned());
        Ok(Pass { root, pso })
    }
}

/// Where an indirect execution's commands are: the scratch buffer, the
/// dispatches', the draws' and the count's byte offsets in it.
pub(crate) struct Commands {
    pub(crate) buffer: ID3D12Resource,
    pub(crate) dispatches: u64,
    pub(crate) draws: u64,
    pub(crate) count: u64,
}

/// Records, in `list`, the pass that turns the `records` mesh dispatch
/// records at `src` (`stride` bytes apart; `count` bounds them) into a
/// compute pass and a draw each (records of `record_bytes`, draws of
/// `corners` vertices), their records in the indirect region, and the wait
/// of the executions that read them. None if it cannot be recorded.
pub(crate) fn indirect_commands(
    list: &crate::host::HostList,
    r: &Records,
    src: (&ID3D12Resource, u64),
    count: Option<(&ID3D12Resource, u64)>,
    (stride, records): (u32, u32),
    (record_bytes, corners): (u32, u32),
) -> Option<Commands> {
    if records == 0 || records > MOST_RECORDS || !stride.is_multiple_of(4) || stride < 12 || !src.1.is_multiple_of(4) || record_bytes == 0 {
        return None;
    }
    if count.is_some_and(|(_, at)| at % 4 != 0) {
        return None;
    }
    let (p, stats) = (pass()?, stats()?);
    let reset = list.records_indirect(r)?;
    let (region, region_bytes) = indirect_region(r);
    let each = u64::from(records) * COMMAND_BYTES;
    // The dispatches, the draws, then the count word; 8 bytes spare to align.
    let (dst, slot) = list.indirect_slot(2 * each + 4 + 8)?;
    let at = slot.next_multiple_of(8);
    // SAFETY: plain queries of live buffers.
    let (src_gpu, dst_gpu) = unsafe { (src.0.GetGPUVirtualAddress(), dst.GetGPUVirtualAddress()) };
    let (count_gpu, count_word, has_count) = match count {
        // SAFETY: a plain query of a live buffer.
        Some((b, off)) => (unsafe { b.GetGPUVirtualAddress() }, (off / 4) as u32, 1u32),
        None => (src_gpu, 0, 0),
    };
    let constants: [u32; CONSTANTS as usize] = [
        stride / 4,
        records,
        (src.1 / 4) as u32,
        has_count,
        count_word,
        record_bytes,
        region_bytes as u32,
        corners,
        region as u32,
        (region >> 32) as u32,
        (each / 4) as u32,
        (2 * each / 4) as u32,
        u32::from(reset),
    ];
    list.note_gpu_work();
    #[cfg(feature = "diagnostics")]
    list.note_op(|| format!("mesh records: commands of {records} record(s) (ours)"));
    let l = &list.list;
    // SAFETY: an open list; our root signature and pipeline; the buffers live
    // while the list holds them (the scratch buffer is the list's, the title's
    // arguments' host copy is kept by the caller, ours for the process).
    unsafe {
        l.SetComputeRootSignature(&p.root);
        crate::pipeline::host::set_own_pipeline(l, &p.pso);
        l.SetComputeRoot32BitConstants(0, CONSTANTS, constants.as_ptr().cast(), 0);
        l.SetComputeRootShaderResourceView(1, src_gpu);
        l.SetComputeRootShaderResourceView(2, count_gpu);
        l.SetComputeRootUnorderedAccessView(3, dst_gpu + at);
        l.SetComputeRootUnorderedAccessView(4, stats.gpu);
        l.SetComputeRootUnorderedAccessView(5, r.gpu + r.bytes - 256);
        l.Dispatch(1, 1, 1);
    }
    list.keep(&stats.buffer);
    list.keep(&r.buffer);
    crate::barriers::clamp_after(list, &dst);
    Some(Commands { buffer: dst, dispatches: at, draws: at + each, count: at + 2 * each })
}

/// The command signature of a mesh records pipeline's compute pass (`draw`
/// false: the records' address into root parameter `param`, then a dispatch)
/// or of its draw (the address, then a draw), under `root`, made once.
pub(crate) fn signature(root: &ID3D12RootSignature, param: u32, draw: bool) -> Option<ID3D12CommandSignature> {
    type Made = Vec<(usize, u32, bool, ID3D12RootSignature, ID3D12CommandSignature)>;
    static MADE: std::sync::Mutex<Made> = std::sync::Mutex::new(Vec::new());
    let key = root.as_raw() as usize;
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((.., s)) = made.iter().find(|(k, p, d, ..)| (*k, *p, *d) == (key, param, draw)) {
        return Some(s.clone());
    }
    let arguments = [
        D3D12_INDIRECT_ARGUMENT_DESC {
            Type: D3D12_INDIRECT_ARGUMENT_TYPE_UNORDERED_ACCESS_VIEW,
            Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 {
                UnorderedAccessView: D3D12_INDIRECT_ARGUMENT_DESC_0_4 { RootParameterIndex: param },
            },
        },
        D3D12_INDIRECT_ARGUMENT_DESC {
            Type: if draw { D3D12_INDIRECT_ARGUMENT_TYPE_DRAW } else { D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH },
            ..Default::default()
        },
    ];
    let desc = D3D12_COMMAND_SIGNATURE_DESC {
        ByteStride: COMMAND_BYTES as u32,
        NumArgumentDescs: arguments.len() as u32,
        pArgumentDescs: arguments.as_ptr(),
        NodeMask: 0,
    };
    let mut signature: Option<ID3D12CommandSignature> = None;
    // SAFETY: a description of two arguments under `root`, which has `param`.
    let r = unsafe { crate::host::host()?.device.CreateCommandSignature(&desc, root, &mut signature) };
    match (r, signature) {
        (Ok(()), Some(s)) => {
            made.push((key, param, draw, root.clone(), s.clone()));
            Some(s)
        }
        (r, _) => {
            tracing::warn!(error = ?r.err(), param, draw, "mesh records: no command signature, indirect mesh executions are dropped");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_pass_source_declares_what_the_root_signature_binds() {
        let s = super::SOURCE;
        for decl in ["register(b0)", "register(t0)", "register(t1)", "register(u0)", "register(u1)"] {
            assert!(s.contains(decl), "{decl}");
        }
        // Thirteen constants, in the order `indirect_commands` writes them.
        let body = s.split("cbuffer Args : register(b0) {").nth(1).unwrap().split("};").next().unwrap();
        assert_eq!(body.matches("uint ").count(), super::CONSTANTS as usize);
    }

    #[test]
    fn group_sums_stay_within_32_bits() {
        assert!(u64::from(super::MOST_RECORDS) * 65_535 < 1 << 32);
        assert_eq!(super::COMMAND_BYTES % 8, 0);
        // The largest buffer's indirect region is addressed in 32 bits.
        assert!(1024u64 << 20 < 1 << 32);
    }

    #[test]
    fn generations_end_where_a_region_is_full_or_after_their_executions() {
        let room = 64 << 20;
        let mut u = super::Use { reset: true, ..Default::default() };
        assert_eq!(u.take(room, Some(100)), Some((0, false)));
        assert_eq!(u.take(room, Some(10)), Some((256, false)));
        assert_eq!(u.take(room, None), Some((0, true)));
        assert_eq!(u.take(room, None), Some((0, false)));
        assert_eq!(u.take(room, Some(64 << 20)), None);
        for _ in 2..super::EXECUTIONS_PER_GENERATION {
            assert!(u.take(room, None).is_some());
        }
        assert_eq!(u.take(room, None), None);
    }
}
