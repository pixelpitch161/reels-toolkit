//! MOTHERSHIP: a shadow over the whole ring, and a saucer as wide as the ring slides in over the far ropes, tips its top
//! toward us, and is a kettledrum, with the enemy on its skin. Two giant mallets throw it across, higher every time, and
//! the last stroke comes down on it: through the skin, only its legs still in the light. Three tugs, and the ship is
//! gone with it. Then something falls out of the sky.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::state::BallState;

use super::craft::{Dint, Drum, mallet, star, tipped};
use super::flight::{CLODS, bits, dent, shade};
use super::kit::{INK, Layer, P2, Sheet, W2, arch, at as place, between, ease, ease_out, lerp, part, rnd, spot};
use super::scene::Scene;
use super::track::{Mother, Track, mother as at};

/// The great drum on the picture: its middle and its radius, once it lies under the enemy. (Its lower edge leaves the
/// health bars free.)
const MIDDLE: P2 = (176.0, 272.0);
const WIDE: f64 = 158.0;
/// How far its skin is tipped toward us then, in degrees: as steep as the ring's own floor.
const TILT: f64 = 60.0;
/// How big the enemy is on it.
const SMALL: f64 = 0.96;
/// The ring's floor on the picture: its middle, and pixels to a unit across and down.
const FLOOR: (P2, P2) = ((176.0, 293.0), (35.5, 30.4));
/// Where the legs stick out.
const HOLE: P2 = at::SPOTS[3];
/// The planks under the canvas.
const WOOD: [V3; 4] = [
    [120.0, 78.0, 46.0],
    [186.0, 132.0, 78.0],
    [222.0, 172.0, 108.0],
    [244.0, 206.0, 146.0],
];

/// Whether the saucer itself is out of the picture.
pub(super) fn out(u: f64) -> bool {
    (at::DOCK..at::RIP + 0.6).contains(&u)
}

/// Whether the enemy is on the ship, or on its way to it, or falls from the sky: drawn over the front ropes.
pub(super) fn late(u: f64) -> bool {
    (at::GRAB + 0.1..at::CRASH).contains(&u)
}

/// A place on the skin (radii across and down) as one on the ring's floor.
fn on_floor(q: P2) -> W2 {
    let (x, y) = (
        MIDDLE.0 + q.0 * WIDE,
        MIDDLE.1 + q.1 * WIDE * dmath::sin(TILT * PI / 180.0),
    );
    place((x - FLOOR.0.0) / FLOOR.1.0, (y - FLOOR.0.1) / FLOOR.1.1)
}

/// Where the enemy is on the skin, and how high it flies over it, in units.
fn flies(u: f64) -> (P2, f64) {
    let x = u - at::STROKE;
    if x < 0.0 {
        return (at::SPOTS[0], 0.0);
    }
    let n = (x.floor() as usize).min(2);
    let v = (x - n as f64).clamp(0.0, 1.0);
    let (a, b) = (at::SPOTS[n], at::SPOTS[n + 1]);
    (
        (lerp(a.0, b.0, v), lerp(a.1, b.1, v)),
        at::THROWS[n] * 4.0 * v * (1.0 - v),
    )
}

