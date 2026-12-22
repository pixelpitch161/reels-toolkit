//! HAPPY RETURNS in the picture: stub.

use bf_picture::ring::PictureCtx;

use super::part::Part;

/// HAPPY RETURNS, read off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Returns {}

impl Part for Returns {
    fn read(&mut self, p: &PictureCtx, k: usize) {
        let _ = (p, k);
    }
}
