//! In low-end mode, what the title does for its rays alone is not done (`FIREBALL_NO_RAYS`).
//!
//! The rays find nothing then (`larp_gpu` `rt.rs`), and the title goes on as if they might: it sorts them, picks each
//! one's material, runs a dispatch for every material of the game, filters what came back, and asks no shadow map where
//! a ray should have told. It has a way without all that, which it takes by itself wherever a scene has no structure to
//! trace: it asks one function, and where the answer is "no" goes around. Here the calls of
//! [`larp_game::places::NoRays`] are answered "no" for the run:
//! - **`world`, the light kept in the world's probes**: gathered from the title's coarse blocks of the world, by a
//!   program that writes what the traced one does, or left to the pass that gives rays of no hit the sky, which still
//!   runs;
//! - **`picture`, the probes of the picture**: their rays are not sorted, and the title's program without structures
//!   answers them all;
//! - **`lamps`, the lamps by tile**: by the title's program that traces no shadow;
//! - **`sun`, the traced shadows**: the title takes its shadow maps instead.
//!
//! At the probes of the picture and at the `reflections` the dispatches for each material are gone around too, as the
//! title does where it has no material: they run over lists that no ray fills.
//!
//! Each of these ways is the title's own, so whatever is read after was written, or is what the title has there without
//! rays. Two questions keep their "yes". That of the light the title measures at a few places: with "no" nobody writes
//! it, it is read all the same, and a phone's screen would be black. And that of the reflections, whose "no" takes those
//! of the screen away too. So do the title's waits between its passes. The programs the stand-in for the indirect light
//! follows (`larp_gpu` `ambient.rs`) run both ways.
//!
//! `FIREBALL_NO_RAYS=0` leaves the title's code as it is, `FIREBALL_NO_RAYS_KEEP` names parts to leave (the words above,
//! with commas between them). Outside low-end mode nothing here is read or written.

use larp_core::switch;
use larp_game::places::{NoRays, Places, RayWork};
use larp_loader::callhook;

/// `xor eax, eax; nop`: what a call of the question becomes.
const NO: [u8; 5] = [0x31, 0xC0, 0x0F, 0x1F, 0x00];

/// The parts `keep` leaves to the title, and the words in it that are none's.
fn kept(keep: &str) -> (Vec<RayWork>, Vec<&str>) {
    let (mut parts, mut unknown) = (Vec::new(), Vec::new());
    for word in keep.split(',').map(str::trim).filter(|w| !w.is_empty()) {
        match RayWork::ALL.into_iter().find(|part| part.word().eq_ignore_ascii_case(word)) {
            Some(part) => parts.push(part),
            None => unknown.push(word),
        }
    }
    (parts, unknown)
}

/// Answers the title's calls in the image at `base` where its rays find nothing.
///
/// # Safety
/// `base` is the mapped title image `places` are of, and no title code runs yet.
pub unsafe fn install(places: &Places, base: usize) {
    // The one mode in which no structure is made whatever the card (`larp_gpu` `rt.rs` `structures_wanted`), fixed for
    // the run.
    if !larp_shader::soft_rt() {
        return;
    }
    if !switch::on_by_default("LARP_NO_RAYS") {
        tracing::info!("no rays: the title's passes for its rays run all the same (FIREBALL_NO_RAYS=0)");
        return;
    }
    let keep = std::env::var("LARP_NO_RAYS_KEEP").unwrap_or_default();
    let (keep, unknown) = kept(&keep);
    if !unknown.is_empty() {
        let words = RayWork::ALL.map(RayWork::word).join(", ");
        tracing::warn!("FIREBALL_NO_RAYS_KEEP: {} is none of {words}; ignored", unknown.join(", "));
    }
    let left = |part: &RayWork| !keep.contains(part);
    // SAFETY: the caller's promise.
    match unsafe { answer(&places.no_rays, base, left) } {
        Ok(()) => tracing::info!(
            "hook: the title goes its way without rays for {} (FIREBALL_NO_RAYS)",
            RayWork::ALL.into_iter().filter(left).map(RayWork::word).collect::<Vec<_>>().join(", ")
        ),
        Err(why) => tracing::warn!("no rays: the title's passes for its rays run all the same: {why}"),
    }
}

