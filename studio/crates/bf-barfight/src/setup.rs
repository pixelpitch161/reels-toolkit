//! A Bar Fight's set-up (design sections 5.1, 5.3 and 9): what a match is played from, read from its fight file by
//! [`Setup::from_fight_file`], which says in plain words why a fight file cannot be a Bar Fight.
//!
//! The clock is the file's tempo snapped to a whole number of bars in 61 s, as every episode's is, but never 25 bars,
//! where no turn's first hit lands in the K.O. window: [`fit_bars`] moves such a fight to 24 or 26 bars, at their own
//! tempo. A tempo so slow that no turn's first hit lands in the window at all is refused.

use std::fmt;

use bf_core::fightfile::{BarSettings, FightFile, Game};
use bf_core::grid::loop_bpm;

use crate::kit::{Kit, kit};
use crate::time::{Clock, fit_bars};

/// A video's length, in seconds: every episode's.
const VIDEO: f64 = 61.0;
/// Beats in a bar.
const BEATS: u32 = 4;

/// What a Bar Fight is played from ([`crate::play::run`]).
#[derive(Clone, Debug)]
pub struct Setup {
    /// The fighters' roster keys: side A's (the fight file's first), then side B's.
    pub names: [String; 2],
    /// Their kits, in the same order.
    pub kits: [&'static Kit; 2],
    /// Balls a side, cover and mix.
    pub bar: BarSettings,
    /// The clock the match is played to (see the module's notes).
    pub clock: Clock,
    /// Each side's damage handicap: the file's, 1.0 where it gives none.
    pub handicap: [f64; 2],
    /// The damage scale both sides share.
    pub dmg_scale: f64,
    /// The match's seed.
    pub seed: u64,
}

/// Why a fight file cannot be played as a Bar Fight. Its text ([`fmt::Display`]) says so in plain words.
#[derive(Clone, Debug, PartialEq)]
pub enum BarError {
    /// The file is a boxing fight.
    Boxing,
    /// The file does not name exactly two fighters.
    Fighters,
    /// The fighter with this roster key has no Bar Fight kit (TARGET DUMMY, or a fighter added since).
    NoKit(String),
    /// The tempo is too slow: no turn's first hit lands in the K.O. window.
    Tempo,
}

impl fmt::Display for BarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BarError::Boxing => write!(f, "This fight file is a boxing fight, not a Bar Fight"),
            BarError::Fighters => write!(f, "A Bar Fight needs exactly two fighters"),
            BarError::NoKit(name) => write!(f, "{name} has no Bar Fight shots yet"),
            BarError::Tempo => write!(f, "Bar Fight needs a faster tempo (at least 95 bpm)"),
        }
    }
}

impl std::error::Error for BarError {}

impl Setup {
    /// The set-up of the Bar Fight `ff` with the seed `seed`: its two fighters and their kits, its `[bar_fight]`
    /// settings, the clock of its tempo (see the module's notes), its handicaps (1.0 for any it leaves out) and its
    /// damage scale. Refused, in this order: a boxing file, a file that does not name two fighters, a fighter with no
    /// Bar Fight kit (side A's first), a tempo with no K.O. turn.
    ///
    /// # Errors
    /// The [`BarError`] that says why.
    pub fn from_fight_file(ff: &FightFile, seed: u64) -> Result<Setup, BarError> {
        if ff.game != Game::BarFight {
            return Err(BarError::Boxing);
        }
        let [a, b] = &ff.fighters[..] else {
            return Err(BarError::Fighters);
        };
        let kit_of = |name: &String| kit(name).ok_or_else(|| BarError::NoKit(name.clone()));
        let kits = [kit_of(a)?, kit_of(b)?];
        let clock = clock_at(ff.tempo_bpm);
        if clock.ko_turns().is_empty() {
            return Err(BarError::Tempo);
        }
        let handicap = |side: usize| ff.handicap.get(side).copied().unwrap_or(1.0);
        Ok(Setup {
            names: [a.clone(), b.clone()],
            kits,
            bar: ff.bar,
            clock,
            handicap: [handicap(0), handicap(1)],
            dmg_scale: ff.dmg_scale,
            seed,
        })
    }
}

