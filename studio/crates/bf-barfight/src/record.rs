//! A Bar Fight's record (design sections 5 and 9): the match a set-up and its seed make, turn by turn, which the story,
//! the picture and the music read. [`crate::play::run`] writes it.
//!
//! Times are seconds from frame 0 of the 61 s video, on the record's own [`Match::clock`]. A ball is its index in
//! [`Match::balls`] (side A's balls in order, then side B's), which it keeps all match. HP is shown HP: 1000 a side.
//!
//! The search's record (`run(.., false)`) is the same but for what only the picture draws: its traces keep their
//! contacts and no path, and it lists no bites, writes or marks. A story judged from either is the same.
//!
//! What a turn fired and where its blows land is asked of the record through [`crate::read`], not worked out again.
//! A field added since the first records says in its notes what an older record reads as.

use bf_core::fightfile::BarSettings;
use serde::{Deserialize, Serialize};

use crate::Side;
use crate::kit::{Form, Level};
use crate::page::CoverPiece;
use crate::shot::Trace;
use crate::time::{Clock, loud_at};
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
    /// and LV3 of both sides at 0:08 and 0:24 while the match was on, and a side's low special at the hit that took its
    /// balls under 250 in all, while it had not fired it and had a ball left.
    pub unlocks: Vec<Unlock>,
    /// The side that won: the other side's last ball popped. `None` where the clock's turns ran out first.
    pub winner: Option<Side>,
    /// The turn of the K.O.
    pub ko_turn: Option<u32>,
    /// When the K.O. landed: the time of the hit that popped the loser's last ball.
    pub t_ko: Option<f64>,
}

/// A ball as the match starts. It stays at its place until a blow knocks it to another ([`Knock`]): where it is at a time
/// is [`Match::place`]'s to say.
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

/// One turn: two bars, the bar it aims in and the bar it hits in, whose one its first hit lands on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    /// Its number, from 1.
    pub n: u32,
    /// Whose turn it is.
    pub side: Side,
    /// The ball that shot: `None` where the match ended at its aim.
    pub ball: Option<usize>,
    /// When it aims: the start of its aim bar, where the damage left on balls goes off.
    pub t_aim: f64,
    /// When its first hit lands: the one of its hit bar.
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
    /// The least and the most HP the shot can take from the ball aimed at in this turn, before its blows' spread is
    /// drawn: the sum of its planned blows there times `1 - SPREAD` and `1 + SPREAD` ([`crate::play::SPREAD`]), what a
    /// dome will take left out, never capped at what the ball has. At or above the ball's HP, the least pops it for
    /// certain and the most may. `None` where nothing was aimed at, and in a record written before it was kept.
    #[serde(default)]
    pub forecast: Option<[f64; 2]>,
    /// How loud the match is at the turn's aim: 0 *f*, 1 *ff*, 2 *fff* ([`crate::time::loud_at`]). 0 in a record written
    /// before it was kept.
    #[serde(default)]
    pub loud: u8,
    /// The ball the side is hunting after the turn, and how many of its shots in a row hit it: the next one there adds a
    /// note to the chord. It stands until the side's next turn, while its ball is in the match. `None` where the side
    /// hunts none, and in a record written before it was kept.
    #[serde(default)]
    pub chord: Option<Chord>,
    /// The balls that one of the turn's blows knocked to another place of the page, in time order: with one or two balls a
    /// side, as a glass bursts. None in a record written before balls were knocked.
    #[serde(default)]
    pub knocks: Vec<Knock>,
}

impl Turn {
    /// Turn `n` of `side` on `clock` with nothing in it yet.
    pub fn new(n: u32, side: Side, clock: &Clock) -> Turn {
        Turn {
            n,
            side,
            ball: None,
            t_aim: clock.t_aim(n),
            t_one: clock.t_one(n),
            t_end: clock.t_end(n),
            play: Play::Lost,
            aim: None,
            traces: Vec::new(),
            hits: Vec::new(),
            bites: Vec::new(),
            writes: Vec::new(),
            marks: Vec::new(),
            status: Vec::new(),
            hp: Vec::new(),
            forecast: None,
            loud: loud_at(clock.t_aim(n)),
            chord: None,
            knocks: Vec::new(),
        }
    }
}

/// A ball knocked to another free place of the page, mat and all, in the beat after the blow that did it. It fights on from
/// there: whoever shoots at it after that shoots there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Knock {
    /// When the blow landed: until then, and for that blow, the ball is at its old place.
    pub t: f64,
    /// The ball.
    pub ball: usize,
    /// Its new place: its middle, across the page and down it.
    pub x: f64,
    pub y: f64,
}

/// A side's chord: shots of its own turns, one after the other, on one enemy ball.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chord {
    /// The ball.
    pub ball: usize,
    /// How many shots in a row have hit it, 1 or 2: the third closes the chord.
    pub notes: u8,
}

/// What the shooter did with its turn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Play {
    /// Its normal attack. (Records written while a shot could be fired to open a way through cover say `Open` for those.)
    #[serde(alias = "Open")]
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
    /// Nobody shot: only in records written before ice stole a turn.
    Lost,
    /// The match ended at the turn's aim, before anybody shot: damage left on a ball went off and popped a side's last
    /// ball, or its ring did.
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
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hit {
    /// When it landed: an eighth of its turn's hit bar, or the turn's aim for damage left earlier going off.
    pub t: f64,
    /// The ball hit.
    pub ball: usize,
    /// The ball whose shot it was (or that left the damage); for a blow a dome threw back the ball under that dome.
    pub by: usize,
    /// The turn of that shot.
    pub from_turn: u32,
    /// The HP it took off: at most what the ball had, 0 where a dome took it.
    pub damage: f64,
    /// Whether it hit a ball of the shooter's own side: a blow a dome threw back always does.
    pub friendly: bool,
    /// Whether it popped the ball.
    pub popped: bool,
    /// Whether a dome took it: the dome takes all of the shot's blows on its ball, and breaks with the last.
    pub shielded: bool,
    /// Where it landed, across the page.
    pub x: f64,
    /// Where it landed, down the page.
    pub y: f64,
    /// What the blow was worth: the HP it takes off a ball that has them, so `damage` on any ball it does not pop, more
    /// on one it pops, and what it would have done where a dome took it. A pop shows this number. 0 in a record written
    /// before it was kept.
    #[serde(default)]
    pub full: f64,
    /// Why the ball was hit. [`HitKind::Own`] in a record written before it was kept.
    #[serde(default)]
    pub kind: HitKind,
}

/// Why a ball was hit: what every show, the band and the story tell a blow by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HitKind {
    /// The shot itself: the ball it was aimed at, or met first, or a special struck by itself.
    #[default]
    Own,
    /// The blast round the ball the shot hit reached it.
    Ring,
    /// One of the pieces a splitting shot broke into.
    Piece,
    /// The shot went on to it past the ball it hit before.
    Glance,
    /// A chain jumped to it.
    Jump,
    /// A crash's splash.
    Splash,
    /// What was left of a blow that popped the ball given here flew on to it.
    FlyOn(usize),
    /// The note that joins a chord: the side's second or third shot in a row on this ball (2 or 3).
    Chord(u8),
    /// A dome threw the blow back at its shooter.
    ThrownBack,
    /// Damage left on it earlier went off (a sticky shot's, a trap's).
    GoesOff,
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
    /// Whether the shot tore it in passing, on its way to the ball it hit: then `t` is when it flew through there. `false`
    /// for a bite where a blow landed, and in a record written before it was kept.
    #[serde(default)]
    pub on_way: bool,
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
