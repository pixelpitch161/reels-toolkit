//! Everything a fight is played from.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use bf_core::dmath;
use bf_core::fightfile::{self, FightFile, NameStatus};

use crate::clock::Clock;
use crate::kit::{Kit, kit, no_moves};
use crate::lineup::{Kind, Start, formation};
use crate::stage::{PLAIN, Sq, Stage, StageMap, plain, ready};
use crate::tuning;

/// Why a set-up was refused, in plain words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiveError(pub String);

impl fmt::Display for DiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for DiveError {}

impl From<crate::stage::StageError> for DiveError {
    fn from(e: crate::stage::StageError) -> DiveError {
        DiveError(e.0)
    }
}

/// The stage somebody chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The plain square, sized by the number of fighters.
    Plain,
    /// A ready stage, by its key.
    Ready(&'static str),
    /// A stage of the user's own.
    Own(StageMap),
}

impl Pick {
    /// The stage a fight file names, with its rows for a stage of the user's own.
    pub fn from_words(stage: &str, map: &[String]) -> Result<Pick, DiveError> {
        match stage {
            PLAIN => Ok(Pick::Plain),
            fightfile::OWN_STAGE => Ok(Pick::Own(StageMap::parse(map)?)),
            key => match ready(key) {
                Some(r) => Ok(Pick::Ready(r.key)),
                None => Err(DiveError(format!("there is no stage called {key:?}"))),
            },
        }
    }

    /// Its word in a fight file.
    pub fn word(&self) -> &'static str {
        match self {
            Pick::Plain => PLAIN,
            Pick::Ready(key) => key,
            Pick::Own(_) => fightfile::OWN_STAGE,
        }
    }

    /// Its shape for `heads` fighters.
    pub fn map(&self, heads: usize) -> StageMap {
        match self {
            Pick::Plain => StageMap::square(plain(heads)),
            Pick::Ready(key) => ready(key).expect("a ready stage's key").map(),
            Pick::Own(map) => map.clone(),
        }
    }
}

/// Everything a fight is played from.
#[derive(Clone, Debug)]
pub struct Setup {
    /// The kind of fight.
    pub kind: Kind,
    /// Each side's fighters in line-up order.
    pub sides: Vec<Vec<&'static Kit>>,
    /// The stage somebody chose.
    pub pick: Pick,
    /// Its shape, with its ways worked out.
    pub stage: Arc<Stage>,
    /// The start squares, fighter by fighter, side by side.
    pub squares: Vec<Sq>,
    /// Even: every fighter's own hit strength, side by side too ([`tuning::even`]).
    pub even: Vec<f64>,
    /// The video's clock.
    pub clock: Clock,
    /// Pace: how hard everybody hits.
    pub pace: f64,
    /// Home: how hard each side hits, one a side.
    pub home: Vec<f64>,
    /// The seed.
    pub seed: u64,
}

impl Setup {
    /// A set-up from the fighters' roster keys, side by side (a Free For All: one a side). `squares` None takes the
    /// formation's; Pace is the first guess for the stage and Home is even.
    ///
    /// # Errors
    /// In plain words: a fighter without moves here, numbers that don't fit the kind, a stage that is too big, too
    /// small or in pieces, or squares that are off it or taken twice.
    pub fn new(
        kind: Kind,
        names: &[Vec<String>],
        pick: Pick,
        start: Start,
        squares: Option<Vec<Sq>>,
        clock: Clock,
        seed: u64,
    ) -> Result<Setup, DiveError> {
        let refuse = |words: &str| Err(DiveError(words.to_string()));
        let mut sides = Vec::with_capacity(names.len());
        for side in names {
            let kits = side.iter().map(|n| kit(n).ok_or_else(|| DiveError(no_moves(n))));
            sides.push(kits.collect::<Result<Vec<_>, _>>()?);
        }
        let counts: Vec<usize> = sides.iter().map(Vec::len).collect();
        if !kind.fits(&counts) {
            return refuse(match kind {
                Kind::Duel => "a one on one has one fighter a side",
                Kind::Teams => "teams are 2 to 4 fighters a side, the same number on both",
                Kind::FreeForAll => "a Free For All has 3 to 6 fighters",
            });
        }
        let heads = counts.iter().sum();
        let map = pick.map(heads);
        map.check(heads)?;
        let stage = Stage::new(map);
        let squares = match squares {
            Some(s) => s,
            None if !start.fits(kind) || matches!(start, Start::Dice | Start::Hand) => {
                return refuse("this start needs its squares");
            }
            None => match formation(&stage, &counts, start) {
                Some(s) => s,
                None => return refuse("a side has too little room to start on this stage"),
            },
        };
        let apart = squares.iter().collect::<BTreeSet<_>>().len() == squares.len();
        if squares.len() != heads || !apart || !squares.iter().all(|&s| stage.map.on(s)) {
            return refuse("start squares must be on the stage, one a fighter");
        }
        Ok(Setup {
            kind,
            even: sides.iter().flatten().map(|k| tuning::even(kind, heads, k)).collect(),
            home: vec![1.0; sides.len()],
            pace: first_pace(kind, &pick, stage.n(), &sides, &clock),
            sides,
            pick,
            stage: Arc::new(stage),
            squares,
            clock,
            seed,
        })
    }

