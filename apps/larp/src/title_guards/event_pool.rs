//! The title's two small pools that a 64-bit word keeps the free places of: 40 events that a thread waits on until its
//! batch of jobs is done, and 16 locks.
//!
//! Both allocators (title+0x55D43A0 and title+0xAD5DB0) take the lowest bit of the word that is set, and clear it with a
//! mask they rotate in 32 bits and widen with its sign. That goes wrong in three ways:
//!
//! - taking place 31 clears bits 32 to 63 too: events 32 to 39 are never given out again;
//! - taking a place from 32 on clears another bit and not its own: two batches wait on one event;
//! - with no place free the answer is place 64, past the end of the pool. What lies there is no event, so the wait for it
//!   fails at once, the batch is thrown away while its jobs still run, and one of them calls through a null pointer.
//!
//! Both functions are replaced whole by [`take`], which clears the bit it took, in 64 bits, and waits for a place when there
//! is none. The title gives a place back with a 64-bit `lock or` (title+0x5030CD0), which goes with it as it is.
//!
//! From PengVIn by PengVIn (`event_pool.rs`, 789ee140, GPL-3.0-or-later). Brought to this engine by Suspect on 2026-12-25,
//! with a switch, a wait that sleeps once it is long, and a line in the log at the first long wait. While a wait lasts, the
//! log says so again at 1 second, 2, 4 and so on, up to `MOST_SAID` lines for a pool: the wait has no end of its own, and
//! a game that stands still there should show it. `LARP_EVENT_POOL_GUARD=0` leaves the title's code as it is.

use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::AcqRel, Ordering::Acquire, Ordering::Relaxed};
use std::time::{Duration, Instant};

use super::code::{self as title_code, Site};

/// The allocator of the events, whole.
#[rustfmt::skip]
const TAKE_EVENT: Site = Site {
    at: 0x55D_43A0,
    bytes: &[
        0x48, 0x8B, 0x05, 0x59, 0x1B, 0xA1, 0x04, // mov rax, [title+9FE5F00h]
        0xF3, 0x48, 0x0F, 0xBC, 0xC8, // tzcnt rcx, rax
        0xBA, 0xFE, 0xFF, 0xFF, 0xFF, // mov edx, 0FFFFFFFEh
        0xD3, 0xC2, // rol edx, cl
        0x48, 0x63, 0xD2, // movsxd rdx, edx
        0x48, 0x21, 0xC2, // and rdx, rax
        0xF0, 0x48, 0x0F, 0xB1, 0x15, 0x3E, 0x1B, 0xA1, 0x04, // lock cmpxchg [title+9FE5F00h], rdx
        0x75, 0xE3, // jne to the tzcnt
        0x48, 0x8D, 0x05, 0xF5, 0x17, 0xA1, 0x04, // lea rax, [title+9FE5BC0h]
        0x48, 0x8D, 0x04, 0xC8, // lea rax, [rax+rcx*8]
        0xC3, // ret
    ],
};
/// The allocator of the locks, whole.
#[rustfmt::skip]
const TAKE_LOCK: Site = Site {
    at: 0xAD_5DB0,
    bytes: &[
        0x48, 0x8B, 0x05, 0x51, 0x01, 0x51, 0x09, // mov rax, [title+9FE5F08h]
        0xF3, 0x48, 0x0F, 0xBC, 0xC8, // tzcnt rcx, rax
        0xBA, 0xFE, 0xFF, 0xFF, 0xFF, // mov edx, 0FFFFFFFEh
        0xD3, 0xC2, // rol edx, cl
        0x48, 0x63, 0xD2, // movsxd rdx, edx
        0x48, 0x21, 0xC2, // and rdx, rax
        0xF0, 0x48, 0x0F, 0xB1, 0x15, 0x36, 0x01, 0x51, 0x09, // lock cmpxchg [title+9FE5F08h], rdx
        0x75, 0xE3, // jne to the tzcnt
        0xC1, 0xE1, 0x05, // shl ecx, 5
        0x48, 0x8D, 0x05, 0xE2, 0xFD, 0x50, 0x09, // lea rax, [title+9FE5BC0h]
        0x48, 0x8D, 0x84, 0x01, 0x40, 0x01, 0x00, 0x00, // lea rax, [rcx+rax+140h]
        0xC3, // ret
    ],
};
/// The first instruction of each, which the jump to ours goes over.
const FIRST: usize = 7;

/// One pool: its name in the log, the word of its free places and its first place (offsets in the image), a place's
/// bytes, and how many there are.
struct Pool {
    name: &'static str,
    free: usize,
    first: usize,
    bytes: usize,
    places: u32,
}

