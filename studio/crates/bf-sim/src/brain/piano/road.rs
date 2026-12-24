//! The road: its keyboard comes off the back rope and rolls out through the ring in front of its feet, another way each
//! time, and always to the red key. It dances along it, a key a note, and whoever is in the way is danced over.
//!
//! Events: `pn_road` (the row the keys come from, how many of its points there are to a note ([`PER`]), then those points x,
//! y, all the same way apart); `pn_rolled`: it is over; how far along it is (in notes) is in `pn_pose`; `pn_head` (x, y, how high: a note is played
//! on the enemy's head).

use bf_core::dmath::{self, PI, TAU};

use super::{Does, HEAD, Is, X, Z, between, clamp, dist, fv, go, hindered, iv, over, place, smooth, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Points of the road to a note (the picture lays a white key on each); on the long one, where they are close, fewer.
pub const PER: usize = 3;
const PER_LONG: usize = 2;
/// How near the ropes its middle goes.
const EDGE: f64 = 0.68;
/// The least a key is wide.
const LEAST: f64 = 0.33;
/// How far a bend is evened out (units).
const SOFT: f64 = 0.42;
/// The fastest it runs back onto its road, units a second.
const CATCHES: f64 = 11.0;
/// How far from a key it may be to play it.
const REACH: f64 = 1.2;
/// This near the enemy's middle it steps onto them.
pub(super) const ON_HEAD: f64 = 0.95;
/// How fast it gets up there and down again, units a second.
const CLIMBS: f64 = 14.0;

/// The ways a road can go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    /// Round the whole ring, the longer way.
    Round = 0,
    /// Straight over the enemy, and back up along the ropes.
    Over = 1,
    /// Down into the near corner, and up in bends.
    Snake = 2,
    /// Close round the enemy.
    Orbit = 3,
    /// A big eight (for the long tune).
    Eight = 4,
}

/// The road under its feet.
#[derive(Clone, Debug, Default)]
pub struct Road {
    pts: Vec<V2>,
    per: usize,
}

impl Road {
    /// The place of note `u` (between two notes: between them).
    pub(super) fn at(&self, u: f64) -> V2 {
        let x = clamp(u * self.per as f64, 0.0, (self.pts.len() - 1) as f64);
        let i = (x as usize).min(self.pts.len().saturating_sub(2));
        between(self.pts[i], self.pts[i + 1], x - i as f64)
    }
}

/// A point of the ring as it is seen: `x` to the right of its middle, `z` toward the camera.
fn seen(x: f64, z: f64) -> V2 {
    geom::add(geom::scale(X, x), geom::scale(Z, z))
}

/// A smooth line through the points `way`, `n` points of it, all the same way apart.
fn line(way: &[V2], n: usize, lim: f64) -> Vec<V2> {
    const FINE: usize = 16;
    let at = |i: i64| way[i.clamp(0, way.len() as i64 - 1) as usize];
    let mut fine = Vec::with_capacity(way.len() * FINE);
    for i in 0..way.len() as i64 - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for j in 0..FINE {
            let u = j as f64 / FINE as f64;
            let one = |k: usize| {
                let (p, q, r, s) = (a[k], b[k], c[k], d[k]);
                let v = 0.5
                    * (2.0 * q
                        + (r - p) * u
                        + (2.0 * p - 5.0 * q + 4.0 * r - s) * u * u
                        + (3.0 * q - p - 3.0 * r + s) * u * u * u);
                clamp(v, -lim, lim)
            };
            fine.push([one(0), one(1)]);
        }
    }
    fine.push(at(way.len() as i64 - 1));
    // no bend is sharper than a keyboard can go round: evened out over about half a unit
    let mut even = spread(&fine, 65);
    let step = dist(even[0], even[1]).max(1e-3);
    for _ in 0..((2.0 * SOFT * SOFT / (step * step)) as usize).min(400) {
        let was = even.clone();
        for i in 1..even.len() - 1 {
            even[i] = between(between(was[i - 1], was[i + 1], 0.5), was[i], 0.5);
        }
    }
    spread(&even, n)
}

