//! BASS RECORDER's part (TEMPORARY: silent).

use bf_sound::mix::Mix;
use bf_sound::music::MusicCtx;
use bf_sound::traits::{Bed, Played, Sound};

/// BASS RECORDER's part.
#[derive(Clone, Copy, Debug)]
pub struct BassRecorderSound {
    k: usize,
}

impl BassRecorderSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BassRecorderSound {
        BassRecorderSound { k }
    }
}

impl Sound for BassRecorderSound {
    fn k(&self) -> usize {
        self.k
    }

    fn play(&self, _ctx: &MusicCtx, _: &dyn Bed, _mix: &mut Mix) -> Played {
        Ok(Default::default())
    }
}
