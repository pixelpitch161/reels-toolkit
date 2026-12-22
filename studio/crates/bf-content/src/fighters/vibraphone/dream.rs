//! SWEET DREAMS, drawn.

use bf_core::event::Event;

use super::act::Act;

/// SWEET DREAMS.
#[derive(Clone, Debug, Default)]
pub(super) struct Dream {}

impl Act for Dream {
    fn read(&mut self, e: &Event) {
        let _ = e;
    }
}
