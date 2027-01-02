//! The console's 16-bit attribute pairs kept packed (`super::hpairs`): a console vertex program
//! and a mesh program exporting two parameters of 16-bit pairs, and the pixel program reading
//! them, in their normal and paired forms.
//!
//! The producers: rows 1 and 2 (`TEXCOORD0`, `TEXCOORD1`, two 16-bit values each, declared
//! constant) in parameter 0, rows 3 and 4 (`TEXCOORD2`, `TEXCOORD3`, linear) in parameter 1, as the
//! console packs them (two per dword); the position of a triangle over the whole target from the
//! vertex's number. The pixel program: parameter 0 flat (`v_interp_mov_f32` P0 of each dword), the
//! low half of parameter 1's first dword interpolated (`v_interp_p1ll_f16`, `v_interp_p2_f16`).

use super::container::SigElement;
use super::hpairs;
use super::lower;
use crate::dxbc::FourCC;
use crate::native::{HwStage, NativeProgram, PsInput, StageIo, Usage, VsOutput};
use crate::{io, ir, resource, structure};

const S_ENDPGM: u32 = 0xBF81_0000;

/// What the producers export in parameter 0, dword 0 (the first vertex's: they XOR it with the
/// vertex's number): an f16 signalling NaN low, a negative denormal high.
const PARAM0_DWORD0: u32 = 0x8001_7C01;
/// Parameter 0, dword 1: -0 low, the largest f16 high.
const PARAM0_DWORD1: u32 = 0x7BFF_8000;
/// Parameter 1, dwords 0 and 1: 1.0 and 2.0, 0.5 and -1.0.
const PARAM1: [u32; 2] = [0x4000_3C00, 0xBC00_3800];

const fn vop1(op: u32, vdst: u32, src0: u32) -> u32 {
    0x7E00_0000 | vdst << 17 | op << 9 | (src0 & 0x1FF)
}

const fn vop2(op: u32, vdst: u32, vsrc1: u32, src0: u32) -> u32 {
    op << 25 | vdst << 17 | vsrc1 << 9 | (src0 & 0x1FF)
}

const fn vop3(op: u32, vdst: u32, src0: u32, src1: u32, src2: u32) -> [u32; 2] {
    [
        0x35 << 26 | (op & 0x3FF) << 16 | vdst,
        (src2 & 0x1FF) << 18 | (src1 & 0x1FF) << 9 | (src0 & 0x1FF),
    ]
}

/// VINTRP `op vdst, vsrc, attr<attr>.<chan>` (op 2: `v_interp_mov_f32`, vsrc 2: P0).
const fn vintrp(op: u32, vdst: u32, attr: u32, chan: u32, vsrc: u32) -> u32 {
    0xC800_0000 | vdst << 18 | op << 16 | attr << 10 | chan << 8 | vsrc
}

/// `exp <target> v[srcs]` with the channels `en` enables.
const fn exp(target: u32, en: u32, done: bool, vm: bool, srcs: [u32; 4]) -> [u32; 2] {
    [
        0xF800_0000 | (vm as u32) << 12 | (done as u32) << 11 | target << 4 | en,
        srcs[3] << 24 | srcs[2] << 16 | srcs[1] << 8 | srcs[0],
    ]
}

/// A 32-bit element of four columns at `row` (`kind`: 3 position, 16 target; `comp` its type).
fn whole_row(name: &str, kind: u8, comp: u8, interp: u8, row: u32) -> SigElement {
    SigElement {
        name: name.into(),
        index: 0,
        kind,
        comp,
        interp,
        row: Some(row),
        col: 0,
        cols: 4,
        usage: 0,
        half: false,
    }
}

/// `TEXCOORD<index>`: two 16-bit floats at `row` (columns `col` and the next).
fn halves(index: u32, interp: u8, row: u32, col: u8) -> SigElement {
    SigElement {
        name: "TEXCOORD".into(),
        index,
        kind: 0,
        comp: 9,
        interp,
        row: Some(row),
        col,
        cols: 2,
        usage: 0,
        half: true,
    }
}

/// The console signature between the producers and the pixel program: the position, then the
/// 16-bit rows (the first two constant, as the producers' PSV0 says, the last two linear).
fn varyings() -> Vec<SigElement> {
    vec![
        whole_row("SV_Position", 3, 9, 4, 0),
        halves(0, 1, 1, 0),
        halves(1, 1, 2, 0),
        halves(2, 2, 3, 0),
        halves(3, 2, 4, 0),
    ]
}

/// The code both producers run once the vertex's number is in `v0`: the triangle's corner of
/// that number, (-1, -1), (3, -1) or (-1, 3), then parameters 0 and 1.
fn producer_code(words: &mut Vec<u32>) {
    position_code(words);
    parameter_code(words);
}

/// Parameters 0 and 1, and the program's end.
fn parameter_code(words: &mut Vec<u32>) {
    words.extend([vop2(0x1D, 5, 0, 0xFF), PARAM0_DWORD0]); // v_xor_b32 v5, lit, v0
    words.extend([vop1(0x01, 6, 0xFF), PARAM0_DWORD1]);
    words.extend([vop1(0x01, 7, 0xFF), PARAM1[0]]);
    words.extend([vop1(0x01, 8, 0xFF), PARAM1[1]]);
    words.extend(exp(32, 0x3, false, false, [5, 6, 0, 0])); // exp param0 v5, v6
    words.extend(exp(33, 0x3, false, false, [7, 8, 0, 0])); // exp param1 v7, v8
    words.push(S_ENDPGM);
}

/// The corner of the triangle over the whole target of the vertex's number (in `v0`), (-1, -1),
/// (3, -1) or (-1, 3), exported as the position (`v1` to `v4`).
fn position_code(words: &mut Vec<u32>) {
    const V: u32 = 256;
    words.extend([
        vop2(0x1B, 1, 0, 0x81), // v_and_b32 v1, 1, v0
        vop2(0x1B, 2, 0, 0x82), // v_and_b32 v2, 2, v0
        vop1(0x06, 1, V + 1),   // v_cvt_f32_u32 v1, v1
        vop1(0x06, 2, V + 2),   // v_cvt_f32_u32 v2, v2
    ]);
    words.extend(vop3(0x14B, 1, V + 1, 246, 243)); // v_fma_f32 v1, v1, 4.0, -1.0
    words.extend(vop3(0x14B, 2, V + 2, 244, 243)); // v_fma_f32 v2, v2, 2.0, -1.0
    words.push(vop1(0x01, 3, 128)); // v_mov_b32 v3, 0
    words.push(vop1(0x01, 4, 242)); // v_mov_b32 v4, 1.0
    words.extend(exp(12, 0xF, true, false, [1, 2, 3, 4])); // exp pos0 v1, v2, v3, v4 done
}

