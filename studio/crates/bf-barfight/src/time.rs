//! Bar Fight's clock (`docs/studio/2026-12-17-bar-fight-design.md` sections 5.3 and 9). The two-bar turns' clock, the
//! K.O. window and the move away from 25 bars are `bf_core::turns`, which every two-bar-turn game shares; the numbers
//! only Bar Fight has are here.

pub use bf_core::turns::{Clock, KO_WINDOW, fit_bars};

/// When LV2 specials unlock for both sides, in seconds: from the turn whose aim bar starts at or after 0:12.
pub const LV2_AT: f64 = 12.0;
/// When LV3 specials unlock for both sides, in seconds: from the turn whose aim bar starts at or after 0:24.
pub const LV3_AT: f64 = 24.0;
/// A side's low special is ready once its balls' HP adds up to less than this (it fires once a match).
pub const LOW_UNDER: f64 = 250.0;
/// Each side's HP, split evenly over its balls (1000, 500 each, 333 + 333 + 334, 250 each).
pub const HP_SIDE: f64 = 1000.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// The two-bar turns' clock comes from `bf_core::turns` through here, beside Bar Fight's own numbers (design
    /// section 9: LV2 at 0:12, LV3 at 0:24, the low special under 250, 1000 HP a side).
    #[test]
    fn clock_and_numbers_are_here() {
        let clock = Clock::of_tempo(118.0);
        assert_eq!(clock.ko_turns(), [13]);
        assert_eq!(KO_WINDOW, (49.0, 53.0));
        assert_eq!(fit_bars(25, 96.0), 24);
        assert_eq!((LV2_AT, LV3_AT, LOW_UNDER, HP_SIDE), (12.0, 24.0, 250.0, 1000.0));
    }
}
