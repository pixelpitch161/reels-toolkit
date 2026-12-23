//! Bar Fight's clock (`docs/studio/2026-12-17-bar-fight-design.md` sections 5.3 and 9). The two-bar turns' clock is
//! `bf_core::turns`, which every two-bar-turn game shares; what only Bar Fight has is here: it starts without a lead-in
//! ([`LEAD_IN`]), its K.O. lands in its own window ([`KO_WINDOW`], [`ko_turns`]), and a bar count at which only one side
//! could land it moves to one at which both can ([`fit_bars`]). [`clock_at`] is the clock of a fight's tempo. The timing
//! of its opening bar ([`opening`]) and of its victory ([`victory_bar`]) are here too.

use bf_core::grid::loop_bpm;
pub use bf_core::turns::Clock;

/// The bars before turn 1 aims: none, so that its first hit lands two seconds into the video, on the one of bar 2.
pub const LEAD_IN: u32 = 0;
/// When the K.O. must land, in seconds of the 61 s video, both ends included: 0:48.5 to 0:53.5. Five seconds hold two
/// turns, one of each side, at half the bar counts there are, so that either side can win (0:49 to 0:53 hold one at
/// most counts, always the same side's); they leave 7.5 s for the winner and the loop.
pub const KO_WINDOW: (f64, f64) = (48.5, 53.5);
/// A video's length, in seconds: every episode's.
const VIDEO: f64 = 61.0;
/// Beats in a bar.
const BEATS: u32 = 4;

/// When LV2 specials unlock for both sides, in seconds: from the turn whose aim bar starts at or after 0:12.
pub const LV2_AT: f64 = 12.0;
/// When LV3 specials unlock for both sides, in seconds: from the turn whose aim bar starts at or after 0:24.
pub const LV3_AT: f64 = 24.0;
/// When the match gets louder, in seconds: from the turn whose aim bar starts at or after 0:34 it plays *ff*, from 0:42
/// *fff* ([`loud_at`]).
pub const LOUDER_AT: [f64; 2] = [34.0, 42.0];
/// A side's low special is ready while its balls' HP adds up to less than this and the side has not fired it (it
/// fires once a match). Each fall under it unlocks the special, with its low sting: a side healed back over it before
/// it fired (TURNTABLES' REWIND, or EUPHONIUM's IDENTITY CRISIS copying it) loses the special until its next fall
/// under, which unlocks it again (ruling R57: it re-arms, and the LOW pill follows the total).
pub const LOW_UNDER: f64 = 250.0;
/// Each side's HP, split evenly over its balls (1000, 500 each, 333 + 333 + 334, 250 each).
pub const HP_SIDE: f64 = 1000.0;

/// The turns of a match on `clock` whose first hit lands in [`KO_WINDOW`], in order.
pub fn ko_turns(clock: &Clock) -> Vec<u32> {
    clock.ko_turns(KO_WINDOW)
}

/// The mean of [`ko_turns`]: the turn the damage is scaled to end a match on.
pub fn ko_mean(clock: &Clock) -> f64 {
    clock.ko_mean(KO_WINDOW)
}

/// How loud a turn that aims at `t_aim` is: 0 (*f*), 1 (*ff*) or 2 (*fff*), by [`LOUDER_AT`].
pub fn loud_at(t_aim: f64) -> u8 {
    LOUDER_AT.iter().filter(|&&at| t_aim >= at).count() as u8
}

/// The clock of a Bar Fight of exactly `bars` bars.
pub fn clock_of(bars: u32) -> Clock {
    let beats = f64::from(bars * BEATS);
    Clock::of_tempo(loop_bpm(beats * 60.0 / VIDEO, VIDEO, BEATS)).with_lead(LEAD_IN)
}

/// The clock of a Bar Fight whose theme plays at `tempo_bpm`: the tempo's own, or where [`fit_bars`] moves its bar count
/// the clock of exactly the count it moves to.
pub fn clock_at(tempo_bpm: f64) -> Clock {
    let clock = Clock::of_tempo(tempo_bpm).with_lead(LEAD_IN);
    let bars = fit_bars(clock.bars, tempo_bpm);
    if bars == clock.bars { clock } else { clock_of(bars) }
}

