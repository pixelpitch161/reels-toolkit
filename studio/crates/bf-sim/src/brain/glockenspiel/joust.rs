//! JOUST, the GLOCKENSPIEL's level 3 special: Munich's town-hall Glockenspiel (1908) shows two knights who joust at a duke's
//! wedding; the one in red and white loses on the second pass, every day. Two horses come in from the ring's left and right
//! corners and take both fighters up; they ride at each other along a rail that lies across the screen, the Glockenspiel in the
//! far lane, the enemy in the near one. The first pass is a fair one: both are hurt a little. They turn. On the second the
//! Glockenspiel's lance meets the enemy and bends for half a beat, shatters, and the enemy goes backwards off its horse into
//! the corner it came from.
//!
//! Events: `gj_start` (when, the beat, 1 if the Glockenspiel rides to the screen's right on the first pass or -1, its x, z, the
//! enemy's x, z); `gj_cross` (x, z, 1 if the enemy is hurt, 1 if it is); `gj_bend` (the lance is on the enemy); `gj_shatter`
//! (x, z, 1 if it hurt); `gj_slam` (x, z: the corner); `gj_break`; `gj_end`. Hits: `lance` (the first pass, both ways),
//! `strike` (the second), `corner`.

use bf_core::event::Value;

use super::{TUNE, U, carry, clamp, ease, fv, iv, mix, place, release, stand, torn, ud};
use crate::fight::Fight;
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 2.
pub const NAME: &str = "JOUST";
/// Beats from the start: the horses are under them; both stand at their ends; they cross; the ends again; they set off again;
/// the lance is on the enemy; it shatters; the corner, which ends it.
pub const UP: f64 = 1.0;
pub const READY: f64 = 2.0;
pub const CROSS: f64 = 3.0;
pub const TURN: f64 = 4.0;
pub const AGAIN: f64 = 5.0;
pub const BEND: f64 = 6.5;
pub const SHATTER: f64 = 7.0;
pub const SLAM: f64 = 8.0;
/// Beats everything stands still as the lance breaks.
pub const HOLD: f64 = 0.28;
/// The lanes' distance from the middle of the ring (toward the camera and away), and how far out the ends are.
pub const LANE: f64 = 0.7;
pub const END: f64 = 2.9;
/// Half the distance between them when the lance touches, and when it shatters.
pub const HALF_BEND: f64 = 1.75;
pub const HALF_BREAK: f64 = 1.32;
/// Where the enemy hits the corner, and where the Glockenspiel has ridden to by then.
pub const CORNER: f64 = 3.2;
const RIDE_ON: f64 = 0.6;
/// Damage: the first pass (each), the lance, the corner; the last knock, out of the corner.
const DMG_CROSS: f64 = 2.0;
const DMG_LANCE: f64 = 14.0 * TUNE;
const DMG_CORNER: f64 = 4.0 * TUNE;
const KNOCK_CORNER: f64 = 0.6;

/// A JOUST under way.
#[derive(Clone, Debug)]
pub struct Joust {
    t0: f64,
    /// 1.0: it rides to the screen's right on the first pass.
    way: f64,
    me: V2,
    foe: V2,
    done: [bool; 4],
}

/// Whether one of fighter `k` is under way.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.glock[k].joust.is_some()
}

/// How far the enemy has flown at `b` beats, from the broken lance (0) to the corner (1).
pub fn flown(b: f64) -> f64 {
    clamp((b - SHATTER - HOLD) / (SLAM - SHATTER - HOLD), 0.0, 1.0)
}

