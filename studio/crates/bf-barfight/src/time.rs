//! Bar Fight's clock (`docs/studio/2026-12-17-bar-fight-design.md` sections 5.3 and 9). The two-bar turns' clock, the
//! K.O. window and the move away from 25 bars are `bf_core::turns`, which every two-bar-turn game shares; the numbers
//! only Bar Fight has are here, with the timing of its opening bar ([`opening`]) and of its victory ([`victory_bar`]).

pub use bf_core::turns::{Clock, KO_WINDOW, fit_bars};

/// When LV2 specials unlock for both sides, in seconds: from the turn whose aim bar starts at or after 0:12.
pub const LV2_AT: f64 = 12.0;
/// When LV3 specials unlock for both sides, in seconds: from the turn whose aim bar starts at or after 0:24.
pub const LV3_AT: f64 = 24.0;
/// A side's low special is ready while its balls' HP adds up to less than this and the side has not fired it (it
/// fires once a match). Each fall under it unlocks the special, with its low sting: a side healed back over it before
/// it fired (TURNTABLES' REWIND, or EUPHONIUM's IDENTITY CRISIS copying it) loses the special until its next fall
/// under, which unlocks it again (ruling R57: it re-arms, and the LOW pill follows the total).
pub const LOW_UNDER: f64 = 250.0;
/// Each side's HP, split evenly over its balls (1000, 500 each, 333 + 333 + 334, 250 each).
pub const HP_SIDE: f64 = 1000.0;

/// The victory starts on the first bar line at least this many bars after the K.O. ([`victory_bar`]): the music's
/// tape stop has its silence.
pub const VICTORY_AFTER: f64 = 0.5;
/// The victory's bars.
pub const VICTORY_BARS: usize = 2;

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

/// The first of the victory bars after a K.O. at `t_ko` seconds, counted from 0 on the clock's bars: the first bar
/// line [`VICTORY_AFTER`] bars or more after it, and early enough for all [`VICTORY_BARS`] in the video.
///
/// The music (the winner's victory solo) and the picture (the winner card) both take the victory from here.
pub fn victory_bar(t_ko: f64, clock: &Clock) -> usize {
    let first = (t_ko / clock.bar + VICTORY_AFTER - 1e-9).ceil().max(0.0) as usize;
    first.min((clock.bars as usize).saturating_sub(VICTORY_BARS))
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

    /// The victory starts on the first bar line half a bar or more after the K.O.: a K.O. on the one of the clock's
    /// bar 26 (turn 13's, at 30 bars) waits for bar 27, as one on its fifth eighth does (half a bar exactly), and one
    /// an eighth later for bar 28. Where its two bars would run past the video's 30, it moves earlier, to bar 28.
    #[test]
    fn victory_follows_the_ko() {
        let clock = Clock::of_tempo(118.0);
        assert_eq!((clock.bars, VICTORY_AFTER, VICTORY_BARS), (30, 0.5, 2));
        let at = |bars: f64| victory_bar(bars * clock.bar, &clock);
        #[rustfmt::skip]
        let want = [
            (clock.t_one(13) / clock.bar, 27), (26.5, 27), (26.625, 28), (27.0, 28), (27.5, 28), (28.0, 28),
            (29.875, 28), (0.0, 1),
        ];
        for (bars, v) in want {
            assert_eq!(at(bars), v, "a K.O. {bars} bars in");
        }
        assert_eq!(victory_bar(clock.eighth(13, 4), &clock), 27);
        assert_eq!(victory_bar(clock.eighth(13, 5), &clock), 28);
    }
}
