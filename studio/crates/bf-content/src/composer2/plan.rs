//! Step 2 of Composer 2: the song plan. One ramp from 0 at FIGHT! to 1 at the K.O. (it drives how busy the tune is
//! and how much technique is used, never pitch or loudness); who has the tune in which bars (the two fighters take
//! turns, a phrase each, for the whole fight); and the middle section, a second set of chords near the middle of the
//! fight that replaces the home chords of the bars it covers.
//!
//! The ends stay as they are: the intro bars, the K.O. moment, the victory solo and the build-back keep their
//! structure, and the plan runs from FIGHT! to the K.O.
//!
//! A Bar Fight has its own plan ([`SongPlan::of_turns`], design `docs/studio/2026-12-17-bar-fight-design.md`
//! section 7): a two-bar phrase a turn, the shooter's side's; its technique ramp climbs turn by turn while the
//! busyness holds still.

use bf_core::harmony::{Harmony, parse_chord};
use bf_sound::music::bar::BarScore;

use super::fight_map::FightMap;
use super::guide::Guide;

/// One fighter's turn with the tune.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    /// Its first bar.
    pub bar: usize,
    /// How many bars it lasts (the last phrase stops with the fight).
    pub bars: usize,
    /// Who has the tune.
    pub tune: usize,
}

/// The middle section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Middle {
    /// Its first bar.
    pub bar: usize,
    /// Its chords, one a bar.
    pub chords: Vec<String>,
}

/// The middle section's length in bars, and its length in a fight shorter than [`SHORT_FIGHT`] bars (or one where
/// the long one would end too near the K.O.).
pub const MIDDLE_BARS: (usize, usize) = (8, 4);
/// A fight under this many bars gets the short middle section.
pub const SHORT_FIGHT: usize = 24;
/// The middle section starts between these shares of the way from FIGHT! to the K.O.
pub const MIDDLE_FROM: (f64, f64) = (0.4, 0.7);
/// The middle section ends at least this many bars before the bar of the K.O.
pub const HOME_BARS: usize = 4;
/// A Bar Fight's busyness, all match: the middle level (the ramp brings in cooler techniques, never more notes).
pub const TURNS_LEVEL: usize = 1;

/// The plan of the song from FIGHT! to the K.O.
#[derive(Clone, Debug, PartialEq)]
pub struct SongPlan {
    /// The first bar of the fight.
    pub fight_bar: usize,
    /// The bar the K.O. falls in.
    pub end_bar: usize,
    /// The first sixteenth of the fight, and the one the K.O. falls in.
    pub fight16: i64,
    pub end16: i64,
    /// The turns with the tune, in order, covering every bar from `fight_bar` to `end_bar`.
    pub phrases: Vec<Phrase>,
    /// The middle section, if the fight has one.
    pub middle: Option<Middle>,
    /// A Bar Fight's ramp, bar by bar: each bar its turn's place on the technique ramp. Empty in boxing, where one
    /// ramp runs from FIGHT! to the K.O. and drives the busyness too.
    pub turn_ramps: Vec<f64>,
}

/// The note names chords are spelled with: flats, or sharps in a key written with a sharp.
fn spelled(pc: i32, sharps: bool) -> &'static str {
    const FLATS: [&str; 12] = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"];
    const SHARPS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let i = pc.rem_euclid(12) as usize;
    if sharps { SHARPS[i] } else { FLATS[i] }
}

/// The chords of a middle section `bars` long for the key and scale of `harmony`, from `guide`'s recipe; `None` when
/// one of them is no chord name.
fn middle_chords(harmony: &Harmony, guide: &Guide, bars: usize) -> Option<Vec<String>> {
    let minor = harmony.scale.contains(&3);
    let recipe = if minor {
        &guide.middle_minor
    } else {
        &guide.middle_major
    };
    // the home chords tell how the key is spelled
    let sharps = harmony.chords.iter().chain(&harmony.loop_).any(|c| c.contains('#'));
    let step = recipe.len() / bars.max(1);
    let chords: Vec<String> = (0..bars)
        .map(|i| {
            let (semis, quality) = recipe[(i * step.max(1)).min(recipe.len() - 1)];
            format!("{}{quality}", spelled(harmony.key_pc + semis, sharps))
        })
        .collect();
    chords.iter().all(|c| parse_chord(c).is_ok()).then_some(chords)
}

