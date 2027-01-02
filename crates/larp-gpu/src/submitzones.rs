//! The submit path's zones in the profiler (builds that are its client,
//! `larp_tracy::ON`; nothing otherwise): the title's queue calls and
//! present, the frame event wait, the layer's places around a submission
//! ([`enter`]), the stages of a submission one after another inside it
//! ([`submission`], [`to`]), and the waits and host calls inside those
//! ([`within`], [`host`]).
//!
//! A place entered is a zone until its guard goes; a stage is a zone from
//! its [`to`] until the next one or the end of the place it is in. A place
//! entered inside a stage is a zone inside the stage's, its own stages end
//! with it, and the stage goes on after it: zones end in the order they
//! began.
//! A reader of the trace finds the frames by "the title's present".
//!
//! The stages of a submission are timed in every build ([`Clock`]): the
//! frame line and the hitch line say where preparing one went ([`take`]).

use std::cell::RefCell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use larp_tracy::Zone;

/// A place or stage that has a zone.
#[derive(Clone, Copy)]
pub(crate) enum Place {
    // `Host::submit`, stage by stage.
    /// Waiting for the submission lock.
    Lock,
    /// `plan_card_order`.
    Plan,
    /// `late_blocked` and the settle or wait it asks for.
    Blocked,
    /// The sweep, with the settle made for it.
    Sweep,
    /// `make_waiting`, `shadow::preparing`.
    Begin,
    /// The one write-watch asking, its rechecks and the settles they ask for.
    AskOnce,
    /// `run_deferred` of each list (with its planned fills' wait).
    Steps,
    /// `prelude` of each list.
    Preludes,
    /// `Batch::flush`.
    Flush,
    /// `ask_once_end`, `take_snapshots`, the settle for card results.
    Snapshots,
    PiecesSend,
    TextureSend,
    /// The small copies gathered and recorded.
    SmallSend,
    /// Their list closed, sent to the copy queue and its fence signalled.
    CopySend,
    /// The tile mappings of the reserved buffers and of the alias pool.
    Tiles,
    CardBefore,
    /// The host's `ExecuteCommandLists` of the lists, its `Signal`, the
    /// card clock's signal.
    Execute,
    /// After the send: the ranges the flight declares, until the return.
    After,
    /// A submission that is waited for: from its execute to the return.
    Sync,
    // Outside `Host::submit`.
    /// The title's `ExecuteCommandLists`, outside what is below.
    Queue,
    /// `execute_late` around its submission: joining the line of flights.
    Join,
    /// `execute_late` after the join: the settle or wait it asks for
    /// (fewer than 256 lists in the air; bottom-of-pipe writes).
    Most,
    /// `land`: landed flights' lists reset and kept.
    Land,
    /// `queue::release_held`, outside the submissions it makes.
    Release,
    /// The title's present, outside the above.
    Present,
    /// The title's queue `Signal`.
    Signal,
    /// The title's queue `Wait`.
    Wait,
    /// The frame event wait (`frame::wait`, sleeping to the tick).
    FrameWait,
}

/// A wait or host call inside a place ([`within`]).
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    /// Waiting for flights to land, or for the card.
    Landings,
    /// Waiting for the submission lock outside a submission.
    Lock,
    /// A host call of the layer's own: list resets and closes,
    /// `ExecuteCommandLists`, `UpdateTileMappings`, signals.
    Host,
}

thread_local! {
    /// The zone of the stage this thread is in.
    static STAGE: RefCell<Option<Zone>> = const { RefCell::new(None) };
}

fn of(place: Place) -> Zone {
    use larp_tracy::location as at;
    if !larp_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match place {
        Place::Lock => at!("submit: the submission lock"),
        Place::Plan => at!("submit: plan_card_order"),
        Place::Blocked => at!("submit: late_blocked"),
        Place::Sweep => at!("submit: sweep"),
        Place::Begin => at!("submit: make_waiting"),
        Place::AskOnce => at!("submit: the write-watch asking"),
        Place::Steps => at!("submit: steps (copies, refreshes, fills)"),
        Place::Preludes => at!("submit: preludes"),
        Place::Flush => at!("submit: flushes"),
        Place::Snapshots => at!("submit: snapshots"),
        Place::PiecesSend => at!("submit: pieces_send"),
        Place::TextureSend => at!("submit: texture_send"),
        Place::SmallSend => at!("submit: small_send"),
        Place::CopySend => at!("submit: the copies sent"),
        Place::Tiles => at!("submit: tile mappings"),
        Place::CardBefore => at!("submit: card_before"),
        Place::Execute => at!("submit: execute and signal"),
        Place::After => at!("submit: after the send"),
        Place::Sync => at!("submit: waited-for submission"),
        Place::Queue => at!("the title's ExecuteCommandLists"),
        Place::Join => at!("execute_late: join the line"),
        Place::Most => at!("execute_late: the wait under 256 lists"),
        Place::Land => at!("land: lists reset"),
        Place::Release => at!("release_held"),
        Place::Present => at!("the title's present"),
        Place::Signal => at!("the title's queue Signal"),
        Place::Wait => at!("the title's queue Wait"),
        Place::FrameWait => at!("frame event wait"),
    })
}

