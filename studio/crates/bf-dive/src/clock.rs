//! When a turn starts, walks and hits. A turn is one bar at every tempo.
//!
//! Bar 1 of the video is the line-up card. Times inside a match are the video's beats, from 0 at its first frame: turn
//! `n` (from 1) hits on beat `4 * (n + 1)`, the big beat, and its fighter walks on the beats before it, the first of
//! them three beats before. [`Clock::at`] turns a beat into seconds.

use bf_core::grid::Grid;
use serde::{Deserialize, Serialize};

pub use bf_core::turns::KO_WINDOW;

/// LV2 specials come on turns that hit at or after 0:12, whatever the tempo.
pub const LV2_AT: f64 = 12.0;
/// LV3 specials come on turns that hit at or after 0:24.
pub const LV3_AT: f64 = 24.0;
/// The video's length in seconds.
pub const VIDEO: f64 = 61.0;
/// How many beats before its hit a turn starts.
pub const WALK_BEATS: f64 = 3.0;
/// How many beats somebody who is knocked out flies before the crowd catches it, when its way is clear.
pub const FLIGHT: f64 = 1.5;
/// How many bars of victory follow the last knock-out, and how many bars after it they start at the earliest.
pub const VICTORY: (u32, f64) = (2, 0.5);

/// The video beat turn `n` (from 1) hits on.
pub fn hit_beat(n: u32) -> f64 {
    4.0 * (f64::from(n) + 1.0)
}

/// A video's bars at its tempo, one turn a bar.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clock {
    /// Bars in the video.
    pub bars: u32,
    /// The tempo, snapped to a whole number of bars in 61 s.
    pub bpm: f64,
    /// A bar, in seconds.
    pub bar: f64,
}

impl Clock {
    /// The clock of a video at `tempo_bpm`, snapped as every episode's tempo is ([`Grid::new`]).
    pub fn of_tempo(tempo_bpm: f64) -> Clock {
        let grid = Grid::new(tempo_bpm);
        Clock {
            bars: u32::try_from(grid.n_bars).unwrap_or(u32::MAX),
            bpm: grid.bpm,
            bar: grid.bar,
        }
    }

    /// One beat in seconds, a quarter of a bar.
    pub fn beat(&self) -> f64 {
        self.bar / 4.0
    }

    /// The second a video beat falls on.
    pub fn at(&self, beat: f64) -> f64 {
        beat * self.beat()
    }

    /// The video beat a second falls on.
    pub fn beat_of(&self, secs: f64) -> f64 {
        secs / self.beat()
    }

    /// When turn `n` hits, in seconds.
    pub fn t_hit(&self, n: u32) -> f64 {
        self.at(hit_beat(n))
    }

    /// When turn `n` starts, in seconds: its ring lights up and it may walk.
    pub fn t_start(&self, n: u32) -> f64 {
        self.at(hit_beat(n) - WALK_BEATS)
    }

    /// The first turn that hits at or after `secs`.
    pub fn first_turn(&self, secs: f64) -> u32 {
        (1..).find(|&n| self.t_hit(n) >= secs - 1e-9).unwrap_or(u32::MAX)
    }

    /// The bar, counted from 0, that the victory starts with after the last knock-out at `t_ko` seconds, for the music and
    /// the picture alike: the first bar line half a bar or more after it, early enough for all of the victory
    /// ([`VICTORY`]) in the video, and never before the knock-out.
    pub fn victory(&self, t_ko: f64) -> u32 {
        let line = |bars: f64| (bars - 1e-9).ceil().max(0.0) as u32;
        let ko = t_ko / self.bar;
        line(ko + VICTORY.1)
            .min(self.bars.saturating_sub(VICTORY.0))
            .max(line(ko))
    }

    /// The turns whose hit lands in [`KO_WINDOW`], in order: at least one at every tempo from 80 bpm up.
    pub fn ko_turns(&self) -> Vec<u32> {
        let window = |n: &u32| self.t_hit(*n) <= KO_WINDOW.1;
        (self.first_turn(KO_WINDOW.0)..).take_while(window).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_designs_tempo_table() {
        // (design section 9: the song, and the turns that can land the last knock-out)
        let table: [(f64, u32, u32); 7] = [
            (94.0, 19, 19),
            (106.0, 21, 22),
            (118.0, 24, 25),
            (130.0, 26, 27),
            (142.0, 28, 30),
            (157.0, 32, 33),
            (173.0, 35, 37),
        ];
        for (bpm, first, last) in table {
            let turns = Clock::of_tempo(bpm).ko_turns();
            assert_eq!((turns.first(), turns.last()), (Some(&first), Some(&last)), "{bpm} bpm");
        }
    }

    #[test]
    fn every_bar_count_has_a_turn_for_the_ko() {
        for bars in 20..=48 {
            let clock = Clock::of_tempo(f64::from(bars) * 240.0 / VIDEO);
            assert_eq!(clock.bars, bars);
            assert!(!clock.ko_turns().is_empty(), "{bars} bars");
        }
    }

    /// A knock-out on the big beat waits for the next bar line, one half a bar later or more for the one after it; near the
    /// end of the video the victory moves earlier, but never before the knock-out.
    #[test]
    fn the_victory_follows_the_knock_out() {
        let clock = Clock::of_tempo(118.0);
        assert_eq!(clock.bars, 30);
        let after = |bars: f64| clock.victory(bars * clock.bar);
        let want = [
            (25.0, 26),
            (25.5, 26),
            (25.625, 27),
            (26.25, 27),
            (27.0, 28),
            (28.0, 28),
            (28.5, 29),
            (0.0, 1),
        ];
        for (ko, bar) in want {
            assert_eq!(after(ko), bar, "a knock-out {ko} bars in");
        }
    }

    #[test]
    fn a_turn_at_118() {
        let clock = Clock::of_tempo(118.0);
        assert_eq!(clock.bars, 30);
        assert!((clock.t_hit(1) - 2.0 * clock.bar).abs() < 1e-12);
        assert!((clock.t_start(1) - 1.25 * clock.bar).abs() < 1e-12);
        // (the test game's beats 20 and 44, four behind the video's)
        assert_eq!((clock.first_turn(LV2_AT), clock.first_turn(LV3_AT)), (5, 11));
    }
}
