//! JUST YOU: it breathes in and puffs a little raincloud out of its lip plate; the cloud goes after the enemy, gets
//! darker and darker and rains on nobody else; its umbrella sails over and opens above the enemy, saved; the umbrella
//! goes home; and the cloud wrings itself out like a towel: one drop as big as a ball.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::scene::to_world;

use super::hold::{self, GUARD, Held, Lies};
use super::kit::{Canopy, Flute, INK, LIGHT, LONG, Layer, P2, Sheet, W2, ease, ease_out, lerp, lerp2, mix, rnd, see};
use super::scene::{Body, F, Scene};
use super::track::Cloud;

/// The engine's beats (keep in step with `bf_sim::brain::bflute::cloud`).
const RAIN: f64 = 1.0;
const LEND: f64 = 4.5;
const SAVED: f64 = 5.0;
const HOME: f64 = 6.0;
const BACK: f64 = 6.5;
const WRING: f64 = 6.25;
const SPLASH: f64 = 7.0;

const WHITE: V3 = [255.0, 255.0, 255.0];
const COBALT: [V3; 3] = [[84.0, 164.0, 255.0], [0.0, 96.0, 240.0], [0.0, 56.0, 160.0]];

fn into(c: &Cloud, t: f64) -> f64 {
    (t - c.t) / c.beat
}

/// Whether it got as far as `b` beats.
fn got(c: &Cloud, b: f64) -> bool {
    c.end > c.t + b * c.beat - 1e-6
}

/// Where the cloud is over the floor.
fn over(c: &Cloud, t: f64) -> W2 {
    let i = c.path.partition_point(|q| q.0 <= t);
    if i == 0 {
        return c.at;
    }
    let a = c.path[i - 1];
    match c.path.get(i) {
        Some(b) => lerp2(a.1, b.1, (t - a.0) / (b.0 - a.0).max(1e-6)),
        None => a.1,
    }
}

/// Its own umbrella over the enemy's head: how far on its way (0 at home, 1 there), if it is out.
fn lent(c: &Cloud, t: f64) -> Option<f64> {
    let v = into(c, t);
    c.lend?;
    if v < LEND {
        None
    } else if v < SAVED {
        Some(ease((v - LEND) / (SAVED - LEND)))
    } else if v < HOME {
        Some(1.0)
    } else if v < BACK {
        Some(1.0 - ease((v - HOME) / (BACK - HOME)))
    } else {
        None
    }
}

/// How the umbrella is held in it.
pub(super) fn held(s: &Scene, c: &Cloud, b: &Body, dir: V3) -> Held {
    let v = into(c, s.t);
    if let Some(u) = lent(c, s.t) {
        // through the air to the enemy, open side down over its head
        let foe = s.theirs();
        let hop = dmath::sin(PI * u);
        let (from, to) = (b.s, (foe.s.0 + 3.0, foe.s.1 - 1.55 * foe.rp));
        let at = (lerp(from.0, to.0, u), lerp(from.1, to.1, u) - 46.0 * hop);
        let going = v < SAVED;
        // it turns over once on the way, and comes to stand upright, the J down
        let spin = if u >= 1.0 {
            0.05 * dmath::sin(s.t * 5.0)
        } else {
            (1.0 - u) * TAU * if going { 1.0 } else { -1.0 }
        };
        let r = LONG * foe.ppu;
        let mut f = Flute {
            c: at,
            r,
            foot: PI / 2.0 + spin,
            mirror: false,
            cloth: 1.0,
            red: 0,
            pole: None,
        }
        .through(at, 0.05);
        let open = if going {
            ease((v - (SAVED - 0.16)) / 0.16)
        } else if v < HOME - 0.12 {
            1.0
        } else {
            1.0 - ease((v - HOME + 0.12) / 0.12)
        };
        let mut h = Held::new(f, Lies::Over);
        if open > 0.05 {
            f.cloth = 0.0;
            h.flute = Some(f);
            // the canopy stands over the enemy: its top where the foot ends
            let q = s.foe.p;
            let apex = to_world(q[0], q[1], 3.15);
            let mut top = Canopy::new(apex, [0.05, 1.0, 0.16], 1.5);
            top.open = open;
            top.spin = hold::turned(s.t - c.t, s.beat());
            h.canopy_z = Some(if s.own_z() > s.foe_z() {
                s.own_z() + 0.01
            } else {
                s.front() - 0.06
            });
            h = h.with(top);
        }
        return h;
    }
    if v < LEND {
        // the shield, as ever; it gives with the breath
        return hold::guard(
            s,
            b,
            dir,
            GUARD * hold::burst(s.t - c.t + 0.3),
            -0.06 * breath(v),
            hold::turned(s.t - c.t, s.beat()),
        );
    }
    // it has it back: ready for the next pop
    Held::new(hold::along(s.cam, b, dir, 0.0, 0.05), Lies::Behind)
}

