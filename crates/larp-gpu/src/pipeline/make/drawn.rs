//! Keeping the pipelines earlier sessions drew when the PC is short of RAM.
//!
//! They are kept at startup while 2 GiB are free ([`super::PRELOAD_DRAWN_FLOOR_BYTES`]).
//! Below that each was made or passed over and let go, and never tried
//! again: the first draw with it then waits for it in the world.
//!
//! Only some make a draw wait ([`Pending::holds_draws`]): depth tested geometry
//! is made in the background and its draws left out meanwhile. Those that do are
//! made before the bulk of the list ([`Queue::hold_bulk`]), and below the usual
//! floor kept while 2 GiB of commit are free, up to [`BUDGET_BYTES`] by
//! [`estimate`]. RAM stops them only near its end: what is kept can be paged
//! out, and is then read back at its first draw. The others let go wait
//! for the usual floor. All are tried again, those that hold draws at once where
//! the title stands waiting for its pipelines ([`held`]), the rest in the world, a
//! few at a time.
//!
//! `LARP_DRAWN_RETRY=0` turns all of it off: every path asks [`enabled`]. What is
//! logged, and the list of those a draw stood for, stay the same for a comparison.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::{
    NOT_QUEUED, PRELOAD_CHECKS, PRELOAD_DRAWN_FLOOR_BYTES, PRELOAD_RECOVERY_MARGIN, Pending, PreloadNoDepthMode, QUEUE, QUEUED, Queue,
    TIER_DRAWN, WAITING, Work, avail_memory_headroom, bulk_building, preload_no_depth_mode,
};

/// The least free RAM those that hold draws are kept at, and the least commit.
/// In the worst session known the bulk of the list took free RAM from 3.1 GiB
/// to between 183 and 653 MiB for the two minutes before the world: a floor
/// of 1 GiB let none in. That session ran on at 183, so this stops a little above.
const LOW_RAM_FLOOR_BYTES: u64 = 256 << 20;
const LOW_COMMIT_FLOOR_BYTES: u64 = PRELOAD_DRAWN_FLOOR_BYTES;
/// What a batch must find over those floors, so that it is not let go again.
const LOW_MARGIN: u64 = 64 << 20;
/// What those kept below the usual floor may take, by [`estimate`].
const BUDGET_BYTES: u64 = 256 << 20;

const EVERY: Duration = Duration::from_millis(500);
/// How many go back at once: those that hold draws before the world is
/// drawn and in it, and the others.
const BATCH_LOADING: usize = 64;
const BATCH_WORLD: usize = 16;
const BATCH_OTHERS: usize = 8;
/// How often one that is let go again is tried in all.
const TRIES: u8 = 3;
/// How long to leave them after a look found no room.
const NO_ROOM: Duration = Duration::from_secs(5);
/// The longest [`held`] keeps the title.
const HELD: Duration = Duration::from_secs(10);

pub(super) fn enabled() -> bool {
    #[cfg(test)]
    if let Some(on) = tests::ON.get() {
        return on;
    }
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        !matches!(preload_no_depth_mode(), PreloadNoDepthMode::Off) && on(std::env::var("LARP_DRAWN_RETRY").ok().as_deref())
    })
}

fn on(asked: Option<&str>) -> bool {
    !asked.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
}

/// What a kept one takes, from its shaders' size: 112 KB at least, else 8 times
/// the size. Made up pipelines took 101 to 105 KB with a 4 KB shader, 105 to 112
/// with 14 KB and 419 with 55 KB on a GTX 1660 Super ([`super::cost`]). The
/// title's own were not measured.
fn estimate(shader_bytes: usize) -> u64 {
    (shader_bytes as u64 * 8).max(112 << 10)
}

fn estimate_of(p: &Pending) -> u64 {
    estimate(p.shaders.iter().map(|s| s.container.len()).sum())
}

static BUDGET_USED: AtomicU64 = AtomicU64::new(0);
static KEPT_LOW: AtomicU64 = AtomicU64::new(0);
static RETRIED: AtomicU64 = AtomicU64::new(0);
static RETRIED_KEPT: AtomicU64 = AtomicU64::new(0);

fn over_low_floors(headroom: Option<(u64, u64)>, margin: u64) -> bool {
    headroom.is_some_and(|(commit, ram)| commit >= LOW_COMMIT_FLOOR_BYTES + margin && ram >= LOW_RAM_FLOOR_BYTES + margin)
}

