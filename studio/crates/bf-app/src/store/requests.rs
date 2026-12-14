//! The saved copy of the fight request list, `config/requests.json` (UF1): the last good list fetched from the
//! request branch, so the desk shows it at the next start before (or without) a fetch. It is only a copy: a file
//! that cannot be read is left for the next good fetch to replace, with no notice.

use std::io;
use std::path::Path;
use std::time::UNIX_EPOCH;

use super::write_atomic;

/// The saved list and when it was saved (seconds since 1970 UTC; 0 when the PC does not say), or `None` when there
/// is none that can be read as text.
pub fn load_requests(path: &Path) -> Option<(String, u64)> {
    let text = std::fs::read_to_string(path).ok()?;
    let saved = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    Some((text, saved))
}

/// Saves `json` as the list, all at once (`write_atomic`).
pub fn save_requests(path: &Path, json: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    write_atomic(path, json.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::TempRoot;

    #[test]
    fn the_list_is_saved_and_read_back() {
        let root = TempRoot::new("requests");
        let path = root.paths().requests();
        assert_eq!(load_requests(&path), None, "none saved yet");
        save_requests(&path, "{\"requests\":[]}").unwrap();
        let (text, saved) = load_requests(&path).unwrap();
        assert_eq!(text, "{\"requests\":[]}");
        assert!(saved > 1_700_000_000, "{saved}");
        save_requests(&path, "{\"requests\":[1]}").unwrap();
        assert_eq!(load_requests(&path).unwrap().0, "{\"requests\":[1]}");
    }
}
