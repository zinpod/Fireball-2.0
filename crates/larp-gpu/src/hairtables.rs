//! Snapshot the hair's table uploads when recording the copy (#4932, larpcity/larp#3450).
//!
//! The title fills three small textures from buffers every frame: two of colours
//! and one of the strands' widths. Each character references rows whose positions can change as characters come and go. At
//! 30 fps the title can reuse the buffer before submission, so a deferred copy
//! can pair this frame's row indices with next frame's rows: hair of another
//! colour, or as thick as another character's.
//!
//! The descriptor tables of the hair resolve, and of the program that makes the
//! strands' vertices, identify the textures ([`note`]). Subsequent uploads to
//! any of them are read at recording in `crate::list`.
//! `LARP_HAIR_WIDTHS_NOW=0` leaves the widths to the submission.

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use crate::descriptor::View;

/// The hair resolve's programs (`CS_ResolveToGBufferTiled_0` to `_7`).
const RESOLVE: [&str; 8] = [
    "1c8165626a581de4",
    "0ccc14877cbec21e",
    "a83a0864ccef9b67",
    "738350c1a01b713a",
    "d240837d597ce9d1",
    "f7fecc64e2b98ed5",
    "0c0380d9ec648626",
    "54bcc8478432ba15",
];
/// The program that makes the strands' vertices, with the table of widths.
const STRANDS: &str = "72f552f4553fb5f9";

/// Where a program's first table (root slot 0) holds the views of the three
/// textures, in bytes; none for one it does not read.
pub(crate) type ViewsAt = [Option<u64>; 3];

/// The resolve's: the two of colours.
const RESOLVE_VIEWS: ViewsAt = [Some(31 * 32), Some(32 * 32), None];
/// That of [`STRANDS`]: the widths.
const STRANDS_VIEWS: ViewsAt = [None, None, Some(30 * 32)];

/// The three textures, as the last program that reads them named them (0: none yet).
struct Tables([AtomicUsize; 3]);

static TABLES: Tables = Tables::new();

impl Tables {
    const fn new() -> Tables {
        Tables([const { AtomicUsize::new(0) }; 3])
    }

    fn note(&self, views: [Option<View>; 3]) {
        for (table, view) in self.0.iter().zip(views) {
            if let Some(View::Shader(resource, _)) = view {
                table.store(resource, Relaxed);
            }
        }
    }

    fn holds(&self, resource: usize) -> bool {
        resource != 0 && self.0.iter().any(|t| t.load(Relaxed) == resource)
    }

    /// The title released `resource`: a new object at its address is not a
    /// table until a resolve names it.
    fn forget(&self, resource: usize) {
        for table in &self.0 {
            if table.load(Relaxed) == resource {
                // A concurrent resolve may already have named a replacement.
                let _ = table.compare_exchange(resource, 0, Relaxed, Relaxed);
            }
        }
    }
}

fn widths() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        !std::env::var("LARP_HAIR_WIDTHS_NOW")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
    })
}

/// Where the compute program `hash` holds the tables' views, if it reads any.
pub(crate) fn views_at(hash: &str) -> Option<ViewsAt> {
    if hash == STRANDS {
        return widths().then_some(STRANDS_VIEWS);
    }
    RESOLVE.contains(&hash).then_some(RESOLVE_VIEWS)
}

/// A program runs with these views where [`views_at`] says.
pub(crate) fn note(views: [Option<View>; 3]) {
    TABLES.note(views);
}

/// The title released the object `resource` (`crate::resource`).
pub(crate) fn forget(resource: usize) {
    if resource != 0 {
        TABLES.forget(resource);
    }
}

