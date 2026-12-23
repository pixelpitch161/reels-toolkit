//! Its level 3 special, FLEA CIRCUS: a cannon a third of the ring wide rolls in and follows the enemy. BOOM: out comes one
//! flea. It lands: 1 damage. Then the enemy rises off its own shadow: the flea is a strongman. One arm, over the shoulder,
//! into the cannon; and this time it is loaded. The second time the enemy sees the cannon and hides, in the cannon. After that
//! the two take turns, the strongman with less trouble every time.
//!
//! Events: `ukc_start` (when, which visit (0, 1, 2), the cannon's side of the picture: -1 left, 1 right, its middle x, y, the
//! shot x, y: its mouth, the beat); `ukc_boom` (from x, y, when it lands); `ukc_land` (x, y); `ukc_rise` (x, y, when it is up);
//! `ukc_lens` (x, y); `ukc_hup` (x, y); `ukc_toss` (from x, y, when it is in); `ukc_panic` (x, y, when it is in); `ukc_in`
//! (when the shot comes); `ukc_look` (the mouth x, y); `ukc_fuse` (the cannon x, y); `ukc_fire` (from x, y, to x, y, when); `ukc_slam` (x, y); `ukc_end`.
//! Hits: `speck`, `hup`, `cannon`, `rope_slam`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{
    DMG_SLAM, Does, TUNE, U2, carry_me, clamp, free, from_screen, fv, inside, iv, lerp, on_beat, on_screen, release,
    set_down, slam_with, smooth, sway, take, take_whole, to_rope,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// When things happen, in beats from the start.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// The first shot, and the landing of the flea.
    pub boom: f64,
    pub land: f64,
    /// The enemy leaves the floor; the magnifying glass; one arm; the toss; it is in the barrel.
    pub rise: f64,
    pub lens: f64,
    pub hup: f64,
    pub toss: f64,
    pub load: f64,
    /// The second shot, and the ropes.
    pub fire: f64,
    pub slam: f64,
}

/// The first visit; the second (it hides in the barrel: only its last three count); the third.
pub const PLANS: [Plan; 3] = [
    Plan {
        boom: 3.0,
        land: 4.0,
        rise: 6.0,
        lens: 7.0,
        hup: 8.0,
        toss: 9.0,
        load: 9.8,
        fire: 11.0,
        slam: 12.0,
    },
    Plan {
        boom: 99.0,
        land: 99.0,
        rise: 1.6,
        lens: 99.0,
        hup: 99.0,
        toss: 99.0,
        load: 3.0,
        fire: 7.0,
        slam: 8.0,
    },
    Plan {
        boom: 2.0,
        land: 3.0,
        rise: 4.0,
        lens: 4.5,
        hup: 5.0,
        toss: 5.5,
        load: 6.2,
        fire: 7.0,
        slam: 8.0,
    },
];
/// On the second visit: it looks into the barrel, and lights the fuse.
pub const LOOK: f64 = 4.0;
pub const FUSE: f64 = 6.0;
/// Where the cannon stands: across the picture, toward the camera; its mouth, from its middle; where the Ukulele stands.
const STAND: (f64, f64) = (2.1, 0.35);
const MOUTH: f64 = 1.3;
const BREECH: f64 = 1.35;
/// How far from the mouth the enemy has to be for the first shot to have somewhere to fly: where the cannon lands it is
/// pushed away, this fast.
const CLEAR: f64 = 2.0;
const SHOVE: f64 = 5.5;
/// How high the strongman lifts the enemy (ring units).
pub const LIFT: f64 = 2.3;
/// How far toward the camera and to the sides the enemy may be for the glass under it to be on the picture.
const ROOM: (f64, f64) = (1.7, 1.2);
/// The longest the strongman waits for an enemy that somebody else has hold of, in beats.
const PATIENCE: i64 = 4;
const DMG_HUP: f64 = 1.2;
const DMG_SHOT: f64 = 12.0;

/// A FLEA CIRCUS under way.
#[derive(Clone, Debug)]
pub struct Circus {
    t0: f64,
    visit: usize,
    /// The cannon's side of the picture.
    side: f64,
    /// Where the Ukulele comes from and stands; the cannon's middle and mouth.
    from: V2,
    at: V2,
    gun: V2,
    mouth: V2,
    done: usize,
    waited: i64,
    /// On the second visit: 1 it has looked into the barrel, 2 the fuse burns.
    looked: i64,
    /// Where the enemy was when it was taken, and where it is lifted (or runs to first).
    foe: V2,
    up: V2,
    to: V2,
}