/// A place's zone and the stage it interrupts, until the guard goes.
#[must_use]
pub(crate) struct Opened {
    zone: Option<Zone>,
    outer: Option<Zone>,
    timed: Timed,
}

/// In `place` until the guard goes.
pub(crate) fn enter(place: Place) -> Opened {
    let timed = Clock::nest();
    if !larp_tracy::ON {
        return Opened { zone: None, outer: None, timed };
    }
    let zone = of(place);
    let outer = STAGE.with(|s| s.take());
    Opened { zone: Some(zone), outer, timed }
}

/// `Host::submit` until the guard goes: its first stage is the lock.
pub(crate) fn submission() -> Opened {
    let timed = Clock::start(Instant::now());
    if !larp_tracy::ON {
        return Opened { zone: None, outer: None, timed };
    }
    let zone = larp_tracy::zone!("submission");
    let outer = STAGE.with(|s| s.replace(Some(of(Place::Lock))));
    Opened { zone: Some(zone), outer, timed }
}

impl Drop for Opened {
    fn drop(&mut self) {
        Clock::leave(self.timed);
        if !larp_tracy::ON {
            return;
        }
        // Its last stage, then itself, then the stage it interrupted
        // goes on: zones end in the order they began.
        drop(STAGE.with(|s| s.take()));
        drop(self.zone.take());
        let outer = self.outer.take();
        STAGE.with(|s| *s.borrow_mut() = outer);
    }
}

/// The next stage of a submission (or the next part of a place).
pub(crate) fn to(place: Place) {
    Clock::to(place as usize);
    if !larp_tracy::ON {
        return;
    }
    drop(STAGE.with(|s| s.take()));
    let next = of(place);
    STAGE.with(|s| *s.borrow_mut() = Some(next));
}

/// A wait or host call, a zone until it goes.
pub(crate) fn within(kind: Kind) -> Zone {
    use larp_tracy::location as at;
    if !larp_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match kind {
        Kind::Landings => at!("wait: landings or the card"),
        Kind::Lock => at!("wait: the submission lock"),
        Kind::Host => at!("host call"),
    })
}

/// `f`, a host call of the layer's own ([`Kind::Host`]).
pub(crate) fn host<R>(f: impl FnOnce() -> R) -> R {
    let _host = within(Kind::Host);
    f()
}

/// The stages of a submission, [`Place::Lock`] to [`Place::Sync`], in their
/// order; the last is the waits for flights inside any of them.
const STAGES: usize = Place::Sync as usize + 2;
const WAITS: usize = STAGES - 1;
const NAMES: [&str; STAGES] = [
    "lock", "plan", "blocked", "sweep", "begin", "ask", "steps", "preludes", "flush", "snapshots", "pieces", "textures",
    "small", "copies sent", "tiles", "card", "execute", "after", "sync", "waits",
];

/// What an [`Opened`] did to its thread's clock.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Timed {
    /// It started the clock.
    Submission,
    /// It is a place inside a submission: its time stays the stage's.
    Nested,
    Not,
}

/// The time a submission on this thread spent in each stage so far.
struct Clock {
    stage: usize,
    since: Instant,
    /// Places open inside the submission.
    nested: u32,
    /// Microseconds waited for flights since `since`.
    waited: u64,
    us: [u64; STAGES],
}

thread_local! {
    static CLOCK: RefCell<Option<Clock>> = const { RefCell::new(None) };
}

impl Clock {
    fn start(now: Instant) -> Timed {
        CLOCK.with_borrow_mut(|c| match c {
            Some(c) => {
                c.nested += 1;
                Timed::Nested
            }
            None => {
                *c = Some(Clock { stage: Place::Lock as usize, since: now, nested: 0, waited: 0, us: [0; STAGES] });
                Timed::Submission
            }
        })
    }

    fn nest() -> Timed {
        CLOCK.with_borrow_mut(|c| match c {
            Some(c) => {
                c.nested += 1;
                Timed::Nested
            }
            None => Timed::Not,
        })
    }

    /// The stage so far, up to `now`.
    fn charge(&mut self, now: Instant) {
        let us = now.saturating_duration_since(self.since).as_micros() as u64;
        let waited = std::mem::take(&mut self.waited).min(us);
        self.us[self.stage] += us - waited;
        self.us[WAITS] += waited;
        self.since = now;
    }

    fn to(stage: usize) {
        CLOCK.with_borrow_mut(|c| {
            if let Some(c) = c
                && c.nested == 0
                && stage < WAITS
            {
                c.charge(Instant::now());
                c.stage = stage;
            }
        });
    }

    fn leave(timed: Timed) {
        match timed {
            Timed::Not => {}
            Timed::Nested => CLOCK.with_borrow_mut(|c| {
                if let Some(c) = c {
                    c.nested -= 1;
                }
            }),
            Timed::Submission => {
                if let Some(mut c) = CLOCK.take() {
                    c.charge(Instant::now());
                    SINCE.add(&c.us);
                }
            }
        }
    }
}

