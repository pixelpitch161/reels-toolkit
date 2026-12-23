//! Where a fight's luck comes from.

use bf_core::rng::Generator;

/// Random numbers, one after the other.
pub(crate) trait Luck {
    /// The next one, in [0, 1).
    fn random(&mut self) -> f64;
}

impl Luck for Generator {
    fn random(&mut self) -> f64 {
        Generator::random(self)
    }
}
