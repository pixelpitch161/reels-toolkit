//! FACEPALM drawn: the tree, bent notch by notch, its crown a hand; the hand's shadow; the smack, the print it leaves on the
//! canvas, a leaf on the enemy, and two coconuts.

use bf_core::dmath::{self, PI, TAU};
use bf_core::surfing::Wave;
use bf_picture::camera::V3;

use super::ink::{Fit, INK, Mask, P2, Pen, lerp, lerp_p, pop, puff, px, rnd, spring, sprite, ss, star};
use super::rider::{self, Stance};
use super::scene::Scene;
use super::story::Palm;

const LEAF: V3 = [70.0, 186.0, 96.0];
const LEAF_D: V3 = [36.0, 134.0, 76.0];
const RIB: V3 = [24.0, 92.0, 56.0];
const BARK: V3 = [170.0, 112.0, 62.0];
const BARK_D: V3 = [112.0, 68.0, 38.0];
/// The trunk's length (pixels).
const TALL: f64 = 138.0;
/// The fingers of the hand: angle from its axis (degrees), sideways at the root, length (pixels); the same leaves as they
/// hang on a tree that stands.
const HAND: [(f64, f64, f64); 5] = [
    (-26.0, -17.0, 44.0),
    (-9.0, -6.0, 54.0),
    (7.0, 6.0, 52.0),
    (22.0, 17.0, 43.0),
    (74.0, 15.0, 36.0),
];
const CROWN: [(f64, f64); 7] = [
    (-150.0, 46.0),
    (-112.0, 50.0),
    (-62.0, 48.0),
    (-20.0, 44.0),
    (24.0, 46.0),
    (70.0, 50.0),
    (112.0, 46.0),
];

/// Its beats: the smack at `Palm::lock`'s time, up again a beat after, both coconuts leave with that.
fn since(d: &Palm, t: f64) -> f64 {
    (t - d.t0) / d.beat
}

/// When it comes down.
pub(super) fn smack_at(d: &Palm) -> f64 {
    d.lock.map_or(d.t0 + 4.0 * d.beat, |l| l.2)
}

/// Whether anything of it is still in the picture.
fn seen<'a>(s: &Scene<'a>) -> Option<&'a Palm> {
    s.st.palm(s.t).filter(|d| s.t < d.t0 + 9.2 * d.beat || s.t < d.end)
}

/// How far the tree is bent, from 1 (down on the Ukulele's side) over 0 (upright) to -1 (flat on the hand's place); how much
/// of it is out of the floor.
fn bend(d: &Palm, t: f64) -> (f64, f64) {
    let up = pop(((t - d.t0) / (0.55 * d.beat)).clamp(0.0, 1.0));
    let smack = smack_at(d);
    if t < smack - 0.055 {
        // a jerk for every notch, and it shakes there
        const TO: [f64; 5] = [0.1, 0.36, 0.62, 0.84, 1.0];
        let mut b = TO[0] * ss(0.55, 0.9, since(d, t));
        for (i, n) in d.notches.iter().enumerate().take(4) {
            let u = ss(n - 0.09, n + 0.02, t);
            b = lerp(b, TO[i + 1], u);
            b -= 0.05 * spring(t - n, 9.0, 11.0) * f64::from(t > *n);
        }
        // (one last breath, a little further)
        let hold = ss(smack - 0.5 * d.beat, smack - 0.12, t);
        return (b + 0.05 * hold, up);
    }
    let flat = smack + d.beat;
    if t < flat {
        let u = ((t - smack + 0.055) / 0.055).clamp(0.0, 1.0);
        return (lerp(1.05, -1.0, u * u), 1.0);
    }
    // up again, and it cannot stop
    let age = t - flat;
    let rise = ss(0.0, 0.12, age);
    let gone = ss(9.0 * d.beat + d.t0 - 0.35, 9.0 * d.beat + d.t0, t);
    (-1.0 + rise - 0.34 * spring(age - 0.1, 2.6, 3.2) * rise, 1.0 - gone)
}

