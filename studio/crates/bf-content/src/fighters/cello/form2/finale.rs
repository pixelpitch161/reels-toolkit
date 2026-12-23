//! the end, drawn.

use bf_core::event::Event;

use super::act::Act;

/// It.
#[derive(Clone, Debug, Default)]
pub(super) struct Finale;

impl Act for Finale {
    fn read(&mut self, _e: &Event) {}
}
