//! The changes of 2.0 a player can switch on or off on "New in 2.0" in Settings.

use std::collections::BTreeMap;

/// A change's id in the launcher, the variables that switch it, and whether it is on by default.
pub(crate) const FEATURES: &[(&str, &[&str], bool)] = &[
    ("surround", &["LARP_AMBIENT_SURROUND"], true),
    ("walls", &["LARP_AMBIENT_SURROUND_WALLS"], true),
    ("nightCars", &["LARP_AMBIENT_NIGHT_CARS"], true),
    ("clearCoat", &["LARP_RR_FINISH_GUIDE"], true),
    ("reflectionNoise", &["LARP_REFLECTION_NOISE"], true),
    ("jitterSteps", &["LARP_JITTER_STEPS"], true),
    ("untracedRays", &["LARP_UNTRACED_RAYS"], true),
    ("shopLight", &["LARP_DRAWN_BESIDE"], true),
    ("people", &["LARP_PEOPLE_FIRST", "LARP_DECORATIONS_BY_NAME"], true),
    ("skinTiles", &["LARP_SKIN_TILES"], true),
    ("hairWidths", &["LARP_HAIR_WIDTHS_NOW"], true),
    ("noRays", &["LARP_NO_RAYS"], true),
    ("shorterShaders", &["LARP_SHORTER_SHADERS"], true),
    (
        "crashGuards",
        &[
            "LARP_FAULT_GUARD",
            "LARP_WORLD_CLEAR",
            "LARP_BROKEN_HALVES",
            "LARP_WHEEL_CONTACTS",
            "LARP_MISSING_PART",
        ],
        true,
    ),
    ("textureRoom", &["LARP_TEXTURE_ROOM"], true),
    (
        "steadyObjects",
        &["LARP_STEADY_NEAR_DETAIL", "LARP_FIRST_MOVE", "LARP_LIGHT_CACHE_CLEAR"],
        true,
    ),
    ("streetLamps", &["LARP_STREET_LAMPS"], false),
    ("sunShadowFar", &["LARP_SUN_SHADOW_FAR"], false),
    ("halfPairs", &["LARP_HALF_PAIRS"], false),
];

/// The variables to set for the player's choices. One left at its default sets nothing, so the
/// game decides, or a variable the player set before starting the launcher.
pub(crate) fn environment(
    chosen: &BTreeMap<String, bool>,
) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
    FEATURES
        .iter()
        .filter_map(|&(id, names, default)| {
            let on = *chosen.get(id)?;
            (on != default).then_some((names, if on { "1" } else { "0" }))
        })
        .flat_map(|(names, value)| names.iter().map(move |&name| (name, value)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(chosen: &[(&str, bool)]) -> Vec<(&'static str, &'static str)> {
        environment(&chosen.iter().map(|&(id, on)| (id.to_owned(), on)).collect()).collect()
    }

    #[test]
    fn only_a_choice_that_differs_from_the_default_reaches_the_game() {
        assert!(set(&[]).is_empty());
        assert!(set(&[("noRays", true), ("streetLamps", false), ("unknown", false)]).is_empty());
        assert_eq!(
            set(&[("noRays", false), ("streetLamps", true)]),
            [("LARP_NO_RAYS", "0"), ("LARP_STREET_LAMPS", "1")]
        );
        assert_eq!(set(&[("crashGuards", false)]).len(), 5);
    }
}
