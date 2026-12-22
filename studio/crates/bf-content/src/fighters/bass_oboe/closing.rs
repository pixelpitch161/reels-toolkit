//! CLOSING TIME in the picture: stub.

use bf_picture::ring::PictureCtx;

use super::part::Part;

/// The clock's loops, read off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Closing {}

impl Part for Closing {
    fn read(&mut self, p: &PictureCtx, k: usize) {
        let _ = (p, k);
    }
}