/// The breath in and the three puffs out: 1 full, below 0 blowing.
fn breath(v: f64) -> f64 {
    if v < 0.42 {
        ease(v / 0.42)
    } else if v < 0.95 {
        let q = (v - 0.42) / 0.53;
        (1.0 - q) - 0.5 * dmath::sin(PI * 3.0 * q).abs()
    } else {
        0.0
    }
}

/// Its own ball's shape while it breathes, and the enemy's under the drop.
pub(super) fn squash(c: &Cloud, foe: bool, t: f64) -> Option<(f64, f64)> {
    let v = into(c, t);
    if !foe {
        if !(0.0..0.95).contains(&v) {
            return None;
        }
        let k = breath(v);
        return Some((1.0 + 0.16 * k, 1.0 + 0.16 * k));
    }
    let (t1, _, hit) = c.splash?;
    let f = (t - t1) / F;
    if !hit || !(0.0..10.0).contains(&f) {
        // looking up at the umbrella: a little taller
        return (c.lend.is_some() && (SAVED..HOME).contains(&v) && t < c.end)
            .then(|| (0.96, 1.05 + 0.02 * dmath::sin(t * 9.0)));
    }
    Some(if f < 4.0 {
        (1.55, 0.52)
    } else if f < 6.0 {
        (0.86, 1.18)
    } else {
        let q = (f - 6.0) / 4.0;
        (lerp(1.1, 1.0, q), lerp(0.92, 1.0, q))
    })
}

/// How soaked the enemy is at `t` (0 to 1).
pub(super) fn soaked(c: &Cloud, t: f64) -> f64 {
    let hits = c.rain.iter().filter(|r| r.2 && r.0 <= t).count() as f64;
    let mut k = (hits * 0.12).min(0.6);
    let mut last = c.rain.iter().rev().find(|r| r.2 && r.0 <= t).map_or(c.t, |r| r.0);
    if let Some((t1, _, true)) = c.splash
        && t >= t1
    {
        k = 1.0;
        last = t1;
    }
    k * (1.0 - ((t - last - 2.0) / 1.5).clamp(0.0, 1.0))
}

/// The cloud's middle on the picture.
fn place(s: &Scene, c: &Cloud, v: f64) -> P2 {
    let q = over(c, s.t);
    let p = see(s.cam, to_world(q[0], q[1], 0.6)).0;
    // it makes room for the umbrella
    let up = match lent(c, s.t) {
        Some(u) => 52.0 + 44.0 * u,
        None => 52.0,
    } + 46.0 * ease((v - WRING) / 0.4);
    let start = s.mine().s;
    let on = ease((v - 0.45) / 0.6);
    let bob = 2.0 * dmath::sin(s.t * 4.0);
    let y = p.1 - up + bob;
    (lerp(start.0, p.0, on), lerp(start.1 - 30.0, y, on).max(26.0))
}

/// The cloud itself, `dark` 0 to 1, `big` times its size.
fn puffs(sh: &mut Sheet, c: P2, dark: f64, big: f64, t: f64) {
    const LIT: [V3; 3] = [[248.0, 250.0, 255.0], [122.0, 134.0, 170.0], [58.0, 60.0, 92.0]];
    const MID: [V3; 3] = [[206.0, 216.0, 238.0], [92.0, 102.0, 140.0], [40.0, 40.0, 68.0]];
    const LOW: [V3; 3] = [[154.0, 166.0, 204.0], [62.0, 70.0, 106.0], [24.0, 24.0, 46.0]];
    let tone = |q: &[V3; 3]| -> V3 {
        // in steps, as the beats go
        let d = (dark * 6.0).round() / 6.0;
        if d < 0.5 {
            mix(q[0], q[1], d * 2.0)
        } else {
            mix(q[1], q[2], d * 2.0 - 1.0)
        }
    };
    const BALLS: [(f64, f64, f64); 5] = [
        (-25.0, 5.0, 13.0),
        (-11.0, -6.0, 16.0),
        (9.0, -9.0, 18.0),
        (25.0, 3.0, 14.0),
        (0.0, 7.0, 16.0),
    ];
    let ball = |i: usize| {
        let (x, y, r) = BALLS[i];
        let r = big * (r + 1.2 * dmath::sin(t * 3.0 + i as f64 * 1.9));
        ((c.0 + big * x, c.1 + big * y), r)
    };
    for i in 0..5 {
        let (q, r) = ball(i);
        sh.disc(q, r, tone(&LOW));
    }
    for i in 0..5 {
        let (q, r) = ball(i);
        sh.disc((q.0 - 0.08 * r, q.1 - 0.16 * r), r * 0.84, tone(&MID));
    }
    for i in 0..4 {
        let (q, r) = ball(i);
        sh.disc((q.0 - 0.22 * r, q.1 - 0.36 * r), r * 0.52, tone(&LIT));
    }
}

