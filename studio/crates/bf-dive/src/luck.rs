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

/// The random numbers of the test game (xorshift32), so that its recorded fights can be played again.
#[cfg(test)]
pub(crate) struct TestGame(u32);

#[cfg(test)]
impl TestGame {
    /// Its numbers from `seed` on; it throws the first five away.
    pub fn new(seed: u32) -> TestGame {
        let mut luck = TestGame(seed.max(1));
        for _ in 0..5 {
            luck.random();
        }
        luck
    }
}

#[cfg(test)]
impl Luck for TestGame {
    fn random(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        f64::from(self.0) / 4_294_967_296.0
    }
}
