//! LOVE AT FIRST SIGHT (`bf_sim::brain::baritone::bull`) in the picture: a real bull, a wreath, two hearts and a long wet tongue.

use bf_core::event::Event;

use super::act::Act;

/// What the picture keeps of it.
#[derive(Default)]
pub(super) struct Love {}

impl Act for Love {
    fn read(&mut self, _e: &Event) {}
}