/// `n` points of the line `way`, all the same way apart.
fn spread(way: &[V2], n: usize) -> Vec<V2> {
    let mut far = vec![0.0];
    for w in way.windows(2) {
        far.push(far[far.len() - 1] + dist(w[0], w[1]));
    }
    let all = far[far.len() - 1].max(1e-6);
    let mut i = 0;
    (0..n)
        .map(|j| {
            let to = all * j as f64 / (n - 1) as f64;
            while i + 2 < far.len() && far[i + 1] < to {
                i += 1;
            }
            let u = (to - far[i]) / (far[i + 1] - far[i]).max(1e-9);
            between(way[i], way[i + 1], clamp(u, 0.0, 1.0))
        })
        .collect()
}

/// Points on a circle round `c` from where `a` is seen to where `b` is, `way` round (1, -1), at least `least` of it.
fn round(c: V2, a: V2, b: V2, r: f64, way: f64, least: f64) -> Vec<V2> {
    let angle = |p: V2| dmath::atan2(p[1] - c[1], p[0] - c[0]);
    let (a0, a1) = (angle(a), angle(b));
    let mut turn = (way * (a1 - a0)).rem_euclid(TAU);
    if turn < least {
        turn += TAU;
    }
    let n = (turn / (0.27 * PI)).ceil().max(2.0) as usize;
    (1..n)
        .map(|i| {
            let x = a0 + way * turn * i as f64 / n as f64;
            [c[0] + r * dmath::cos(x), c[1] + r * dmath::sin(x)]
        })
        .collect()
}

/// Lays a road for `notes` notes from where it stands to the red key's end of row `row`. One that would be too short for its
/// keys goes round the ring instead. Says which way it goes.
pub(super) fn lay(f: &mut Fight, k: usize, row: usize, figure: Figure, notes: usize) -> Figure {
    let per = if figure == Figure::Eight { PER_LONG } else { PER };
    let n = (notes - 1) * per + 1;
    let mut figure = figure;
    let mut pts = points(f, k, row, figure, n);
    if dist(pts[0], pts[1]) < LEAST && figure != Figure::Eight {
        figure = Figure::Round;
        pts = points(f, k, row, figure, n);
    }
    let mut data = vec![iv(row as i64), iv(per as i64)];
    data.extend(pts.iter().flat_map(|p| [fv(p[0]), fv(p[1])]));
    f.ev("pn_road", k as i64, data);
    f.brain.piano[k].road = Some(Road { pts, per });
    figure
}

fn points(f: &Fight, k: usize, row: usize, figure: Figure, n: usize) -> Vec<V2> {
    let a = f.rules.a;
    let lim = a - EDGE;
    let me = f.balls[k].p;
    let foe = f.balls[1 - k].p;
    let end = place(a, row, 1.7, EDGE);
    let side = if row == 0 { -1.0 } else { 1.0 };
    let mut way = vec![me];
    match figure {
        Figure::Round => way.extend(round(seen(0.0, 0.1), me, end, 0.72 * a, side, 1.1 * PI)),
        Figure::Orbit => {
            let c = [clamp(foe[0], -0.9, 0.9), clamp(foe[1], -0.9, 0.9)];
            way.extend(round(c, me, end, 1.62, side, 1.2 * PI));
        }
        Figure::Over => {
            let to = geom::sub(foe, me);
            let u = if geom::norm(to) > 0.2 { unit(to) } else { Z };
            let far = geom::add(foe, geom::scale(u, 2.3));
            let far = [clamp(far[0], -lim, lim), clamp(far[1], -lim, lim)];
            way.push(foe);
            way.push(far);
            // back up on the side with more room
            let mid = between(far, end, 0.5);
            let x = geom::dot(far, X);
            let s = if x.abs() > 0.4 { x.signum() } else { side };
            way.push(geom::add(mid, seen(1.3 * s, 0.6)));
        }
        Figure::Snake => {
            way.push(seen(-0.9 * side, 2.0));
            way.push(seen(1.1 * side, 1.5));
            way.push(seen(-1.0 * side, -0.4));
        }
        Figure::Eight => {
            way.push(seen(0.0, 0.0));
            way.extend(
                [
                    (1.9, 0.9),
                    (0.0, 2.5),
                    (-1.9, 0.9),
                    (0.0, -0.2),
                    (1.9, -0.7),
                    (0.9, -1.8),
                ]
                .map(|p| seen(side * p.0, p.1)),
            );
            way.push(seen(-1.6 * side, -0.9));
        }
    }
    way.push(end);
    line(&way, n, lim)
}