/// Keeps the bulk of the list waiting for those that hold draws.
pub(super) fn hold_for_the_first(lazy: bool) -> Option<super::BulkHeld> {
    (!lazy && enabled()).then(super::BulkHeld::begin)
}

/// Whether one that the usual floor refuses is kept all the same.
pub(super) fn protect(p: &Pending) -> bool {
    enabled()
        && p.holds_draws()
        // A draw that asked keeps it anyway.
        && p.asked.load(Ordering::Relaxed) == u64::MAX
        && admit(&BUDGET_USED, estimate_of(p), avail_memory_headroom())
        && {
            KEPT_LOW.fetch_add(1, Ordering::Relaxed);
            true
        }
}

fn admit(used: &AtomicU64, takes: u64, headroom: Option<(u64, u64)>) -> bool {
    over_low_floors(headroom, 0)
        && used
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| Some(n + takes).filter(|&n| n <= BUDGET_BYTES))
            .is_ok()
}

/// How many may go back to the workers, and what they may take in all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Room {
    most: usize,
    bytes: u64,
}

impl Room {
    const NONE: Self = Self { most: 0, bytes: 0 };
}

/// Those let go, each with how often it was tried again.
struct Released {
    /// Those that hold draws, and the others.
    waiting: [VecDeque<(Arc<Pending>, u8)>; 2],
    /// Handed back to the workers, and not yet seen to be kept or let go.
    out: Vec<Out>,
    next: Option<Instant>,
    /// How many of those handed out in the world are done.
    world_done: u64,
}

struct Out {
    p: Arc<Pending>,
    tried: u8,
    world: bool,
}

static RELEASED: Mutex<Released> = Mutex::new(Released::new());
/// Whether any wait, read before [`RELEASED`] is locked.
static ANY: AtomicBool = AtomicBool::new(false);

impl Released {
    const fn new() -> Self {
        Self { waiting: [const { VecDeque::new() }; 2], out: Vec::new(), next: None, world_done: 0 }
    }

    fn any(&self) -> bool {
        self.waiting.iter().any(|w| !w.is_empty())
    }

    /// A worker is done with `p`: one let go waits to be tried again,
    /// unless it was tried [`TRIES`] times. Whether it was tried again and kept.
    fn note(&mut self, p: &Arc<Pending>) -> bool {
        let out = self.out.iter().position(|out| Arc::ptr_eq(p, &out.p)).map(|i| self.out.swap_remove(i));
        let tried = out.as_ref().map_or(0, |out| out.tried);
        self.world_done += u64::from(out.as_ref().is_some_and(|out| out.world));
        if tried < TRIES && let_go(p) {
            self.waiting[usize::from(!p.holds_draws())].push_back((p.clone(), tried));
        }
        out.is_some() && matches!(p.made.get(), Some(Some(_)))
    }

    /// Up to `room` of a group, handed out. One the budget left has no place for
    /// stays, untried.
    fn take(&mut self, group: usize, room: Room, world: bool) -> Vec<Arc<Pending>> {
        let Room { most, mut bytes } = room;
        let mut batch = Vec::new();
        self.waiting[group].retain(|(p, tried)| {
            // One a draw has asked for since is no more ours.
            if !let_go(p) {
                return false;
            }
            let takes = estimate_of(p);
            if batch.len() == most || takes > bytes {
                return true;
            }
            bytes -= takes;
            batch.push(p.clone());
            self.out.push(Out { p: p.clone(), tried: *tried + 1, world });
            false
        });
        batch
    }

    /// Of those handed out in the world, how many are done and how many still
    /// queued or being made.
    fn in_world(&mut self) -> (u64, u64) {
        // A title thread that claims one does not come by [`made`].
        let before = self.out.len();
        self.out.retain(|out| !out.world || out.p.made.get().is_none());
        self.world_done += (before - self.out.len()) as u64;
        let still = self.out.iter().filter(|out| out.world && out.p.queue_state.load(Ordering::Relaxed) != NOT_QUEUED).count();
        (self.world_done, still as u64)
    }

    /// The next few to try, none before it is time. `room` says how many of each group.
    fn batch(&mut self, now: Instant, room: impl FnOnce() -> [Room; 2]) -> Vec<Arc<Pending>> {
        if !self.any() || self.next.is_some_and(|at| now < at) {
            return Vec::new();
        }
        for (group, room) in room().into_iter().enumerate() {
            let batch = self.take(group, room, true);
            if !batch.is_empty() {
                self.next = Some(now + EVERY);
                return batch;
            }
        }
        self.next = Some(now + NO_ROOM);
        Vec::new()
    }
}

