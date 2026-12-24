//! The clock of the two-bar-turn games: a 61 s video's bars at its tempo, and when each turn aims and hits.
//!
//! The tempo snaps as every episode's does ([`Grid::new`]: a whole number of bars in 61 s). A game's turns start after
//! its lead-in ([`Clock::lead`], in bars): one bar for the line-up, or none where turn 1 aims from the video's first
//! frame. Each turn takes two bars: turn `n` (from 1) aims from `(lead + 2n - 2) * bar`, its first hit lands a bar later,
//! on the one of its hit bar, later hits on that bar's eighth notes, and it ends another bar later, where the next one
//! aims. Times are seconds from frame 0.
//!
//! A match is made to end in a window its game chooses: [`Clock::ko_turns`] are the turns whose first hit lands there.
//! [`KO_WINDOW`], 0:49 to 0:53, is the one of a game with a lead-in of a bar: one or two turns at every bar count from
//! 24 to 44 but 25, which [`fit_bars`] moves to 24 or 26.

use serde::{Deserialize, Serialize};

use crate::grid::Grid;

/// When the K.O. must land in a game whose turns start in the video's second bar, in seconds of the 61 s video: 0:49 to
/// 0:53, both ends included.
pub const KO_WINDOW: (f64, f64) = (49.0, 53.0);

/// A video's bars at its snapped tempo, and when each two-bar turn aims and hits.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clock {
    /// Bars in the video ([`Grid::n_bars`]).
    pub bars: u32,
    /// The tempo, snapped to a whole number of bars in 61 s ([`Grid::bpm`]).
    pub bpm: f64,
    /// A bar, in seconds ([`Grid::bar`]).
    pub bar: f64,
    /// The bars before turn 1 aims: 1 for a line-up in the video's first bar, 0 where turn 1 aims from its first frame.
    /// A record written before a game could choose reads as 1, which it was.
    #[serde(default = "one_bar")]
    pub lead: u32,
}

/// The lead-in of a clock that does not say: a bar.
fn one_bar() -> u32 {
    1
}

impl Clock {
    /// The clock of a video at `tempo_bpm`, snapped as [`Grid::new`] snaps every episode's tempo, with a lead-in of one
    /// bar.
    pub fn of_tempo(tempo_bpm: f64) -> Clock {
        let grid = Grid::new(tempo_bpm);
        Clock {
            // more bars than a u32 holds take billions of bpm (a fight file's tempo is 30 to 300 bpm, 8 to 76 bars)
            bars: u32::try_from(grid.n_bars).unwrap_or(u32::MAX),
            bpm: grid.bpm,
            bar: grid.bar,
            lead: one_bar(),
        }
    }

    /// The same clock with `lead` bars before turn 1 aims.
    pub fn with_lead(self, lead: u32) -> Clock {
        Clock { lead, ..self }
    }

    /// The first bar of turn `n` (from 1), counted from 0: the one it aims in, `lead + 2n - 2`.
    pub fn aim_bar(&self, n: u32) -> u32 {
        self.lead + 2 * n - 2
    }

    /// When turn `n` (from 1) aims: the start of its [`Clock::aim_bar`].
    pub fn t_aim(&self, n: u32) -> f64 {
        f64::from(self.aim_bar(n)) * self.bar
    }

    /// When turn `n`'s first hit lands: the one of the bar after its aim bar.
    pub fn t_one(&self, n: u32) -> f64 {
        f64::from(self.aim_bar(n) + 1) * self.bar
    }

    /// When turn `n` ends: the end of its hit bar, where turn `n + 1` aims.
    pub fn t_end(&self, n: u32) -> f64 {
        f64::from(self.aim_bar(n) + 2) * self.bar
    }

    /// Eighth note `k` (0 to 7, 0 the one) of turn `n`'s hit bar, `t_one(n) + k * bar / 8`: when its later hits land.
    pub fn eighth(&self, n: u32, k: u8) -> f64 {
        debug_assert!(k < 8, "a bar has eighth notes 0 to 7, not {k}");
        self.t_one(n) + f64::from(k) * self.bar / 8.0
    }

    /// How many turns the video holds after the lead-in, `(bars - lead) / 2`: the last ends by the end of the video.
    pub fn max_turns(&self) -> u32 {
        self.bars.saturating_sub(self.lead) / 2
    }