/// How the balls are drawn in it.
pub(super) fn shape(tr: &Track, own: bool, st: &mut BallState, t: f64) {
    let Some((q, u)) = tr.mother(t) else { return };
    if own {
        if out(u) {
            // (it stays among the drawn, far above: the ship's layers hang on it)
            st.scale = 0.06;
            st.lift = 8.5;
        }
        return;
    }
    if (at::GRAB..at::TIP).contains(&u) {
        let v = ease(part(u, at::GRAB, at::TIP));
        let to = on_floor(at::SPOTS[0]);
        st.p = [lerp(st.p[0], to[0], v), lerp(st.p[1], to[1], v)];
        st.scale *= lerp(1.0, SMALL, v);
        st.air_bias = 1.0;
    } else if (at::TIP..at::THROUGH).contains(&u) {
        let (p, h) = flies(u);
        st.p = on_floor(p);
        st.lift = h;
        st.scale *= SMALL * (1.0 + 0.05 * h);
        st.air_bias = 1.0;
        let x = (u - u.floor()) * q.beat;
        if x < 0.16 {
            // long as it is thrown (flat as it lands on the skin at first)
            let k = 0.24 * dmath::exp(-x * 14.0) * if u < at::STROKE { -1.0 } else { 1.0 };
            (st.sx, st.sy) = (Some(1.0 - k * 0.7), Some(1.0 + k));
        }
    } else if (at::THROUGH..at::CRASH - 0.9).contains(&u) {
        st.vis = false;
    } else if (at::CRASH - 0.9..at::CRASH).contains(&u) {
        // out of the sky, long
        (st.sx, st.sy) = (Some(0.86), Some(1.24));
        st.lift = st.lift.min(9.5);
    } else if u >= at::CRASH {
        let x = (u - at::CRASH) * q.beat;
        if x < 0.35 {
            let k = if x < 0.06 {
                1.0
            } else {
                dmath::cos((x - 0.06) * 18.0) * dmath::exp(-(x - 0.06) * 9.0)
            };
            (st.sx, st.sy) = (Some(1.0 + 0.30 * k), Some(1.0 - 0.40 * k));
        }
    }
}

/// The ship now.
fn ship(q: &Mother, u: f64, t: f64) -> Option<Drum> {
    if !(0.9..at::RIP + 0.75).contains(&u) {
        return None;
    }
    let come = ease_out(part(u, 0.9, 2.1));
    let tip = ease(part(u, 2.25, at::TIP));
    let hover = 4.0 * dmath::sin(t * 2.4) * (1.0 - tip);
    let mut c = (MIDDLE.0, lerp(-170.0, 70.0, come) + (MIDDLE.1 - 70.0) * tip + hover);
    let mut r = lerp(118.0, 142.0, come) + (WIDE - 142.0) * tip;
    let mut deg = lerp(15.0, TILT, tip);
    // it gives as each stroke lands
    for n in 0..4 {
        let x = (u - at::STROKE - f64::from(n)) * q.beat;
        if x >= 0.0 {
            c.1 += 9.0 * dmath::exp(-x * 13.0) * dmath::cos(x * 30.0);
        }
    }
    // it cannot get away: three tugs
    for n in 0..3 {
        let x = (u - at::TUG - f64::from(n) / 3.0) * q.beat;
        if x >= 0.0 {
            let k = arch(x / 0.15);
            c.1 -= (10.0 + 6.0 * f64::from(n)) * k;
            deg -= 4.0 * k;
        }
    }
    let off = part(u, at::RIP, at::RIP + 0.7);
    c.1 -= 520.0 * off * off;
    deg -= 34.0 * off;
    r *= 1.0 - 0.15 * off;
    let mut d = Drum::new(c, r, tipped(deg, 0.05 * dmath::sin(t * 1.7) * (1.0 - tip) + 0.3 * off));
    d.deep = 0.36;
    d.turn = t * 0.25;
    d.flash = Some((u * 4.0).floor().rem_euclid(8.0) as usize);
    for n in 0..4 {
        let x = (u - at::STROKE - f64::from(n)) * q.beat;
        if (0.0..1.2).contains(&x) {
            d.dints.push(Dint {
                at: blow(n as usize),
                deep: 0.15 * dmath::exp(-x * 9.0),
                wave: 0.05 + 1.5 * x,
                high: 0.085 * dmath::exp(-x * 2.6),
            });
        }
    }
    if u >= at::THROUGH {
        d.dints.push(Dint {
            at: HOLE,
            deep: 0.10,
            wave: 9.0,
            high: 0.0,
        });
    }
    Some(d)
}

/// Where a stroke lands, in radii: beside the enemy, nearer the side its mallet comes from, but the last one on it.
fn blow(n: usize) -> P2 {
    let a = at::SPOTS[n];
    if n == 3 {
        a
    } else {
        (a.0 + if n.is_multiple_of(2) { -0.24 } else { 0.24 }, a.1 + 0.16)
    }
}

