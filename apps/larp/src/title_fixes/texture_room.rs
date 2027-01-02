//! Room for more of the records the title's streaming keeps, one a texture (`larp_game::places::TexturePool`,
//! `FIREBALL_TEXTURE_ROOM`).
//!
//! The title makes the pool once at its start, of 40,000 records by its own settings. In a long session, or as a mission loads another part of
//! the world, it can run empty, and the title stops itself at the next take (`0x80000003` at +0x3E425DA).
//!
//! The one call that makes it asks for 60,000 here. All that hangs on the count is made from it there and right after: the
//! records, the bits of the free ones, and a table a little longer to find them by.
//!
//! On by default: it only fixes that stop, for less than a megabyte. `FIREBALL_TEXTURE_ROOM=0` (or `off`) leaves the title's
//! count. Nothing is placed unless the call the table names is there.

use std::sync::OnceLock;

use larp_game::places::{Places, TexturePool};
use larp_loader::callhook::{Regs, redirect_call};

static POOL: OnceLock<TexturePool> = OnceLock::new();

/// The records the pool is made with where the title asks for `asked`: none stays none, and more than ours is the title's.
fn room(pool: &TexturePool, asked: u32) -> u32 {
    if asked == 0 { 0 } else { asked.max(pool.most) }
}

/// Before the pool is made, with the call's registers: RDX the count, R8 the bytes of a record, 32 bits each.
unsafe extern "C" fn making(regs: *mut Regs) {
    let Some(pool) = POOL.get() else { return };
    // SAFETY: the registers the thunk saved, ours until it goes on.
    let regs = unsafe { &mut *regs };
    let asked = regs.rdx as u32;
    let given = room(pool, asked);
    if given != asked {
        regs.rdx = u64::from(given);
    }
    tracing::info!(
        "texture records: the title's pool holds {given}, it asked for {asked} ({} KB more; FIREBALL_TEXTURE_ROOM)",
        (u64::from(given - asked) * u64::from(regs.r8 as u32)) >> 10
    );
}

/// Changes the title in the image at `base`, unless the switch has turned it off.
///
/// # Safety
/// `base` is the mapped title image `places` are of, and no title code runs yet.
pub unsafe fn install(places: &Places, base: usize) {
    if !larp_core::switch::on_by_default("LARP_TEXTURE_ROOM") {
        tracing::info!("texture records: the title's own count (FIREBALL_TEXTURE_ROOM)");
        return;
    }
    let table = places.texture_pool;
    let _ = POOL.set(table);
    // SAFETY: the caller's promise.
    // yet.
    if let Err(e) = unsafe { redirect_call(base + table.made.rva, base + table.made.target, making) } {
        tracing::warn!("texture records: {e:#}: a long session may end as the pool runs empty");
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    fn table() -> TexturePool {
        crate::title_fixes::tests::places().texture_pool
    }

    /// An index is 16 bits and 0xFFFE, the lowest mark known, is no record's; twice the title's count would pass it.
    #[test]
    fn every_index_stays_under_the_marks() {
        let t = table();
        assert!(t.most > t.stock && t.most + t.table_more <= 0xFFFE && t.stock * 2 > 0xFFFE);
        assert_eq!([0, 1, t.stock, t.most, 60_001].map(|asked| room(&t, asked)), [0, 60_000, 60_000, 60_000, 60_001]);
    }

    /// The count alone changes, whole, and a larger one stays.
    #[test]
    fn the_call_is_given_the_larger_count_and_nothing_else() {
        let _ = POOL.set(table());
        let mut regs = Regs { r11: 1, r10: 2, r9: 3, r8: 16, rdx: 0xAB_0000_9C40, rcx: 5, rax: 6, flags: 7, ret: 8 };
        // SAFETY: registers of the test's own.
        unsafe { making(&mut regs) };
        assert_eq!((regs.rdx, regs.r11, regs.r10, regs.r9, regs.r8), (60_000, 1, 2, 3, 16));
        assert_eq!((regs.rcx, regs.rax, regs.flags, regs.ret), (5, 6, 7, 8));
        regs.rdx = 0xAB_0000_EA61;
        // SAFETY: as above.
        unsafe { making(&mut regs) };
        assert_eq!(regs.rdx, 0xAB_0000_EA61);
    }
}
