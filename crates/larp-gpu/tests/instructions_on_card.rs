//! Every arithmetic instruction the translator knows, run on this PC's card and compared
//! with a model of its own, written from AMD's RDNA2 instruction set reference and not from
//! the translator. What a driver makes of the DXIL is part of what is tested, so a rule a
//! driver folds away shows up here and nowhere else.
//!
//! `cargo test -p larp-gpu --test instructions_on_card -- --ignored --nocapture`
//! (`CARD_ONLY=<name>` runs one instruction and prints its first differences.)
#![cfg(windows)]
#![allow(clippy::undocumented_unsafe_blocks, clippy::too_many_lines)]

use larp_shader::dxbc::Container;
use larp_shader::emit::{self, HostShader};
use larp_shader::native::{
    ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource,
};
use larp_shader::{io, ir, resource, structure};
use std::collections::BTreeMap;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIAdapter1, IDXGIFactory4};
use windows::core::Interface;

const ROW: usize = 64;
const ROWS: usize = 64 * 64;

// ---- machine code ----

fn vop3(op: u32, dst: u32, s: [u32; 3]) -> [u32; 2] {
    [0x35 << 26 | op << 16 | dst, s[2] << 18 | s[1] << 9 | s[0]]
}
fn v(n: u32) -> u32 {
    256 + n
}
fn load(dst: u32, addr: u32, off: u32) -> [u32; 2] {
    [0x38 << 26 | 0x0C << 18 | 1 << 12 | off, 0x80 << 24 | 2 << 16 | dst << 8 | addr]
}
fn store(src: u32, addr: u32, off: u32) -> [u32; 2] {
    [0x38 << 26 | 0x1C << 18 | 1 << 12 | off, 0x80 << 24 | 2 << 16 | src << 8 | addr]
}
fn mov(dst: u32, src: u32) -> u32 {
    0x7E00_0200 | dst << 17 | src
}

fn native(body: &[u32], threads: u32) -> NativeProgram {
    let mut words = vec![0xBE80_0000 | 6 << 16 | 3 << 8 | 5, 0xBE80_0000 | 5 << 16 | 3 << 8 | 0x80, 0x3D << 26 | 2 << 18 | 8 << 6 | 2, 125 << 25];
    words.extend_from_slice(body);
    words.push(0xBF81_0000);
    NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 12,
        layout: vec![
            RootParam { root: RootType::Constants, table_offset_dwords: 0, sgprs: 4, base_register: 0, user_data: 0, slot: 0 },
            RootParam { root: RootType::Table, table_offset_dwords: 0, sgprs: 1, base_register: 0, user_data: 4, slot: 1 },
            RootParam { root: RootType::Constants, table_offset_dwords: 0, sgprs: 1, base_register: 1, user_data: 5, slot: 2 },
        ],
        used: vec![UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 0,
            dwords: 4,
            user_data: 4,
            slot: 1,
        }],
        io: StageIo::Cs(ComputeIo { rsrc2: 6 << 1, threads: [threads, 1, 1] }),
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    }
}

/// The translated program and the name of its instruction at byte `at` of the code.
fn translate(body: &[u32], threads: u32, at: usize) -> Result<(HostShader, String), String> {
    let native = native(body, threads);
    let p = ir::build(&native.code, false, native.vgprs).map_err(|e| format!("{e:?}"))?;
    let name = p
        .blocks
        .iter()
        .flat_map(|b| &b.insts)
        .find(|i| i.machine.offset as usize == at)
        .map(|i| i.name().to_owned())
        .ok_or("no instruction")?;
    let st = structure::structure(&p).map_err(|e| format!("{name}: {e:?}"))?;
    let res = resource::track(&p, &native.layout, native.stage, Some(&st)).map_err(|e| format!("{name}: {e:?}"))?;
    let io = io::raise(&p, &native).map_err(|e| format!("{name}: {e:?}"))?;
    let c = Container { digest: [0; 16], version: (0, 0), size: 0, parts: Vec::new(), raw: &[] };
    let mut s = emit::emit(&c, &native, &p, &st, &io, &res).map_err(|e| format!("{name}: {e}"))?;
    if let Ok(mut val) = emit::validator::Validator::load(emit::validator::Validator::default_path().as_deref()) {
        val.validate(&mut s.dxil).map_err(|e| format!("{name}: invalid DXIL: {e}"))?;
    }
    Ok((s, name))
}

// ---- the model ----

fn f(x: u32) -> f32 {
    f32::from_bits(x)
}
fn flush(x: u32) -> u32 {
    if x & 0x7F80_0000 == 0 { x & 0x8000_0000 } else { x }
}
fn half(h: u32) -> f32 {
    let (s, e, m) = (h >> 15 & 1, h >> 10 & 31, h & 1023);
    let x = match e {
        0 => m as f32 * 2f32.powi(-24),
        31 if m != 0 => f32::NAN,
        31 => f32::INFINITY,
        _ => (1.0 + m as f32 / 1024.0) * 2f32.powi(e as i32 - 15),
    };
    if s != 0 { -x } else { x }
}
/// To nearest even (or toward zero), from an f64 that holds the result exactly.
fn to_half(x: f64, rtz: bool) -> u32 {
    let s = if x.is_sign_negative() { 0x8000 } else { 0 };
    let a = x.abs();
    if a.is_nan() {
        return 0x7E00;
    }
    if a.is_infinite() {
        return s | 0x7C00;
    }
    let e = if a == 0.0 { -14 } else { (a.log2().floor() as i32).max(-14) };
    let unit = 2f64.powi(e - 10);
    let q = a / unit;
    let q = if rtz { q.trunc() } else { q.round_ties_even() };
    let r = q * unit;
    if r >= 65536.0 {
        return s | if rtz { 0x7BFF } else { 0x7C00 };
    }
    if r == 0.0 {
        return s;
    }
    let e = r.log2().floor() as i32;
    if e < -14 {
        return s | (r / 2f64.powi(-24)) as u32;
    }
    s | ((e + 15) as u32) << 10 | ((r / 2f64.powi(e) - 1.0) * 1024.0) as u32
}

/// What a VOP3 word does to the sources and the result besides the operation.
#[derive(Clone, Copy, Default, PartialEq)]
struct Mods {
    abs: u32,
    neg: u32,
    clamp: bool,
    omod: u32,
}

impl Mods {
    fn put(self, mut w: [u32; 2]) -> [u32; 2] {
        w[0] |= self.abs << 8 | u32::from(self.clamp) << 15;
        w[1] |= self.omod << 27 | self.neg << 29;
        w
    }

    fn sources(self, half: bool, s: [u32; 3]) -> [u32; 3] {
        let sign = if half { 0x8000 } else { 0x8000_0000u32 };
        std::array::from_fn(|k| {
            let x = if self.abs >> k & 1 != 0 { s[k] & !sign } else { s[k] };
            if self.neg >> k & 1 != 0 { x ^ sign } else { x }
        })
    }

    fn result(self, w: Want) -> Want {
        let one = |x: f32| {
            let x = x * [1.0, 2.0, 4.0, 0.5][self.omod as usize];
            // (a NaN clamps to 0: DX10_CLAMP is set for every program of the title)
            if !self.clamp { x } else if x > 0.0 { x.min(1.0) } else { 0.0 }
        };
        match w {
            Want::Float(xs) => {
                Want::Float(xs.iter().flat_map(|&x| [one(x), f(flush(one(x).to_bits()))]).collect())
            }
            Want::Near(x, n) => Want::Near(one(x), n),
            Want::Half(xs) if self.omod == 0 => {
                Want::Half(xs.iter().map(|&x| to_half(one(half(x)).into(), false)).collect())
            }
            Want::Half(_) => Want::Skip,
            other => other,
        }
    }
}

