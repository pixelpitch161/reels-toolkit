//! The match record: the typed turn log a match is played into.
//!
//! Times are in seconds from frame 0, on the clock's grid ([`crate::time::Clock`]). Fighters are named by their
//! index, side by side in line-up order; sides by their number (0 the left, 1 the right, or a Free For All's own).

use crate::kit::{Form, Level, Size};
use crate::lineup::Kind;
use crate::power::What;
use crate::stage::Sq;
use crate::time::Clock;
use serde::Serialize;

/// A whole match, turn by turn.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Match {
    /// The kind of match.
    pub kind: Kind,
    /// The stage's side in squares.
    pub stage: u8,
    /// The seed it was played from.
    pub seed: u64,
    /// The video's clock.
    pub clock: Clock,
    /// The fighters, side by side in line-up order.
    pub fighters: Vec<FighterInfo>,
    /// The sides in the order they open: two sides the opener then the other (a one on one's first round), a Free
    /// For All its drawn turn order.
    pub order: Vec<u8>,
    /// Every turn played, from turn 1.
    pub turns: Vec<Turn>,
    /// When each special lit up for its holder, in time order.
    pub unlocks: Vec<Unlock>,
    /// A one on one's round winners in order (empty for the other kinds).
    pub rounds: Vec<u8>,
    /// The winning side, or `None` when the turns ran out first.
    pub winner: Option<u8>,
    /// The turn that landed the K.O.
    pub ko_turn: Option<u32>,
    /// When the K.O. dive landed.
    pub t_ko: Option<f64>,
}

/// One fighter as it started.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct FighterInfo {
    /// Its side.
    pub side: u8,
    /// Its roster key.
    pub name: String,
    /// Its size at the start.
    pub size: Size,
    /// Its start square.
    pub start: Sq,
}

/// One two-bar turn.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Turn {
    /// Its number, from 1.
    pub n: u32,
    /// The round it belongs to (1 outside a one on one; a round card's is the round it opens).
    pub round: u8,
    /// The side whose turn it is (a round card's: the side that opens the next round).
    pub side: u8,
    /// The fighter that moved, if any.
    pub mover: Option<usize>,
    /// When the turn starts.
    pub t_start: f64,
    /// When its push lands: the one of its second bar.
    pub t_one: f64,
    /// When it ends.
    pub t_end: f64,
    /// What the mover did.
    pub play: TurnPlay,
    /// The stickies that popped at its start.
    pub pops: Vec<TimedEvent>,
    /// The mover's steps: when, and onto which square (empty unless recorded).
    pub steps: Vec<(f64, Sq)>,
    /// What the play did, in order.
    pub events: Vec<TimedEvent>,
    /// Cracked squares that gave way on its one, after the play.
    pub falls: Vec<(f64, Sq)>,
    /// The fighters that went off this turn, pops and falls included.
    pub outs: Vec<Out>,
    /// How many fighters each side has on the stage at its end, by side.
    pub on_stage: Vec<u8>,
    /// The fighters teetering on an edge square at its end.
    pub teetering: Vec<usize>,
    /// The floor at its end (empty unless recorded).
    pub floor: Floor,
}

/// What the mover did with its turn.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TurnPlay {
    /// Its own power.
    Move,
    /// A special.
    Special {
        /// LV2, LV3 or LOW.
        level: Level,
        /// Its name.
        name: String,
        /// Its form.
        form: Form,
    },
    /// A push at nobody.
    Nobody,
    /// A one on one's round card: no mover, and both fighters back on their start squares at its end.
    RoundCard {
        /// The round it opens.
        round: u8,
        /// Rounds won so far, by side.
        score: [u8; 2],
    },
    /// No play: the stickies at its start ended the round or the match, or left its side nobody to move.
    Over,
}

/// One thing that happened in a turn, timed.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct TimedEvent {
    /// When it lands.
    pub t: f64,
    /// When it is struck: a beat before it lands when it puts someone out (beat 4 for a push on the one), else `t`.
    pub t_strike: f64,
    /// What happened.
    pub what: What,
}

/// A fighter going off the stage.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Out {
    /// When its dive lands.
    pub t: f64,
    /// The fighter.
    pub who: usize,
    /// Who sent it off (`None` for a square giving way under it).
    pub by: Option<usize>,
    /// Its last square on the stage.
    pub over: Sq,
    /// Whether it fell into a hole rather than over an edge.
    pub hole: bool,
    /// Whether it was sent off by its own side.
    pub friendly: bool,
}

/// The floor's marks at a turn's end, each list sorted.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Floor {
    /// Fallen-in squares.
    pub holes: Vec<Sq>,
    /// Wall squares standing.
    pub walls: Vec<Sq>,
    /// Cracked squares not yet fallen in.
    pub cracks: Vec<Sq>,
    /// Wet squares.
    pub wet: Vec<Sq>,
}

/// A special lighting up for its holder: from the clock, back from a recharge, or a LOW lit.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Unlock {
    /// When it lit.
    pub t: f64,
    /// The fighter holding the set.
    pub holder: usize,
    /// The holder's side.
    pub side: u8,
    /// The level that lit.
    pub level: Level,
}
