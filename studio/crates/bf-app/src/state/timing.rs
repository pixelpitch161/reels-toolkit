//! When held videos may start, the PC's idle time and keeping the PC awake while a run works (UR3).
//!
//! Built in Task 6 of the autopilot plan; until then nothing is held back and the PC is never kept awake.

use std::sync::Arc;

use super::{AppState, Effect};

/// How the state reads the PC's idle time: seconds since the last mouse or key anywhere on the PC, `None` when the
/// PC does not say.
#[derive(Clone)]
pub struct Idle(pub Arc<dyn Fn() -> Option<u64> + Send + Sync>);

impl Idle {
    /// The PC's own reading (`platform::idle_seconds`).
    pub fn system() -> Idle {
        Idle(Arc::new(crate::platform::idle_seconds))
    }

    /// Always this reading (tests, and a PC that does not say).
    pub fn fixed(seconds: Option<u64>) -> Idle {
        Idle(Arc::new(move || seconds))
    }
}

impl std::fmt::Debug for Idle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Idle").field(&(self.0)()).finish()
    }
}

/// What timing keeps beside the view: the idle reading (more in Task 6).
#[derive(Debug)]
pub(crate) struct Timing {
    pub(crate) idle: Idle,
}

impl Default for Timing {
    fn default() -> Timing {
        Timing {
            idle: Idle::fixed(None),
        }
    }
}

impl AppState {
    /// After every action and event, once a frame, from `poll_upkeep`: starts a held video whose time has come,
    /// keeps the PC awake while the run works.
    pub(crate) fn timing_tick(&mut self, _fx: &mut Vec<Effect>) {}

    /// How the PC's idle time is read from now on.
    pub fn set_idle(&mut self, idle: Idle) {
        self.timing.idle = idle;
    }

    /// Seconds since the last mouse or key anywhere on the PC; `None` when the PC does not say.
    #[expect(dead_code, reason = "timing reads it from the autopilot plan's Task 6")]
    pub(crate) fn idle_seconds(&self) -> Option<u64> {
        (self.timing.idle.0)()
    }
}