/// Where a middle section starts in a fight of the bars `fight_bar..=end_bar`, if it has room.
fn middle_start(harmony: &Harmony, fight_bar: usize, end_bar: usize, bars: usize) -> Option<usize> {
    let n = (end_bar + 1).saturating_sub(fight_bar);
    let cycle = harmony.loop_.len().max(1);
    let mid = fight_bar as f64 + n as f64 / 2.0;
    let share = |b: usize| (b - fight_bar) as f64 / n as f64;
    let nearest = |every: usize| -> Option<usize> {
        (fight_bar..=end_bar)
            .filter(|b| *b >= harmony.loop_start && (b - harmony.loop_start).is_multiple_of(every))
            .min_by(|a, b| {
                (*a as f64 - mid)
                    .abs()
                    .total_cmp(&(*b as f64 - mid).abs())
                    .then(a.cmp(b))
            })
    };
    let fits = |b: &usize| (MIDDLE_FROM.0..=MIDDLE_FROM.1).contains(&share(*b));
    let start = nearest(cycle).filter(fits).or_else(|| {
        cycle
            .is_multiple_of(2)
            .then(|| nearest(cycle / 2))
            .flatten()
            .filter(fits)
    })?;
    (start + bars + HOME_BARS <= end_bar).then_some(start)
}

impl SongPlan {
    /// The plan of the fight `map` reads, over `harmony`'s chord loop: phrases of `guide.phrase_bars` bars, the
    /// first one `first`'s, and a middle section when `middle` (both fighters' parts are written) and it has room.
    pub fn new(map: &FightMap, harmony: &Harmony, guide: &Guide, first: usize, middle: bool) -> SongPlan {
        let fight_bar = map.fight16.div_euclid(16).max(0) as usize;
        let end_bar = (map.end16.div_euclid(16).max(0) as usize)
            .max(fight_bar)
            .min(harmony.chords.len().saturating_sub(1).max(fight_bar));
        let mut phrases = Vec::new();
        let (mut bar, mut tune) = (fight_bar, first.min(1));
        while bar <= end_bar {
            let bars = guide.phrase_bars.max(1).min(end_bar + 1 - bar);
            phrases.push(Phrase { bar, bars, tune });
            bar += bars;
            tune = 1 - tune;
        }
        let n = end_bar + 1 - fight_bar;
        let bars = if n < SHORT_FIGHT { MIDDLE_BARS.1 } else { MIDDLE_BARS.0 };
        // the long middle section where it has room, else the short one
        let middle = [bars, MIDDLE_BARS.1]
            .into_iter()
            .filter(|_| middle)
            .find_map(|bars| Some((middle_start(harmony, fight_bar, end_bar, bars)?, bars)))
            .and_then(|(bar, bars)| middle_chords(harmony, guide, bars).map(|chords| Middle { bar, chords }));
        SongPlan {
            fight_bar,
            end_bar,
            fight16: map.fight16,
            end16: map.end16,
            phrases,
            middle,
            turn_ramps: Vec::new(),
        }
    }

