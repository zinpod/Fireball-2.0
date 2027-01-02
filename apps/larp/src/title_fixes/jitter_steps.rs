// Copyright (C) 2026 the Coroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The view moves over the whole of a pixel for reflections traced at half size too (`larp_game::places::JitterSteps`,
//! `FIREBALL_JITTER_STEPS`).
//!
//! For its upscaler the title moves the view by a part of a pixel in each frame: two steps, one across and one down, taken
//! as often as there have been frames, less the whole pixels. Reflections are traced for one pixel in four, each of the
//! four having its turn in every fourth frame. Four of the title's steps across come to 3.02 pixels, so at its turn a pixel is
//! always moved to nearly the same place: the edges in a mirror keep the teeth of the half size, which no upscaler can take out.
//!
//! With the steps here four of them are never near a whole number, so the turns of each pixel spread over all of it. The tests
//! below work it out for upright and level edges, for every number of positions an upscaler asks for: the error at half size
//! falls by more than a third, and what is traced or drawn for every pixel does not get worse.
//!
//! Only the two loads of the steps change, to read ours; the title goes on to work the move out itself and tells the upscaler
//! of it. On by default, in low-end mode too: the reflections of what is on the screen have the same turns.
//! `FIREBALL_JITTER_STEPS=0` leaves the title's.

use larp_game::places::{JitterSteps, Places};

/// How far across and down.
const SPREAD: [f32; 2] = [0.588_84, 0.695_64];
const STEP: usize = size_of::<f32>();

/// The distance from the end of the instruction (`field`: its last four bytes) to `to`.
fn distance(field: usize, to: usize) -> Result<[u8; 4], String> {
    i32::try_from(to as i64 - (field + 4) as i64)
        .map(i32::to_le_bytes)
        .map_err(|_| format!("{to:#x} is out of the reach of {field:#x}"))
}

/// Has both loads read [`SPREAD`], or changes nothing.
///
/// # Safety
/// `base` is where the image the table is for is mapped, and no title code runs yet.
unsafe fn place(table: &JitterSteps, base: usize) -> Result<(), String> {
    // SAFETY: this function's contract, here and below.
    if !unsafe { table.steps.stands(base) } {
        return Err(super::other_code(table.steps.rva));
    }
    let mut loads = Vec::new();
    for (k, load) in table.loads.iter().enumerate() {
        let Some(old) = (unsafe { load.read(base) }) else {
            return Err(super::other_code(load.rva));
        };
        let (head, to) = old.split_at(old.len() - 4);
        // (Both are what the hash says; this is for a table that is wrong.)
        let field = base + load.rva + head.len();
        if to != distance(field, base + table.steps.rva + k * STEP)? {
            return Err(super::other_code(load.rva));
        }
        loads.push((base + load.rva, head.len(), old));
    }
    let ours = larp_loader::near_data(loads[0].0, 2 * STEP).map_err(|e| e.to_string())?;
    // SAFETY: room of ours for both.
    unsafe { std::ptr::copy_nonoverlapping(SPREAD.as_ptr().cast::<u8>(), ours as *mut u8, 2 * STEP) };
    let to = [0, 1].map(|k| distance(loads[k].0 + loads[k].1, ours + k * STEP));
    let to = [to[0].clone()?, to[1].clone()?];
    for (k, (at, field, old)) in loads.iter().enumerate() {
        // SAFETY: a whole load, compared above, of four bytes that are ours now.
        if let Err(e) = unsafe { larp_loader::patch_part(*at, old, *field, &to[k]) } {
            if let Some((at, field, old)) = loads[..k].first() {
                let mut new = old.clone();
                new[*field..].copy_from_slice(&to[0]);
                // SAFETY: as above, back to what it was: one step of each would be worse than either pair.
                let _ = unsafe { larp_loader::patch(*at, &new, old) };
            }
            return Err(e.to_string());
        }
    }
    Ok(())
}

