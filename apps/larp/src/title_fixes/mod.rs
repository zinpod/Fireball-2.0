//! Changes to the title's own code: work it does for nothing here, and faults of its own. The places are
//! `larp_game::places`, for one build; each change compares the title's code before it writes any, does nothing on
//! another build, has a switch of its own that leaves the title's code as it is, and says in the log what it did.

mod broken_halves;
mod drawn_beside;
mod first_move;
mod jitter_steps;
mod light_cache;
mod missing_part;
mod near_detail;
mod no_rays;
mod street_lamps;
mod sun_shadow_far;
mod texture_room;
mod wheel_contacts;
mod world_clear;

/// Makes every change in the image at `base`, whose original file has the hash `blake3_hex`.
///
/// # Safety
/// `base` is the mapped title image of that file, and no title code runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize) {
    let Some(places) = larp_game::places::places(blake3_hex) else {
        tracing::debug!("hook: none for this build (title fixes)");
        return;
    };
    larp_loader::title_faults_unless_off(blake3_hex, base);
    // SAFETY: the caller's promise; the places are for this exact image (its hash).
    unsafe {
        no_rays::install(places, base);
        broken_halves::install(places, base);
        drawn_beside::install(places, base);
        first_move::install(places, base);
        jitter_steps::install(places, base);
        light_cache::install(places, base);
        missing_part::install(places, base);
        near_detail::install(places, base);
        street_lamps::install(blake3_hex, base);
        sun_shadow_far::install(places, base);
        texture_room::install(places, base);
        wheel_contacts::install(places, base);
        world_clear::install(places, base);
    }
}

/// What a change says when the code at `rva` is another.
fn other_code(rva: usize) -> String {
    format!("title+{rva:#x} is not the code this was written for")
}

#[cfg(test)]
mod tests {
    /// The places of the one build there is.
    pub(super) fn places() -> &'static larp_game::places::Places {
        larp_game::places::places("b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93").expect("the build")
    }
}
