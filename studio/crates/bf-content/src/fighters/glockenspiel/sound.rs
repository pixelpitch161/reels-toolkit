//! GLOCKENSPIEL's part (skeleton).

use bf_sound::mix::Mix;
use bf_sound::music::MusicCtx;
use bf_sound::traits::{Bed, Played, Sound};

/// GLOCKENSPIEL's part.
#[derive(Clone, Copy, Debug)]
pub struct GlockenspielSound {
    k: usize,
}

impl GlockenspielSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> GlockenspielSound {
        GlockenspielSound { k }
    }
}

impl Sound for GlockenspielSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.0
    }

    fn send(&self) -> f64 {
        0.3
    }

    fn band(&self) -> (f64, f64) {
        (500.0, 9000.0)
    }

    fn play(&self, _ctx: &MusicCtx, _: &dyn Bed, _mix: &mut Mix) -> Played {
        Ok(())
    }
}
