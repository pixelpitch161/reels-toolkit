//! The cue sheet: what the show has to play so that the picture tells the fight, worked out once from the match by the
//! director ([`super::director`]): an [`Act`] a turn, and beside the acts everything else that happens ([`Extras`]). It
//! says who goes where, who is hit and when; how a move looks is told by its own drawing ([`super::moves`]).
//!
//! All times are in the video's seconds. Squares are the stage's own columns and rows, (0, 0) at the back left;
//! fractions are places between them.

use bf_dive::clock::Clock;
use bf_dive::kit::Slot;
use bf_dive::record::FighterInfo;
pub use bf_dive::stage::{Dir, Sq};

use crate::camera::V3;

/// A value over time: (second, value), with straight lines between; before the first and after the last it stays. None at
/// all is 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Keys(pub Vec<(f64, f64)>);

impl Keys {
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

/// A fight as the picture plays it.
#[derive(Clone, Debug, PartialEq)]
pub struct Cues {
    /// The video's clock.
    pub clock: Clock,
    /// The fighters as they start.
    pub fighters: Vec<FighterInfo>,
    /// Every turn that is played, in order. A turn is a bar, so the next one sets off while the last hits still land.
    pub acts: Vec<Act>,
    /// Everything beside the acts.
    pub extras: Extras,
    /// Who is knocked out, in order.
    pub outs: Vec<Exit>,
    /// The side that is left at the end.
    pub winner: Option<u8>,
    /// When the victory starts, a bar line after the last knock-out ([`Clock::victory`]), when somebody wins.
    pub victory: Option<f64>,
}

impl Cues {
    /// A beat, in seconds.
    pub fn beat(&self) -> f64 {
        self.clock.beat()
    }

    /// When fighter `f` is knocked out, if it is.
    pub fn out(&self, f: usize) -> Option<&Exit> {
        self.outs.iter().find(|o| o.who == f)
    }

    /// The last knock-out, when somebody wins.
    pub fn ko(&self) -> Option<&Exit> {
        self.winner.and(self.outs.last())
    }
}

/// One turn: a fighter sets off, walks, and strikes on the big beat.
#[derive(Clone, Debug, PartialEq)]
pub struct Act {
    /// The turn's number in the record ([`bf_dive::record::Turn::sn`]).
    pub sn: u32,
    /// Whose it is.
    pub who: usize,
    /// When its ring starts to fill.
    pub t_start: f64,
    /// When it strikes: the big beat.
    pub t_one: f64,
    /// Which of its moves it plays; none: it only walks, or something on the stage plays its turn for it.
    pub plays: Option<Slot>,
    /// Its steps, one after the other.
    pub steps: Vec<Step>,
    /// What it does to others: the hits its strike lands, in the order they come.
    pub does: Vec<Hit>,
}

/// A step: a hop from one square to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// When it leaves the square before, and when it lands: that is on a beat.
    pub t: (f64, f64),
    /// Where.
    pub to: Sq,
}

/// A hit on somebody.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    /// When it lands.
    pub t: f64,
    /// Whom it hits.
    pub who: usize,
    /// The square that one stands on; when it has to make room just then, the squares it slides along from there, too.
    pub path: Vec<Sq>,
}

/// A knock-out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exit {
    /// Who.
    pub who: usize,
    /// Who did it.
    pub by: usize,
    /// When the hit lands that does it.
    pub t: f64,
    /// When it flies off the stage.
    pub leaves: f64,
    /// When it is in the crowd's hands.
    pub lands: f64,
}

/// Everything that happens beside the acts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extras {
    /// What flares up on somebody's ball, drawn in this order.
    pub moments: Vec<Moment>,
    /// The ways of fighters that a move sends somewhere, or the crowd gets, in time order.
    pub jumps: Vec<Jump>,
    /// The knocked out on the crowd's hands.
    pub carries: Vec<Carry>,
    /// Hits that no act shows, by what stands on the stage most of all, whoever's turn it is: on whom, and when.
    pub hurts: Vec<(usize, f64)>,
    /// Squares a move tells of, and when: what happens there is to be seen.
    pub told: Vec<(Sq, f64)>,
}

/// Something that flares up on a fighter's ball for a moment, and goes along with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    /// What it is.
    pub what: Flare,
    /// On whom; it isn't drawn when that one is out.
    pub who: usize,
    /// Its colour.
    pub col: V3,
    /// How strong it is over time: 0 not there, 1 all there.
    pub k: Keys,
    /// Its size (1 as it is).
    pub size: f64,
    /// Which of the many it is, so that two of a kind don't look the same.
    pub seed: u64,
}

/// What a [`Moment`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flare {
    /// Stars going round over its head.
    Stars,
    /// A small bang.
    Burst,
    /// A soft light round it.
    Glow,
    /// A ring of light that opens on the floor under it.
    Ring,
}

/// A fighter's way from one place to another that isn't a step or a hit's slide: through the air, over the boards, or
/// in no time at all.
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
    /// It is sent over the boards by a move: it scuffs up dust on its way.
    pub slides: bool,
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
        assert_eq!(Keys::default().at(1.0), 0.0);
    }
}
