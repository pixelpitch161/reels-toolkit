//! POINT TAKEN (`bf_sim::brain::baritone::fence`) in the picture: a red plank fence behind the cape, and a plank for a propeller.

use bf_core::event::Event;

use super::act::Act;

/// What the picture keeps of it.
#[derive(Default)]
pub(super) struct Fence {}

impl Act for Fence {
    fn read(&mut self, _e: &Event) {}
}
