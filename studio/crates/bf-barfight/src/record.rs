//! A Bar Fight's record (design sections 5 and 9): the match a set-up and its seed make, turn by turn, which the story,
//! the picture and the music read. [`crate::play::run`] writes it.
//!
//! Times are seconds from frame 0 of the 61 s video, on the record's own [`Match::clock`]. A ball is its index in
//! [`Match::balls`] (side A's balls in order, then side B's), which it keeps all match. HP is shown HP: 1000 a side.
//!
//! The search's record (`run(.., false)`) is the same but for what only the picture draws: its traces keep their
//! contacts and no path, and it lists no bites, writes or marks. A story judged from either is the same.

use bf_core::fightfile::BarSettings;
use serde::{Deserialize, Serialize};

use crate::Side;
use crate::kit::{Form, Level};
use crate::page::CoverPiece;
use crate::shot::Trace;
use crate::time::Clock;
use crate::world::StatusKind;

/// A whole match, from the line-up to the K.O. (or to the clock's last turn).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Match {
    /// The fighters' roster keys: side A's (the left, the fight file's first), then side B's.
    pub names: [String; 2],
    /// The seed it was played from.
    pub seed: u64,
    /// The clock it was played to: the fight file's tempo snapped, and moved off 25 bars. Whatever reads the record
    /// times its bars by this clock, never by the file's tempo.
    pub clock: Clock,
    /// Its balls a side, cover and mix.
    pub settings: BarSettings,
    /// Every ball, side A's in order, then side B's.
    pub balls: Vec<BallInfo>,
    /// The cover printed on the page before the first shot.
    pub cover: Vec<CoverPiece>,
    /// The side that shot first: the coin toss.
    pub opener: Side,
    /// The turns in order, from turn 1.
    pub turns: Vec<Turn>,
    /// When each side's specials became ready, in time order (in the order they came where two came at once): the LV2
    /// and LV3 of both sides at 0:12 and 0:24 while the match was on, and a side's low special at the hit that took its
    /// balls under 250 in all, while it had not fired it and had a ball left.
    pub unlocks: Vec<Unlock>,
    /// The side that won: the other side's last ball popped. `None` where the clock's turns ran out first.
    pub winner: Option<Side>,
    /// The turn of the K.O.
    pub ko_turn: Option<u32>,
    /// When the K.O. landed: the time of the hit that popped the loser's last ball.
    pub t_ko: Option<f64>,
}

/// A ball as the match starts. It never moves.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BallInfo {
    /// Its side.
    pub side: Side,
    /// Its place among its side's balls, from 0.
    pub idx: u8,
    /// Its middle, across the page.
    pub x: f64,
    /// Its middle, down the page.
    pub y: f64,
    /// Its HP at the start: its share of its side's 1000.
    pub hp0: f64,
}

/// One turn: two bars. It aims in bar `2n` and its first hit lands on the one of bar `2n + 1`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    /// Its number, from 1.
    pub n: u32,
    /// Whose turn it is: the opener's on odd turns.
    pub side: Side,
    /// The ball that shot: `None` where the side lost the turn or the match ended at its aim.
    pub ball: Option<usize>,
    /// When it aims: the start of bar `2n`, where the damage left on balls goes off.
    pub t_aim: f64,
    /// When its first hit lands: the one of bar `2n + 1`.
    pub t_one: f64,
    /// When it ends, where the next turn aims.
    pub t_end: f64,
    /// What the shooter did.
    pub play: Play,
    /// What the shooter aimed at: `None` where nothing was shot, and for a special that picks its own balls (a wave,
    /// every ball, a swarm, a rewind, or a copy of one), for which no ring is drawn.
    pub aim: Option<Aim>,
    /// The ways the shot flew ([`crate::shot::Planned::traces`]).
    pub traces: Vec<Trace>,
    /// Every hit that reached a ball still in, in the order they landed: the damage left on balls going off at the
    /// aim, then the shot's.
    pub hits: Vec<Hit>,
    /// The shot's bites out of the cover, in time order.
    pub bites: Vec<Bite>,
    /// The cover the shot wrote, on the one.
    pub writes: Vec<Write>,
    /// The marks the shot left on the page, in time order: a special's.
    pub marks: Vec<Mark>,
    /// What happened to balls besides damage, in time order.
    pub status: Vec<Status>,
    /// Every ball's HP after the turn.
    pub hp: Vec<f64>,
    /// Whether the shooter opened a way: it shot to open one ([`Play::Open`]) and bit cover.
    pub opened: bool,
    /// Whether the shot flew through a hole its side opened on purpose in an earlier turn and hit an enemy ball.
    pub through_hole: bool,
}

/// What the shooter did with its turn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Play {
    /// Its normal attack.
    Shot,
    /// One of its specials. Names repeat across fighters: the turn's side and the level say whose it is.
    Special {
        /// Which of its three.
        level: Level,
        /// Its name, as its fighter's kit has it.
        name: String,
        /// Its form; for a copy, the form of the special it fired back.
        form: Form,
    },
    /// Its normal attack, fired at cover to open a way for the side's next shooter.
    Open,
    /// The side lost its turn: its only live balls were frozen, and they thawed.
    Lost,
    /// The match ended at the turn's aim: damage left on a ball went off and popped a side's last ball.
    Over,
}

/// What a shot aimed at: a ball's middle, with the target ring drawn round it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aim {
    /// The ball aimed at.
    pub ball: usize,
    /// Its middle, across the page.
    pub x: f64,
    /// Its middle, down the page.
    pub y: f64,
    /// The ring's radius.
    pub ring: f64,
}

/// A hit on a ball.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hit {
    /// When it landed: an eighth of its turn's hit bar, or the turn's aim for damage left earlier going off.
    pub t: f64,
    /// The ball hit.
    pub ball: usize,
    /// The ball whose shot it was (or that left the damage).
    pub by: usize,
    /// The turn of that shot.
    pub from_turn: u32,
    /// The HP it took off: at most what the ball had, 0 where a dome took it.
    pub damage: f64,
    /// Whether it hit a ball of the shooter's own side.
    pub friendly: bool,
    /// Whether it popped the ball.
    pub popped: bool,
    /// Whether a dome took it whole, and broke.
    pub shielded: bool,
    /// Where it landed, across the page.
    pub x: f64,
    /// Where it landed, down the page.
    pub y: f64,
}

/// A bite out of the cover: every cover cell whose middle lies within `r` of (`x`, `y`) opens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bite {
    /// When.
    pub t: f64,
    /// Its middle, across the page.
    pub x: f64,
    /// Its middle, down the page.
    pub y: f64,
    /// Its radius.
    pub r: f64,
}

/// Cover written on the page, which fills the holes under it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Write {
    /// When.
    pub t: f64,
    /// The piece written.
    pub piece: CoverPiece,
}

/// A mark a special left on the page, which stays to the end (design 5.6, SV2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    /// When.
    pub t: f64,
    /// Its middle, across the page.
    pub x: f64,
    /// Its middle, down the page.
    pub y: f64,
    /// Its radius.
    pub r: f64,
    /// The form of the special that left it, as [`Play::Special`] has it.
    pub form: Form,
}

/// Something that happened to a ball besides damage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Status {
    /// When.
    pub t: f64,
    /// The ball.
    pub ball: usize,
    /// What happened.
    pub what: StatusKind,
}

/// A side's special becoming ready.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unlock {
    /// When.
    pub t: f64,
    /// Whose.
    pub side: Side,
    /// Which.
    pub level: Level,
}