const EVENTS: Pool = Pool { name: "events", free: 0x9FE_5F00, first: 0x9FE_5BC0, bytes: 8, places: 40 };
const LOCKS: Pool = Pool { name: "locks", free: 0x9FE_5F08, first: 0x9FE_5D00, bytes: 0x20, places: 16 };
// The places of the two and their words lie one behind the other: neither count can be larger.
const _: () = assert!(EVENTS.first + EVENTS.bytes * EVENTS.places as usize == LOCKS.first);
const _: () = assert!(LOCKS.first + LOCKS.bytes * LOCKS.places as usize == EVENTS.free);

/// The image's base, set before the replacements go in.
static BASE: AtomicUsize = AtomicUsize::new(0);
/// How many lines the log has of waits for each pool (`due`).
static EVENTS_SAID: AtomicU32 = AtomicU32::new(0);
static LOCKS_SAID: AtomicU32 = AtomicU32::new(0);
/// The most lines about waits for one pool: the first long wait, then 1 second to 2048 (34 minutes).
const MOST_SAID: u32 = 13;

/// Takes the lowest of the `places` that `free` has a bit set for, and clears that bit alone. While there is none it calls
/// `wait` with the number of calls before, and looks again.
fn take(free: &AtomicU64, places: u32, mut wait: impl FnMut(u32)) -> usize {
    let ours = (1u64 << places) - 1;
    let mut waits = 0u32;
    let mut now = free.load(Acquire);
    loop {
        if now & ours == 0 {
            wait(waits);
            waits = waits.saturating_add(1);
            now = free.load(Acquire);
            continue;
        }
        let place = (now & ours).trailing_zeros();
        match free.compare_exchange_weak(now, now & !(1u64 << place), AcqRel, Acquire) {
            Ok(_) => return place as usize,
            Err(other) => now = other,
        }
    }
}

/// Whether a wait that has lasted `waited` is to be said now: at the first, and then each time one is twice as long as
/// what was said of the pool before. `said` counts the lines, over all threads that wait for the pool.
fn due(waited: Duration, said: &AtomicU32) -> bool {
    let line = match waited.as_secs() {
        0 => 1,
        secs => (secs.ilog2() + 2).min(MOST_SAID),
    };
    said.load(Relaxed) < line && said.fetch_max(line, Relaxed) < line
}

/// One thread's wait for a place of a pool.
struct Waiting {
    pool: &'static str,
    said: &'static AtomicU32,
    /// When it began to sleep.
    since: Option<Instant>,
    /// Whether this one was said to last a second or more.
    long: bool,
}

