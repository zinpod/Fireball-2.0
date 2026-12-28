//! Where the user's files live: each from its environment variable, else
//! the default.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::folders;
use crate::policy::ensure_outside_repo;

#[derive(Debug, Default, Clone)]
pub struct Config {
    /// The user's dump of the title (`FIREBALL_GAME_DIR`).
    pub game_dir: Option<PathBuf>,
    /// Root for all derived data (`FIREBALL_CACHE_DIR`). Always outside the
    /// repository.
    pub cache_dir: PathBuf,
    /// What titles write and must keep, persistent local storage
    /// (`FIREBALL_DATA_DIR`). Never inside the cache, which may be deleted at
    /// any time.
    pub data_dir: PathBuf,
}

impl Config {
    /// Loads configuration from the environment.
    pub fn load() -> Result<Self> {
        let env_path = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let cache_dir = env_path("LARP_CACHE_DIR").map_or_else(|| default_dir("cache"), Ok)?;
        let data_dir = env_path("LARP_DATA_DIR").map_or_else(|| default_dir("data"), Ok)?;
        Ok(Config { game_dir: env_path("LARP_GAME_DIR"), cache_dir, data_dir })
    }

    /// Returns `<cache>/<sub>`, creating it, after checking that it is outside the source tree.
    pub fn cache_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.cache_dir, sub)
    }

    /// Returns `<data>/<sub>`, creating it, after checking that it is outside the source tree.
    pub fn data_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.data_dir, sub)
    }
}

fn subdir(root: &Path, sub: &str) -> Result<PathBuf> {
    let dir = root.join(sub);
    ensure_outside_repo(&dir)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    Ok(dir)
}

/// The folder of the user's files in `%LOCALAPPDATA%`. Not plain `Fireball`: that is where the
/// installer puts the program, and a `data` folder beside the program means a portable install.
pub const FOLDER: &str = "Fireball Data";
/// Its name up to 0.9.6. Other programs of the same family use that folder too, so nothing is
/// taken out of it.
pub const OLDER_FOLDER: &str = "larp";

/// `<name>` beside the running executable when that folder already exists
/// (a portable install keeps `data` and `cache` there), else
/// `%LOCALAPPDATA%/Fireball Data/<name>` (elsewhere the XDG or home cache).
/// Saves still only in the older folder are used from there. The cache starts anew.
fn default_dir(name: &str) -> Result<PathBuf> {
    if let Some(dir) = beside_exe(name) {
        return Ok(dir);
    }
    let base = user_dir(|key| std::env::var_os(key))?;
    let new = base.join(FOLDER).join(name);
    Ok(if name == "data" { folders::pick(&base.join(OLDER_FOLDER).join(name), &new) } else { new })
}

fn beside_exe(name: &str) -> Option<PathBuf> {
    portable_dir(std::env::current_exe().ok()?.parent()?, name)
}

/// Copies saves and settings from the older default folder, once, when the default folder is
/// the one in use. The error is for the user: the older folder is then still in use.
pub fn move_older_data() -> Result<(), String> {
    let chosen = std::env::var_os("LARP_DATA_DIR").is_some_and(|dir| !dir.is_empty());
    if chosen || beside_exe("data").is_some() {
        return Ok(());
    }
    let Ok(base) = user_dir(|key| std::env::var_os(key)) else { return Ok(()) };
    folders::copy(&base.join(OLDER_FOLDER).join("data"), &base.join(FOLDER).join("data"))
}

fn user_dir(var: impl Fn(&str) -> Option<OsString>) -> Result<PathBuf> {
    // An empty base would put user data in the current working directory.
    let var = |key| var(key).filter(|value| !value.is_empty());
    var("LOCALAPPDATA")
        .or_else(|| var("XDG_CACHE_HOME"))
        .map(PathBuf::from)
        .or_else(|| var("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .context("cannot determine a user directory; set FIREBALL_CACHE_DIR and FIREBALL_DATA_DIR")
}

/// `<dir>/<name>` when it is an existing folder outside the source tree.
/// A build run from the repository never picks up a folder inside it.
fn portable_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    let candidate = dir.join(name);
    (candidate.is_dir() && ensure_outside_repo(&candidate).is_ok()).then_some(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::Scratch;

    fn dir(vars: &[(&str, &str)]) -> Option<PathBuf> {
        let var = |k: &str| {
            vars.iter()
                .find(|(name, _)| *name == k)
                .map(|(_, v)| OsString::from(v))
        };
        user_dir(var).ok()
    }

    #[test]
    fn the_default_directory_is_the_first_base_that_is_set() {
        let all = [
            ("HOME", "/home/u"),
            ("XDG_CACHE_HOME", "/xdg"),
            ("LOCALAPPDATA", "/local"),
        ];
        assert_eq!(
            dir(&all).unwrap(),
            Path::new("/local")
        );
        assert_eq!(
            dir(&all[..2]).unwrap(),
            Path::new("/xdg")
        );
        assert_eq!(
            dir(&all[..1]).unwrap(),
            Path::new("/home/u")
                .join(".cache")
        );
        assert_eq!(dir(&[]), None);
    }

    #[test]
    fn an_empty_base_is_read_as_unset() {
        // An empty value would otherwise make the directory relative to
        // wherever the program was started.
        assert_eq!(
            dir(&[
                ("LOCALAPPDATA", ""),
                ("XDG_CACHE_HOME", ""),
                ("HOME", "/home/u")
            ])
            .unwrap(),
            Path::new("/home/u")
                .join(".cache")
        );
        assert_eq!(dir(&[("XDG_CACHE_HOME", "")]), None);
        assert_eq!(dir(&[("HOME", "")]), None);
    }

    #[test]
    fn portable_dir_uses_an_existing_folder_beside_the_executable() {
        let install = Scratch::new("existing");
        std::fs::create_dir(install.0.join("data")).unwrap();

        assert_eq!(
            portable_dir(&install.0, "data"),
            Some(install.0.join("data"))
        );
        assert_eq!(
            portable_dir(&install.0, "cache"),
            None,
            "a missing folder falls back to the default"
        );
    }

    #[test]
    fn portable_dir_ignores_a_file_with_the_folder_name() {
        let install = Scratch::new("file");
        std::fs::write(install.0.join("cache"), b"").unwrap();

        assert_eq!(portable_dir(&install.0, "cache"), None);
    }

    #[test]
    fn portable_dir_never_picks_a_folder_inside_the_source_tree() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        // `crates` always exists in the workspace; it stands in for a `data`
        // folder next to a binary built into the checkout.
        assert_eq!(portable_dir(&root, "crates"), None);
    }
}
