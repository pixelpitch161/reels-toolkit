//! ROUND OF APPLAUSE, the wind-up drummer's low-HP special, once in a fight: it runs down in the middle of a clap, in the corner
//! nearest to us. Its tail taps on alone, tok, tok, and stops. Silence. The crowd tries to clap it back to life, on 1 and 3: nothing. It opens one eye,
//! shakes its head, taps its foot. On 2 and 4, then; and what that winds up is somebody much bigger. Behind the far corner a giant monkey
//! rises; from both sides of the picture come two cymbals as tall as the ring; they follow the enemy, stop, a beat of silence: CRASH.
//! The enemy peels off the brass, as thin as paper; a giant finger turns the key in the small one's back, one click.
//!
//! Events: `dkc_start` (its corner x, z; when it is down); `dkc_crowd` (which; 0 on the wrong beat, 1 on the right one; when); `dkc_eye` (when it shakes its head; until when);
//! `dkc_rise` (when it is up); `dkc_plates` (when they are in); `dkc_at` (x, z: where they will meet); `dkc_lock` (x, z);
//! `dkc_crash` (x, z; 1 they have them full on, 0 the edge); `dkc_open` (x, z); `dkc_finger` (when it turns the key); `dkc_wake`; `dkc_round` (x, z: the enemy
//! pops round again); `dkc_end`. Hits: `crash`, `edge`.

use super::{
    D2, How, Leg, TUNE, U2, angle, dir, done, flatten, free, fv, go, inside, iv, land, on_beat, release, take, turn,
    ud, wind,
};
use crate::brain::tells::{self, Shape};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// What a hit on it counts while it lies there.
pub const GUARD: f64 = 0.3 * super::FRAIL;
/// Beats: it is in its corner, and still; the crowd claps, wrong and right; it shakes its head; the giant rises; is up; the plates are in; lock;
/// CRASH; they open; the finger; it wakes; the enemy is round again; over.
pub const DOWN: f64 = 2.5;
pub const WRONG: [f64; 2] = [4.0, 6.0];
pub const EYE: f64 = 6.75;
pub const RIGHT: [f64; 7] = [9.0, 11.0, 12.0, 12.5, 13.0, 13.5, 14.0];
pub const RISE: f64 = 9.0;
pub const PLATES: f64 = 11.0;
pub const IN: f64 = 12.5;
pub const LOCK: f64 = 15.0;
pub const CRASH: f64 = 16.0;
pub const OPEN: f64 = 17.5;
pub const FINGER: f64 = 18.0;
pub const WAKE: f64 = 18.75;
pub const ROUND: f64 = 19.25;
pub const END: f64 = 20.0;
/// Units a second the place where the plates will meet goes after the enemy.
const FOLLOW: f64 = 1.5;
/// How far from it, up or down the screen, they have it full on.
const FULL_ON: f64 = 1.2;
/// Damage.
const DMG_CRASH: f64 = 13.0 * TUNE;
const DMG_EDGE: f64 = 6.5 * TUNE;

/// One under way.
#[derive(Clone, Copy, Debug)]
pub struct Applause {
    t0: f64,
    /// How many of its parts have begun ([`PARTS`]).
    done: usize,
    /// Where the plates will meet, and when it last said so.
    at: V2,
    told: f64,
    full: bool,
}

/// What a part is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Crowd(i64, i64),
    Eye,
    Rise,
    Plates,
    Lock,
    Sweep,
    Crash,
    Open,
    Finger,
    Wake,
    Round,
    End,
}

/// Its parts, and the beats they begin on.
const PARTS: [(f64, Part); 20] = [
    (WRONG[0], Part::Crowd(0, 0)),
    (WRONG[1], Part::Crowd(1, 0)),
    (EYE, Part::Eye),
    (RIGHT[0], Part::Crowd(2, 1)),
    (RISE, Part::Rise),
    (RIGHT[1], Part::Crowd(3, 1)),
    (PLATES, Part::Plates),
    (RIGHT[2], Part::Crowd(4, 1)),
    (RIGHT[3], Part::Crowd(5, 1)),
    (RIGHT[4], Part::Crowd(6, 1)),
    (RIGHT[5], Part::Crowd(7, 1)),
    (RIGHT[6], Part::Crowd(8, 1)),
    (LOCK, Part::Lock),
    (CRASH - 0.3, Part::Sweep),
    (CRASH, Part::Crash),
    (OPEN, Part::Open),
    (FINGER, Part::Finger),
    (WAKE, Part::Wake),
    (ROUND, Part::Round),
    (END, Part::End),
];

