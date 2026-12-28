//! The settings read from the environment are named `FIREBALL_*`. The code still reads them
//! under their older names, so each program moves them over once, first thing in `main`.
//! A setting given only under its older name keeps working; given both ways, `FIREBALL_*` wins.
//!
//! Moved, not copied: the launcher clears and sets the older names for the game it starts, and
//! a `FIREBALL_*` left beside them would win over what the launcher chose.
//!
//! The launcher includes this file too, so it uses nothing but the standard library.

use std::ffi::{OsStr, OsString};

const PREFIX: &str = "FIREBALL_";

/// The settings whose older name starts with `VODKA_`; every other one starts with `LARP_`.
const VODKA: &[&str] =
    &["BATCH_DETILE", "DEV_ROOT", "EXPECTED_CORE", "RUNNER", "SCOPED_BARRIERS"];

/// Read under the `FIREBALL_*` name itself: switches of the tests and the build.
const OWN: &[&str] = &["BUILD_ID", "SOURCE_COMMIT"];
const OWN_PREFIX: &str = "TEST_";

/// The older name the code reads for `key`, `None` when `key` is not a setting to move.
fn older_name(key: &OsStr) -> Option<String> {
    let key = key.to_str()?;
    // Windows matches these names in any case.
    let key = if cfg!(windows) { key.to_ascii_uppercase() } else { key.to_owned() };
    let name = key.strip_prefix(PREFIX).filter(|name| !name.is_empty())?;
    if OWN.contains(&name) || name.starts_with(OWN_PREFIX) {
        return None;
    }
    let older = if VODKA.contains(&name) { "VODKA_" } else { "LARP_" };
    Some(format!("{older}{name}"))
}

/// The name to show for the setting the code reads as `name`: the one people set today.
pub fn shown(name: &str) -> String {
    match name.strip_prefix("LARP_").or_else(|| name.strip_prefix("VODKA_")) {
        Some(rest) => format!("{PREFIX}{rest}"),
        None => name.to_owned(),
    }
}

/// What [`adopt`] does with `vars`: the name to remove, the name to set and its value.
fn moves(vars: impl Iterator<Item = (OsString, OsString)>) -> Vec<(OsString, String, OsString)> {
    vars.filter_map(|(key, value)| older_name(&key).map(|older| (key, older, value))).collect()
}

/// Moves every `FIREBALL_*` setting in the environment to the name the code reads.
///
/// # Safety
///
/// No other thread may be running: call it at the start of `main`.
pub unsafe fn adopt() {
    for (key, older, value) in moves(std::env::vars_os()) {
        // SAFETY: no other thread reads or writes the environment, the caller's promise.
        unsafe {
            std::env::set_var(older, value);
            std::env::remove_var(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shown_names_are_read_back_as_the_same_setting() {
        for name in ["LARP_FRAME_RATE", "VODKA_RUNNER"] {
            assert_eq!(older_name(OsStr::new(&shown(name))).as_deref(), Some(name));
        }
        assert_eq!(shown("PATH"), "PATH");
    }

    fn moved(vars: &[(&str, &str)]) -> Vec<(String, String, String)> {
        moves(vars.iter().map(|(key, value)| (key.into(), value.into())))
            .into_iter()
            .map(|(key, older, value)| {
                (key.into_string().unwrap(), older, value.into_string().unwrap())
            })
            .collect()
    }

    #[test]
    fn a_fireball_setting_takes_the_name_the_code_reads() {
        assert_eq!(
            moved(&[("FIREBALL_RESOLUTION", "1920x1080"), ("FIREBALL_RUNNER", "wine")]),
            [
                ("FIREBALL_RESOLUTION".into(), "LARP_RESOLUTION".into(), "1920x1080".into()),
                ("FIREBALL_RUNNER".into(), "VODKA_RUNNER".into(), "wine".into()),
            ]
        );
    }

    #[test]
    fn an_empty_value_is_moved_too() {
        // An empty `FIREBALL_LOG_FILE` turns the log off.
        assert_eq!(
            moved(&[("FIREBALL_LOG_FILE", "")]),
            [("FIREBALL_LOG_FILE".into(), "LARP_LOG_FILE".into(), String::new())]
        );
    }

    #[test]
    fn older_names_and_everything_else_stay() {
        assert_eq!(
            moved(&[
                ("LARP_RESOLUTION", "1920x1080"),
                ("VODKA_RUNNER", "wine"),
                ("FIREBALL_", "1"),
                ("FIREBALL_TEST_CARD", "1"),
                ("FIREBALL_BUILD_ID", "abc"),
                ("MY_FIREBALL_X", "1"),
                ("PATH", "/bin"),
            ]),
            []
        );
    }

    #[test]
    fn names_match_in_any_case_only_on_windows() {
        assert_eq!(older_name("Fireball_Log".as_ref()).is_some(), cfg!(windows));
    }
}