/// Whether `p` was drawn in an earlier session and was let go with no draw asking.
fn let_go(p: &Pending) -> bool {
    p.preload_tier() == TIER_DRAWN
        && p.warmed.load(Ordering::Relaxed)
        && p.asked.load(Ordering::Relaxed) == u64::MAX
        && p.queue_state.load(Ordering::Relaxed) == NOT_QUEUED
        && p.made.get().is_none()
}

fn released<R>(f: impl FnOnce(&mut Released) -> R) -> R {
    let mut released = RELEASED.lock().unwrap_or_else(|e| e.into_inner());
    let result = f(&mut released);
    let any = released.any();
    let first = any && !ANY.swap(any, Ordering::Relaxed);
    if !any {
        ANY.store(false, Ordering::Relaxed);
    }
    drop(released);
    if first {
        // The worker that looks here may sleep with no end. Under the queue's
        // lock it either sees `ANY` or is asleep already.
        let _queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        Work::Any.signal().notify_all();
    }
    result
}

/// After a worker made or passed over `p`.
pub(super) fn made(p: &Arc<Pending>) {
    if p.preload_tier() == TIER_DRAWN && enabled() && released(|r| r.note(p)) {
        RETRIED_KEPT.fetch_add(1, Ordering::Relaxed);
    }
}

/// [`Released::in_world`], for the progress shown to the player.
pub(super) fn in_world() -> (u64, u64) {
    RELEASED.lock().unwrap_or_else(|e| e.into_inner()).in_world()
}

/// How long an idle worker sleeps before it looks here; `None`: until it is woken.
pub(super) fn look_again() -> Option<Duration> {
    (ANY.load(Ordering::Relaxed) && !bulk_building()).then_some(EVERY)
}

/// How many of each group there is room for in the world, none while the
/// title is made to stream less for want of the card's memory.
fn room(
    headroom: Option<(u64, u64)>, budget_left: u64, world: bool, card: Option<crate::cardmem::Figures>, thinned: u32,
) -> [Room; 2] {
    if thinned != 0 {
        return [Room::NONE; 2];
    }
    let usual = PRELOAD_DRAWN_FLOOR_BYTES + PRELOAD_RECOVERY_MARGIN;
    let usual = headroom.is_some_and(|(commit, ram)| commit.min(ram) >= usual);
    let most = if world { BATCH_WORLD } else { BATCH_LOADING };
    let holding = if usual {
        Room { most, bytes: u64::MAX }
    } else if over_low_floors(headroom, LOW_MARGIN) {
        Room { most, bytes: budget_left }
    } else {
        Room::NONE
    };
    let others = usual && card.is_some_and(|f| f.target().saturating_sub(f.used) >= f.reserve());
    [holding, if others { Room { most: BATCH_OTHERS, bytes: u64::MAX } } else { Room::NONE }]
}

fn budget_left() -> u64 {
    BUDGET_BYTES.saturating_sub(BUDGET_USED.load(Ordering::Relaxed))
}

/// Those an idle worker may put back now. Not under the queue's lock: it asks
/// the system for the memory left.
pub(super) fn due() -> Vec<Arc<Pending>> {
    if bulk_building() {
        return Vec::new();
    }
    let world = crate::world_drawn_for().is_some();
    let batch = released(|r| {
        r.batch(Instant::now(), || {
            room(avail_memory_headroom(), budget_left(), world, crate::cardmem::fresh_figures(), crate::cardmem::pressure_level())
        })
    });
    if !batch.is_empty() {
        // Their first look at the memory is a fresh one.
        PRELOAD_CHECKS.resample_drawn();
    }
    batch
}

/// Puts `batch` behind what draws wait for. A draw that asks for one meanwhile
/// moves it ahead as any queued one.
pub(super) fn put_back(queue: &mut Queue, batch: &[Arc<Pending>]) -> usize {
    let back = batch.iter().filter(|p| {
        let back = let_go(p) && {
            p.warmed.store(false, Ordering::Relaxed);
            queue.push(p, QUEUED) == Some(true)
        };
        if back {
            WAITING.fetch_add(1, Ordering::Relaxed);
        }
        back
    }).count();
    RETRIED.fetch_add(back as u64, Ordering::Relaxed);
    back
}

