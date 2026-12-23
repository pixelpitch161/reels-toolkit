//! The cue sheet: what the show has to play so that the picture tells the fight, worked out once from the match by the
//! director ([`super::director`]).
//!
//! All times are in the video's seconds. Squares are the stage's own columns and rows, (0, 0) at the back left;
//! fractions are places between them.

use bf_dive::stage::{Dir, Sq};

use crate::camera::V3;

/// A value over time: (second, value), with straight lines between; before the first and after the last it stays. None at
/// all is 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Keys(pub Vec<(f64, f64)>);

impl Keys {
    /// Always `v`.
    pub fn one(v: f64) -> Keys {
        Keys(vec![(0.0, v)])
    }

    /// `k` strong from `t0` to `t1`, fading in for `up` seconds from `t0` and out for the last `down`.
    pub fn span((t0, t1): (f64, f64), k: f64, up: f64, down: f64) -> Keys {
        let on = t0 + up;
        Keys(vec![(t0, 0.0), (on, k), (on.max(t1 - down), k), (on.max(t1), 0.0)])
    }

    /// The value at `t`.
    pub fn at(&self, t: f64) -> f64 {
        let i = self.0.partition_point(|p| p.0 <= t);
        let after = self.0.get(i);
        let before = i.checked_sub(1).and_then(|j| self.0.get(j));
        match (before, after) {
            (Some(a), Some(b)) if b.0 > a.0 => a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0),
            (_, Some(b)) => b.1,
            (Some(a), None) => a.1,
            (None, None) => 0.0,
        }
    }
}

/// Everything on the stage that is not a fighter, its attack or the show's own: the signs on the balls, what stands and
/// lies on the floor, lit squares, spotlights, and the ways of fighters that leave their feet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extras {
    /// Signs and things, drawn in this order.
    pub things: Vec<Thing>,
    /// Lit squares, drawn in this order, under everything else.
    pub cells: Vec<Cell>,
    /// Spotlights from the truss.
    pub spots: Vec<Spot>,
    /// Walls that stand between the fighters.
    pub walls: Vec<Wall>,
    /// Wet squares: from when, until when, which.
    pub wet: Vec<(f64, f64, Sq)>,
    /// Broken squares, the same way: each cracks just before it opens and closes from its end on.
    pub holes: Vec<(f64, f64, Sq)>,
    /// Fighters through the air on ways of their own, in time order.
    pub jumps: Vec<Jump>,
    /// The knocked out on the crowd's hands.
    pub carries: Vec<Carry>,
    /// Balls that shrink or grow: whose, and its size (1 as it is).
    pub sizes: Vec<(usize, Keys)>,
}

/// A wall on one square. Walls of one kind on squares side by side are one wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    /// Which square.
    pub sq: Sq,
    /// From when until when it stands: it has risen by the first and sinks from the second on.
    pub t: (f64, f64),
    /// What it is.
    pub of: WallKind,
}

/// What a [`Wall`] is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallKind {
    /// The Piano's keys.
    Keys,
    /// The Contrabassoon's long pipe, lying along the row it was laid down in.
    Pipe(Dir),
}

/// A sign on a fighter's ball, or something that stands, lies or flies on the stage.
#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    /// What it is.
    pub what: Kind,
    /// Where.
    pub at: Place,
    /// Its colour.
    pub col: V3,
    /// How strong it is over time: 0 not there, 1 all there.
    pub k: Keys,
    /// Its size over time (1 as it is).
    pub size: Keys,
    /// Which of the many it is, so that two of a kind don't look the same.
    pub seed: u64,
}

/// Where a [`Thing`] is.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// On fighter so-and-so, wherever it goes; not drawn when that one is out.
    On(usize),
    /// On the stage: its column and its row over time.
    At(Keys, Keys),
}

impl Place {
    /// On square `q`, for good.
    pub fn square(q: Sq) -> Place {
        Place::At(Keys::one(f64::from(q.c)), Keys::one(f64::from(q.r)))
    }
}

