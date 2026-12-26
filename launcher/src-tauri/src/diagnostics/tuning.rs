//! Fireball: the speed-tuning release adds its recordings to Save report.
//!
//! The game core of that release writes `fireball-pgo-<pid>.profraw` next to fireball.exe, up to
//! 230 MB each. LLVM's own merge tool, built into the launcher with the `tuning` feature, turns
//! them into about 1 MB. They hold counts per function of Fireball's code and nothing else.
use std::{
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, ensure};

/// `llvm-profdata.exe` of the pinned Rust toolchain; the build names its path.
const PROFDATA: &[u8] = include_bytes!(env!("FIREBALL_PROFDATA_EXE"));

fn recordings(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("fireball-pgo-") && name.ends_with(".profraw"))
        })
        .collect()
}

/// The merged recordings in `dir`, or `None` when there are none.
pub(super) fn merged(dir: &Path) -> Result<Option<Vec<u8>>> {
    let raw = recordings(dir);
    if raw.is_empty() {
        return Ok(None);
    }
    let work = tempfile::tempdir().context("Creating a folder for the tuning data")?;
    let tool = work.path().join("llvm-profdata.exe");
    std::fs::write(&tool, PROFDATA)?;
    let out = work.path().join("fireball-tuning.profdata");
    let mut command = Command::new(&tool);
    // A recording cut short by a crash is left out, the others still count.
    command.args(["merge", "-sparse", "-failure-mode=all", "-o"]).arg(&out).args(&raw);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let result = command.output().context("Starting the tuning data tool")?;
    ensure!(
        result.status.success(),
        "Merging the tuning data failed: {}",
        String::from_utf8_lossy(&result.stderr).trim()
    );
    Ok(Some(std::fs::read(&out)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_games_recordings_are_picked() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["fireball-pgo-12.profraw", "other.profraw", "fireball-pgo-12.txt"] {
            std::fs::write(dir.path().join(name), b"x").unwrap();
        }
        assert_eq!(recordings(dir.path()), [dir.path().join("fireball-pgo-12.profraw")]);
    }

    #[test]
    fn no_recordings_is_no_data_and_a_broken_one_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        assert!(merged(dir.path()).unwrap().is_none());
        std::fs::write(dir.path().join("fireball-pgo-1.profraw"), b"not a recording").unwrap();
        assert!(merged(dir.path()).is_err());
    }

    /// `FIREBALL_TEST_PROFRAW`: a real recording of the tuning build.
    #[test]
    #[ignore = "Pass a recording via FIREBALL_TEST_PROFRAW"]
    fn a_real_recording_merges_to_a_small_profile() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::copy(std::env::var_os("FIREBALL_TEST_PROFRAW").unwrap(), dir.path().join("fireball-pgo-1.profraw"))
            .unwrap();
        let merged = merged(dir.path()).unwrap().unwrap();
        assert!(merged.len() > 1000 && merged.len() < 32 << 20, "{} bytes", merged.len());
    }
}