/// The cloud wrung out like a towel: twisted narrower and narrower, dark, its folds running round it.
fn towel(sh: &mut Sheet, c: P2, u: f64, t: f64) {
    const FOLDS: [V3; 3] = [[92.0, 96.0, 136.0], [58.0, 60.0, 92.0], [30.0, 30.0, 54.0]];
    let h = lerp(20.0, 35.0, ease(u));
    let shake = 1.6 * dmath::sin(t * 60.0) * u;
    let n = h as i64;
    for y in -n..=n {
        let q = y as f64 / h;
        // pinched in the middle, a knob at each end
        let knob = 1.0 - q * q;
        let half = lerp(34.0, 8.0 + 13.0 * (1.0 - knob), ease(u)) * if q.abs() > 0.94 { 0.8 } else { 1.0 };
        for x in (-half).ceil() as i64..=half.floor() as i64 {
            let e = x as f64 / half;
            let fold = (q * 5.0 + e * (0.7 + 1.1 * u) + u * 5.0).rem_euclid(1.0);
            let col = if fold < 0.24 {
                FOLDS[2]
            } else if fold < 0.62 {
                FOLDS[1]
            } else {
                FOLDS[0]
            };
            sh.set((c.0 + shake + x as f64).round() as i64, c.1.round() as i64 + y, col);
        }
    }
}

/// A drop of water, its round end's middle at `c`, `w` pixels wide.
pub(super) fn drop(sh: &mut Sheet, c: P2, w: f64) {
    let r = w / 2.0;
    let shape = |k: f64| -> Vec<P2> {
        (0..28)
            .map(|i| {
                let a = TAU * f64::from(i) / 28.0;
                let (x, y) = (dmath::sin(a), -dmath::cos(a));
                // the top runs up to a point
                let up = if y < 0.0 { y * (1.0 + 0.72 * y * y) } else { y };
                let thin = if y < 0.0 { 1.0 + 0.32 * y } else { 1.0 };
                (c.0 + r * k * x * thin, c.1 + r * k * up)
            })
            .collect()
    };
    sh.poly(&shape(1.0), COBALT[2]);
    let inner: Vec<P2> = shape(0.86).iter().map(|q| (q.0 - 0.06 * r, q.1 - 0.05 * r)).collect();
    sh.poly(&inner, COBALT[1]);
    let bar = (0.17 * w).round().max(2.0);
    sh.seg(
        (c.0 - 0.42 * r, c.1 - 0.35 * r),
        (c.0 - 0.42 * r, c.1 + 0.3 * r),
        bar,
        WHITE,
    );
    sh.dot(
        (c.0 + 0.36 * r, c.1 + 0.46 * r),
        (0.12 * w).round().max(2.0) as i64,
        COBALT[0],
    );
}

