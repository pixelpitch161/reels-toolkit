//! OLÉ! (`bf_sim::brain::baritone`) in the picture: the cape, the temper, the gallop, the crash, the roses on the floor.

use bf_core::event::Event;

use super::act::{Act, Scene};
use super::wear::Costume;

/// What the picture keeps of it.
#[derive(Default)]
pub(super) struct Ole {}

impl Act for Ole {
    fn read(&mut self, _e: &Event) {}
}

impl Ole {
    /// What the enemy wears between the moves and during a pass.
    pub(super) fn wears(&self, s: &Scene<'_>) -> Costume {
        Costume {
            bell: s.pose.bell,
            ..Costume::default()
        }
    }
}
