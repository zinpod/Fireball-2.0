//! People appear with their clothes on, and keep their tattoos and dirt.
//!
//! A solid object whose pipeline is not made yet is left out of the picture until it is
//! ([`Pending::is_async_geometry`]). For a person that is a jacket or an arm. Their pipelines
//! are told by the name the title's compiler left in each program, and:
//!
//! - those drawn in earlier runs are made ahead of the rest at the start, and one a draw asks
//!   for goes ahead of what else is asked for ([`Queue::push`]);
//! - a draw stands a moment for one it asks for the first time ([`wait_briefly`]): enough to
//!   read one made before from disk, not enough to compile one. A frame is held [`MOST_A_FRAME`]
//!   at most, and frames no more than an eighth of any longer stretch. Nothing is made on the
//!   title's thread here, since a driver's compile cannot be stopped.
//!
//! `LARP_PEOPLE_FIRST=0` turns both off.
//!
//! A character's tattoos, badges and dirt are drawn once, as they load, and kept. Every program
//! that does so is known by its name too, and its draw waited for as long as that of the four known
//! by their hash ([`crate::draw::BAKE_PIXEL_SHADERS`]). `LARP_DECORATIONS_BY_NAME=0`: those four alone.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::super::Shader;
use super::{Pending, boost_pipeline_owner, until_made};

const PERSON: u8 = 1;
const DECORATES: u8 = 2;

/// Longest a frame is held for people, over all threads.
const MOST_A_FRAME: Duration = Duration::from_millis(30);
/// What frames in a row may be held for together, filled again by an eighth of the time that passes.
const BANK: Duration = Duration::from_millis(90);

fn switch(name: &str) -> bool {
    !std::env::var(name).is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
}

fn first() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| switch("LARP_PEOPLE_FIRST"))
}

fn by_name() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| switch("LARP_DECORATIONS_BY_NAME"))
}

/// What the names in a program's container say of it.
fn read(container: &[u8]) -> u8 {
    let mut found = 0;
    for (at, _) in container.iter().enumerate().filter(|(_, b)| **b == b'P') {
        let (before, name) = container.split_at(at);
        if name.starts_with(b"PS_BakeDecorations_") || name.starts_with(b"PS_DecorationBlend_") {
            found |= DECORATES;
        } else if before.last() == Some(&b'_') && name.starts_with(b"Ped") && name.get(3).is_some_and(u8::is_ascii_uppercase) {
            // (`MS_VS_PedTransform...`, `PS_PedTextured...`.)
            found |= PERSON;
        }
    }
    found
}

impl Shader {
    fn told_by_name(&self) -> u8 {
        *self.named.get_or_init(|| read(&self.container))
    }

    /// Whether it draws a character's decorations, by its name.
    pub(super) fn decorates(&self) -> bool {
        self.stage == "pixel" && by_name() && self.told_by_name() & DECORATES != 0
    }
}

impl Pending {
    /// Whether it draws a person's body, clothes or hair into the picture. (Not into a shadow map: a
    /// shadow a frame late is not seen.)
    pub(super) fn draws_person(&self) -> bool {
        first()
            && !self.computes()
            && self.graphics_state().is_some_and(|g| g.targets.NumRenderTargets != 0)
            && self.shaders.iter().any(|s| s.told_by_name() & PERSON != 0)
    }
}

/// When the frame's wait ends, and what is left for the next ones.
struct Held {
    frame: u64,
    until: Option<Instant>,
    bank: Duration,
    counted: Option<Instant>,
}

impl Held {
    const fn new() -> Held {
        Held { frame: u64::MAX, until: None, bank: BANK, counted: None }
    }