/// The crown the big drop throws up: eight spikes of water, and square drops that fly.
pub(super) fn crown(sh: &mut Sheet, c: P2, age: f64, size: f64, salt: u64) {
    let f = age / F;
    let up = if f < 5.0 {
        ease_out((f + 1.0) / 6.0)
    } else {
        1.0 - ease((f - 5.0) / 5.0)
    };
    let wide = size * lerp(0.4, 1.0, ease_out((f + 1.0) / 6.0));
    if f < 10.0 {
        // the far side first
        let mut order: Vec<usize> = (0..10).collect();
        let ang = |i: usize| TAU * i as f64 / 10.0 + 0.3;
        order.sort_by(|a, b| dmath::sin(ang(*a)).total_cmp(&dmath::sin(ang(*b))));
        for i in order {
            let a = ang(i);
            let base = |o: f64| {
                (
                    c.0 + wide * 0.72 * dmath::cos(a + o),
                    c.1 + wide * 0.44 * dmath::sin(a + o),
                )
            };
            let tall = up * size * (0.62 + 0.4 * rnd(i, salt));
            let tip = (
                c.0 + wide * 1.12 * dmath::cos(a),
                c.1 + wide * 0.62 * dmath::sin(a) - tall,
            );
            let col = if dmath::sin(a) < -0.1 { COBALT[2] } else { COBALT[1] };
            sh.poly(&[base(-0.36), tip, base(0.36)], col);
            let mid = base(-0.1);
            sh.seg(mid, (lerp(mid.0, tip.0, 0.7), lerp(mid.1, tip.1, 0.7)), 2.0, LIGHT);
        }
    }
    for i in 0..18 {
        let a = TAU * i as f64 / 18.0 + rnd(i, salt + 1);
        let v = size * (2.2 + 1.8 * rnd(i, salt + 2));
        let x = c.0 + dmath::cos(a) * v * age;
        let y =
            c.1 + 0.6 * dmath::sin(a) * v * age - size * (4.6 + 2.0 * rnd(i, salt + 3)) * age + size * 9.5 * age * age;
        if age < 0.46 && y < c.1 + 0.5 * size {
            sh.dot(
                (x, y),
                if age < 0.25 { 5 } else { 3 },
                if i % 3 == 0 {
                    WHITE
                } else {
                    COBALT[usize::from(i % 3 == 1)]
                },
            );
        }
    }
}

