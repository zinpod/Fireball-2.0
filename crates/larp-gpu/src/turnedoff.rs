//! Fireball 0.9.1: what the layer turns off or cuts down on this card.
//!
//! Some passes and features are left out on some cards to dodge a driver
//! hang, a page fault or a missing hardware feature (the AMD glass prepass,
//! the projected decal cut and a mirror's prepass on RX 5000, mesh shader
//! replacements on cards without mesh shaders...). Before 0.9.1 each was
//! said at info level, once per pipeline, or only in the vendor line's
//! quirk list, so a player (and a bug report) never saw that the game was
//! drawn without it. Each one is now noted here once: a warning in the log
//! the first time, a line with all of them in every report (so a Save
//! report carries them), and a part of F10's Advanced page ([`list`]).
//!
//! Notes only: nothing here changes what is turned off.

use std::sync::Mutex;

/// One thing turned off on this card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnedOff {
    /// What, in a few words a player understands: "Breakable glass prepass".
    pub what: &'static str,
    /// Why, in a few words: "AMD driver hang".
    pub why: &'static str,
    /// The switch that keeps it on anyway, if there is one.
    pub keep: Option<&'static str>,
    /// How many times it was left out since the start (pipelines, draws...).
    pub times: u64,
}

static NOTED: Mutex<Vec<TurnedOff>> = Mutex::new(Vec::new());

fn noted() -> std::sync::MutexGuard<'static, Vec<TurnedOff>> {
    NOTED.lock().unwrap_or_else(|e| e.into_inner())
}

/// `what` is turned off on this card for `why`; `keep` is the switch that
/// keeps it. Said as a warning the first time only; later calls count.
pub(crate) fn note(what: &'static str, why: &'static str, keep: Option<&'static str>) {
    let mut n = noted();
    if let Some(t) = n.iter_mut().find(|t| t.what == what) {
        t.times += 1;
        return;
    }
    n.push(TurnedOff { what, why, keep, times: 1 });
    drop(n);
    match keep {
        Some(keep) => tracing::warn!(what, why, keep, "turned off on this card: {what} ({why}; {keep} keeps it)"),
        None => tracing::warn!(what, why, "turned off on this card: {what} ({why})"),
    }
}

/// Everything turned off on this card so far, in the order first noted.
pub fn list() -> Vec<TurnedOff> {
    noted().clone()
}

/// The report's line: none if nothing is turned off.
pub(crate) fn report() -> Option<String> {
    let n = noted();
    if n.is_empty() {
        return None;
    }
    let parts: Vec<String> = n
        .iter()
        .map(|t| match t.keep {
            Some(keep) => format!("{} ({}; {}x; {keep} keeps it)", t.what, t.why, t.times),
            None => format!("{} ({}; {}x)", t.what, t.why, t.times),
        })
        .collect();
    Some(format!("turned off on this card: {}", parts.join("; ")))
}

/// [`report`] in the log, with the frame rate's line.
pub(crate) fn log_report() {
    if let Some(text) = report() {
        tracing::info!("{text}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noted_once_and_counted() {
        note("Test pass A", "test", Some("LARP_TEST_A=1"));
        note("Test pass A", "test", Some("LARP_TEST_A=1"));
        note("Test pass B", "test", None);
        let l = list();
        let a = l.iter().find(|t| t.what == "Test pass A").unwrap();
        assert_eq!(a.times, 2);
        assert!(l.iter().any(|t| t.what == "Test pass B" && t.keep.is_none()));
        let line = report().unwrap();
        assert!(line.contains("Test pass A (test; 2x; LARP_TEST_A=1 keeps it)"));
        assert!(line.contains("Test pass B (test; 1x)"));
    }
}
