//! JUST YOU: it breathes in and puffs a little raincloud out of its lip plate; the cloud goes after the enemy, gets
//! darker and darker and rains on nobody else; its umbrella sails over and opens above the enemy, saved; the umbrella
//! goes home; and the cloud wrings itself out like a towel: one drop as big as a ball.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::scene::to_world;

use super::hold::{self, GUARD, Held, Lies};
use super::kit::{Canopy, Flute, INK, LIGHT, LONG, Layer, P2, Sheet, W2, ease, ease_out, lerp, lerp2, mix, rnd, see};
use super::scene::{Body, F, Scene, arch};
use super::track::Cloud;

/// The engine's beats (keep in step with `bf_sim::brain::bflute::cloud`).
const LEAVE: f64 = 1.25;
const RAIN: f64 = 2.0;
const LEND: f64 = 4.25;
const SAVED: f64 = 4.75;
const HOME: f64 = 6.25;
const BACK: f64 = 6.75;
const WRING: f64 = 6.25;
const SPLASH: f64 = 7.0;

/// Its breath in begins here; the three puffs come this far apart.
const IN: f64 = 0.7;
const PUFF: f64 = 0.25;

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
        // it stands to the enemy's side as if somebody held it there: the J level with its brow
        let (from, to) = (b.s, (foe.s.0 + 0.62 * foe.rp, foe.s.1 - 1.7 * foe.rp));
        let at = (lerp(from.0, to.0, u), lerp(from.1, to.1, u) - 46.0 * hop);
        let going = v < SAVED;
        // it turns over once on the way, and comes to stand upright, the J down
        let spin = if u >= 1.0 {
            0.04 * dmath::sin(s.t * 5.0)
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
            hold::burst((v - SAVED + 0.12) * c.beat).min(1.12)
        } else if v < HOME {
            1.0
        } else {
            1.0 - ease((v - HOME) * c.beat / (2.5 * F))
        };
        let mut h = Held::new(f, Lies::Over);
        if open > 0.05 {
            f.cloth = 0.0;
            h.flute = Some(f);
            // the canopy hides all of the shaft but its end; its rim comes down over the top of the enemy's ball
            let q = s.foe.p;
            let sink = 0.12 * kicks(c, s.t);
            let apex = to_world(q[0] + 0.1, q[1] - 0.1, 3.45 - sink);
            let mut top = Canopy::new(apex, [0.06, 1.0, 0.12], 1.36 * open.max(1.0));
            top.open = open.min(1.0);
            top.spin = hold::turned(s.t - c.t, s.beat());
            h = h.with(top);
            h.covers = true;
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

/// 1 for the two frames after each time it rains.
fn kicks(c: &Cloud, t: f64) -> f64 {
    f64::from(u8::from(c.rain.iter().any(|r| r.0 <= t && t - r.0 < 2.0 * F)))
}

/// The breath in and the three puffs out: 1 full, below 0 blowing.
fn breath(v: f64) -> f64 {
    if v < IN {
        0.0
    } else if v < LEAVE {
        ease((v - IN) / (LEAVE - IN - 0.08))
    } else if v < RAIN {
        let q = (v - LEAVE) / (RAIN - LEAVE);
        (1.0 - q) - 0.5 * dmath::sin(PI * 3.0 * q).abs()
    } else {
        0.0
    }
}

/// Its own ball's shape while it breathes, and the enemy's under the drop.
pub(super) fn squash(c: &Cloud, foe: bool, t: f64) -> Option<(f64, f64)> {
    let v = into(c, t);
    if !foe {
        if !(IN..RAIN).contains(&v) {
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
    // it makes room for the umbrella, and for the drop
    let up =
        54.0 + match lent(c, s.t) {
            Some(u) => 42.0 * u,
            None => 0.0,
        } + 14.0 * ease((v - WRING) / 0.4);
    let start = s.mine().s;
    let on = ease((v - LEAVE) / (RAIN - LEAVE));
    let bob = 2.0 * dmath::sin(s.t * 4.0);
    let y = p.1 - up + bob;
    (lerp(start.0, p.0, on), lerp(start.1 - 34.0, y, on).max(30.0))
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

/// The cloud wrung out like a towel, in four poses: squashed, pinched, twisted, and twisted as far as it goes. Two
/// round lumps are left of it, and the folds run slantwise round what is between them.
fn towel(sh: &mut Sheet, c: P2, u: f64, t: f64) {
    const FOLDS: [V3; 3] = [[108.0, 116.0, 162.0], [66.0, 72.0, 110.0], [30.0, 30.0, 54.0]];
    // its width, its height, how wide its waist is, how often the folds go round
    const POSES: [(f64, f64, f64, f64); 4] = [
        (64.0, 30.0, 60.0, 1.2),
        (52.0, 38.0, 24.0, 2.4),
        (38.0, 50.0, 13.0, 3.4),
        (30.0, 60.0, 8.0, 4.4),
    ];
    let pose = match u {
        u if u < 0.2 => 0,
        u if u < 0.45 => 1,
        u if u < 0.7 => 2,
        _ => 3,
    };
    let (w, h, waist, folds) = POSES[pose];
    // the two ends are turned against each other
    let wring = [0.0, 1.0, 1.0, 2.0][pose] * dmath::sin(t * 70.0).signum();
    // half its width, by how far from its middle: the waist, and the round lump at the end
    let half = |q: f64| -> f64 {
        let lump = (q - 0.64) / 0.36;
        let lump = 0.5 * w * (1.0 - lump * lump).max(0.0).sqrt();
        let neck = lerp(0.5 * waist, 0.42 * w, ease((q - 0.1) / 0.55));
        if q < 0.64 { neck.max(lump) } else { lump }
    };
    let n = (0.5 * h) as i64;
    for y in -n..=n {
        let q = y as f64 / (0.5 * h);
        let side = q.signum() * ease(q.abs() * 2.0);
        let wide = half(q.abs());
        for x in (-wide).ceil() as i64..=wide.floor() as i64 {
            let e = x as f64 / wide.max(1.0);
            // a fold: a dark line and the light along it, bent as it goes round
            let fold = (0.5 * q * folds + 0.34 * e + 0.1 * e * e * e + 0.25 * pose as f64).rem_euclid(1.0);
            let lit = e * 0.8 + 0.35 * q < -0.34;
            let col = if fold < 0.17 || e > 0.72 {
                FOLDS[2]
            } else if fold < 0.42 && e < 0.45 || lit {
                FOLDS[0]
            } else {
                FOLDS[1]
            };
            sh.set(
                (c.0 + wring * side + x as f64).round() as i64,
                c.1.round() as i64 + y,
                col,
            );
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
    // the light along its left side, bent as the drop is, and what comes through it on the right
    let bar = (0.13 * w).round().max(2.0);
    let arc = |k: f64, a0: f64, a1: f64, n: i32| -> Vec<P2> {
        (0..=n)
            .map(|i| {
                let a = lerp(a0, a1, f64::from(i) / f64::from(n)) * PI / 180.0;
                (c.0 + r * k * dmath::cos(a), c.1 - r * k * dmath::sin(a))
            })
            .collect()
    };
    for q in arc(0.6, 206.0, 146.0, 6).windows(2) {
        sh.seg(q[0], q[1], bar, WHITE);
    }
    sh.dot((c.0 - 0.34 * r, c.1 - 0.72 * r), bar as i64, WHITE);
    for q in arc(0.66, 318.0, 350.0, 4).windows(2) {
        sh.seg(q[0], q[1], (0.1 * w).round().max(1.0), COBALT[0]);
    }
}

/// How long the crown stands, in frames.
const CROWN: f64 = 9.0;

/// The crown the big drop throws up: a wall of water all round, its edge in seven fingers, a bead on each. Its far
/// half goes on `back`, its near half on `front` (the enemy stands in it).
fn crown(back: &mut Sheet, front: &mut Sheet, c: P2, age: f64) {
    const FINGERS: f64 = 7.0;
    let f = age / F;
    if f < CROWN {
        // it shoots up, stands, and sinks
        let up = if f < 1.0 {
            0.62
        } else if f < 5.0 {
            1.0
        } else {
            1.0 - 0.24 * (f - 4.0)
        }
        .max(0.0);
        let wide = lerp(30.0, 40.0, ease_out((f + 1.0) / 5.0));
        let deep = 0.68 * wide;
        let tall = 17.0 * up;
        let n = 84;
        let at = |i: i32| {
            let a = TAU * f64::from(i) / f64::from(n) + PI / 2.0 + PI / FINGERS;
            let (s, k) = (dmath::sin(a), dmath::cos(a));
            // the fingers: round tops, pointed gaps
            let q = 0.5 + 0.5 * dmath::cos(FINGERS * (a - PI / 2.0 - PI / FINGERS));
            let edge = tall * (0.55 + 0.75 * q * q);
            let foot = (c.0 + wide * 0.86 * k, c.1 + deep * 0.86 * s);
            // it leans outward
            let lean = 1.0 + 0.2 * up * (0.5 + 0.5 * q);
            let top = (c.0 + wide * lean * k, c.1 + deep * lean * s - edge);
            (s, foot, top)
        };
        for i in 0..n {
            let ((s0, f0, t0), (s1, f1, t1)) = (at(i), at(i + 1));
            let far = s0 + s1 < 0.0;
            let sh: &mut Sheet = if far { back } else { front };
            // of the far half we see the inside
            sh.poly(&[f0, t0, t1, f1], if far { COBALT[2] } else { COBALT[1] });
            let part = |k: f64| {
                (
                    (lerp(f0.0, t0.0, k), lerp(f0.1, t0.1, k)),
                    (lerp(f1.0, t1.0, k), lerp(f1.1, t1.1, k)),
                )
            };
            let (a, b) = part(0.66);
            sh.poly(&[a, t0, t1, b], if far { COBALT[1] } else { COBALT[0] });
            sh.seg(t0, t1, 2.0, if far { LIGHT } else { WHITE });
        }
        // the beads at the fingers' ends come off and fly on
        for j in 0..FINGERS as i32 {
            let (s, _, top) = at((f64::from(j) * f64::from(n) / FINGERS).round() as i32);
            let a = TAU * f64::from(j) / FINGERS + PI / 2.0 + PI / FINGERS;
            let on = (f - 2.0).max(0.0);
            let q = (
                top.0 + 2.6 * on * dmath::cos(a),
                top.1 - 4.0 - 4.6 * on + 0.62 * on * on + 1.4 * on * s,
            );
            let r = if f < 6.0 { 4.0 } else { 3.0 };
            let sh: &mut Sheet = if s < 0.0 { back } else { front };
            sh.disc(q, r, COBALT[1]);
            sh.dot((q.0 - 1.0, q.1 - 1.0), 2, WHITE);
        }
    }
    // the spray
    for i in 0..16 {
        let a = TAU * i as f64 / 16.0 + rnd(i, 71);
        let v = 110.0 + 100.0 * rnd(i, 72);
        let x = c.0 + dmath::cos(a) * v * age;
        let y = c.1 + 0.6 * dmath::sin(a) * v * age - (230.0 + 110.0 * rnd(i, 73)) * age + 520.0 * age * age;
        if age < 0.46 && y < c.1 + 26.0 {
            let sh: &mut Sheet = if dmath::sin(a) < 0.0 { back } else { front };
            sh.dot(
                (x, y),
                if age < 0.25 { 4 } else { 3 },
                if i % 3 == 0 {
                    WHITE
                } else {
                    COBALT[usize::from(i % 3 == 1)]
                },
            );
        }
    }
}

/// The drop's place on its way down, and how wide it is: from under the towel, where it swells, onto the enemy.
fn falling(s: &Scene, c: &Cloud) -> Option<(P2, f64)> {
    let (t0, _, secs) = c.wring?;
    let left = t0 + secs - s.t;
    let falls = 5.0 * F;
    if !(0.0..falls + 4.0 * F).contains(&left) || s.t >= c.end {
        return None;
    }
    let q = over(c, s.t);
    let foe = see(s.cam, to_world(q[0], q[1], 0.9)).0;
    let at = place(s, c, into(c, s.t));
    let u = (1.0 - left / falls).max(0.0);
    let grow = (1.0 - (left - falls).max(0.0) / (4.0 * F)).clamp(0.0, 1.0);
    Some((
        (foe.0, lerp(at.1 + 46.0, foe.1 - 6.0, u * u)),
        50.0 * lerp(0.3, 1.0, grow),
    ))
}

/// What is in the air.
pub(super) fn layers(s: &Scene, c: &Cloud, out: &mut Vec<Layer>) {
    let v = into(c, s.t);
    if v < 0.0 || s.t > c.end + 0.2 {
        return;
    }
    let front = s.front();
    // the cloud and its rain lie over the enemy, but behind its own ball where that stands further back; a cloud just
    // blown out of the lips is in front of them both
    let sky = if s.own_z() > s.foe_z() && v > RAIN {
        s.own_z() + 0.012
    } else {
        front - 0.1
    };
    // the breath in: the air it takes
    if (IN..LEAVE).contains(&v) {
        let b = s.mine();
        let mut sh = Sheet::new();
        for i in 0..10 {
            let a = TAU * i as f64 / 10.0 + 0.4 * rnd(i, 61);
            let u = ((v - IN) / (LEAVE - IN) * 1.4 + rnd(i, 62)).fract();
            let (r0, r1) = (lerp(66.0, 38.0, u), lerp(80.0, 44.0, u));
            let at = |r: f64| (b.s.0 + r * dmath::cos(a), b.s.1 + r * 0.86 * dmath::sin(a));
            sh.seg(at(r0), at(r1), 2.0, LIGHT);
        }
        out.push(Layer::new(front, sh));
    }
    let done = c.splash.is_some_and(|q| s.t >= q.0);
    let at = place(s, c, v);
    if v > LEAVE && !done && s.t < c.end {
        let dark = ((v - RAIN + 0.1) / 4.0).clamp(0.0, 1.0);
        // the rain under it, only there
        if (RAIN - 0.1..WRING).contains(&v) {
            out.push(Layer::new(sky + 0.004, shower(s, c, at)));
        }
        let mut sh = Sheet::new();
        if v >= WRING && got(c, WRING) {
            let u = ((v - WRING) / (SPLASH - WRING)).clamp(0.0, 1.0);
            towel(&mut sh, at, u, s.t);
            for i in 0..5 {
                let w = (s.t * 5.0 + rnd(i, 65)).fract();
                sh.dot((at.0 + 12.0 * (rnd(i, 66) - 0.5), at.1 + 30.0 + 22.0 * w), 3, COBALT[0]);
            }
        } else if v < RAIN {
            // three puffs from the lips; each makes the cloud bigger
            let n = ((v - LEAVE) / PUFF).floor();
            let u = ((v - LEAVE) / PUFF).fract();
            if n >= 1.0 {
                let big = [0.5, 0.8, 1.0][(n as usize - 1).min(2)] * (1.0 + 0.24 * arch(u / 0.7));
                puffs(&mut sh, at, 0.0, big, s.t);
            }
            let b = s.mine();
            let lips = (b.s.0, b.s.1 - 0.35 * b.rp);
            let u = ease_out(u);
            let q = (lerp(lips.0, at.0, u), lerp(lips.1, at.1, u));
            puffs(&mut sh, q, 0.0, lerp(0.24, 0.46, u), s.t + n);
        } else {
            // it gives a start each time it wets somebody
            puffs(&mut sh, (at.0, at.1 + 2.0 * kicks(c, s.t)), dark, 1.0, s.t);
        }
        // (on a dark floor a dark cloud needs a light edge)
        sh.outline(
            1,
            if s.p.dark_floor() > 0.0 {
                [120.0, 150.0, 214.0]
            } else {
                INK
            },
        );
        out.push(Layer::new(sky, sh));
    }
    // saved
    if c.saved.is_some() && (SAVED + 0.12..HOME).contains(&v) && s.t < c.end {
        let foe = s.theirs();
        let u = (v - SAVED - 0.12) / (HOME - SAVED - 0.12);
        let mut sh = Sheet::new();
        heart(
            &mut sh,
            (foe.s.0 - 48.0, foe.s.1 - 22.0 - 14.0 * u),
            if u < 0.12 { 3 } else { 2 },
        );
        sh.outline(1, INK);
        out.push(Layer::new(front - 0.13, sh));
    }
    if let Some((t1, q, _)) = c.splash {
        let age = s.t - t1;
        if (0.0..0.5).contains(&age) {
            let p = see(s.cam, to_world(q[0], q[1], 0.05)).0;
            let mut far = Sheet::new();
            crown(&mut far, &mut Sheet::new(), p, age);
            far.outline(1, INK);
            out.push(Layer::new(s.foe_z() + 0.02, far));
        }
        // what is left of the cloud: a white puff that goes its way
        if (0.0..0.55).contains(&age) {
            let q = over(c, t1);
            let p = see(s.cam, to_world(q[0], q[1], 0.6)).0;
            let mut sh = Sheet::new();
            let u = age / 0.55;
            puffs(
                &mut sh,
                (p.0 + 26.0 + 60.0 * u, (p.1 - 74.0 - 30.0 * u).max(24.0)),
                0.0,
                0.55 * (1.0 - 0.55 * u),
                s.t,
            );
            sh.outline(1, INK);
            out.push(Layer::new(front - 0.1, sh));
        }
    }
}

/// The rain under the cloud, `at` on the picture: it falls on the enemy, or on the umbrella that came to help.
fn shower(s: &Scene, c: &Cloud, at: P2) -> Sheet {
    let mut sh = Sheet::new();
    let foe = s.theirs();
    let cover = lent(c, s.t).filter(|&u| u > 0.9);
    let floor = match cover {
        Some(_) => at.1 + 34.0,
        None => foe.s.1 + 20.0,
    };
    for i in 0..18 {
        let life = 0.24;
        let x = s.t / life + rnd(i, 63);
        let (n, u) = (x.floor() as usize, x.fract());
        let dx = 60.0 * (rnd(i * 131 + n, 64) - 0.5);
        let y = lerp(at.1 + 12.0, floor, u);
        if y < floor - 5.0 {
            sh.seg(
                (at.0 + dx, y),
                (at.0 + dx, y + 8.0),
                2.0,
                if i % 3 == 0 { WHITE } else { LIGHT },
            );
        }
        // where it hits: the ball's top, or the cloth
        if u > 0.86 {
            let lift = match cover {
                Some(_) => 0.0,
                None => -(foe.rp + 6.0) * (1.0 - (dx / 34.0) * (dx / 34.0)).max(0.0).sqrt() - 18.0,
            };
            sh.dot((at.0 + dx - 3.0, floor + lift - 2.0), 2, WHITE);
            sh.dot((at.0 + dx + 4.0, floor + lift - 4.0), 2, WHITE);
        }
    }
    sh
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

/// Over everything: the rain on the lent umbrella, the drop, the crown's near side, the word where it lands.
pub(super) fn marks(s: &Scene, c: &Cloud, sh: &mut Sheet) {
    let v = into(c, s.t);
    if (HOME + 0.08..SPLASH).contains(&v) && s.t < c.end && c.saved.is_some() {
        // and there it goes again
        let foe = s.theirs();
        let hop = if v < HOME + 0.2 { 4.0 } else { 0.0 };
        sh.say("!", (foe.s.0 - 40.0, foe.s.1 - 12.0 - hop), 3, WHITE);
    }
    if let Some((at, w)) = falling(s, c) {
        let mut one = Sheet::new();
        drop(&mut one, at, w);
        one.outline(2, INK);
        sh.put(&one);
    }
    let Some((t1, q, hit)) = c.splash else { return };
    let age = s.t - t1;
    if (0.0..0.5).contains(&age) {
        let p = see(s.cam, to_world(q[0], q[1], 0.05)).0;
        let mut near = Sheet::new();
        crown(&mut Sheet::new(), &mut near, p, age);
        near.outline(1, INK);
        sh.put(&near);
    }
    if hit && (0.05..0.7).contains(&age) {
        let b = s.theirs();
        let hop = if age < 0.12 { 3.0 } else { 0.0 };
        // under the enemy, or over it where the flute stands there
        let me = s.mine().s;
        let taken = me.1 > b.s.1 + 8.0 && me.1 < b.s.1 + 130.0 && (me.0 - b.s.0).abs() < 100.0;
        let y = if taken { -96.0 } else { b.rp + s.ring() + 20.0 };
        sh.say("SPLOSH!", (b.s.0, b.s.1 + y - hop), 3, LIGHT);
    }
}
