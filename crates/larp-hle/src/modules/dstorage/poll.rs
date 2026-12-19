//! The title's status polls. It spins on `is_complete`: the 0.8.6 training
//! profile counted about 28 million calls a second (some 2500 per title
//! `Sleep`), a game thread burning a core to learn that a read is still
//! running. A thread that keeps finding an entry pending, fast, waits for
//! the next status write instead, at most [`WAIT_MS`] per call. Every
//! status write wakes all such waiters at once, so a completion is seen
//! as soon as it is written (the title may watch several entries, so the
//! wake is for any write, not one address). A thread that polls now and
//! then (a frame loop) never gets here and never waits.

use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Threading::{WaitOnAddress, WakeByAddressAll};

use super::E_PENDING;
use super::HRESULT;

/// Pending polls in a row before a thread counts as spinning...
const SPIN_POLLS: u32 = 256;
/// ...if they all came within this window.
const SPIN_WINDOW: Duration = Duration::from_millis(2);
/// Longest single wait. The title's own loop sleeps 1 ms between rounds.
const WAIT_MS: u32 = 1;
/// A waiting thread that stays away longer than this has stopped spinning.
const RETURN_GAP: Duration = Duration::from_millis(1);

/// Bumped on every status write; waiters wait for it to change.
static WRITTEN: AtomicU32 = AtomicU32::new(0);
/// Threads inside `WaitOnAddress`, so writes skip the wake when idle.
static WAITERS: AtomicU32 = AtomicU32::new(0);

struct Streak {
    pending: Cell<u32>,
    started: Cell<Option<Instant>>,
    /// End of this thread's last wait, while it counts as spinning.
    waiting: Cell<Option<Instant>>,
}

thread_local! {
    static STREAK: Streak = const {
        Streak { pending: Cell::new(0), started: Cell::new(None), waiting: Cell::new(None) }
    };
}

impl Streak {
    fn reset(&self) {
        if self.pending.get() != 0 || self.waiting.get().is_some() {
            self.pending.set(0);
            self.waiting.set(None);
        }
    }

    /// Whether this pending poll should wait.
    fn spinning(&self) -> bool {
        if let Some(end) = self.waiting.get() {
            if end.elapsed() <= RETURN_GAP {
                return true;
            }
            self.waiting.set(None);
        }
        let n = self.pending.get() + 1;
        if n == 1 {
            self.started.set(Some(Instant::now()));
        }
        if n < SPIN_POLLS {
            self.pending.set(n);
            return false;
        }
        self.pending.set(0);
        self.started.get().is_some_and(|at| at.elapsed() <= SPIN_WINDOW)
    }
}

/// The entry's value for `is_complete`, after a wait if this thread spins.
pub(super) fn poll(entry: &AtomicI32) -> HRESULT {
    let value = entry.load(Ordering::Acquire);
    STREAK.with(|streak| {
        if value != E_PENDING {
            streak.reset();
            return value;
        }
        if !streak.spinning() {
            return value;
        }
        WAITERS.fetch_add(1, Ordering::SeqCst);
        let seen = WRITTEN.load(Ordering::SeqCst);
        let mut value = entry.load(Ordering::SeqCst);
        if value == E_PENDING {
            // SAFETY: both point at live, aligned 4-byte values.
            unsafe {
                WaitOnAddress(
                    std::ptr::from_ref(&WRITTEN).cast::<c_void>(),
                    std::ptr::from_ref(&seen).cast::<c_void>(),
                    4,
                    WAIT_MS,
                );
            }
            value = entry.load(Ordering::Acquire);
        }
        WAITERS.fetch_sub(1, Ordering::SeqCst);
        if value == E_PENDING {
            streak.waiting.set(Some(Instant::now()));
        } else {
            streak.reset();
        }
        value
    })
}

