//! SUDDEN DEATH, the BASS DRUM's low special. It falls over; nobody was near. PENALTY! Grass rolls out over the ring and takes the
//! enemy along to the spot; the goal is the big one now. The drum gets up, perfectly fine, hops out over the ropes behind the spot and
//! stares. Only its leg moves: back, and with every beat the boot on it is bigger, until it is as long as the ring is wide, and gold.
//! A beat of nothing. It plants its foot, and KICKS. Everything stands still for a whole beat, and there is no sound. Then the enemy is through
//! the net and gone. The word writes itself, letter by letter, with a hole in it, GOOO AL, and the enemy falls out of the sky into
//! the hole: it is the O.
//!
//! Nothing it does before the last blow knocks out: the enemy goes down as the O or not at all.
//!
//! Events: `bds_start` (x, z); `bds_whistle`; `bds_grass` (when it begins to roll, when it lies; the spot x, z; the enemy's x, z before); `bds_out` (its
//! place x, z); `bds_grow` (which, 1 to 3); `bds_plant`; `bds_kick` (the spot x, z; when they go); `bds_gone`; `bds_word` (when the first
//! letter comes; when the enemy is the O; when the letters fall; where the O is x, z); `bds_o` (x, z); `bds_end`. Hits: `penalty`, `the_o`.

use super::{Do, How, Leg, OUT, U2, act, done, fv, go, iv, land, land_light, on_beat, release, set_goal, take, ud};
use crate::brain::unit;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// What a hit on it is worth in it (instead of [`super::FRAIL`]): it stands outside the ropes.
pub const GUARD: f64 = 0.25;
/// Half the big goal's width.
pub const HALF: f64 = 2.2;
/// The spot, and where it stands: behind the near left rope, straight across from the goal on the far right one.
pub const SPOT: V2 = [0.0, -0.55];
pub const PLACE: V2 = [0.0, 3.7];
/// Beats: the whistle; the grass; up again; out; the boot grows three times; the plant; the KICK; they are gone; the first letter; the
/// enemy is the O; the letters fall; over.
pub const WHISTLE: f64 = 1.0;
pub const GRASS: f64 = 2.0;
pub const FINE: f64 = 2.5;
pub const OUTSIDE: f64 = 4.0;
pub const GROW: [f64; 3] = [4.5, 5.25, 6.0];
pub const PLANT: f64 = 8.0;
pub const KICK: f64 = 9.0;
pub const GONE: f64 = 10.0;
pub const WORD: f64 = 10.5;
pub const THE_O: f64 = 13.0;
pub const FALL: f64 = 14.75;
pub const END: f64 = 15.5;
/// Where the O is: right of the middle, between GOOO and AL.
pub const O_AT: (f64, f64) = (1.0, 0.0);
const DMG_KICK: f64 = 12.0 * super::TUNE;
const DMG_O: f64 = 12.0 * super::TUNE;
const HIGH: f64 = 24.0;

/// One under way.
#[derive(Clone, Copy, Debug)]
pub struct Penalty {
    t0: f64,
    /// How many of its parts have begun ([`PARTS`]).
    done: usize,
}

/// When its parts begin, in beats.
const PARTS: [f64; 13] = [
    WHISTLE, GRASS, FINE, GROW[0], GROW[1], GROW[2], PLANT, KICK, GONE, WORD, THE_O, FALL, END,
];

/// It begins.
pub fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (on_beat(f, k), f.rules.beat);
    let me = f.balls[k].p;
    f.brain.bdrum[k].penalty = Some(Penalty { t0: t, done: 0 });
    // from here on they are the ball, and they stand and stare
    let foe = f.balls[1 - k].p;
    take(f, k, Leg::still(foe, t), true);
    go(f, k, Leg::still(me, t));
    act(f, k, Do::Hurt, t, t + FINE * beat, U2);
    f.ev("bds_start", k as i64, vec![fv(me[0]), fv(me[1])]);
}

