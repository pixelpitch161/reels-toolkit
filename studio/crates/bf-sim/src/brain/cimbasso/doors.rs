//! CIMBASSO's level 3 special, WRONG DOOR: five coloured doors clack up along the two far ropes, one for each of its
//! five valves. It knocks the enemy through one; the door slams; light falls out of another, which flies open and
//! shoots the enemy back out to the middle, where the cimbasso bats it into the next. Three times, faster each time.
//! The last door sets it down in front of the middle one, unhurt, and that door falls on it. Then the others fall, clack,
//! clack, clack, clack.
//!
//! The doors stand facing the camera in an upside-down V ([`DOORS`]). The enemy is free until the cimbasso reaches it
//! ([`BATS`]`[0]`); from then to the last slam the engine carries it (`Ball::held`), and between a door that takes it and
//! the one that gives it back the picture hides it. Anything else that takes hold of either of them breaks it off.
//!
//! Events: `cd_start` (1 when mirrored); `cd_bat` (which, x, y, the door it flies to); `cd_in` (which, the door);
//! `cd_lit` (which, the door it will come out of); `cd_out` (which, the door, where it flies to x, y); `cd_stand` (x, y);
//! `cd_fall` (the door); `cd_slam` (the door, x, y, 1 if it hurt); `cd_clack` (a door falls on nobody); `cd_break`;
//! `cd_end`. Hits: `bat`, `door`, `doorfall`.

use super::super::blocks::View;
use super::{at_ud, carry, dash, driven, ease, fv, iv, land, mix, release, swing, take, taken_hold, ud};
use crate::fight::Fight;
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 2.
pub const NAME: &str = "WRONG DOOR";
/// Where the doors stand, left to right: across the screen, toward the camera.
pub const DOORS: [V2; 5] = [[-2.62, -0.85], [-1.36, -2.1], [0.0, -3.15], [1.36, -2.1], [2.62, -0.85]];
/// How tall a door is, and half its width.
pub const TALL: f64 = 2.55;
pub const HALF: f64 = 0.82;
/// Beats: the bats, the doors that take it, the doors that light up, the doors that give it back.
pub const BATS: [f64; 3] = [2.0, 4.0, 5.5];
pub const IN: [f64; 3] = [2.5, 4.4, 5.85];
pub const LIT: [f64; 3] = [2.8, 4.6, 6.0];
pub const OUT: [f64; 3] = [3.4, 5.0, 6.25];
/// It is set down; the door begins to fall; it lands; each of the others; the end.
pub const DOWN: f64 = 6.75;
pub const FALL: f64 = 7.4;
pub const SLAM: f64 = 8.0;
pub const REST: f64 = 0.25;
pub const END: f64 = 9.5;
/// Which doors take it and give it back, for the three times; mirrored when it starts on the right.
const WAY_IN: [usize; 3] = [0, 1, 4];
const WAY_OUT: [usize; 3] = [3, 4, 1];
/// The door that falls on it.
pub const LAST: usize = 2;
/// Where the cimbasso stands to bat, and where the enemy is set down (across, toward the camera).
const HOME: V2 = [0.0, 1.0];
pub const SET: V2 = [0.0, -1.75];
/// How far from the cimbasso's centre the enemy is when it is batted.
const PUSH: f64 = 1.25;
/// When its first run starts.
const RUN: f64 = 1.35;
/// Damage: a bat, a door, the door that falls; the last knock.
const DMG_BAT: f64 = 3.5;
const DMG_DOOR: f64 = 4.0;
const DMG_FALL: f64 = 17.0;
const KNOCK_FALL: f64 = 0.9;

/// A WRONG DOOR under way.
#[derive(Clone, Debug)]
pub struct Doors {
    t0: f64,
    mirror: bool,
    /// Which of its moments are past.
    at: usize,
    /// Where the cimbasso's and the enemy's current moves left from.
    me: V2,
    foe: V2,
    fallen: usize,
}

