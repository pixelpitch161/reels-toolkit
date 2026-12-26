//! HOOK AND POP, but for the umbrella itself (`hold.rs`): the lane on the floor before the J goes, the skid lines of
//! what it drags in, the star where it catches, the drops that wheel off the cloth as it bursts open; and the puddles.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::scene::to_world;

use super::hold::{BIG, POP, shield};
use super::kit::{DEEP, INK, LIGHT, Layer, P2, Sheet, W2, add, dither, ease_out, lerp, mul, rnd, see, sub, way3};
use super::scene::{F, Scene};
use super::track::Pop;
use super::weather;

const WHITE: V3 = [255.0, 255.0, 255.0];
const COBALT: V3 = [0.0, 96.0, 240.0];

/// Seconds the skid lines stay after what was dragged stops.
const SKID: f64 = 0.6;

/// A point of the floor on the picture.
pub(super) fn floor_at(s: &Scene, q: W2) -> P2 {
    see(s.cam, to_world(q[0], q[1], 0.0)).0
}

/// What it leaves on the floor: puddles, skid lines, the lane.
pub(super) fn floor(s: &Scene, arr: &mut Img<f32>) {
    puddles(s, arr);
    skids(s, arr);
    if let Some(l) = s.tr.lanes.iter().rev().find(|l| l.t <= s.t && s.t < l.end + 0.05) {
        lane(s, arr, ((s.t - l.t) / s.beat()).min(1.0));
    }
}