/// What a [`Thing`] is.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// Signs of the design's table.
    ///
    /// Flames round a burning ball.
    Burn,
    /// Green bubbles: poisoned.
    Poison,
    /// A block of ice: it misses its next turn.
    Ice,
    /// Stars going round: it has just missed its turn.
    Stars,
    /// A steel ring with bolts round its feet: it can't walk.
    Clamp,
    /// A loose teal ring round its feet, open at the back: one step at most.
    Hobble,
    /// A dome over it: the next attack is stopped or halved.
    Shield,
    /// An arrow up: its hits are stronger.
    Up,
    /// An arrow down: its hits are weaker.
    Down,
    /// No entry: no special for it.
    Mute,
    /// Drops: it is scared and will run.
    Sweat,
    /// A hat over it: it can walk but not hit.
    Hat,
    /// A cable from it to fighter `to`: what hurts one hurts the other.
    Cable { to: usize },
    /// A satellite over it, taking aim.
    Satellite,
    /// The queen hornet over it.
    Crown,
    /// Fog round it.
    Fog,
    /// A stone arch over it.
    Arch,
    /// What was set up on somebody.
    ///
    /// A plunger stuck on it.
    Plunger,
    /// Three notes held over it.
    Chord,
    /// A snake wound round it.
    Coil,
    /// What stands and lies on the floor.
    ///
    /// Flames on a square.
    Fire,
    /// Broken glass.
    Shards,
    /// One string of a fence, from the boards up.
    String,
    /// A live wire over the square; `upright` when it runs from the back to the front.
    Wire { upright: bool },
    /// A wooden bar.
    Bar,
    /// A pinball bumper; `hit` is 1 when somebody runs into it.
    Bumper { hit: Keys },
    /// A kettle drum that trembles before it booms, at `boom` if it ever does.
    Kettle { boom: Option<f64> },
    /// A hornets' nest.
    Hive,
    /// A waterspout.
    Spout,
    /// Moments.
    ///
    /// A note.
    Note,
    /// A ring of light that opens on the floor.
    Ring,
    /// A soft light round a ball.
    Glow,
    /// A light on the boards.
    Pool,
    /// Dust.
    Puff,
    /// Sparks.
    Sparks,
    /// A small bang.
    Burst,
    /// Lightning from its place to `to` (a column and a row).
    Bolt { to: (f64, f64) },
}

/// A square lit up.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    /// Which.
    pub sq: Sq,
    /// Its colour.
    pub col: V3,
    /// How strong over time.
    pub k: Keys,
    /// How it is lit.
    pub style: CellStyle,
}

/// How a square is lit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellStyle {
    /// Its light panel is on.
    Lit,
    /// Corner marks: something is about to hit it.
    Warn,
    /// Only its edge.
    Edge,
    /// It has gone black.
    Dark,
}

/// A spotlight from the truss onto a point of the stage.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    /// Its column over time.
    pub x: Keys,
    /// Its row over time.
    pub y: Keys,
    /// Its colour.
    pub col: V3,
    /// How strong over time.
    pub k: Keys,
    /// How wide (1: a square and a bit).
    pub r: f64,
}

/// A fighter through the air, or in no time, from one place to another: a throw, a pull over a gap, a leap of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Jump {
    /// Who.
    pub who: usize,
    /// From when until when.
    pub t: (f64, f64),
    /// From where, in columns and rows.
    pub from: (f64, f64),
    /// To where; places off the stage are allowed.
    pub to: (f64, f64),
    /// How high it goes, in squares.
    pub lift: f64,
    /// How often it turns over on the way.
    pub turns: f64,
    /// How high over the floor it starts and lands, in floor units (100 a square).
    pub h: (f64, f64),
}

/// A knocked-out fighter on the crowd's hands.
#[derive(Clone, Debug, PartialEq)]
pub struct Carry {
    /// Who.
    pub who: usize,
    /// When it is over which place: (second, column, row).
    pub way: Vec<(f64, f64, f64)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_go_straight_from_one_to_the_next() {
        let k = Keys::span((1.0, 3.0), 0.8, 0.5, 0.5);
        let at = [0.0, 1.25, 1.5, 2.5, 2.75, 3.0, 9.0].map(|t| (k.at(t) * 100.0).round());
        assert_eq!(at, [0.0, 40.0, 80.0, 80.0, 40.0, 0.0, 0.0]);
        assert_eq!((Keys::default().at(1.0), Keys::one(2.0).at(-5.0)), (0.0, 2.0));
    }
}
