//! JOUST (`bf_sim::brain::glockenspiel::joust`) in the picture.

use bf_picture::ring::PictureCtx;

use super::scene::Scene;

/// Every JOUST of a fight, read off its events.
#[derive(Clone, Debug, Default)]
pub(super) struct Joust {}

impl Joust {
    /// The events of fighter `k`.
    pub fn read(_p: &PictureCtx, _k: usize) -> Joust {
        Joust::default()
    }
}

impl Scene for Joust {}