/// The stage data of the producers' parameters: rows 1 and 3, each with its partner after it.
fn producer_outputs() -> Vec<VsOutput> {
    let output = |row, param| VsOutput {
        usage: Usage::Generic,
        row,
        param,
        fp16: true,
        pack2: true,
    };
    vec![output(1, 0), output(3, 1)]
}

/// The console vertex program (the vertex's number in `v0`): (program, its output signature).
fn console_vs() -> (NativeProgram, Vec<SigElement>) {
    let mut words = Vec::new();
    producer_code(&mut words);
    let native = NativeProgram {
        stage: HwStage::Vs,
        wave64: false,
        vgprs: 9,
        layout: Vec::new(),
        used: Vec::new(),
        io: StageIo::Vs {
            inputs: Vec::new(),
            outputs: producer_outputs(),
        },
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    };
    (native, varyings())
}

/// The console pixel program: (program, its input signature, its output signature). It writes
/// parameter 0's two dwords (flat) to the target's x and y, and the interpolated low half of
/// parameter 1's first dword to the low half of z and w.
fn console_ps() -> (NativeProgram, Vec<SigElement>, Vec<SigElement>) {
    const V: u32 = 256;
    let mut words = vec![
        vintrp(2, 2, 0, 0, 2), // v_interp_mov_f32 v2, p0, attr0.x
        vintrp(2, 3, 0, 1, 2), // v_interp_mov_f32 v3, p0, attr0.y
        vop1(0x01, 4, 128),    // v_mov_b32 v4, 0
    ];
    words.extend(vop3(0x342, 5, 1, V, 0)); // v_interp_p1ll_f16 v5, v0, attr1.x
    words.extend(vop3(0x35A, 4, 1, V + 1, V + 5)); // v_interp_p2_f16 v4, v1, attr1.x, v5
    words.extend(exp(0, 0xF, true, true, [2, 3, 4, 4])); // exp mrt0 v2, v3, v4, v4 done vm
    words.push(S_ENDPGM);
    let input = |row, attr, flat| PsInput {
        usage: Usage::Generic,
        row,
        mask: 3,
        attr,
        flat,
        fp16: true,
        pack2: true,
        row2: row + 1,
    };
    let native = NativeProgram {
        stage: HwStage::Ps,
        wave64: false,
        vgprs: 8,
        layout: Vec::new(),
        used: Vec::new(),
        io: StageIo::Ps {
            inputs: vec![input(1, 0, true), input(3, 1, false)],
            // PERSP_CENTER_ENA: i and j in v0 and v1.
            input_addr: 1 << 1,
            db_shader_control: 0,
            cb_shader_mask: 0xF,
            patches: Vec::new(),
        },
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    };
    let target = whole_row("SV_Target", 16, 5, 0, 0);
    (native, varyings(), vec![target])
}

/// `native` lowered with these console signatures, or why it was not; validated where `dxil.dll`
/// is.
fn try_lowered(
    native: &NativeProgram,
    inputs: Vec<SigElement>,
    outputs: Vec<SigElement>,
) -> Result<lower::Lowered, String> {
    let lowered = lowered_as_is(native, inputs, outputs)?;
    if let Ok(mut v) =
        super::validator::Validator::load(super::validator::Validator::default_path().as_deref())
    {
        v.validate(&mut lowered.dxil.clone())
            .map_err(|e| format!("DXIL validation failed: {e}"))?;
    }
    Ok(lowered)
}

/// `native` lowered with these console signatures, or why it was not, not validated.
fn lowered_as_is(
    native: &NativeProgram,
    inputs: Vec<SigElement>,
    outputs: Vec<SigElement>,
) -> Result<lower::Lowered, String> {
    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("ir::build");
    let st = structure::structure(&p).expect("structure");
    let res =
        resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resource::track");
    let stage_io = io::raise(&p, native).expect("io::raise");
    lower::lower(&lower::Parts {
        native,
        p: &p,
        st: &st,
        io: &stage_io,
        res: &res,
        inputs,
        outputs,
        prims: Vec::new(),
        mesh_stride: 0,
    })
    .map_err(|e| e.to_string())
}

/// The container `native` lowers to.
fn shader(native: &NativeProgram, inputs: Vec<SigElement>, outputs: Vec<SigElement>) -> Vec<u8> {
    try_lowered(native, inputs, outputs).expect("lower").dxil
}

/// The console mesh program: one wave of 32 lanes; lane n is vertex n (n < 3) of the vertex
/// program's triangle, with its parameters, and lane 0's primitive is that triangle from vertex 1
/// (indices 1, 2, 0): its flat values are vertex 1's. (program, its vertex output signature).
fn console_ms() -> (NativeProgram, Vec<SigElement>) {
    // v_mbcnt_lo_u32_b32 v0, -1, 0: the lane's number, its vertex's.
    let mut words = vec![0xD765_0000, 193 | 128 << 9];
    // v_mov_b32 v9, (1, 2, 0); exp prim v9 done
    words.extend([vop1(0x01, 9, 0xFF), 2 << 10 | 1]);
    words.extend(exp(20, 0x1, true, false, [9, 0, 0, 0]));
    producer_code(&mut words);
    let native = NativeProgram {
        stage: HwStage::Ms,
        wave64: false,
        vgprs: 10,
        layout: Vec::new(),
        used: Vec::new(),
        io: StageIo::Ms(crate::native::MeshIo {
            outputs: producer_outputs(),
            clip_cntl: 0,
            threads: 32,
            max_vertices: 3,
            max_primitives: 1,
            topology: 2,
            lds_bytes: 0,
        }),
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    };
    (native, varyings())
}

/// The form of a translation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    /// The normal one.
    Off,
    /// The paired one ([`hpairs::translate_paired`]).
    On,
}

/// `f` with this thread translating the form `level`.
fn at<T>(level: Level, f: impl FnOnce() -> T) -> T {
    match level {
        Level::Off => f(),
        Level::On => hpairs::with_packing(f),
    }
}

/// The elements of an emitted container's signature part.
fn signature_of(dxil: &[u8], fourcc: FourCC) -> Vec<SigElement> {
    let c = crate::dxbc::Container::parse(dxil).expect("a container");
    super::signature(c.part(fourcc).expect("the signature part").data).expect("a signature")
}

