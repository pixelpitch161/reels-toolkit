//! VIBE CHECK, drawn.

use bf_core::event::Event;

use super::act::Act;

/// VIBE CHECK.
#[derive(Clone, Debug, Default)]
pub(super) struct Plate {}

impl Act for Plate {
    fn read(&mut self, e: &Event) {
        let _ = e;
    }
}
