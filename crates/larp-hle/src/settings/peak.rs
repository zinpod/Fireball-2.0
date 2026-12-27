//! The HDR peaks we put into the title's block, each with the title's own that it
//! stands for.
//!
//! The title's menu changes a copy of the current block, with our peak in it, and
//! the title has a settings file of its own. Where it saves ours, the next start
//! finds that as the title's, and a brighter display would stay at the peak of
//! the one before. So a file beside ours remembers them, and one read back stands
//! for the title's own. Whether the title saves them is not known: this holds
//! either way. A player who picks just such a number in the game's menu before
//! the world draws is not told apart from it.

use std::path::{Path, PathBuf};

/// More than the displays and choices a player goes through.
const MOST: usize = 32;

#[derive(Default)]
pub(super) struct Peak {
    path: PathBuf,
    /// Ours and the title's own, the newest last.
    known: Vec<(u32, u32)>,
    /// The same from the runs before. The title applies a preset before it has
    /// read its file, so what that first apply says does not count here.
    before: Vec<(u32, u32)>,
}

impl Peak {
    /// Of the settings file at `settings`.
    pub(super) fn load(settings: &Path) -> Self {
        let path = settings.with_file_name("hdr-peak.txt");
        let known: Vec<_> = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| {
                let (ours, own) = line.split_once(' ')?;
                Some((ours.parse().ok()?, own.trim().parse().ok()?))
            })
            .collect();
        Self { path, before: known.clone(), known }
    }

    /// The title's own peak that `was` stands for, if a run before put it in.
    pub(super) fn own(&self, was: f64) -> Option<f64> {
        self.before.iter().find(|(ours, _)| f64::from(*ours) == was).map(|&(_, own)| f64::from(own))
    }

    /// `given` goes into the title's block for its own peak, `own`.
    pub(super) fn put(&mut self, own: f64, given: f64, first: bool) {
        let [own, given] = [own, given].map(|n| n.round() as u32);
        let note = |known: &mut Vec<(u32, u32)>| {
            // What is the title's own now stands for no other, also where the
            // display caps it.
            known.retain(|&(ours, of)| ours != own && (ours != given || of == own));
            if given != own && !known.contains(&(given, own)) {
                known.push((given, own));
            }
            if known.len() > MOST {
                known.remove(0);
            }
        };
        if !first {
            note(&mut self.before);
        }
        let old = self.known.clone();
        note(&mut self.known);
        if self.known == old {
            return;
        }
        let text: String = self.known.iter().map(|(ours, own)| format!("{ours} {own}\n")).collect();
        if let Err(e) = std::fs::write(&self.path, text) {
            tracing::warn!("settings: the title's own HDR peak was not noted ({e})");
        }
    }
}
