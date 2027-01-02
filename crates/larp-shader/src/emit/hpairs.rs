//! The console's 16-bit attribute pairs kept packed between two stages of a pipeline.
//!
//! The console exports a vertex or mesh program's 16-bit attributes two per dword of a parameter
//! (`VsOutput::pack2`, laid out as `lower::packed_layout` says), and its pixel programs read them
//! so. The normal translation declares every 16-bit value a 32-bit component of its own: the
//! export splits each dword and widens each half, the pixel narrows it back. NVIDIA cards store
//! vertex and mesh outputs per component, so the 16-bit ones take twice the room they need.
//!
//! The paired form ([`translate_paired`]) passes such a parameter as it is: one u32 component per
//! console dword, in one element named after the element at the parameter's first dword, at the
//! parameter's first row, constant (nointerpolation); the other rows of the parameter are left out
//! of the signature. The export stores the dword's bits. The pixel reads a whole dword flat as it
//! is, and interpolates a half from the three vertices' dwords (`attributeAtVertex`), each half
//! widened as the console widens it, weighed by the barycentrics of the console's own read, and
//! rounds the sum to 16 bits as before. DXIL takes one barycentrics element of each kind
//! (perspective or not), so a second mode of the same kind reads the first one's element: the same
//! on a target of one sample a pixel, not under MSAA. A line or a point has fewer than three
//! vertices to interpolate from, and the geometry stage that completes a rectangle continues float
//! outputs only. A read the pixel path does not take fails the paired translation.
//!
//! The normal translation never changes: the host asks for both stages' paired forms when it makes
//! a pipeline they fit ([`pairs_differ`], [`signatures_link`]) and keeps the normal ones otherwise.
//! Each stage decides from its own console signature and stage data ([`packed`]): a parameter packs
//! when it holds whole rows of 16-bit values and nothing else. Two stages that declare different
//! elements there may decide differently; their signatures then do not link, and the host sees it.
//! The pixel also leaves out the 16-bit inputs that no read of its stage data reaches ([`unread`]):
//! the first stage may have packed them into another element.

use std::cell::Cell;

use super::container::SigElement;
use super::{HostShader, signature, translate, translate_quad_masked, translated_program};
use crate::ShaderError;
use crate::dxbc::{Container, FourCC};
use crate::fx::HashMap;
use crate::native::{HwStage, StageIo};

thread_local! {
    /// Whether this thread translates paired forms ([`translate_paired`]).
    static PACKING: Cell<bool> = const { Cell::new(false) };
}

/// `f` with this thread translating paired forms.
pub(super) fn with_packing<R>(f: impl FnOnce() -> R) -> R {
    crate::with_translation_setting(&PACKING, true, f)
}

/// Whether this thread translates paired forms.
pub(super) fn packing() -> bool {
    PACKING.get()
}

/// The paired host signature of `console` (a first stage's outputs, a pixel's inputs) and where
/// each packed parameter is in it ([`host_signature`]), or `None` when the paired form would
/// declare what the normal one does.
pub(super) fn paired(io: &StageIo, console: &[SigElement]) -> Option<(Vec<SigElement>, HashMap<u8, (usize, u8)>)> {
    let (packed, unread) = (packed(io, console), unread(io, console));
    (!packed.is_empty() || !unread.is_empty()).then(|| host_signature(console, &packed, &unread))
}

/// Whether the paired form of the vertex, mesh or pixel program of `container` differs from its
/// normal one: a first stage packs a parameter, a pixel packs one or leaves unread inputs out. A
/// mesh program of lines never does (a line has no third vertex to interpolate from).
pub fn pairs_differ(container: &[u8]) -> bool {
    let differ = || -> Result<bool, ShaderError> {
        let c = Container::parse(container)?;
        let native = translated_program(&c)?;
        let part = match (&native.stage, &native.io) {
            (HwStage::Ms, StageIo::Ms(io)) if io.topology != 2 => return Ok(false),
            (HwStage::Vs | HwStage::Ms, _) => FourCC::OSG1,
            (HwStage::Ps, _) => FourCC::ISG1,
            _ => return Ok(false),
        };
        let Some(part) = c.part(part) else { return Ok(false) };
        Ok(paired(&native.io, &signature(part.data)?).is_some())
    };
    differ().unwrap_or(false)
}

/// The paired form of a vertex, mesh or pixel program (`quad`: of [`translate_quad_masked`]). Where
/// [`pairs_differ`] is false the normal one serves.
pub fn translate_paired(container: &[u8], quad: bool) -> Result<HostShader, ShaderError> {
    with_packing(|| if quad { translate_quad_masked(container) } else { translate(container) })
}

/// Whether every input the pixel program `pixel` takes from the stage before it is an output of
/// `first` (both translated containers) at the same place with the same type, as D3D12 wants it.
pub fn signatures_link(first: &[u8], pixel: &[u8]) -> bool {
    let of = |container: &[u8], part| -> Result<Vec<SigElement>, ShaderError> {
        match Container::parse(container)?.part(part) {
            Some(part) => signature(part.data),
            None => Ok(Vec::new()),
        }
    };
    let (Ok(outputs), Ok(inputs)) = (of(first, FourCC::OSG1), of(pixel, FourCC::ISG1)) else {
        return false;
    };
    inputs.iter().filter(|i| i.kind == 0).all(|i| {
        outputs.iter().any(|o| {
            o.kind == 0
                && o.name.eq_ignore_ascii_case(&i.name)
                && (o.index, o.row, o.col, o.comp) == (i.index, i.row, i.col, i.comp)
                && o.cols >= i.cols
        })
    })
}