fn door(i: usize, mirror: bool) -> usize {
    if mirror { 4 - i } else { i }
}

/// The point of the floor in a door's opening.
fn sill(i: usize) -> V2 {
    at_ud(DOORS[i][0], DOORS[i][1] + 0.12)
}

/// The door that takes the enemy on turn `i`, and the one that gives it back.
pub fn pair(i: usize, mirror: bool) -> (usize, usize) {
    (door(WAY_IN[i], mirror), door(WAY_OUT[i], mirror))
}

/// Where the enemy meets the cimbasso for bat `i` (after the first): on the way to the next door.
fn meet(i: usize, mirror: bool) -> V2 {
    let home = at_ud(HOME[0], HOME[1]);
    let to = sill(pair(i, mirror).0);
    geom::add(home, geom::scale(super::unit(geom::sub(to, home)), PUSH))
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    super::fold(f, k);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    // toward the side the enemy is already on
    let mirror = ud(geom::sub(foe, me))[0] > 0.0;
    f.brain.cimbasso[k].doors = Some(Doors {
        t0: f.t,
        mirror,
        at: 0,
        me,
        foe,
        fallen: 0,
    });
    f.ev("cd_start", k as i64, vec![iv(i64::from(mirror))]);
}

/// Where the cimbasso wants to stand before its first bat: on the enemy's other side from the first door.
pub fn stand(f: &Fight, k: usize, v: &View) -> Option<V2> {
    let s = f.brain.cimbasso[k].doors.as_ref()?;
    if s.at >= 2 {
        return Some(at_ud(HOME[0], HOME[1] + 0.4));
    }
    let away = super::unit(geom::sub(v.foe, sill(pair(0, s.mirror).0)));
    let to = geom::add(v.foe, geom::scale(away, 2.0));
    Some([super::clamp(to[0], -v.lim, v.lim), super::clamp(to[1], -v.lim, v.lim)])
}

