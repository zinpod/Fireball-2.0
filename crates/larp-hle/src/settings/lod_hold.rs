//! The object detail distance, held where the title drops it.
//!
//! The title divides the distances of its models by one number of its own (its world level of
//! detail scale). It puts 1 there as its levels of detail start, whatever its settings block
//! says, so the draw distance moved the grass and nothing else. Here ours is put back over it,
//! every frame, before the title divides by it.
//!
//! As larp-more-better v0.8.1 does, by way of Tequila (GPL-3.0-or-later).

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use super::{Opt, dyn_lod, scaled_default};

/// Where the title keeps its scale, in the image (`0` until `apps/larp` set it).
static AT: AtomicUsize = AtomicUsize::new(0);
/// The scale it is held at, as an `f32`'s bits (0: the title's own, left alone).
static WANT: AtomicU32 = AtomicU32::new(0);
/// The scale we last put there, and the title's own it stands for (`f32` bits; 0: none).
static PUT: AtomicU32 = AtomicU32::new(0);
static OWN: AtomicU32 = AtomicU32::new(0);

/// The title's scale is at `at`, a mapped `f32` of its image: [`frame`] may write it.
pub fn scale_at(at: usize) {
    AT.store(at, Ordering::Release);
}

/// The scale our settings ask for: `lod_scale` where it is written, else the title's by the
/// draw distance. `None`: the title's own, at 100% too.
fn wanted(opts: &[Opt], draw_scale: Option<f64>) -> Option<f64> {
    let draw_scale = draw_scale.filter(|&s| s != 1.0);
    let o = opts.iter().find(|o| o.def.key == "lod_scale")?;
    o.written().or_else(|| {
        let base = o.title.filter(|&t| t > 0.0)?;
        Some(scaled_default("lod_scale", base, Some(draw_scale?)))
    })
}

/// Takes what the settings ask for now.
pub(super) fn ask(opts: &[Opt], draw_scale: Option<f64>) {
    WANT.store(wanted(opts, draw_scale).map_or(0, |v| (v as f32).to_bits()), Ordering::Relaxed);
}

/// What stands in the title's scale: `now` there, ours `put` last, the title's own `own` it
/// stands for and `want` asked for (`f32` bits; 0: none). The scale to write, and the title's
/// own from here on: ours over the title's, and the title's own once nothing is asked any more.
fn step(want: u32, now: u32, put: u32, own: u32) -> (Option<u32>, u32) {
    let own = if now != 0 && now != put { now } else { own };
    if want != 0 {
        ((now != want).then_some(want), own)
    } else {
        ((put != 0 && now == put && own != 0 && own != now).then_some(own), own)
    }
}

/// One frame of the world: ours over what the title has put there.
pub(super) fn frame() {
    if dyn_lod::on() {
        return;
    }
    let want = WANT.load(Ordering::Relaxed);
    let put = PUT.load(Ordering::Relaxed);
    let at = AT.load(Ordering::Acquire);
    if (want == 0 && put == 0) || at == 0 {
        return;
    }
    let at = at as *mut u32;
    // SAFETY: the title's own aligned `f32` ([`scale_at`]), which it reads and
    // writes whole.
    let now = unsafe { at.read_volatile() };
    let (write, own) = step(want, now, put, OWN.load(Ordering::Relaxed));
    OWN.store(own, Ordering::Relaxed);
    if let Some(back) = write {
        // SAFETY: as above.
        unsafe { at.write_volatile(back) };
        static SAID: AtomicU32 = AtomicU32::new(0);
        if SAID.fetch_add(1, Ordering::Relaxed) < 8 {
            tracing::info!(
                scale = f32::from_bits(back),
                was = f32::from_bits(now),
                "settings: the object detail distance is put back over what stood there"
            );
        }
    }
    PUT.store(want, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::super::{draw_scale_value, file, options};
    use super::{step, wanted};
    use std::path::Path;

    #[test]
    fn the_object_distance_is_held_only_where_a_setting_asks_for_it() {
        let asked = |text: &str, title: Option<f64>| {
            let file = file::File::parse(&format!("[picture]\n{text}"));
            let mut opts = options(Path::new("settings.ini"), &file);
            opts.iter_mut().for_each(|o| o.env = None);
            opts.iter_mut().find(|o| o.def.key == "lod_scale").unwrap().title = title;
            wanted(&opts, draw_scale_value(&opts))
        };
        // Nothing asked: the title's own, whatever it is.
        assert_eq!(asked("", Some(1.0)), None);
        assert_eq!(asked("draw_scale = 100%\n", Some(1.0)), None);
        // By the draw distance from the title's own value, never without one.
        assert_eq!(asked("draw_scale = 150%\n", Some(1.0)), Some(1.5));
        assert_eq!(asked("draw_scale = 80%\n", Some(1.0)), Some(0.8));
        // Not under half of its own, but where the title's own is less, or it is written so.
        assert_eq!(asked("draw_scale = 40%\n", Some(1.0)), Some(0.5));
        assert_eq!(asked("draw_scale = 50%\n", Some(0.75)), Some(0.5));
        assert_eq!(asked("draw_scale = 40%\n", Some(0.4)), Some(0.4));
        assert_eq!(asked("draw_scale = 40%\nlod_scale = 0.25\n", Some(1.0)), Some(0.25));
        assert_eq!(asked("draw_scale = 150%\n", None), None);
        assert_eq!(asked("draw_scale = 150%\n", Some(0.0)), None);
        // Written by itself it goes first.
        assert_eq!(asked("draw_scale = 150%\nlod_scale = 2\n", Some(1.0)), Some(2.0));

        let [one, more, less] = [1.0f32, 1.5, 0.75].map(f32::to_bits);
        // Ours over the title's, again each time the title has put its own there.
        assert_eq!(step(more, one, 0, 0), (Some(more), one));
        assert_eq!(step(more, more, more, one), (None, one));
        assert_eq!(step(more, one, more, one), (Some(more), one));
        assert_eq!(step(more, 0, more, one), (Some(more), one));
        // Another of ours over ours: the title's own is still the one before.
        assert_eq!(step(less, more, more, one), (Some(less), one));
        // Nothing asked any more: the title's own again, once, and only over ours.
        assert_eq!(step(0, less, less, one), (Some(one), one));
        assert_eq!(step(0, more, less, one), (None, more));
        assert_eq!(step(0, one, 0, one), (None, one));
    }
}