/// On the title's thread, where it stands until its pipelines are made and
/// every worker is free: all that hold draws once more, if there is room.
pub(super) fn held() {
    if !enabled() || !ANY.load(Ordering::Relaxed) {
        return;
    }
    let began = Instant::now();
    // Each once: those let go again go behind the rest, and end it.
    let mut left = released(|r| r.waiting[0].len());
    let mut tried = 0;
    PRELOAD_CHECKS.resample_drawn();
    while left != 0 && began.elapsed() < HELD {
        let mut room = room(avail_memory_headroom(), budget_left(), false, None, 0)[0];
        room.most = room.most.min(left);
        let batch = released(|r| r.take(0, room, false));
        if batch.is_empty() {
            break;
        }
        left -= batch.len();
        tried += {
            let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
            let tried = put_back(&mut queue, &batch);
            Work::Any.signal().notify_all();
            tried
        };
        while WAITING.load(Ordering::Relaxed) != 0 && began.elapsed() < HELD {
            std::thread::sleep(Duration::from_millis(2));
        }
        // The memory ran out meanwhile. The next turn could take the same ones.
        if batch.iter().any(|p| let_go(p)) {
            break;
        }
    }
    tracing::info!(
        tried, untried = left, ms = began.elapsed().as_millis() as u64,
        free_commit_ram_mb = ?avail_memory_headroom().map(|(c, r)| (c >> 20, r >> 20)),
        "pipelines: those let go that hold draws were tried again"
    );
}

/// What was kept so far, for the log.
pub(super) fn report(when: &str) {
    let left = budget_left();
    let (holding, over_budget, others) = released(|r| {
        let over = r.waiting[0].iter().filter(|(p, _)| estimate_of(p) > left).count();
        (r.waiting[0].len(), over, r.waiting[1].len())
    });
    tracing::info!(
        when,
        mode = if enabled() { "new" } else { "old (FIREBALL_DRAWN_RETRY=0)" },
        kept = super::KEPT_PRELOADED.load(Ordering::Relaxed),
        kept_low_ram = KEPT_LOW.load(Ordering::Relaxed),
        budget_used_mb = BUDGET_USED.load(Ordering::Relaxed) >> 20,
        budget_mb = BUDGET_BYTES >> 20,
        retried = RETRIED.load(Ordering::Relaxed),
        retried_kept = RETRIED_KEPT.load(Ordering::Relaxed),
        let_go_holding_draws = holding,
        of_those_over_budget = over_budget,
        let_go_others = others,
        free_commit_ram_mb = ?avail_memory_headroom().map(|(c, r)| (c >> 20, r >> 20)),
        "pipelines: drawn earlier, kept"
    );
}

/// [`report`] at the end of the title's wait with the whole set counted, and
/// once more when the world was drawn for a minute.
pub(super) fn report_phases() {
    let (mut drawn, mut holding, mut kept, mut takes) = (0u64, 0u64, 0u64, 0u64);
    if let Some(map) = super::SHARED.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        for p in map.values().filter(|p| p.preload_tier() == TIER_DRAWN) {
            drawn += 1;
            if p.holds_draws() {
                holding += 1;
                kept += u64::from(matches!(p.made.get(), Some(Some(_))));
                takes += estimate_of(p);
            }
        }
    }
    tracing::info!(
        mode = if enabled() { "new" } else { "old (FIREBALL_DRAWN_RETRY=0)" },
        drawn, holding_draws = holding, of_those_kept = kept, estimated_mb = takes >> 20, "pipelines: drawn earlier, the set");
    report("render phases");
    static WORLD: std::sync::Once = std::sync::Once::new();
    WORLD.call_once(|| {
        let _ = std::thread::Builder::new().name("fireball-drawn-report".into()).spawn(|| {
            while crate::world_drawn_for().is_none_or(|d| d < Duration::from_secs(60)) {
                std::thread::sleep(Duration::from_secs(5));
            }
            report("a minute in the world");
        });
    });
}

#[cfg(test)]
mod tests {
    use super::super::{GraphicsState, MAKING, REQUESTED};
    use super::*;

    thread_local! {
        /// What a test sets `LARP_DRAWN_RETRY` to.
        pub(super) static ON: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    }

    const GIB: u64 = 1 << 30;

