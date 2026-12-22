//! COUNTING SHEEP, drawn.

use bf_core::event::Event;

use super::act::Act;

/// COUNTING SHEEP.
#[derive(Clone, Debug, Default)]
pub(super) struct Sheep {}

impl Act for Sheep {
    fn read(&mut self, e: &Event) {
        let _ = e;
    }
}