/// A console parameter of 16-bit pairs that travels packed: one u32 element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Packed {
    /// Its first row (its stage-data entry's): the host element's row.
    pub row: u8,
    /// The console dwords it uses: the host element's columns, from column 0.
    pub dwords: u8,
    /// The console signature's elements it holds (indices), the one at dword 0 first: it names
    /// the host element.
    pub elements: Vec<usize>,
}

/// The parameters of `console` (a stage's console signature: a producer's outputs, a pixel's
/// inputs) that can travel packed.
pub(super) fn packed(io: &StageIo, console: &[SigElement]) -> Vec<Packed> {
    let packs: Vec<(u8, Option<u8>)> = match io {
        StageIo::Vs { .. } | StageIo::Ms(_) => super::lower::half_outputs(io, console)
            .into_iter()
            .filter(|(_, h)| h.0)
            .map(|(r, h)| (r, h.1))
            .collect(),
        StageIo::Ps { .. } => super::lower::input_packs(io, console),
        _ => return Vec::new(),
    };
    // One partner per first row, as `packed_layout` takes it.
    let mut packs = packs;
    packs.sort_unstable();
    packs.dedup_by_key(|p| p.0);
    let at = |r: u8, col: u8| {
        console
            .iter()
            .position(|e| e.row == Some(u32::from(r)) && e.col == col)
    };
    let mut out = Vec::new();
    for (a, mut of) in super::lower::packed_layout(console, &packs) {
        // Its rows: the first and the partner the metadata pairs with it.
        let b = packs.iter().find(|p| p.0 == a).and_then(|p| p.1);
        let own = |r: Option<u32>| {
            r.is_some_and(|r| r == u32::from(a) || b.is_some_and(|b| r == u32::from(b)))
        };
        of.sort_by_key(|p| p.0);
        let Some(elements) = of
            .iter()
            .map(|&(_, r, col, _)| at(r, col))
            .collect::<Option<Vec<usize>>>()
        else {
            continue;
        };
        // Whole rows of 16-bit values and nothing else: each element a 16-bit value of one of
        // its rows, and every element of those rows in it.
        let whole = !elements.is_empty()
            && elements
                .iter()
                .all(|&i| console[i].half && console[i].kind == 0 && own(console[i].row))
            && (0..console.len()).all(|i| !own(console[i].row) || elements.contains(&i));
        // Not the interpolation modes: each program's PSV0 declares its own, and D3D12 does not
        // require them to match (the pixel weighs each read as that read asks).
        if whole {
            let dwords = of
                .iter()
                .map(|&(d, _, _, cols)| d + cols.div_ceil(2))
                .max()
                .unwrap_or(0);
            out.push(Packed {
                row: a,
                dwords,
                elements,
            });
        }
    }
    out
}

/// A pixel program's 16-bit inputs that no read of its stage data reaches (`console`, its
/// console signature: rows no entry names, elements no parameter's layout places), indices. With
/// the pairs packed they are left out of its signature: the producer may pack them into an
/// element named after another, and a pixel input no producer output gives does not link.
pub(super) fn unread(io: &StageIo, console: &[SigElement]) -> Vec<usize> {
    let StageIo::Ps { inputs, .. } = io else {
        return Vec::new();
    };
    let layout = super::lower::packed_layout(console, &super::lower::input_packs(io, console));
    let at = |e: &SigElement, r: u8| e.row == Some(u32::from(r));
    let read = |e: &SigElement| {
        inputs.iter().any(|i| at(e, i.row))
            || layout
                .iter()
                .flat_map(|p| &p.1)
                .any(|&(_, r, col, _)| at(e, r) && e.col == col)
    };
    (0..console.len())
        .filter(|&i| {
            console[i].half
                && console[i].kind == 0
                && console[i].row.is_some()
                && !read(&console[i])
        })
        .collect()
}

/// The host signature of `console` with each of `packed` one u32 element (its rows' elements
/// left out) and the elements `unread` left out, and where each packed one is: by first row,
/// (element index, dwords).
pub(super) fn host_signature(
    console: &[SigElement],
    packed: &[Packed],
    unread: &[usize],
) -> (Vec<SigElement>, HashMap<u8, (usize, u8)>) {
    let gone: Vec<usize> = packed
        .iter()
        .flat_map(|p| p.elements.iter().copied())
        .chain(unread.iter().copied())
        .collect();
    let mut out: Vec<SigElement> = (0..console.len())
        .filter(|i| !gone.contains(i))
        .map(|i| console[i].clone())
        .collect();
    let mut at = HashMap::default();
    for p in packed {
        let lead = &console[p.elements[0]];
        at.insert(p.row, (out.len(), p.dwords));
        out.push(SigElement {
            name: lead.name.clone(),
            index: lead.index,
            kind: 0,
            comp: 5,
            interp: 1,
            row: Some(u32::from(p.row)),
            col: 0,
            cols: p.dwords,
            usage: 0,
            half: false,
        });
    }
    (out, at)
}
