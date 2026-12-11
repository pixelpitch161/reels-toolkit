//! The BASS TRUMPET's level 2 special on the try-out workbench, VALKYRIE RIDE (try-out VK1, "every lane on them",
//! a variation on SG16 Ride of the Valkyries): four burning riders on winged horses charge across the ring, rope to
//! rope, one every [`EVERY`] beats. Each lane lights up [`WARN`] beats before its rider comes, aimed through where
//! the enemy stands; each lane turns a quarter round from the last, so the riders come from every side in
//! turn, and every lane runs at 45 degrees to the line from the enemy to the horn, so no lane runs over the horn.
//! A rider that meets the enemy tramples it (once a rider) and knocks it on along its way and out of the lane. Each
//! lane is announced to the enemy's brain as a tell, so it may step out of it. While the riders come, the horn steps
//! out of any lane it stands in.
//!
//! Events: `bk_ride` (theme) when it starts; `bk_lane` (which rider, start x, z, end x, z, seconds until it goes,
//! seconds it takes to cross, theme), from which the picture and the sound work out the whole charge; `bk_hit`
//! (x, z, which rider, the rider's way x, z, theme); `bk_end`. Hits: `ride`. The theme is the picture's only (0
//! ember riders, 1 winged gold, 2 ghost blue, 3 storm clouds), from the pair rule `lab` (`VK1E`, `VK1G`, `VK1B`,
//! `VK1S`; ember when none).

use bf_core::dmath;

use super::super::tells::{self, Shape};
use super::super::{clamp, unit};
use super::{State, dirv, fv, iv};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 1.
pub const NAME: &str = "VALKYRIE RIDE";
/// How many riders come, beats from one lane to the next, beats a lane shows before its rider goes, beats a rider
/// takes to cross the ring.
pub const RIDERS: usize = 4;
pub const EVERY: f64 = 2.0;
pub const WARN: f64 = 1.0;
pub const CROSS: f64 = 0.9;
/// How wide a rider is (from its line to the edge it tramples with).
pub const RIDER_R: f64 = 0.5;
/// How far inside the ropes a lane starts and ends.
const EDGE: f64 = 0.25;
/// A trample, and its knock.
const DMG_RIDE: f64 = 7.0;
const KNOCK_RIDE: f64 = 1.4;
/// How near a lane the horn may stand before it steps out.
const CLEAR: f64 = 1.3;

/// One rider's lane.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lane {
    /// When its rider sets off, and how long it takes to cross.
    t_go: f64,
    secs: f64,
    /// Where it starts and ends.
    p0: V2,
    p1: V2,
    /// Whether it has trampled them.
    hit: bool,
}

impl Lane {
    fn u(&self) -> V2 {
        unit(geom::sub(self.p1, self.p0))
    }

    /// Where its rider is at `t` (before it goes, at the start).
    fn rider(&self, t: f64) -> V2 {
        let s = ((t - self.t_go) / self.secs.max(1e-6)).clamp(0.0, 1.0);
        geom::add(self.p0, geom::scale(geom::sub(self.p1, self.p0), s))
    }
}

/// A ride under way.
#[derive(Clone, Debug, Default)]
pub struct Ride {
    t0: f64,
    lanes: Vec<Lane>,
    theme: i64,
}

/// The picture's theme for the ride, from the pair rule `lab`.
fn theme(f: &Fight) -> i64 {
    let has = |c: &str| super::super::lab::has(f, c);
    if has("VK1G") {
        1
    } else if has("VK1B") {
        2
    } else if has("VK1S") {
        3
    } else {
        0
    }
}

/// Starts the ride.
pub fn start(f: &mut Fight, k: usize) {
    let th = theme(f);
    f.brain.btrumpet[k].ride = Some(Ride {
        t0: f.t,
        lanes: Vec::new(),
        theme: th,
    });
    f.ev("bk_ride", k as i64, vec![iv(th)]);
}

/// Where a line from `p` along `u` meets the square of half-size `lim` (`p` inside it).
fn to_rope(p: V2, u: V2, lim: f64) -> V2 {
    let mut s = f64::INFINITY;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            let wall = if u[ax] > 0.0 { lim } else { -lim };
            s = s.min((wall - p[ax]) / u[ax]);
        }
    }
    geom::add(p, geom::scale(u, s.max(0.0)))
}