/// The tree at `t`: its trunk's points from the foot to the crown, and which way the crown points (radians).
fn trunk(s: &Scene<'_>, d: &Palm) -> (Vec<P2>, f64) {
    let (b, up) = bend(d, s.t);
    let foot = s.px(d.root, 0.0);
    let aim = d.smack.map_or(s.st.pose(s.t).spot, |x| x.1);
    let hand = s.px(aim, 0.0);
    // the way it is pulled: to the Ukulele
    let me = s.me_px();
    let (dx, dy) = (hand.0 - foot.0, hand.1 - foot.1);
    let l = dmath::hypot(dx, dy).max(1.0);
    let crown = if b >= 0.0 {
        let a = b * 1.62;
        let far = TALL * up;
        let side = if me.0 < foot.0 { -1.0 } else { 1.0 };
        let back = (me.0 - foot.0).abs().max(40.0).min(96.0) / 96.0;
        (
            foot.0 + side * far * dmath::sin(a) * (0.72 + 0.28 * back),
            foot.1 - far * (0.16 + 0.84 * dmath::cos(a)) + 0.3 * (me.1 - foot.1) * b,
        )
    } else {
        // over to the hand: its middle on the aim
        let u = -b;
        let near = (l - 26.0).max(20.0);
        let on = (foot.0 + dx / l * near, foot.1 + dy / l * near - 6.0);
        let mid = (foot.0 + 0.5 * (on.0 - foot.0), foot.1 - TALL * (1.0 - 0.35 * u));
        let a = lerp_p((foot.0, foot.1 - TALL * up), mid, u);
        lerp_p(a, on, u)
    };
    // a trunk that leaves the floor straight up
    let stiff = (foot.0, foot.1 - TALL * up * (0.62 + 0.1 * b.abs()));
    let knee = lerp_p(stiff, crown, 0.34 * b.abs());
    let pts: Vec<P2> = (0..=14)
        .map(|i| {
            let u = f64::from(i) / 14.0;
            let (p, q) = (lerp_p(foot, stiff, u), lerp_p(knee, crown, u));
            let r = lerp_p(lerp_p(foot, stiff, u), lerp_p(stiff, crown, u), u);
            let m = lerp_p(lerp_p(p, q, u), r, 0.5);
            if i == 14 { crown } else { m }
        })
        .collect();
    let (a, z) = (pts[11], pts[14]);
    let axis = if b < -0.7 {
        dmath::atan2(dy, dx)
    } else {
        dmath::atan2(z.1 - a.1, z.0 - a.0)
    };
    (pts, axis)
}

/// One leaf from `c` along `th`, `len` pixels, its tip hanging by `droop`.
fn leaf(pen: &mut Pen<'_>, c: P2, th: f64, len: f64, k: f64, droop: f64) {
    const RIBS: [P2; 12] = [
        (0.0, -2.0),
        (6.0, -6.0),
        (8.0, -4.0),
        (14.0, -8.0),
        (16.0, -6.0),
        (23.0, -9.0),
        (25.0, -6.0),
        (32.0, -8.0),
        (34.0, -5.0),
        (41.0, -5.0),
        (42.0, -3.0),
        (48.0, 0.0),
    ];
    const LOW: [P2; 11] = [
        (43.0, 3.0),
        (41.0, 6.0),
        (35.0, 5.0),
        (33.0, 8.0),
        (26.0, 6.0),
        (24.0, 9.0),
        (17.0, 6.0),
        (15.0, 8.0),
        (9.0, 4.0),
        (6.0, 6.0),
        (0.0, 2.0),
    ];
    let f = Fit::at(c).turned(th);
    let kx = len / 48.0;
    let hang = |p: P2| {
        let q = f.p((p.0 * kx, p.1 * k));
        let u = p.0 / 48.0;
        (q.0, q.1 + droop * u * u)
    };
    let top: Vec<P2> = RIBS.iter().map(|&p| hang(p)).collect();
    let low: Vec<P2> = LOW.iter().map(|&p| hang(p)).collect();
    let rib: Vec<P2> = (0..=6).map(|i| hang((8.0 * f64::from(i), 0.0))).collect();
    let mut all = top.clone();
    all.extend(low.iter().copied());
    let m = Mask::poly(&all);
    pen.obj(&m, LEAF, None, (0, 0), 1);
    let mut half: Vec<P2> = rib.clone();
    half.extend(low);
    pen.put(&Mask::poly(&half).and(&m), LEAF_D);
    pen.put(&Mask::line(&rib, 1.8), RIB);
}

