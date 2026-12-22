//! BASS TROMBONE's part (stub).

use bf_sound::traits::Sound;

/// BASS TROMBONE's part.
#[derive(Clone, Copy, Debug)]
pub struct BassTromboneSound {
    k: usize,
}

impl BassTromboneSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BassTromboneSound {
        BassTromboneSound { k }
    }
}

impl Sound for BassTromboneSound {
    fn k(&self) -> usize {
        self.k
    }
}
