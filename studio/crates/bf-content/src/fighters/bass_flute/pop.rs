//! HOOK AND POP, but for the umbrella itself (`hold.rs`): the lane on the floor before the J goes, the skid lines of
//! what it drags in, the star where it catches, the drops that wheel off the cloth as it bursts open; and the puddles.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::scene::to_world;

use super::hold::{BIG, POP, shield};
use super::kit::{DEEP, INK, LIGHT, Layer, P2, Sheet, W2, add, dither, ease_out, lerp, mul, rnd, see, sub, way3};
use super::scene::{F, Scene};
use super::track::{Lane, Pop};
use super::weather;

const WHITE: V3 = [255.0, 255.0, 255.0];
const COBALT: V3 = [0.0, 96.0, 240.0];

/// Seconds the skid lines stay after what was dragged stops.
const SKID: f64 = 1.7;

/// A point of the floor on the picture.
pub(super) fn floor_at(s: &Scene, q: W2) -> P2 {
    see(s.cam, to_world(q[0], q[1], 0.0)).0
}

/// What it leaves on the floor: puddles, skid lines, the lane.
pub(super) fn floor(s: &Scene, arr: &mut Img<f32>) {
    puddles(s, arr);
    skids(s, arr);
    for l in &s.tr.lanes {
        let left = l.t + l.secs - s.t;
        if s.t >= l.t && left > -0.08 {
            lane(s, arr, l, 1.0 - left.max(0.0) / l.secs.max(0.05));
        }
    }
}

/// The lane the J will take: dashes that run out along it, and at its end the J's own shape.
fn lane(s: &Scene, arr: &mut Img<f32>, l: &Lane, u: f64) {
    let me = s.me.p;
    let foe = s.foe.p;
    // it stays with them both until the J goes
    let d = [foe[0] - me[0], foe[1] - me[1]];
    let n = dmath::hypot(d[0], d[1]).max(1e-6);
    let way = [d[0] / n, d[1] / n];
    let mut sh = Sheet::new();
    let shown = l.reach.min(n) * ease_out(u * 3.0);
    let (long, gap) = (0.26, 0.2);
    let mut a = 0.75 + (s.t * 1.6) % (long + gap);
    while a < shown - 0.5 {
        let b = (a + long).min(shown - 0.5);
        let at = |x: f64| floor_at(s, [me[0] + way[0] * x, me[1] + way[1] * x]);
        sh.seg(at(a), at(b), 3.0, LIGHT);
        a += long + gap;
    }
    // where it will bite: a hook round the enemy, open to where it comes from, closing as the beat comes
    let (c, z) = (foe, 0.92 + 0.35 * (1.0 - ease_out(u)));
    let back = dmath::atan2(-way[1], -way[0]);
    let ring: Vec<P2> = (0..=22)
        .map(|i| {
            let a = back + lerp(0.55, PI + 0.45, f64::from(i) / 22.0);
            floor_at(s, [c[0] + z * dmath::cos(a), c[1] + z * dmath::sin(a)])
        })
        .collect();
    for w in ring.windows(2) {
        sh.seg(w[0], w[1], 3.0, LIGHT);
    }
    sh.outline(1, INK);
    sh.lay(arr, |_, _| true);
}

/// Two lines where the heels of what it drags scrape along the floor.
fn skids(s: &Scene, arr: &mut Img<f32>) {
    for c in &s.tr.casts {
        let Some(q) = c.caught else { continue };
        // until the pop, or until it is lost
        let end = s.tr.pops.iter().map(|p| p.t).find(|&t| t > q.t).unwrap_or(q.t + q.secs);
        let end = end.min(c.lost.unwrap_or(f64::MAX)).min(q.t + q.secs + 0.1);
        if s.t < q.t || s.t > end + SKID {
            continue;
        }
        let to = end.min(s.t);
        let n = ((to - q.t) / F).ceil().max(1.0) as usize;
        let path: Vec<W2> = (0..=n)
            .map(|i| s.was(1 - s.k, lerp(q.t, to, i as f64 / n as f64)))
            .collect();
        let mut sides: [Vec<P2>; 2] = [Vec::new(), Vec::new()];
        let mut nn = [0.0, 0.0];
        for w in path.windows(2) {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let len = dmath::hypot(d[0], d[1]);
            if len > 0.004 {
                nn = [-d[1] / len, d[0] / len];
            }
            for (j, side) in sides.iter_mut().enumerate() {
                let k = if j == 0 { 0.32 } else { -0.32 };
                side.push(floor_at(s, [w[1][0] + nn[0] * k, w[1][1] + nn[1] * k]));
            }
        }
        let mut sh = Sheet::new();
        for (w, col) in [(5.0, LIGHT), (3.0, DEEP)] {
            for side in &sides {
                for w2 in side.windows(2) {
                    sh.seg(w2[0], w2[1], w, col);
                }
            }
        }
        let solid = ((end + SKID - s.t) / 0.4).clamp(0.0, 1.0);
        sh.lay(arr, |x, y| dither(x, y, solid));
    }
}