/// The components of the elements that carry values between the stages (no system value: the
/// pixel's barycentrics come from the rasterizer).
fn components(elements: &[SigElement]) -> u32 {
    elements
        .iter()
        .filter(|e| e.kind == 0)
        .map(|e| u32::from(e.cols))
        .sum()
}

/// (name, index, component type, row, column, columns) of the non-system elements, sorted.
fn varyings_of(elements: &[SigElement]) -> Vec<(String, u32, u8, Option<u32>, u8, u8)> {
    let mut v: Vec<_> = elements
        .iter()
        .filter(|e| e.kind == 0)
        .map(|e| (e.name.clone(), e.index, e.comp, e.row, e.col, e.cols))
        .collect();
    v.sort();
    v
}

fn names(dxil: &[u8]) -> Vec<String> {
    super::lower::int_image_load_tests::dxil_names(dxil)
}

/// The vertex, pixel and mesh programs translated at `level`.
fn translated(level: Level) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    at(level, || {
        let (vs, outputs) = console_vs();
        let (ps, inputs, targets) = console_ps();
        let (ms, mesh_outputs) = console_ms();
        (
            shader(&vs, Vec::new(), outputs),
            shader(&ps, inputs, targets),
            shader(&ms, Vec::new(), mesh_outputs),
        )
    })
}

/// The normal forms of the vertex, mesh and pixel programs declare each element of the console's
/// signature as an element of its own, at its row and columns, none of them a u32 element.
#[test]
fn off_the_translations_are_as_before() {
    let (vs, ps, ms) = translated(Level::Off);
    let console = varyings_of(&varyings());
    for (stage, dxil, part) in [
        ("vertex", &vs, FourCC::OSG1),
        ("pixel", &ps, FourCC::ISG1),
        ("mesh", &ms, FourCC::OSG1),
    ] {
        assert_eq!(varyings_of(&signature_of(dxil, part)), console, "{stage}");
    }
}

/// Both parameters (two dwords of 16-bit pairs each, one read flat, one interpolated) are one u32
/// element of two components at their first row, named after their first element, in the vertex
/// and mesh programs' outputs and in the pixel program's inputs alike.
#[test]
fn pairs_take_one_component_per_console_dword_on_both_sides() {
    let (vs0, ps0, ms0) = translated(Level::Off);
    let (vs, ps, ms) = translated(Level::On);
    let packed = |index, row| ("TEXCOORD".to_owned(), index, 5, Some(row), 0, 2);
    for (stage, on, off, part) in [
        ("vertex", &vs, &vs0, FourCC::OSG1),
        ("mesh", &ms, &ms0, FourCC::OSG1),
        ("pixel", &ps, &ps0, FourCC::ISG1),
    ] {
        let (now, before) = (signature_of(on, part), signature_of(off, part));
        // Four 16-bit pairs, four components fewer.
        assert_eq!(
            components(&now) + 4,
            components(&before),
            "{stage}: {now:?}"
        );
        assert_eq!(
            varyings_of(&now),
            vec![packed(0, 1), packed(2, 3)],
            "{stage}"
        );
    }
    // What the pixel program reads, each producer writes, at the same rows and columns.
    let pixel = varyings_of(&signature_of(&ps, FourCC::ISG1));
    assert_eq!(varyings_of(&signature_of(&vs, FourCC::OSG1)), pixel);
    assert_eq!(varyings_of(&signature_of(&ms, FourCC::OSG1)), pixel);
}

/// The producers store each dword as it is (u32), with no 16-bit value widened.
#[test]
fn an_exported_pair_stores_the_console_dword() {
    let ((vs0, _, ms0), (vs, _, ms)) = (translated(Level::Off), translated(Level::On));
    let has = |d: &[u8], name: &str| names(d).iter().any(|n| n == name);
    assert!(has(&vs0, "dx.op.legacyF16ToF32") && has(&ms0, "dx.op.legacyF16ToF32"));
    assert!(!has(&vs, "dx.op.legacyF16ToF32"), "{:?}", names(&vs));
    assert!(!has(&ms, "dx.op.legacyF16ToF32"), "{:?}", names(&ms));
    assert!(has(&vs, "dx.op.storeOutput.i32") && !has(&vs0, "dx.op.storeOutput.i32"));
    assert!(has(&ms, "dx.op.storeVertexOutput.i32") && !has(&ms0, "dx.op.storeVertexOutput.i32"));
}

/// The pixel evaluates an interpolated half from the three vertices' dwords (the half widened as
/// the console widens it) and the barycentrics of its mode, where it loaded a 32-bit float the
/// host interpolated.
#[test]
fn an_interpolated_pair_is_interpolated_from_its_vertices() {
    let ((_, ps0, _), (_, ps, _)) = (translated(Level::Off), translated(Level::On));
    let has = |d: &[u8], name: &str| names(d).iter().any(|n| n == name);
    assert!(
        has(&ps, "dx.op.attributeAtVertex.i32") && has(&ps, "dx.op.legacyF16ToF32"),
        "{:?}",
        names(&ps)
    );
    assert!(
        !has(&ps0, "dx.op.attributeAtVertex.i32"),
        "{:?}",
        names(&ps0)
    );
    let barycentrics = |d: &[u8]| signature_of(d, FourCC::ISG1).iter().any(|e| e.kind == 28);
    assert!(barycentrics(&ps) && !barycentrics(&ps0));
}

/// The pixel program loads parameter 0's dwords as they are (u32) where it read 32-bit floats.
#[test]
fn a_flat_pair_loads_the_console_dword() {
    let ((_, ps0, _), (_, ps, _)) = (translated(Level::Off), translated(Level::On));
    let has = |d: &[u8], name: &str| names(d).iter().any(|n| n == name);
    assert!(has(&ps, "dx.op.loadInput.i32"), "{:?}", names(&ps));
    assert!(!has(&ps0, "dx.op.loadInput.i32"), "{:?}", names(&ps0));
}