    /// The set-up a Stage Dive fight file holds, played from `seed`, with the dials it was saved with.
    ///
    /// # Errors
    /// A file of another game, one that `validate` refuses (every name counts as known here), or what
    /// [`Setup::new`] refuses.
    pub fn from_fight_file(ff: &FightFile, seed: u64) -> Result<Setup, DiveError> {
        if ff.game != fightfile::Game::StageDive {
            return Err(DiveError("not a Stage Dive file".to_string()));
        }
        ff.validate(&|_| NameStatus::Known)
            .map_err(|e| DiveError(e.to_string()))?;
        let d = &ff.dive;
        let kind = Kind::from_word(&d.kind).ok_or_else(|| DiveError("no such kind of fight".to_string()))?;
        let start = Start::from_word(&d.start).ok_or_else(|| DiveError("no such start".to_string()))?;
        let squares = (!d.squares.is_empty()).then(|| {
            let at = |x: u8| i8::try_from(x).unwrap_or(i8::MAX);
            d.squares.iter().map(|&[c, r]| Sq::new(at(c), at(r))).collect()
        });
        let pick = Pick::from_words(&d.stage, &d.map)?;
        let mut s = Setup::new(
            kind,
            &d.sides,
            pick,
            start,
            squares,
            Clock::of_tempo(ff.tempo_bpm),
            seed,
        )?;
        if d.pace > 0.0 {
            s.pace = d.pace;
        }
        if !d.home.is_empty() {
            s.home.clone_from(&d.home);
        }
        Ok(s)
    }

    /// How many fighters there are.
    pub fn heads(&self) -> usize {
        self.sides.iter().map(Vec::len).sum()
    }

    /// Every fighter's side, in line-up order.
    pub fn side_of(&self) -> Vec<u8> {
        (0u8..)
            .zip(&self.sides)
            .flat_map(|(i, s)| s.iter().map(move |_| i))
            .collect()
    }

    /// Every fighter's hit strength, in line-up order: its own times its side's Home.
    pub fn strengths(&self) -> Vec<f64> {
        let home = self
            .sides
            .iter()
            .zip(&self.home)
            .flat_map(|(s, &h)| s.iter().map(move |_| h));
        self.even.iter().zip(home).map(|(even, home)| even * home).collect()
    }

    /// The same fight with its two dials set: Pace, and every side's Home ([`crate::dial::dial`] finds them).
    pub fn with_dials(&self, pace: f64, home: &[f64]) -> Setup {
        Setup {
            pace,
            home: home.to_vec(),
            ..self.clone()
        }
    }

    /// The same fight from another seed.
    pub fn with_seed(&self, seed: u64) -> Setup {
        Setup { seed, ..self.clone() }
    }
}