/// The puddles: a dark lumpy pool with an arc of light in it.
fn puddles(s: &Scene, arr: &mut Img<f32>) {
    for (i, q) in s.tr.puddles.iter().enumerate() {
        let age = s.t - q.t;
        if !(0.0..q.secs).contains(&age) {
            continue;
        }
        let grow = ease_out(age / 0.2) * (1.0 - 0.6 * ((age - q.secs + 0.8) / 0.8).clamp(0.0, 1.0));
        let r = 1.1 * q.r * grow;
        let round = |k: f64| -> Vec<P2> {
            (0..28)
                .map(|j| {
                    let a = TAU * f64::from(j) / 28.0;
                    let lump = 1.0
                        + 0.14 * dmath::sin(3.0 * a + 9.0 * rnd(i, 3))
                        + 0.09 * dmath::sin(5.0 * a + 7.0 * rnd(i, 4));
                    floor_at(
                        s,
                        [
                            q.at[0] + r * k * lump * dmath::cos(a),
                            q.at[1] + r * k * lump * dmath::sin(a),
                        ],
                    )
                })
                .collect()
        };
        let mut sh = Sheet::new();
        sh.poly(&round(1.0), WHITE);
        weather::soak(arr, &sh, 1.15);
        let mut sh = Sheet::new();
        let edge = round(0.78);
        for w in edge[10..=17].windows(2) {
            sh.seg(w[0], w[1], 2.0, LIGHT);
        }
        // a ring now and then, where the last drops fall
        let v = (age * 1.3 + rnd(i, 9)).fract();
        if age < q.secs - 0.8 && v < 0.6 {
            let c = floor_at(s, q.at);
            let (rx, ry) = (4.0 + 26.0 * v * q.r, 3.0 + 21.0 * v * q.r);
            for j in 0..26 {
                let a = TAU * f64::from(j) / 26.0;
                sh.dot((c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a)), 1, LIGHT);
            }
        }
        sh.lay(arr, |_, _| true);
    }
}

/// The drops that wheel off the cloth.
fn wheel(s: &Scene, q: &Pop, sh: &mut Sheet) {
    let age = s.t - q.t;
    let n = if q.big { 26 } else { 16 };
    let r = if q.big { BIG } else { POP };
    let at = s.was(s.k, q.t);
    let mut b = s.mine();
    b.w = to_world(at[0], at[1], 0.6);
    let c = shield(&b, way3(q.dir), 0.92, r);
    let up = if c.axis[1].abs() < 0.95 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, -1.0]
    };
    let ea = super::kit::unit(cross(up, c.axis));
    let eb = cross(c.axis, ea);
    let life = if q.big { 0.42 } else { 0.34 };
    let u = age / life;
    for i in 0..n {
        let a = TAU * i as f64 / f64::from(n as u32) + 0.4 * rnd(i, 11);
        let out = add(mul(ea, dmath::cos(a)), mul(eb, dmath::sin(a)));
        let round = add(mul(ea, -dmath::sin(a)), mul(eb, dmath::cos(a)));
        let v = 3.0 + 1.6 * rnd(i, 12);
        let go = (1.0 - dmath::exp(-7.0 * age)) / 7.0;
        let mut w = add(c.heart(), mul(out, r * 0.95 + v * go));
        w = add(w, add(mul(round, 6.5 * go), mul(c.axis, 1.6 * go)));
        w[1] -= 3.6 * age * age;
        if w[1] < 0.0 {
            continue;
        }
        let p = see(s.cam, w).0;
        let size = if u < 0.4 {
            5
        } else if u < 0.75 {
            4
        } else {
            2
        };
        let col = match i % 4 {
            0 => WHITE,
            1 | 3 => COBALT,
            _ => LIGHT,
        };
        sh.dot(p, size, col);
    }
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// What flies about in front of the balls.
pub(super) fn layers(s: &Scene, out: &mut Vec<Layer>) {
    for q in &s.tr.pops {
        let life = if q.big { 0.42 } else { 0.34 };
        if (0.0..life).contains(&(s.t - q.t)) {
            let mut sh = Sheet::new();
            wheel(s, q, &mut sh);
            sh.outline(1, INK);
            out.push(Layer::new(s.front() - 0.02, sh));
        }
    }
}

/// The star where the J bites, over everything.
pub(super) fn marks(s: &Scene, sh: &mut Sheet) {
    for c in &s.tr.casts {
        let (t, w) = match (c.caught, c.zip) {
            (Some(q), _) => {
                let (me, foe) = (s.was(s.k, q.t), q.foe);
                let d = sub(to_world(foe[0], foe[1], 0.6), to_world(me[0], me[1], 0.6));
                (q.t, add(to_world(me[0], me[1], 0.6), mul(d, 0.72)))
            }
            (None, Some(z)) => (z.t, to_world(z.rope[0], z.rope[1], 0.8)),
            _ => continue,
        };
        let age = s.t - t;
        if (0.0..5.0 * F).contains(&age) {
            let f = age / F;
            let r = if f < 1.0 {
                8.0
            } else if f < 3.0 {
                15.0
            } else {
                9.0
            };
            let p = see(s.cam, w).0;
            sh.star(p, r + 3.0, 0.0, INK);
            sh.star(p, r, 0.0, WHITE);
        }
    }
}

/// What the pop does to the shape of the enemy's ball (`foe`), or to its own: its width and height.
pub(super) fn squash(pops: &[Pop], foe: bool, t: f64) -> Option<(f64, f64)> {
    let q = pops.iter().rev().find(|q| q.t <= t)?;
    let f = (t - q.t) / F;
    if foe {
        if !q.hit || f >= 7.0 {
            return None;
        }
        let k = if q.big { 1.25 } else { 1.0 };
        // flattened against the cloth, then it springs back
        let (x, y) = if f < 3.0 {
            (-0.24, 0.30)
        } else if f < 5.0 {
            (0.12, -0.12)
        } else {
            (-0.05, 0.05)
        };
        Some((1.0 + k * x, 1.0 + k * y))
    } else {
        // it leans back from the handle
        if f < 2.0 {
            Some((1.10, 0.90))
        } else if f < 4.0 {
            Some((0.95, 1.06))
        } else {
            None
        }
    }
}