/// A giant mallet's stick end and head, the left one or the right one.
fn stick(d: &Drum, q: &Mother, u: f64, right: bool) -> (P2, P2, f64) {
    let side = if right { 1.0 } else { -1.0 };
    let tail = (176.0 + side * 226.0, 96.0);
    let up = (176.0 + side * 138.0, 112.0);
    // it comes in as the ship tips
    let away = 1.0 - ease_out(part(u, 2.6, 3.3)) + part(u, at::RIP, at::RIP + 0.4);
    let mut head = (up.0 + side * 130.0 * away, up.1 - 150.0 * away);
    for n in (usize::from(right)..4).step_by(2) {
        let b = at::STROKE + n as f64;
        let x = (u - b) * q.beat;
        if !(-0.34..0.42).contains(&x) {
            continue;
        }
        let hit = d.on(blow(n).0, blow(n).1, if n == 3 { 0.10 } else { 0.16 }).0;
        let back = (up.0 + side * 16.0, up.1 - 44.0);
        head = if x < -0.12 {
            between(up, back, ease(part(x, -0.34, -0.14)))
        } else if x < 0.0 {
            let v = part(x, -0.12, 0.0);
            // over, and down
            let p = between(back, hit, v * v);
            (p.0, p.1 - 30.0 * arch(v))
        } else {
            let v = ease(part(x, 0.07, 0.42));
            let p = between(hit, up, v);
            (p.0, p.1 - 24.0 * arch(v))
        };
    }
    // (nearer the skin it is farther from us)
    let r = 39.0 - 6.0 * part(head.1, 120.0, 300.0);
    (tail, head, r)
}

/// The ship, its mallets, and the legs.
pub(super) fn layers(s: &Scene, out: &mut Vec<Layer>) {
    let Some((q, u)) = s.tr.mother(s.t) else { return };
    let Some(d) = ship(q, u, s.t) else { return };
    let z = s.theirs().z.min(s.mine().z) - 0.2;
    // (far to near: the drum, the enemy, what comes down on it)
    let z_foe = if s.foe.vis { s.theirs().z } else { z };
    let mut sh = Sheet::new();
    if u < at::TIP + 0.05 {
        // still a saucer: its antennae
        for side in [-1.0, 1.0] {
            let v = part(u, 2.25, 2.85);
            let root = d.on(0.42 * side, -0.25, 0.0).0;
            let head = (root.0 + side * (30.0 + 150.0 * v), root.1 - 62.0 - 80.0 * v);
            let mid = (root.0 + side * 6.0, root.1 - 40.0);
            if v < 1.0 {
                mallet(&mut sh, root, mid, head, 9.0, 21.0);
            }
        }
    }
    let mut hull = Sheet::new();
    d.draw(&mut hull);
    hull.outline(2, INK);
    d.lamps(&mut hull, false);
    d.lamps(&mut hull, true);
    hull.put(&sh);
    out.push(Layer::new(z_foe + 0.4, hull));
    // the enemy's shadow on the skin
    if s.foe.vis && u >= at::TIP - 0.15 {
        let (p, h) = flies(u);
        let c = d.on(p.0, p.1 + 0.05, 0.0).0;
        let k = 1.0 / (1.0 + 0.16 * h);
        let mut sh = Sheet::new();
        sh.oval_veil(c, 29.0 * k, 16.0 * k, [40.0, 24.0, 30.0], 0.55);
        out.push(Layer::new(z_foe + 0.3, sh));
    }
    if u >= at::THROUGH {
        let mut sh = Sheet::new();
        legs(s, &d, q, u, &mut sh);
        out.push(Layer::new(z_foe + 0.25, sh));
    }
    for n in 0..4 {
        let x = (u - at::STROKE - f64::from(n)) * q.beat;
        if (0.0..0.09).contains(&x) {
            // (the light of the blow is behind the head that gave it)
            let mut sh = Sheet::new();
            star(
                &mut sh,
                d.on(blow(n as usize).0, blow(n as usize).1, 0.1).0,
                90.0 - 500.0 * x,
                [255.0, 212.0, 154.0],
            );
            sh.outline(1, INK);
            out.push(Layer::new(z_foe - 0.1, sh));
        }
    }
    if u > 2.6 && u < at::RIP + 0.4 {
        for right in [false, true] {
            let (tail, head, r) = stick(&d, q, u, right);
            let mut sh = Sheet::new();
            let mid = between(tail, head, 0.5);
            mallet(&mut sh, tail, (mid.0, mid.1 - 14.0), head, 14.0, r);
            // beside the enemy: before it when it is lower on the picture
            let near = head.1 > s.theirs().s.1 || !s.foe.vis || u >= at::THROUGH - 0.4;
            out.push(Layer::new(z_foe + if near { -0.2 } else { 0.2 }, sh));
        }
    }
}