/// Writes the answers of the parts that `wanted` takes, all or none: everything is compared first.
///
/// # Safety
/// `base` is where the image `places` are of is mapped, whole, and nothing runs in it.
unsafe fn answer(places: &NoRays, base: usize, wanted: impl Fn(&RayWork) -> bool) -> Result<(), String> {
    // SAFETY: the function's contract, here and below.
    if unsafe { places.asked.read(base) }.is_none() {
        return Err(super::other_code(places.asked.rva));
    }
    let asked = base + places.asked.rva;
    let mut calls = Vec::new();
    for &rva in places.calls.iter().filter(|(part, _)| wanted(part)).flat_map(|(_, calls)| *calls) {
        // SAFETY: five bytes of the image's code.
        let found = unsafe { std::slice::from_raw_parts((base + rva) as *const u8, NO.len()) };
        if !callhook::is_call_to(found, base + rva, asked) {
            return Err(super::other_code(rva));
        }
        calls.push((rva, found.to_vec()));
    }
    let mut around = Vec::new();
    for (_, load) in places.around.iter().filter(|(part, _)| wanted(part)) {
        // SAFETY: as above.
        let Some(found) = (unsafe { load.old.read(base + load.rva) }) else {
            return Err(super::other_code(load.rva));
        };
        let mut then = found.clone();
        then[load.at..load.at + load.to.len()].copy_from_slice(load.to);
        if !load.new.is(&then) {
            return Err(super::other_code(load.rva));
        }
        around.push((load, found));
    }
    for (rva, call) in calls {
        // SAFETY: a whole call, compared above, in place of which instructions of its length may stand.
        unsafe { larp_loader::patch(base + rva, &call, &NO) }.map_err(|e| format!("title+{rva:#x}: {e}"))?;
    }
    for (load, branch) in around {
        // SAFETY: a whole branch, compared above.
        unsafe { larp_loader::patch_part(base + load.rva, &branch, load.at, load.to) }
            .map_err(|e| format!("title+{:#x}: {e}", load.rva))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use larp_core::title_code::Code;
    use larp_game::places::{Function, Load};

    use super::*;

    fn places() -> NoRays {
        larp_game::places::places("b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93").expect("the build").no_rays
    }

    #[test]
    fn each_place_is_there_once_and_the_ones_that_keep_their_yes_are_not() {
        let places = places();
        let mut at: Vec<usize> =
            places.calls.iter().flat_map(|c| c.1).copied().chain(places.around.iter().map(|(_, l)| l.rva)).collect();
        assert_eq!(at.len(), 28);
        at.sort_unstable();
        assert!(at.windows(2).all(|w| w[1] - w[0] >= 6));
        // The calls whose "no" takes the screen's reflections away too, those of the title's order of its passes, and
        // that of the light at a few places.
        for kept in [
            0x359_A329, 0x359_A3A8, 0x557_98EB, 0x358_EF4F, 0x359_3CB6, 0x359_3D9A, 0x6B_6CF8, 0x6B_6D56, 0xC4_CF8B,
            0x15B_4E0F, 0x358_4193,
        ] {
            assert!(!at.contains(&kept), "{kept:#x}");
        }
    }

    #[test]
    fn parts_are_kept_by_their_words() {
        assert_eq!(kept(""), (vec![], vec![]));
        assert_eq!(kept(" Lamps,sun,, moon"), (vec![RayWork::Lamps, RayWork::Sun], vec!["moon"]));
    }

    /// A page of made-up code: every place wanted is answered, or nothing is written.
    #[test]
    fn all_of_them_or_none() {
        const ASKED: [u8; 3] = [0x31, 0xC0, 0xC3];
        const BRANCH: [u8; 6] = [0x0F, 0x84, 1, 2, 3, 4];
        static AROUND: [(RayWork, Load); 1] = [(
            RayWork::Reflections,
            Load {
                rva: 0x60,
                old: Code::of(&BRANCH),
                at: 0,
                to: &[0x90, 0xE9],
                new: Code::of(&[0x90, 0xE9, 1, 2, 3, 4]),
            },
        )];
        let places = NoRays {
            asked: Function { rva: 0, entry: Code::of(&ASKED) },
            calls: &[(RayWork::Lamps, &[0x20]), (RayWork::World, &[0x30, 0x40])],
            around: &AROUND,
        };
        let made = |spoil: usize, keep: &[RayWork]| {
            let mut page = vec![0xCC_u8; 0x1000];
            page[..3].copy_from_slice(&ASKED);
            for at in [0x20_usize, 0x30, 0x40] {
                page[at] = 0xE8;
                page[at + 1..at + 5].copy_from_slice(&(-(at as i32 + 5)).to_le_bytes());
            }
            page[0x60..0x66].copy_from_slice(&BRANCH);
            page[spoil] ^= u8::from(spoil != 0xFFF);
            let before = page.clone();
            // SAFETY: our page, which nothing runs.
            let done = unsafe { answer(&places, page.as_ptr() as usize, |part| !keep.contains(part)) };
            (done, before, page)
        };
        for spoil in [1, 0x31, 0x44, 0x61] {
            let (done, before, page) = made(spoil, &[]);
            assert!(done.is_err() && before == page, "{spoil:#x}");
        }
        let (done, _, page) = made(0xFFF, &[]);
        assert_eq!(done, Ok(()));
        assert!([0x20_usize, 0x30, 0x40].iter().all(|&at| page[at..at + 5] == NO));
        assert_eq!(page[0x60..0x66], [0x90, 0xE9, 1, 2, 3, 4]);
        // A part left to the title is neither changed nor compared.
        let (done, before, page) = made(0x31, &[RayWork::World, RayWork::Reflections]);
        assert_eq!((done, &page[0x20..0x25]), (Ok(()), &NO[..]));
        assert_eq!(page[0x25..], before[0x25..]);
    }
}