    /// A Bar Fight's plan: a two-bar phrase for each turn, the shooter's side's (`BarTurn::side`), from the first aim
    /// bar to the bar of the K.O.; no middle section; each turn's two bars at its own place on the technique ramp
    /// (`BarTurn::ramp`), and the busyness at [`TURNS_LEVEL`] all match.
    pub fn of_turns(map: &FightMap, score: &BarScore) -> SongPlan {
        let fight_bar = map.fight16.div_euclid(16).max(0) as usize;
        let end_bar = (map.end16.div_euclid(16).max(0) as usize).max(fight_bar);
        let mut turn_ramps = vec![0.0; score.n_bars.max(end_bar + 1)];
        let mut phrases = Vec::new();
        for turn in score
            .turns
            .iter()
            .filter(|t| (fight_bar..=end_bar).contains(&t.aim_bar))
        {
            let bars = 2.min(end_bar + 1 - turn.aim_bar);
            phrases.push(Phrase {
                bar: turn.aim_bar,
                bars,
                tune: usize::from(turn.side.min(1)),
            });
            for r in turn_ramps.iter_mut().skip(turn.aim_bar).take(2) {
                *r = turn.ramp.clamp(0.0, 1.0);
            }
        }
        SongPlan {
            fight_bar,
            end_bar,
            fight16: map.fight16,
            end16: map.end16,
            phrases,
            middle: None,
            turn_ramps,
        }
    }

    /// Gives fighter `k` the tune in the bars `mine` and the other one everywhere else, in phrases of at most
    /// `phrase_bars` bars. For a fighter that brings a tune of its own; without any bars nothing changes.
    pub fn give(&mut self, k: usize, mine: &[usize], phrase_bars: usize) {
        if mine.is_empty() {
            return;
        }
        let mut phrases: Vec<Phrase> = Vec::new();
        for bar in self.fight_bar..=self.end_bar {
            let tune = if mine.contains(&bar) { k } else { 1 - k };
            match phrases.last_mut() {
                Some(p) if p.tune == tune && p.bars < phrase_bars.max(1) => p.bars += 1,
                _ => phrases.push(Phrase { bar, bars: 1, tune }),
            }
        }
        self.phrases = phrases;
    }

    /// The ramp at sixteenth `s16` of the song: 0 at FIGHT!, 1 at the K.O. (a Bar Fight's: its turn's).
    pub fn ramp(&self, s16: f64) -> f64 {
        if !self.turn_ramps.is_empty() {
            let bar = (s16 / 16.0).floor();
            return if bar >= 0.0 {
                self.turn_ramps.get(bar as usize).copied().unwrap_or(0.0)
            } else {
                0.0
            };
        }
        let span = (self.end16 - self.fight16) as f64;
        if span <= 0.0 {
            return 1.0;
        }
        ((s16 - self.fight16 as f64) / span).clamp(0.0, 1.0)
    }

    /// The level of busyness at sixteenth `s16`: 0, 1 or 2, a third of the ramp each ([`TURNS_LEVEL`] all through a
    /// Bar Fight).
    pub fn level(&self, s16: f64) -> usize {
        if !self.turn_ramps.is_empty() {
            return TURNS_LEVEL;
        }
        ((self.ramp(s16) * 3.0) as usize).min(2)
    }

    /// The phrase bar `bar` belongs to.
    pub fn phrase_at(&self, bar: usize) -> Option<&Phrase> {
        self.phrases.iter().find(|p| p.bar <= bar && bar < p.bar + p.bars)
    }

    /// Who has the tune in bar `bar`.
    pub fn tune(&self, bar: usize) -> Option<usize> {
        self.phrase_at(bar).map(|p| p.tune)
    }

    /// Whether bar `bar` is in the middle section.
    pub fn in_middle(&self, bar: usize) -> bool {
        self.middle
            .as_ref()
            .is_some_and(|m| m.bar <= bar && bar < m.bar + m.chords.len())
    }
}

#[cfg(test)]
mod tests {
    use bf_core::grid::Grid;
    use bf_core::harmony::{NOTE_PC, SCALES, chords_for, scale};

    use super::super::fight_map::Reads;
    use super::super::guide::{GENERAL, JAZZ};
    use super::*;

    fn harmony(key: &str, scale_name: &str, loop_: &[&str]) -> (Grid, Harmony) {
        let grid = Grid::new(140.0);
        let loop_: Vec<String> = loop_.iter().map(|s| s.to_string()).collect();
        let intro = vec![loop_[0].clone(), loop_[loop_.len() - 1].clone()];
        let chords = chords_for(&intro, &loop_, &[], grid.n_bars);
        let h = Harmony::new(&grid, key, scale(scale_name).unwrap(), chords, Some(loop_), 2).unwrap();
        (grid, h)
    }