/// A pixel program that interpolates a parameter its producer declares constant: packed, it is
/// interpolated from its vertices as the others (off, the host interpolates the 32-bit floats).
#[test]
fn a_constant_parameter_the_pixel_interpolates_is_interpolated_from_its_vertices() {
    let (mut ps, inputs, targets) = console_ps();
    // Parameter 0's first dword interpolated: v_interp_p1ll_f16 v5, v0, attr0.x;
    // v_interp_p2_f16 v4, v1, attr0.x, v5; exp mrt0 v4, v4, v4, v4 done vm.
    let mut words = vec![vop1(0x01, 4, 128)];
    words.extend(vop3(0x342, 5, 0, 256, 0));
    words.extend(vop3(0x35A, 4, 0, 257, 261));
    words.extend(exp(0, 0xF, true, true, [4, 4, 4, 4]));
    words.push(S_ENDPGM);
    ps.code = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let off = at(Level::Off, || {
        try_lowered(&ps, inputs.clone(), targets.clone())
    })
    .expect("off");
    let on = at(Level::On, || try_lowered(&ps, inputs, targets)).expect("on");
    assert!(
        names(&on.dxil)
            .iter()
            .any(|n| n == "dx.op.attributeAtVertex.i32")
    );
    assert!(
        !names(&off.dxil)
            .iter()
            .any(|n| n == "dx.op.attributeAtVertex.i32")
    );
}

/// Which parameters pack: whole rows of 16-bit values and nothing else, as the producer and the
/// pixel each find them from their own signature and stage data. Not the interpolation modes their
/// PSV0s declare, which D3D12 does not require to match between the two programs: a producer
/// declaring every 16-bit output linear and a pixel declaring some of them constant pack alike.
#[test]
fn only_whole_parameters_pack() {
    let (vs, outputs) = console_vs();
    let (ps, inputs, _) = console_ps();
    let param = |row: u8, elements: Vec<usize>| hpairs::Packed {
        row,
        dwords: 2,
        elements,
    };
    let both = vec![param(1, vec![1, 2]), param(3, vec![3, 4])];
    assert_eq!(hpairs::packed(&vs.io, &outputs), both);
    assert_eq!(hpairs::packed(&ps.io, &inputs), both);
    // Modes of every mix, on either side: the same parameters pack.
    for modes in [[2, 2, 2, 2], [1, 2, 2, 1], [2, 1, 4, 3]] {
        for (io, signature) in [(&vs.io, &outputs), (&ps.io, &inputs)] {
            let mut mixed = signature.clone();
            for (e, m) in mixed[1..].iter_mut().zip(modes) {
                e.interp = m;
            }
            assert_eq!(
                hpairs::packed(io, &mixed),
                both,
                "modes {modes:?}"
            );
        }
    }
    // An element of row 3 behind TEXCOORD2 (columns 2-3) goes into parameter 0's free dword
    // (`packed_layout`): neither parameter holds whole rows of its own, neither packs, on either side.
    for (io, signature) in [(&vs.io, &outputs), (&ps.io, &inputs)] {
        let mut behind = signature.clone();
        behind.push(halves(5, 2, 3, 2));
        assert_eq!(hpairs::packed(io, &behind), vec![]);
    }
}

/// Each side sees only its own signature: a producer declaring an element its pixel does not (a
/// 16-bit one placed into a parameter, or a 32-bit one in a parameter's row) packs nothing there,
/// while the pixel, whose rows are whole without it, packs. Their paired forms do not link
/// ([`hpairs::signatures_link`]).
#[test]
fn a_producer_element_the_pixel_does_not_declare_leaves_the_sides_apart() {
    let (vs, outputs) = console_vs();
    let (ps, inputs, _) = console_ps();
    let both = hpairs::packed(&ps.io, &inputs);
    assert_eq!(both.len(), 2);
    let mut behind = outputs.clone();
    behind.push(halves(5, 2, 3, 2));
    assert_eq!(hpairs::packed(&vs.io, &behind), vec![]);
    // A 32-bit element in row 4 (columns 2-3): `packed_layout` places it into parameter 0's free
    // dword, so neither parameter is whole on the producer's side.
    let mut wide = outputs.clone();
    wide.push(SigElement {
        half: false,
        ..halves(6, 2, 4, 2)
    });
    assert_eq!(hpairs::packed(&vs.io, &wide), vec![]);
}

/// The pixel program that reads parameter 0 flat and nothing else: its stage data names only
/// parameter 0, though its signature declares every row.
fn ps_of_parameter_0() -> (NativeProgram, Vec<SigElement>, Vec<SigElement>) {
    let (mut ps, inputs, targets) = console_ps();
    // v_interp_mov_f32 v2, p0, attr0.x; v_interp_mov_f32 v3, p0, attr0.y; exp mrt0 v2, v3, v2, v3
    let mut words = vec![vintrp(2, 2, 0, 0, 2), vintrp(2, 3, 0, 1, 2)];
    words.extend(exp(0, 0xF, true, true, [2, 3, 2, 3]));
    words.push(S_ENDPGM);
    ps.code = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    if let StageIo::Ps {
        inputs: entries, ..
    } = &mut ps.io
    {
        entries.truncate(1);
    }
    (ps, inputs, targets)
}

/// The pixel's 16-bit elements its stage data never reads (here parameter 1's) are left out of its
/// paired signature: their producer may pack them into an element named after another, and a pixel
/// input that no producer output gives does not link.
#[test]
fn unread_pairs_are_left_out_of_the_pixel_signature() {
    let (ps, inputs, targets) = ps_of_parameter_0();
    let indices = |level| -> Vec<u32> {
        let dxil = at(level, || try_lowered(&ps, inputs.clone(), targets.clone()))
            .expect("lower")
            .dxil;
        varyings_of(&signature_of(&dxil, FourCC::ISG1))
            .iter()
            .map(|e| e.1)
            .collect()
    };
    assert_eq!(indices(Level::Off), vec![0, 1, 2, 3]);
    assert_eq!(indices(Level::On), vec![0]);
}

/// The DXIL validator (`dxil.dll`, `LARP_DXIL` or the newest Windows SDK's): these tests need it,
/// and fail when it cannot be loaded rather than pass unchecked.
fn validated(dxil: &[u8]) {
    let mut v =
        super::validator::Validator::load(super::validator::Validator::default_path().as_deref())
            .unwrap_or_else(|e| panic!("no DXIL validator (set LARP_DXIL): {e}"));
    let mut copy = dxil.to_vec();
    v.validate(&mut copy)
        .unwrap_or_else(|e| panic!("DXIL validation failed: {e}"));
}

