//! BASS OBOE's standard attack, CLOSING TIME: stub.

use crate::fight::Fight;

/// What the clock remembers.
#[derive(Clone, Debug, Default)]
pub struct Closing {}

/// Whether the hands are between two loops: folded, or clapped shut on this very beat. A special starts only then.
pub fn between(f: &Fight, k: usize) -> bool {
    let _ = (f, k);
    true
}

/// The clock's beat (never during a special).
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    let _ = (f, k, kb);
}

/// The clock's step (also during a special, when it only folds its hands).
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let _ = (f, k, dt);
}