    /// A map of a fight from bar 2 to a K.O. inside bar `end_bar`.
    fn map(grid: &Grid, end_bar: usize) -> FightMap {
        let t_ko = (end_bar as f64 + 0.6) * grid.bar;
        FightMap::of_events(&[], grid.s16, grid.t_fight, t_ko, 0, [&Reads::ANY, &Reads::ANY])
    }

    #[test]
    fn the_ramp_runs_from_fight_to_the_ko() {
        let (grid, h) = harmony("D", "minor", &["Dm", "Gm", "A7", "Dm"]);
        let p = SongPlan::new(&map(&grid, 30), &h, &GENERAL, 0, true);
        assert_eq!((p.fight_bar, p.end_bar), (2, 30));
        assert_eq!(p.ramp(p.fight16 as f64), 0.0);
        assert_eq!(p.ramp(p.end16 as f64), 1.0);
        assert_eq!(p.ramp(-5.0), 0.0);
        assert_eq!(p.ramp(1e6), 1.0);
        assert_eq!(p.level(p.fight16 as f64), 0);
        assert_eq!(p.level((p.fight16 + p.end16) as f64 / 2.0), 1);
        assert_eq!(p.level(p.end16 as f64), 2);
    }

    #[test]
    fn the_fighters_take_turns_a_phrase_each() {
        let (grid, h) = harmony("D", "minor", &["Dm", "Gm", "A7", "Dm"]);
        let p = SongPlan::new(&map(&grid, 13), &h, &GENERAL, 1, false);
        let turns: Vec<(usize, usize, usize)> = p.phrases.iter().map(|x| (x.bar, x.bars, x.tune)).collect();
        assert_eq!(
            turns,
            [(2, 2, 1), (4, 2, 0), (6, 2, 1), (8, 2, 0), (10, 2, 1), (12, 2, 0)]
        );
        assert_eq!(
            (p.tune(2), p.tune(5), p.tune(13), p.tune(14), p.tune(1)),
            (Some(1), Some(0), Some(0), None, None)
        );
        // an odd number of bars: the last phrase stops with the fight
        let p = SongPlan::new(&map(&grid, 6), &h, &GENERAL, 0, false);
        assert_eq!(
            p.phrases.last(),
            Some(&Phrase {
                bar: 6,
                bars: 1,
                tune: 0
            })
        );
    }

    #[test]
    fn a_fighter_that_brings_its_own_tune_has_it_in_its_own_bars() {
        let (grid, h) = harmony("D", "minor", &["Dm", "Gm", "A7", "Dm"]);
        let mut p = SongPlan::new(&map(&grid, 13), &h, &GENERAL, 1, false);
        let as_it_was = p.clone();
        p.give(0, &[], 2);
        assert_eq!(p, as_it_was);
        p.give(0, &[2, 3, 4, 9], 2);
        let turns: Vec<(usize, usize, usize)> = p.phrases.iter().map(|x| (x.bar, x.bars, x.tune)).collect();
        assert_eq!(
            turns,
            [
                (2, 2, 0),
                (4, 1, 0),
                (5, 2, 1),
                (7, 2, 1),
                (9, 1, 0),
                (10, 2, 1),
                (12, 2, 1)
            ]
        );
    }

    #[test]
    fn the_middle_section_of_a_d_minor_fight() {
        let (grid, h) = harmony("D", "minor", &["Dm", "Gm", "A7", "Dm"]);
        // 29 fight bars (2..=30): 8 bars of middle on the loop boundary nearest the midpoint (16.5)
        let p = SongPlan::new(&map(&grid, 30), &h, &GENERAL, 0, true);
        let m = p.middle.clone().unwrap();
        assert_eq!(m.bar, 18);
        assert_eq!(m.chords, ["Gm", "Gm", "Dm", "Dm", "Bb7", "Bb7", "A7", "A7"]);
        assert!(p.in_middle(18) && p.in_middle(25) && !p.in_middle(26) && !p.in_middle(17));
        // the same in the Jazz guide
        assert_eq!(
            SongPlan::new(&map(&grid, 30), &h, &JAZZ, 0, true)
                .middle
                .unwrap()
                .chords,
            m.chords
        );
        // not asked for (a pinned fighter, or one not converted): none
        assert_eq!(SongPlan::new(&map(&grid, 30), &h, &GENERAL, 0, false).middle, None);
    }