/// The lane the J will take, from when it aims (`u` 0) until it goes (1): dashes that run out along it, and at its end
/// the J's own shape round the enemy, closing.
fn lane(s: &Scene, arr: &mut Img<f32>, u: f64) {
    let me = s.me.p;
    let foe = s.foe.p;
    // it stays with them both until the J goes
    let d = [foe[0] - me[0], foe[1] - me[1]];
    let n = dmath::hypot(d[0], d[1]).max(1e-6);
    let way = [d[0] / n, d[1] / n];
    let mut sh = Sheet::new();
    let shown = n * ease_out(u * 3.0);
    let (long, gap) = (0.26, 0.2);
    let mut a = 0.75 + (s.t * 1.6) % (long + gap);
    while a < shown - 0.5 {
        let b = (a + long).min(shown - 0.5);
        let at = |x: f64| floor_at(s, [me[0] + way[0] * x, me[1] + way[1] * x]);
        sh.seg(at(a), at(b), 3.0, LIGHT);
        a += long + gap;
    }
    // where it will bite: a hook round the enemy, open to where it comes from, closing as the beat comes
    let (c, z) = (foe, 0.92 + 0.5 * (1.0 - ease_out(u)));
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

/// Two dashed lines where the heels of what it drags scrape along the floor (what it swings round itself flies).
fn skids(s: &Scene, arr: &mut Img<f32>) {
    for c in &s.tr.casts {
        let Some(q) = c.caught.filter(|q| !q.swing) else {
            continue;
        };
        // until the pop, or until it is lost
        let end = s.tr.pops.iter().map(|p| p.t).find(|&t| t > q.t).unwrap_or(q.t + q.secs);
        let end = end.min(c.lost.unwrap_or(f64::MAX)).min(q.t + q.secs);
        if s.t < q.t || s.t > end + SKID {
            continue;
        }
        let (a, b) = (s.was(1 - s.k, q.t), s.was(1 - s.k, end.min(s.t)));
        let d = [b[0] - a[0], b[1] - a[1]];
        let n = dmath::hypot(d[0], d[1]);
        if n < 0.3 {
            continue;
        }
        let way = [d[0] / n, d[1] / n];
        let mut sh = Sheet::new();
        let (long, gap) = (0.34, 0.16);
        for side in [0.34, -0.34] {
            let at = |x: f64| {
                floor_at(
                    s,
                    [a[0] + way[0] * x - way[1] * side, a[1] + way[1] * x + way[0] * side],
                )
            };
            let mut x = 0.0;
            while x < n {
                sh.seg(at(x), at((x + long).min(n)), 3.0, DEEP);
                x += long + gap;
            }
        }
        // on a dark floor their light side is what is seen
        if s.p.dark_floor() > 0.0 {
            sh.outline(1, [70.0, 104.0, 176.0]);
        }
        let solid = ((end + SKID - s.t) / 0.3).clamp(0.0, 1.0);
        sh.lay(arr, |x, y| dither(x, y, solid));
    }
}

/// What it swings round itself leaves a sickle of light behind it.
fn sickle(s: &Scene, out: &mut Vec<Layer>) {
    const TAIL: f64 = 0.16;
    for c in &s.tr.casts {
        let Some(q) = c.caught.filter(|q| q.swing) else {
            continue;
        };
        let end = c.lost.unwrap_or(q.t + q.secs).min(q.t + q.secs);
        if s.t <= q.t || s.t > end + TAIL {
            continue;
        }
        let (a, b) = ((s.t - TAIL).max(q.t), s.t.min(end));
        if b <= a {
            continue;
        }
        let n = 10;
        let (mut outer, mut inner) = (Vec::new(), Vec::new());
        for i in 0..=n {
            let u = f64::from(i) / f64::from(n);
            let t = lerp(a, b, u);
            let (me, foe) = (s.was(s.k, t), s.was(1 - s.k, t));
            let d = [foe[0] - me[0], foe[1] - me[1]];
            let far = dmath::hypot(d[0], d[1]).max(1e-6);
            let at = |k: f64| see(s.cam, to_world(foe[0] + d[0] / far * k, foe[1] + d[1] / far * k, 0.5)).0;
            outer.push(at(0.52 * u));
            inner.push(at(-0.42 * u));
        }
        let mut sh = Sheet::new();
        for (k, col) in [(1.0, LIGHT), (0.45, WHITE)] {
            let mut pts: Vec<P2> = outer.clone();
            pts.extend(
                inner
                    .iter()
                    .zip(&outer)
                    .rev()
                    .map(|(i, o)| (lerp(o.0, i.0, k), lerp(o.1, i.1, k))),
            );
            sh.poly(&pts, col);
        }
        out.push(Layer::new(s.foe_z() + 0.015, sh));
    }
}

/// The puddles: they run together into one pool, blue on a light floor and lit from within on a dark one, a line of
/// light along its far edge; in each an arc of light, and a ring now and then.
fn puddles(s: &Scene, arr: &mut Img<f32>) {
    let mut pool = Sheet::new();
    let mut marks = Sheet::new();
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
        pool.poly(&round(1.0), WHITE);
        let edge = round(0.7);
        for w in edge[11..=16].windows(2) {
            marks.seg(w[0], w[1], 2.0, LIGHT);
        }
        // a ring now and then, where the last drops fall
        let v = (age * 1.3 + rnd(i, 9)).fract();
        if age < q.secs - 0.8 && v < 0.6 {
            let c = floor_at(s, q.at);
            let (rx, ry) = (4.0 + 24.0 * v * q.r, 3.0 + 18.0 * v * q.r);
            for j in 0..26 {
                let a = TAU * f64::from(j) / 26.0;
                marks.dot((c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a)), 1, LIGHT);
            }
        }
    }
    weather::soak(arr, &pool, s.p.dark_floor());
    marks.lay(arr, |x, y| pool.get(x, y).is_some());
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
        let size = if u < 0.45 {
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
        sh.tear(p, size, col);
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
    sickle(s, out);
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

/// The star where the J bites, and the one where it is knocked aside, over everything.
pub(super) fn marks(s: &Scene, sh: &mut Sheet) {
    for &t in &s.tr.broken {
        let f = (s.t - t) / F;
        if (0.0..6.0).contains(&f) {
            let b = s.mine();
            let p = see(
                s.cam,
                add(b.w, mul(way3([dmath::cos(s.me.th), dmath::sin(s.me.th)]), 1.15)),
            )
            .0;
            let r = [10.0, 22.0, 17.0, 12.0, 8.0, 5.0][f as usize];
            sh.star(p, r + 3.0, 0.5, INK);
            sh.star(p, r, 0.5, WHITE);
            for i in 0..5 {
                let a = TAU * f64::from(i) / 5.0 + 0.4;
                let q = 12.0 + 6.5 * f;
                sh.dot((p.0 + q * dmath::cos(a), p.1 + q * dmath::sin(a)), 3, LIGHT);
            }
        }
    }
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
