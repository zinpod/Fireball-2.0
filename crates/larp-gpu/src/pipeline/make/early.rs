//! Lets go of a shader's host code during the startup, once no queued pipeline
//! reads it any more.
//!
//! The startup reads the translations of thousands of shaders from the shader
//! cache, and their host code used to stay in memory until the whole queue was
//! made (`super::super::shed_dxil`): 270 to 520 MB in logs of a PC with 16 GB,
//! while pipelines worth keeping were refused for lack of memory.
//!
//! Each pipeline of the list of earlier runs that will read host code counts at
//! its shaders ([`queued`]) until it is made ([`made`]). A shader whose count
//! falls to zero is idle, and a worker sheds it after its job ([`shed_idle`])
//! under the rule of the shed at the end: only when the cache on disk has the
//! same bytes. A pipeline that comes later loads them from there again. Those the
//! warm manifest passes over read no host code and do not count.
//!
//! `LARP_SHED_EARLY=0` leaves it all to the end. `LARP_SHED_DXIL=0` turns
//! both off.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use super::{LISTING, Pending, Shader, TIER_NONE};

/// The most shaders one worker looks at between two jobs: each can be a file
/// read. When the list is all queued, thousands can be idle at once.
const PER_TURN: usize = 64;

/// Shaders without a reader left, not looked at yet.
pub(super) struct Idle(Mutex<Vec<Arc<Shader>>>);

static IDLE: Idle = Idle::new();
/// Translations shed here, and their bytes.
static SHED: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        super::super::shed_dxil_enabled()
            && super::super::shed_dxil_enabled_from(std::env::var("LARP_SHED_EARLY").ok().as_deref())
    })
}

/// Whether making `p`, about to be queued, will read its shaders' host code.
/// Asked before the queue's lock is taken: it can take the manifest's.
/// Only while the list of earlier runs is queued: without one, what else will
/// share a shader is not known, and its code stays until the queue is made.
pub(super) fn will_read(p: &Pending) -> bool {
    enabled()
        && LISTING.load(Ordering::Acquire)
        && (p.computes() || p.preload_tier() != TIER_NONE || !super::super::manifest::lists(p.key()))
}

/// `p` is new to the queue and no worker has it yet.
pub(super) fn queued(p: &Pending) {
    if !p.reads.swap(true, Ordering::Relaxed) {
        for shader in &p.shaders {
            shader.compile_started.readers.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// `p` was made, released or failed.
pub(super) fn made(p: &Pending) {
    IDLE.made(p);
}

/// Sheds up to [`PER_TURN`] idle shaders, on a worker between two jobs: it reads
/// the disk. What is left is for the next worker, or the shed at the end. Not
/// while the list of earlier runs is still being queued, whose later pipelines
/// can share them.
pub(super) fn shed_idle() {
    if LISTING.load(Ordering::Acquire) {
        return;
    }
    let (count, bytes) = IDLE.shed(Shader::shed_all_if_safe);
    SHED[0].fetch_add(count, Ordering::Relaxed);
    SHED[1].fetch_add(bytes, Ordering::Relaxed);
}

/// Translations shed here since the start, and their bytes.
pub(super) fn shed_so_far() -> (u64, u64) {
    (SHED[0].load(Ordering::Relaxed), SHED[1].load(Ordering::Relaxed))
}

impl Idle {
    pub(super) const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    pub(super) fn made(&self, p: &Pending) {
        if !p.reads.swap(false, Ordering::Relaxed) {
            return;
        }
        let mut idle = self.0.lock().unwrap_or_else(|e| e.into_inner());
        for shader in &p.shaders {
            if shader.compile_started.readers.fetch_sub(1, Ordering::Relaxed) == 1 {
                idle.push(shader.clone());
            }
        }
    }

    /// Takes up to [`PER_TURN`] and sheds each that still has no reader: how many
    /// translations, and their bytes.
    pub(super) fn shed(&self, shed: impl Fn(&Shader) -> (u64, u64)) -> (u64, u64) {
        // Taken out first: the disk is read without the lock.
        let idle = {
            let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
            let left = all.len().saturating_sub(PER_TURN);
            all.split_off(left)
        };
        idle.iter()
            .filter(|shader| shader.compile_started.readers.load(Ordering::Relaxed) == 0)
            .map(|shader| shed(shader))
            .fold((0, 0), |(count, bytes), (n, freed)| (count + n, bytes + freed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::test_shader;

    fn pipeline(shaders: &[&Arc<Shader>]) -> Pending {
        Pending::new(shaders.iter().map(|s| Arc::clone(s)).collect(), None)
    }

    fn shed_names(idle: &Idle) -> Vec<String> {
        let names = std::cell::RefCell::new(Vec::new());
        idle.shed(|s| {
            names.borrow_mut().push(s.hash.clone());
            (1, 1)
        });
        names.into_inner()
    }

    #[test]
    fn a_shared_shader_is_idle_only_after_its_last_queued_pipeline() {
        let (vertex, a, b) = (test_shader("vertex", "v"), test_shader("pixel", "a"), test_shader("pixel", "b"));
        let (first, second) = (pipeline(&[&vertex, &a]), pipeline(&[&vertex, &b]));
        let idle = Idle::new();
        queued(&first);
        queued(&second);
        idle.made(&first);
        assert_eq!(shed_names(&idle), ["a"]);
        idle.made(&second);
        assert_eq!(shed_names(&idle), ["v", "b"]);
        assert!(shed_names(&idle).is_empty(), "each is looked at once");
    }

    #[test]
    fn a_pipeline_counts_once_and_one_never_counted_changes_nothing() {
        let shader = test_shader("compute", "c");
        let (counted, not) = (pipeline(&[&shader]), pipeline(&[&shader]));
        let idle = Idle::new();
        queued(&counted);
        queued(&counted);
        idle.made(&not);
        assert_eq!(shader.compile_started.readers.load(Ordering::Relaxed), 1);
        assert!(shed_names(&idle).is_empty());
        idle.made(&counted);
        idle.made(&counted);
        assert_eq!(shader.compile_started.readers.load(Ordering::Relaxed), 0);
        assert_eq!(shed_names(&idle), ["c"]);
    }

    #[test]
    fn one_queued_again_before_the_shed_keeps_its_code() {
        let shader = test_shader("pixel", "p");
        let (first, second) = (pipeline(&[&shader]), pipeline(&[&shader]));
        let idle = Idle::new();
        queued(&first);
        idle.made(&first);
        queued(&second);
        assert!(shed_names(&idle).is_empty());
        idle.made(&second);
        assert_eq!(shed_names(&idle), ["p"]);
    }

    #[test]
    fn a_turn_takes_only_so_many_and_leaves_the_rest() {
        let shaders: Vec<_> = (0..PER_TURN + 3).map(|i| test_shader("pixel", &i.to_string())).collect();
        let p = pipeline(&shaders.iter().collect::<Vec<_>>());
        let idle = Idle::new();
        queued(&p);
        idle.made(&p);
        assert_eq!([(); 3].map(|()| shed_names(&idle).len()), [PER_TURN, 3, 0]);
    }

    #[test]
    fn a_make_that_panics_no_longer_counts() {
        let shader = test_shader("pixel", "panics");
        let p = pipeline(&[&shader]);
        queued(&p);
        p.make_with(|_| panic!("test"));
        assert_eq!(shader.compile_started.readers.load(Ordering::Relaxed), 0);
    }
}