    fn drawn(holds: bool) -> Arc<Pending> {
        // No graphics state: a pipeline of which nothing says that it holds a draw.
        let p = Arc::new(Pending::new(Vec::new(), holds.then(|| Arc::new(GraphicsState::default()))));
        p.mark_preload_drawn();
        assert_eq!(p.holds_draws(), holds);
        p
    }

    const fn up_to(most: usize) -> Room {
        Room { most, bytes: u64::MAX }
    }

    fn released(holds: bool) -> Arc<Pending> {
        let p = drawn(holds);
        p.warmed.store(true, Ordering::Relaxed);
        p
    }

    #[test]
    fn low_ram_keeps_them_to_its_own_floor_and_the_same_commit() {
        for (headroom, kept) in [
            (Some((8 * GIB, LOW_RAM_FLOOR_BYTES)), true),
            (Some((8 * GIB, LOW_RAM_FLOOR_BYTES - 1)), false),
            (Some((2 * GIB, 8 * GIB)), true),
            (Some((2 * GIB - 1, 8 * GIB)), false),
            (None, false),
        ] {
            assert_eq!(admit(&AtomicU64::new(0), estimate(0), headroom), kept, "{headroom:?}");
        }
    }

    #[test]
    fn low_ram_keeps_no_more_than_the_budget() {
        let used = AtomicU64::new(0);
        let kept = (0..10_000).filter(|_| admit(&used, estimate(20_000), Some((8 * GIB, 3 * GIB / 2)))).count() as u64;
        assert_eq!(kept, BUDGET_BYTES / 160_000);
        assert!(used.load(Ordering::Relaxed) <= BUDGET_BYTES);
        assert!(admit(&used, 1, Some((8 * GIB, GIB))));
    }

    #[test]
    fn the_estimate_is_no_less_than_what_was_measured() {
        for (shader, took_kb) in [(3699, 104.5), (14451, 111.7), (54770, 419.2)] {
            assert!(estimate(shader) as f64 >= took_kb * 1024.0, "{shader}");
        }
    }

    #[test]
    fn only_words_for_off_turn_it_off() {
        assert!(on(None) && on(Some("1")) && on(Some("")));
        assert!(!on(Some("0")) && !on(Some(" OFF ")));
    }

    #[test]
    fn one_let_go_is_tried_again_a_few_times_and_then_left() {
        let mut list = Released::new();
        let p = released(true);
        let mut now = Instant::now();
        assert!(!list.note(&p));
        for _ in 0..TRIES {
            assert_eq!(list.batch(now, || [up_to(1); 2]).len(), 1);
            assert!(!list.any());
            // It is let go once more.
            list.note(&p);
            now += EVERY;
        }
        assert!(!list.any() && list.out.is_empty());
        assert!(list.batch(now, || panic!("nothing to look for")).is_empty());
    }

    #[test]
    fn those_that_hold_draws_go_first_and_wait_where_there_is_no_room() {
        let mut list = Released::new();
        for holds in [false, true, false, true, true] {
            list.note(&released(holds));
        }
        let now = Instant::now();
        assert!(list.batch(now, || [Room::NONE; 2]).is_empty());
        assert!(list.batch(now + EVERY, || panic!("looked again too soon")).is_empty());
        let mut now = now + NO_ROOM;
        for (most, holds, count) in [([2, 8], true, 2), ([2, 8], true, 1), ([2, 8], false, 2)] {
            let batch = list.batch(now, || most.map(up_to));
            assert_eq!(batch.len(), count);
            assert!(batch.iter().all(|p| p.holds_draws() == holds));
            assert!(list.batch(now, || panic!("too soon")).is_empty());
            now += EVERY;
        }
        // Low RAM: the others wait.
        list.note(&released(false));
        assert!(list.batch(now, || [up_to(8), Room::NONE]).is_empty() && list.any());
    }

    #[test]
    fn one_the_budget_has_no_place_for_waits_without_a_try() {
        let mut list = Released::new();
        for _ in 0..3 {
            list.note(&released(true));
        }
        let room = Room { most: 8, bytes: 2 * estimate(0) };
        assert_eq!(list.take(0, room, true).len(), 2);
        assert!(list.take(0, Room { most: 8, bytes: estimate(0) - 1 }, true).is_empty());
        assert_eq!(list.waiting[0].iter().map(|w| w.1).collect::<Vec<_>>(), [0]);
        assert_eq!(list.take(0, up_to(8), true).len(), 1);
    }

