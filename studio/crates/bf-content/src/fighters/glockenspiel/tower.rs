//! RING THE BELL (`bf_sim::brain::glockenspiel::tower`) in the picture.

use bf_picture::ring::PictureCtx;

use super::scene::Scene;

/// Every RING THE BELL of a fight, read off its events.
#[derive(Clone, Debug, Default)]
pub(super) struct Tower {}

impl Tower {
    /// The events of fighter `k`.
    pub fn read(_p: &PictureCtx, _k: usize) -> Tower {
        Tower::default()
    }
}

impl Scene for Tower {}
