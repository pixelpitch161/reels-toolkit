//! THE LAST GRAIN in the picture: stub.

use bf_picture::ring::PictureCtx;

use super::part::Part;

/// THE LAST GRAIN, read off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Grain {}

impl Part for Grain {
    fn read(&mut self, p: &PictureCtx, k: usize) {
        let _ = (p, k);
    }
}