    /// How long a draw of `frame` may wait from `now` on. Threads that wait at once share the frame's end.
    fn left(&mut self, frame: u64, now: Instant) -> Duration {
        if let Some(at) = self.counted {
            self.bank = (self.bank + now.saturating_duration_since(at) / 8).min(BANK);
        }
        self.counted = Some(now);
        if self.until.is_none() || self.frame != frame {
            (self.frame, self.until) = (frame, Some(now + self.bank.min(MOST_A_FRAME)));
        }
        self.until.map_or(Duration::ZERO, |until| until.saturating_duration_since(now)).min(self.bank)
    }

    fn waited(&mut self, took: Duration) {
        self.bank = self.bank.saturating_sub(took);
    }
}

static HELD: Mutex<Held> = Mutex::new(Held::new());
/// Draws that waited and had their pipeline, and that went without.
static WAITS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Waits a moment for `p`, asked for and not made, if it draws a person and no draw asked for it before.
/// (A quad mask variant's draws use its base meanwhile.)
pub(super) fn wait_briefly(p: &Arc<Pending>, frame: u64) {
    if p.base.is_some() || p.asked.load(Ordering::Relaxed) != frame || p.made.get().is_some() || !p.draws_person() {
        return;
    }
    let started = Instant::now();
    let left = HELD.lock().unwrap_or_else(|e| e.into_inner()).left(frame, started);
    if !left.is_zero() {
        boost_pipeline_owner(p);
        until_made(p, left);
        let took = started.elapsed();
        HELD.lock().unwrap_or_else(|e| e.into_inner()).waited(took);
        crate::host::note_hitch_us(crate::host::HITCH_PSO_WAIT, took.as_micros() as u64);
    }
    let without = p.made.get().is_none();
    WAITS[usize::from(without)].fetch_add(1, Ordering::Relaxed);
    if without {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            tracing::info!(key = %p.key(), "people: a part of somebody appears late, its program is still being made (said once)");
        });
    }
}

/// Behind the frame line, where any waited since the last.
pub(crate) fn report() {
    let [with, without] = WAITS.each_ref().map(|n| n.swap(0, Ordering::Relaxed));
    if with + without != 0 {
        tracing::info!(ready_in_time = with, late = without, "people: programs asked for the first time since the last line");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> u8 {
        read(format!("DXBC..\0{name}_Wrapped\0..").as_bytes())
    }

    #[test]
    fn people_and_their_decorations_are_told_by_name() {
        for name in ["MS_VS_PedTransformPreSkinD_b1a27fc2", "PS_PedTexturedCutOutTint_Zero"] {
            assert_eq!(named(name), PERSON, "{name}");
        }
        for name in ["PS_BakeDecorations_0101_583f45fe", "PS_BakeDecorations_0656b4af", "PS_DecorationBlend_0011_ff00f5de"] {
            assert_eq!(named(name), DECORATES, "{name}");
        }
        for name in ["PS_DeferredTextured_c5fd36bb", "VS_SpeedTreePed", "PS_Bake", "MSNC_VS_BakeDecorations_b1e4d949", "P", ""] {
            assert_eq!(named(name), 0, "{name}");
        }
        assert_eq!(read(b"PS_BakeDecorations"), 0, "cut off");
    }

    #[test]
    fn a_frame_is_held_a_moment_and_frames_in_a_row_ever_less() {
        let mut held = Held::new();
        let t = Instant::now();
        let ms = Duration::from_millis;
        assert_eq!(held.left(1, t), MOST_A_FRAME);
        // Another thread, or a later draw of the frame: to the same end.
        assert_eq!(held.left(1, t + ms(10)), ms(20));
        assert_eq!(held.left(1, t + ms(40)), ms(0));
        // Each following frame waits all it may: the bank runs out, and fills by an eighth.
        let (mut now, mut waited) = (t + ms(40), ms(0));
        for frame in 2..102 {
            let left = held.left(frame, now);
            held.waited(left);
            waited += left;
            now += left + ms(20);
        }
        let stretch = now - t;
        assert!(waited <= BANK + stretch / 8, "{waited:?} of {stretch:?}");
        assert!(held.left(200, now + ms(2000)) == MOST_A_FRAME);
    }
}