    /// The turns (of the video's [`Clock::max_turns`]) whose first hit lands in `window` (seconds, both ends included),
    /// in order.
    pub fn ko_turns(&self, window: (f64, f64)) -> Vec<u32> {
        let (from, to) = window;
        (1..=self.max_turns())
            .filter(|&n| (from..=to).contains(&self.t_one(n)))
            .collect()
    }

    /// The mean of [`Clock::ko_turns`], or 10.5 when there is none (at 25 bars and [`KO_WINDOW`] turns 10 and 11 hit
    /// either side of the window).
    pub fn ko_mean(&self, window: (f64, f64)) -> f64 {
        let turns = self.ko_turns(window);
        if turns.is_empty() {
            return 10.5;
        }
        turns.iter().map(|&n| f64::from(n)).sum::<f64>() / turns.len() as f64
    }
}

/// The bar count a two-bar-turn game is played at, for a video of `bars` bars (its theme's tempo `theme_bpm`, snapped
/// by [`Grid::new`]): `bars` itself, except 25, where no turn's first hit lands in [`KO_WINDOW`] (turns 10 and 11 hit
/// at 0:48.8 and 0:53.7). That is 24 when the theme's tempo is below the 25-bar tempo (98.36 bpm), else 26: the nearer
/// bar count that has a K.O. turn.
pub fn fit_bars(bars: u32, theme_bpm: f64) -> u32 {
    // the tempo of exactly 25 bars in 61 s (`grid::loop_bpm`'s expression), halfway between the 24- and 26-bar tempos
    let tempo_25 = 25.0 * 4.0 * 60.0 / 61.0;
    match bars {
        25 if theme_bpm < tempo_25 => 24,
        25 => 26,
        _ => bars,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clock of a video of exactly `bars` bars: at the tempo that fills 61 s with that many bars of four beats.
    fn at(bars: u32) -> Clock {
        let clock = Clock::of_tempo(f64::from(bars) * 4.0 * 60.0 / 61.0);
        assert_eq!(clock.bars, bars, "the tempo of {bars} bars");
        clock
    }

    /// Asserts `got` is `want` seconds, to a nanosecond.
    #[track_caller]
    fn close(got: f64, want: f64) {
        assert!((got - want).abs() < 1e-9, "got {got}, want {want}");
    }

    /// The design's table of the K.O. turns, for every bar count the themes' tempos (96 to 172 bpm) snap to: the turns
    /// whose first hit lands in the K.O. window, and their mean (10.5 where none does).
    #[test]
    fn ko_turns_match_design_table() {
        #[rustfmt::skip]
        let table: [(u32, &[u32], f64); 21] = [
            (24, &[10], 10.0), (25, &[], 10.5), (26, &[11], 11.0), (27, &[11], 11.0), (28, &[12], 12.0),
            (29, &[12], 12.0), (30, &[13], 13.0), (31, &[13], 13.0), (32, &[13], 13.0), (33, &[14], 14.0),
            (34, &[14], 14.0), (35, &[15], 15.0), (36, &[15], 15.0), (37, &[15, 16], 15.5), (38, &[16], 16.0),
            (39, &[16], 16.0), (40, &[17], 17.0), (41, &[17], 17.0), (42, &[17, 18], 17.5), (43, &[18], 18.0),
            (44, &[18, 19], 18.5),
        ];
        for (bars, turns, mean) in table {
            let clock = at(bars);
            assert_eq!(clock.ko_turns(KO_WINDOW), turns, "{bars} bars");
            assert_eq!(clock.ko_mean(KO_WINDOW), mean, "{bars} bars");
        }
        // both ends of the window count: at 480 bpm (122 bars of exactly half a second) turn 49's first hit lands on
        // 0:49 and turn 53's on 0:53
        let fast = Clock::of_tempo(480.0);
        assert_eq!((fast.bars, fast.bar), (122, 0.5));
        assert_eq!(fast.ko_turns(KO_WINDOW), [49, 50, 51, 52, 53]);
    }

    /// At 30 bars (a theme at 118 bpm) turn 12's first hit lands at 0:48.8, just before the K.O. window, and turn 13's
    /// at 0:52.9, in it. Bar 1 is the line-up; turn 13 aims in bar 26, hits on the one of bar 27 and on its eighths,
    /// and ends where turn 14 aims.
    #[test]
    fn turn_times_at_30_bars() {
        let clock = Clock::of_tempo(118.0);
        // the tempo snaps as every episode's does: the grid's bars, tempo and bar
        let grid = Grid::new(118.0);
        assert_eq!((clock.bars, clock.bpm, clock.bar), (30, grid.bpm, grid.bar));
        assert!((clock.t_one(12) - 48.8).abs() <= 0.05, "{}", clock.t_one(12));
        assert!((clock.t_one(13) - 52.9).abs() <= 0.05, "{}", clock.t_one(13));
        // a bar is 61 / 30 s; bar b (from 1) starts b - 1 bars in
        let bar = 61.0 / 30.0;
        close(clock.t_aim(1), bar);
        close(clock.t_one(1), 2.0 * bar);
        close(clock.t_end(1), 3.0 * bar);
        close(clock.t_aim(13), 25.0 * bar);
        close(clock.t_one(13), 26.0 * bar);
        close(clock.t_end(13), 27.0 * bar);
        assert_eq!(clock.t_end(12), clock.t_aim(13));
        // the eighth notes of the hit bar, the first on the one
        assert_eq!(clock.eighth(13, 0), clock.t_one(13));
        close(clock.eighth(13, 1), 26.125 * bar);
        close(clock.eighth(13, 4), 26.5 * bar);
        close(clock.eighth(13, 7), 26.875 * bar);
    }

    /// Without a lead-in turn 1 aims from the first frame and its first hit lands a bar in; every turn comes a bar
    /// earlier, and a video of an odd number of bars holds one turn fewer than one of the next even number.
    #[test]
    fn no_lead_in_starts_at_the_first_frame() {
        let clock = at(31).with_lead(0);
        assert_eq!((clock.t_aim(1), clock.t_one(1)), (0.0, clock.bar));
        assert_eq!((clock.aim_bar(1), clock.aim_bar(14)), (0, 26));
        for n in 1..=15 {
            close(clock.t_one(n), at(31).t_one(n) - clock.bar);
            assert_eq!(clock.t_end(n), clock.t_aim(n + 1), "turn {n}");
        }
        assert_eq!((clock.max_turns(), at(32).with_lead(0).max_turns()), (15, 16));
        assert_eq!(clock.ko_turns((48.5, 53.5)), [13, 14]);
    }

    /// The turns that fit the video: the last ends by 61 s and one more would not. A video of one bar (the line-up
    /// alone) has none, and so has a clock of no bars.
    #[test]
    fn turns_fit_in_the_video() {
        assert_eq!(at(30).max_turns(), 14);
        assert_eq!(at(25).max_turns(), 12);
        for bars in 24..=44 {
            let clock = at(bars);
            let last = clock.max_turns();
            assert!(
                clock.t_end(last) < 61.0 + 1e-9,
                "{bars} bars: turn {last} ends in the video"
            );
            assert!(
                clock.t_end(last + 1) > 61.0 + 1e-9,
                "{bars} bars: turn {} would not",
                last + 1
            );
        }
        let one = Clock::of_tempo(1.0);
        assert_eq!((one.bars, one.max_turns()), (1, 0));
        assert_eq!(Clock { bars: 0, ..one }.max_turns(), 0);
    }

    /// At 25 bars no turn's first hit lands in the K.O. window, so the count moves to the nearer of 24 and 26 bars by
    /// the theme's tempo (25 bars is 98.36 bpm); every other count stays.
    #[test]
    fn twenty_five_moves() {
        assert_eq!(fit_bars(25, 96.0), 24);
        assert_eq!(fit_bars(25, 100.0), 26);
        assert_eq!(fit_bars(30, 118.0), 30);
        // the themes at 98 and 99 bpm both snap to 25 bars, either side of its tempo
        for (theme, bars) in [(98.0, 24), (99.0, 26)] {
            assert_eq!(Clock::of_tempo(theme).bars, 25, "{theme} bpm");
            assert_eq!(fit_bars(25, theme), bars, "{theme} bpm");
        }
        for bars in (1..=100).filter(|&b| b != 25) {
            assert_eq!(fit_bars(bars, 98.0), bars);
        }
    }

    /// A clock goes through JSON and back bit for bit (a match record keeps its clock).
    #[test]
    fn clock_round_trips_through_json() {
        let clock = Clock::of_tempo(118.0);
        let json = serde_json::to_string(&clock).expect("a clock is JSON");
        assert_eq!(
            serde_json::from_str::<Clock>(&json).expect("the clock reads back"),
            clock
        );
        // one written before a game could choose its lead-in had a bar of it
        let old = json.replace(",\"lead\":1", "");
        assert_ne!(old, json);
        assert_eq!(serde_json::from_str::<Clock>(&old).expect("an old clock reads"), clock);
    }
}
