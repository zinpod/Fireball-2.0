//! Fireball 0.9.0: the geometry stage that stands in for host barycentrics.
//!
//! A host without them (`D3D12_OPTIONS3.BarycentricsSupported` false: RDNA 1
//! and its drivers) refuses every pipeline whose pixel shader reads
//! `SV_Barycentrics` or an input at one vertex (`GetAttributeAtVertex`). The
//! translation then reads them from inputs of its own instead
//! (`lower::set_host_barycentrics`): [`BARY_NAME`], three weights the host
//! interpolates in the barycentrics' mode, and `LARPV1`/`LARPV2` + an
//! element's name, that element at vertex 1 or 2, constant. This stage, behind
//! the translated vertex shader, makes them from each triangle: it writes every
//! input the pixel shader declares, register for register, emits the
//! triangle's three vertices in their order (so the first stays the provoking
//! vertex and the winding stays the title's), gives them the weights
//! (1, 0, 0), (0, 1, 0) and (0, 0, 1), and the copies the values of vertices 1
//! and 2. What the host interpolates from (1, 0, 0) and the like is what its
//! `SV_Barycentrics` would be, in every mode.
//!
//! Triangles only: a pipeline of lines or points keeps no such stage.

use super::bitcode::{Attr, Term, V};
use super::container::SigElement;
use super::lower::{BARY_NAME, VERTEX_PREFIX};
use super::shader::{Geometry, Shader};
use crate::ShaderError;
use crate::dxbc::{Container, FourCC};

/// The scalars a geometry shader may emit per invocation.
const MAX_SCALARS: u32 = 1024;
/// The rows of a signature.
const ROWS: u32 = 32;

/// Where an output's value comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// Input element `id` at each vertex.
    Copy(usize),
    /// Input element `id` at vertex `k`, at every vertex.
    Vertex(usize, u32),
    /// The weights: 1 in the vertex's own column.
    Weights,
    /// The triangle's number.
    Primitive,
}

/// Whether the translated pixel shader `ps` reads inputs that this stage
/// writes (it was translated for a host without barycentrics).
pub fn needs_barycentric_gs(ps: &[u8]) -> bool {
    Container::parse(ps)
        .ok()
        .and_then(|c| c.part(FourCC::ISG1).and_then(|p| super::signature(p.data).ok()))
        .is_some_and(|inputs| inputs.iter().any(|e| own_input(e).is_some()))
}

/// `Some(None)` for the weights, `Some(Some((k, name)))` for an element's
/// copy at vertex `k`.
fn own_input(e: &SigElement) -> Option<Option<(u32, &str)>> {
    if e.name == BARY_NAME {
        return Some(None);
    }
    let rest = e.name.strip_prefix(VERTEX_PREFIX)?;
    let k = match rest.as_bytes().first()? {
        b'1' => 1,
        b'2' => 2,
        _ => return None,
    };
    Some(Some((k, &rest[1..])))
}

/// The geometry shader (a DXIL container) between the translated vertex
/// shader `vs` and the translated pixel shader `ps` (both as
/// [`super::HostShader::dxil`]).
pub fn barycentric_gs(vs: &[u8], ps: &[u8]) -> Result<Vec<u8>, ShaderError> {
    let sig = |c: &Container<'_>, fourcc| -> Result<Vec<SigElement>, ShaderError> {
        match c.part(fourcc) {
            Some(part) => super::signature(part.data),
            None => Ok(Vec::new()),
        }
    };
    let outputs = sig(&Container::parse(vs)?, FourCC::OSG1)?;
    let ps = Container::parse(ps)?;
    let mut wanted = sig(&ps, FourCC::ISG1)?;
    if let Some(modes) = ps.part(FourCC::PSV0).and_then(|p| super::psv_interps(p.data, true)) {
        for e in &mut wanted {
            if let Some(row) = e.row {
                e.interp = modes.get(&(true, row, e.col, 0)).copied().unwrap_or(0);
            }
        }
    }
    build(outputs, &wanted)
}

/// Interpolation as `emit_program` declares a vertex shader's outputs (a
/// geometry shader's inputs and outputs carry the same modes).
fn vertex_mode(e: &SigElement) -> u8 {
    match (e.kind, e.comp) {
        (3, _) => 4,
        (0 | 6 | 7, 9) => 2,
        (0, _) => 1,
        _ => 0,
    }
}