/// A first guess for the pace, from the stage, the tempo and who fights.
fn first_pace(kind: Kind, pick: &Pick, squares: usize, sides: &[Vec<&'static Kit>], clock: &Clock) -> f64 {
    let heads = sides.iter().map(Vec::len).sum();
    let stage = match pick {
        Pick::Own(_) => tuning::pace_by_size(kind, squares, heads),
        _ => tuning::pace(kind, pick.word(), heads),
    };
    let slow = sides.iter().flatten().map(|k| dmath::ln(tuning::slow(kind, heads, k)));
    stage * tuning::at_tempo(clock) * dmath::exp(slow.sum::<f64>() / heads as f64)
}

/// One fighter against another on the plain square at 118 bpm.
#[cfg(test)]
pub(crate) fn a_duel(one: &str, other: &str) -> Setup {
    let names = [vec![one.to_string()], vec![other.to_string()]];
    let clock = Clock::of_tempo(118.0);
    Setup::new(Kind::Duel, &names, Pick::Plain, Start::Line, None, clock, 1).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(sides: &[&[&str]]) -> Vec<Vec<String>> {
        sides
            .iter()
            .map(|s| s.iter().map(|n| (*n).to_string()).collect())
            .collect()
    }

    fn new(kind: Kind, sides: &[&[&str]], pick: Pick, start: Start) -> Result<Setup, DiveError> {
        Setup::new(kind, &names(sides), pick, start, None, Clock::of_tempo(118.0), 1)
    }

    #[test]
    fn a_set_up_knows_its_stage_and_squares() {
        let s = new(
            Kind::Teams,
            &[&["FLUTE", "TUBA"], &["HORN", "FLUTE"]],
            Pick::Ready("twin"),
            Start::Line,
        )
        .unwrap();
        assert_eq!(s.stage.n(), 36);
        assert_eq!(s.squares, [Sq::new(0, 1), Sq::new(2, 1), Sq::new(0, 8), Sq::new(2, 8)]);
        assert_eq!((s.heads(), s.side_of()), (4, vec![0, 0, 1, 1]));
        assert_eq!(s.home, [1.0, 1.0]);
        // (the pace of its stage, a little more or less for who fights)
        let pace = tuning::pace(Kind::Teams, "twin", 4);
        assert!((pace * 0.5..pace * 2.0).contains(&s.pace), "{} {pace}", s.pace);
        let plain = new(Kind::Duel, &[&["FLUTE"], &["TUBA"]], Pick::Plain, Start::Line).unwrap();
        assert_eq!(plain.stage.n(), 25);
    }

    #[test]
    fn refused_in_plain_words() {
        let words = |r: Result<Setup, DiveError>| r.unwrap_err().0;
        let duel: &[&[&str]] = &[&["FLUTE"], &["TUBA"]];
        assert_eq!(
            words(new(Kind::Teams, duel, Pick::Plain, Start::Line)),
            "teams are 2 to 4 fighters a side, the same number on both"
        );
        assert_eq!(
            words(new(
                Kind::Duel,
                &[&["TARGET DUMMY"], &["TUBA"]],
                Pick::Plain,
                Start::Line
            )),
            "TARGET DUMMY has no Stage Dive moves yet"
        );
        assert_eq!(
            words(new(Kind::Duel, duel, Pick::Plain, Start::Dice)),
            "this start needs its squares"
        );
        assert_eq!(
            words(new(Kind::Duel, duel, Pick::Plain, Start::Apart)),
            "this start needs its squares"
        );
        let four: &[&[&str]] = &[&["FLUTE"; 4], &["TUBA"; 4]];
        assert_eq!(
            words(new(Kind::Teams, four, Pick::Ready("club"), Start::Line)),
            "16 squares are too few for 8 fighters"
        );
        assert_eq!(
            Pick::from_words("moon", &[]),
            Err(DiveError("there is no stage called \"moon\"".into()))
        );
    }

    #[test]
    fn a_fight_file_brings_its_dials() {
        let text = include_str!("../../../fights/dive/trumpet_vs_tuba_duel.toml");
        let mut ff = FightFile::parse(text).unwrap();
        let s = Setup::from_fight_file(&ff, 7).unwrap();
        assert_eq!((s.kind, s.seed, s.pick.clone()), (Kind::Duel, 7, Pick::Plain));
        ff.dive.pace = 2.0;
        ff.dive.home = vec![1.0, 1.5];
        let t = Setup::from_fight_file(&ff, 7).unwrap();
        assert_eq!((t.pace, t.home.clone()), (2.0, vec![1.0, 1.5]));
        assert!((t.strengths()[1] / 1.5 - s.strengths()[1] / s.home[1]).abs() < 1e-12);
        ff.game = fightfile::Game::Boxing;
        assert_eq!(Setup::from_fight_file(&ff, 7).unwrap_err().0, "not a Stage Dive file");
    }
}
