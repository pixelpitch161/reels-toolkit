//! LAST TRY, HONEST, drawn.

use bf_core::event::Event;

use super::act::Act;

/// It.
#[derive(Clone, Debug, Default)]
pub(super) struct Last;

impl Act for Last {
    fn read(&mut self, _e: &Event) {}
}