fn build(mut vs_outputs: Vec<SigElement>, ps_inputs: &[SigElement]) -> Result<Vec<u8>, ShaderError> {
    let unsupported = |what| ShaderError::Unsupported { offset: 0, what };
    if vs_outputs.iter().any(|e| e.row.is_none()) {
        return Err(unsupported("a vertex output without a register before the barycentrics stage"));
    }
    let position = vs_outputs
        .iter()
        .position(|e| e.kind == 3 && e.comp == 9 && e.cols == 4)
        .ok_or_else(|| unsupported("a barycentrics stage without a four-component position"))?;
    for e in &mut vs_outputs {
        e.interp = vertex_mode(e);
        e.usage = (1 << e.cols) - 1;
    }
    let find = |name: &str, index: u32, e: &SigElement| -> Result<usize, ShaderError> {
        let id = vs_outputs
            .iter()
            .position(|o| o.name.eq_ignore_ascii_case(name) && o.index == index)
            .ok_or_else(|| unsupported("a pixel input no vertex output writes"))?;
        let o = &vs_outputs[id];
        if o.col != e.col || o.cols < e.cols || o.comp != e.comp {
            return Err(unsupported("a pixel input laid out unlike its vertex output"));
        }
        Ok(id)
    };

    // The pixel shader's inputs, register for register, and where each comes from.
    let mut outputs = Vec::new();
    let mut sources = Vec::new();
    for e in ps_inputs {
        // Made by the rasterizer (front face, sample index, coverage...).
        let Some(_) = e.row else { continue };
        let source = match own_input(e) {
            Some(None) => {
                if e.col != 0 || e.cols != 3 || e.comp != 9 {
                    return Err(unsupported("barycentric weights laid out unlike three floats"));
                }
                Source::Weights
            }
            Some(Some((k, name))) => Source::Vertex(find(name, e.index, e)?, k),
            None if e.kind == 10 => Source::Primitive,
            None => Source::Copy(find(&e.name, e.index, e)?),
        };
        let mut out = e.clone();
        out.usage = (1 << e.cols) - 1;
        out.interp = match source {
            Source::Weights => e.interp,
            Source::Primitive => 1,
            _ => vertex_mode(e),
        };
        outputs.push(out);
        sources.push(source);
    }
    // What the rasterizer needs that the pixel shader may not read: the
    // position, clip and cull distances, the target array and viewport
    // index, each in a row of its own.
    for (id, o) in vs_outputs.iter().enumerate() {
        if !matches!(o.kind, 3 | 4 | 5 | 6 | 7) || outputs.iter().any(|e: &SigElement| e.kind == o.kind && e.index == o.index) {
            continue;
        }
        let row = (0..ROWS)
            .find(|r| !outputs.iter().any(|e| e.row == Some(*r)))
            .ok_or_else(|| unsupported("a barycentrics stage without a free row"))?;
        outputs.push(SigElement {
            row: Some(row),
            ..o.clone()
        });
        sources.push(Source::Copy(id));
    }
    if !outputs.iter().any(|e| e.kind == 3) {
        return Err(unsupported("a barycentrics stage without a position"));
    }
    let _ = position;
    if outputs.iter().any(|e| e.row.is_some_and(|r| r >= ROWS)) {
        return Err(unsupported("a pixel input past the last row"));
    }
    let scalars: u32 = outputs.iter().map(|e| u32::from(e.cols)).sum();
    if scalars * 3 > MAX_SCALARS {
        return Err(unsupported("a barycentrics stage with more output components than a geometry shader emits"));
    }

    let mut s = Shader::new(false);
    s.geometry = Some(Geometry { max_vertices: 3 });
    s.inputs = vs_outputs;
    s.outputs = outputs;
    let b = s.entry;
    let (zero, one) = (s.m.f32(0f32.to_bits()), s.m.f32(1f32.to_bits()));
    let primitive = sources
        .contains(&Source::Primitive)
        .then(|| s.op(b, "primitiveID.i32", Attr::ReadNone, s.t.i32, 108, &[]));
    // Each input column at each vertex, loaded once where used.
    let mut loaded: std::collections::HashMap<(usize, u8, u32), V> = std::collections::HashMap::new();
    let stream = s.m.i8(0);
    for vertex in 0..3u32 {
        for (out, source) in sources.iter().enumerate() {
            let (cols, float) = (s.outputs[out].cols, s.outputs[out].comp == 9);
            for col in 0..cols {
                let value = match *source {
                    Source::Copy(id) => *loaded.entry((id, col, vertex)).or_insert_with(|| load(&mut s, id, col, vertex)),
                    Source::Vertex(id, k) => *loaded.entry((id, col, k)).or_insert_with(|| load(&mut s, id, col, k)),
                    Source::Weights => {
                        if u32::from(col) == vertex {
                            one
                        } else {
                            zero
                        }
                    }
                    Source::Primitive => primitive.expect("loaded above"),
                };
                let name = if float { "storeOutput.f32" } else { "storeOutput.i32" };
                let args = [s.m.i32(out as u32), s.m.i32(0), s.m.i8(col), value];
                s.op(b, name, Attr::NoUnwind, s.t.void, 5, &args);
            }
        }
        s.op(b, "emitStream", Attr::NoUnwind, s.t.void, 97, &[stream]);
    }
    s.op(b, "cutStream", Attr::NoUnwind, s.t.void, 98, &[stream]);
    s.m.terminate(b, Term::Ret);
    Ok(s.finish())
}

