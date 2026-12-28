//! Moves a player's files from a folder with an older name to its Fireball name, once.
//!
//! Saves and settings are copied: every file is compared with its original before the new
//! folder appears under its name, and the original stays. The copy is made beside the new
//! folder and renamed into place, so a new folder that exists is always whole.
//!
//! Nothing is remembered: [`pick`] looks at what is on the disk. A copy that failed leaves no
//! new folder, so the old one stays in use and the next start tries again. Once the new folder
//! holds anything it is the one in use, and the two are never merged.
//!
//! The launcher includes this file too, so it uses nothing but the standard library.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// Whether `dir` is a folder with something in it. One that cannot be read counts as filled:
/// it may hold saves.
fn filled(dir: &Path) -> bool {
    match fs::read_dir(dir) {
        Ok(mut entries) => entries.next().is_some(),
        Err(_) => dir.is_dir(),
    }
}

/// The folder in use: `new`, unless only `old` holds anything.
pub fn pick(old: &Path, new: &Path) -> PathBuf {
    if !filled(new) && filled(old) { old.to_owned() } else { new.to_owned() }
}

/// Whether `old` still has to be moved to `new`. A linked `old` is a place its owner chose
/// and is used where it is.
fn waiting(old: &Path, new: &Path) -> bool {
    pick(old, new) == old && !old.is_symlink()
}

/// Copies `old` to `new` when `new` holds nothing yet. The error says which folder is used.
pub fn copy(old: &Path, new: &Path) -> Result<(), String> {
    copy_with(old, new, &|from, to| fs::copy(from, to).map(drop))
}

fn copy_with(
    old: &Path,
    new: &Path,
    file: &dyn Fn(&Path, &Path) -> io::Result<()>,
) -> Result<(), String> {
    if !waiting(old, new) {
        return Ok(());
    }
    let staged = staged(new);
    let result = (|| {
        if let Some(parent) = new.parent() {
            fs::create_dir_all(parent)?;
        }
        // Left by a start that was cut off.
        match fs::remove_dir_all(&staged) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        copy_tree(old, &staged, file)?;
        if !same_tree(old, &staged)? {
            return Err(io::Error::other("the copy does not match the original"));
        }
        publish(&staged, new)
    })();
    result.map_err(|e| {
        let _ = fs::remove_dir_all(&staged);
        format!(
            "Could not copy {} to {}: {e}. Fireball keeps using the old folder and tries again at the next start.",
            old.display(),
            new.display()
        )
    })
}

/// Renames `old` to `new` when `new` holds nothing yet, and leaves a link under the old name
/// for older versions and for paths written down elsewhere. For what can be made again but is
/// slow to: the shader cache and the Proton or Wine prefix.
#[cfg(unix)]
pub fn rename(old: &Path, new: &Path) -> Result<(), String> {
    if !waiting(old, new) {
        return Ok(());
    }
    (|| {
        if let Some(parent) = new.parent() {
            fs::create_dir_all(parent)?;
        }
        publish(old, new)
    })()
    .map_err(|e| {
        format!(
            "Could not rename {} to {}: {e}. Fireball keeps using the old folder.",
            old.display(),
            new.display()
        )
    })?;
    // Only a convenience: the new folder is in place without it.
    let _ = std::os::unix::fs::symlink(new, old);
    Ok(())
}

/// The name the copy has until it is whole.
fn staged(new: &Path) -> PathBuf {
    let mut name = new.file_name().unwrap_or_default().to_owned();
    name.push(".moving");
    new.with_file_name(name)
}

/// Gives `from` the name `new`, which may exist only as an empty folder.
fn publish(from: &Path, new: &Path) -> io::Result<()> {
    match fs::remove_dir(new) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    fs::rename(from, new)
}

fn copy_tree(
    from: &Path,
    to: &Path,
    file: &dyn Fn(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&source, &target, file)?;
        } else if kind.is_file() {
            file(&source, &target)?;
            finish(&source, &target)?;
        } else {
            copy_link(&source, &target)?;
        }
    }
    Ok(())
}

/// Keeps the time of the original and waits until the copy is on the disk. A read-only
/// file does not open for this; its content is still compared.
fn finish(source: &Path, target: &Path) -> io::Result<()> {
    if let Ok(copy) = File::options().write(true).open(target) {
        if let Ok(time) = fs::metadata(source).and_then(|meta| meta.modified()) {
            let _ = copy.set_modified(time);
        }
        copy.sync_all()?;
    }
    Ok(())
}