/// The crown at `c`, pointing along `axis`; `hand`: how much of a hand it is (0..1).
fn crown(pen: &mut Pen<'_>, c: P2, axis: f64, hand: f64, k: f64, t: f64) {
    if hand < 0.5 {
        // as leaves hang on a tree
        for (i, (a, len)) in CROWN.iter().enumerate() {
            let sway = 3.0 * dmath::sin(3.0 * t + i as f64);
            let th = axis + (a + sway).to_radians() * (1.0 - 0.35 * hand);
            let droop = 17.0 * (1.0 - hand);
            leaf(pen, c, th, len * k, k, droop);
        }
    } else {
        let side = (axis + PI / 2.0, 1.0);
        for (a, off, len) in HAND {
            let root = (
                c.0 + dmath::cos(side.0) * off * 0.9 * k,
                c.1 + dmath::sin(side.0) * off * 0.9 * k,
            );
            leaf(pen, root, axis + a.to_radians(), len * k * 1.12, 1.25 * k, 3.0);
        }
    }
    pen.obj(&Mask::ell(c, 7.0 * k, 6.0 * k, 0.0), BARK, Some(BARK_D), (-1, -1), 1);
}

/// The plain hand, as its shadow and the print it leaves: its palm at `c`, its fingers along `axis`.
fn hand(c: P2, axis: f64, k: f64) -> Mask {
    let f = Fit::at(c).turned(axis).scaled(k);
    let squash = |m: Mask| m;
    let mut m = squash(f.ell((0.0, 0.0), 22.0, 19.0, 0.0));
    for (a, off, len) in HAND {
        let (co, si) = (dmath::cos(a.to_radians()), dmath::sin(a.to_radians()));
        let r = (if a > 60.0 { 2.0 } else { 12.0 }, off);
        let tip = (r.0 + co * len * 0.95, r.1 + si * len * 0.95);
        m = m.or(&f.line(&[r, tip], 11.5));
    }
    m
}