/// The hole with its torn edge, and the two legs that stick out of it, boots on.
fn legs(s: &Scene, d: &Drum, q: &Mother, u: f64, sh: &mut Sheet) {
    let h = d.on(HOLE.0, HOLE.1, -0.06).0;
    let (rx, ry) = (44.0, 27.0);
    let x = (u - at::THROUGH) * q.beat;
    sh.oval(h, rx + 2.0, ry + 2.0, INK);
    sh.oval(h, rx, ry, [22.0, 12.0, 26.0]);
    let flap = |sh: &mut Sheet, a: f64, back: bool| {
        let e = |a: f64, k: f64, up: f64| (h.0 + rx * k * dmath::cos(a), h.1 + ry * k * dmath::sin(a) - up);
        let tip = e(a, 1.36, if back { 17.0 } else { 6.0 });
        let mut one = Sheet::new();
        let (face, edge): (V3, V3) = if back {
            ([188.0, 164.0, 140.0], [130.0, 106.0, 94.0])
        } else {
            ([252.0, 248.0, 236.0], [206.0, 190.0, 164.0])
        };
        one.poly(&[e(a - 0.27, 1.0, 0.0), e(a + 0.27, 1.0, 0.0), tip], face);
        one.seg(e(a - 0.2, 1.0, 0.0), tip, 2.0, edge);
        one.outline(1, INK);
        sh.put(&one);
    };
    for i in 0..6 {
        flap(sh, PI + 0.28 + f64::from(i) * 0.50, true);
    }
    // the legs: they kick, hang still for a whole beat, and are pulled at
    let kick = if u < at::THROUGH + 1.0 {
        1.0 - part(u, at::THROUGH + 0.75, at::THROUGH + 1.0)
    } else {
        0.0
    };
    let mut pull = 0.0;
    for n in 0..3 {
        let x = (u - at::TUG - f64::from(n) / 3.0) * q.beat;
        if x >= 0.0 {
            pull += arch(x / 0.16) * (0.8 + 0.2 * f64::from(n));
        }
    }
    let pop = if x < 0.12 { 0.3 + 0.7 * ease_out(x / 0.12) } else { 1.0 };
    let col = s.p.col[1 - s.k];
    let (skin, dark) = (col, col.map(|c| c * 0.62));
    let mut both = Sheet::new();
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let a = s.t * 21.0 + PI * i as f64;
        let swing = kick * dmath::sin(a);
        // (still: one leg stands straight up, the other has bent over)
        let bend = if i == 1 { 1.0 - kick } else { 0.0 };
        let root = (h.0 + side * 13.0, h.1 + 5.0);
        let knee = (
            root.0 + side * (7.0 + 5.0 * bend) + swing * 7.0,
            root.1 - (34.0 - 12.0 * pull) * pop,
        );
        let foot = (
            knee.0 + side * (4.0 + 17.0 * bend) - swing * 19.0,
            knee.1 - (31.0 - 22.0 * bend - 8.0 * pull) * pop + swing.abs() * 7.0,
        );
        both.path(&[root, knee, foot], false, 13.0, dark);
        both.path(
            &[(root.0 - 1.5, root.1), (knee.0 - 1.5, knee.1), (foot.0 - 1.5, foot.1)],
            false,
            9.0,
            skin,
        );
        // the boot points on
        let (dx, dy) = (foot.0 - knee.0, foot.1 - knee.1);
        let n = dmath::hypot(dx, dy).max(1.0);
        let (dx, dy) = (dx / n, dy / n);
        let e = |f: f64, w: f64| (foot.0 + dx * f - dy * w * side, foot.1 + dy * f + dx * w * side);
        both.poly(
            &[e(-3.0, -9.0), e(-3.0, 9.0), e(3.0, 9.0), e(3.0, -9.0)],
            [250.0, 226.0, 120.0],
        );
        both.poly(
            &[e(3.0, -8.0), e(3.0, 8.0), e(9.0, 21.0), e(17.0, 20.0), e(17.0, -8.0)],
            [204.0, 56.0, 58.0],
        );
        both.poly(
            &[e(17.0, -9.0), e(17.0, 22.0), e(21.0, 22.0), e(21.0, -9.0)],
            [70.0, 26.0, 40.0],
        );
    }
    both.outline(2, INK);
    // (nothing of them shows below the hole's near edge)
    let mut cut = Sheet::new();
    both.set_ones(|x, y, col| {
        let (ex, ey) = ((x as f64 - h.0) / rx, (y as f64 - h.1) / ry);
        if ey <= 0.0 || ex * ex + ey * ey < 1.0 {
            cut.set(x, y, col);
        }
    });
    sh.put(&cut);
    for i in 0..6 {
        flap(sh, 0.30 + f64::from(i) * 0.50, false);
    }
}