impl Waiting {
    /// One step after `waits` others: short at first, then it lets other threads run, those of a lower priority too.
    fn step(&mut self, waits: u32) {
        match waits {
            0..64 => std::hint::spin_loop(),
            64..1024 => std::thread::yield_now(),
            _ => {
                let waited = self.since.get_or_insert_with(Instant::now).elapsed();
                if due(waited, self.said) {
                    self.long = waited.as_secs() > 0;
                    if self.long {
                        tracing::warn!("event pool: a thread has waited {} s for a place, every one of the title's {} is in use; if the game stands still, this is where", waited.as_secs(), self.pool);
                    } else {
                        tracing::warn!("event pool: every one of the title's {} was in use, a thread waits for a place (said again only if a wait gets long)", self.pool);
                    }
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    /// It has its place: said if the wait was said to be long, so that the log tells a hitch from a game that stands still.
    fn done(self) {
        if let (true, Some(since)) = (self.long, self.since) {
            tracing::warn!("event pool: the wait for one of the title's {} ended after {} s", self.pool, since.elapsed().as_secs());
        }
    }
}

impl Pool {
    /// The address of the place taken. `said`: the pool's lines in the log.
    fn take(&self, said: &'static AtomicU32) -> usize {
        let base = BASE.load(Relaxed);
        // SAFETY: the pool's word in the mapped image, aligned; the title changes it with locked instructions only.
        let free = unsafe { AtomicU64::from_ptr((base + self.free) as *mut u64) };
        let mut waiting = Waiting { pool: self.name, said, since: None, long: false };
        let place = take(free, self.places, |waits| waiting.step(waits));
        waiting.done();
        base + self.first + place * self.bytes
    }
}

/// In place of the events' allocator.
extern "system" fn take_event() -> usize {
    EVENTS.take(&EVENTS_SAID)
}

/// In place of the locks' allocator.
extern "system" fn take_lock() -> usize {
    LOCKS.take(&LOCKS_SAID)
}

/// Compares both allocators whole, and then replaces them.
///
/// # Safety
/// `base` is a mapped image that holds both allocators and pools for good, and no title code runs yet.
unsafe fn place(base: usize) -> Result<(), String> {
    // SAFETY: by the contract.
    unsafe { title_code::compare(base, &[&TAKE_EVENT, &TAKE_LOCK]) }?;
    BASE.store(base, Relaxed);
    for (site, ours) in [(&TAKE_EVENT, take_event as *const () as usize), (&TAKE_LOCK, take_lock as *const () as usize)] {
        // SAFETY: a function compared whole, longer than the jump; ours takes and returns the same, and nothing runs it yet.
        // Each replacement works without the other.
        unsafe { larp_loader::replace(base + site.at, &site.bytes[..FIRST], ours) }
            .map_err(|e| format!("title+{:#x}: {e}", site.at))?;
    }
    Ok(())
}

/// Replaces both allocators in the image at `base`, if it is the build they were read in. Call once, before the title runs.
pub fn install(blake3_hex: &str, base: usize) {
    title_code::guard(
        blake3_hex,
        "LARP_EVENT_POOL_GUARD",
        "event pool",
        "many batches of jobs at once can end the game",
        // SAFETY: the mapped image of the build, before any title thread runs.
        || unsafe { place(base) },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::sync::mpsc;

    fn take(free: &AtomicU64, places: u32) -> usize {
        static SAID: AtomicU32 = AtomicU32::new(0);
        let mut waiting = Waiting { pool: "places of a test", said: &SAID, since: None, long: false };
        super::take(free, places, |waits| waiting.step(waits))
    }

    #[test]
    fn a_long_wait_is_said_at_growing_intervals_and_not_without_end() {
        let said = AtomicU32::new(0);
        let lines = |said: &AtomicU32, to: u64| -> Vec<u64> {
            (0..to).filter(|&s| due(Duration::from_secs(s), said)).collect()
        };
        assert!(due(Duration::from_millis(2), &said) && !due(Duration::from_millis(900), &said));
        assert_eq!(lines(&said, 20), [1, 2, 4, 8, 16]);
        // Another thread's wait: only what is longer than any before.
        assert_eq!(lines(&said, 100), [32, 64]);
        assert_eq!(lines(&said, 100_000), [128, 256, 512, 1024, 2048]);
        assert_eq!(said.load(SeqCst), MOST_SAID);
        // One that is first looked at late has one line, and a full count stays full.
        let said = AtomicU32::new(0);
        assert!(due(Duration::from_secs(1_000_000), &said) && !due(Duration::MAX, &said));
    }

    fn full(pool: &Pool) -> u64 {
        (1 << pool.places) - 1
    }

    #[test]
    fn every_place_is_taken_and_only_its_bit_goes() {
        for pool in [&EVENTS, &LOCKS] {
            // Bits past the pool, as the title's own allocator left them, are neither taken nor changed.
            for past in [0, !full(pool)] {
                for place in 0..pool.places {
                    let bit = 1u64 << place;
                    let above = full(pool) & !(bit - 1);
                    for (before, after) in [(bit, 0), (above, above & !bit)] {
                        let free = AtomicU64::new(before | past);
                        assert_eq!(take(&free, pool.places), place as usize);
                        assert_eq!(free.load(SeqCst), after | past, "place {place} of {}", pool.places);
                    }
                }
            }
        }
    }

    #[test]
    fn a_full_pool_gives_each_place_once() {
        for pool in [&EVENTS, &LOCKS] {
            let free = AtomicU64::new(full(pool));
            let taken: Vec<usize> = (0..pool.places).map(|_| take(&free, pool.places)).collect();
            assert_eq!(taken, (0..pool.places as usize).collect::<Vec<_>>());
            assert_eq!(free.load(SeqCst), 0);
        }
    }

    #[test]
    fn with_no_place_free_it_waits_for_one() {
        for (pool, given) in [(&EVENTS, 35), (&EVENTS, 0), (&LOCKS, 15)] {
            // A bit past the pool is no place.
            let past = 1u64 << pool.places;
            let free = AtomicU64::new(past);
            let (said, answer) = mpsc::channel();
            std::thread::scope(|s| {
                s.spawn(|| said.send(take(&free, pool.places)).unwrap());
                assert!(answer.recv_timeout(Duration::from_millis(50)).is_err(), "a place where there is none");
                free.fetch_or(1 << given, SeqCst);
                assert_eq!(answer.recv(), Ok(given));
            });
            assert_eq!(free.load(SeqCst), past);
        }
    }

    /// Threads that take places with `take`, hold them for a moment and give them back as the title does. `free` is the
    /// pool's word.
    fn crowd(pool: &Pool, free: &AtomicU64, take: impl Fn() -> usize + Sync) {
        const THREADS: usize = 12;
        let held: Vec<AtomicBool> = (0..pool.places).map(|_| AtomicBool::new(false)).collect();
        std::thread::scope(|s| {
            for _ in 0..THREADS {
                s.spawn(|| {
                    // Up to four places at once. Another one is asked for only while there are more than threads, so
                    // that those which hold some never wait for each other.
                    for round in 0..2_000 {
                        let mut mine = vec![take()];
                        for _ in 0..round % 4 {
                            if (free.load(SeqCst) & full(pool)).count_ones() as usize > THREADS {
                                mine.push(take());
                            }
                        }
                        for &place in &mine {
                            assert!(!held[place].swap(true, SeqCst), "place {place} given twice");
                        }
                        for place in mine {
                            held[place].store(false, SeqCst);
                            free.fetch_or(1 << place, SeqCst);
                        }
                    }
                });
            }
        });
        assert_eq!(free.load(SeqCst), full(pool), "a place lost");
    }

    #[test]
    fn threads_never_share_a_place_and_lose_none() {
        for pool in [&EVENTS, &LOCKS] {
            let free = AtomicU64::new(full(pool));
            crowd(pool, &free, || take(&free, pool.places));
        }
        // Fewer places than threads: some always wait.
        let few = Pool { places: 3, ..LOCKS };
        let free = AtomicU64::new(full(&few));
        crowd(&few, &free, || take(&free, few.places));
    }

    #[cfg(windows)]
    mod run {
        use super::*;
        use super::super::super::code::image::Image;

        type Take = extern "system" fn() -> usize;

        /// The title's functions called where the title calls them, before and after. The only test that sets `BASE`.
        #[test]
        fn the_title_gets_every_place_of_both_pools() {
            let image = Image::new(&[&TAKE_EVENT, &TAKE_LOCK]);
            image.write(EVENTS.first, &[0; 0x350]);
            for (site, pool) in [(&TAKE_EVENT, &EVENTS), (&TAKE_LOCK, &LOCKS)] {
                // SAFETY: the function, with its signature; and the pool's word, made above.
                let (take, free) = unsafe {
                    (
                        std::mem::transmute::<usize, Take>(image.base + site.at),
                        AtomicU64::from_ptr((image.base + pool.free) as *mut u64),
                    )
                };
                let address = |place: usize| image.base + pool.first + place * pool.bytes;

                // As the title has it: right below place 31, and the two faults of the 40 events.
                free.store(full(pool), SeqCst);
                assert_eq!((take(), take()), (address(0), address(1)));
                assert_eq!(free.load(SeqCst), full(pool) & !3);
                if pool.places == 40 {
                    free.store(0xFF_8000_0000, SeqCst);
                    assert_eq!((take(), free.load(SeqCst)), (address(31), 0), "places 32 to 39 are lost");
                    free.store(0xFF_0000_0000, SeqCst);
                    assert_eq!((take(), take()), (address(32), address(32)), "one event for two");
                }
            }

            // SAFETY: the code of the test's own image, which nothing runs now.
            unsafe { place(image.base) }.unwrap();
            for (site, pool) in [(&TAKE_EVENT, &EVENTS), (&TAKE_LOCK, &LOCKS)] {
                // SAFETY: as above.
                let (take, free) = unsafe {
                    (
                        std::mem::transmute::<usize, Take>(image.base + site.at),
                        AtomicU64::from_ptr((image.base + pool.free) as *mut u64),
                    )
                };
                free.store(full(pool), SeqCst);
                for n in 0..pool.places as usize {
                    assert_eq!(take(), image.base + pool.first + n * pool.bytes);
                }
                assert_eq!(free.load(SeqCst), 0);
                free.store(full(pool), SeqCst);
                crowd(pool, free, || {
                    let at = take() - (image.base + pool.first);
                    assert_eq!(at % pool.bytes, 0);
                    at / pool.bytes
                });
            }
            // SAFETY: as above.
            assert!(unsafe { place(image.base) }.is_err(), "not twice");
        }

        #[test]
        fn other_code_is_left_as_it_is() {
            let sites = [&TAKE_EVENT, &TAKE_LOCK];
            Image::new(&sites).refuses_other_code(&sites, place);
        }
    }
}