enum Want {
    /// These bits exactly.
    Bits(u32),
    /// These bits, with any NaN for a NaN and either zero for a zero.
    Float(Vec<f32>),
    /// Within so many units in the last place.
    Near(f32, u32),
    Wide(u64),
    /// A half in the low 16 bits, any NaN for a NaN.
    Half(Vec<u32>),
    Skip,
}

fn sx(x: u32, bits: u32) -> i32 {
    (x << (32 - bits)) as i32 >> (32 - bits)
}

/// `[a, b, c]` the sources, `d` the destination's old value.
fn model(name: &str, [a, b, c]: [u32; 3], d: u32) -> Option<Want> {
    use Want::*;
    let (ia, ib, ic) = (a as i32, b as i32, c as i32);
    let (ha, hb, hc) = (a & 0xFFFF, b & 0xFFFF, c & 0xFFFF);
    // f32 answers may be of the inputs as they are or with denormals read as zero.
    let two = |g: &dyn Fn(f32, f32, f32) -> f32| {
        let x = g(f(a), f(b), f(c));
        let y = g(f(flush(a)), f(flush(b)), f(flush(c)));
        Float(vec![x, y, f(flush(x.to_bits())), f(flush(y.to_bits()))])
    };
    let flushed = |x: f32| f(flush(x.to_bits()));
    // (a driver may fuse the two, or flush the product: both are as good an answer)
    let mad = |g: &dyn Fn(f32, f32, f32) -> f32| match (two(g), two(&|x, y, z| x * y + z), two(&|x, y, z| x.mul_add(y, z))) {
        (Float(mut p), Float(q), Float(r)) => {
            p.extend(q);
            p.extend(r);
            Float(p)
        }
        _ => unreachable!(),
    };
    let near = |g: &dyn Fn(f64) -> f64, ulp| {
        if flush(a) != a { Skip } else { Near(g(f64::from(f(a))) as f32, ulp) }
    };
    let h2 = |g: &dyn Fn(f64, f64) -> f64| Half(vec![to_half(g(half(ha).into(), half(hb).into()), false)]);
    let h3 = |g: &dyn Fn(f32, f32, f32) -> f32| Half(vec![to_half(g(half(ha), half(hb), half(hc)).into(), false)]);
    let keep = |x: u32| Bits(d & 0xFFFF_0000 | x & 0xFFFF);
    let minnum = |x: f32, y: f32| if x.is_nan() { y } else if y.is_nan() { x } else if x < y { x } else { y };
    let maxnum = |x: f32, y: f32| if x.is_nan() { y } else if y.is_nan() { x } else if x > y { x } else { y };
    let u24 = 0xFF_FFFF;
    let bfe = |signed: bool| {
        let (o, w) = (b & 31, c & 31);
        if w == 0 {
            return 0;
        }
        if signed {
            let x = ia >> o;
            if o + w < 32 { sx(x as u32, w) as u32 } else { x as u32 }
        } else {
            (a >> o) & ((1u64 << w) - 1) as u32
        }
    };
    let flag = |x: bool| Bits(u32::from(x));
    if let Some(rest) = name.strip_prefix("v_cmp_") {
        let (op, ty) = rest.rsplit_once('_')?;
        if op == "class" {
            let (x, inf, one, quiet) = if ty == "f32" {
                (a, 0x7F80_0000, 0x0080_0000, 0x0040_0000)
            } else if ty == "f16" {
                (ha, 0x7C00, 0x0400, 0x0200)
            } else {
                return None;
            };
            let neg = if ty == "f32" { x >> 31 } else { x >> 15 } != 0;
            let m = x & if ty == "f32" { 0x7FFF_FFFF } else { 0x7FFF };
            let k = if m > inf {
                u32::from(m & quiet != 0)
            } else {
                let g = if m == inf { 0 } else if m >= one { 1 } else if m != 0 { 2 } else { 3 };
                if neg { 2 + g } else { 9 - g }
            };
            return Some(flag(b >> k & 1 != 0));
        }
        if matches!(ty, "f32" | "f16") {
            if ty == "f32" && (flush(a) != a || flush(b) != b) {
                return Some(Skip);
            }
            let (x, y) = if ty == "f32" { (f(a), f(b)) } else { (half(ha), half(hb)) };
            let un = x.is_nan() || y.is_nan();
            return Some(flag(match op {
                "f" => false,
                "lt" => x < y,
                "eq" => x == y,
                "le" => x <= y,
                "gt" => x > y,
                "lg" => x < y || x > y,
                "ge" => x >= y,
                "o" => !un,
                "u" => un,
                "nge" => !(x >= y),
                "nlg" => !(x < y || x > y),
                "ngt" => !(x > y),
                "nle" => !(x <= y),
                "neq" => x != y,
                "nlt" => !(x < y),
                "tru" => true,
                _ => return None,
            }));
        }
        let (a64, b64) = (u64::from(b) << 32 | u64::from(a), u64::from(c) << 32 | u64::from(b));
        let (x, y) = match ty {
            // (as i64 with the top bit turned over: the same order)
            "u64" => ((a64 ^ 1 << 63) as i64, (b64 ^ 1 << 63) as i64),
            "i64" => (a64 as i64, b64 as i64),
            "u32" => (i64::from(a), i64::from(b)),
            "i32" => (i64::from(ia), i64::from(ib)),
            "u16" => (i64::from(ha), i64::from(hb)),
            "i16" => (i64::from(sx(a, 16)), i64::from(sx(b, 16))),
            _ => return None,
        };
        return Some(flag(match op {
            "f" => false,
            "lt" => x < y,
            "eq" => x == y,
            "le" => x <= y,
            "gt" => x > y,
            "ne" | "lg" => x != y,
            "ge" => x >= y,
            "t" => true,
            _ => return None,
        }));
    }
    Some(match name {
        "v_mov_b32" => Bits(a),
        "v_not_b32" => Bits(!a),
        "v_bfrev_b32" => Bits(a.reverse_bits()),
        "v_ffbh_u32" => Bits(if a == 0 { u32::MAX } else { a.leading_zeros() }),
        "v_ffbl_b32" => Bits(if a == 0 { u32::MAX } else { a.trailing_zeros() }),
        "v_ffbh_i32" => Bits(if a == 0 || a == u32::MAX { u32::MAX } else { a.leading_zeros().max(a.leading_ones()) }),
        "v_and_b32" => Bits(a & b),
        "v_or_b32" => Bits(a | b),
        "v_xor_b32" => Bits(a ^ b),
        "v_xnor_b32" => Bits(!(a ^ b)),
        "v_add_nc_u32" => Bits(a.wrapping_add(b)),
        "v_sub_nc_u32" => Bits(a.wrapping_sub(b)),
        "v_subrev_nc_u32" => Bits(b.wrapping_sub(a)),
        "v_mul_lo_u32" => Bits(a.wrapping_mul(b)),
        "v_mul_hi_u32" => Bits((u64::from(a) * u64::from(b) >> 32) as u32),
        "v_mul_hi_i32" => Bits((i64::from(ia) * i64::from(ib) >> 32) as u32),
        "v_mul_u32_u24" => Bits((a & u24).wrapping_mul(b & u24)),
        "v_mul_i32_i24" => Bits(sx(a, 24).wrapping_mul(sx(b, 24)) as u32),
        "v_mad_u32_u24" => Bits((a & u24).wrapping_mul(b & u24).wrapping_add(c)),
        "v_mad_i32_i24" => Bits(sx(a, 24).wrapping_mul(sx(b, 24)).wrapping_add(ic) as u32),
        "v_mad_u64_u32" => Wide((u64::from(a) * u64::from(b)).wrapping_add(u64::from(c) << 32 | u64::from(c))),
        "v_add_co_u32" => Bits(a.wrapping_add(b)),
        "v_sub_co_u32" => Bits(a.wrapping_sub(b)),
        "v_subrev_co_u32" => Bits(b.wrapping_sub(a)),
        "v_lshlrev_b32" => Bits(b << (a & 31)),
        "v_lshrrev_b32" => Bits(b >> (a & 31)),
        "v_ashrrev_i32" => Bits((ib >> (a & 31)) as u32),
        "v_lshlrev_b64" => Wide((u64::from(c) << 32 | u64::from(b)) << (a & 63)),
        "v_lshrrev_b64" => Wide((u64::from(c) << 32 | u64::from(b)) >> (a & 63)),
        "v_ashrrev_i64" => Wide(((u64::from(c) << 32 | u64::from(b)) as i64 >> (a & 63)) as u64),
        "v_lshl_add_u32" => Bits((a << (b & 31)).wrapping_add(c)),
        "v_lshl_or_b32" => Bits(a << (b & 31) | c),
        "v_add_lshl_u32" => Bits(a.wrapping_add(b) << (c & 31)),
        "v_and_or_b32" => Bits(a & b | c),
        "v_or3_b32" => Bits(a | b | c),
        "v_xor3_b32" => Bits(a ^ b ^ c),
        "v_xad_u32" => Bits((a ^ b).wrapping_add(c)),
        "v_add3_u32" => Bits(a.wrapping_add(b).wrapping_add(c)),
        "v_bfe_u32" => Bits(bfe(false)),
        "v_bfe_i32" => Bits(bfe(true)),
        "v_bfi_b32" => Bits(a & b | !a & c),
        "v_bfm_b32" => Bits(((1u32 << (a & 31)) - 1) << (b & 31)),
        "v_bcnt_u32_b32" => Bits(a.count_ones().wrapping_add(b)),
        "v_alignbit_b32" => Bits(((u64::from(a) << 32 | u64::from(b)) >> (c & 31)) as u32),
        "v_alignbyte_b32" => Bits(((u64::from(a) << 32 | u64::from(b)) >> (8 * (c & 3))) as u32),
        "v_max_i32" => Bits(ia.max(ib) as u32),
        "v_min_i32" => Bits(ia.min(ib) as u32),
        "v_max_u32" => Bits(a.max(b)),
        "v_min_u32" => Bits(a.min(b)),
        "v_max3_i32" => Bits(ia.max(ib).max(ic) as u32),
        "v_min3_i32" => Bits(ia.min(ib).min(ic) as u32),
        "v_max3_u32" => Bits(a.max(b).max(c)),
        "v_min3_u32" => Bits(a.min(b).min(c)),
        "v_med3_i32" => Bits(ia.max(ib).min(ia.min(ib).max(ic)) as u32),
        "v_med3_u32" => Bits(a.max(b).min(a.min(b).max(c))),
        "v_perm_b32" => {
            let data = (u64::from(a) << 32 | u64::from(b)).to_le_bytes();
            let mut r = [0u8; 4];
            for (o, s) in r.iter_mut().zip(c.to_le_bytes()) {
                *o = match s {
                    0..=7 => data[usize::from(s)],
                    8..=11 => if data[usize::from(2 * (s - 8) + 1)] >> 7 != 0 { 0xFF } else { 0 },
                    12 => 0,
                    _ => 0xFF,
                };
            }
            Bits(u32::from_le_bytes(r))
        }
        "v_add_f32" => two(&|x, y, _| x + y),
        "v_sub_f32" => two(&|x, y, _| x - y),
        "v_subrev_f32" => two(&|x, y, _| y - x),
        "v_mul_f32" => two(&|x, y, _| x * y),
        "v_mul_legacy_f32" => two(&|x, y, _| if x == 0.0 || y == 0.0 { 0.0 } else { x * y }),
        "v_mac_f32" | "v_mad_f32" => mad(&|x, y, z| flushed(x * y) + z),
        "v_mac_legacy_f32" | "v_mad_legacy_f32" => {
            let zero = flush(a) << 1 == 0 || flush(b) << 1 == 0;
            if zero { two(&|_, _, z| 0.0 + z) } else { mad(&|x, y, z| flushed(x * y) + z) }
        }
        "v_fma_f32" | "v_fmac_f32" => match (two(&|x, y, z| x.mul_add(y, z)), two(&|x, y, z| x * y + z)) {
            // (the translator's own note: DXIL leaves fusing to the driver)
            (Float(mut p), Float(q)) => { p.extend(q); Float(p) }
            _ => unreachable!(),
        },
        "v_min_f32" => two(&|x, y, _| minnum(x, y)),
        "v_max_f32" => two(&|x, y, _| maxnum(x, y)),
        "v_min3_f32" => two(&|x, y, z| minnum(minnum(x, y), z)),
        "v_max3_f32" => two(&|x, y, z| maxnum(maxnum(x, y), z)),
        "v_med3_f32" => two(&|x, y, z| {
            if x.is_nan() || y.is_nan() || z.is_nan() {
                minnum(minnum(x, y), z)
            } else {
                x.max(y).min(x.min(y).max(z))
            }
        }),
        "v_trunc_f32" => two(&|x, _, _| x.trunc()),
        "v_floor_f32" => two(&|x, _, _| x.floor()),
        "v_ceil_f32" => two(&|x, _, _| x.ceil()),
        "v_rndne_f32" => two(&|x, _, _| x.round_ties_even()),
        "v_fract_f32" => two(&|x, _, _| if x.is_finite() { (x - x.floor()).min(f(0x3F7F_FFFF)) } else { f32::NAN }),
        "v_rcp_f32" | "v_rcp_iflag_f32" => near(&|x| 1.0 / x, 2),
        "v_rsq_f32" => near(&|x| if x == 0.0 { f64::INFINITY.copysign(x) } else { 1.0 / x.sqrt() }, 3),
        "v_sqrt_f32" => near(&|x| x.sqrt(), 3),
        "v_cvt_f32_i32" => Float(vec![ia as f32]),
        "v_cvt_f32_u32" => Float(vec![a as f32]),
        "v_cvt_i32_f32" => Bits(f(a) as i32 as u32),
        "v_cvt_u32_f32" => Bits(f(a) as u32),
        "v_cvt_flr_i32_f32" => if flush(a) == a { Bits(f(a).floor() as i32 as u32) } else { Skip },
        "v_cvt_rpi_i32_f32" => if flush(a) == a { Bits((f64::from(f(a)) + 0.5).floor() as i32 as u32) } else { Skip },
        "v_cvt_f32_ubyte0" => Float(vec![(a & 255) as f32]),
        "v_cvt_f32_ubyte1" => Float(vec![(a >> 8 & 255) as f32]),
        "v_cvt_f32_ubyte2" => Float(vec![(a >> 16 & 255) as f32]),
        "v_cvt_f32_ubyte3" => Float(vec![(a >> 24) as f32]),
        "v_cvt_f32_f16" => Float(vec![half(ha)]),
        "v_cvt_f16_f32" => Half(vec![to_half(f(a).into(), false)]),
        "v_cvt_f32_f64" => {
            let x = f64::from_bits(u64::from(b) << 32 | u64::from(a));
            Float(vec![x as f32, f(flush((x as f32).to_bits()))])
        }
        "v_add_f16" => h2(&|x, y| x + y),
        "v_sub_f16" => h2(&|x, y| x - y),
        "v_subrev_f16" => h2(&|x, y| y - x),
        "v_mul_f16" => h2(&|x, y| x * y),
        "v_max_f16" => h2(&|x, y| f64::from(maxnum(x as f32, y as f32))),
        "v_min_f16" => h2(&|x, y| f64::from(minnum(x as f32, y as f32))),
        "v_fma_f16" | "v_mad_f16" | "v_fmac_f16" => {
            let (x, y, z) = (f64::from(half(ha)), f64::from(half(hb)), f64::from(half(hc)));
            // (exact in f64, or rounded to f32 on the way: the translator's own note)
            Half(vec![to_half(x * y + z, false), to_half(((x * y + z) as f32).into(), false)])
        }
        "v_min3_f16" => h3(&|x, y, z| minnum(minnum(x, y), z)),
        "v_max3_f16" => h3(&|x, y, z| maxnum(maxnum(x, y), z)),
        "v_med3_f16" => h3(&|x, y, z| {
            if x.is_nan() || y.is_nan() || z.is_nan() {
                minnum(minnum(x, y), z)
            } else {
                x.max(y).min(x.min(y).max(z))
            }
        }),
        "v_fract_f16" => {
            let x = half(ha);
            let r = if x.is_finite() { (x - x.floor()).min(half(0x3BFF)) } else { f32::NAN };
            Half(vec![to_half(r.into(), false)])
        }
        "v_floor_f16" => Half(vec![to_half(half(ha).floor().into(), false)]),
        "v_ceil_f16" => Half(vec![to_half(half(ha).ceil().into(), false)]),
        "v_trunc_f16" => Half(vec![to_half(half(ha).trunc().into(), false)]),
        "v_rndne_f16" => Half(vec![to_half(half(ha).round_ties_even().into(), false)]),
        "v_cvt_f16_u16" => Half(vec![to_half(ha.into(), false)]),
        "v_cvt_f16_i16" => Half(vec![to_half(sx(a, 16).into(), false)]),
        "v_cvt_u16_f16" => keep(half(ha) as u16 as u32),
        "v_cvt_i16_f16" => keep(half(ha) as i16 as u16 as u32),
        "v_cvt_norm_i16_f16" | "v_cvt_norm_u16_f16" => {
            let x = f64::from(half(ha));
            let (lo, s) = if name == "v_cvt_norm_i16_f16" { (-1.0, 32767.0) } else { (0.0, 65535.0) };
            keep(if x.is_nan() { 0 } else { (x.clamp(lo, 1.0) * s).round_ties_even() as i32 as u32 })
        }
        "v_add_nc_u16" => keep(a.wrapping_add(b)),
        "v_sub_nc_u16" => keep(a.wrapping_sub(b)),
        "v_subrev_nc_u16" => keep(b.wrapping_sub(a)),
        "v_mul_lo_u16" => keep(ha.wrapping_mul(hb)),
        "v_lshlrev_b16" => keep(hb << (a & 15)),
        "v_lshrrev_b16" => keep(hb >> (a & 15)),
        "v_ashrrev_i16" => keep((sx(b, 16) >> (a & 15)) as u32),
        "v_max_u16" => keep(ha.max(hb)),
        "v_min_u16" => keep(ha.min(hb)),
        "v_max_i16" => keep(sx(a, 16).max(sx(b, 16)) as u32),
        "v_min_i16" => keep(sx(a, 16).min(sx(b, 16)) as u32),
        "v_cvt_pkrtz_f16_f32" => {
            let (x, y) = (to_half(f(a).into(), true), to_half(f(b).into(), true));
            if f(a).is_nan() || f(b).is_nan() { Skip } else { Bits(x | y << 16) }
        }
        "v_pack_b32_f16" => Bits(ha | hb << 16),
        "v_cvt_pk_u8_f32" => {
            let x = f(a).round_ties_even().clamp(0.0, 255.0) as u32;
            let at = 8 * (b & 3);
            Bits(c & !(0xFF << at) | x << at)
        }
        "v_cubeid_f32" | "v_cubesc_f32" | "v_cubetc_f32" | "v_cubema_f32" => {
            let (x, y, z) = (f(flush(a)), f(flush(b)), f(flush(c)));
            if x.is_nan() || y.is_nan() || z.is_nan() {
                return Some(Skip);
            }
            let (id, sc, tc, ma) = if z.abs() >= x.abs() && z.abs() >= y.abs() {
                if z < 0.0 { (5.0, -x, -y, z) } else { (4.0, x, -y, z) }
            } else if y.abs() >= x.abs() {
                if y < 0.0 { (3.0, x, -z, y) } else { (2.0, x, z, y) }
            } else if x < 0.0 {
                (1.0, z, -y, x)
            } else {
                (0.0, -z, -y, x)
            };
            let r = match name {
                "v_cubeid_f32" => id,
                "v_cubesc_f32" => sc,
                "v_cubetc_f32" => tc,
                _ => 2.0 * ma,
            };
            // (a denormal coordinate may come through as it is)
            if [a, b, c].iter().any(|&k| flush(k) != k) { Skip } else { Float(vec![r]) }
        }
        _ => return None,
    })
}

