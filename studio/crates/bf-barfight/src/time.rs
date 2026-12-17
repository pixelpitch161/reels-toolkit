//! Bar Fight's clock (`docs/studio/2026-12-17-bar-fight-design.md` sections 5.3 and 9). The two-bar turns' clock, the
//! K.O. window and the move away from 25 bars are `bf_core::turns`, which every two-bar-turn game shares; the numbers
//! only Bar Fight has are here, with the timing of its opening bar ([`opening`]).

pub use bf_core::turns::{Clock, KO_WINDOW, fit_bars};

/// When LV2 specials unlock for both sides, in seconds: from the turn whose aim bar starts at or after 0:12.
pub const LV2_AT: f64 = 12.0;
/// When LV3 specials unlock for both sides, in seconds: from the turn whose aim bar starts at or after 0:24.
pub const LV3_AT: f64 = 24.0;
/// A side's low special is ready once its balls' HP adds up to less than this (it fires once a match).
pub const LOW_UNDER: f64 = 250.0;
/// Each side's HP, split evenly over its balls (1000, 500 each, 333 + 333 + 334, 250 each).
pub const HP_SIDE: f64 = 1000.0;

/// When the music of the opening bar sounds ([`opening`]), in sixteenths from the start of the video.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// Each ball's note, in turn order (the opening side's first ball first): its sixteenth.
    pub notes: Vec<u32>,
    /// VS, played by both sides together: its sixteenth.
    pub vs: u32,
}

/// The opening bar (design 7, OP1; ruling R37): under the line-up card, the video's first bar, the music plays the
/// turn order, one note per ball, then VS. With `balls` a side from 1 to 3, the ball notes go on eighths and VS on
/// the beat after the last of them (beat 2, 3 or 4); with 4 a side, the eight notes go on sixteenths (two beats) and
/// VS on beat 3. VS always sounds in the opening bar, so turn 1's aim bar is its shooter's alone.
///
/// The music (Composer 2's opening) and the line-up card (each ball and VS shown as the music plays them) both take
/// their timing from here. A sixteenth is `Clock::bar / 16` seconds (a swinging band moves an off-beat note by a
/// fraction of a sixteenth).
pub fn opening(balls: u8) -> Opening {
    // eighths, as long as they leave VS a beat of the bar
    let step = if balls <= 3 { 2 } else { 1 };
    let notes: Vec<u32> = (0..2 * u32::from(balls)).map(|i| i * step).collect();
    // the beat after the last note
    let vs = notes.last().map_or(0, |&s| (s / 4 + 1) * 4);
    Opening { notes, vs }
}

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

    /// The opening fits the opening bar (ruling R37): one note per ball, on eighths for 1 to 3 a side with VS on the
    /// beat after the last (beat 2, 3 or 4), on sixteenths for 4 a side with VS on beat 3; VS and its beat inside the
    /// bar, after every ball's note.
    #[test]
    fn opening_fits_the_opening_bar() {
        #[rustfmt::skip]
        let want: [(&[u32], u32); 4] = [
            (&[0, 2], 4), (&[0, 2, 4, 6], 8), (&[0, 2, 4, 6, 8, 10], 12), (&[0, 1, 2, 3, 4, 5, 6, 7], 8),
        ];
        for (balls, (notes, vs)) in (1..=4).zip(want) {
            let o = opening(balls);
            assert_eq!((o.notes.as_slice(), o.vs), (notes, vs), "{balls} a side");
            assert!(
                o.notes.iter().all(|&s| s < o.vs) && o.vs + 4 <= 16,
                "{balls} a side: {o:?}"
            );
        }
    }
}