/// The special's step.
pub fn step(f: &mut Fight, k: usize) {
    let Some(mut s) = f.brain.cimbasso[k].doors.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - s.t0) / beat + 1e-9;
    let hold = s.at >= 2 && b < SLAM;
    if f.winner.is_some() || taken_hold(f, k) || (hold && driven(f, o)) {
        if hold {
            // out of the doors, in front of them
            let p = f.balls[o].p;
            f.balls[o].p = super::hold(p, f.rules.a - crate::fight::radius(f, o));
            release(f, o, super::D);
        }
        if s.at >= 1 && b < DOWN {
            land(f, k, super::D);
        }
        f.ev("cd_break", k as i64, vec![]);
        return;
    }
    let home = at_ud(HOME[0], HOME[1]);
    if s.at == 0 && b >= RUN {
        s.at = 1;
        s.me = f.balls[k].p;
    }
    if s.at == 1 {
        let foe = f.balls[o].p;
        let to = super::unit(geom::sub(foe, sill(pair(0, s.mirror).0)));
        let to = super::open_side(s.me, foe, to, PUSH, f.rules.a - crate::fight::radius(f, k));
        let x = super::clamp((b - RUN) / (BATS[0] - RUN), 0.0, 1.0);
        dash(f, k, swing(s.me, foe, to, PUSH, x * x));
        if b >= BATS[0] {
            if driven(f, o) || f.balls[o].held {
                // it is on a move of its own: the doors wait for it, a few beats at most
                if s.fallen > 60 {
                    land(f, k, super::D);
                    f.ev("cd_break", k as i64, vec![]);
                    return;
                }
                s.fallen += 1;
                s.t0 = t - (BATS[0] - 0.02) * beat;
                f.brain.cimbasso[k].doors = Some(s);
                return;
            }
            s.fallen = 0;
            s.at = 2;
            s.me = f.balls[k].p;
            take(f, o);
            bat(f, k, &mut s, 0);
        }
    }
    // the three turns: bat, in, lit, out
    for i in 0..3 {
        let (a, z) = pair(i, s.mirror);
        let base = 2 + 4 * i;
        if s.at == base {
            let x = super::clamp((b - BATS[i]) / (IN[i] - BATS[i]), 0.0, 1.0);
            carry(f, o, mix(s.foe, sill(a), x));
            if b >= IN[i] {
                s.at += 1;
                f.ev("cd_in", k as i64, vec![iv(i as i64), iv(a as i64)]);
                let p = sill(a);
                f.damage(k, o, DMG_DOOR, "door", p, 0);
            }
        }
        if s.at == base + 1 {
            carry(f, o, sill(a));
            if b >= LIT[i] {
                s.at += 1;
                f.ev("cd_lit", k as i64, vec![iv(i as i64), iv(z as i64)]);
            }
        }
        if s.at == base + 2 {
            carry(f, o, sill(z));
            if b >= OUT[i] {
                s.at += 1;
                let to = if i < 2 {
                    meet(i + 1, s.mirror)
                } else {
                    at_ud(SET[0], SET[1])
                };
                f.ev(
                    "cd_out",
                    k as i64,
                    vec![iv(i as i64), iv(z as i64), fv(to[0]), fv(to[1])],
                );
            }
        }
        if s.at == base + 3 {
            let (to, end) = if i < 2 {
                (meet(i + 1, s.mirror), BATS[i + 1])
            } else {
                (at_ud(SET[0], SET[1]), DOWN)
            };
            let x = super::clamp((b - OUT[i]) / (end - OUT[i]), 0.0, 1.0);
            carry(f, o, mix(sill(z), to, 1.0 - (1.0 - x) * (1.0 - x)));
            if b >= end {
                s.at += 1;
                if i < 2 {
                    bat(f, k, &mut s, i + 1);
                } else {
                    f.ev("cd_stand", k as i64, vec![fv(to[0]), fv(to[1])]);
                    // it has done its part: it walks again
                    land(f, k, super::D);
                }
            }
        }
    }
    // the cimbasso goes home to the middle after its first bat and stays there to bat
    if (2..14).contains(&s.at) {
        let x = ease((b - BATS[0] - 0.3) / 1.0);
        dash(f, k, mix(s.me, home, x));
    }
    if s.at == 14 {
        carry(f, o, at_ud(SET[0], SET[1]));
        if b >= FALL {
            s.at = 15;
            f.ev("cd_fall", k as i64, vec![iv(LAST as i64)]);
        }
    }
    if s.at == 15 {
        carry(f, o, at_ud(SET[0], SET[1]));
        if b >= SLAM {
            s.at = 16;
            let p = f.balls[o].p;
            release(f, o, super::D);
            let hurt = f.damage(k, o, DMG_FALL, "doorfall", p, 0);
            if hurt {
                f.knock(o, super::D, KNOCK_FALL);
            }
            let data = vec![iv(LAST as i64), fv(p[0]), fv(p[1]), iv(i64::from(hurt))];
            f.ev("cd_slam", k as i64, data);
        }
    }
    // the others go down one after another, from the outside in
    while s.at == 16 && s.fallen < 4 && b >= SLAM + REST * (s.fallen + 1) as f64 {
        let i = [0, 1, 3, 4][s.fallen];
        s.fallen += 1;
        f.ev("cd_clack", k as i64, vec![iv(door(i, s.mirror) as i64)]);
    }
    if b >= END {
        f.ev("cd_end", k as i64, vec![]);
        return;
    }
    f.brain.cimbasso[k].doors = Some(s);
}

/// The cimbasso bats the enemy on its way to the next door.
fn bat(f: &mut Fight, k: usize, s: &mut Doors, i: usize) {
    let o = 1 - k;
    let p = f.balls[o].p;
    s.foe = p;
    let to = pair(i, s.mirror).0;
    f.ev(
        "cd_bat",
        k as i64,
        vec![iv(i as i64), fv(p[0]), fv(p[1]), iv(to as i64)],
    );
    f.damage(k, o, DMG_BAT, "bat", p, 0);
}
