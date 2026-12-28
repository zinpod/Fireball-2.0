//! Fireball launcher helpers for the Home and Saves pages.
use crate::{Config, Reply, reply};
use anyhow::{Context, bail};
use std::path::{Path, PathBuf};

/// The title's folder in the data directory, and the file in it the core leaves when a run loses
/// the graphics card (`larp_gpu::dlssfg::card_loss_marker`). The next start reads and removes it.
const TITLE_DIR: &str = "7952987A";
const CARD_LOST: &str = "card-lost.txt";

fn safe_start(data_dir: &Path) -> bool {
    !data_dir.as_os_str().is_empty() && data_dir.join(TITLE_DIR).join(CARD_LOST).is_file()
}

/// Whether the next start leaves frame generation off once. Only looks; the core uses up the note.
#[tauri::command]
pub(crate) fn safe_start_pending(config: Config) -> bool {
    safe_start(&config.paths.data_dir)
}

/// The folder holding the game files. The game path may name the folder or a file inside it.
fn game_folder(config: &Config) -> Option<PathBuf> {
    let path = &config.paths.game_dir;
    if path.as_os_str().is_empty() || !path.is_absolute() {
        return None;
    }
    if path.is_dir() {
        Some(path.clone())
    } else {
        path.parent().filter(|dir| dir.is_dir()).map(Path::to_owned)
    }
}

/// Open the Fireball install folder or the game folder in Explorer.
#[tauri::command]
pub(crate) fn open_install_folder(config: Config, which: String) -> Reply<()> {
    reply((|| {
        let dir = match which.as_str() {
            "game" => game_folder(&config).context("Choose your game folder first.")?,
            "fireball" => {
                let exe = std::env::current_exe().context("Could not find the Fireball folder.")?;
                exe.parent()
                    .context("Could not find the Fireball folder.")?
                    .to_owned()
            }
            _ => bail!("Unknown folder"),
        };
        crate::open_directory(&dir)
    })())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_card_note_makes_the_next_start_a_safe_one() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!safe_start(dir.path()));
        assert!(!safe_start(Path::new("")));
        std::fs::create_dir(dir.path().join(TITLE_DIR)).unwrap();
        assert!(!safe_start(dir.path()));
        let note = dir.path().join(TITLE_DIR).join(CARD_LOST);
        std::fs::write(&note, "device removed").unwrap();
        assert!(safe_start(dir.path()));
        assert!(note.is_file(), "the core reads it, so the launcher leaves it there");
    }
}