#[cfg(unix)]
fn copy_link(source: &Path, target: &Path) -> io::Result<()> {
    if !source.is_symlink() {
        return Err(unexpected(source));
    }
    std::os::unix::fs::symlink(fs::read_link(source)?, target)
}

#[cfg(not(unix))]
fn copy_link(source: &Path, _: &Path) -> io::Result<()> {
    Err(unexpected(source))
}

fn unexpected(path: &Path) -> io::Error {
    io::Error::other(format!("{} is not a plain file or folder", path.display()))
}

/// Whether both folders hold the same names with the same content.
fn same_tree(a: &Path, b: &Path) -> io::Result<bool> {
    let names = |dir: &Path| -> io::Result<Vec<_>> {
        let mut names = fs::read_dir(dir)?
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect::<io::Result<Vec<_>>>()?;
        names.sort();
        Ok(names)
    };
    let list = names(a)?;
    if list != names(b)? {
        return Ok(false);
    }
    for name in list {
        let (a, b) = (a.join(&name), b.join(&name));
        let (kind_a, kind_b) = (fs::symlink_metadata(&a)?.file_type(), fs::symlink_metadata(&b)?.file_type());
        let same = kind_a == kind_b
            && if kind_a.is_dir() {
                same_tree(&a, &b)?
            } else if kind_a.is_file() {
                same_file(&a, &b)?
            } else {
                fs::read_link(&a)? == fs::read_link(&b)?
            };
        if !same {
            return Ok(false);
        }
    }
    Ok(true)
}