/// It begins: it waddles to the corner nearest to us, slower and slower.
pub fn start(f: &mut Fight, k: usize) {
    let (t, beat, o) = (on_beat(f), f.rules.beat, 1 - k);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let lim = f.rules.a - radius(f, k);
    let place = inside(ud(0.0, 4.0), lim);
    f.brain.drumkit[k].applause = Some(Applause {
        t0: t,
        done: 0,
        at: foe,
        told: f64::NEG_INFINITY,
        full: true,
    });
    go(f, k, Leg::floor(me, place, t, t + DOWN * beat, How::Out));
    // whoever stands there makes room
    if geom::norm(geom::sub(foe, place)) < 1.6 && free(f, o) {
        f.knock(o, geom::sub(foe, geom::scale(place, 1.5)), 0.5);
    }
    f.ev(
        "dkc_start",
        k as i64,
        vec![fv(place[0]), fv(place[1]), fv(t + DOWN * beat)],
    );
}

/// Its step: each part begins on its beat; between them the plates follow the enemy.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(s) = f.brain.drumkit[k].applause else {
        return;
    };
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    let at = |b: f64| s.t0 + b * beat;
    // it sits with its face to us
    turn(f, k, angle(D2), dt, 2.0);
    if t >= at(PLATES) && t < at(LOCK) {
        let gap = geom::sub(f.balls[o].p, s.at);
        let far = geom::norm(gap);
        let by = (FOLLOW * dt).min(far);
        let to = if far > 1e-9 {
            geom::add(s.at, geom::scale(gap, by / far))
        } else {
            s.at
        };
        let tell = t - s.told >= 0.25 * beat - 1e-9;
        if let Some(q) = f.brain.drumkit[k].applause.as_mut() {
            q.at = to;
            if tell {
                q.told = t;
            }
        }
        if tell {
            f.ev("dkc_at", k as i64, vec![fv(to[0]), fv(to[1])]);
        }
    }
    if s.done >= PARTS.len() || t + 1e-9 < at(PARTS[s.done].0) {
        return;
    }
    if let Some(q) = f.brain.drumkit[k].applause.as_mut() {
        q.done += 1;
    }
    let foe = f.balls[o].p;
    let lim = f.rules.a - radius(f, o);
    match PARTS[s.done].1 {
        Part::Crowd(i, right) => f.ev("dkc_crowd", k as i64, vec![iv(i), iv(right), fv(t)]),
        Part::Eye => f.ev("dkc_eye", k as i64, vec![fv(at(EYE + 0.5)), fv(at(RISE - 0.25))]),
        Part::Rise => f.ev("dkc_rise", k as i64, vec![fv(at(PLATES))]),
        Part::Plates => {
            if let Some(q) = f.brain.drumkit[k].applause.as_mut() {
                q.at = foe;
            }
            f.ev("dkc_plates", k as i64, vec![fv(at(IN))]);
            f.ev("dkc_at", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        }
        Part::Lock => {
            f.ev("dkc_lock", k as i64, vec![fv(s.at[0]), fv(s.at[1])]);
            let left = geom::sub(s.at, geom::scale(U2, 4.5));
            tells::publish(
                f,
                k,
                Shape::Line {
                    p0: left,
                    u: U2,
                    len: 9.0,
                    half: 0.75,
                },
                at(CRASH),
            );
        }
        Part::Sweep => {
            // the plates push them along
            let off = geom::dot(geom::sub(foe, s.at), D2);
            let full = off.abs() <= FULL_ON;
            if let Some(q) = f.brain.drumkit[k].applause.as_mut() {
                q.full = full;
            }
            if free(f, o) {
                let to = inside(geom::add(s.at, geom::scale(D2, off)), lim);
                take(f, k, Leg::floor(foe, to, t, at(CRASH), How::In), true);
            }
        }
        Part::Crash => {
            f.ev(
                "dkc_crash",
                k as i64,
                vec![fv(s.at[0]), fv(s.at[1]), iv(i64::from(s.full))],
            );
            if s.full {
                if f.brain.drumkit[k].foe.is_some() {
                    take(f, k, Leg::still(foe, t), true);
                }
                flatten(f, k, false, angle(D2), at(ROUND));
                land(f, k, DMG_CRASH, "crash", foe);
            } else {
                // only the edge: they squirt out
                let way = geom::scale(D2, geom::dot(geom::sub(foe, s.at), D2).signum());
                release(f, k, way);
                f.knock(o, way, super::KNOCK_SOAP);
                land(f, k, DMG_EDGE, "edge", foe);
            }
        }
        Part::Open => f.ev("dkc_open", k as i64, vec![fv(foe[0]), fv(foe[1])]),
        Part::Finger => f.ev("dkc_finger", k as i64, vec![fv(at(WAKE))]),
        Part::Wake => {
            f.brain.drumkit[k].wide_awake = true;
            f.brain.drumkit[k].key = 0.0;
            wind(f, k, super::GEARS[2], 3);
            f.ev("dkc_wake", k as i64, Vec::new());
        }
        Part::Round => {
            if f.brain.drumkit[k].foe.is_some() {
                f.ev("dkc_round", k as i64, vec![fv(foe[0]), fv(foe[1])]);
                release(f, k, dir(angle(D2) + 3.1));
            }
        }
        Part::End => {
            f.ev("dkc_end", k as i64, Vec::new());
            done(f, k);
        }
    }
}
