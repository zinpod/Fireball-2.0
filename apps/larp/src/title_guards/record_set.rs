//! The title's sets of records, kept within the 16 bits it holds their size in.
//!
//! A set (30h bytes: its memory at 8, then as u16 the count at 24h, the bytes in use at 26h and its room at 28h) grows in
//! title+0x4DA2E30. The new room is worked out in 32 bits and stored in 16 (title+0x4DA2EB0), so a set whose live records
//! pass 0FFE0h bytes gets room for 0E0h, and the next ones are written some 64 KB below its memory. Records of type 1Ah
//! (30h bytes each, added by title+0x4E4E010 alone) are never dropped by the title as repeats of others, so 1,365 of them
//! at once are enough.
//!
//! Before one is added to a set that has no room left within 16 bits, the oldest live records are ended with the title's
//! own function until half of it is free, and the set is compacted with the title's own function. Any other set is left
//! alone.
//!
//! From Suspect Classic (`recguard.rs`, eb76851, GPL-3.0). Changed for Fireball on 2026-12-28: only what the guard needs,
//! without its report mode and its counts. `LARP_RECSET_GUARD=0` leaves the title's code as it is.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};

use larp_loader::callhook::{self, Regs};

use super::code::{self, Site};

/// What adds a record of type 1Ah, from its entry on.
const ADD: Site = Site {
    at: 0x4E4_E010,
    bytes: &[
        0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x4D, 0x89, 0xCE, 0x4C, 0x89, 0xC3, 0x41, 0xB0, 0x1A, 0x41, 0xB1,
        0x20, 0x48, 0x89, 0xCE, 0xE8, 0x63, 0x4D, 0xF5, 0xFF,
    ],
};
/// Its first whole instructions, which the jump of the hook goes over.
const ENTRY: usize = 9;
/// What ends a record: `end(record)`.
const END: Site = Site {
    at: 0x4E4_E790,
    bytes: &[
        0x56, 0x48, 0x83, 0xEC, 0x20, 0x0F, 0xB7, 0x41, 0x0C, 0xA9, 0x00, 0x10, 0x00, 0x00, 0x75, 0x1A, 0x25, 0xFF, 0xEF, 0x00,
        0x00, 0xC7, 0x41, 0x08, 0x00, 0x00, 0x00, 0x00, 0xC6, 0x41, 0x0F, 0x00, 0x66, 0x89, 0x41, 0x0C,
    ],
};
const END_RELEASES: Site = Site { at: 0x4E4_E7BA, bytes: &[0x48, 0x89, 0xCE, 0xE8, 0xDE, 0x34, 0xF8, 0xFF] };
/// What moves the live records of a set together: `compact(set)`.
const COMPACT: Site = Site {
    at: 0x529_6600,
    bytes: &[0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x18],
};
/// `mov [r14+8], rbx; mov [r14+28h], di`: the room stored in 16 bits.
const ROOM_STORED: Site = Site { at: 0x4DA_2EAC, bytes: &[0x49, 0x89, 0x5E, 0x08, 0x66, 0x41, 0x89, 0x7E, 0x28] };
/// `cmp bl, 1Ah; je`: the type that is not looked for among the others.
const NOT_LOOKED_FOR: Site = Site { at: 0x4E4_E59E, bytes: &[0x80, 0xFB, 0x1A, 0x74, 0xB8] };
const SITES: [&Site; 6] = [&ADD, &END, &END_RELEASES, &COMPACT, &ROOM_STORED, &NOT_LOOKED_FOR];

/// The bytes of a record of type 1Ah.
const RECORD: u32 = 0x30;
/// Live bytes a set may have with one more record.
const MOST: u32 = 0xFF00;
/// Live bytes left in a set that had more.
const KEEP: u32 = 0x8000;

static BASE: AtomicUsize = AtomicUsize::new(0);
/// How many sets were full.
static FULL: AtomicU64 = AtomicU64::new(0);

/// The part of a set's 30h bytes that is read here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Set {
    memory: u64,
    count: u16,
    used: u16,
    room: u16,
}

/// # Safety
/// `at` is a set the title is adding to on this thread.
unsafe fn set(at: u64) -> Set {
    let word = |offset: u64| {
        // SAFETY: inside the set, by the contract.
        unsafe { ((at + offset) as *const u16).read_volatile() }
    };
    Set {
        // SAFETY: as above.
        memory: unsafe { ((at + 8) as *const u64).read_volatile() },
        count: word(0x24),
        used: word(0x26),
        room: word(0x28),
    }
}