/// A pixel program reading both halves of parameter 1's first dword, the low half at the pixel's
/// center and then the high one in the mode of SPI_PS_INPUT_ADDR bit `other`: 0 the sample or 2
/// the centroid (two perspective modes), 1 the center again (one), 5 the noperspective center (one
/// of each kind). (program, inputs, outputs)
fn two_modes_ps(other: u32) -> (NativeProgram, Vec<SigElement>, Vec<SigElement>) {
    const V: u32 = 256;
    // The enabled pairs in bit order: the center's i and j in v0, v1 or in v2, v3.
    let (center, second) = match other {
        0 => (V + 2, V),
        1 => (V, V),
        _ => (V, V + 2),
    };
    let mut words = vec![vop1(0x01, 6, 128), vop1(0x01, 8, 128)];
    words.extend(vop3(0x342, 7, 1, center, 0)); // v_interp_p1ll_f16 v7, center i, attr1.x
    words.extend(vop3(0x35A, 6, 1, center + 1, V + 7)); // v_interp_p2_f16 v6, center j, attr1.x, v7
    words.extend(vop3(0x342, 9, 0x101, second, 0)); // v_interp_p1ll_f16 v9, other i, attr1.x.h
    words.extend(vop3(0x35A, 8, 0x101, second + 1, V + 9)); // v_interp_p2_f16 v8, other j, attr1.x.h, v9
    words.push(vop1(0x0B, 6, V + 6)); // v_cvt_f32_f16 v6, v6
    words.push(vop1(0x0B, 8, V + 8)); // v_cvt_f32_f16 v8, v8
    words.extend(exp(0, 0xF, true, true, [6, 8, 6, 8]));
    words.push(S_ENDPGM);
    let mode = match other {
        0 => 6,
        1 => 2,
        2 => 3,
        5 => 4,
        _ => unreachable!("bit {other}"),
    };
    float_ps(mode, 1 << 1 | 1 << other, &words)
}

/// [`two_modes_ps`] at the center and the centroid.
fn center_and_centroid_ps() -> (NativeProgram, Vec<SigElement>, Vec<SigElement>) {
    two_modes_ps(2)
}

/// The interpolation modes the `PSV0` of `dxil` declares for its barycentrics inputs, in order.
fn barycentrics_modes(dxil: &[u8]) -> Vec<u8> {
    let c = crate::dxbc::Container::parse(dxil).expect("a container");
    let d = c.part(FourCC::PSV0).expect("PSV0").data;
    let u = |at: usize| u32::from_le_bytes(d[at..at + 4].try_into().unwrap()) as usize;
    let inputs = usize::from(d[4 + 28]);
    let mut at = 4 + u(0);
    let resources = u(at);
    at += 4;
    if resources > 0 {
        at += 4 + resources * u(at);
    }
    at += 4 + u(at); // the strings
    at += 4 + 4 * u(at); // the semantic indices
    let size = u(at);
    at += 4;
    (0..inputs)
        .map(|k| &d[at + k * size..at + (k + 1) * size])
        .filter(|e| e[11] == 28)
        .map(|e| e[13])
        .collect()
}

/// A barycentrics element as a console pixel program's signature declares it, in `mode`, unread.
fn console_barycentrics(index: u32, mode: u8) -> SigElement {
    SigElement {
        name: "SV_Barycentrics".into(),
        index,
        kind: 28,
        comp: 9,
        interp: mode,
        row: None,
        col: 0,
        cols: 3,
        usage: 0,
        half: false,
    }
}

/// DXIL takes at most two barycentrics elements, one perspective and one noperspective
/// (META.BARYCENTRICSTWOPERSPECTIVES). A pixel reading packed halves in two perspective modes
/// (the center, then the centroid or the sample) reads both through the first read's element and
/// validates. (Evaluating that element at the other mode's location, `evalCentroid` or
/// `evalSampleIndex`, validates too, but a card was seen to read 0 through it.)
///
/// The element keeps the first read's mode (here the center's, 2); a read of each kind (the center
/// and the noperspective center) takes one element of each, modes 2 and 4.
#[test]
fn two_perspective_modes_share_one_barycentrics_element() {
    for (other, want) in [(2, vec![2]), (0, vec![2]), (5, vec![2, 4])] {
        let (ps, inputs, targets) = two_modes_ps(other);
        let dxil = at(Level::On, || try_lowered(&ps, inputs, targets))
            .expect("lower")
            .dxil;
        assert_eq!(barycentrics_modes(&dxil), want, "bit {other}");
        assert!(
            !names(&dxil).iter().any(|n| n.starts_with("dx.op.eval")),
            "{other}: {:?}",
            names(&dxil)
        );
        validated(&dxil);
    }
}

/// Barycentrics elements the console's signature declares (one perspective, one noperspective,
/// in either order) are taken by kind: reads at the center and then the centroid take the
/// perspective one, and the noperspective one keeps its mode (two perspective elements would not
/// validate).
#[test]
fn declared_barycentrics_elements_are_taken_by_kind() {
    for declared in [[2, 4], [4, 2]] {
        let (ps, mut inputs, targets) = center_and_centroid_ps();
        inputs.extend([
            console_barycentrics(0, declared[0]),
            console_barycentrics(1, declared[1]),
        ]);
        let dxil = at(Level::On, || try_lowered(&ps, inputs, targets))
            .expect("lower")
            .dxil;
        assert_eq!(barycentrics_modes(&dxil), declared, "declared {declared:?}");
        validated(&dxil);
    }
}

/// The barycentrics element a packed half is weighed with takes the mode of the console's own read:
/// perspective or noperspective, at the center, the centroid or the sample.
#[test]
fn the_barycentrics_element_takes_the_mode_of_the_consoles_read() {
    const V: u32 = 256;
    // (SPI_PS_INPUT_ADDR bit of the read's barycentrics, the DXIL mode)
    for (bit, mode) in [(0u32, 6u8), (1, 2), (2, 3), (4, 7), (5, 4), (6, 5)] {
        let mut words = vec![vop1(0x01, 4, 128)];
        words.extend(vop3(0x342, 5, 1, V, 0)); // v_interp_p1ll_f16 v5, v0, attr1.x
        words.extend(vop3(0x35A, 4, 1, V + 1, V + 5)); // v_interp_p2_f16 v4, v1, attr1.x, v5
        words.push(vop1(0x0B, 4, V + 4)); // v_cvt_f32_f16 v4, v4
        words.extend(exp(0, 0xF, true, true, [4, 4, 4, 4]));
        words.push(S_ENDPGM);
        let (ps, inputs, targets) = float_ps(mode, 1 << bit, &words);
        let dxil = at(Level::On, || try_lowered(&ps, inputs, targets))
            .expect("lower")
            .dxil;
        assert_eq!(barycentrics_modes(&dxil), vec![mode], "bit {bit}");
        validated(&dxil);
    }
}

