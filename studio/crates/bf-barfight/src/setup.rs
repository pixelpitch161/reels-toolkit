//! A Bar Fight's set-up (design sections 5.1, 5.3 and 9): what a match is played from, read from its fight file by
//! [`Setup::from_fight_file`], which says in plain words why a fight file cannot be a Bar Fight.
//!
//! The clock is the file's tempo snapped to a whole number of bars in 61 s, as every episode's is, moved a bar where that
//! lets either side land the K.O. ([`clock_at`]). A tempo at which no turn's first hit lands in the K.O. window is
//! refused.

use std::fmt;

use bf_core::fightfile::{BarSettings, FightFile, Game};

use crate::kit::{Kit, kit};
use crate::time::{Clock, clock_at, ko_turns};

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
    /// The tempo is too slow: no turn's first hit lands in the K.O. window (at 19 bars; every count from 20 up has one).
    Tempo,
}

impl fmt::Display for BarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BarError::Boxing => write!(f, "This fight file is a boxing fight, not a Bar Fight"),
            BarError::Fighters => write!(f, "A Bar Fight needs exactly two fighters"),
            BarError::NoKit(name) => write!(f, "{name} has no Bar Fight moves yet"),
            BarError::Tempo => write!(f, "Bar Fight needs a faster tempo (at least 73 bpm)"),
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
        if ko_turns(&clock).is_empty() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::LEAD_IN;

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
    /// leaves out), its damage scale and the seed; at 118 bpm the clock is Bar Fight's, 30 bars.
    #[test]
    fn setup_reads_the_fight_file() {
        let mut ff = bar_file("TRUMPET", "TUBA", 118.0);
        ff.dmg_scale = 0.75;
        let s = Setup::from_fight_file(&ff, 77).expect("a Bar Fight");
        assert_eq!(s.names, ["TRUMPET", "TUBA"]);
        assert_eq!(
            [s.kits[0].attack.name, s.kits[1].attack.name],
            ["Red carpet", "The bell"]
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
        assert_eq!((s.clock.bars, s.clock), (30, clock_at(118.0)));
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
            assert_eq!(e.to_string(), "TARGET DUMMY has no Bar Fight moves yet");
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
        assert_eq!(e.to_string(), "Bar Fight needs a faster tempo (at least 73 bpm)");
    }

    /// R13: a tempo with no K.O. turn is refused in plain words. At 18 bars turn 7's first hit lands at 0:47.4 and turn
    /// 8's at 0:54.2, either side of the window; at 73 bpm (19 bars) turn 8's lands at 0:51.4, and every faster tempo has
    /// a K.O. turn.
    #[test]
    fn setup_refuses_a_tempo_with_no_ko_turn() {
        let clock = |tempo| Setup::from_fight_file(&bar_file("TRUMPET", "TUBA", tempo), 1).map(|s| s.clock);
        let slow = Clock::of_tempo(71.0).with_lead(LEAD_IN);
        assert_eq!((slow.bars, ko_turns(&slow)), (18, vec![]));
        let e = clock(71.0).expect_err("too slow");
        assert_eq!(e, BarError::Tempo);
        assert_eq!(e.to_string(), "Bar Fight needs a faster tempo (at least 73 bpm)");
        for tempo in 73..=300 {
            let c = clock(f64::from(tempo)).expect("fast enough");
            assert!(!ko_turns(&c).is_empty(), "{tempo} bpm: {} bars", c.bars);
        }
    }
}