/// The records of a set from the newest to the oldest: address, bytes and type (0: ended). They lie at the end of its
/// memory. None where they are not laid out so, and then nothing is done.
fn records(set: &Set, read: impl Fn(u64) -> [u8; 16]) -> Option<Vec<(u64, u8, u8)>> {
    if set.room == 0
        || set.used > set.room
        || set.memory < 1 << 16
        || set.memory >= 1 << 47
        || u32::from(set.count) * 0x10 > u32::from(set.used)
    {
        return None;
    }
    let end = set.memory + u64::from(set.room);
    let mut at = end - u64::from(set.used);
    let mut found = Vec::with_capacity(usize::from(set.count));
    for _ in 0..set.count {
        if at + 0x10 > end {
            return None;
        }
        let head = read(at);
        let (bytes, kind) = (head[0xE], head[0xF]);
        if bytes < 0x10 || kind > 0x24 || at + u64::from(bytes) > end {
            return None;
        }
        found.push((at, bytes, kind));
        at += u64::from(bytes);
    }
    (at == end).then_some(found)
}

fn live(records: &[(u64, u8, u8)]) -> u32 {
    records.iter().filter(|r| r.2 != 0).map(|r| u32::from(r.1)).sum()
}

/// The oldest live records, as many as leave at most `keep` live bytes.
fn oldest(records: &[(u64, u8, u8)], keep: u32) -> Vec<u64> {
    let mut left = live(records);
    let mut found = Vec::new();
    for &(at, bytes, _) in records.iter().rev().filter(|r| r.2 != 0) {
        if left <= keep {
            break;
        }
        found.push(at);
        left -= u32::from(bytes);
    }
    found
}

