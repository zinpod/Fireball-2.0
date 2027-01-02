//! Pipelines whose two stages pass the console's 16-bit attribute pairs packed
//! (`larp_shader::emit::translate_paired`): the vertex or mesh program stores half the
//! components, which NVIDIA cards take room for one by one.
//!
//! The choice is made for each pipeline when it is described (`host`'s `build`): both stages keep
//! the bindings of their normal translations, and only the code changes. A pipeline that does not
//! fit in every respect ([`fits`], [`code`]) runs its normal code, and so does one the host
//! refuses with the packed code.
//!
//! Off by default; `LARP_HALF_PAIRS=1` turns it on, meant for RTX cards
//! (`crate::vendor`).

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

use larp_shader::emit::{self, HostShader};

use super::{KEPT, Shader, Translated};

/// A program's paired form; `None` where it is the normal one or does not translate.
type Form = Arc<OnceLock<Option<Arc<HostShader>>>>;
/// By the program's hash, its stage and whether it is the quad mask variant.
type Forms = HashMap<(String, &'static str, bool), Form>;

/// The paired forms met so far. Their code is let go with the shader's other translations
/// ([`shed`]) and read from the shader cache again when a later pipeline needs it.
static FORMS: Mutex<Option<Forms>> = Mutex::new(None);
/// Pipelines made with packed pairs.
static MADE: AtomicU64 = AtomicU64::new(0);

/// What of a pipeline decides whether its pairs can travel packed.
pub(super) struct Shape {
    /// A mesh program is the first stage (which names its own topology), else a vertex program.
    pub mesh: bool,
    /// The pipeline draws triangles, each with its own three vertices.
    pub triangles: bool,
    pub solid: bool,
    pub samples: u32,
    /// The card gives pixel programs the barycentrics and each vertex's values itself.
    pub barycentrics: bool,
}

/// Whether a pipeline of this shape can interpolate in its pixel program as the host does.
pub(super) fn fits(shape: &Shape) -> bool {
    (shape.mesh || shape.triangles) && shape.solid && shape.samples <= 1 && shape.barycentrics
}

/// The paired form of `shader`, made or read from the shader cache on first use.
fn form(shader: &Shader, quad: bool) -> Option<Arc<HostShader>> {
    let key = (shader.hash.clone(), shader.stage, quad);
    let cell = {
        let mut forms = FORMS.lock().unwrap_or_else(|e| e.into_inner());
        Arc::clone(forms.get_or_insert_with(HashMap::new).entry(key).or_default())
    };
    cell.get_or_init(|| {
        if !emit::pairs_differ(&shader.container) {
            return None;
        }
        match crate::shader_cache::host_shader_paired(&shader.container, quad) {
            Ok(host) => {
                KEPT[2].fetch_add(1, Relaxed);
                KEPT[3].fetch_add(host.dxil.len() as u64, Relaxed);
                Some(Arc::new(host))
            }
            Err(error) => {
                tracing::debug!(%error, ?shader, quad, "packed pairs: does not translate, normal code kept");
                None
            }
        }
    })
    .clone()
}

/// Lets go of the paired forms of `shader`: how many, and the bytes of their code. That a program
/// has none stays known.
pub(super) fn shed(shader: &Shader) -> (u64, u64) {
    let mut forms = FORMS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(forms) = forms.as_mut() else { return (0, 0) };
    let (mut count, mut bytes) = (0, 0);
    for quad in [false, true] {
        if let Entry::Occupied(entry) = forms.entry((shader.hash.clone(), shader.stage, quad))
            && let Some(Some(host)) = entry.get().get()
        {
            count += 1;
            bytes += host.dxil.len() as u64;
            entry.remove();
        }
    }
    KEPT[2].fetch_sub(count, Relaxed);
    KEPT[3].fetch_sub(bytes, Relaxed);
    (count, bytes)
}

/// The code of both stages with their pairs packed, or `None` where the pipeline keeps its normal
/// code: `first` packs nothing, a stage's code is not its translation's, a binding would change,
/// or the two would not link. `quad`: the pixel stage runs its quad mask variant.
pub(super) fn code(
    first: (&Shader, &Translated),
    pixel: (&Shader, &Translated),
    pixel_code: &Arc<[u8]>,
    quad: bool,
) -> Option<[Arc<[u8]>; 2]> {
    for (shader, translated) in [first, pixel] {
        if translated.replaced || shader.container.is_empty() {
            return None;
        }
    }
    let vertex = form(first.0, false)?;
    // A pixel program whose signature stays the same links with its normal code, or not at all.
    let paired_pixel = form(pixel.0, quad);
    let pixel_dxil = paired_pixel.as_ref().map_or(&pixel_code[..], |p| &p.dxil);
    let same = same_bindings(&vertex, &first.1.host)
        && paired_pixel.as_ref().is_none_or(|p| same_bindings(p, &pixel.1.host));
    if !same || !emit::signatures_link(&vertex.dxil, pixel_dxil) {
        tracing::debug!(first = ?first.0, pixel = ?pixel.0, same, "packed pairs: the stages do not fit, normal code kept");
        return None;
    }
    let pixel = paired_pixel.map_or_else(|| Arc::clone(pixel_code), |p| Arc::from(&p.dxil[..]));
    Some([Arc::from(&vertex.dxil[..]), pixel])
}

/// Whether `paired` binds what the normal translation does (`normal`, its code held elsewhere).
fn same_bindings(paired: &HostShader, normal: &HostShader) -> bool {
    HostShader { dxil: normal.dxil.clone(), ..paired.clone() } == *normal
}

/// A pipeline was made with packed pairs.
pub(super) fn made() {
    MADE.fetch_add(1, Relaxed);
}

/// Says once the startup's pipelines are made how many pass their pairs packed.
pub(super) fn report() {
    let pipelines = MADE.load(Relaxed);
    if pipelines > 0 {
        tracing::info!(pipelines, "packed pairs: pipelines made with 16-bit attributes two a component");
    }
}

#[cfg(test)]
#[path = "../../../larp-shader/tests/half_pairs/containers.rs"]
mod containers;

#[cfg(test)]
mod tests {
    use super::*;

    /// The normal translation of a container, as a shader of the title's and its host code.
    fn stage(stage: &'static str, container: Vec<u8>, quad: bool) -> (Shader, Translated, Arc<[u8]>) {
        let mut host = if quad { emit::translate_quad_masked(&container) } else { emit::translate(&container) }.unwrap();
        let code: Arc<[u8]> = Arc::from(std::mem::take(&mut host.dxil));
        let shader = super::super::shed_tests::shader(stage, &container, None, None);
        (shader, super::super::shed_tests::bare(host), code)
    }

    #[test]
    fn both_stages_take_their_paired_code_or_neither_does() {
        let _fixture = super::super::shed_tests::DXIL_FIXTURES.lock().unwrap_or_else(|e| e.into_inner());
        let (vs, vs_normal, vs_code) = stage("vertex", containers::packing_vertex_container(), false);
        for quad in [false, true] {
            let (ps, ps_normal, ps_code) = stage("pixel", containers::packing_pixel_container(), quad);
            let [first, pixel] = code((&vs, &vs_normal), (&ps, &ps_normal), &ps_code, quad).expect("packed");
            assert_ne!(first, vs_code);
            assert_ne!(pixel, ps_code);
            assert!(emit::signatures_link(&first, &pixel));
            // A replaced stage, or one of the layer's own, keeps the normal code of both.
            let mut replaced = stage("pixel", containers::packing_pixel_container(), quad);
            replaced.1.replaced = true;
            assert!(code((&vs, &vs_normal), (&replaced.0, &replaced.1), &ps_code, quad).is_none());
            // So does a stage whose bindings would change.
            let mut other = stage("pixel", containers::packing_pixel_container(), quad);
            other.1.host.root_cbvs.push(200);
            assert!(code((&vs, &vs_normal), (&other.0, &other.1), &ps_code, quad).is_none());
        }
        // Let go and made again, the same.
        let (ps, ps_normal, ps_code) = stage("pixel", containers::packing_pixel_container(), false);
        let before = code((&vs, &vs_normal), (&ps, &ps_normal), &ps_code, false);
        let (count, bytes) = shed(&vs);
        assert!(count == 1 && bytes > 0);
        assert_eq!(shed(&vs), (0, 0));
        assert_eq!(code((&vs, &vs_normal), (&ps, &ps_normal), &ps_code, false), before);
        shed(&vs);
        shed(&ps);
    }

    #[test]
    fn only_solid_triangles_of_one_sample_fit() {
        let good = || Shape { mesh: false, triangles: true, solid: true, samples: 1, barycentrics: true };
        assert!(fits(&good()));
        assert!(fits(&Shape { mesh: true, triangles: false, ..good() }));
        assert!(!fits(&Shape { triangles: false, ..good() }));
        assert!(!fits(&Shape { solid: false, ..good() }));
        assert!(!fits(&Shape { samples: 4, ..good() }));
        assert!(!fits(&Shape { barycentrics: false, ..good() }));
    }
}
