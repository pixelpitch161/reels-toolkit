//! BASS FLUTE's part.

use bf_sound::mix::Mix;
use bf_sound::music::MusicCtx;
use bf_sound::traits::{Bed, Played, Sound};

/// BASS FLUTE's part.
#[derive(Clone, Copy, Debug)]
pub struct BassFluteSound {
    k: usize,
}

impl BassFluteSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BassFluteSound {
        BassFluteSound { k }
    }
}

impl Sound for BassFluteSound {
    fn k(&self) -> usize {
        self.k
    }

    fn play(&self, _ctx: &MusicCtx, _: &dyn Bed, _mix: &mut Mix) -> Played {
        Ok(())
    }

    fn fall_apart(&self, _ctx: &MusicCtx, _: &dyn Bed, _mix: &mut Mix) -> Played {
        Ok(())
    }
}