/// Changes the title in the image at `base`, unless the switch has turned it off.
///
/// # Safety
/// `base` is the mapped title image `places` are of, and no title code runs yet.
pub unsafe fn install(places: &Places, base: usize) {
    if !larp_core::switch::on_by_default("LARP_JITTER_STEPS") {
        tracing::info!("jitter steps: the view moves by the title's (FIREBALL_JITTER_STEPS)");
        return;
    }
    // SAFETY: the caller's promise.
    match unsafe { place(&places.jitter_steps, base) } {
        Ok(()) => tracing::info!(
            "hook: the view moves by {SPREAD:?} of a pixel a frame, over all of it for half-size reflections too (FIREBALL_JITTER_STEPS)"
        ),
        Err(e) => tracing::warn!("jitter steps: the view moves by the title's: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use larp_core::title_code::Code;
    use larp_game::places::Function;

    use super::*;

    const TITLE: [f32; 2] = [f32::from_bits(0x3F41_3FA9), f32::from_bits(0x3F11_E10D)];

    /// What a reflection keeps of its last ray, and how many pixels one ray is for.
    const RAY_KEPT: f32 = 0.5;
    const HALF_SIZE: usize = 4;
    const WHOLE: usize = 1;

    /// An edge through a pixel, and how much of the pixel is on its one side: what a picture without teeth has.
    struct Edge {
        normal: [f32; 2],
        at: f32,
        covered: f32,
    }

    fn edges(ways: usize, turned: f32, places: usize) -> Vec<Edge> {
        const GRID: usize = 64;
        let inside = |k: usize| (k as f32 + 0.5) / GRID as f32;
        let mut all = Vec::with_capacity(ways * places);
        for way in 0..ways {
            let angle = turned + std::f32::consts::PI * way as f32 / ways as f32;
            let normal = [angle.cos(), angle.sin()];
            let along = |x: f32, y: f32| normal[0] * x + normal[1] * y;
            let corners = [along(0.0, 0.0), along(1.0, 0.0), along(0.0, 1.0), along(1.0, 1.0)];
            let [first, last] = [corners.into_iter().fold(f32::MAX, f32::min), corners.into_iter().fold(f32::MIN, f32::max)];
            for place in 0..places {
                let at = first + (last - first) * (place as f32 + 0.5) / places as f32;
                let under = (0..GRID * GRID).filter(|k| along(inside(k % GRID), inside(k / GRID)) < at).count();
                all.push(Edge { normal, at, covered: under as f32 / (GRID * GRID) as f32 });
            }
        }
        all
    }

    /// How far off an upscaler ends that takes `taken` of each new frame, over `phases` positions, with a ray for each pixel in every
    /// `every`th frame.
    fn missed(steps: [f32; 2], phases: usize, every: usize, taken: f32, edges: &[Edge]) -> f32 {
        let points: Vec<[f32; 2]> = (0..phases).map(|i| steps.map(|step| step.mul_add(i as f32, 0.5).fract())).collect();
        let before = (6.0 / taken) as usize + 12 * every;
        let ray_taken = if every == WHOLE { 1.0 } else { RAY_KEPT };
        let (mut sum, mut count) = (0.0, 0);
        for edge in edges {
            let sides: Vec<f32> = points
                .iter()
                .map(|p| f32::from(u8::from(edge.normal[0] * p[0] + edge.normal[1] * p[1] < edge.at)))
                .collect();
            for turn in 0..every {
                let (mut ray, mut seen) = (edge.covered, edge.covered);
                for image in 0..before + phases * every {
                    if image % every == turn {
                        ray += ray_taken * (sides[image % phases] - ray);
                    }
                    seen += taken * (ray - seen);
                    if image >= before {
                        sum += (seen - edge.covered).powi(2);
                        count += 1;
                    }
                }
            }
        }
        (sum / count as f32).sqrt()
    }

    fn upright() -> Vec<Edge> {
        edges(1, 0.0, 64)
    }

    fn level() -> Vec<Edge> {
        edges(1, std::f32::consts::FRAC_PI_2, 64)
    }

    #[test]
    fn half_size_reflections_lose_the_teeth_the_title_s_steps_leave() {
        const BY_AN_UPSCALER: f32 = 0.125;
        let (upright, level) = (upright(), level());
        let teeth = |steps, phases, edges: &[Edge]| missed(steps, phases, HALF_SIZE, BY_AN_UPSCALER, edges);
        for phases in (8..=72).step_by(HALF_SIZE) {
            let title = teeth(TITLE, phases, &upright);
            let ours = teeth(SPREAD, phases, &upright).max(teeth(SPREAD, phases, &level));
            assert!(title > 0.3 && ours < 0.65 * title, "{phases} positions: {title} with the title's steps, {ours} with ours");
        }
        const RECONSTRUCTION: usize = 32;
        assert!(teeth(TITLE, RECONSTRUCTION, &upright) > 0.37);
        assert!([&upright, &level].into_iter().all(|edges| teeth(SPREAD, RECONSTRUCTION, edges) < 0.12));
    }

    #[test]
    fn whatever_the_upscaler_and_its_count_nothing_gets_worse() {
        let (every_way, upright, level) = (edges(12, 0.0, 24), upright(), level());
        let half_size = [1.0, 0.125].map(|taken| (HALF_SIZE, taken));
        let whole = [0.25, 0.125, 0.0625].map(|taken| (WHOLE, taken));
        for phases in 8..=72 {
            for (every, taken) in half_size.into_iter().chain(whole) {
                let of = |steps, edges: &[Edge]| missed(steps, phases, every, taken, edges);
                let worst = |steps| of(steps, &upright).max(of(steps, &level));
                let ratios = [of(SPREAD, &every_way) / of(TITLE, &every_way), worst(SPREAD) / worst(TITLE)];
                assert!(ratios[0] < 0.98 && ratios[1] < 0.93, "{phases} positions, one point in {every}, {taken}: {ratios:?}");
            }
        }
    }

    /// A page with the two loads and the title's steps: both loads read ours then, and nothing else changes; or nothing does.
    #[test]
    fn both_loads_or_none() {
        const X: [u8; 4] = [0xC5, 0xFA, 0x10, 0x05];
        const Y: [u8; 5] = [0xC4, 0xE2, 0x71, 0xB9, 0x15];
        const AT: [usize; 2] = [0x20, 0x30];
        const STEPS: usize = 0x80;
        let load = |k: usize| -> Vec<u8> {
            let head = [&X[..], &Y[..]][k];
            [head, &distance(AT[k] + head.len(), STEPS + k * STEP).unwrap()].concat()
        };
        let steps: Vec<u8> = TITLE.iter().flat_map(|s| s.to_le_bytes()).collect();
        let table = JitterSteps {
            steps: Function { rva: STEPS, entry: Code::of(&steps) },
            loads: [0, 1].map(|k| Function { rva: AT[k], entry: Code::of(&load(k)) }),
        };
        // The build's own table names the same.
        let build = crate::title_fixes::tests::places().jitter_steps;
        assert!(build.steps.entry.is(&steps));
        for (k, head) in [&X[..], &Y[..]].into_iter().enumerate() {
            let (field, to) = (build.loads[k].rva + head.len(), build.steps.rva + k * STEP);
            assert!(build.loads[k].entry.is(&[head, &distance(field, to).unwrap()].concat()));
        }
        let made = |spoil: Option<usize>| {
            let mut page = vec![0xCC_u8; 0x1000];
            for k in [0, 1] {
                page[AT[k]..][..load(k).len()].copy_from_slice(&load(k));
            }
            page[STEPS..][..8].copy_from_slice(&steps);
            if let Some(at) = spoil {
                page[at] ^= 1;
            }
            let before = page.clone();
            // SAFETY: our page, which nothing runs.
            let done = unsafe { place(&table, page.as_ptr() as usize) };
            (done, before, page)
        };
        for spoil in [0x20, 0x26, 0x31, 0x37, 0x85] {
            let (done, before, page) = made(Some(spoil));
            assert!(done.is_err() && before == page, "{spoil:#x}");
        }
        let (done, before, page) = made(None);
        assert_eq!(done, Ok(()));
        for (k, head) in [&X[..], &Y[..]].into_iter().enumerate() {
            let field = AT[k] + head.len();
            let to = i32::from_le_bytes(page[field..field + 4].try_into().unwrap());
            let read = (page.as_ptr() as i64 + (field + 4) as i64 + i64::from(to)) as *const f32;
            // SAFETY: our room, never freed.
            assert_eq!(unsafe { *read }, SPREAD[k]);
        }
        let same = |at: &usize| !(0x24..0x28).contains(at) && !(0x35..0x39).contains(at);
        assert!((0..0x1000).filter(same).all(|at| before[at] == page[at]));
    }
}
