//! The To post list and the post panel as the state keeps them (Task 13): copy and show-file actions, replies.

use crate::model::history::History;
use crate::model::library::LibraryEntry;

/// The history rows of videos still to post: a folder on disk and not ticked Uploaded, newest first. Task 13 fills
/// this in (its test `to_post_lists_unticked_videos_newest_first`); until then it lists nothing.
pub fn to_post(_history: &History, _library: &[LibraryEntry]) -> Vec<u64> {
    Vec::new()
}
