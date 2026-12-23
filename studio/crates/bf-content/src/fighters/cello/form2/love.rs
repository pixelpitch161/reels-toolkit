//! LOVE AT FIRST SHOT, drawn.

use bf_core::event::Event;

use super::act::Act;

/// It.
#[derive(Clone, Debug, Default)]
pub(super) struct Love;

impl Act for Love {
    fn read(&mut self, _e: &Event) {}
}
