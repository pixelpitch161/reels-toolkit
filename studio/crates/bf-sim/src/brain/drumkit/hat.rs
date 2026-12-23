//! HAT TRICK, the level 3 special of the wind-up drummer: it sits down in a corner, takes the drum off its head and plays it, and the
//! ring IS the drum: a skin closes over the floor, and what its two little sticks do down there, two giant ones do that
//! reach in from the bottom of the picture. Right, left, right, left at the enemy, whose shadow of a stick it can see a beat ahead; a
//! roll, on which it pops about like corn in a pan and is thrown up; nothing at all for two beats; and both at once.
//!
//! The enemy is not held: it runs, and fights on. A hit on the drummer makes its next stroke go wild.
//!
//! Events: `dkb_start` (its corner x, z; when it has its hat off; when the skin is shut; when it is over);
//! `dkb_aim` (which stroke; x, z; when; which stick: 0 left, 1 right, 2 both); `dkb_hit` (which; x, z; 0 on them, 1 beside them, 2 far off; which stick);
//! `dkb_roll` (from when; to when); `dkb_tap` (which; x, z); `dkb_wild` (which stroke will go wild); `dkb_boom` (x, z; as `dkb_hit`);
//! `dkb_land` (x, z); `dkb_end`. Hits: `stroke`, `near`, `tap`, `boom`.

use super::{
    D2, How, Leg, TUNE, U2, angle, clamp, dir, done, free, fv, go, inside, iv, land, land_light, on_beat, release,
    set_down, take, turn, ud,
};
use crate::brain::tells::{self, Shape};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// What a hit on it counts while it plays.
pub const GUARD: f64 = 0.8 * super::FRAIL;
/// Beats: it is in its corner; the skin is shut; the strokes; the roll; its last stroke throws them up; BOOM; the skin opens; over.
pub const SITS: f64 = 1.0;
pub const SHUT: f64 = 2.5;
pub const STROKES: [f64; 4] = [4.0, 5.0, 6.0, 7.0];
pub const ROLL: f64 = 8.0;
pub const TAPS: usize = 8;
pub const BOOM: f64 = 12.0;
pub const OPENS: f64 = 13.5;
pub const END: f64 = 15.0;
/// How far ahead a stroke is aimed, and the last one.
const AHEAD: f64 = 1.0;
const AHEAD_BOOM: f64 = 0.8;
/// How far it may be out (more when it was hurt), and what a wild one is.
const ERR: f64 = 0.55;
const WILD: f64 = 2.0;
const SPOILS: f64 = 2.5;
/// How near a stroke is on them, and beside them; and the last one's.
const ON: f64 = 0.72;
const NEAR: f64 = 1.6;
const ON_BOOM: f64 = 1.25;
const NEAR_BOOM: f64 = 2.4;
/// How high they go: from a stroke, from one beside them, from any other, from the last of the roll, from the BOOM.
const HIGH: [f64; 3] = [2.6, 1.1, 0.45];
const HIGH_ROLL: f64 = 5.5;
const HIGH_BOOM: f64 = 9.0;
/// The radius of the skin (ring units).
pub const SKIN: f64 = 3.3;
/// Damage.
const DMG_ON: f64 = 3.2 * TUNE;
const DMG_NEAR: f64 = 1.0 * TUNE;
const DMG_TAP: f64 = 0.45 * TUNE;
const DMG_BOOM: f64 = 6.4 * TUNE;
const DMG_BOOM_NEAR: f64 = 2.6 * TUNE;

/// One under way.
#[derive(Clone, Copy, Debug)]
pub struct Hat {
    t0: f64,
    /// The strokes aimed and struck (the BOOM is the fifth), the taps of the roll.
    aimed: usize,
    struck: usize,
    taps: usize,
    at: V2,
    /// How much it was hurt since the last stroke was aimed, and until when the enemy is up in the air.
    hurt: f64,
    up: Option<f64>,
    boomed: bool,
}

