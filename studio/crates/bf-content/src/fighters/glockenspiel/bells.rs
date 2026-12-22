//! MAGIC BELLS (`bf_sim::brain::glockenspiel::bells`) in the picture.

use bf_picture::ring::PictureCtx;

use super::scene::Scene;

/// Every MAGIC BELLS of a fight, read off its events.
#[derive(Clone, Debug, Default)]
pub(super) struct Bells {}

impl Bells {
    /// The events of fighter `k`.
    pub fn read(_p: &PictureCtx, _k: usize) -> Bells {
        Bells::default()
    }
}

impl Scene for Bells {}