/// The shortcuts every host but most Radeons takes (`emit::FAST_FP`, `emit::FAST_MUL_LEGACY`),
/// each worth 15 to 30% of the size of the title's heaviest programs on an NVIDIA driver: where
/// they may answer otherwise than the console, and by how much. Anything else is a fault.
fn shortcut(name: &str, [a, b, c]: [u32; 3], want: &Want, got: u32, clamp: bool) -> bool {
    let odd = |x: u32| x & 0x7F80_0000 == 0x7F80_0000;
    let nan = |x: u32| f(x).is_nan();
    match (name, want) {
        // 0 * infinity is the host's NaN.
        ("v_mul_legacy_f32" | "v_mad_legacy_f32" | "v_mac_legacy_f32", _) => {
            (odd(a) && flush(b) << 1 == 0 || odd(b) && flush(a) << 1 == 0) && (nan(got) || clamp && got == 0)
        }
        ("v_med3_f32", _) => nan(a) || nan(b) || nan(c),
        ("v_med3_f16", _) => [a, b, c].iter().any(|&x| x & 0x7FFF > 0x7C00),
        // Halves are cut, not rounded: the next one toward zero at most.
        (_, Want::Half(xs)) => xs.iter().any(|&x| x == (got & 0xFFFF) + 1),
        _ => false,
    }
}