/// A pixel program over a 32-bit float parameter (`TEXCOORD0`, row 1, attribute 0) that reads its
/// first channel interpolated with the barycentrics of each SPI_PS_INPUT_ADDR bit of `bits` in
/// turn (1 the center, 2 the centroid, 5 the noperspective center; `v_interp_p1_f32`,
/// `v_interp_p2_f32`), then vertex 1's value less vertex 0's (`v_interp_mov_f32` P10, which makes
/// every read of the parameter weigh its vertices with `SV_Barycentrics`: `Lower::per_vertex`),
/// and writes them to the target; its console signature declares a barycentrics element, unread,
/// in each mode of `declared`. (program, inputs, outputs)
fn barycentrics_ps(
    bits: &[u32],
    declared: &[u8],
) -> (NativeProgram, Vec<SigElement>, Vec<SigElement>) {
    // The enabled barycentrics in bit order, i and j each: the pair of bit b after those below it.
    let pair = |b: u32| 2 * bits.iter().filter(|&&o| o < b).count() as u32;
    let first = 2 * bits.len() as u32;
    let mut words = Vec::new();
    for (k, &b) in bits.iter().enumerate() {
        let d = first + k as u32;
        words.push(vintrp(0, d, 0, 0, pair(b))); // v_interp_p1_f32 vd, i, attr0.x
        words.push(vintrp(1, d, 0, 0, pair(b) + 1)); // v_interp_p2_f32 vd, j, attr0.x
    }
    let p10 = first + bits.len() as u32;
    words.push(vintrp(2, p10, 0, 0, 0)); // v_interp_mov_f32 v, p10, attr0.x
    let out: Vec<u32> = (0..4)
        .map(|c| first + (c as u32).min(bits.len() as u32))
        .collect();
    words.extend(exp(0, 0xF, true, true, [out[0], out[1], out[2], out[3]]));
    words.push(S_ENDPGM);
    let native = NativeProgram {
        stage: HwStage::Ps,
        wave64: false,
        vgprs: 16,
        layout: Vec::new(),
        used: Vec::new(),
        io: StageIo::Ps {
            inputs: vec![PsInput {
                usage: Usage::Generic,
                row: 1,
                mask: 0xF,
                attr: 0,
                flat: false,
                fp16: false,
                pack2: false,
                row2: 1,
            }],
            input_addr: bits.iter().fold(0, |a, &b| a | 1 << b),
            db_shader_control: 0,
            cb_shader_mask: 0xF,
            patches: Vec::new(),
        },
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    };
    let mut inputs = vec![
        whole_row("SV_Position", 3, 9, 4, 0),
        whole_row("TEXCOORD", 0, 9, 2, 1),
    ];
    inputs.extend(
        declared
            .iter()
            .enumerate()
            .map(|(k, &mode)| console_barycentrics(k as u32, mode)),
    );
    (native, inputs, vec![whole_row("SV_Target", 16, 9, 0, 0)])
}

/// The programs of the barycentrics tests: (what, SPI_PS_INPUT_ADDR bits read, modes declared).
const BARYCENTRICS_PROGRAMS: [(&str, &[u32], &[u8]); 4] = [
    ("center, centroid", &[1, 2], &[]),
    ("center, noperspective", &[1, 5], &[]),
    ("center, centroid, noperspective", &[1, 2, 5], &[]),
    (
        "declared noperspective, perspective; center, noperspective",
        &[1, 5],
        &[4, 2],
    ),
];

/// The normal form chooses barycentrics read by read: a pixel program reading one parameter in two
/// perspective modes (the center and the centroid) takes an element of each mode (which DXIL
/// refuses), in a perspective and a noperspective one one of each, in three modes is refused (a
/// third element), and one whose console signature declares its two barycentrics elements
/// noperspective first takes them in the order of its reads. Not validated (the first does not).
#[test]
fn off_the_barycentrics_are_chosen_as_before() {
    let want: [Result<&[u8], &str>; 4] = [
        Ok(&[2, 3]),
        Ok(&[2, 4]),
        Err("barycentrics of a third interpolation mode"),
        Ok(&[2, 4]),
    ];
    for ((what, bits, declared), want) in BARYCENTRICS_PROGRAMS.into_iter().zip(want) {
        let (ps, inputs, targets) = barycentrics_ps(bits, declared);
        match (at(Level::Off, || lowered_as_is(&ps, inputs, targets)), want) {
            (Ok(l), Ok(modes)) => assert_eq!(barycentrics_modes(&l.dxil), modes, "{what}"),
            (Err(e), Err(why)) => assert!(e.contains(why), "{what}: {e}"),
            (got, want) => panic!("{what}: {:?}, want {want:?}", got.map(|_| "lowered")),
        }
    }
}

/// The paired form of the same programs takes their barycentrics by kind (a read of a mode whose
/// kind already has an element takes that element), and validates: one perspective element for the
/// center and the centroid, one of each kind for three modes, the declared elements each read in
/// its own kind.
#[test]
fn on_every_barycentrics_read_is_taken_by_kind() {
    let want: [&[u8]; 4] = [&[2], &[2, 4], &[2, 4], &[4, 2]];
    for ((what, bits, declared), want) in BARYCENTRICS_PROGRAMS.into_iter().zip(want) {
        let (ps, inputs, targets) = barycentrics_ps(bits, declared);
        let dxil = at(Level::On, || lowered_as_is(&ps, inputs, targets))
            .unwrap_or_else(|e| panic!("{what}: {e}"))
            .dxil;
        assert_eq!(barycentrics_modes(&dxil), want, "{what}");
        validated(&dxil);
    }
}