/// What it does to the floor: its shadow, the small one of what falls, and the crater.
pub(super) fn floor(s: &Scene, arr: &mut Img<f32>) {
    for q in &s.tr.mothers {
        let u = (s.t - q.t) / q.beat;
        if u < 0.0 {
            continue;
        }
        let whole = q.broke.is_none_or(|b| s.t < b);
        let mut sh = Sheet::new();
        if whole && u < at::RIP + 0.8 {
            let k = ease(part(u, 0.0, 1.9)) * (1.0 - part(u, at::RIP, at::RIP + 0.8));
            let c = (FLOOR.0.0, lerp(150.0, FLOOR.0.1, ease(part(u, 0.0, 1.9))));
            let (col, a) = super::flight::gloom(s, 0.55 * k);
            sh.oval_veil(c, 172.0 * k, 146.0 * k, col, a);
        }
        if let (true, Some(w)) = (whole && (at::SHADOW..at::CRASH).contains(&u), q.crash) {
            shade(&mut sh, s, w.1, 0.35 + 1.25 * part(u, at::SHADOW, at::CRASH), 0.0);
        }
        sh.lay(arr, |_, _| true);
        if let Some((t, w)) = q.crash.filter(|(t, _)| *t <= s.t && s.t - t < 8.0 * q.beat) {
            let x = s.t - t;
            let live = 8.0 * q.beat;
            let grow = 0.6 + 0.4 * ease_out(x / 0.07);
            let solid = 1.0 - part(x, live - 0.6, live);
            dent(arr, s, w, 1.95 * grow, solid, 77);
            planks(s, w, grow, solid, arr);
        }
    }
}