/// Its step: each part begins on its beat.
#[allow(clippy::too_many_lines)]
pub fn step(f: &mut Fight, k: usize) {
    let Some(s) = f.brain.bdrum[k].penalty else {
        return;
    };
    let beat = f.rules.beat;
    let at = |b: f64| s.t0 + b * beat;
    if s.done >= PARTS.len() || f.t + 1e-9 < at(PARTS[s.done]) {
        return;
    }
    if let Some(q) = f.brain.bdrum[k].penalty.as_mut() {
        q.done += 1;
    }
    let (t, o) = (f.t, 1 - k);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let ring = f.rules.a - radius(f, o);
    let to_goal = OUT[1];
    let the_o = ud(O_AT.0, O_AT.1);
    match s.done {
        0 => {
            f.ev("bds_whistle", k as i64, Vec::new());
            set_goal(f, k, 1, at(GRASS), HALF);
        }
        1 => {
            let mut leg = Leg::floor(foe, SPOT, t, at(OUTSIDE), How::Ease);
            leg.h = 0.15;
            take(f, k, leg, true);
            f.ev(
                "bds_grass",
                k as i64,
                vec![
                    fv(t),
                    fv(at(OUTSIDE)),
                    fv(SPOT[0]),
                    fv(SPOT[1]),
                    fv(foe[0]),
                    fv(foe[1]),
                ],
            );
        }
        2 => {
            let mut leg = Leg::floor(me, PLACE, t, at(OUTSIDE), How::Ease);
            leg.h = 1.1;
            go(f, k, leg);
            act(f, k, Do::Fine, t, at(OUTSIDE), unit(geom::sub(PLACE, me)));
            act(f, k, Do::Stare, at(OUTSIDE), at(GONE), to_goal);
            f.ev("bds_out", k as i64, vec![fv(PLACE[0]), fv(PLACE[1])]);
        }
        i @ 3..=5 => f.ev("bds_grow", k as i64, vec![iv(i as i64 - 2)]),
        6 => f.ev("bds_plant", k as i64, Vec::new()),
        7 => f.ev("bds_kick", k as i64, vec![fv(SPOT[0]), fv(SPOT[1]), fv(at(GONE))]),
        8 => {
            // through the net and over the stands
            let mut leg = Leg::floor(SPOT, [0.0, -3.95], t, t + 0.75 * beat, How::Even);
            leg.z1 = HIGH;
            take(f, k, leg, true);
            act(f, k, Do::Knees, t, at(FALL), super::D2);
            f.ev("bds_gone", k as i64, Vec::new());
            land_light(f, k, DMG_KICK, "penalty", SPOT);
        }
        9 => {
            f.ev(
                "bds_word",
                k as i64,
                vec![fv(t), fv(at(THE_O)), fv(at(FALL)), fv(the_o[0]), fv(the_o[1])],
            );
            f.brain.bdrum[k].goals += 1;
            let goals = f.brain.bdrum[k].goals;
            f.ev("bd_score", k as i64, vec![iv(goals)]);
            // out of the sky again
            let mut leg = Leg::floor(the_o, the_o, at(THE_O - 0.6), at(THE_O), How::Even);
            leg.z0 = HIGH;
            take(f, k, leg, true);
        }
        10 => {
            take(f, k, Leg::still(the_o, t), true);
            f.ev("bds_o", k as i64, vec![fv(the_o[0]), fv(the_o[1])]);
            land(f, k, DMG_O, "the_o", the_o);
        }
        11 => {
            // it hops back in
            let mut leg = Leg::floor(me, [-0.6, ring], t, at(END), How::Ease);
            leg.h = 1.1;
            go(f, k, leg);
            act(f, k, Do::Fine, t, at(END), to_goal);
        }
        _ => {
            f.brain.bdrum[k].penalty = None;
            f.ev("bds_end", k as i64, Vec::new());
            set_goal(f, k, 1, t, super::HALF);
            release(f, k, to_goal, 0.0);
            done(f, k);
        }
    }
}