/// How far along the rail the Glockenspiel is at `b` beats, in the way of its first pass (the enemy is the mirror image until
/// the lance shatters).
pub fn along(b: f64) -> f64 {
    if b < READY {
        -END
    } else if b < TURN {
        // off slowly, fast through the middle, reined in at the end
        END * (2.0 * ease((b - READY) / (TURN - READY)) - 1.0)
    } else if b < AGAIN {
        END
    } else if b < BEND {
        let u = (b - AGAIN) / (BEND - AGAIN);
        END - (END - HALF_BEND) * u * u * (1.6 - 0.6 * u)
    } else if b < SHATTER {
        // the lance is on them: everything slows
        HALF_BEND - (HALF_BEND - HALF_BREAK) * (b - BEND) / (SHATTER - BEND)
    } else {
        let u = flown(b);
        HALF_BREAK - (HALF_BREAK + RIDE_ON) * (1.0 - (1.0 - u) * (1.0 - u))
    }
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let way = if geom::dot(geom::sub(foe, me), U) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    carry(f, o, foe);
    place(f, k, me);
    f.brain.glock[k].joust = Some(Joust {
        t0: t,
        way,
        me,
        foe,
        done: [false; 4],
    });
    f.ev(
        "gj_start",
        k as i64,
        vec![
            fv(t),
            fv(beat),
            iv(way as i64),
            fv(me[0]),
            fv(me[1]),
            fv(foe[0]),
            fv(foe[1]),
        ],
    );
}

fn stop(f: &mut Fight, k: usize, why: &str) {
    if f.balls[1 - k].held {
        release(f, 1 - k, U);
    }
    stand(f, k);
    f.ev(why, k as i64, Vec::<Value>::new());
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut s) = f.brain.glock[k].joust.take() else {
        return;
    };
    if torn(f, k) {
        stop(f, k, "gj_break");
        return;
    }
    let b = (t - s.t0) / beat + 1e-9;
    let x = along(b) * s.way;
    // taken up where they stand, carried to their ends
    let to = ease((b - UP) / (READY - UP));
    let mine = mix(s.me, ud(x, -LANE), to);
    let theirs = if b < SHATTER {
        mix(s.foe, ud(-x, LANE), to)
    } else {
        // off the horse, backwards, into the corner
        let u = flown(b);
        let from = ud(-HALF_BREAK * s.way, LANE);
        mix(from, ud(-CORNER * s.way, 0.0), u)
    };
    place(f, k, mine);
    carry(f, o, theirs);
    if !s.done[0] && b >= CROSS {
        s.done[0] = true;
        // a fair pass: both feel it, neither falls to it
        let mid = ud(0.0, 0.0);
        let hurt = f.balls[o].hp > 2.0 * DMG_CROSS && f.damage(k, o, DMG_CROSS, "lance", theirs, 0);
        let own = f.balls[k].hp > 4.0 * DMG_CROSS && f.damage(o, k, DMG_CROSS / super::FRAIL, "lance", mine, 0);
        f.ev(
            "gj_cross",
            k as i64,
            vec![fv(mid[0]), fv(mid[1]), iv(i64::from(hurt)), iv(i64::from(own))],
        );
    }
    if !s.done[1] && b >= BEND {
        s.done[1] = true;
        f.ev("gj_bend", k as i64, Vec::<Value>::new());
    }
    if !s.done[2] && b >= SHATTER {
        s.done[2] = true;
        let hurt = f.damage(k, o, DMG_LANCE, "strike", theirs, 0);
        f.ev(
            "gj_shatter",
            k as i64,
            vec![fv(theirs[0]), fv(theirs[1]), iv(i64::from(hurt))],
        );
        if f.winner.is_some() || f.balls[o].hp <= 0.0 {
            // it flies on as it falls
            release(f, o, geom::scale(U, -s.way));
            stand(f, k);
            f.ev("gj_end", k as i64, Vec::<Value>::new());
            return;
        }
    }
    if b >= SLAM {
        let back = geom::scale(U, s.way);
        release(f, o, back);
        stand(f, k);
        let at = f.balls[o].p;
        f.ev("gj_slam", k as i64, vec![fv(at[0]), fv(at[1])]);
        if f.damage(k, o, DMG_CORNER, "corner", at, 0) {
            f.balls[o].boost = 0.0;
            f.knock(o, back, KNOCK_CORNER);
        }
        f.ev("gj_end", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.glock[k].joust = Some(s);
}
