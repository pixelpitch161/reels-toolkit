//! The fighters' own moves on the stage: what each of their drawings is ([`Art`]), what it is told ([`Played`], [`Stay`]),
//! what it sees ([`Scene`]) and what it can do to a fighter's ball ([`Body`]). It draws with [`Fx`].
//!
//! The rules (`bf_dive`) say what happens and when, in their own words: a move tells of things by a name, some squares, some
//! fighters and a number ([`Told`]), and of what it leaves on the stage from when that comes until it goes. A drawing shows
//! just that and works nothing out again. It is a function of the moment alone: it keeps nothing from one frame to the next,
//! so any frame can be drawn by itself.
//!
//! Every time is counted in beats: from the big beat of the turn in a move that is played (-3 is the first step, 0 the hit),
//! and from when it came in a thing that stays. [`Scene::beat`] is a beat in seconds.
//!
//! What the frame does by itself for everybody: the steps, the ways the rules send somebody (with their dust and speed
//! lines), the flash and the squash of whoever is hit, the bars and the numbers, the way of the fallen into the crowd. What a
//! drawing does: everything else, also the star of its own blows ([`Fx::blow`]).

mod scene;
mod script;

use std::fmt;

pub use self::scene::Scene;
pub use self::script::{Blow, Played, Script, Stay, Told};

use super::air::P3;
use super::fx::{Fx, lerp};
use crate::camera::V3;

/// From how many beats before its big beat until how many after it a move is drawn ([`Art::play`]).
pub const PLAYS: (f64, f64) = (4.0, 4.0);
/// How many beats after it has gone something is still drawn ([`Art::stay`]), for it to leave.
pub const LEAVES: f64 = 2.0;

/// How one fighter's moves look.
#[derive(Clone, Copy)]
pub struct Art {
    /// Draws a move that is played, `b` beats after its big beat (before it: below 0), over all of [`PLAYS`].
    pub play: fn(fx: &mut Fx, s: &Scene, p: &Played, b: f64),
    /// Draws something a move has left on the stage, `b` beats after it came, until [`LEAVES`] beats after it has gone.
    pub stay: fn(fx: &mut Fx, s: &Scene, it: &Stay, b: f64),
    /// What a move that is played does to the ball of fighter `who`, anybody's.
    pub body: fn(s: &Scene, p: &Played, b: f64, who: usize) -> Body,
    /// What something on the stage does to the ball of fighter `who`, anybody's.
    pub held: fn(s: &Scene, it: &Stay, b: f64, who: usize) -> Body,
}

impl Art {
    /// One that draws nothing: take from it what a fighter does not need.
    pub const NONE: Art = Art {
        play: |_, _, _, _| {},
        stay: |_, _, _, _| {},
        body: |_, _, _, _| Body::SAME,
        held: |_, _, _, _| Body::SAME,
    };
}

impl fmt::Debug for Art {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Art")
    }
}

/// Where the drawings are found: by a fighter's roster key.
#[derive(Clone, Copy)]
pub struct Arts(pub fn(&str) -> Option<&'static Art>);

impl Default for Arts {
    /// Nobody's.
    fn default() -> Arts {
        Arts(|_| None)
    }
}

impl fmt::Debug for Arts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Arts")
    }
}

impl PartialEq for Arts {
    fn eq(&self, other: &Arts) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// What is done to a fighter's ball beside where the rules have it: moved, turned, pressed, coloured, hidden. Everything that
/// follows a ball (its ring, its bar, its numbers) goes with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// Moved this far over the floor and up, floor units.
    pub by: P3,
    /// Turned about its middle, clockwise on the screen, degrees.
    pub roll: f64,
    /// Its instrument turned about the upright, degrees.
    pub turn: f64,
    /// Its size against the usual.
    pub scale: f64,
    /// Its width and its height against the usual, about its foot: a pancake is (1.4, 0.35).
    pub squash: (f64, f64),
    /// What each part of its colour is multiplied with.
    pub tint: V3,
    /// How much it lights up from inside, 0 to 1. (From about 0.4 it bleaches.)
    pub glow: f64,
    /// Not to be seen, and its bar neither.
    pub hidden: bool,
    /// How much of its ring on the floor shows, 0 to 1.
    pub ring: f64,
    /// Its ball is only the empty glass: the instrument is elsewhere ([`Card::instrument`](super::tricks::Card::instrument)),
    /// or something else is in there ([`Fx::inside`]).
    pub empty: bool,
    /// How much of its health bar shows, 0 to 1. ([`Bar`](super::tricks::Bar) draws one anywhere.)
    pub bar: f64,
    /// How crooked its health bar hangs, clockwise, degrees.
    pub hang: f64,
}

impl Body {
    /// As it is.
    pub const SAME: Body = Body {
        by: (0.0, 0.0, 0.0),
        roll: 0.0,
        turn: 0.0,
        scale: 1.0,
        squash: (1.0, 1.0),
        tint: [1.0; 3],
        glow: 0.0,
        hidden: false,
        ring: 1.0,
        empty: false,
        bar: 1.0,
        hang: 0.0,
    };

    /// Only its empty glass.
    pub const EMPTY: Body = Body {
        empty: true,
        ..Body::SAME
    };

    /// Without its health bar.
    pub const NO_BAR: Body = Body { bar: 0.0, ..Body::SAME };

    /// Not to be seen, with no ring.
    pub const HIDDEN: Body = Body {
        hidden: true,
        ring: 0.0,
        ..Body::SAME
    };

    /// Lifted `h` floor units.
    pub const fn up(h: f64) -> Body {
        Body {
            by: (0.0, 0.0, h),
            ..Body::SAME
        }
    }

    /// Both one on top of the other.
    pub fn and(self, o: Body) -> Body {
        Body {
            by: (self.by.0 + o.by.0, self.by.1 + o.by.1, self.by.2 + o.by.2),
            roll: self.roll + o.roll,
            turn: self.turn + o.turn,
            scale: self.scale * o.scale,
            squash: (self.squash.0 * o.squash.0, self.squash.1 * o.squash.1),
            tint: std::array::from_fn(|c| self.tint[c] * o.tint[c]),
            glow: self.glow.max(o.glow),
            hidden: self.hidden || o.hidden,
            ring: self.ring * o.ring,
            empty: self.empty || o.empty,
            bar: self.bar * o.bar,
            hang: self.hang + o.hang,
        }
    }

    /// Only `k` of it, 0 to 1. (What is hidden stays so until nothing of it is left.)
    pub fn part(self, k: f64) -> Body {
        let of = |a: f64, b: f64| lerp(a, b, k.clamp(0.0, 1.0));
        Body {
            by: (of(0.0, self.by.0), of(0.0, self.by.1), of(0.0, self.by.2)),
            roll: of(0.0, self.roll),
            turn: of(0.0, self.turn),
            scale: of(1.0, self.scale),
            squash: (of(1.0, self.squash.0), of(1.0, self.squash.1)),
            tint: self.tint.map(|v| of(1.0, v)),
            glow: of(0.0, self.glow),
            hidden: self.hidden && k > 0.0,
            ring: of(1.0, self.ring),
            empty: self.empty && k > 0.0,
            bar: of(1.0, self.bar),
            hang: of(0.0, self.hang),
        }
    }
}
