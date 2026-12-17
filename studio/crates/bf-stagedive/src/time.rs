//! The turn clock: when each turn starts, where its steps, strikes and landings fall, and which turns can land the
//! K.O. (design sections 5.4 and 9).
//!
//! Bar 1 of the video is the line-up card. Turn `n` (from 1) is bars `2n` and `2n+1`: it starts at `(2n-1)*bar` and
//! its push lands on the one of its second bar, `2n*bar`. Times are in seconds from frame 0.
//!
//! One clock for both two-bar-turn games (ruling 5): [`Clock`] is Bar Fight's [`bf_core::turns::Clock`], whose
//! `t_aim`, `t_one`, `t_end`, `eighth`, `max_turns`, `ko_turns` and `ko_mean` give the same numbers, bit for bit, as
//! this crate's own clock did (its `t_start` is `t_aim` and its `t_slot` is `eighth`: `k * (bar / 4) / 2` and
//! `k * bar / 8` round alike, the divisions being by powers of two). What Stage Dive reads on top of it, the beat and
//! the times inside a turn's first bar and between its eighths, is [`TurnTimes`].

pub use bf_core::turns::{Clock, KO_WINDOW};

/// LV2 specials unlock for a turn that starts at or after 0:12.
pub const LV2_AT: f64 = 12.0;
/// LV3 specials unlock for a turn that starts at or after 0:24.
pub const LV3_AT: f64 = 24.0;
/// The video's length in seconds.
pub const VIDEO: f64 = 61.0;

/// Stage Dive's times on the shared [`Clock`]: the beat, the steps, the strike that sends someone off, and taps
/// between a special's eighths.
pub trait TurnTimes {
    /// One beat in seconds, a quarter of a bar.
    fn beat(&self) -> f64;

    /// The times of a mover's steps in turn `n`'s first bar: one step on beat 3; two on beats 2 and 3; three on beats
    /// 2, 2-and and 3. No steps (or more than three) give no times.
    fn step_times(&self, n: u32, steps: u8) -> Vec<f64>;

    /// When a push that sends someone off is struck in turn `n`: beat 4 of its first bar, so the dive lands on the one.
    fn t_strike_off(&self, n: u32) -> f64;

    /// The `j`-th sixteenth after eighth `k` of turn `n`'s second bar ([`Clock::eighth`]), for taps inside an eighth.
    fn t_tap(&self, n: u32, k: u8, j: u8) -> f64;
}

impl TurnTimes for Clock {
    fn beat(&self) -> f64 {
        self.bar / 4.0
    }

    fn step_times(&self, n: u32, steps: u8) -> Vec<f64> {
        debug_assert!(steps <= 3, "at most three steps a turn, got {steps}");
        // Beat k of the first bar starts (k-1) beats after the turn starts.
        let beats: &[f64] = match steps {
            1 => &[2.0],
            2 => &[1.0, 2.0],
            3 => &[1.0, 1.5, 2.0],
            _ => &[],
        };
        let (s, b) = (self.t_aim(n), self.beat());
        beats.iter().map(|k| s + k * b).collect()
    }

    fn t_strike_off(&self, n: u32) -> f64 {
        self.t_aim(n) + 3.0 * self.beat()
    }