/// On the floor: the shadow that follows the enemy, the print, the hole the tree came out of.
pub(super) fn floor(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let print = s.st.palm(s.t);
    if let Some((d, (ts, at, _))) = print.and_then(|d| d.smack.filter(|x| s.t >= x.0).map(|x| (d, x))) {
        // two bars long, then it is trodden away
        let left = 1.0 - ss(ts + 7.0 * d.beat, ts + 9.0 * d.beat, s.t);
        if left > 0.0 {
            let (c, r) = (s.px(at, 0.0), s.px(d.root, 0.0));
            let axis = dmath::atan2(c.1 - r.1, c.0 - r.0);
            let m = hand(c, axis, 1.12);
            pen.glaze(&m, INK, 0.36 * left);
            pen.glaze(&m.rim(-1, -2), LEAF, 0.4 * left);
        }
    }
    let Some(d) = seen(s) else { return };
    let foot = s.px(d.root, 0.0);
    let (_, up) = bend(d, s.t);
    if up > 0.02 {
        pen.shadow(foot, 17.0 * up, 8.0 * up, 0.4);
        // the canvas it broke through
        for i in 0..7u64 {
            let g = TAU * i as f64 / 7.0;
            let a = (foot.0 + 9.0 * dmath::cos(g), foot.1 + 4.5 * dmath::sin(g));
            let b = (
                foot.0 + 19.0 * dmath::cos(g + 0.2),
                foot.1 + 9.0 * dmath::sin(g + 0.2) - 4.0,
            );
            let e = (foot.0 + 9.0 * dmath::cos(g + 0.6), foot.1 + 4.5 * dmath::sin(g + 0.6));
            pen.obj(
                &Mask::poly(&[a, b, e]),
                [226.0, 216.0, 226.0],
                Some([164.0, 150.0, 172.0]),
                (0, -1),
                1,
            );
        }
    }
    let smack = smack_at(d);
    let b = since(d, s.t);
    if b > 0.5 && s.t < smack {
        let at = d.lock.filter(|l| s.t >= l.0).map_or(s.st.pose(s.t).spot, |l| l.1);
        let c = s.px(at, 0.0);
        let axis = dmath::atan2(c.1 - foot.1, c.0 - foot.0);
        let grown = ss(0.5, 3.4, b);
        let locked = d.lock.is_some_and(|l| s.t >= l.0);
        let k = 0.75 + 0.35 * grown;
        let m = hand(c, axis, k);
        pen.glaze(&m, [0.0; 3], 0.26 + 0.24 * grown);
        if locked {
            pen.put(&m.grow(1).minus(&m), [255.0, 210.0, 130.0]);
        }
    }
    // the second coconut's shadow, on whoever is so pleased with itself
    for n in d.nuts.iter().filter(|n| s.t >= n.t && s.t < n.land) {
        let u = ss(n.t, n.land, s.t);
        let at = if n.who == s.k { s.me } else { n.at };
        pen.shadow(s.px(at, 0.0), 6.0 + 11.0 * u, 3.0 + 6.0 * u, 0.25 + 0.3 * u);
    }
}

/// How deep the tree stands.
pub(super) fn deep(s: &Scene<'_>) -> Option<f64> {
    seen(s).map(|d| s.deep(d.root, 0.4))
}

/// The tree. `over`: only what lies over the fighters (its crown when it is down).
pub(super) fn tree(s: &Scene<'_>, pen: &mut Pen<'_>, over: bool) {
    let Some(d) = seen(s) else { return };
    let (b, up) = bend(d, s.t);
    if up < 0.03 {
        return;
    }
    let down = b < -0.45;
    let (pts, axis) = trunk(s, d);
    let c = pts[pts.len() - 1];
    if over != down {
        return;
    }
    if !down {
        // its leash round the crown
        let smack = smack_at(d);
        if since(d, s.t) > 0.45 && s.t < smack - 0.05 {
            let me = s.me_px();
            rider::leash(pen, (me.0, me.1 + 4.0), c, 0.0, 0.0);
        }
    }
    // the trunk: rings, thinner toward the crown
    let n = pts.len();
    let mut skin = Mask::default();
    for (i, ab) in pts.windows(2).enumerate() {
        let w = lerp(15.0, 9.0, i as f64 / n as f64);
        skin = skin.or(&Mask::line(ab, w));
    }
    let foot = s.px(d.root, 0.0);
    if up < 0.98 {
        skin = skin.only(|_, y| (y as f64) < foot.1 + 2.0);
    }
    pen.obj(&skin, BARK, Some(BARK_D), (-3, 0), 1);
    for i in 1..n - 1 {
        let (a, z) = (pts[i - 1], pts[i + 1]);
        let l = dmath::hypot(z.0 - a.0, z.1 - a.1).max(1.0);
        let (nx, ny) = (-(z.1 - a.1) / l, (z.0 - a.0) / l);
        let w = 8.0;
        let ring = Mask::line(
            &[
                (pts[i].0 - nx * w, pts[i].1 - ny * w),
                (pts[i].0 + nx * w, pts[i].1 + ny * w),
            ],
            1.4,
        );
        pen.put(&ring.and(&skin), BARK_D);
    }
    let hand = if b < -0.3 { 1.0 } else { ss(0.15, 0.7, b) };
    let k = if down { 1.28 } else { pop(up.min(1.0)) };
    crown(pen, c, axis, hand, k, s.t);
    // its coconuts, as long as it has them
    let leave = smack_at(d) + d.beat;
    if s.t < leave + 0.1 {
        for (x, y) in [(-6.0, 7.0), (7.0, 8.0)] {
            sprite("coconut").draw(pen, &Fit::at((c.0 + x, c.1 + y)));
        }
    }
}

