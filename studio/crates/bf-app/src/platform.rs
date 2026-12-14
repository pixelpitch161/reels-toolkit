//! What the app asks of Windows itself for the autopilot (UR3): how long the PC has been idle, and keeping it from
//! sleeping while a run works. Nothing else in the app calls the system for these.
//!
//! The Windows calls come in Task 6 of the autopilot plan; until then the PC never says when it is idle and is
//! never kept awake.

/// Seconds since the last mouse or key anywhere on the PC; `None` when the PC does not say.
pub fn idle_seconds() -> Option<u64> {
    None
}

/// Keeps the PC from sleeping (true) or lets it sleep again (false). The screen may still turn off.
pub fn keep_awake(_on: bool) {}