    #[test]
    fn one_kept_or_asked_for_is_not_tried_again() {
        let mut list = Released::new();
        let [kept, asked, unseen] = [(); 3].map(|()| released(true));
        assert!(kept.made.set(None).is_ok());
        list.note(&kept);
        unseen.preload_tier.store(super::super::TIER_NO_DEPTH_SHADOW, Ordering::Relaxed);
        list.note(&unseen);
        assert!(!list.any());
        list.note(&asked);
        asked.asked.store(7, Ordering::Relaxed);
        assert!(list.batch(Instant::now(), || [up_to(8); 2]).is_empty());
    }

    #[test]
    fn one_put_back_goes_after_what_a_draw_waits_for() {
        let mut queue = Queue::new();
        let (back, wanted) = (released(true), Arc::new(Pending::new(Vec::new(), None)));
        assert_eq!(queue.push(&back, QUEUED), None, "let go, it is not queued by its creation");
        assert_eq!(put_back(&mut queue, &[back.clone(), back.clone()]), 1);
        assert_eq!(queue.push(&wanted, REQUESTED), Some(true));
        assert!(Arc::ptr_eq(&queue.pop(0).unwrap(), &wanted));
        assert!(Arc::ptr_eq(&queue.pop(0).unwrap(), &back));
        assert_eq!(back.queue_state.load(Ordering::Relaxed), MAKING);
        assert_eq!(put_back(&mut queue, &[back]), 0);
        WAITING.fetch_sub(1, Ordering::Relaxed);
    }

    #[test]
    fn at_startup_those_that_hold_draws_are_made_before_the_others() {
        let mut queue = Queue::new();
        let (other, holds) = (drawn(false), drawn(true));
        assert_eq!(queue.push(&other, QUEUED), Some(true));
        assert_eq!(queue.push(&holds, QUEUED), Some(true));
        assert!(queue.has_jobs());
        assert!(Arc::ptr_eq(&queue.pop(0).unwrap(), &holds));
        assert!(Arc::ptr_eq(&queue.pop(0).unwrap(), &other));
        assert!(!queue.has_jobs());
    }

    #[test]
    fn the_bulk_waits_for_them_and_not_for_ever() {
        let mut queue = Queue::new();
        let (bulk, holds, wanted) = (drawn(false), drawn(true), Arc::new(Pending::new(Vec::new(), None)));
        let now = Instant::now();
        queue.hold_bulk(now + Duration::from_secs(60));
        assert_eq!(queue.push(&bulk, QUEUED), Some(true));
        assert!(queue.pop(0).is_none());
        assert_eq!(queue.push(&holds, QUEUED), Some(true));
        assert_eq!(queue.push(&wanted, REQUESTED), Some(true));
        assert!(Arc::ptr_eq(&queue.pop(0).unwrap(), &wanted));
        assert!(Arc::ptr_eq(&queue.pop(0).unwrap(), &holds));
        assert!(queue.pop(0).is_none() && queue.has_jobs());
        // Its time is over, with no one to end it.
        queue.hold_bulk(now);
        assert!(Arc::ptr_eq(&queue.pop(0).unwrap(), &bulk));
    }

    #[test]
    fn turned_off_the_order_and_the_memory_rules_are_the_old_ones() {
        ON.set(Some(false));
        let mut queue = Queue::new();
        let holds = drawn(true);
        let compute = Arc::new(Pending::new(vec![super::super::tests::test_shader("compute", "0123456789abcdef")], None));
        assert!(compute.computes());
        for p in [&holds, &compute] {
            assert_eq!(queue.push(p, QUEUED), Some(true));
        }
        assert!(queue.preload_holding.is_empty() && queue.preload_drawn.len() == 1);
        assert!(Arc::ptr_eq(&queue.pop(0).unwrap(), &compute));
        assert!(Arc::ptr_eq(&queue.pop(0).unwrap(), &holds));
        assert!(hold_for_the_first(false).is_none());
        // Below 2 GiB it is let go, for good.
        assert!(!protect(&drawn(true)));
        let p = released(true);
        made(&p);
        assert!(!RELEASED.lock().unwrap_or_else(|e| e.into_inner()).waiting[0].iter().any(|(q, _)| Arc::ptr_eq(&p, q)));
        assert_eq!(queue.push(&p, QUEUED), None);
        ON.set(Some(true));
        let (mut queue, holds) = (Queue::new(), drawn(true));
        let compute = Arc::new(Pending::new(vec![super::super::tests::test_shader("compute", "0123456789abcdef")], None));
        for p in [&compute, &holds] {
            assert_eq!(queue.push(p, QUEUED), Some(true));
        }
        assert!(Arc::ptr_eq(&queue.pop(0).unwrap(), &holds));
        ON.set(None);
    }