/// What flies and bursts: the smack's stars and torn leaves, the coconuts.
pub(super) fn over(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(d) = seen(s) else { return };
    if let Some((ts, at, hit)) = d.smack {
        let age = s.t - ts;
        let c = s.px(at, 0.3);
        if (0.0..0.14).contains(&age) {
            let u = age / 0.14;
            star(
                pen,
                c,
                30.0 + 20.0 * u,
                62.0 + 34.0 * u,
                11,
                0.2,
                [255.0, 214.0, 96.0],
                if hit { 0.62 } else { 0.4 },
            );
        }
        if (0.0..0.9).contains(&age) {
            // canvas dust all round the hand, and bits of leaf that take their time
            for i in 0..12u64 {
                let g = TAU * (i as f64 + rnd(i, 3)) / 12.0;
                let u = (age / 0.5).min(1.0);
                let far = 34.0 + 40.0 * u;
                let q = (c.0 + far * dmath::cos(g), c.1 + 0.5 * far * dmath::sin(g) - 8.0 * u);
                puff(pen, q, 9.0 * (1.0 - u) + 1.0, super::ink::DUST, 1.0 - u);
            }
            for i in 0..8u64 {
                let u = age / 0.9;
                let g = TAU * rnd(i, 9);
                let q = (
                    c.0 + 66.0 * dmath::cos(g) * u.sqrt() + 5.0 * dmath::sin(12.0 * u + i as f64),
                    c.1 + 26.0 * dmath::sin(g) * u.sqrt() - 58.0 * 4.0 * u * (1.0 - u) * 0.7,
                );
                let m = Mask::ell(q, 5.0, 2.0, 6.0 * u + i as f64);
                pen.obj(&m, LEAF, Some(LEAF_D), (0, -1), 1);
            }
        }
    }
    let leave = smack_at(d) + d.beat;
    let crown = s.px(d.root, 0.0);
    for (i, n) in d.nuts.iter().enumerate() {
        let top = (crown.0, crown.1 - TALL);
        let who = if n.who == s.k { s.me } else { n.at };
        let head = s.px(who, 1.2);
        // it is thrown up out of the picture as the tree springs, and comes back when nobody thinks of it
        let up = s.t - leave;
        let away = 0.32;
        if up >= 0.0 && up < away {
            let u = up / away;
            let q = (top.0 + (head.0 - top.0) * 0.4 * u + 8.0 * i as f64, top.1 - 330.0 * u);
            sprite("coconut").draw(pen, &Fit::at(q).turned(9.0 * u));
        }
        let down = 0.26;
        let u = (s.t - n.land + down) / down;
        if (0.0..1.0).contains(&u) {
            let q = (head.0, head.1 - 300.0 * (1.0 - u * u).max(0.0) - 6.0);
            sprite("coconut").draw(pen, &Fit::at(q).scaled(1.25).turned(7.0 * u));
        }
        let age = s.t - n.land;
        if (0.0..0.75).contains(&age) {
            if age < 0.1 {
                star(
                    pen,
                    (head.0, head.1 - 8.0),
                    9.0,
                    24.0,
                    7,
                    0.3,
                    [255.0, 214.0, 96.0],
                    0.55,
                );
            }
            let u = age / 0.75;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let q = (
                head.0 + side * 74.0 * u,
                head.1 - 8.0 - 44.0 * 4.0 * u * (1.0 - u) + 62.0 * u,
            );
            sprite("coconut").draw(pen, &Fit::at(q).scaled(1.25).turned(side * 11.0 * u));
        }
    }
}

