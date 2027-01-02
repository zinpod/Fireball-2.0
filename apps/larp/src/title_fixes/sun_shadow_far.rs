//! Without rays, the sun's shadows out to some 160 m and not 40 (`FIREBALL_SUN_SHADOW_FAR`).
//!
//! The title draws the sun's shadows in four layers around the camera, which end some 3, 11, 40 and 160 metres from it. The
//! hour and the weather ask for all four, but the console's profile allows three. In low-end mode no rays take over there,
//! so the shadow of a tall building ends in a line across the road.
//!
//! The jump past that limit is taken always here. The fourth layer draws the buildings once more, and what that costs has not
//! been measured, so it is off by default: `FIREBALL_SUN_SHADOW_FAR=1` turns it on. It does nothing outside low-end mode.

use larp_game::places::{Load, Places};

/// # Safety
/// `base` is where the image the load is for is mapped, and no title code runs yet.
unsafe fn place(load: &Load, base: usize) -> Result<(), String> {
    // SAFETY: this function's contract, here and below.
    let Some(old) = (unsafe { load.old.read(base + load.rva) }) else {
        return Err(super::other_code(load.rva));
    };
    // SAFETY: a whole branch, compared, that becomes the same one without its condition.
    unsafe { larp_loader::patch_part(base + load.rva, &old, load.at, load.to) }.map_err(|e| e.to_string())
}

/// Changes the title in the image at `base`, if the switch asks for it.
///
/// # Safety
/// `base` is the mapped title image `places` are of, and no title code runs yet.
pub unsafe fn install(places: &Places, base: usize) {
    if !larp_core::switch::on("LARP_SUN_SHADOW_FAR") || !larp_shader::soft_rt() {
        return;
    }
    // SAFETY: the caller's promise.
    match unsafe { place(&places.sun_shadow_layers, base) } {
        Ok(()) => tracing::info!("hook: the sun's shadows have all four layers (FIREBALL_SUN_SHADOW_FAR)"),
        Err(e) => tracing::warn!("sun shadow: three layers, as the title has it: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_branch_loses_its_condition_and_nothing_else() {
        let load = Load { rva: 0x20, ..crate::title_fixes::tests::places().sun_shadow_layers };
        let mut page = vec![0xCC_u8; 0x1000];
        // SAFETY: our page, which nothing runs, here and below.
        assert!(unsafe { place(&load, page.as_ptr() as usize) }.is_err());
        page[0x20..0x22].copy_from_slice(&[0x75, 0x1E]);
        // SAFETY: as above.
        assert_eq!(unsafe { place(&load, page.as_ptr() as usize) }, Ok(()));
        assert!(page[0x20..0x22] == [0xEB, 0x1E] && load.new.is(&page[0x20..0x22]));
        assert!(page[..0x20].iter().chain(&page[0x22..]).all(|b| *b == 0xCC));
    }
}