    fn t_tap(&self, n: u32, k: u8, j: u8) -> f64 {
        self.eighth(n, k) + f64::from(j) * self.beat() / 4.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clock of a video with `bars` bars, through the real tempo snap.
    fn at_bars(bars: u32) -> Clock {
        let clock = Clock::of_tempo(f64::from(bars) * 240.0 / VIDEO);
        assert_eq!(clock.bars, bars);
        clock
    }

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn of_tempo_snaps_like_boxing() {
        let grid = bf_core::grid::Grid::new(132.0);
        let clock = Clock::of_tempo(132.0);
        assert_eq!(clock.bars as usize, grid.n_bars);
        assert_eq!(clock.bpm, grid.bpm);
        assert_eq!(clock.bar, grid.bar);
        assert_eq!(clock.beat(), grid.beat);
    }

    #[test]
    fn ko_turns_match_design_table() {
        let table: [(u32, &[u32]); 21] = [
            (24, &[10]),
            (25, &[]),
            (26, &[11]),
            (27, &[11]),
            (28, &[12]),
            (29, &[12]),
            (30, &[13]),
            (31, &[13]),
            (32, &[13]),
            (33, &[14]),
            (34, &[14]),
            (35, &[15]),
            (36, &[15]),
            (37, &[15, 16]),
            (38, &[16]),
            (39, &[16]),
            (40, &[17]),
            (41, &[17]),
            (42, &[17, 18]),
            (43, &[18]),
            (44, &[18, 19]),
        ];
        for (bars, want) in table {
            let clock = at_bars(bars);
            assert_eq!(clock.ko_turns(), want.to_vec(), "{bars} bars");
            for n in clock.ko_turns() {
                assert!(n <= clock.max_turns(), "{bars} bars: turn {n} fits");
            }
        }
        assert_eq!(at_bars(25).ko_mean(), 10.5);
        assert_eq!(at_bars(37).ko_mean(), 15.5);
        assert_eq!(at_bars(30).ko_mean(), 13.0);
    }

    #[test]
    fn turn_times_at_30_bars() {
        let clock = at_bars(30);
        assert!(close(clock.t_one(12), 48.8, 0.05), "{}", clock.t_one(12));
        assert!(close(clock.t_one(13), 52.9, 0.05), "{}", clock.t_one(13));
        assert_eq!(clock.t_aim(1), clock.bar);
        assert_eq!(clock.t_one(1), 2.0 * clock.bar);
        assert_eq!(clock.t_end(1), 3.0 * clock.bar);
        assert_eq!(clock.t_end(5), clock.t_aim(6));
        assert_eq!(clock.max_turns(), 14);
        assert_eq!(at_bars(25).max_turns(), 12);
    }

    #[test]
    fn steps_on_beats_two_and_three() {
        let clock = at_bars(30);
        let n = 4;
        let s = clock.t_aim(n);
        let b = clock.beat();
        // Beat k of the turn's first bar starts (k-1) beats in.
        assert_eq!(clock.step_times(n, 0), Vec::<f64>::new());
        assert_eq!(clock.step_times(n, 1), vec![s + 2.0 * b]);
        assert_eq!(clock.step_times(n, 2), vec![s + b, s + 2.0 * b]);
        assert_eq!(clock.step_times(n, 3), vec![s + b, s + 1.5 * b, s + 2.0 * b]);
        for steps in 1..=3 {
            for t in clock.step_times(n, steps) {
                assert!(t > s && t < clock.t_strike_off(n));
            }
        }
    }

    #[test]
    fn strike_on_beat_four() {
        let clock = at_bars(30);
        let n = 7;
        let b = clock.beat();
        assert_eq!(clock.t_strike_off(n), clock.t_aim(n) + 3.0 * b);
        assert!(close(clock.t_one(n) - clock.t_strike_off(n), b, 1e-9));
    }

    #[test]
    fn slots_and_taps_fill_bar_two() {
        let clock = at_bars(30);
        let n = 3;
        let b = clock.beat();
        assert_eq!(clock.eighth(n, 0), clock.t_one(n));
        assert_eq!(clock.eighth(n, 2), clock.t_one(n) + b);
        assert!(clock.eighth(n, 7) < clock.t_end(n));
        assert_eq!(clock.t_tap(n, 3, 0), clock.eighth(n, 3));
        assert_eq!(clock.t_tap(n, 3, 1), clock.eighth(n, 3) + b / 4.0);
        assert!(close(clock.t_tap(n, 3, 2), clock.eighth(n, 4), 1e-9));
    }
}