/// A pixel program whose console signature puts a barycentrics element at the start of a 16-bit
/// row (row 1, columns 0-2; malformed: the validator wants barycentrics unpacked), the row's
/// 16-bit element (`TEXCOORD0`, column 3, two per dword) behind it; the program reads its
/// barycentrics i as a value first (which takes that element, now unpacked: `barycentric_of`),
/// then the 16-bit value interpolated. (program, inputs, outputs)
fn half_behind_barycentrics_ps() -> (NativeProgram, Vec<SigElement>, Vec<SigElement>) {
    const V: u32 = 256;
    let mut words = vec![vop1(0x01, 4, V), vop1(0x01, 5, 128)]; // v_mov_b32 v4, v0 (i); v5 = 0
    words.extend(vop3(0x342, 6, 0, V, 0)); // v_interp_p1ll_f16 v6, v0, attr0.x
    words.extend(vop3(0x35A, 5, 0, V + 1, V + 6)); // v_interp_p2_f16 v5, v1, attr0.x, v6
    words.push(vop1(0x0B, 5, V + 5)); // v_cvt_f32_f16 v5, v5
    words.extend(exp(0, 0xF, true, true, [4, 5, 4, 5]));
    words.push(S_ENDPGM);
    let native = NativeProgram {
        stage: HwStage::Ps,
        wave64: false,
        vgprs: 8,
        layout: Vec::new(),
        used: Vec::new(),
        io: StageIo::Ps {
            inputs: vec![PsInput {
                usage: Usage::Generic,
                row: 1,
                mask: 1,
                attr: 0,
                flat: false,
                fp16: true,
                pack2: true,
                row2: 1,
            }],
            // PERSP_CENTER_ENA: i and j in v0 and v1.
            input_addr: 1 << 1,
            db_shader_control: 0,
            cb_shader_mask: 0xF,
            patches: Vec::new(),
        },
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    };
    let inputs = vec![
        whole_row("SV_Position", 3, 9, 4, 0),
        SigElement {
            row: Some(1),
            ..console_barycentrics(0, 2)
        },
        SigElement {
            cols: 1,
            ..halves(0, 2, 1, 3)
        },
    ];
    (native, inputs, vec![whole_row("SV_Target", 16, 9, 0, 0)])
}

/// The normal form lays a pixel program's 16-bit inputs out from its signature as lowered so far:
/// here, once the barycentrics element at the start of the row has been read (and so taken out of
/// the row), the 16-bit value is that row's first element and is read from its own column.
#[test]
fn off_a_half_behind_a_console_barycentrics_element_reads_as_before() {
    let (ps, inputs, targets) = half_behind_barycentrics_ps();
    let dxil = at(Level::Off, || lowered_as_is(&ps, inputs, targets))
        .unwrap_or_else(|e| panic!("off: {e}"))
        .dxil;
    assert!(
        columns_of(&dxil, FourCC::ISG1).contains(&(0, 1)),
        "TEXCOORD0 read: {:?}",
        columns_of(&dxil, FourCC::ISG1)
    );
}

/// A pixel program that packs nothing keeps its normal signature in the paired form, and lays its
/// 16-bit inputs out as the normal form does: the program above (its 16-bit row holds a barycentrics
/// element, so it does not pack) is the same either way.
#[test]
fn on_a_pixel_that_packs_nothing_lays_its_16_bit_inputs_out_as_off() {
    let (ps, inputs, targets) = half_behind_barycentrics_ps();
    let lowered = |level| {
        at(level, || {
            lowered_as_is(&ps, inputs.clone(), targets.clone())
        })
        .unwrap_or_else(|e| panic!("{level:?}: {e}"))
        .dxil
    };
    assert!(
        lowered(Level::On) == lowered(Level::Off),
        "on and off differ"
    );
}

/// A mesh program whose first entry the 2020 compiler zeroed (its row the one no other entry
/// names, `Lower::unnamed_row`) finds that row as the normal form does: from the console's
/// signature, where the packed parameter's second row still counts.
#[test]
fn the_unnamed_mesh_row_is_found_as_off() {
    let (mut ms, _) = console_ms();
    let mut words = vec![0xD765_0000, 193 | 128 << 9]; // v_mbcnt_lo_u32_b32 v0, -1, 0
    words.extend([vop1(0x01, 9, 0xFF), 2 << 20 | 1 << 10]);
    words.extend(exp(20, 0x1, true, false, [9, 0, 0, 0])); // exp prim v9 done
    position_code(&mut words);
    words.extend([vop1(0x01, 5, 0xFF), PARAM0_DWORD1]);
    words.extend(exp(32, 0xF, false, false, [1, 2, 3, 4])); // exp param0 (the zeroed entry)
    words.extend(exp(33, 0x1, false, false, [5, 0, 0, 0])); // exp param1 v5
    words.push(S_ENDPGM);
    ms.code = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    if let StageIo::Ms(io) = &mut ms.io {
        io.outputs = vec![
            VsOutput {
                usage: Usage::Other(0),
                row: 0,
                param: 0,
                fp16: false,
                pack2: false,
            },
            VsOutput {
                usage: Usage::Generic,
                row: 2,
                param: 1,
                fp16: true,
                pack2: true,
            },
        ];
    }
    let outputs = vec![
        whole_row("SV_Position", 3, 9, 4, 0),
        SigElement {
            name: "TEXCOORD".into(),
            index: 9,
            ..whole_row("TEXCOORD", 0, 9, 2, 1)
        },
        halves(0, 2, 2, 0),
        halves(1, 2, 3, 0),
    ];
    let written = |level| {
        let dxil = at(level, || try_lowered(&ms, Vec::new(), outputs.clone()))
            .expect("lower")
            .dxil;
        columns_of(&dxil, FourCC::OSG1)
            .into_iter()
            .find(|c| c.0 == 9)
    };
    assert_eq!(written(Level::On), written(Level::Off));
}

/// The never-written (outputs) or read (inputs) columns of each `TEXCOORD<n>` of an emitted
/// container's signature part, shifted down to the element's first column, by n.
fn columns_of(dxil: &[u8], fourcc: FourCC) -> Vec<(u32, u8)> {
    let c = crate::dxbc::Container::parse(dxil).expect("a container");
    let d = c.part(fourcc).expect("the signature part").data;
    let word = |at: usize| u32::from_le_bytes(d[at..at + 4].try_into().unwrap());
    let mut out: Vec<(u32, u8)> = (0..word(0) as usize)
        .map(|i| word(4) as usize + 32 * i)
        .filter(|&at| d[word(at + 4) as usize..].starts_with(b"TEXCOORD\0"))
        .map(|at| (word(at + 8), d[at + 25] >> d[at + 24].trailing_zeros()))
        .collect();
    out.sort_unstable();
    out
}

