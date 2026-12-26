//! The match record: a whole fight as its set-up, its turns and everything that happened, in order.
//!
//! Beats are the video's, from 0 at its first frame ([`crate::clock`]). Fighters are named by their index, side by side
//! in line-up order; sides by their number (0 and 1, or a Free For All's own).

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::clock::Clock;
use crate::kit::{Size, Slot, kit};
use crate::lineup::Kind;
use crate::stage::{Sq, StageMap};

/// A whole fight.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Match {
    /// The kind of fight.
    pub kind: Kind,
    /// The stage's shape.
    pub stage: StageMap,
    /// The seed it was played from.
    pub seed: u64,
    /// The video's clock.
    pub clock: Clock,
    /// The fighters, side by side in line-up order.
    pub fighters: Vec<FighterInfo>,
    /// The sides in the order they take turns, the one that starts first.
    pub order: Vec<u8>,
    /// Every turn, missed ones too: `turns[i].sn == i + 1`.
    pub turns: Vec<Turn>,
    /// Everything that happened, in time order.
    ///
    /// A turn is played to its end before the next one starts, but some hits lead up to the big beat or ring on after
    /// it, and a move doesn't always go through them in the order of their time. So now and then the health two events
    /// name ([`What::Hurt`], [`What::Heal`]) is the wrong way round here: for a health bar, count what is lost and won
    /// back instead.
    pub log: Vec<Event>,
    /// When each special lit up and went dark again on its fighter's token, in time order.
    pub lights: Vec<Light>,
    /// Each fighter's health at the end.
    pub hp: Vec<u16>,
    /// Who went out, in order.
    pub outs: Vec<Out>,
    /// The last side standing, or `None` when the turns ran out first.
    pub winner: Option<u8>,
}

impl Match {
    /// The last knock-out, when somebody won.
    pub fn ko(&self) -> Option<&Out> {
        self.winner.and(self.outs.last())
    }

    /// When the last knock-out lands, in seconds.
    pub fn t_ko(&self) -> Option<f64> {
        self.ko().map(|o| self.clock.at(o.beat))
    }

    /// How many sides it has.
    pub fn sides(&self) -> usize {
        self.order.len()
    }

    /// The side of fighter `f`.
    pub fn side(&self, f: usize) -> u8 {
        self.fighters[f].side
    }

    /// The fighters of `side`, in line-up order.
    pub fn of_side(&self, side: u8) -> impl Iterator<Item = usize> + '_ {
        (0..self.fighters.len()).filter(move |&f| self.fighters[f].side == side)
    }
}

/// One fighter as it started.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct FighterInfo {
    /// Its side.
    pub side: u8,
    /// Its roster key.
    pub name: String,
    /// Its size.
    pub size: Size,
    /// Its start square.
    pub start: Sq,
}

/// One fighter's turn.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Turn {
    /// Its number, from 1, missed turns counted: what [`Event::sn`] and everything that lasts count by.
    pub sn: u32,
    /// The number of its hit, from 1, which sets its times ([`crate::clock::hit_beat`]). Nobody waits for a fighter that
    /// misses its turn or goes out at the start of it: the next turn has the same number then. One that goes out on its
    /// way has had its bar.
    pub n: u32,
    /// The fighter.
    pub who: usize,
    /// Its side.
    pub side: u8,
    /// What it did.
    pub play: Play,
    /// How many squares it walked first.
    pub steps: u8,
}

/// What a fighter did with its turn.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Play {
    /// It played one of its moves on the big beat.
    Move(Slot),
    /// It only walked, or stood: nobody was in reach.
    Walk,
    /// It missed its turn, or went out before it could do anything.
    Missed,
    /// It wanted to play this one of its moves, but something that stays on the stage ([`What::Comes`]) made something
    /// else of it.
    Spoilt(Slot),
    /// Something that stays on the stage played the whole turn for it.
    Taken,
}

impl Turn {
    /// The special it played, if any; one that was spoilt counts as played.
    pub fn special(&self) -> Option<Slot> {
        match self.play {
            Play::Move(slot) | Play::Spoilt(slot) if slot.special() => Some(slot),
            _ => None,
        }
    }

    /// The beat it hits on.
    pub fn hit(&self) -> f64 {
        crate::clock::hit_beat(self.n)
    }

    /// The beat it starts on.
    pub fn start(&self) -> f64 {
        self.hit() - crate::clock::WALK_BEATS
    }
}

/// A special of a fighter lighting up, ready to be played, or going dark.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Light {
    /// When.
    pub beat: f64,
    /// Whose.
    pub who: usize,
    /// Which.
    pub slot: Slot,
    /// Whether it is ready from now on.
    pub on: bool,
}