/// Column `col` of input `id` at vertex `vertex` of the triangle.
fn load(s: &mut Shader, id: usize, col: u8, vertex: u32) -> V {
    let (name, ty) = if s.inputs[id].comp == 9 {
        ("loadInput.f32", s.t.f32)
    } else {
        ("loadInput.i32", s.t.i32)
    };
    let args = [s.m.i32(id as u32), s.m.i32(0), s.m.i8(col), s.m.i32(vertex)];
    let entry = s.entry;
    s.op(entry, name, Attr::ReadNone, ty, 4, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(name: &str, index: u32, kind: u8, comp: u8, row: u32, cols: u8, interp: u8) -> SigElement {
        SigElement {
            name: name.into(),
            index,
            kind,
            comp,
            interp,
            row: Some(row),
            col: 0,
            cols,
            usage: (1 << cols) - 1,
            half: false,
        }
    }

    #[test]
    fn the_barycentrics_stage_writes_what_the_pixel_shader_reads_and_validates() {
        let vs = vec![
            element("SV_Position", 0, 3, 9, 0, 4, 0),
            element("ATTR", 0, 0, 9, 1, 4, 0),
            element("ATTR", 1, 0, 5, 2, 2, 0),
        ];
        let ps = vec![
            element("ATTR", 0, 0, 9, 1, 4, 1),
            element("ATTR", 1, 0, 5, 2, 2, 1),
            element(BARY_NAME, 0, 0, 9, 3, 3, 2),
            element("LARPV1ATTR", 0, 0, 9, 4, 4, 1),
            element("LARPV2ATTR", 0, 0, 9, 5, 4, 1),
        ];
        let mut shader = build(vs.clone(), &ps).unwrap();
        let container = Container::parse(&shader).unwrap();
        let out = super::super::signature(container.part(FourCC::OSG1).unwrap().data).unwrap();
        // The pixel shader's rows, and the position in the first free row.
        for e in &ps {
            assert!(out.iter().any(|o| o.name == e.name && o.index == e.index && o.row == e.row), "{}", e.name);
        }
        assert!(out.iter().any(|o| o.kind == 3 && o.row == Some(0)));
        let mut validator = super::super::validator::Validator::default_path()
            .map(|path| super::super::validator::Validator::load(Some(&path)).unwrap());
        if let Some(validator) = &mut validator {
            validator.validate(&mut shader).unwrap();
        }
        // A copy of an element the vertex shader does not write: not made.
        let missing = [element("LARPV1COLOR", 0, 0, 9, 4, 4, 1)];
        assert!(build(vs, &missing).is_err());
    }

    #[test]
    fn own_inputs_are_named_apart() {
        let e = |name: &str| element(name, 0, 0, 9, 0, 4, 1);
        assert_eq!(own_input(&e(BARY_NAME)), Some(None));
        assert_eq!(own_input(&e("LARPV1ATTR")), Some(Some((1, "ATTR"))));
        assert_eq!(own_input(&e("LARPV2TEXCOORD")), Some(Some((2, "TEXCOORD"))));
        assert_eq!(own_input(&e("LARPV3ATTR")), None);
        assert_eq!(own_input(&e("ATTR")), None);
    }
}
