//! Guards for crashes in the title's own code, for the one build they were written for. Each compares the title's
//! bytes before it changes any, does nothing on another build, has a switch of its own that leaves the title's code as
//! it is, and says in the log what it answered. All are on by default but the one for calls on a missing object
//! (`LARP_SCRIPT_NULL=1`), after which a mission may go wrong.
//!
//! From Suspect Classic 3.0.1 (DKSus17/Suspect, eb76851, GPL-3.0), which has most of them from other engines: the head
//! of each file names their authors. See `LICENSE-NOTICES.md`.

mod child_entity;
mod code;
mod entity_components;
mod event_pool;
mod interior_bounds;
mod model_check;
mod page_transitions;
mod poolfull;
mod record_set;
mod vehicle_lod_distances;

/// Puts every guard in the image at `base`, whose original file has the hash `blake3_hex`.
///
/// # Safety
/// `base` is the mapped title image of that file, and no title code runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize) {
    larp_loader::script_guard_unless_off(blake3_hex, base);
    larp_loader::script_null_if_asked(blake3_hex, base);
    // SAFETY: the caller's promise, for this and the two below.
    unsafe { larp_loader::kind_lookup_guard_unless_off(blake3_hex, base) };
    model_check::install(blake3_hex, base);
    poolfull::install(blake3_hex, base);
    event_pool::install(blake3_hex, base);
    vehicle_lod_distances::install(blake3_hex, base);
    interior_bounds::install(blake3_hex, base);
    entity_components::install(blake3_hex, base);
    page_transitions::install(blake3_hex, base);
    // SAFETY: as above.
    unsafe { child_entity::install(blake3_hex, base) };
    record_set::install(blake3_hex, base);
}