/// A driver folds an output modifier into the operation: a result only the step between them
/// takes past the largest float, or below the least normal one, may keep its size.
fn edge(mods: Mods, want: &Want, got: u32) -> bool {
    let xs: &[f32] = match want {
        Want::Float(xs) => xs,
        Want::Near(x, _) => std::slice::from_ref(x),
        _ => return false,
    };
    let least = f32::MIN_POSITIVE * 4.0;
    mods.omod != 0
        && xs.iter().any(|x| {
            x.is_infinite() && f(got).abs() >= f32::MAX / 2.0 && x.signum() == f(got).signum()
                || x.abs() <= least && f(got) == 0.0
        })
}

fn agrees(want: &Want, got: [u32; 2]) -> bool {
    let g = got[0];
    let same = |x: f32| x.to_bits() == g || x.is_nan() && f(g).is_nan() || x == 0.0 && f(g) == 0.0;
    match want {
        Want::Bits(x) => *x == g,
        Want::Wide(x) => *x == u64::from(got[1]) << 32 | u64::from(g),
        Want::Float(xs) => xs.iter().any(|&x| same(x)),
        Want::Near(x, ulp) => {
            same(*x)
                || same(f(flush(x.to_bits())))
                || x.is_sign_positive() == f(g).is_sign_positive() && !f(g).is_nan() && !x.is_nan()
                    && x.to_bits().abs_diff(g) <= *ulp
        }
        Want::Half(xs) => xs.iter().any(|&x| {
            let g = g & 0xFFFF;
            x == g || x & 0x7FFF > 0x7C00 && g & 0x7FFF > 0x7C00 || x & 0x7FFF == 0 && g & 0x7FFF == 0
        }),
        Want::Skip => true,
    }
}

