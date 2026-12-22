//! SLEEPWALK, drawn.

use bf_core::event::Event;

use super::act::Act;

/// SLEEPWALK.
#[derive(Clone, Debug, Default)]
pub(super) struct Road {}

impl Act for Road {
    fn read(&mut self, e: &Event) {
        let _ = e;
    }
}