/// Lights rider `i`'s lane: through where the enemy stands, a quarter round from the last.
fn announce(f: &mut Fight, k: usize, i: usize, ride: &mut Ride) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let lim = f.rules.a - EDGE;
    let me = f.balls[k].p;
    // right through where they stand (leading them by their way was tried: it missed more, above all the huggers)
    let foe = f.balls[o].p;
    let inner = lim - 0.4;
    let aim = [clamp(foe[0], -inner, inner), clamp(foe[1], -inner, inner)];
    let to_me = geom::sub(me, aim);
    let beta = dmath::atan2(to_me[1], to_me[0]);
    let way = beta + 0.25 * dmath::PI + 0.5 * dmath::PI * i as f64;
    let u = dirv(way);
    let p0 = to_rope(aim, geom::scale(u, -1.0), lim);
    let p1 = to_rope(aim, u, lim);
    let (warn, secs) = (WARN * beat, CROSS * beat);
    let lane = Lane {
        t_go: f.t + warn,
        secs,
        p0,
        p1,
        hit: false,
    };
    ride.lanes.push(lane);
    let len = geom::norm(geom::sub(p1, p0));
    let data = vec![
        iv(i as i64),
        fv(p0[0]),
        fv(p0[1]),
        fv(p1[0]),
        fv(p1[1]),
        fv(warn),
        fv(secs),
        iv(ride.theme),
    ];
    f.ev("bk_lane", k as i64, data);
    let shape = Shape::Line {
        p0,
        u,
        len,
        half: RIDER_R + 0.15,
    };
    tells::publish(f, k, shape, lane.t_go + secs);
}

/// The ride's step: lanes light up on time, riders cross and trample; it ends once the last rider is across.
pub fn step(f: &mut Fight, k: usize) {
    let Some(mut ride) = f.brain.btrumpet[k].ride.take() else {
        return;
    };
    let o = 1 - k;
    let t = f.t;
    let beat = f.rules.beat;
    while ride.lanes.len() < RIDERS && t >= ride.t0 + (1.0 + EVERY * ride.lanes.len() as f64) * beat - 1e-9 {
        let i = ride.lanes.len();
        announce(f, k, i, &mut ride);
    }
    let foe = f.balls[o].p;
    let r_o = radius(f, o);
    let held = f.balls[o].held;
    let dmg_x = f.brain.btrumpet[k].dmg_x;
    for i in 0..ride.lanes.len() {
        let lane = ride.lanes[i];
        if lane.hit || held || t < lane.t_go || t > lane.t_go + lane.secs {
            continue;
        }
        let at = lane.rider(t);
        let gap = geom::sub(foe, at);
        if geom::norm(gap) < r_o + RIDER_R {
            ride.lanes[i].hit = true;
            let u = lane.u();
            // on along the rider's way and out of the lane, to the side they were on
            let n = [-u[1], u[0]];
            let side = if geom::dot(gap, n) >= 0.0 { 1.0 } else { -1.0 };
            let knock = unit(geom::add(u, geom::scale(n, 0.8 * side)));
            let hit = geom::add(foe, geom::scale(unit(gap), -r_o));
            let data = vec![fv(hit[0]), fv(hit[1]), iv(i as i64), fv(u[0]), fv(u[1]), iv(ride.theme)];
            f.ev("bk_hit", k as i64, data);
            if f.damage(k, o, DMG_RIDE * dmg_x, "ride", hit, 0) {
                f.knock(o, knock, KNOCK_RIDE);
            }
        }
    }
    let done = ride.lanes.len() == RIDERS && ride.lanes.iter().all(|l| t > l.t_go + l.secs + 0.1);
    if done {
        f.ev("bk_end", k as i64, vec![]);
    } else {
        f.brain.btrumpet[k].ride = Some(ride);
    }
}

/// While the riders come: the way out of a lane the horn stands in (a lane lit and not yet crossed), if any.
pub fn clear_of_lanes(s: &State, me: V2, t: f64, lim: f64) -> Option<V2> {
    let ride = s.ride.as_ref()?;
    for lane in &ride.lanes {
        if t > lane.t_go + lane.secs {
            continue;
        }
        let u = lane.u();
        let rel = geom::sub(me, lane.p0);
        let n = [-u[1], u[0]];
        let side = geom::dot(rel, n);
        if side.abs() < CLEAR {
            let out = geom::scale(n, if side >= 0.0 { 1.0 } else { -1.0 });
            let there = geom::add(me, geom::scale(out, 1.0));
            let back = there[0].abs() > lim || there[1].abs() > lim;
            return Some(if back { geom::scale(out, -1.0) } else { out });
        }
    }
    None
}