/// This thread waited `us` microseconds for flights, up to now: not the
/// stage's own time.
pub(crate) fn waited(us: u64) {
    CLOCK.with_borrow_mut(|c| {
        if let Some(c) = c {
            c.waited += us;
        }
    });
}

/// The submissions since the last [`take`].
struct Since {
    all: [AtomicU64; STAGES],
    /// The longest one's own time, and its stages.
    longest: Mutex<(u64, Stages)>,
}

static SINCE: Since = Since::new();

impl Since {
    const fn new() -> Self {
        Since { all: [const { AtomicU64::new(0) }; STAGES], longest: Mutex::new((0, Stages([0; STAGES]))) }
    }

    fn add(&self, us: &[u64; STAGES]) {
        for (all, &us) in self.all.iter().zip(us) {
            if us != 0 {
                all.fetch_add(us, Relaxed);
            }
        }
        let own = Stages(*us).own();
        let mut longest = self.longest.lock().unwrap_or_else(|e| e.into_inner());
        if own > longest.0 {
            *longest = (own, Stages(*us));
        }
    }

    fn take(&self) -> (Stages, Stages) {
        let all = Stages(self.all.each_ref().map(|a| a.swap(0, Relaxed)));
        let longest = std::mem::take(&mut *self.longest.lock().unwrap_or_else(|e| e.into_inner()));
        (all, longest.1)
    }
}

/// Microseconds in each stage.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Stages([u64; STAGES]);

impl Stages {
    /// Without the lock and the waits, which are other work's time.
    fn own(&self) -> u64 {
        self.0[Place::Lock as usize + 1..WAITS].iter().sum()
    }

    pub(crate) fn add(&mut self, other: &Stages) {
        for (a, b) in self.0.iter_mut().zip(other.0) {
            *a += b;
        }
    }

    /// Each stage's share of one of `frames`.
    pub(crate) fn per_frame(&self, frames: u64) -> Stages {
        Stages(self.0.map(|us| us / frames.max(1)))
    }
}

/// The stages that took 0.05 ms or more, in ms.
impl std::fmt::Display for Stages {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut any = false;
        for (name, &us) in NAMES.iter().zip(&self.0).filter(|(_, us)| **us >= 50) {
            write!(f, "{}{name} {:.1}", if any { ", " } else { "" }, us as f64 / 1e3)?;
            any = true;
        }
        if any { Ok(()) } else { f.write_str("none") }
    }
}

/// The stages of all submissions since the last call, and of the longest one.
pub(crate) fn take() -> (Stages, Stages) {
    SINCE.take()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_stage_is_charged_without_its_waits() {
        let t = Instant::now();
        let mut c = Clock { stage: Place::Steps as usize, since: t, nested: 0, waited: 300, us: [0; STAGES] };
        c.charge(t + Duration::from_micros(1000));
        assert_eq!((c.us[Place::Steps as usize], c.us[WAITS], c.waited), (700, 300, 0));
        // A wait longer than the stage by rounding is not charged below zero.
        c.waited = 50;
        c.charge(t + Duration::from_micros(1010));
        assert_eq!((c.us[Place::Steps as usize], c.us[WAITS]), (700, 310));
    }

    #[test]
    fn places_inside_a_submission_leave_its_stage() {
        assert!(Clock::nest() == Timed::Not, "no submission on this thread");
        let outer = Clock::start(Instant::now());
        assert!(outer == Timed::Submission);
        Clock::to(Place::Flush as usize);
        let stage = || CLOCK.with_borrow(|c| c.as_ref().map(|c| c.stage));
        let inner = Clock::nest();
        assert!(inner == Timed::Nested);
        Clock::to(Place::AskOnce as usize);
        assert_eq!(stage(), Some(Place::Flush as usize));
        Clock::leave(inner);
        Clock::to(Place::Execute as usize);
        assert_eq!(stage(), Some(Place::Execute as usize));
        // Not through `leave`: the counts are the whole process's.
        CLOCK.take();
        assert_eq!(stage(), None);
    }

    #[test]
    fn the_longest_submission_is_kept_by_its_own_time() {
        let since = Since::new();
        let of = |lock: u64, steps: u64, waits: u64| {
            let mut us = [0; STAGES];
            (us[Place::Lock as usize], us[Place::Steps as usize], us[WAITS]) = (lock, steps, waits);
            us
        };
        since.add(&of(0, 2_000, 0));
        since.add(&of(90_000, 100, 90_000));
        let (all, longest) = since.take();
        assert_eq!(all, Stages(of(90_000, 2_100, 90_000)));
        assert_eq!(longest, Stages(of(0, 2_000, 0)));
        assert_eq!(all.per_frame(2).to_string(), "lock 45.0, steps 1.1, waits 45.0");
        assert_eq!(since.take(), (Stages::default(), Stages::default()));
        assert_eq!(Stages::default().to_string(), "none");
    }
}
