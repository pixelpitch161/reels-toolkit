//! STUB of `board.rs`: what the goose takes off the screen itself.

use bf_picture::ring::PictureCtx;

/// Everything it takes off the score board and out of the words, worked out once.
#[derive(Clone, Debug, Default)]
pub(super) struct Board {}

impl Board {
    /// Reads it from the fight's events; `k` is the goose's side.
    pub fn read(p: &PictureCtx, k: usize) -> Board {
        let _ = (p, k);
        Board {}
    }
}