/// Broken boards round the crater's rim.
fn planks(s: &Scene, w: W2, grow: f64, solid: f64, arr: &mut Img<f32>) {
    let mut sh = Sheet::new();
    let (c, ppu, _) = spot(s.cam, w, 0.0);
    for i in 0..11 {
        let a = TAU * (i as f64 + 0.6 * rnd(i, 31)) / 11.0;
        let (ca, sa) = (dmath::cos(a), dmath::sin(a) * 0.80);
        let r = 1.95 * ppu * grow;
        let len = (0.34 + 0.32 * rnd(i, 32)) * r;
        let (o, e) = (
            (c.0 + ca * r * 1.05, c.1 + sa * r * 1.05),
            (c.0 + ca * (r - len), c.1 + sa * (r - len) - 7.0 - 9.0 * rnd(i, 33)),
        );
        let n = (-sa, ca);
        let half = 5.0 + 3.0 * rnd(i, 34);
        let q = |p: P2, k: f64| (p.0 + n.0 * half * k, p.1 + n.1 * half * k);
        let mid = between(e, o, -0.24);
        let mut one = Sheet::new();
        one.poly(
            &[
                q(o, -1.0),
                q(o, 1.0),
                q(e, 1.0),
                q(mid, 0.4),
                q(between(e, o, 0.1), 0.1),
                q(mid, -0.6),
                q(e, -1.0),
            ],
            WOOD[1 + i % 2],
        );
        one.seg(q(o, -0.5), q(e, -0.5), 1.0, WOOD[3]);
        one.seg(q(o, 0.5), q(e, 0.4), 1.0, WOOD[0]);
        one.outline(1, INK);
        sh.put(&one);
    }
    sh.lay(arr, |x, y| super::kit::dither(x, y, solid));
}

/// Stars, puffs and splinters.
pub(super) fn marks(s: &Scene, sh: &mut Sheet) {
    let Some(q) = s.tr.mothers.iter().rev().find(|q| q.t <= s.t) else {
        return;
    };
    let u = (s.t - q.t) / q.beat;
    let mut top = Sheet::new();
    if q.broke.is_none_or(|b| s.t < b)
        && let Some(d) = ship(q, u, s.t)
    {
        for n in 0..4 {
            let x = (u - at::STROKE - n as f64) * q.beat;
            if !(0.0..0.30).contains(&x) {
                continue;
            }
            let c = d.on(blow(n).0, blow(n).1, 0.0).0;
            // dust off the skin, all round the head
            for i in 0..12 {
                let a = TAU * (i as f64 + rnd(i, 50 + n as u64)) / 12.0;
                let r = 40.0 + 150.0 * ease_out(x / 0.30) * (0.5 + 0.5 * rnd(i, 60));
                let p = (
                    c.0 + r * dmath::cos(a),
                    c.1 + 0.8 * r * dmath::sin(a) - 26.0 * arch(x / 0.30),
                );
                let w = 5.0 * (1.0 - x / 0.30) + 1.0;
                top.oval(p, w, w * 0.8, [255.0, 253.0, 244.0]);
            }
        }
        let x = (u - at::THROUGH) * q.beat;
        if (0.0..0.7).contains(&x) {
            // bits of skin
            for i in 0..16 {
                let c = d.on(HOLE.0, HOLE.1, 0.0).0;
                let a = TAU * rnd(i, 81);
                let v = 60.0 + 130.0 * rnd(i, 82);
                let p = (
                    c.0 + v * x * dmath::cos(a),
                    c.1 - (190.0 + 90.0 * rnd(i, 83)) * x + 430.0 * x * x + 24.0 * dmath::sin(a),
                );
                let w = 3.0 + 3.0 * rnd(i, 84);
                let t = a + x * 14.0;
                let pts: Vec<P2> = (0..3)
                    .map(|j| {
                        (
                            p.0 + w * dmath::cos(t + 2.1 * f64::from(j)),
                            p.1 + w * dmath::sin(t + 2.1 * f64::from(j)),
                        )
                    })
                    .collect();
                top.poly(&pts, [252.0, 246.0, 230.0]);
            }
        }
    }
    if let Some((t, w)) = q.crash {
        let x = s.t - t;
        bits(&mut top, s, w, x, 40, 1.3, 7.0, &CLODS, 1500);
        bits(&mut top, s, w, x, 18, 1.1, 5.6, &WOOD, 1560);
        if (0.0..0.09).contains(&x) {
            let (c, ppu, _) = spot(s.cam, w, 0.3);
            star(&mut top, c, ppu * (2.4 - 14.0 * x), [255.0, 236.0, 190.0]);
        }
    }
    if !top.empty() {
        top.outline(1, INK);
        sh.put(&top);
    }
}