    #[test]
    fn a_short_fight_gets_four_bars_or_none() {
        let (grid, h) = harmony("D", "minor", &["Dm", "Gm", "A7", "Dm"]);
        // 19 fight bars (2..=20): the boundary nearest 11.5 is 10 or 14 -> 10 (the earlier), 4 bars, every other chord
        let m = SongPlan::new(&map(&grid, 20), &h, &GENERAL, 0, true).middle.unwrap();
        assert_eq!((m.bar, m.chords.len()), (10, 4));
        assert_eq!(m.chords, ["Gm", "Dm", "Bb7", "A7"]);
        // a three-bar fight has phrases and no middle; so has a K.O. in the first bar
        let p = SongPlan::new(&map(&grid, 4), &h, &GENERAL, 0, true);
        assert_eq!((p.phrases.len(), p.middle), (2, None));
        let p = SongPlan::new(&map(&grid, 2), &h, &GENERAL, 0, true);
        assert_eq!((p.phrases.len(), p.middle.clone()), (1, None));
        assert!(p.ramp(p.fight16 as f64 + 1.0) > 0.0);
    }

    #[test]
    fn an_eight_bar_loop_falls_back_to_the_half_loop_point() {
        let (grid, h) = harmony("D", "minor", &["Dm", "Dm", "Gm", "Gm", "A7", "A7", "Dm", "Dm"]);
        // fight bars 2..=27 (26 bars): boundaries 2, 10, 18, 26; the midpoint is 15, nearest 18 (10 is 5 away): 62%
        // 8 bars from 18 would end 1 bar before the K.O. bar: the short middle section has room
        let m = SongPlan::new(&map(&grid, 27), &h, &GENERAL, 0, true).middle.unwrap();
        assert_eq!((m.bar, m.chords.len()), (18, 4));
        // fight bars 2..=33 (32 bars): midpoint 18, boundary 18 is 50%
        let m = SongPlan::new(&map(&grid, 33), &h, &GENERAL, 0, true).middle.unwrap();
        assert_eq!(m.bar, 18);
        // fight bars 2..=23 (22 bars, short): midpoint 13; boundaries 10 (36%) and 18 (73%) are out, nearest is 10:
        // refused, so the half-loop points: 14 is nearest (55%)
        let m = SongPlan::new(&map(&grid, 23), &h, &GENERAL, 0, true).middle.unwrap();
        assert_eq!((m.bar, m.chords.len()), (14, 4));
    }

    #[test]
    fn every_key_and_scale_spells_a_middle_that_parses() {
        for (letter, _) in NOTE_PC {
            for acc in ["", "b", "#"] {
                let key = format!("{letter}{acc}");
                for (scale_name, steps) in SCALES {
                    let home = format!("{key}{}", if steps.contains(&3) { "m" } else { "" });
                    let (_, h) = harmony(&key, scale_name, &[&home, &home, &home, &home]);
                    for g in [&GENERAL, &JAZZ] {
                        let chords = middle_chords(&h, g, 8).unwrap_or_else(|| panic!("{key} {scale_name}"));
                        assert_eq!(chords.len(), 8);
                        // the last chord is the key's dominant seventh: it leads home
                        let last = parse_chord(&chords[7]).unwrap();
                        assert_eq!(last.root, (h.key_pc + 7).rem_euclid(12), "{key} {scale_name}");
                        assert_eq!(last.intervals, &[0, 4, 7, 10]);
                    }
                }
            }
        }
    }
}