/// Somebody knocked out.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Out {
    /// When.
    pub beat: f64,
    /// The turn it happened in.
    pub sn: u32,
    /// Who went out.
    pub who: usize,
    /// Who did it.
    pub by: usize,
}

/// One thing that happened.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Event {
    /// When.
    pub beat: f64,
    /// In which turn ([`Turn::sn`]).
    pub sn: u32,
    /// What.
    #[serde(flatten)]
    pub what: What,
}

/// What happened.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum What {
    /// A turn starts and its ring lights up; `slot` is what it is going to do (`None`: only walk, or stand).
    Turn { who: usize, slot: Option<Slot> },
    /// It misses its turn.
    Skip { who: usize },
    /// The big beat: it plays `slot`.
    Strike { who: usize, slot: Slot },
    /// Somebody gets to another square; `way`: how that looks, when a move says so ([`How::Own`]).
    Move {
        who: usize,
        to: Sq,
        how: How,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        way: Option<Way>,
    },
    /// Somebody loses health, `hp` left once it is played.
    Hurt {
        who: usize,
        by: usize,
        dmg: u16,
        hp: u16,
        from: Cause,
    },
    /// Somebody gets health back, `hp` once it is played.
    Heal {
        who: usize,
        by: usize,
        amount: u16,
        hp: u16,
    },
    /// Somebody is knocked out.
    Out { who: usize, by: usize },
    /// Something of a move of `by` comes onto the stage and stays there for a while: a marcher, a cobra, a knot in a
    /// trunk. `id` is its number in this fight. The rest is for its drawing: what it is called, on which squares it is,
    /// whom it is about, and a number.
    Comes {
        id: u32,
        by: usize,
        name: Name,
        sq: Vec<Sq>,
        who: Vec<usize>,
        n: f64,
    },
    /// Something is to be seen: what stays on the stage and has number `id` does something, or, without one, the move
    /// that `by` plays this turn. The rest is for the drawing, as in [`What::Comes`].
    Does {
        id: Option<u32>,
        by: usize,
        name: Name,
        sq: Vec<Sq>,
        who: Vec<usize>,
        n: f64,
    },
    /// What stayed on the stage with number `id` is gone.
    Goes { id: u32, by: usize },
}

/// What a move calls something, for its own drawing.
pub type Name = Cow<'static, str>;

/// What it is called ([`What::Does`]) when the floor under something that stays on the stage has gone somewhere else. Its
/// squares are pairs, from where and to where, and its number is how many beats that took: everything that was said about
/// the thing before that is to be read with the new squares now.
pub const CARRIED: &str = "carried";

/// How somebody gets to another square with [`How::Own`].
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// How many beats that takes; 0: it is there at once.
    pub beats: f64,
    /// Whether it gets there on the event's beat. Else it sets off on it.
    pub lands: bool,
    /// How high it goes halfway, in squares; 0: it stays on the floor.
    pub lift: f64,
    /// How often it turns head over heels, to the right when it is above 0.
    pub turns: f64,
}

impl Way {
    /// At once: gone here and there in no time.
    pub const AT_ONCE: Way = Way {
        beats: 0.0,
        lands: true,
        lift: 0.0,
        turns: 0.0,
    };
    /// A hop to the next square that ends on the beat, as a step does.
    pub const HOP: Way = Way {
        beats: 0.4,
        lands: true,
        lift: 0.12,
        turns: 0.0,
    };

    /// Over the floor: it sets off on the beat and is there after so many `beats`.
    pub const fn slides(beats: f64) -> Way {
        Way {
            beats,
            lands: false,
            lift: 0.0,
            turns: 0.0,
        }
    }

    /// Through the air, `lift` squares high: it sets off on the beat and comes down after so many `beats`.
    pub const fn flies(beats: f64, lift: f64) -> Way {
        Way {
            beats,
            lands: false,
            lift,
            turns: 0.0,
        }
    }

    /// The same way, but it ends on the beat instead of setting off on it.
    pub const fn landing(self) -> Way {
        Way { lands: true, ..self }
    }

    /// The same way with so many `turns` head over heels.
    pub const fn turning(self, turns: f64) -> Way {
        Way { turns, ..self }
    }
}

/// How somebody gets to another square.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum How {
    /// On foot, one square.
    Step,
    /// Pushed out of the way, onto a free square close by.
    Push,
    /// As a move has it ([`Way`]).
    Own,
}

/// What a loss of health comes from.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    /// A hit of the move that is being played.
    Hit,
    /// Something that stays on the stage ([`What::Comes`]).
    Own,
}

/// The name of fighter `f`'s move in `slot`.
pub fn move_name(m: &Match, f: usize, slot: Slot) -> &'static str {
    kit(&m.fighters[f].name).map_or("", |k| k.mv(slot).name)
}
