//! ALTO CLARINET's part (to come).

use bf_sound::traits::Sound;

/// ALTO CLARINET's part.
#[derive(Clone, Copy, Debug)]
pub struct AltoClarinetSound {
    k: usize,
}

impl AltoClarinetSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> AltoClarinetSound {
        AltoClarinetSound { k }
    }
}

impl Sound for AltoClarinetSound {
    fn k(&self) -> usize {
        self.k
    }
}
