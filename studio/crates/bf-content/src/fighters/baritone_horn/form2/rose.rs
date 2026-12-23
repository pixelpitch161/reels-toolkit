//! THE ROSE (`bf_sim::brain::baritone::rose`) in the picture: the ring's own canvas pulled off its boards, a lump with horns, a bud and the bloom.

use bf_core::event::Event;

use super::act::Act;

/// What the picture keeps of it.
#[derive(Default)]
pub(super) struct Rose {}

impl Act for Rose {
    fn read(&mut self, _e: &Event) {}
}