/// The road is rolled up.
pub(super) fn gone(f: &mut Fight, k: usize) {
    let s = &mut f.brain.piano[k];
    s.on = -1.0;
    s.on_foe = 0.0;
    let was = s.road.take();
    f.balls[k].air = false;
    if was.is_some() {
        f.ev("pn_rolled", k as i64, vec![]);
    }
}

/// How far along its notes it is at beat `x`, and how high it hops: `at` are the beats of its notes.
fn along(at: &[f64], x: f64) -> (f64, f64) {
    let i = at.partition_point(|q| *q <= x + 1e-9);
    if i == 0 {
        return (0.0, 0.0);
    }
    if i == at.len() {
        return ((at.len() - 1) as f64, 0.0);
    }
    let (a, b) = (at[i - 1], at[i]);
    let u = (x - a) / (b - a);
    if b - a < 0.75 {
        return ((i - 1) as f64 + u, 0.22 * 4.0 * u * (1.0 - u));
    }
    // it takes its time, and jumps
    let v = clamp((u - 0.2) / 0.8, 0.0, 1.0);
    let high = (0.6 * (b - a)).min(1.1);
    ((i - 1) as f64 + smooth(v), high * 4.0 * v * (1.0 - v))
}

/// Dances along the road at beat `x` of its notes `at`; its height is that of the floor, or of the enemy under its feet.
pub(super) fn dance(f: &mut Fight, k: usize, at: &[f64], x: f64, dt: f64) {
    let (u, hop) = along(at, x);
    let Some(to) = f.brain.piano[k].road.as_ref().map(|r| r.at(u)) else {
        return;
    };
    f.brain.piano[k].on = u;
    if hindered(f, k) {
        f.balls[k].air = false;
        return;
    }
    f.brain.piano[k].does = Does::Plays;
    go(f, k, to, CATCHES, dt);
    climb(f, k, hop, dt);
}

/// It goes over the enemy instead of through them.
pub(super) fn climb(f: &mut Fight, k: usize, hop: f64, dt: f64) {
    let o = 1 - k;
    let d = dist(f.balls[k].p, f.balls[o].p);
    let there = f.brain.piano[k].foe_is == Is::Free && f.balls[o].hp > 0.0;
    let near = there && d < ON_HEAD + 0.4;
    let s = &mut f.brain.piano[k];
    let to = if near { HEAD } else { 0.0 };
    s.on_foe += clamp(to - s.on_foe, -CLIMBS * dt, CLIMBS * dt);
    s.up = s.on_foe + hop;
    let touch = radius(f, k) + radius(f, o) + 0.1;
    f.balls[k].air = there && d < touch;
}

/// Whether it can play the note `u` of its road now.
pub(super) fn reaches(f: &Fight, k: usize, u: f64) -> bool {
    let at = f.brain.piano[k].road.as_ref().map(|r| r.at(u));
    !hindered(f, k) && at.is_some_and(|p| dist(f.balls[k].p, p) <= REACH)
}

/// Whether the enemy's head is under its foot.
pub(super) fn on_head(f: &Fight, k: usize) -> bool {
    let o = 1 - k;
    !over(f) && f.brain.piano[k].foe.is_none() && dist(f.balls[k].p, f.balls[o].p) < ON_HEAD
}