    #[test]
    fn what_is_tried_again_in_the_world_shows_no_progress() {
        let mut list = Released::new();
        let set: Vec<_> = (0..BATCH_WORLD).map(|_| released(true)).collect();
        for p in &set {
            list.note(p);
        }
        assert_eq!(list.take(0, up_to(BATCH_WORLD), true).len(), BATCH_WORLD);
        assert_eq!(list.in_world(), (0, 0), "not queued yet");
        for p in &set {
            p.queue_state.store(QUEUED, Ordering::Relaxed);
        }
        let all = BATCH_WORLD as u64;
        assert_eq!(list.in_world(), (0, all));
        // The banner shows from 10 in a batch: with these counted it would.
        let shown = |waiting, of| super::super::pipeline_banner_visible("", false, false, false, waiting, of);
        assert!(shown(all, all) && !shown(all - list.in_world().1, all - list.in_world().1));
        // One kept by a worker, one claimed by a title thread, one let go again.
        for p in &set[..2] {
            assert!(p.made.set(None).is_ok());
        }
        list.note(&set[0]);
        set[2].queue_state.store(NOT_QUEUED, Ordering::Relaxed);
        list.note(&set[2]);
        assert_eq!(list.in_world(), (3, all - 3));
        // Those of the title's wait are progress as any other.
        assert_eq!(list.take(0, up_to(1), false).len(), 1);
        set[2].queue_state.store(QUEUED, Ordering::Relaxed);
        assert_eq!(list.in_world(), (3, all - 3));
    }

    /// The memory lasts for a part: those a draw stood for before are in it.
    #[test]
    fn with_large_shaders_those_with_stalls_get_the_budget() {
        let mut queue = Queue::new();
        for i in 0..SET {
            let p = drawn(true);
            p.queue_state.store(QUEUED, Ordering::Relaxed);
            // Every tenth, all over the list.
            p.asked.store(if i % 10 == 9 { 1 } else { u64::MAX }, Ordering::Relaxed);
            queue.push_holding(&p, i % 10 == 9);
        }
        let (used, takes) = (AtomicU64::new(0), estimate(40 << 10));
        let kept: Vec<_> = std::iter::from_fn(|| queue.pop(0))
            .filter(|_| admit(&used, takes, Some((13214 << 20, 653 << 20))))
            .collect();
        assert_eq!(kept.len() as u64, BUDGET_BYTES / takes);
        assert_eq!(kept.len(), 819);
        let stalled = |p: &&Arc<Pending>| p.asked.load(Ordering::Relaxed) == 1;
        assert_eq!(kept.iter().filter(stalled).count(), SET / 10);
        assert!(kept[..SET / 10].iter().all(|p| stalled(&p)));
    }

    /// Seconds from the start, MiB of free RAM and of free commit, as three
    /// sessions with stalls logged them.
    type Series = &'static [(u64, u64, u64)];
    #[rustfmt::skip]
    const SESSIONS: [(u64, Series); 3] = [
        (179, &[(24, 2911, 17509), (31, 2199, 16808), (39, 2377, 17176), (46, 2711, 17478), (54, 2706, 17472), (61, 2743, 17513), (69, 2749, 17518), (76, 2752, 17525), (83, 2752, 17526), (91, 2756, 17530), (98, 2757, 17529), (106, 2758, 17531), (113, 2748, 17521), (121, 2752, 17523), (128, 2754, 17525), (136, 3226, 18010), (143, 3237, 18015), (151, 3229, 18022), (158, 3229, 18020), (166, 2531, 17298), (174, 2264, 17038), (181, 1462, 16267), (199, 1055, 7489), (229, 649, 6906), (264, 596, 6715), (299, 1080, 6853), (307, 1075, 6888)]),
        (117, &[(23, 2315, 17239), (30, 2245, 17181), (38, 2126, 16955), (45, 2285, 17136), (53, 2397, 17328), (60, 2419, 17348), (68, 2427, 17402), (75, 2416, 17296), (83, 2436, 17331), (90, 2433, 17303), (98, 2429, 17249), (106, 1778, 16813), (113, 1666, 16695), (121, 1133, 15844), (128, 365, 13342), (159, 1063, 6996), (192, 1020, 7050), (225, 1296, 7386), (255, 1342, 7444), (282, 1256, 7523), (307, 1158, 7247)]),
        (165, &[(19, 653, 13214), (27, 484, 13138), (34, 201, 12444), (42, 183, 12291), (49, 261, 12294), (57, 352, 12205), (64, 406, 12378), (72, 377, 12363), (79, 478, 12248), (87, 368, 12083), (94, 370, 12124), (102, 430, 12252), (109, 390, 12190), (117, 360, 12151), (124, 273, 12024), (132, 230, 11971), (140, 607, 11351), (147, 582, 11347), (155, 488, 11287), (162, 548, 11395), (170, 326, 10082), (178, 1053, 8402), (206, 420, 2485), (225, 282, 2036), (258, 873, 2051), (283, 1687, 4484), (308, 1508, 4463), (315, 1105, 4370), (323, 1050, 4396), (330, 1061, 4419)]),
    ];