fn same_file(a: &Path, b: &Path) -> io::Result<bool> {
    const PIECE: u64 = 1 << 20;
    let (mut a, mut b) = (File::open(a)?, File::open(b)?);
    let (mut left, mut right) = (Vec::new(), Vec::new());
    loop {
        left.clear();
        right.clear();
        a.by_ref().take(PIECE).read_to_end(&mut left)?;
        b.by_ref().take(PIECE).read_to_end(&mut right)?;
        if left != right {
            return Ok(false);
        }
        if left.is_empty() {
            return Ok(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir()
                .join(format!("fireball-folders-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir(&root).unwrap();
            Self(root)
        }
        fn old(&self) -> PathBuf {
            self.0.join("older/data")
        }
        fn new_dir(&self) -> PathBuf {
            self.0.join("fireball/data")
        }
        fn write(&self, dir: &Path, name: &str, text: &str) {
            let file = dir.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        fn with_saves(name: &str) -> Self {
            let place = Self::new(name);
            place.write(&place.old(), "7952987A/saves/slot1", "story");
            place.write(&place.old(), "7952987A/settings.ini", "hdr = on");
            fs::create_dir(place.old().join("empty")).unwrap();
            place
        }
        fn picked(&self) -> PathBuf {
            pick(&self.old(), &self.new_dir())
        }
        /// Neither a half-made copy nor a folder under the new name is left.
        fn untouched(&self) {
            assert!(!staged(&self.new_dir()).exists());
            assert!(!self.new_dir().exists());
            assert_eq!(self.picked(), self.old());
            assert_eq!(fs::read(self.old().join("7952987A/saves/slot1")).unwrap(), b"story");
            assert_eq!(fs::read(self.old().join("7952987A/settings.ini")).unwrap(), b"hdr = on");
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_new_player_gets_the_new_folder_and_nothing_is_made() {
        let place = Place::new("none");
        copy(&place.old(), &place.new_dir()).unwrap();
        assert_eq!(place.picked(), place.new_dir());
        assert!(!place.0.join("fireball").exists());
    }

    #[test]
    fn an_old_folder_is_copied_whole_and_stays() {
        let place = Place::with_saves("old");
        let time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        let slot = "7952987A/saves/slot1";
        File::options().write(true).open(place.old().join(slot)).unwrap().set_modified(time).unwrap();
        // An empty new folder does not count as one in use.
        fs::create_dir_all(place.new_dir()).unwrap();
        copy(&place.old(), &place.new_dir()).unwrap();
        assert_eq!(place.picked(), place.new_dir());
        assert!(same_tree(&place.old(), &place.new_dir()).unwrap());
        assert!(place.new_dir().join("empty").is_dir());
        assert_eq!(fs::metadata(place.new_dir().join(slot)).unwrap().modified().unwrap(), time);
        assert!(!staged(&place.new_dir()).exists());
    }

    #[test]
    fn two_filled_folders_are_never_merged() {
        let place = Place::with_saves("both");
        place.write(&place.new_dir(), "7952987A/saves/slot1", "newer story");
        copy(&place.old(), &place.new_dir()).unwrap();
        assert_eq!(place.picked(), place.new_dir());
        assert_eq!(fs::read(place.new_dir().join("7952987A/saves/slot1")).unwrap(), b"newer story");
        assert!(!place.new_dir().join("7952987A/settings.ini").exists());
        assert_eq!(fs::read(place.old().join("7952987A/saves/slot1")).unwrap(), b"story");
    }

    #[test]
    fn a_full_disk_keeps_the_old_folder_in_use_until_a_later_start() {
        let place = Place::with_saves("full");
        let copied = Cell::new(0);
        let error = copy_with(&place.old(), &place.new_dir(), &|from, to| {
            if copied.replace(copied.get() + 1) == 1 {
                fs::write(to, "st")?;
                return Err(io::ErrorKind::StorageFull.into());
            }
            fs::copy(from, to).map(drop)
        })
        .unwrap_err();
        assert!(error.contains("keeps using the old folder"), "{error}");
        assert_eq!(copied.get(), 2);
        place.untouched();
        copy(&place.old(), &place.new_dir()).unwrap();
        assert_eq!(place.picked(), place.new_dir());
    }

    #[test]
    fn a_copy_that_differs_is_thrown_away() {
        let place = Place::with_saves("differs");
        copy_with(&place.old(), &place.new_dir(), &|_, to| fs::write(to, "stor")).unwrap_err();
        place.untouched();
    }

    #[test]
    fn a_save_written_during_the_copy_is_noticed() {
        let place = Place::with_saves("written");
        let slot = place.old().join("7952987A/saves/slot1");
        copy_with(&place.old(), &place.new_dir(), &|from, to| {
            fs::copy(from, to)?;
            if from == slot { fs::write(from, "later story") } else { Ok(()) }
        })
        .unwrap_err();
        assert_eq!(place.picked(), place.old());
        assert!(!staged(&place.new_dir()).exists() && !place.new_dir().exists());
        assert_eq!(fs::read(slot).unwrap(), b"later story");
    }

    #[test]
    fn a_copy_cut_off_earlier_is_made_again() {
        let place = Place::with_saves("cut");
        place.write(&staged(&place.new_dir()), "7952987A/saves/slot1", "st");
        assert_eq!(place.picked(), place.old());
        copy(&place.old(), &place.new_dir()).unwrap();
        assert!(same_tree(&place.old(), &place.new_dir()).unwrap());
    }

    #[test]
    fn a_file_in_the_way_keeps_the_old_folder() {
        let place = Place::with_saves("blocked");
        place.write(&place.0, "fireball", "not a folder");
        copy(&place.old(), &place.new_dir()).unwrap_err();
        assert_eq!(place.picked(), place.old());
    }

    #[cfg(unix)]
    #[test]
    fn links_inside_are_kept_and_a_linked_folder_is_used_where_it_is() {
        let place = Place::with_saves("links");
        std::os::unix::fs::symlink("saves", place.old().join("7952987A/link")).unwrap();
        copy(&place.old(), &place.new_dir()).unwrap();
        assert_eq!(
            fs::read_link(place.new_dir().join("7952987A/link")).unwrap(),
            Path::new("saves")
        );

        let place = Place::with_saves("linked");
        let real = place.0.join("other drive");
        fs::rename(place.old(), &real).unwrap();
        std::os::unix::fs::symlink(&real, place.old()).unwrap();
        copy(&place.old(), &place.new_dir()).unwrap();
        rename(&place.old(), &place.new_dir()).unwrap();
        assert_eq!(place.picked(), place.old());
        assert!(place.old().is_symlink() && !place.new_dir().exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_renamed_folder_still_opens_under_its_old_name() {
        let place = Place::with_saves("rename");
        rename(&place.old(), &place.new_dir()).unwrap();
        assert_eq!(place.picked(), place.new_dir());
        assert!(place.old().is_symlink());
        assert_eq!(fs::read(place.old().join("7952987A/saves/slot1")).unwrap(), b"story");
        // Again: nothing left to do.
        rename(&place.old(), &place.new_dir()).unwrap();
        assert!(!place.new_dir().is_symlink());
    }
}