fn shown(want: &Want) -> String {
    match want {
        Want::Bits(x) => format!("{x:08x}"),
        Want::Wide(x) => format!("{x:016x}"),
        Want::Float(xs) => format!("{:08x} ({})", xs[0].to_bits(), xs[0]),
        Want::Near(x, n) => format!("{:08x} ({x}) within {n}", x.to_bits()),
        Want::Half(xs) => format!("{:04x} ({})", xs[0], half(xs[0])),
        Want::Skip => String::new(),
    }
}

/// Rows of three inputs: the awkward values against each other, then random ones.
fn inputs() -> Vec<[u32; 3]> {
    const EDGE: [u32; 34] = [
        0, 0x8000_0000, 1, 0x8000_0001, 0x007F_FFFF, 0x0080_0000, 0x7F7F_FFFF, 0xFF7F_FFFF, 0x7F80_0000, 0xFF80_0000,
        0x7FC0_0000, 0xFFC0_0001, 0x7F80_0001, 0x3F80_0000, 0xBF80_0000, 0x3F00_0000, 0xBF00_0000, 0x3FC0_0000,
        0x4020_0000, 0xB300_0000, 0x4F00_0000, 0x4F80_0000, 0xCF00_0000, 0x7FFF_FFFF, 0xFFFF_FFFF, 31, 32, 0x0C0B_0A09,
        0x0000_7C00, 0x0000_FC00, 0x0000_7E01, 0x3C00_BC00, 0x0001_03FF, 0x477F_F000,
    ];
    let mut seed = 0x9E37_79B9u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut rows = Vec::new();
    for a in EDGE {
        for b in EDGE {
            rows.push([a, b, EDGE[next() as usize % EDGE.len()]]);
        }
    }
    while rows.len() < ROWS {
        let mut r = [next(), next(), next()];
        // Half of the random rows hold numbers of a usual size.
        if rows.len() % 2 == 0 {
            for x in &mut r {
                *x = *x & 0x807F_FFFF | (112 + (*x >> 23) % 32) << 23;
            }
        }
        rows.push(r);
    }
    rows
}

// ---- the card ----

struct Card {
    device: ID3D12Device,
    queue: ID3D12CommandQueue,
    heap: ID3D12DescriptorHeap,
    upload: ID3D12Resource,
    table: ID3D12Resource,
    data: ID3D12Resource,
    back: ID3D12Resource,
}

const SIZE: u64 = (ROW * ROWS) as u64;

