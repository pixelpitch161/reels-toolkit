//! The request health book's file, `config/health.toml` (UF24): every pair's last health check, per app version.
//! It only saves work: a book that cannot be read starts empty, so each pair is checked again, and the next check
//! saves over the file.

use std::io;
use std::path::Path;

use super::{read_patiently, write_atomic};
use crate::model::Notice;
use crate::model::health::HealthBook;

/// What the notice says when the file is there but cannot be read.
pub const UNREADABLE: &str = "The request health file could not be read, so each request's health is checked again.";

/// Reads the book: an empty one and no notice when there is no file; an empty one and [`UNREADABLE`] when it
/// cannot be opened or understood.
pub fn load_health(path: &Path) -> (HealthBook, Option<Notice>) {
    let unreadable = || {
        Some(Notice {
            text: UNREADABLE.to_string(),
        })
    };
    let bytes = match read_patiently(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return (HealthBook::default(), None),
        Err(_) => return (HealthBook::default(), unreadable()),
    };
    match std::str::from_utf8(&bytes)
        .ok()
        .and_then(|text| toml::from_str(text).ok())
    {
        Some(book) => (book, None),
        None => (HealthBook::default(), unreadable()),
    }
}

/// Saves the book, all at once (`write_atomic`), making its folder if need be.
pub fn save_health(path: &Path, book: &HealthBook) -> io::Result<()> {
    let text = toml::to_string(book).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    write_atomic(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::health::HealthRow;
    use crate::store::TempRoot;

    fn book() -> HealthBook {
        HealthBook {
            rows: vec![HealthRow {
                pair: ["HORN".to_string(), "TROMBONE".to_string()],
                game: Default::default(),
                version: "1.25.0".to_string(),
                handicap: [0.72, 1.0],
                stats: crate::seam::sample::stats(),
                failed: None,
                checked: 1_765_500_000,
                fed: "34".to_string(),
                dive: None,
                shares: Vec::new(),
            }],
        }
    }

    #[test]
    fn health_round_trips() {
        let root = TempRoot::new("health");
        let path = root.paths().health();
        assert_eq!(
            load_health(&path),
            (HealthBook::default(), None),
            "no file: an empty book"
        );
        save_health(&path, &book()).unwrap();
        assert_eq!(load_health(&path), (book(), None));
    }

    #[test]
    fn an_unreadable_health_file_is_a_notice_and_an_empty_book() {
        let root = TempRoot::new("health-bad");
        let path = root.paths().health();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "rows = 5\n").unwrap();
        let (got, notice) = load_health(&path);
        assert_eq!(got, HealthBook::default());
        assert_eq!(notice.map(|n| n.text).as_deref(), Some(UNREADABLE));
    }
}