/// A coconut that has found its way into the sea bobs along on the first wave after the tree.
pub(super) fn afloat(s: &Scene<'_>, pen: &mut Pen<'_>, w: &Wave) {
    // (not where the board is)
    let v = if w.split(w.aim).1 > 0.0 { -1.8 } else { 1.8 };
    let at = w.at(w.crest(s.t) - 0.12, v);
    let high = w.over(s.t, at);
    let (x, y) = s.px(at, 0.0);
    let up = (high / 16.0).min(1.0);
    if up > 0.05 {
        let roll = 0.5 * dmath::sin(7.0 * s.t);
        sprite("coconut").draw(pen, &Fit::at((x, y - high - 3.0)).scaled(1.2 * up).turned(roll));
    }
}

/// How the enemy lies under the hand: how wide, how tall, pixels down.
pub(super) fn flat(s: &Scene<'_>) -> Option<(f64, f64, f64)> {
    let d = seen(s)?;
    let (ts, _, hit) = d.smack?;
    let age = (s.t - ts) / d.beat;
    if !hit || !(0.0..1.9).contains(&age) {
        return None;
    }
    if age < 1.45 {
        let q = 1.0 - dmath::exp(-age * d.beat / 0.02);
        let _ = q;
        return Some((1.34, 0.36, 7.0));
    }
    let u = (age - 1.45) * d.beat;
    let k = spring(u, 3.6, 9.0);
    Some((1.0 + 0.34 * k, 1.0 - 0.6 * k, 7.0 * k.max(0.0)))
}

/// The leaf that stays on the enemy's ball: it keeps it for two bars.
pub(super) fn souvenir(s: &Scene<'_>, pen: &mut Pen<'_>, c: P2, z: f64) {
    let Some(d) = s.st.palm(s.t) else { return };
    let Some((ts, _, true)) = d.smack else { return };
    let from = ts + 1.45 * d.beat;
    let to = ts + 9.0 * d.beat;
    if s.t < from || s.t > to + 0.6 {
        return;
    }
    let fall = ((s.t - to) / 0.6).clamp(0.0, 1.0);
    let sway = 0.12 * dmath::sin(6.0 * s.t) + 0.5 * spring(s.t - from, 3.0, 5.0);
    let q = (c.0 + (4.0 + 30.0 * fall) * z, c.1 - 21.0 * z + 60.0 * fall * fall);
    leaf(
        pen,
        (q.0 - 18.0 * z, q.1 + 3.0 * z),
        -0.25 + sway + 2.0 * fall,
        40.0 * z,
        0.95 * z,
        9.0 * z,
    );
}

/// How the Ukulele stands during it: leaning back on its leash, then very pleased.
pub(super) fn stance(s: &Scene<'_>, t: f64) -> Option<Stance> {
    let d = s.st.palm(t).filter(|d| t < d.end)?;
    let b = since(d, t);
    let (me, foot) = (s.me_px(), px(s.cam(), d.root, 0.0));
    let away = dmath::atan2(me.1 - foot.1, me.0 - foot.0) * 180.0 / PI;
    let smack = smack_at(d);
    let side = if me.0 < foot.0 { -1.0 } else { 1.0 };
    let pull = ss(0.3, 0.9, b) * (1.0 - ss(smack - 0.05, smack + 0.05, t));
    let mut lean = 0.36 * side * pull;
    for n in &d.notches {
        lean += 0.16 * side * dmath::exp(-(t - n).max(0.0) / 0.09) * f64::from(t >= *n);
    }
    let bob = if t > smack {
        1.5 * dmath::sin(TAU * (t - smack) / d.beat)
    } else {
        0.0
    };
    Some(Stance {
        nose: away,
        pitch: 10.0 * pull,
        roll: 8.0 * pull,
        legs: 9.0 - 3.0 * pull + bob,
        lean,
        ..Stance::STAND
    })
}