/// It begins: a hop into the corner at the side of the picture that is further from the enemy.
pub fn start(f: &mut Fight, k: usize) {
    let (t, beat, o) = (on_beat(f), f.rules.beat, 1 - k);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let lim = f.rules.a - radius(f, k);
    let side = if geom::dot(foe, U2) > 0.0 { -1.0 } else { 1.0 };
    let place = inside(ud(side * 4.0, -0.1), lim);
    f.brain.drumkit[k].hat = Some(Hat {
        t0: t,
        aimed: 0,
        struck: 0,
        taps: 0,
        at: [0.0; 2],
        hurt: 0.0,
        up: None,
        boomed: false,
    });
    go(f, k, Leg::floor(me, place, t, t + SITS * beat, How::Even).over(1.0));
    f.ev(
        "dkb_start",
        k as i64,
        vec![
            fv(place[0]),
            fv(place[1]),
            fv(t + 2.0 * beat),
            fv(t + SHUT * beat),
            fv(t + END * beat),
        ],
    );
}

/// The enemy is thrown up from the skin: `far` along `way`, `high`, for `beats`.
fn toss(f: &mut Fight, k: usize, way: f64, far: f64, high: f64, beats: f64) {
    let o = 1 - k;
    if !free(f, o) && f.brain.drumkit[k].foe.is_none() {
        return;
    }
    let (t, p) = (f.t, f.balls[o].p);
    let lim = f.rules.a - radius(f, o) - 0.05;
    let mut to = inside(geom::add(p, geom::scale(dir(way), far)), lim);
    if geom::norm(geom::sub(to, p)) < 0.5 * far {
        // the rope is in the way: back over the skin
        to = inside(geom::sub(p, geom::scale(dir(way), far)), lim);
    }
    // (it does not come down on the drummer)
    let me = f.balls[k].p;
    if geom::norm(geom::sub(to, me)) < 1.5 {
        to = inside(geom::add(to, geom::scale(geom::sub([0.0, 0.0], me), 0.4)), lim);
    }
    let t1 = t + beats * f.rules.beat;
    take(f, k, Leg::floor(p, to, t, t1, How::Even).over(high), false);
    if let Some(q) = f.brain.drumkit[k].hat.as_mut() {
        q.up = Some(t1);
    }
}

/// Its step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(s) = f.brain.drumkit[k].hat else {
        return;
    };
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    let at = |b: f64| s.t0 + b * beat;
    let hurt = f.brain.drumkit[k].hurt;
    if let Some(q) = f.brain.drumkit[k].hat.as_mut() {
        q.hurt += hurt;
    }
    let me = f.balls[k].p;
    // it looks at the middle of the ring, a little to us
    turn(f, k, angle(geom::sub(geom::scale(D2, 1.3), me)), dt, 6.0);
    // they are down again
    if s.up.is_some_and(|t1| t + 1e-9 >= t1) {
        if let Some(q) = f.brain.drumkit[k].hat.as_mut() {
            q.up = None;
        }
        let foe = f.balls[o].p;
        release(f, k, geom::scale(foe, -1.0));
        if s.boomed || s.taps == TAPS {
            f.ev("dkb_land", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        }
    }
    // the shadow of the next stroke
    let (n, ahead) = if s.aimed < 4 {
        (STROKES[s.aimed], AHEAD)
    } else {
        (BOOM, AHEAD_BOOM)
    };
    if s.aimed < 5 && t + 1e-9 >= at(n - ahead) {
        let spot = aim(f, k, s.aimed, s.hurt + hurt, at(n));
        if let Some(q) = f.brain.drumkit[k].hat.as_mut() {
            (q.aimed, q.at, q.hurt) = (s.aimed + 1, spot, 0.0);
        }
        return;
    }
    if s.struck < s.aimed && t + 1e-9 >= at(if s.struck < 4 { STROKES[s.struck] } else { BOOM }) {
        if let Some(q) = f.brain.drumkit[k].hat.as_mut() {
            q.struck += 1;
        }
        strike(f, k, s.struck, s.at);
    }
    if s.struck >= 4 && s.taps < TAPS && t + 1e-9 >= at(ROLL + 0.25 * s.taps as f64) {
        if s.taps == 0 {
            f.ev(
                "dkb_roll",
                k as i64,
                vec![fv(at(ROLL)), fv(at(ROLL + 0.25 * TAPS as f64))],
            );
        }
        if let Some(q) = f.brain.drumkit[k].hat.as_mut() {
            q.taps += 1;
        }
        tap(f, k, s.taps);
    }
    if t + 1e-9 >= at(END) {
        f.ev("dkb_end", k as i64, Vec::new());
        set_down(f, k);
        done(f, k);
    }
}