impl Card {
    fn new() -> Self {
        unsafe {
            let mut device = None;
            D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device).expect("a D3D12 device");
            let device: ID3D12Device = device.unwrap();
            // (The software adapter is the default one on a PC without a card.)
            let factory: IDXGIFactory4 = CreateDXGIFactory1().unwrap();
            let desc = factory.EnumAdapterByLuid::<IDXGIAdapter1>(device.GetAdapterLuid()).unwrap().GetDesc1().unwrap();
            assert!(desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0 && (desc.VendorId, desc.DeviceId) != (0x1414, 0x8c), "the default adapter is no card");
            let queue = device
                .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })
                .unwrap();
            let heap: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                    NumDescriptors: 1,
                    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    NodeMask: 0,
                })
                .unwrap();
            let make = |kind, size: u64, flags, state| {
                let mut out: Option<ID3D12Resource> = None;
                device
                    .CreateCommittedResource(
                        &D3D12_HEAP_PROPERTIES { Type: kind, ..Default::default() },
                        D3D12_HEAP_FLAG_NONE,
                        &D3D12_RESOURCE_DESC {
                            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                            Width: size,
                            Height: 1,
                            DepthOrArraySize: 1,
                            MipLevels: 1,
                            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                            Flags: flags,
                            ..Default::default()
                        },
                        state,
                        None,
                        &mut out,
                    )
                    .unwrap();
                out.unwrap()
            };
            let up = D3D12_RESOURCE_STATE_GENERIC_READ;
            let upload = make(D3D12_HEAP_TYPE_UPLOAD, SIZE, D3D12_RESOURCE_FLAG_NONE, up);
            let table = make(D3D12_HEAP_TYPE_UPLOAD, 256, D3D12_RESOURCE_FLAG_NONE, up);
            let data = make(
                D3D12_HEAP_TYPE_DEFAULT,
                SIZE,
                D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
                D3D12_RESOURCE_STATE_COMMON,
            );
            let back = make(D3D12_HEAP_TYPE_READBACK, SIZE, D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_COPY_DEST);
            // Every entry of the view list names heap slot 0, where the raw view lies.
            let mut p = std::ptr::null_mut();
            table.Map(0, None, Some(&mut p)).unwrap();
            std::ptr::write_bytes(p.cast::<u8>(), 0, 256);
            table.Unmap(0, None);
            device.CreateUnorderedAccessView(
                &data,
                None,
                Some(&D3D12_UNORDERED_ACCESS_VIEW_DESC {
                    Format: DXGI_FORMAT_R32_TYPELESS,
                    ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
                    Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                        Buffer: D3D12_BUFFER_UAV {
                            NumElements: (SIZE / 4) as u32,
                            Flags: D3D12_BUFFER_UAV_FLAG_RAW,
                            ..Default::default()
                        },
                    },
                }),
                heap.GetCPUDescriptorHandleForHeapStart(),
            );
            Card { device, queue, heap, upload, table, data, back }
        }
    }

    fn pipeline(&self, s: &HostShader) -> Result<(ID3D12RootSignature, ID3D12PipelineState), String> {
        let odd = !s.root_cbvs.is_empty()
            || !s.root_uavs.is_empty()
            || s.promoted_table_uavs.len() > 1
            || !s.promoted_cbvs.is_empty()
            || s.root_srvs.iter().any(|&t| t != emit::SLOT_TABLES);
        if odd {
            return Err(format!(
                "bindings this test does not make: {:?} {:?} {:?}",
                s.root_srvs, s.root_uavs, s.promoted_table_uavs
            ));
        }
        let range = D3D12_DESCRIPTOR_RANGE {
            RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_UAV,
            NumDescriptors: 1,
            BaseShaderRegister: 0,
            RegisterSpace: emit::PROMOTED_TABLE_SRV_SPACE,
            OffsetInDescriptorsFromTableStart: 0,
        };
        let params = [
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS { ShaderRegister: 0, RegisterSpace: 0, Num32BitValues: 32 },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_SRV,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Descriptor: D3D12_ROOT_DESCRIPTOR {
                        ShaderRegister: emit::SLOT_TABLES.into(),
                        RegisterSpace: emit::ROOT_CBV_SPACE,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE { NumDescriptorRanges: 1, pDescriptorRanges: &range },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
        unsafe {
            let mut blob = None;
            D3D12SerializeRootSignature(
                &D3D12_ROOT_SIGNATURE_DESC {
                    NumParameters: params.len() as u32,
                    pParameters: params.as_ptr(),
                    Flags: D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED,
                    ..Default::default()
                },
                D3D_ROOT_SIGNATURE_VERSION_1,
                &mut blob,
                None,
            )
            .map_err(|e| e.to_string())?;
            let blob: ID3DBlob = blob.unwrap();
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            let root: ID3D12RootSignature = self.device.CreateRootSignature(0, bytes).map_err(|e| e.to_string())?;
            let pso = self
                .device
                .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: s.dxil.as_ptr().cast(), BytecodeLength: s.dxil.len() },
                    ..Default::default()
                })
                .map_err(|e| e.to_string())?;
            Ok((root, pso))
        }
    }

    /// Runs `s` once for each set of its root constants and gives the buffer back.
    fn run(&self, s: &HostShader, rows: &[[u32; 3]], calls: &[[u32; 5]]) -> Result<Vec<u32>, String> {
        let (root, pso) = self.pipeline(s)?;
        unsafe {
            let mut p = std::ptr::null_mut();
            self.upload.Map(0, None, Some(&mut p)).unwrap();
            let words = std::slice::from_raw_parts_mut(p.cast::<u32>(), SIZE as usize / 4);
            words.fill(0xDEAD_BEEF);
            for (r, row) in rows.iter().enumerate() {
                words[r * ROW / 4..][..3].copy_from_slice(row);
            }
            self.upload.Unmap(0, None);
            let alloc: ID3D12CommandAllocator =
                self.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
            let list: ID3D12GraphicsCommandList =
                self.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &alloc, &pso).unwrap();
            let turn = |from, to| D3D12_RESOURCE_BARRIER {
                Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
                Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
                Anonymous: D3D12_RESOURCE_BARRIER_0 {
                    Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                        pResource: std::mem::transmute_copy(&self.data),
                        Subresource: 0,
                        StateBefore: from,
                        StateAfter: to,
                    }),
                },
            };
            list.CopyResource(&self.data, &self.upload);
            list.ResourceBarrier(&[turn(D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
            list.SetDescriptorHeaps(&[Some(self.heap.clone())]);
            list.SetComputeRootSignature(&root);
            list.SetComputeRootShaderResourceView(1, self.table.GetGPUVirtualAddress());
            list.SetComputeRootDescriptorTable(2, self.heap.GetGPUDescriptorHandleForHeapStart());
            for call in calls {
                let mut user = [0u32; 32];
                for u in &s.user_data {
                    if u.root == RootType::Constants {
                        user[u.index as usize] = call[u.dword as usize + if u.slot == 2 { 4 } else { 0 }];
                    }
                }
                list.SetComputeRoot32BitConstants(0, 32, user.as_ptr().cast(), 0);
                list.Dispatch(1, 1, 1);
            }
            list.ResourceBarrier(&[turn(D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            list.CopyResource(&self.back, &self.data);
            list.Close().map_err(|e| e.to_string())?;
            self.queue.ExecuteCommandLists(&[Some(list.cast().unwrap())]);
            let fence: ID3D12Fence = self.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            self.queue.Signal(&fence, 1).unwrap();
            // (no event: waits here until the card is done)
            fence.SetEventOnCompletion(1, Default::default()).map_err(|e| e.to_string())?;
            self.device.GetDeviceRemovedReason().map_err(|e| e.to_string())?;
            self.back.Map(0, None, Some(&mut p)).unwrap();
            let out = std::slice::from_raw_parts(p.cast::<u32>(), SIZE as usize / 4).to_vec();
            self.back.Unmap(0, None);
            Ok(out)
        }
    }
}

#[test]
#[ignore = "requires a D3D12 card with shader model 6.6"]
fn vector_instructions_give_what_the_console_gives() {
    let card = Card::new();
    let rows = inputs();
    let only = std::env::var("CARD_ONLY").ok();
    let mut head: Vec<u32> = Vec::new();
    head.extend(vop3(0x346, 1, [v(0), 128 + 6, 0])); // v1 = (v0 << 6) + s0
    for k in 0..3 {
        head.extend(load(2 + k, 1, 4 * k));
    }
    head.extend([mov(5, v(4)), mov(6, 128)]);
    let at = 16 + 4 * head.len();
    let calls: Vec<[u32; 5]> = (0..ROWS / 64).map(|g| [(g * 64 * ROW) as u32, 0, 0, 0, 0]).collect();
    let (mut tested, mut unmodelled, mut refused, mut wrong) = (0, Vec::new(), Vec::new(), BTreeMap::new());
    let mut floats = std::collections::BTreeSet::new();
    // VOPC, VOP2, VOP1 and the VOP3-only opcodes, all in their VOP3 encoding.
    let fast = emit::shader_opt() & 0x300 == 0x300;
    let shapes = [
        Mods::default(),
        Mods { neg: 7, ..Mods::default() },
        Mods { abs: 7, ..Mods::default() },
        Mods { abs: 3, neg: 5, ..Mods::default() },
        Mods { clamp: true, ..Mods::default() },
        Mods { omod: 1, ..Mods::default() },
        Mods { omod: 2, clamp: true, ..Mods::default() },
        Mods { omod: 3, neg: 2, ..Mods::default() },
    ];
    for (op, mods) in (0..0x400u32).flat_map(|op| shapes.map(|m| (op, m))) {
        let compare = op < 0x100;
        if mods != Mods::default() && !floats.contains(&op) {
            continue;
        }
        let mut body = head.clone();
        if compare && (mods.clamp || mods.omod != 0) {
            continue;
        }
        // A compare's mask goes to s[20:21]; then 1 or 0 by it.
        body.extend(mods.put(vop3(op, if compare { 20 } else { 5 }, [v(2), v(3), v(4)])));
        if compare {
            body.extend(vop3(0x101, 5, [128, 129, 20]));
        }
        body.extend(store(5, 1, 32));
        body.extend(store(6, 1, 36));
        let (s, name) = match std::panic::catch_unwind(|| translate(&body, 64, at)) {
            Ok(Ok(x)) => x,
            Ok(Err(why)) => {
                refused.push(format!("{op:#x} {why}"));
                continue;
            }
            Err(_) => continue,
        };
        if only.as_ref().is_some_and(|o| *o != name) {
            continue;
        }
        if model(&name, [0; 3], 0).is_none() {
            if mods == Mods::default() {
                unmodelled.push(name);
            }
            continue;
        }
        let out = match card.run(&s, &rows, &calls) {
            Ok(x) => x,
            Err(why) => panic!("{name}: {why}"),
        };
        tested += 1;
        let halves = name.ends_with("_f16") && name != "v_cvt_f16_f32" || name == "v_cvt_f32_f16" || name.contains("16_f16");
        if name.ends_with("_f32") || halves {
            // (the legacy and cube families take modifiers like the rest)
            floats.insert(op);
        }
        let mut bad = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            let got = [out[r * ROW / 4 + 8], out[r * ROW / 4 + 9]];
            let mut seen = mods.sources(halves, *row);
            if name.contains("mac_") {
                seen[2] = row[2]; // (the destination's old value, which no modifier reaches)
            }
            let want = mods.result(model(&name, seen, row[2]).unwrap());
            if !agrees(&want, got) && !edge(mods, &want, got[0])
                && !(fast && shortcut(&name, seen, &want, got[0], mods.clamp))
            {
                bad.push(format!("{:08x} {:08x} {:08x}: card {:08x} ({}) want {}", row[0], row[1], row[2], got[0], f(got[0]), shown(&want)));
            }
        }
        if !bad.is_empty() {
            let how = format!("{name} abs {} neg {} clamp {} omod {}", mods.abs, mods.neg, mods.clamp, mods.omod);
            wrong.insert(how, bad);
        }
    }
    println!("instructions and their modifiers compared on the card: {tested}, {} inputs each, shortcuts {fast}", rows.len());
    println!("translated, no model here: {unmodelled:?}");
    if std::env::var_os("CARD_REFUSED").is_some() {
        println!("not translated alone: {refused:#?}");
    }
    for (name, bad) in &wrong {
        println!("DIFFERS {name}: {} of {}", bad.len(), rows.len());
        for b in bad.iter().take(if only.is_some() { 40 } else { 4 }) {
            println!("    {b}");
        }
    }
    assert!(wrong.is_empty(), "{} instructions differ", wrong.len());
    assert!(only.is_some() || tested > 100, "only {tested} instructions ran");
}

/// The scalar model: `a`, `b` the sources (their low halves for 32-bit operations), `d` the
/// destination's old value, `scc` the bit before. The result (None: none is written) and
/// the bit after.
fn scalar(name: &str, a: u64, b: u64, d: u64, scc: bool) -> Option<(Option<u64>, bool)> {
    let wide = name.contains("64");
    let (x, y) = (a as u32, b as u32);
    let (ix, iy) = (x as i32, y as i32);
    let n32 = |r: u32| Some((Some(u64::from(r)), r != 0));
    let same = |r: u64| Some((Some(r), scc));
    let bit = |t: bool| Some((None, t));
    let logic = |r: u64| {
        let r = if wide { r } else { r & 0xFFFF_FFFF };
        Some((Some(r), r != 0))
    };
    let field = |v: u64, bits: u32, signed: bool| -> u64 {
        let (o, w) = (y & (bits - 1), y >> 16 & 0x7F);
        let w = w.min(bits);
        if w == 0 {
            return 0;
        }
        let top = |v: u64| if bits == 32 { i64::from(v as u32 as i32) } else { v as i64 };
        let raw = if signed { (top(v) >> o) as u64 } else { v >> o };
        let r = if w >= 64 {
            raw
        } else if signed && o + w < bits {
            ((raw << (64 - w)) as i64 >> (64 - w)) as u64
        } else if signed {
            raw
        } else {
            raw & ((1u64 << w) - 1)
        };
        if bits == 32 { r & 0xFFFF_FFFF } else { r }
    };
    match name {
        "s_add_u32" => Some((Some(x.wrapping_add(y).into()), x.checked_add(y).is_none())),
        "s_sub_u32" => Some((Some(x.wrapping_sub(y).into()), y > x)),
        "s_add_i32" => Some((Some(x.wrapping_add(y).into()), ix.checked_add(iy).is_none())),
        "s_sub_i32" => Some((Some(x.wrapping_sub(y).into()), ix.checked_sub(iy).is_none())),
        "s_addc_u32" => {
            let r = u64::from(x) + u64::from(y) + u64::from(scc);
            Some((Some(r & 0xFFFF_FFFF), r >> 32 != 0))
        }
        "s_subb_u32" => {
            let r = i64::from(x) - i64::from(y) - i64::from(scc);
            Some((Some(r as u64 & 0xFFFF_FFFF), r < 0))
        }
        "s_min_i32" => Some((Some((ix.min(iy) as u32).into()), ix < iy)),
        "s_min_u32" => Some((Some(x.min(y).into()), x < y)),
        "s_max_i32" => Some((Some((ix.max(iy) as u32).into()), ix > iy)),
        "s_max_u32" => Some((Some(x.max(y).into()), x > y)),
        "s_cselect_b32" => same(u64::from(if scc { x } else { y })),
        "s_cselect_b64" => same(if scc { a } else { b }),
        "s_and_b32" | "s_and_b64" => logic(a & b),
        "s_or_b32" | "s_or_b64" => logic(a | b),
        "s_xor_b32" | "s_xor_b64" => logic(a ^ b),
        "s_andn2_b32" | "s_andn2_b64" => logic(a & !b),
        "s_orn2_b32" | "s_orn2_b64" => logic(a | !b),
        "s_nand_b32" | "s_nand_b64" => logic(!(a & b)),
        "s_nor_b32" | "s_nor_b64" => logic(!(a | b)),
        "s_xnor_b32" | "s_xnor_b64" => logic(!(a ^ b)),
        "s_lshl_b32" => n32(x << (y & 31)),
        "s_lshl_b64" => logic(a << (y & 63)),
        "s_lshr_b32" => n32(x >> (y & 31)),
        "s_lshr_b64" => logic(a >> (y & 63)),
        "s_ashr_i32" => n32((ix >> (y & 31)) as u32),
        "s_ashr_i64" => logic((a as i64 >> (y & 63)) as u64),
        "s_bfm_b32" => same((((1u32 << (x & 31)) - 1) << (y & 31)).into()),
        "s_bfm_b64" => same(((1u64 << (x & 63)) - 1) << (y & 63)),
        "s_mul_i32" => same(x.wrapping_mul(y).into()),
        "s_mul_hi_u32" => same(u64::from(x) * u64::from(y) >> 32),
        "s_mul_hi_i32" => same(((i64::from(ix) * i64::from(iy) >> 32) as u32).into()),
        "s_bfe_u32" => logic(field(u64::from(x), 32, false)),
        "s_bfe_i32" => logic(field(u64::from(x), 32, true)),
        "s_bfe_u64" => logic(field(a, 64, false)),
        "s_bfe_i64" => logic(field(a, 64, true)),
        "s_absdiff_i32" => n32(ix.wrapping_sub(iy).wrapping_abs() as u32),
        "s_lshl1_add_u32" | "s_lshl2_add_u32" | "s_lshl3_add_u32" | "s_lshl4_add_u32" => {
            let r = (u64::from(x) << (name.as_bytes()[6] - b'0')) + u64::from(y);
            Some((Some(r & 0xFFFF_FFFF), r >> 32 != 0))
        }
        "s_pack_ll_b32_b16" => same((x & 0xFFFF | y << 16).into()),
        "s_pack_lh_b32_b16" => same((x & 0xFFFF | y & 0xFFFF_0000).into()),
        "s_pack_hh_b32_b16" => same((x >> 16 | y & 0xFFFF_0000).into()),
        "s_mov_b32" => same(x.into()),
        "s_mov_b64" => same(a),
        "s_cmov_b32" => same(if scc { x.into() } else { d & 0xFFFF_FFFF }),
        "s_cmov_b64" => same(if scc { a } else { d }),
        "s_not_b32" | "s_not_b64" => logic(!a),
        "s_wqm_b32" | "s_wqm_b64" => {
            let v = if wide { a } else { x.into() };
            logic((0..16).filter(|q| v >> (4 * q) & 15 != 0).fold(0, |r, q| r | 15 << (4 * q)))
        }
        "s_brev_b32" => same(x.reverse_bits().into()),
        "s_brev_b64" => same(a.reverse_bits()),
        "s_bcnt0_i32_b32" => n32(x.count_zeros()),
        "s_bcnt0_i32_b64" => n32(a.count_zeros()),
        "s_bcnt1_i32_b32" => n32(x.count_ones()),
        "s_bcnt1_i32_b64" => n32(a.count_ones()),
        "s_ff0_i32_b32" => same(if x == u32::MAX { u32::MAX } else { x.trailing_ones() }.into()),
        "s_ff0_i32_b64" => same(if a == u64::MAX { u32::MAX } else { a.trailing_ones() }.into()),
        "s_ff1_i32_b32" => same(if x == 0 { u32::MAX } else { x.trailing_zeros() }.into()),
        "s_ff1_i32_b64" => same(if a == 0 { u32::MAX } else { a.trailing_zeros() }.into()),
        "s_flbit_i32_b32" => same(if x == 0 { u32::MAX } else { x.leading_zeros() }.into()),
        "s_flbit_i32_b64" => same(if a == 0 { u32::MAX } else { a.leading_zeros() }.into()),
        "s_flbit_i32" => {
            same(if x == 0 || x == u32::MAX { u32::MAX } else { x.leading_zeros().max(x.leading_ones()) }.into())
        }
        "s_sext_i32_i8" => n32(sx(x, 8) as u32).map(|r| (r.0, scc)),
        "s_sext_i32_i16" => n32(sx(x, 16) as u32).map(|r| (r.0, scc)),
        "s_bitset0_b32" => same(d & 0xFFFF_FFFF & !(1 << (x & 31))),
        "s_bitset1_b32" => same(d & 0xFFFF_FFFF | 1 << (x & 31)),
        "s_abs_i32" => n32(ix.wrapping_abs() as u32),
        "s_cmp_eq_i32" | "s_cmp_eq_u32" => bit(x == y),
        "s_cmp_lg_i32" | "s_cmp_lg_u32" => bit(x != y),
        "s_cmp_gt_i32" => bit(ix > iy),
        "s_cmp_ge_i32" => bit(ix >= iy),
        "s_cmp_lt_i32" => bit(ix < iy),
        "s_cmp_le_i32" => bit(ix <= iy),
        "s_cmp_gt_u32" => bit(x > y),
        "s_cmp_ge_u32" => bit(x >= y),
        "s_cmp_lt_u32" => bit(x < y),
        "s_cmp_le_u32" => bit(x <= y),
        "s_cmp_eq_u64" => bit(a == b),
        "s_cmp_lg_u64" => bit(a != b),
        "s_bitcmp0_b32" => bit(x >> (y & 31) & 1 == 0),
        "s_bitcmp1_b32" => bit(x >> (y & 31) & 1 == 1),
        "s_bitcmp0_b64" => bit(a >> (y & 63) & 1 == 0),
        "s_bitcmp1_b64" => bit(a >> (y & 63) & 1 == 1),
        _ => None,
    }
}

#[test]
#[ignore = "requires a D3D12 card with shader model 6.6"]
fn scalar_instructions_give_what_the_console_gives() {
    let card = Card::new();
    let mut calls: Vec<[u32; 5]> = Vec::new();
    // The awkward pairs, then random ones; the high halves from other rows. Every shift and
    // field operand of the usual sizes is among them.
    let rows = inputs();
    for (k, r) in rows.iter().enumerate().step_by(5) {
        let other = rows[(k * 7 + 3) % rows.len()];
        let y = match k % 4 {
            0 => r[1],
            1 => r[1] & 0x3F,
            _ => (r[1] & 0x7F) << 16 | r[2] & 0x3F,
        };
        calls.push([r[0], other[0], y, other[1], (calls.len() * ROW) as u32]);
    }
    let sop1 = |op: u32, d: u32, s: u32| 0xBE80_0000 | d << 16 | op << 8 | s;
    let sop2 = |op: u32, d: u32, a: u32, b: u32| 0x8000_0000 | op << 23 | d << 16 | b << 8 | a;
    // s12:13, the destination, holds b first; SCC is a's bit 32.
    let head = [sop1(3, 12, 2), sop1(3, 13, 3), sop2(0x0E, 7, 1, 129)];
    let at = 16 + 4 * head.len();
    let mut words: Vec<u32> = (0..0x60).map(|op| sop2(op, 12, 0, 2)).collect();
    words.extend((0..0x60).map(|op| sop1(op, 12, 0)));
    words.extend((0..0x20).map(|op| 0xBF00_0000 | op << 16 | 2 << 8));
    let (mut tested, mut unmodelled, mut wrong) = (0, Vec::new(), BTreeMap::new());
    for w in words {
        let mut body = head.to_vec();
        body.push(w);
        body.push(sop2(0x0A, 14, 129, 128)); // s14 = the bit after
        body.push(mov(1, 6));
        for (k, s) in [12, 13, 14].into_iter().enumerate() {
            body.push(mov(5, s));
            body.extend(store(5, 1, 32 + 4 * k as u32));
        }
        let Ok(Ok((s, name))) = std::panic::catch_unwind(|| translate(&body, 1, at)) else { continue };
        if scalar(&name, 0, 0, 0, false).is_none() {
            unmodelled.push(name);
            continue;
        }
        let out = card.run(&s, &[], &calls).unwrap_or_else(|why| panic!("{name}: {why}"));
        tested += 1;
        let mut bad = Vec::new();
        for (k, call) in calls.iter().enumerate() {
            let (a, b) = (u64::from(call[1]) << 32 | u64::from(call[0]), u64::from(call[3]) << 32 | u64::from(call[2]));
            let got = &out[k * ROW / 4 + 8..][..3];
            let (r, scc) = scalar(&name, a, b, b, call[1] & 1 != 0).unwrap();
            // A 32-bit result leaves the next register as it was.
            let r = r.unwrap_or(b);
            let two = name.ends_with("64") && !name.contains("_i32_b64") || name.ends_with("_i64");
            let r = if two { r } else { b & !0xFFFF_FFFF | r & 0xFFFF_FFFF };
            if u64::from(got[1]) << 32 | u64::from(got[0]) != r || got[2] != u32::from(scc) {
                bad.push(format!("{a:016x} {b:016x} scc {}: card {:08x}{:08x} scc {} want {r:016x} scc {}", call[1] & 1, got[1], got[0], got[2], u32::from(scc)));
            }
        }
        if !bad.is_empty() {
            wrong.insert(name, bad);
        }
    }
    println!("scalar instructions compared on the card: {tested}, {} inputs each", calls.len());
    println!("translated, no model here: {unmodelled:?}");
    for (name, bad) in &wrong {
        println!("DIFFERS {name}: {}", bad.len());
        for b in bad.iter().take(4) {
            println!("    {b}");
        }
    }
    assert!(wrong.is_empty(), "{} instructions differ", wrong.len());
    assert!(tested > 60, "only {tested} instructions ran");
}