/// Starts it, on the bar's first beat.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let visit = {
        let s = &mut f.brain.ukulele[k];
        let n = s.circuses;
        s.circuses += 1;
        if n == 0 { 0 } else { 1 + ((n - 1) % 2) as usize }
    };
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let x = on_screen(foe).0;
    // across the ring from the enemy
    let side = if x > 0.0 { -1.0 } else { 1.0 };
    let gun = from_screen(side * STAND.0, STAND.1);
    let mouth = geom::add(gun, geom::scale(U2, -side * MOUTH));
    let at = inside(
        geom::add(gun, geom::scale(U2, side * BREECH)),
        f.rules.a - 0.8 * radius(f, k),
    );
    f.brain.ukulele[k].circus = Some(Circus {
        t0,
        visit,
        side,
        from: me,
        at,
        gun,
        mouth,
        done: 0,
        waited: 0,
        looked: 0,
        foe,
        up: foe,
        to: foe,
    });
    let beat = f.rules.beat;
    f.ev(
        "ukc_start",
        k as i64,
        vec![
            fv(t0),
            iv(visit as i64),
            iv(side as i64),
            fv(gun[0]),
            fv(gun[1]),
            fv(mouth[0]),
            fv(mouth[1]),
            fv(beat),
        ],
    );
}

fn say(f: &mut Fight, k: usize, what: &str, p: V2) {
    f.ev(what, k as i64, vec![fv(p[0]), fv(p[1])]);
}

/// The enemy is in the strongman's hands: where it is `since` beats after the start, and how high.
fn lifted(c: &Circus, p: &Plan, since: f64) -> (V2, f64) {
    if since < p.toss {
        let u = smooth((since - p.rise) / 0.9);
        let hup = if since > p.hup {
            0.25 * dmath::exp(-3.0 * (since - p.hup))
        } else {
            0.0
        };
        return (lerp(c.foe, c.up, u), LIFT * u + hup);
    }
    let u = clamp((since - p.toss) / (p.load - p.toss), 0.0, 1.0);
    (
        lerp(c.up, c.mouth, u),
        LIFT * (1.0 - u) + 1.0 * u + 2.6 * 4.0 * u * (1.0 - u),
    )
}