/// Only uploads to a known table texture need a snapshot. A destination
/// described by a placed footprint is a buffer.
pub(crate) fn read_at_recording(footprint: bool, resource: usize) -> bool {
    let read = !footprint && TABLES.holds(resource);
    if read {
        static LOGGED: std::sync::Once = std::sync::Once::new();
        LOGGED.call_once(|| tracing::info!("hair tables: snapshotting their uploads at recording (#4932)"));
    }
    read
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_textures_the_last_resolve_named_are_tables() {
        let tables = Tables::new();
        // Before the first resolve none is, the null object neither.
        assert!(!tables.holds(0) && !tables.holds(0x10));
        tables.note([Some(View::Shader(0x10, None)), Some(View::Shader(0x20, None)), None]);
        assert!(tables.holds(0x10) && tables.holds(0x20) && !tables.holds(0x30));
        // A view that is missing or of another kind leaves the one known.
        tables.note([None, Some(View::Constant(0x30, 256)), None]);
        assert!(tables.holds(0x10) && tables.holds(0x20) && !tables.holds(0x30));
        // Made again by the title: the new one, and no longer the old.
        tables.note([Some(View::Shader(0x40, None)), None, None]);
        assert!(tables.holds(0x40) && !tables.holds(0x10));
    }

    #[test]
    fn a_released_table_is_forgotten_and_only_it() {
        let tables = Tables::new();
        tables.note([Some(View::Shader(0x10, None)), Some(View::Shader(0x20, None)), None]);
        tables.forget(0x10);
        assert!(!tables.holds(0x10) && tables.holds(0x20));
        // Another object released: the tables stay.
        tables.forget(0x30);
        assert!(tables.holds(0x20));
        // Named again by a later resolve: a table again.
        tables.note([Some(View::Shader(0x10, None)), None, None]);
        assert!(tables.holds(0x10) && tables.holds(0x20));
    }

    #[test]
    fn only_a_copy_into_a_table_texture_is_read_at_recording() {
        TABLES.note([Some(View::Shader(0x7a10, None)), Some(View::Shader(0x7a20, None)), None]);
        assert!(read_at_recording(false, 0x7a10) && read_at_recording(false, 0x7a20));
        // Into a buffer by footprint, or into any other texture: at the submission.
        assert!(!read_at_recording(true, 0x7a10));
        assert!(!read_at_recording(false, 0x7a30) && !read_at_recording(false, 0));
        forget(0x7a10);
        assert!(!read_at_recording(false, 0x7a10) && read_at_recording(false, 0x7a20));
        forget(0x7a20);
    }

    #[test]
    fn a_table_copy_keeps_the_rows_it_had_when_recorded() {
        // The title's buffer of this frame's rows, copied into the list's upload memory.
        let mut rows = vec![0x11u8; 64 * 4 * 150];
        let mut upload = vec![0u8; rows.len()];
        crate::host::fill_at_recording(upload.as_mut_ptr(), rows.as_ptr(), rows.len());
        // The title writes the next frame's rows there before the submission.
        rows.fill(0x22);
        assert!(upload.iter().all(|&b| b == 0x11), "the copy took the next frame's rows");
    }

    #[test]
    fn the_resolve_is_told_by_its_whole_hash() {
        assert!(RESOLVE.iter().all(|h| views_at(h) == Some(RESOLVE_VIEWS)));
        assert_eq!(views_at(STRANDS), Some(STRANDS_VIEWS));
        assert!(["1c81", "", "9a33a94e28209a2f"].iter().all(|h| views_at(h).is_none()));
    }

    #[test]
    fn the_widths_and_the_colours_stand_apart() {
        let tables = Tables::new();
        let shader = |at| Some(View::Shader(at, None));
        tables.note([shader(0x10), shader(0x20), None]);
        tables.note([None, None, shader(0x30)]);
        assert!([0x10, 0x20, 0x30].iter().all(|&t| tables.holds(t)));
        tables.note([shader(0x40), shader(0x50), None]);
        assert!([0x40, 0x50, 0x30].iter().all(|&t| tables.holds(t)) && !tables.holds(0x10));
        tables.forget(0x30);
        assert!(!tables.holds(0x30) && tables.holds(0x40));
    }
}
