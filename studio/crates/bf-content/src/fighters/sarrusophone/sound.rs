//! SARRUSOPHONE's part.

use bf_sound::mix::Mix;
use bf_sound::music::MusicCtx;
use bf_sound::traits::{Bed, Played, Sound};

/// SARRUSOPHONE's part.
#[derive(Clone, Copy, Debug)]
pub struct SarrusophoneSound {
    k: usize,
}

impl SarrusophoneSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> SarrusophoneSound {
        SarrusophoneSound { k }
    }
}

impl Sound for SarrusophoneSound {
    fn k(&self) -> usize {
        self.k
    }

    fn play(&self, _ctx: &MusicCtx, _: &dyn Bed, _mix: &mut Mix) -> Played {
        Ok(())
    }
}
