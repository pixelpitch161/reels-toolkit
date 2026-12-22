//! BASS OBOE's low-HP special, THE LAST GRAIN: stub.

use crate::fight::Fight;

/// A THE LAST GRAIN under way.
#[derive(Clone, Debug)]
pub struct Grain {
    t0: f64,
}

/// Whether it would rather wait for a better beat.
pub fn waits(f: &Fight, k: usize) -> bool {
    let _ = (f, k);
    false
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    f.brain.boboe[k].grain = Some(Grain { t0: f.t });
    f.ev("bog_start", k as i64, Vec::new());
}

/// Its step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let _ = dt;
    let Some(s) = f.brain.boboe[k].grain.take() else {
        return;
    };
    if f.t - s.t0 > 6.0 * f.rules.beat {
        f.ev("bog_end", k as i64, Vec::new());
        return;
    }
    f.brain.boboe[k].grain = Some(s);
}