/// What is in the air.
pub(super) fn layers(s: &Scene, c: &Cloud, out: &mut Vec<Layer>) {
    let v = into(c, s.t);
    if v < 0.0 || s.t > c.end + 0.2 {
        return;
    }
    let front = s.front();
    // the cloud and its rain lie over the enemy, but behind its own ball where that stands further back
    let sky = if s.own_z() > s.foe_z() {
        s.own_z() + 0.012
    } else {
        front - 0.1
    };
    // the breath in: the air it takes
    if v < 0.42 {
        let b = s.mine();
        let mut sh = Sheet::new();
        for i in 0..10 {
            let a = TAU * i as f64 / 10.0 + 0.4 * rnd(i, 61);
            let u = (v / 0.42 * 1.4 + rnd(i, 62)).fract();
            let (r0, r1) = (lerp(58.0, 22.0, u), lerp(70.0, 26.0, u));
            let at = |r: f64| (b.s.0 + r * dmath::cos(a), b.s.1 + r * 0.8 * dmath::sin(a));
            sh.seg(at(r0), at(r1), 2.0, LIGHT);
        }
        out.push(Layer::new(front, sh));
    }
    let done = c.splash.is_some_and(|q| s.t >= q.0);
    let at = place(s, c, v);
    if v > 0.42 && !done && s.t < c.end {
        let dark = ((v - 0.6) / 4.2).clamp(0.0, 1.0);
        // the rain under it, only there
        if (RAIN - 0.2..WRING).contains(&v) {
            let mut sh = Sheet::new();
            let foe = s.theirs();
            let cover = lent(c, s.t).filter(|&u| u > 0.9);
            let floor = match cover {
                Some(_) => foe.s.1 - 60.0,
                None => foe.s.1 + 20.0,
            };
            for i in 0..16 {
                let life = 0.24;
                let x = s.t / life + rnd(i, 63);
                let (n, u) = (x.floor() as usize, x.fract());
                let dx = 58.0 * (rnd(i * 131 + n, 64) - 0.5);
                let y = lerp(at.1 + 12.0, floor, u);
                if y < floor - 5.0 {
                    sh.seg(
                        (at.0 + dx, y),
                        (at.0 + dx, y + 8.0),
                        2.0,
                        if i % 3 == 0 { WHITE } else { LIGHT },
                    );
                }
                // where it hits: the ball's top, or the umbrella that came to help
                if u > 0.86 {
                    let lift = match cover {
                        Some(_) => 0.0,
                        None => -(foe.rp + 6.0) * (1.0 - (dx / 34.0) * (dx / 34.0)).max(0.0).sqrt() - 18.0,
                    };
                    sh.dot((at.0 + dx - 3.0, floor + lift - 2.0), 2, WHITE);
                    sh.dot((at.0 + dx + 4.0, floor + lift - 4.0), 2, WHITE);
                }
            }
            out.push(Layer::new(sky + 0.004, sh));
        }
        let mut sh = Sheet::new();
        if v >= WRING && got(c, WRING) {
            let u = ((v - WRING) / (SPLASH - WRING)).clamp(0.0, 1.0);
            towel(&mut sh, at, (u * 1.25).min(1.0), s.t);
            for i in 0..5 {
                let w = (s.t * 5.0 + rnd(i, 65)).fract();
                sh.dot((at.0 + 12.0 * (rnd(i, 66) - 0.5), at.1 + 34.0 + 26.0 * w), 3, COBALT[0]);
            }
        } else if v < 0.95 {
            // three puffs from the lips that run together
            for i in 0..3 {
                let t0 = 0.42 + 0.14 * f64::from(i);
                let u = ((v - t0) / 0.36).clamp(0.0, 1.0);
                if u > 0.0 {
                    let b = s.mine();
                    let q = (lerp(b.s.0, at.0, ease_out(u)), lerp(b.s.1 - 18.0, at.1, ease_out(u)));
                    let big = lerp(0.18, 0.4 + 0.2 * f64::from(i), u);
                    puffs(
                        &mut sh,
                        (q.0 + 12.0 * (f64::from(i) - 1.0) * u, q.1),
                        0.0,
                        big,
                        s.t + f64::from(i),
                    );
                }
            }
        } else {
            let pop = 1.0 + 0.22 * dmath::sin(PI * ((v - 0.95) / 0.3).clamp(0.0, 1.0));
            // it gives a start each time it wets somebody
            let kick = c.rain.iter().any(|r| r.0 <= s.t && s.t - r.0 < 2.0 * F);
            puffs(&mut sh, (at.0, at.1 + if kick { 2.0 } else { 0.0 }), dark, pop, s.t);
        }
        sh.outline(1, INK);
        out.push(Layer::new(sky, sh));
        // the drop on its way down
        if let Some((t0, _, secs)) = c.wring {
            let left = t0 + secs - s.t;
            let falls = 5.0 * F;
            if (0.0..falls + 0.12).contains(&left) {
                let foe = see(s.cam, to_world(over(c, s.t)[0], over(c, s.t)[1], 0.9)).0;
                let u = (1.0 - left / falls).max(0.0);
                let grow = (1.0 - (left - falls).max(0.0) / 0.12).clamp(0.0, 1.0);
                let mut sh = Sheet::new();
                drop(
                    &mut sh,
                    (foe.0, lerp(at.1 + 44.0, foe.1 - 36.0, u * u)),
                    50.0 * lerp(0.35, 1.0, grow),
                );
                sh.outline(2, INK);
                out.push(Layer::new(front - 0.12, sh));
            }
        }
    }
    // saved
    if c.saved.is_some() && (SAVED + 0.12..HOME).contains(&v) && s.t < c.end {
        let foe = s.theirs();
        let u = (v - SAVED - 0.12) / (HOME - SAVED - 0.12);
        let mut sh = Sheet::new();
        heart(
            &mut sh,
            (foe.s.0 + 32.0, foe.s.1 - 22.0 - 14.0 * u),
            if u < 0.12 { 3 } else { 2 },
        );
        sh.outline(1, INK);
        out.push(Layer::new(front - 0.13, sh));
    }
    if let Some((t1, q, _)) = c.splash
        && (0.0..0.5).contains(&(s.t - t1))
    {
        let p = see(s.cam, to_world(q[0], q[1], 0.15)).0;
        let mut sh = Sheet::new();
        crown(&mut sh, p, s.t - t1, 52.0, 70);
        sh.outline(1, INK);
        out.push(Layer::new(front - 0.12, sh));
    }
}

/// A pixel heart.
fn heart(sh: &mut Sheet, c: P2, px: i64) {
    const H: [&[u8; 7]; 6] = [b".##.##.", b"#######", b"#######", b".#####.", b"..###..", b"...#..."];
    for (y, row) in H.iter().enumerate() {
        for (x, &b) in row.iter().enumerate() {
            if b == b'#' {
                let col = if (y, x) == (1, 1) { WHITE } else { [232.0, 40.0, 70.0] };
                sh.dot((c.0 + (x as i64 * px) as f64, c.1 + (y as i64 * px) as f64), px, col);
            }
        }
    }
}

/// The word where it lands.
pub(super) fn marks(s: &Scene, c: &Cloud, sh: &mut Sheet) {
    if let Some((t1, q, hit)) = c.splash
        && (0.05..0.75).contains(&(s.t - t1))
    {
        let p = see(s.cam, to_world(q[0], q[1], 0.6)).0;
        let hop = if s.t - t1 < 0.12 { 3.0 } else { 0.0 };
        sh.say("SPLOSH!", (p.0, p.1 - 62.0 - hop), if hit { 3 } else { 2 }, LIGHT);
    }
}