/// The bar count a Bar Fight is played at, for a video of `bars` bars (its theme's tempo `theme_bpm`, snapped): `bars`
/// itself where two turns can land the K.O. or none of its neighbours has two either; else the neighbour that has, the
/// nearer to the theme's tempo where both have. The sides take turns, so with one K.O. turn the side that wins is
/// settled before the coin is tossed.
pub fn fit_bars(bars: u32, theme_bpm: f64) -> u32 {
    let fair = |b: u32| ko_turns(&clock_of(b)).len() >= 2;
    if bars < 2 || fair(bars) {
        return bars;
    }
    // where both neighbours do, the one on the theme's side of this count's own tempo
    let own = f64::from(bars * BEATS) * 60.0 / VIDEO;
    let (near, far) = if theme_bpm < own {
        (bars - 1, bars + 1)
    } else {
        (bars + 1, bars - 1)
    };
    [near, far].into_iter().find(|&b| fair(b)).unwrap_or(bars)
}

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

    /// A theme at 118 bpm snaps to 30 bars, where one turn lands in the K.O. window, so it plays at 31, where two do: the
    /// first hit two seconds in, the K.O. on turn 13 (0:49.2) or 14 (0:53.1).
    #[test]
    fn a_theme_at_118_plays_at_31_bars() {
        let clock = clock_at(118.0);
        assert_eq!((clock.bars, clock.lead), (31, 0));
        assert_eq!(clock, clock_of(31));
        assert_eq!((clock.t_aim(1), clock.t_one(1)), (0.0, clock.bar));
        assert!((clock.t_one(1) - 1.97).abs() < 0.01, "{}", clock.t_one(1));
        assert_eq!((ko_turns(&clock), ko_mean(&clock)), (vec![13, 14], 13.5));
    }

    /// A turn is as loud as the clock says at its aim: *f*, *ff* from 0:34, *fff* from 0:42, both times included.
    #[test]
    fn louder_by_the_clock() {
        let loud = [0.0, 33.9, 34.0, 41.9, 42.0, 60.0].map(loud_at);
        assert_eq!(loud, [0, 0, 1, 1, 2, 2]);
    }

    /// Every bar count the themes' tempos (96 to 172 bpm) snap to: the count it is played at and the turns that can land
    /// the K.O. there. Both sides can at every count with a neighbour that lets them; a count with two K.O. turns stays;
    /// and a moved clock is a whole-bar clock (snapping its own tempo again changes nothing).
    #[test]
    fn fit_bars_lets_either_side_win() {
        #[rustfmt::skip]
        let table: [(u32, &[u32], &[u32]); 21] = [
            (24, &[24], &[11]), (25, &[25], &[11]), (26, &[26], &[11]), (27, &[27], &[12]), (28, &[28], &[12]),
            (29, &[29], &[13]), (30, &[31], &[13]), (31, &[31], &[13, 14]), (32, &[31], &[14]), (33, &[33], &[14]),
            (34, &[34], &[15]), (35, &[36], &[15]), (36, &[36], &[15, 16]), (37, &[36, 38], &[16]),
            (38, &[38], &[16, 17]), (39, &[38, 40], &[17]), (40, &[40], &[17, 18]), (41, &[41], &[17, 18]),
            (42, &[41, 43], &[18]), (43, &[43], &[18, 19]), (44, &[44], &[18, 19]),
        ];
        for (bars, played, turns) in table {
            assert_eq!(ko_turns(&clock_of(bars)), turns, "{bars} bars");
            // a theme a little slower and a little faster than this count's own tempo
            let own = f64::from(bars) * 240.0 / 61.0;
            let got = [own - 0.5, own + 0.5].map(|bpm| {
                assert_eq!(Clock::of_tempo(bpm).bars, bars, "{bpm} bpm");
                let clock = clock_at(bpm);
                assert_eq!(clock.bars, fit_bars(bars, bpm), "{bpm} bpm");
                assert_eq!(Clock::of_tempo(clock.bpm).with_lead(LEAD_IN), clock, "{bpm} bpm");
                clock.bars
            });
            let want = [played[0], played[played.len() - 1]];
            assert_eq!(got, want, "{bars} bars");
        }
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
    /// bar 27 (turn 14's, at 31 bars) waits for bar 28, as one on its fifth eighth does (half a bar exactly), and one
    /// an eighth later for bar 29. Where its two bars would run past the video's 31, it moves earlier, to bar 29.
    #[test]
    fn victory_follows_the_ko() {
        let clock = clock_of(31);
        assert_eq!((clock.bars, VICTORY_AFTER, VICTORY_BARS), (31, 0.5, 2));
        let at = |bars: f64| victory_bar(bars * clock.bar, &clock);
        #[rustfmt::skip]
        let want = [
            (clock.t_one(14) / clock.bar, 28), (27.5, 28), (27.625, 29), (28.0, 29), (28.5, 29), (29.0, 29),
            (30.875, 29), (0.0, 1),
        ];
        for (bars, v) in want {
            assert_eq!(at(bars), v, "a K.O. {bars} bars in");
        }
        assert_eq!(victory_bar(clock.eighth(14, 4), &clock), 28);
        assert_eq!(victory_bar(clock.eighth(14, 5), &clock), 29);
    }
}