/// Beside a packed parameter of four dwords, a parameter left unpacked (a 32-bit element in one of
/// its rows) keeps the console's layout: its element behind another one in its row (`TEXCOORD5`,
/// row 3, columns 2-3) is in its third dword (`packed_layout`: the first parameter has no dword
/// left on the console), so the producer writes it there and the pixel reads it there. Laid out
/// from the host signature, where the packed parameter takes two rows' place in one, it would move
/// to the packed parameter.
#[test]
fn a_parameter_left_unpacked_keeps_the_console_layout_beside_a_packed_one() {
    const V: u32 = 256;
    let four = |index, row| SigElement {
        cols: 4,
        ..halves(index, 1, row, 0)
    };
    let signature = vec![
        whole_row("SV_Position", 3, 9, 4, 0),
        four(0, 1),
        four(1, 2),
        halves(2, 2, 3, 0),
        halves(5, 2, 3, 2),
        halves(3, 2, 4, 0),
        SigElement {
            half: false,
            ..halves(6, 2, 4, 2)
        },
    ];
    let mut words = Vec::new();
    position_code(&mut words);
    for v in 5..=11 {
        words.extend([vop1(0x01, v, 0xFF), 0x3C00_3C00 + v]);
    }
    words.extend(exp(32, 0xF, false, false, [5, 6, 7, 8])); // exp param0 v5..v8
    words.extend(exp(33, 0x7, false, false, [9, 10, 11, 0])); // exp param1 v9, v10, v11
    words.push(S_ENDPGM);
    let (mut vs, _) = console_vs();
    vs.vgprs = 12;
    vs.code = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    // The pixel: parameter 0's first dword flat, the low half of parameter 1's third dword
    // (`TEXCOORD5.x`) interpolated: v_interp_p1ll_f16 v5, v0, attr1.z; v_interp_p2_f16 v4, v1,
    // attr1.z, v5.
    let (mut ps, _, targets) = console_ps();
    let mut words = vec![vintrp(2, 2, 0, 0, 2), vop1(0x01, 4, 128)];
    words.extend(vop3(0x342, 5, 1 | 2 << 6, V, 0));
    words.extend(vop3(0x35A, 4, 1 | 2 << 6, V + 1, V + 5));
    words.extend(exp(0, 0xF, true, true, [2, 4, 4, 4]));
    words.push(S_ENDPGM);
    ps.code = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    for level in [Level::Off, Level::On] {
        let (vs, ps) = at(level, || {
            (
                try_lowered(&vs, Vec::new(), signature.clone()).map(|l| l.dxil),
                try_lowered(&ps, signature.clone(), targets.clone()).map(|l| l.dxil),
            )
        });
        let (vs, ps) = (
            vs.expect("the vertex program"),
            ps.unwrap_or_else(|e| panic!("{level:?}: the pixel program: {e}")),
        );
        // `TEXCOORD5`: both columns written, its first one read.
        assert!(
            columns_of(&vs, FourCC::OSG1).contains(&(5, 0)),
            "{level:?}: {:?}",
            columns_of(&vs, FourCC::OSG1)
        );
        assert!(
            columns_of(&ps, FourCC::ISG1).contains(&(5, 1)),
            "{level:?}: {:?}",
            columns_of(&ps, FourCC::ISG1)
        );
    }
    // Parameter 0 is packed at the flat level, in four components.
    let packed = hpairs::packed(&vs.io, &signature);
    assert_eq!(
        packed.iter().map(|p| (p.row, p.dwords)).collect::<Vec<_>>(),
        vec![(1, 4)]
    );
}

/// A pixel program over the varyings with parameter 1's rows in mode `mode`, its barycentrics
/// those of `input_addr` (one enabled pair, in v0 and v1), its target four floats, running `body`.
fn float_ps(
    mode: u8,
    input_addr: u32,
    body: &[u32],
) -> (NativeProgram, Vec<SigElement>, Vec<SigElement>) {
    let (mut native, mut inputs, _) = console_ps();
    if let StageIo::Ps {
        input_addr: addr, ..
    } = &mut native.io
    {
        *addr = input_addr;
    }
    native.vgprs = 12;
    native.code = body.iter().flat_map(|w| w.to_le_bytes()).collect();
    inputs[3].interp = mode;
    inputs[4].interp = mode;
    (native, inputs, vec![whole_row("SV_Target", 16, 9, 0, 0)])
}

/// The paired forms link with each other and the normal ones with each other, never one with the
/// other; nor do paired forms whose stages declare different elements in a parameter.
#[test]
fn only_forms_of_one_kind_link() {
    let (off, on) = (translated(Level::Off), translated(Level::On));
    for (stage, normal, paired) in [("vertex", &off.0, &on.0), ("mesh", &off.2, &on.2)] {
        assert!(hpairs::signatures_link(normal, &off.1), "{stage}: normal");
        assert!(hpairs::signatures_link(paired, &on.1), "{stage}: paired");
        assert!(!hpairs::signatures_link(normal, &on.1), "{stage}: paired pixel alone");
        assert!(!hpairs::signatures_link(paired, &off.1), "{stage}: paired first stage alone");
    }
    let (vs, mut outputs) = console_vs();
    outputs.push(halves(5, 2, 3, 2));
    let apart = |level| at(level, || shader(&vs, Vec::new(), outputs.clone()));
    assert!(hpairs::signatures_link(&apart(Level::Off), &off.1));
    assert!(!hpairs::signatures_link(&apart(Level::On), &on.1));
    assert!(!hpairs::signatures_link(&[], &off.1), "no container");
}

#[path = "../../tests/half_pairs/containers.rs"]
mod containers;

/// A vertex and a pixel container: their normal translations do not change when paired ones were
/// made before them, the paired ones validate and link, and all that the host binds is the same.
#[test]
fn whole_containers_translate_in_both_forms() {
    let (vs, ps) = (containers::packing_vertex_container(), containers::packing_pixel_container());
    assert!(hpairs::pairs_differ(&vs) && hpairs::pairs_differ(&ps));
    assert!(!hpairs::pairs_differ(b"no container"));
    let normal = [super::translate(&vs).expect("vertex"), super::translate(&ps).expect("pixel")];
    let paired = [
        hpairs::translate_paired(&vs, false).expect("paired vertex"),
        hpairs::translate_paired(&ps, false).expect("paired pixel"),
    ];
    assert!(hpairs::signatures_link(&normal[0].dxil, &normal[1].dxil));
    assert!(hpairs::signatures_link(&paired[0].dxil, &paired[1].dxil));
    assert!(!hpairs::signatures_link(&paired[0].dxil, &normal[1].dxil));
    for (n, p) in normal.iter().zip(&paired) {
        assert_ne!(n.dxil, p.dxil);
        assert_eq!(*n, super::HostShader { dxil: n.dxil.clone(), ..p.clone() });
        validated(&n.dxil);
        validated(&p.dxil);
    }
    let quad = hpairs::translate_paired(&ps, true).expect("paired quad mask variant");
    validated(&quad.dxil);
    assert!(hpairs::signatures_link(&paired[0].dxil, &quad.dxil));
    assert!(!hpairs::packing());
    assert!(super::translate(&vs).expect("vertex").dxil == normal[0].dxil);
    assert!(super::translate(&ps).expect("pixel").dxil == normal[1].dxil);
}
