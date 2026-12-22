//! The enemy's age in the picture (its beard, its glass, the dust, its end at a hundred): stub.

use bf_picture::ring::PictureCtx;

use super::part::Part;

/// The enemy's age, read off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Age {}

impl Part for Age {
    fn read(&mut self, p: &PictureCtx, k: usize) {
        let _ = (p, k);
    }
}