/// It has seen the cannon: away from it, then back, and in.
fn panicking(c: &Circus, p: &Plan, since: f64) -> (V2, f64) {
    let turn = p.rise + 0.45 * (p.load - p.rise);
    if since < turn {
        let u = clamp((since - p.rise) / (turn - p.rise), 0.0, 1.0);
        return (lerp(c.foe, c.up, smooth(u)), 0.0);
    }
    let u = clamp((since - turn) / (p.load - turn), 0.0, 1.0);
    let z = if u > 0.6 {
        1.6 * dmath::sin(PI * (u - 0.6) / 0.8)
    } else {
        0.0
    };
    (lerp(c.up, c.mouth, u * (0.6 + 0.4 * u)), z)
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut c) = f.brain.ukulele[k].circus.clone() else {
        return;
    };
    if super::lost(f, k) && f.brain.ukulele[k].me.is_none() || super::gripped(f, k) {
        end(f, k);
        return;
    }
    let p = PLANS[c.visit];
    let since = (t - c.t0) / beat;
    let u = clamp(since / 0.9, 0.0, 1.0);
    carry_me(f, k, lerp(c.from, c.at, smooth(u)), 2.0 * dmath::sin(PI * u));
    if f.brain.ukulele[k].foe.is_some() && super::gripped(f, o) {
        end(f, k);
        return;
    }
    let due = |b: f64| since + 1e-9 >= b;
    let foe = f.balls[o].p;
    // the enemy, once it is taken
    if (4..=8).contains(&c.done) {
        let (at, z) = if c.visit == 1 {
            panicking(&c, &p, since)
        } else {
            lifted(&c, &p, since)
        };
        if c.done < 8 {
            f.brain.ukulele[k].foe_z = z;
            if c.visit == 1 {
                take(f, k, at)
            } else {
                take_whole(f, k, at)
            }
        } else {
            // in the barrel
            f.brain.ukulele[k].foe_z = 1.0;
            take_whole(f, k, c.gun);
        }
    }
    if c.done == 0 && c.visit != 1 && since > 1.0 {
        let gap = CLEAR + c.side * on_screen(geom::sub(foe, c.mouth)).0;
        if gap > 0.0 {
            super::sneeze::nudge(f, k, geom::scale(U2, -c.side * (SHOVE * dt).min(gap)));
        }
    }
    match c.done {
        0 if c.visit == 1 => c.done = 3,
        0 if due(p.boom) => {
            let t1 = c.t0 + p.land * beat;
            f.ev("ukc_boom", k as i64, vec![fv(c.mouth[0]), fv(c.mouth[1]), fv(t1)]);
            c.done = 1;
        }
        1 if due(p.land) => {
            say(f, k, "ukc_land", foe);
            // one point of a thousand, whatever the fight's handicaps say
            let b = &f.balls[o];
            let scale = f.rules.dmg_scale
                * f.rules.dmg_side.map_or(1.0, |side| side[k])
                * if b.resting { b.guard } else { 1.0 };
            f.damage(k, o, 0.1 / scale.max(1e-6), "speck", foe, 0);
            c.done = 3;
        }
        3 if due(p.rise) => {
            if !free(f, k) {
                // it waits for a beat
                c.waited += 1;
                if c.waited > PATIENCE {
                    end(f, k);
                    return;
                }
                c.t0 += beat;
                f.brain.ukulele[k].circus = Some(c);
                return;
            }
            super::hands_off(f, o);
            c.foe = foe;
            let (x, y) = on_screen(foe);
            if c.visit == 1 {
                // away from the cannon first
                let u = geom::scale(U2, -c.side);
                let lim = f.rules.a - radius(f, o);
                c.up = geom::add(foe, geom::scale(u, to_rope(foe, u, lim).min(1.3)));
                f.brain.ukulele[k].does = Does::Runs;
                let t1 = c.t0 + p.load * beat;
                f.ev("ukc_panic", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(t1)]);
                take(f, k, foe);
            } else {
                c.up = from_screen(clamp(x, -ROOM.0, ROOM.0), clamp(y, -ROOM.1, ROOM.1));
                f.brain.ukulele[k].does = Does::Lifted;
                f.ev("ukc_rise", k as i64, vec![fv(c.up[0]), fv(c.up[1]), fv(t + 0.9 * beat)]);
                take_whole(f, k, foe);
            }
            f.balls[o].boost = 0.0;
            f.balls[o].slow = 0.0;
            c.done = if c.visit == 1 { 7 } else { 4 };
        }
        4 if due(p.lens) => {
            say(f, k, "ukc_lens", c.up);
            c.done = 5;
        }
        5 if due(p.hup) => {
            say(f, k, "ukc_hup", c.up);
            f.damage(k, o, DMG_HUP * TUNE, "hup", foe, 0);
            c.done = 6;
        }
        6 if due(p.toss) => {
            let t1 = c.t0 + p.load * beat;
            f.ev("ukc_toss", k as i64, vec![fv(c.up[0]), fv(c.up[1]), fv(t1)]);
            c.done = 7;
        }
        7 if due(p.load) => {
            let t1 = c.t0 + p.fire * beat;
            f.ev("ukc_in", k as i64, vec![fv(t1)]);
            f.brain.ukulele[k].does = Does::Loaded;
            // (on the second visit the Ukulele takes its time)
            c.done = 8;
        }
        8 if c.visit == 1 && c.looked == 0 && due(LOOK) => {
            say(f, k, "ukc_look", c.mouth);
            c.looked = 1;
        }
        8 if c.visit == 1 && c.looked == 1 && due(FUSE) => {
            say(f, k, "ukc_fuse", c.gun);
            c.looked = 2;
        }
        8 if due(p.fire) => {
            let u = geom::scale(U2, -c.side);
            let lim = f.rules.a - radius(f, o);
            c.to = geom::add(c.mouth, geom::scale(u, to_rope(c.mouth, u, lim)));
            let t1 = c.t0 + p.slam * beat;
            f.ev(
                "ukc_fire",
                k as i64,
                vec![fv(c.mouth[0]), fv(c.mouth[1]), fv(c.to[0]), fv(c.to[1]), fv(t1)],
            );
            let dmg = DMG_SHOT * sway(f) * TUNE;
            f.damage(k, o, dmg, "cannon", c.mouth, 0);
            f.brain.ukulele[k].does = Does::Shot;
            c.done = 9;
        }
        9 => {
            let (a, b) = (c.t0 + p.fire * beat, c.t0 + p.slam * beat);
            let u = clamp((t - a) / (b - a), 0.0, 1.0);
            f.brain.ukulele[k].foe_z = 1.0 * (1.0 - u) + 0.9 * 4.0 * u * (1.0 - u);
            take_whole(f, k, lerp(c.mouth, c.to, u * (1.25 - 0.25 * u)));
            if t + 1e-9 >= b {
                let (to, u) = (c.to, geom::scale(U2, -c.side));
                say(f, k, "ukc_slam", to);
                slam_with(f, k, to, u, 1.4 * DMG_SLAM);
                c.done = 10;
            }
        }
        10 if due(p.slam + 0.7) => {
            end(f, k);
            return;
        }
        _ => {}
    }
    f.brain.ukulele[k].circus = Some(c);
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    release(f, k, way, 0.0);
    set_down(f, k);
    f.brain.ukulele[k].circus = None;
    f.ev("ukc_end", k as i64, Vec::<Value>::new());
}
