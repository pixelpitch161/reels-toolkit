//! VIBRAPHONE's part in the score.

use bf_sound::mix::Mix;
use bf_sound::music::MusicCtx;
use bf_sound::traits::{Bed, Played, Sound};

/// VIBRAPHONE's part.
#[derive(Clone, Copy, Debug)]
pub struct VibraphoneSound {
    k: usize,
}

impl VibraphoneSound {
    /// The part of the fighter on side `k`.
    pub fn new(k: usize) -> VibraphoneSound {
        VibraphoneSound { k }
    }
}

impl Sound for VibraphoneSound {
    fn k(&self) -> usize {
        self.k
    }

    fn play(&self, _: &MusicCtx, _: &dyn Bed, _: &mut Mix) -> Played {
        Ok(())
    }
}
