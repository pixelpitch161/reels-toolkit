//! The user's own stages, `config/stages.toml`: every stage kept in the stage builder, and the stage menu's "Surprise me
//! for every new fight".
//!
//! A file that cannot be read starts empty with [`UNREADABLE`]. It is left where it is and marked unread, so the writer
//! moves it aside as `stages.unread-N.toml` before the first save writes over it, as it does for the settings, the queue
//! and the history (ruling M2-R9).

use std::io;
use std::path::Path;

use super::{clear_unread, mark_unread, next_aside_name, read_patiently, write_atomic};
use crate::model::Notice;
use crate::model::stages::StageBook;

/// What the notice says when the file is there but cannot be read.
pub const UNREADABLE: &str = "The file with your own stages could not be read, so none of them are shown.";

/// Reads the stages: none and no notice when there is no file; none and [`UNREADABLE`] when it cannot be opened or
/// understood, the file then marked unread and the notice naming the copy the first save keeps.
pub fn load_stages(path: &Path) -> (StageBook, Option<Notice>) {
    let unreadable = || {
        mark_unread(path);
        let text = format!(
            "{UNREADABLE} If you save a stage first, the old file is kept as {}.",
            next_aside_name(path, "unread")
        );
        (StageBook::default(), Some(Notice { text }))
    };
    let bytes = match read_patiently(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            clear_unread(path);
            return (StageBook::default(), None);
        }
        Err(_) => return unreadable(),
    };
    match std::str::from_utf8(&bytes)
        .ok()
        .and_then(|text| toml::from_str(text).ok())
    {
        Some(book) => {
            clear_unread(path);
            (book, None)
        }
        None => unreadable(),
    }
}

/// Saves the stages, all at once (`write_atomic`), making its folder if need be.
pub fn save_stages(path: &Path, book: &StageBook) -> io::Result<()> {
    let text = toml::to_string(book).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    write_atomic(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::TempRoot;

    fn book() -> StageBook {
        let mut book = StageBook {
            surprise: true,
            ..StageBook::default()
        };
        let rows = ["####", "#..#", "#==#", "####"].map(String::from).to_vec();
        book.keep("Ring", rows, None);
        book
    }

    #[test]
    fn stages_survive_a_restart() {
        let root = TempRoot::new("stages");
        let path = root.paths().stages();
        assert_eq!(load_stages(&path), (StageBook::default(), None), "no file: no stages");
        let writer = crate::store::Writer::start(root.paths());
        writer.stages(&book());
        writer.flush();
        assert!(writer.problems().is_empty(), "{:?}", writer.problems());
        assert_eq!(load_stages(&path), (book(), None));
    }

    /// Somebody built these: a file this version can't read is never written over.
    #[test]
    fn a_file_that_cannot_be_read_is_kept() {
        let root = TempRoot::new("stages-bad");
        let paths = root.paths();
        std::fs::create_dir_all(&paths.config).unwrap();
        std::fs::write(paths.stages(), "stages = 5\n").unwrap();
        let (got, notice) = load_stages(&paths.stages());
        assert_eq!(got, StageBook::default());
        let text = notice.unwrap().text;
        assert!(
            text.starts_with(UNREADABLE) && text.contains("stages.unread-1.toml"),
            "{text}"
        );
        let writer = crate::store::Writer::start(paths.clone());
        writer.stages(&book());
        writer.flush();
        assert!(writer.problems().is_empty(), "{:?}", writer.problems());
        let kept = std::fs::read_to_string(paths.config.join("stages.unread-1.toml")).unwrap();
        assert_eq!(kept, "stages = 5\n");
        assert_eq!(load_stages(&paths.stages()), (book(), None));
    }
}