thread_local! {
    /// This thread is making room, and the title's functions called for it may add records.
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

/// Before the title adds a record of type 1Ah to the set in rcx.
///
/// # Safety
/// The hook at [`ADD`] calls it with the registers there.
unsafe extern "C" fn before_add(regs: *mut Regs) {
    // SAFETY: the registers the hook saved.
    let at = unsafe { (*regs).rcx };
    if at == 0 || at & 7 != 0 || at >= 1 << 47 || BUSY.try_with(Cell::get).unwrap_or(true) {
        return;
    }
    // SAFETY: the set the title adds to next, on this thread.
    let before = unsafe { set(at) };
    if u32::from(before.used) + RECORD <= MOST {
        return;
    }
    // SAFETY: `records` asks for addresses inside the set's memory only.
    let Some(found) = records(&before, |at| unsafe { (at as *const [u8; 16]).read_volatile() }) else { return };
    // With records that ended among them, the title's own compaction makes room.
    if live(&found) + RECORD <= MOST {
        return;
    }
    let ended = oldest(&found, KEEP);
    let base = BASE.load(Relaxed);
    BUSY.with(|busy| busy.set(true));
    // SAFETY: the title's own functions, compared at the start, with their one argument: live records of this set, then
    // the set, on the thread that adds to it.
    unsafe {
        let end = std::mem::transmute::<usize, unsafe extern "system" fn(u64)>(base + END.at);
        let compact = std::mem::transmute::<usize, unsafe extern "system" fn(u64)>(base + COMPACT.at);
        for &record in &ended {
            end(record);
        }
        compact(at);
    }
    BUSY.with(|busy| busy.set(false));
    let full = FULL.fetch_add(1, Relaxed) + 1;
    if code::to_say(full) {
        // SAFETY: as above.
        let after = unsafe { set(at) };
        tracing::warn!(
            "record sets: a set of {} records was as large as the title can count; its {} oldest were ended ({} bytes in use, \
             then {}; {full} times so far, said at 1, 2, 4, 8, ...)",
            before.count,
            ended.len(),
            before.used,
            after.used
        );
    }
}

/// # Safety
/// `base` is a mapped image that holds every site for good, and no title code runs yet.
unsafe fn place(base: usize) -> Result<(), String> {
    // SAFETY: by the contract.
    unsafe { code::compare(base, &SITES) }?;
    BASE.store(base, Relaxed);
    // SAFETY: a function's entry, compared above; whole instructions with nothing relative in them.
    unsafe { callhook::hook_entry(base + ADD.at, &ADD.bytes[..ENTRY], before_add) }.map_err(|e| e.to_string())
}

/// Puts the guard in the image at `base`, if it is the build it was written for. Call before the title runs.
pub fn install(blake3_hex: &str, base: usize) {
    code::guard(
        blake3_hex,
        "LARP_RECSET_GUARD",
        "record set",
        "a set of more than 1,364 records writes outside its memory",
        // SAFETY: the mapped image of the build, before any title thread runs.
        || unsafe { place(base) },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A set of `count` records of type 1Ah with room for `room` bytes, and its memory.
    fn full(count: usize, room: u16) -> (Vec<u8>, Set) {
        let used = count * RECORD as usize;
        let mut memory = vec![0u8; usize::from(room)];
        for n in 0..count {
            let at = usize::from(room) - used + n * RECORD as usize;
            memory[at + 0xE..at + 0x10].copy_from_slice(&[RECORD as u8, 0x1A]);
        }
        (memory, Set { memory: 0x10_0000, count: count as u16, used: used as u16, room })
    }

    fn walk(memory: &[u8], set: &Set) -> Option<Vec<(u64, u8, u8)>> {
        records(set, |at| memory[(at - set.memory) as usize..][..16].try_into().unwrap())
    }

    #[test]
    fn a_full_set_loses_its_oldest_records_down_to_half() {
        let (memory, set) = full(1364, 0xFFE0);
        let found = walk(&memory, &set).unwrap();
        assert_eq!((found.len(), live(&found)), (1364, 1364 * RECORD));
        let ended = oldest(&found, KEEP);
        assert_eq!(ended[0], found.last().unwrap().0, "the oldest first");
        let left = live(&found) - ended.len() as u32 * RECORD;
        assert!(left <= KEEP && left + RECORD > KEEP);
    }

    #[test]
    fn records_that_ended_are_not_ended_again() {
        let (mut memory, set) = full(1364, 0xFFE0);
        let last = memory.len() - 1 - RECORD as usize + 0x10;
        memory[last] = 0;
        let found = walk(&memory, &set).unwrap();
        assert_eq!(live(&found), 1363 * RECORD);
        assert_eq!(oldest(&found, KEEP)[0], found[1362].0);
    }

    #[test]
    fn a_set_laid_out_in_another_way_is_left_alone() {
        let (mut memory, set) = full(10, 0x200);
        assert!(walk(&memory, &set).is_some());
        assert!(walk(&memory, &Set { count: 11, ..set }).is_none());
        assert!(walk(&memory, &Set { room: 0, ..set }).is_none());
        let second = 0x200 - 9 * RECORD as usize;
        memory[second + 0xE] = 8;
        assert!(walk(&memory, &set).is_none());
    }

    #[cfg(windows)]
    mod run {
        use super::super::super::code::image::Image;
        use super::*;
        use std::sync::atomic::AtomicU32;

        static ENDED: AtomicU32 = AtomicU32::new(0);
        static COMPACTED: AtomicU32 = AtomicU32::new(0);

        /// In place of the title's two functions, whose bodies call others that the test does not have.
        extern "system" fn end(record: u64) {
            ENDED.fetch_add(1, Relaxed);
            // SAFETY: a record of the test's set.
            unsafe { ((record + 0xF) as *mut u8).write(0) };
        }

        extern "system" fn compact(_set: u64) {
            COMPACTED.fetch_add(1, Relaxed);
        }

        #[test]
        fn only_a_set_with_no_room_left_is_cut_before_the_record_is_added() {
            let image = Image::new(&SITES);
            // The rest of the title's function: undo its entry, and say that it ran.
            image.write(ADD.at + ENTRY, &[0x48, 0x83, 0xC4, 0x28, 0x5B, 0x5F, 0x5E, 0x41, 0x5E, 0xB8, 0x07, 0, 0, 0, 0xC3]);
            let add_bytes = image.read(ADD.at, ADD.bytes.len());
            image.write(ADD.at, ADD.bytes);
            // SAFETY: the code of the test's own image, which nothing runs now.
            unsafe { place(image.base) }.unwrap();
            image.write(ADD.at + ENTRY, &add_bytes[ENTRY..]);
            for (site, ours) in [(&END, end as *const () as usize), (&COMPACT, compact as *const () as usize)] {
                let mut jump = vec![0x48, 0xB8];
                jump.extend((ours as u64).to_le_bytes());
                jump.extend([0xFF, 0xE0]);
                image.write(site.at, &jump);
            }
            // SAFETY: the code just written, for this signature.
            let add = unsafe { std::mem::transmute::<usize, extern "system" fn(*const u64) -> u32>(image.base + ADD.at) };
            for (count, ended) in [(3usize, 0u32), (1359, 0), (1360, 678)] {
                let (memory, set) = full(count, 0xFFE0);
                let mut title = [0u64; 6];
                title[1] = memory.as_ptr() as u64;
                title[4] = u64::from(set.count) << 32 | u64::from(set.used) << 48;
                title[5] = u64::from(set.room);
                ENDED.store(0, Relaxed);
                COMPACTED.store(0, Relaxed);
                assert_eq!(add(title.as_ptr()), 7, "the title's function runs");
                assert_eq!((ENDED.load(Relaxed), COMPACTED.load(Relaxed)), (ended, u32::from(ended != 0)), "{count}");
            }
        }

        #[test]
        fn other_code_is_left_as_it_is() {
            Image::new(&SITES).refuses_other_code(&SITES, place);
        }
    }
}
