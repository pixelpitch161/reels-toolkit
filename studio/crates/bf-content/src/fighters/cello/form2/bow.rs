//! TAKE A BOW, drawn.

use bf_core::event::Event;

use super::act::Act;

/// It.
#[derive(Clone, Debug, Default)]
pub(super) struct Bows;

impl Act for Bows {
    fn read(&mut self, _e: &Event) {}
}