/// Writes a status entry and wakes the threads waiting in [`poll`].
pub(super) fn write(entry: &AtomicI32, value: HRESULT) {
    entry.store(value, Ordering::SeqCst);
    WRITTEN.fetch_add(1, Ordering::SeqCst);
    if WAITERS.load(Ordering::SeqCst) != 0 {
        // SAFETY: a static's address.
        unsafe { WakeByAddressAll(std::ptr::from_ref(&WRITTEN).cast::<c_void>()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    /// Polls like the title until the entry is written: (calls, when seen).
    fn spin(entry: &AtomicI32) -> (u64, Instant) {
        let mut calls = 0u64;
        loop {
            calls += 1;
            if poll(entry) != E_PENDING {
                return (calls, Instant::now());
            }
        }
    }

    #[test]
    fn a_spinning_poller_waits_and_sees_the_write_at_once() {
        let entry = Arc::new(AtomicI32::new(E_PENDING));
        let poller = {
            let entry = entry.clone();
            std::thread::spawn(move || spin(&entry))
        };
        // 0.8.7's `is_complete` was a bare load: count what the same 200 ms
        // of polling cost then, on this thread.
        let bare = AtomicI32::new(E_PENDING);
        let until = Instant::now() + Duration::from_millis(200);
        let mut bare_calls = 0u64;
        while Instant::now() < until {
            for _ in 0..1000 {
                bare_calls += 1;
                std::hint::black_box(bare.load(Ordering::Acquire) != E_PENDING);
            }
        }
        let written = Instant::now();
        write(&entry, 0);
        let (calls, seen) = poller.join().unwrap();
        let latency = seen.saturating_duration_since(written);
        eprintln!(
            "spinning poller: 0.8.7 bare polls {bare_calls} in 200 ms; now {calls} calls, saw the write after {latency:?}"
        );
        // A bare spin makes millions of calls in 200 ms; waiting makes a few
        // hundred (one per ms, plus the first streak).
        assert!(calls < 20_000, "{calls} calls");
        // Woken by the write, not by the 1 ms timeout (generous for a busy box).
        assert!(latency < Duration::from_millis(5), "{latency:?}");
    }

    #[test]
    fn any_status_write_wakes_a_waiter_on_another_entry() {
        let watched = Arc::new(AtomicI32::new(E_PENDING));
        let stop = Arc::new(AtomicBool::new(false));
        let woke = Arc::new(AtomicU32::new(0));
        let poller = {
            let (watched, stop, woke) = (watched.clone(), stop.clone(), woke.clone());
            std::thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    poll(&watched);
                    woke.fetch_add(1, Ordering::Relaxed);
                }
            })
        };
        std::thread::sleep(Duration::from_millis(50));
        let other = AtomicI32::new(E_PENDING);
        let before = woke.load(Ordering::Relaxed);
        let mut extra = 0;
        for _ in 0..200 {
            write(&other, 0);
            std::thread::sleep(Duration::from_micros(50));
            extra += 1;
        }
        let after = woke.load(Ordering::Relaxed);
        stop.store(true, Ordering::Relaxed);
        write(&watched, 0);
        poller.join().unwrap();
        // Writes elsewhere return the waiter more often than its timeout would.
        assert!(after - before >= extra / 4, "{} returns for {extra} writes", after - before);
    }

    #[test]
    fn an_occasional_poller_never_waits() {
        let entry = AtomicI32::new(E_PENDING);
        for _ in 0..(SPIN_POLLS + 50) {
            assert_eq!(poll(&entry), E_PENDING);
            assert!(STREAK.with(|s| s.waiting.get().is_none()));
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(STREAK.with(|s| s.waiting.get().is_none()));
    }

    #[test]
    fn a_short_burst_below_the_threshold_never_waits() {
        let entry = AtomicI32::new(E_PENDING);
        let at = Instant::now();
        for _ in 0..(SPIN_POLLS - 1) {
            assert_eq!(poll(&entry), E_PENDING);
            assert!(STREAK.with(|s| s.waiting.get().is_none()));
        }
        assert!(at.elapsed() < Duration::from_millis(20), "{:?}", at.elapsed());
        write(&entry, 0);
        assert_eq!(poll(&entry), 0);
        assert_eq!(STREAK.with(|s| s.pending.get()), 0);
    }
}