/// Where stroke `i` will be: at the enemy, or wild.
fn aim(f: &mut Fight, k: usize, i: usize, hurt: f64, when: f64) -> V2 {
    let o = 1 - k;
    let lim = f.rules.a - 0.35;
    // (one that is up in the air is aimed at where it comes down)
    let foe = match f.brain.drumkit[k].foe {
        Some(pin) => pin.leg.b,
        None => geom::add(
            f.balls[o].p,
            geom::scale(crate::brain::lead(f, f.balls[k].p, o, when - f.t), 0.6),
        ),
    };
    let wild = hurt >= SPOILS && i < 4;
    if wild {
        f.ev("dkb_wild", k as i64, vec![iv(i as i64)]);
    }
    let far = if wild { WILD } else { ERR * f.rng.random() };
    let spot = inside(geom::add(foe, geom::scale(dir(f.rng.uniform(-3.1, 3.1)), far)), lim);
    let stick = if i == 4 { 2 } else { 1 - (i as i64 % 2) };
    f.ev(
        "dkb_aim",
        k as i64,
        vec![iv(i as i64), fv(spot[0]), fv(spot[1]), fv(when), iv(stick)],
    );
    let r = if i == 4 { 0.9 } else { 0.45 };
    tells::publish(f, k, Shape::Circle { c: spot, r }, when);
    spot
}

/// A stroke comes down.
fn strike(f: &mut Fight, k: usize, i: usize, spot: V2) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let gap = geom::sub(foe, spot);
    let d = geom::norm(gap);
    let boom = i == 4;
    let (on, near) = if boom { (ON_BOOM, NEAR_BOOM) } else { (ON, NEAR) };
    // (one that is up in the air is not there)
    let up = f.brain.drumkit[k]
        .hat
        .is_some_and(|s| s.up.is_some_and(|t1| t1 > f.t + 0.05 * f.rules.beat));
    let there = !up && !f.balls[o].held && !f.balls[o].grabbed;
    let how = match d {
        _ if !there => 2,
        d if d <= on => 0,
        d if d <= near => 1,
        _ => 2,
    };
    let stick = if boom { 2 } else { 1 - (i as i64 % 2) };
    let way = if d > 0.05 { angle(gap) } else { f.rng.uniform(-3.1, 3.1) };
    let kind = if boom { "dkb_boom" } else { "dkb_hit" };
    let mut data = vec![iv(i as i64), fv(spot[0]), fv(spot[1]), iv(how), iv(stick)];
    if boom {
        data.remove(0);
    }
    f.ev(kind, k as i64, data);
    if !there {
        return;
    }
    if boom {
        if let Some(q) = f.brain.drumkit[k].hat.as_mut() {
            q.boomed = true;
        }
        let (high, beats) = match how {
            0 => (HIGH_BOOM, 2.0),
            1 => (3.0, 1.4),
            _ => (0.8, 0.6),
        };
        toss(f, k, way, clamp(1.6 - 0.4 * d, 0.6, 1.6), high, beats);
        match how {
            0 => drop(land(f, k, DMG_BOOM, "boom", spot)),
            1 => drop(land(f, k, DMG_BOOM_NEAR, "boom", spot)),
            _ => {}
        }
    } else {
        let beats = [0.92, 0.7, 0.45][how as usize];
        toss(f, k, way, [0.9, 0.6, 0.15][how as usize], HIGH[how as usize], beats);
        match how {
            0 => drop(land(f, k, DMG_ON, "stroke", spot)),
            1 => drop(land_light(f, k, DMG_NEAR, "near", spot)),
            _ => {}
        }
    }
}

/// One tap of the roll: they pop about, and the last one throws them up.
fn tap(f: &mut Fight, k: usize, i: usize) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let way = f.rng.uniform(-3.1, 3.1);
    let last = i + 1 == TAPS;
    let spot = geom::add(foe, geom::scale(dir(way), 0.25));
    f.ev("dkb_tap", k as i64, vec![iv(i as i64), fv(spot[0]), fv(spot[1])]);
    if last {
        toss(f, k, way + 3.1, 0.8, HIGH_ROLL, 1.35);
    } else {
        toss(f, k, way + 3.1, 0.32, 0.55, 0.25);
    }
    if f.brain.drumkit[k].foe.is_some() {
        land_light(f, k, DMG_TAP, "tap", foe);
    }
}