    /// The set's size is not known; this many of the least estimate fill
    /// most of the budget.
    const SET: usize = 2000;

    fn headroom(&(_, ram, commit): &(u64, u64, u64)) -> Option<(u64, u64)> {
        Some((commit << 20, ram << 20))
    }

    /// That the memory rules let a set of this size in, with the least estimate for
    /// each and no time taken. Not that the title's own set gets in: its size,
    /// its shaders' and the time a pipeline takes are not known (the log's "the
    /// set" says them). See the test above for larger ones.
    #[test]
    fn the_floors_let_a_small_set_in_before_the_logged_worlds() {
        for (hold_ended, series) in SESSIONS {
            let before: Vec<_> = series.iter().filter(|s| s.0 < hold_ended).collect();
            // At the first sample, where the list has just been read.
            let used = AtomicU64::new(0);
            assert!((0..SET).all(|_| admit(&used, estimate(0), headroom(before[0]))));
            assert!(!(0..SET).all(|_| admit(&used, estimate(0), headroom(before[0]))), "the budget ends");
            // Had all been let go, at the end of the title's wait.
            let last = headroom(before[before.len() - 1]);
            assert_eq!(room(last, BUDGET_BYTES, false, None, 0)[0].most, BATCH_LOADING);
            assert!((0..SET).all(|_| admit(&AtomicU64::new(0), estimate(0), last)));
        }
    }

    #[test]
    fn the_worst_logged_session_meets_the_floors_and_the_old_ones_never_let_in() {
        let (hold_ended, series) = SESSIONS[2];
        let refused: Vec<_> = series.iter().filter(|s| !over_low_floors(headroom(s), 0)).map(|s| s.0).collect();
        // For RAM, and at 225 s for commit.
        assert_eq!(refused, [34, 42, 132, 225]);
        for s in series.iter().filter(|s| s.0 < hold_ended) {
            assert!(s.1 < 1024 && !super::super::headroom_allows_preload(headroom(s), PRELOAD_DRAWN_FLOOR_BYTES));
        }
    }

    #[test]
    fn room_is_by_group_and_none_while_the_card_is_short() {
        let card = |used| Some(crate::cardmem::Figures { budget: 6 * GIB, system: 6 * GIB, used });
        let (free, full) = (card(3 * GIB), card(6 * GIB));
        let plenty = Some((8 * GIB, 8 * GIB));
        let (others, budget) = (up_to(BATCH_OTHERS), 5 << 20);
        assert_eq!(room(plenty, budget, false, free, 0), [up_to(BATCH_LOADING), others]);
        assert_eq!(room(plenty, 0, true, free, 0), [up_to(BATCH_WORLD), others]);
        assert_eq!(room(plenty, budget, true, full, 0), [up_to(BATCH_WORLD), Room::NONE]);
        assert_eq!(room(plenty, budget, true, free, 1), [Room::NONE; 2]);
        let low = Some((LOW_COMMIT_FLOOR_BYTES + LOW_MARGIN, LOW_RAM_FLOOR_BYTES + LOW_MARGIN));
        assert_eq!(room(low, budget, true, free, 0), [Room { most: BATCH_WORLD, bytes: budget }, Room::NONE]);
        for less in [low.map(|(c, r)| (c, r - 1)), low.map(|(c, r)| (c - 1, r)), None] {
            assert_eq!(room(less, budget, true, free, 0), [Room::NONE; 2]);
        }
    }
}