/// The clock of a Bar Fight at `tempo_bpm` (see the module's notes): the tempo's own, or where it snaps to 25 bars the
/// clock of exactly the bar count [`fit_bars`] moves it to.
fn clock_at(tempo_bpm: f64) -> Clock {
    let clock = Clock::of_tempo(tempo_bpm);
    let bars = fit_bars(clock.bars, tempo_bpm);
    if bars == clock.bars {
        return clock;
    }
    // the tempo of `bars` bars of four beats in the video, as the grid snaps it
    let beats = f64::from(bars * BEATS);
    Clock::of_tempo(loop_bpm(beats * 60.0 / VIDEO, VIDEO, BEATS))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A boxing fight of the Studio's: FLUTE vs CLARINET at 132 bpm, handicaps 5.3 and 0.36.
    const BOXING: &str = include_str!("../../../fights/flute_vs_clarinet.toml");

    /// The boxing fight as a Bar Fight of `a` and `b` at `tempo_bpm`, 2 a side, cover 0.25, mix 1, its other settings
    /// as they are.
    fn bar_file(a: &str, b: &str, tempo_bpm: f64) -> FightFile {
        let mut ff = FightFile::parse(BOXING).expect("the boxing fight parses");
        ff.game = Game::BarFight;
        ff.bar = BarSettings {
            balls: 2,
            cover: 0.25,
            mix: 1.0,
        };
        ff.fighters = vec![a.to_string(), b.to_string()];
        ff.tempo_bpm = tempo_bpm;
        ff
    }

    /// The set-up reads the file: its fighters and their kits in order, its settings, its handicaps (1.0 for one it
    /// leaves out), its damage scale and the seed; at 118 bpm the clock is the tempo's, 30 bars.
    #[test]
    fn setup_reads_the_fight_file() {
        let mut ff = bar_file("TRUMPET", "TUBA", 118.0);
        ff.dmg_scale = 0.75;
        let s = Setup::from_fight_file(&ff, 77).expect("a Bar Fight");
        assert_eq!(s.names, ["TRUMPET", "TUBA"]);
        assert_eq!(
            [s.kits[0].attack.name, s.kits[1].attack.name],
            ["Valve combo", "The bell"]
        );
        assert_eq!(s.kits.map(|k| k.fighter), ["TRUMPET", "TUBA"]);
        assert_eq!(
            s.bar,
            BarSettings {
                balls: 2,
                cover: 0.25,
                mix: 1.0
            }
        );
        assert_eq!((s.clock.bars, s.clock), (30, Clock::of_tempo(118.0)));
        assert_eq!((s.handicap, s.dmg_scale, s.seed), ([5.3, 0.36], 0.75, 77));
        ff.handicap = vec![0.8];
        assert_eq!(Setup::from_fight_file(&ff, 77).map(|s| s.handicap), Ok([0.8, 1.0]));
        ff.handicap = Vec::new();
        assert_eq!(Setup::from_fight_file(&ff, 77).map(|s| s.handicap), Ok([1.0, 1.0]));
    }

    /// A fighter with no Bar Fight kit is refused in plain words, never a panic, on either side.
    #[test]
    fn setup_refuses_a_fighter_without_kit() {
        for (a, b) in [("TRUMPET", "TARGET DUMMY"), ("TARGET DUMMY", "TRUMPET")] {
            let e = Setup::from_fight_file(&bar_file(a, b, 118.0), 1).expect_err("TARGET DUMMY has no kit");
            assert_eq!(e, BarError::NoKit("TARGET DUMMY".to_string()));
            assert_eq!(e.to_string(), "TARGET DUMMY has no Bar Fight shots yet");
        }
        // side A's is named where both have none
        let e = Setup::from_fight_file(&bar_file("NOBODY", "TARGET DUMMY", 118.0), 1);
        assert_eq!(e.map(|s| s.names), Err(BarError::NoKit("NOBODY".to_string())));
    }

    /// A boxing file, and a file with other than two fighters, are refused in plain words; a boxing file is refused
    /// first, as its fighters need no Bar Fight kit.
    #[test]
    fn setup_refuses_what_is_no_bar_fight() {
        let boxing = FightFile::parse(BOXING).expect("the boxing fight parses");
        let e = Setup::from_fight_file(&boxing, 1).expect_err("a boxing fight");
        assert_eq!(e, BarError::Boxing);
        assert_eq!(e.to_string(), "This fight file is a boxing fight, not a Bar Fight");
        let mut dummy = boxing;
        dummy.fighters = vec!["TARGET DUMMY".to_string(), "TUBA".to_string()];
        assert_eq!(Setup::from_fight_file(&dummy, 1).map(|s| s.seed), Err(BarError::Boxing));
        for fighters in [vec!["TRUMPET"], vec!["TRUMPET", "TUBA", "FLUTE"], vec![]] {
            let mut ff = bar_file("TRUMPET", "TUBA", 118.0);
            ff.fighters = fighters.iter().map(|f| f.to_string()).collect();
            let e = Setup::from_fight_file(&ff, 1).expect_err("not two fighters");
            assert_eq!(e, BarError::Fighters, "{fighters:?}");
            assert_eq!(e.to_string(), "A Bar Fight needs exactly two fighters");
        }
        let e: &dyn std::error::Error = &BarError::Tempo;
        assert_eq!(e.to_string(), "Bar Fight needs a faster tempo (at least 95 bpm)");
    }

    /// At 25 bars no turn's first hit lands in the K.O. window, so a theme that snaps to 25 bars moves to the nearer of
    /// 24 and 26 bars, landing on that count exactly at its own tempo (24 x 240 / 61 = 94.43 bpm, 26 x 240 / 61 =
    /// 102.30 bpm), whose K.O. turn is 10 or 11. Every other count of the themes' tempos (96 to 172 bpm) keeps the
    /// tempo's own clock.
    #[test]
    fn setup_moves_off_25_bars() {
        for (tempo, bars, bpm, ko) in [(98.0, 24, 94.426, 10), (99.0, 26, 102.295, 11)] {
            assert_eq!(Clock::of_tempo(tempo).bars, 25, "{tempo} bpm");
            let clock = Setup::from_fight_file(&bar_file("TRUMPET", "TUBA", tempo), 1)
                .expect("a Bar Fight")
                .clock;
            assert_eq!(clock.bars, bars, "{tempo} bpm");
            assert!((clock.bpm - bpm).abs() < 0.001, "{tempo} bpm: {}", clock.bpm);
            assert!(
                (clock.bar * f64::from(bars) - 61.0).abs() < 1e-12,
                "{tempo} bpm: {}",
                clock.bar
            );
            assert_eq!(clock.ko_turns(), [ko], "{tempo} bpm");
            // the moved clock is a whole-bar clock: snapping its own tempo again changes nothing
            assert_eq!(Clock::of_tempo(clock.bpm), clock, "{tempo} bpm");
        }
        for tempo in 96..=172 {
            let tempo = f64::from(tempo);
            let own = Clock::of_tempo(tempo);
            let clock = Setup::from_fight_file(&bar_file("TRUMPET", "TUBA", tempo), 1)
                .expect("a Bar Fight")
                .clock;
            if own.bars == 25 {
                assert!(clock.bars == 24 || clock.bars == 26, "{tempo} bpm");
            } else {
                assert_eq!(clock, own, "{tempo} bpm");
            }
        }
    }

    /// R13: a tempo with no K.O. turn is refused in plain words. At 90 bpm (23 bars) turn 9's first hit lands at 0:47.7
    /// and turn 10's at 0:53.04, either side of the window; at 96 bpm (24 bars) turn 10's lands at 0:50.8.
    #[test]
    fn setup_refuses_a_tempo_with_no_ko_turn() {
        let slow = Clock::of_tempo(90.0);
        assert_eq!((slow.bars, slow.ko_turns()), (23, vec![]));
        let e = Setup::from_fight_file(&bar_file("TRUMPET", "TUBA", 90.0), 1).expect_err("too slow");
        assert_eq!(e, BarError::Tempo);
        assert_eq!(e.to_string(), "Bar Fight needs a faster tempo (at least 95 bpm)");
        for tempo in [30.0, 60.0, 92.0] {
            let e = Setup::from_fight_file(&bar_file("TRUMPET", "TUBA", tempo), 1).map(|s| s.clock);
            assert_eq!(e, Err(BarError::Tempo), "{tempo} bpm");
        }
        let clock = Setup::from_fight_file(&bar_file("TRUMPET", "TUBA", 96.0), 1)
            .expect("fast enough")
            .clock;
        assert_eq!((clock.bars, clock.ko_turns()), (24, vec![10]));
    }
}
