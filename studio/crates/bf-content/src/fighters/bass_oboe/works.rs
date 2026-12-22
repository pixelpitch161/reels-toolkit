//! THE WORKS in the picture: stub.

use bf_picture::ring::PictureCtx;

use super::part::Part;

/// THE WORKS, read off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Works {}

impl Part for Works {
    fn read(&mut self, p: &PictureCtx, k: usize) {
        let _ = (p, k);
    }
}
