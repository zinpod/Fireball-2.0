//! The light cache is cleared after a change of the graphics settings (`larp_game::places::LightCache`,
//! `FIREBALL_LIGHT_CACHE_CLEAR`).
//!
//! A change of the settings during play has the title make the buffers and pictures of its light cache again, with whatever
//! their memory held before, and ask for them to be cleared: it sets a flag. But the preparation of each frame writes that
//! flag anew before anybody reads it, and only from whether a loading screen has just gone. So the request is lost, and
//! light keeps colours that were never there.
//!
//! The request now goes where the preparation looks: into the byte that says that the last frame had a loading screen,
//! which lies right behind the flag. The next frame has none, so its preparation finds that one has just gone and sets the
//! flag itself. One byte of the title's code changes, the distance to what it writes.
//!
//! The defect is in the title's own code, not in how it runs here. On by default: the title means to clear it.
//! `FIREBALL_LIGHT_CACHE_CLEAR=0` (or `off`) leaves its request. Nothing is written unless both places are the ones the table
//! names.

use larp_game::places::{LightCache, Places};

/// # Safety
/// `base` is where the image the table is for is mapped, and no title code runs yet.
unsafe fn place(table: &LightCache, base: usize) -> Result<(), String> {
    let LightCache { asks, decides } = table;
    // SAFETY: the caller's; a few bytes of the image's code.
    if unsafe { decides.entry.read(base + decides.rva) }.is_none() {
        return Err("the title's code is not the one the table names".into());
    }
    // SAFETY: as above.
    let Some(old) = (unsafe { asks.old.read(base + asks.rva) }) else {
        return Err(super::other_code(asks.rva));
    };
    let mut new = old.clone();
    new[asks.at..asks.at + asks.to.len()].copy_from_slice(asks.to);
    if !asks.new.is(&new) {
        return Err(super::other_code(asks.rva));
    }
    // SAFETY: as above; the instruction stays one of its length.
    unsafe { larp_loader::patch_part(base + asks.rva, &old, asks.at, asks.to) }.map_err(|e| e.to_string())
}

/// Changes the title in the image at `base`, unless the switch has turned it off.
///
/// # Safety
/// `base` is the mapped title image `places` are of, and no title code runs yet.
pub unsafe fn install(places: &Places, base: usize) {
    if !larp_core::switch::on_by_default("LARP_LIGHT_CACHE_CLEAR") {
        tracing::info!("light cache: not cleared after a change of the settings, as the title leaves it (FIREBALL_LIGHT_CACHE_CLEAR=0)");
        return;
    }
    let table = places.light_cache;
    // SAFETY: the caller's promise.
    match unsafe { place(&table, base) } {
        Ok(()) => tracing::info!("hook: the light cache is cleared after a change of the graphics settings (FIREBALL_LIGHT_CACHE_CLEAR)"),
        Err(e) => tracing::warn!("light cache: not cleared after a change of the settings: {e}"),
    }
}
