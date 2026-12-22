//! BASS OBOE's part: stub.

use bf_sound::mix::Mix;
use bf_sound::music::MusicCtx;
use bf_sound::traits::{Bed, Played, Sound};

/// BASS OBOE's part.
#[derive(Clone, Copy, Debug)]
pub struct BassOboeSound {
    k: usize,
}

impl BassOboeSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BassOboeSound {
        BassOboeSound { k }
    }
}

impl Sound for BassOboeSound {
    fn k(&self) -> usize {
        self.k
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let _ = (ctx, mix);
        Ok(())
    }
}
