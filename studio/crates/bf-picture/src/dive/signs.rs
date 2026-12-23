//! The signs on the balls: what a fighter is under (it burns, it is frozen, its feet are held), and what somebody set up
//! on it. Every sign says one thing at a glance in the smallest picture, and leaves the instrument and the ring that says
//! whose fighter it is in sight. What floats over a head keeps clear of the health bar there.
//!
//! What stands and lies on the floor is in [`super::props`], which also calls these.

use bf_core::dmath;

use super::air::{Dome, P3, Panes};
use super::cue::Kind;
use super::fx::{Fx, MID, Place, Tool, WHITE, behind, bump, eo, lerp, polar, seg, up};
use super::geo::Geo;
use super::lines;
use super::pen::{INK, mix};
use super::props::Shown;
use crate::bold::px::rnd;
use crate::camera::V3;

/// The colours of fire: its tips and its heart.
pub(super) const FIRE: (V3, V3) = ([255.0, 90.0, 20.0], [255.0, 200.0, 58.0]);
/// Frost, and the deeper blue inside ice.
const FROST: V3 = [214.0, 246.0, 255.0];
const ICE: V3 = [104.0, 186.0, 244.0];
/// Dark iron, and the edge of it that catches the light.
const IRON: V3 = [84.0, 88.0, 108.0];

/// How much of the screen the health bar takes over a ball, pixels: what floats there starts above it.
const BAR: f64 = 13.0;

/// The point `d` floor units straight up the screen from the ball's middle, a hair before it.
fn above(s: &Shown, d: f64) -> P3 {
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    (s.foot.0, s.foot.1 - H * d + 1.0, s.h + MID + H * d + 1.0)
}

/// The middle of a sign that floats over the ball's head and its health bar and reaches `half` down from there. It is
/// straight up over the ball: along the screen, one over the back row would be behind the LED wall.
fn head(s: &Shown, half: f64) -> P3 {
    let d = Geo::BALL_R + BAR / s.px + half * s.size;
    (s.foot.0, s.foot.1 + 1.0, s.h + MID + std::f64::consts::SQRT_2 * d)
}

/// A five-pointed star of radius `r`, turned by `turn`.
fn star(r: f64, turn: f64) -> Vec<(f64, f64)> {
    let point = |i: u32| {
        let a = dmath::PI / 2.0 + turn + dmath::TAU * f64::from(i) / 10.0;
        let r = if i.is_multiple_of(2) { r } else { 0.46 * r };
        (r * dmath::cos(a), r * dmath::sin(a))
    };
    (0..10).map(point).collect()
}

/// Draws the sign `what` as it is now ([`Shown`]).
pub(super) fn draw(fx: &mut Fx, what: &Kind, s: &Shown) {
    match what {
        Kind::Burn => burn(fx, s),
        Kind::Poison => poison(fx, s),
        Kind::Ice => ice(fx, s),
        Kind::Stars => stars(fx, s),
        Kind::Clamp => clamp(fx, s),
        Kind::Hobble => hobble(fx, s),
        Kind::Shield => shield(fx, s),
        Kind::Up => arrows(fx, s, 1.0),
        Kind::Down => arrows(fx, s, -1.0),
        Kind::Mute => mute(fx, s),
        Kind::Sweat => sweat(fx, s),
        Kind::Hat => hat(fx, s),
        Kind::Cable { .. } => cable(fx, s),
        Kind::Satellite => satellite(fx, s),
        Kind::Crown => crown(fx, s),
        Kind::Fog => fog(fx, s),
        Kind::Arch => arch(fx, s),
        Kind::Plunger => plunger(fx, s),
        Kind::Chord => chord(fx, s),
        Kind::Coil => coil(fx, s),
        _ => {}
    }
}

/// Flames that lick up round the ball from behind it, and two small ones at its foot.
fn burn(fx: &mut Fx, s: &Shown) {
    let k = s.k.min(1.0);
    for (i, (x, y, w, h)) in [
        (-31.0, -18.0, 28.0, 74.0),
        (-6.0, -24.0, 34.0, 90.0),
        (26.0, -18.0, 30.0, 80.0),
        (-27.0, 27.0, 22.0, 28.0),
        (25.0, 28.0, 24.0, 33.0),
    ]
    .into_iter()
    .enumerate()
    {
        let i = i as u64;
        let h = h * (0.86 + 0.14 * dmath::sin(9.0 * s.b + 2.0 * i as f64)) * k * s.size;
        let at = (s.foot.0 + x * s.size, s.foot.1 + y * s.size, s.h + 3.0);
        lines::fire(fx, at, w * s.size, h, 0.0, FIRE, s.t, s.seed * 7 + i);
    }
    fx.glow(above(s, 10.0), 62.0 * s.size, [255.0, 110.0, 30.0], 0.26 * k);
    fx.pool(s.foot, 62.0 * s.size, [255.0, 110.0, 30.0], 0.5 * k);
    fx.lit(up(s.foot, s.h + 90.0), [255.0, 130.0, 40.0], 0.35 * k, 80.0);
}

/// Bubbles going up round it, and a sick light.
fn poison(fx: &mut Fx, s: &Shown) {
    const N: u64 = 7;
    for i in 0..N {
        let u = (s.b / 2.6 + i as f64 / N as f64 + 0.3 * rnd(s.seed, i)).rem_euclid(1.0);
        // round its front and its sides: behind it none would be seen
        let a = dmath::PI * (lerp(-0.18, 1.18, ((i * 3) % N) as f64 / (N - 1) as f64));
        let q = polar(s.foot, a, 45.0 * s.size);
        let sway = 5.0 * dmath::sin(6.0 * u + i as f64);
        let at = (
            q.0 + sway,
            s.foot.1 + 0.6 * (q.1 - s.foot.1) + 6.0,
            s.h + 8.0 + 104.0 * u,
        );
        // it swells on its way up and bursts
        let r = (4.5 + 4.5 * rnd(s.seed, 20 + i)) * (0.55 + 0.45 * u) * seg(u, 0.0, 0.12) * s.k.min(1.0) * s.size;
        if u > 0.93 {
            fx.glow(at, 12.0, s.col, 0.5 * s.k);
            continue;
        }
        let mut one = Tool::new(Place::facing(at, 0.0));
        one.dot((0.0, 0.0), r, s.col)
            .flat()
            .dot((0.12 * r, -0.12 * r), 0.7 * r, mix(s.col, WHITE, 0.35))
            .flat()
            .dot((-0.3 * r, 0.36 * r), 0.3 * r, WHITE)
            .flat();
        fx.tool(one);
    }
    fx.glow(above(s, 0.0), 62.0 * s.size, s.col, 0.24 * s.k);
    fx.pool(s.foot, 60.0 * s.size, s.col, 0.6 * s.k);
}

/// A clear block of ice round the ball, frozen to the boards. When it is over the block bursts.
fn ice(fx: &mut Fx, s: &Shown) {
    let at = s.foot;
    if s.over >= 0.0 {
        thaws(fx, up(at, s.h), s.over, s.seed + 3);
        return;
    }
    // (it stays whole until it bursts)
    let grown = if s.going { 1.0 } else { eo(s.k.min(1.0)) };
    let (w, d, h) = (47.0 * s.size, 37.0 * s.size, 100.0 * s.size * grown);
    let seed = s.seed + 11;
    // a hand's breadth of rough ice where it is frozen to the boards
    let ragged = |r: f64| -> Vec<(f64, f64)> {
        let point = |i: u64| {
            let out = if i.is_multiple_of(2) { 1.0 } else { 0.80 } + 0.16 * rnd(seed, i);
            let a = i as f64 * dmath::TAU / 18.0;
            (
                at.0 + 1.12 * r * out * dmath::cos(a),
                at.1 + 0.92 * r * out * dmath::sin(a),
            )
        };
        (0..18).map(point).collect()
    };
    if s.h < 4.0 {
        let mut pen = fx.floor();
        pen.poly(&ragged(1.36 * w * grown), [30.0, 62.0, 104.0], 0.6);
        pen.poly(&ragged(1.26 * w * grown), [132.0, 194.0, 230.0], 0.9);
        pen.poly(&ragged(1.06 * w * grown), [190.0, 232.0, 250.0], 0.7);
        fx.light().poly(&ragged(1.2 * w * grown), ICE, 0.16);
    }
    // the block: its front, its top and the corners broken off between them, each a little uneven
    let rough = |i: u64| 5.0 * (rnd(seed, 40 + i) - 0.5);
    let c = 11.0 * s.size;
    let on = |x: f64, y: f64, z: f64| (at.0 + x, at.1 + y, s.h + z.max(0.0));
    let front = [
        on(-w + c, d, 0.0),
        on(w - c, d, 0.0),
        on(w, d - 4.0, 0.12 * h),
        on(w + 0.4 * rough(1), d - 4.0, h - c),
        on(w - c, d, h + rough(2)),
        on(-w + c, d, h + rough(3)),
        on(-w - 0.4 * rough(4), d - 4.0, h - c),
        on(-w, d - 4.0, 0.12 * h),
    ];
    let back = [
        on(-w + 1.4 * c, -d, 1.02 * h + rough(5)),
        on(w - 1.4 * c, -d, 1.02 * h + rough(6)),
        on(w + 1.0, -d + 10.0, h - c),
        on(-w - 1.0, -d + 10.0, h - c),
    ];
    let mut panes: Vec<(Vec<P3>, V3, f64)> = vec![
        (front.to_vec(), mix(ICE, FROST, 0.25), 0.20),
        // it is thicker, and bluer, toward its foot
        (
            vec![
                front[0],
                front[1],
                front[2],
                on(w, d, 0.42 * h),
                on(-w, d, 0.30 * h),
                front[7],
            ],
            ICE,
            0.28,
        ),
        (vec![front[5], front[4], back[1], back[0]], FROST, 0.66),
        (vec![front[4], front[3], back[2], back[1]], WHITE, 0.55),
        (vec![front[5], front[6], back[3], back[0]], mix(ICE, FROST, 0.5), 0.60),
    ];
    // the light that lies slantwise on its face, clear of the instrument
    let slant = |x: f64, wide: f64, z0: f64, z1: f64| {
        vec![
            on(x - 0.30 * h * (1.0 - z0), d + 0.5, z0 * h),
            on(x - 0.30 * h * (1.0 - z0) + wide, d + 0.5, z0 * h),
            on(x - 0.30 * h * (1.0 - z1) + wide, d + 0.5, z1 * h),
            on(x - 0.30 * h * (1.0 - z1), d + 0.5, z1 * h),
        ]
    };
    panes.push((slant(-0.60 * w, 8.0 * s.size, 0.52, 0.93), WHITE, 0.70));
    panes.push((slant(-0.34 * w, 3.5 * s.size, 0.64, 0.93), WHITE, 0.55));
    panes.push((slant(0.88 * w, 6.0 * s.size, 0.10, 0.40), WHITE, 0.42));
    fx.panes(
        on(0.0, d + 2.0, 18.0),
        Panes {
            edge: vec![
                front[0], front[1], front[2], front[3], back[2], back[1], back[0], back[3], front[6], front[7],
            ],
            panes,
            glint: 0.95,
        },
    );
    // splinters of it at its foot
    for i in 0..5u64 {
        let x = lerp(-1.0, 1.0, i as f64 / 4.0) * (w + 6.0);
        let y = d + 6.0 - 10.0 * (x / w).abs() + 4.0 * rnd(seed, 70 + i);
        let tall = (12.0 + 12.0 * rnd(seed, 80 + i)) * grown * s.size;
        let mut one = Tool::new(Place::facing(
            on(x, y, 2.0),
            0.5 * (rnd(seed, 90 + i) - 0.5) + 0.004 * x,
        ));
        one.slab(
            &[(-6.0, 0.0), (-3.0, 0.6 * tall), (1.0, tall), (6.5, 0.0)],
            mix(ICE, FROST, 0.8),
        )
        .slab(&[(1.0, tall), (6.5, 0.0), (1.5, 0.0)], mix(ICE, INK, 0.1))
        .flat();
        fx.tool(one);
    }
    // a glint wanders over it
    let tw = bump(seg((s.b / 4.0 + rnd(seed, 1)).rem_euclid(1.0), 0.0, 0.2));
    let spot = on(lerp(-0.7, 0.75, rnd(seed, (s.b / 4.0) as u64)) * w, d + 3.0, 0.86 * h);
    fx.glow(spot, 15.0, WHITE, 0.8 * tw);
}

/// How long the splinters of a block of ice fly once it bursts, seconds.
pub(super) const THAWS: f64 = 0.75;

/// The block of ice round the ball at `at` bursts, `age` seconds ago: splinters fly off every way and lie a moment.
fn thaws(fx: &mut Fx, at: P3, age: f64, seed: u64) {
    if age >= THAWS {
        return;
    }
    let mid = up((at.0, at.1), at.2 + MID);
    fx.star(behind(mid, 40.0), 92.0, ICE, age, seed);
    for i in 0..13u64 {
        let a = (i as f64 + 0.7 * rnd(seed, i)) * dmath::TAU / 13.0;
        let out = 42.0 + (80.0 + 70.0 * rnd(seed, 20 + i)) * eo(age / THAWS);
        let h = (30.0 + 250.0 * age * (0.6 + 0.6 * rnd(seed, 40 + i)) - 620.0 * age * age).max(2.0);
        let r = (10.0 + 12.0 * rnd(seed, 60 + i)) * (1.0 - seg(age, 0.6 * THAWS, THAWS));
        if r < 2.0 {
            continue;
        }
        let turn = a + 9.0 * age * (rnd(seed, 80 + i) - 0.5);
        let mut one = Tool::new(Place::facing(up(polar((at.0, at.1), a, out), at.2 + h), turn));
        one.slab(
            &[(-r, -0.2 * r), (0.2 * r, -0.55 * r), (r, 0.1 * r), (-0.1 * r, 0.5 * r)],
            ICE,
        )
        .slab(&[(-0.8 * r, -0.1 * r), (r, 0.1 * r), (-0.1 * r, 0.45 * r)], FROST);
        fx.tool(one);
    }
    fx.dust((at.0, at.1), 88.0, seg(age, 0.0, 0.5), seed);
    fx.flash(mid, ICE, 1.6, 110.0, age);
}

/// Stars going round over its head.
fn stars(fx: &mut Fx, s: &Shown) {
    let at = head(s, 14.0);
    let k = s.k.min(1.0) * s.size;
    for i in 0..3u64 {
        let a = dmath::TAU * (s.b / 4.0 + i as f64 / 3.0);
        // (nearer ones bigger: they go round)
        let near = 0.5 + 0.5 * dmath::sin(a);
        let p = (at.0 + 36.0 * k * dmath::cos(a), at.1 + 14.0 * dmath::sin(a), at.2);
        let r = lerp(9.5, 14.5, near) * k;
        let turn = 0.5 * dmath::sin(s.b * dmath::PI + i as f64);
        let mut one = Tool::new(Place::facing(p, 0.0));
        one.slab(&star(1.0 * r, turn), s.col)
            .slab(&star(0.55 * r, turn), mix(s.col, WHITE, 0.8))
            .hot();
        fx.tool(one);
        fx.glow(p, 1.9 * r, s.col, 0.35 * s.k);
    }
}

/// A steel ring shut round its foot, with bolts through it: it can't walk.
fn clamp(fx: &mut Fx, s: &Shown) {
    let u = s.k.min(1.0);
    // it comes down open and shuts
    let r = (43.0 + 16.0 * (1.0 - eo(u))) * s.size;
    let h = s.h + 15.0;
    const N: u32 = 24;
    let ring: Vec<_> = (0..=N)
        .map(|i| {
            let a = dmath::TAU * f64::from(i % N) / f64::from(N);
            (up(polar(s.foot, a, r), h), 7.6 * u * s.size)
        })
        .collect();
    fx.pipe(&ring, mix(s.col, INK, 0.10), 0.0);
    // the lock before it, a plate with two bolts, and a bolt at each side
    let size = u * s.size;
    let at = |a: f64, out: f64| {
        let q = polar(s.foot, a, r + out);
        up(q, h)
    };
    for a in [0.13, 0.87, -0.12, 1.12] {
        let mut bolt = Tool::new(Place::facing(at(a * dmath::PI, 5.0), 0.0));
        bolt.dot((0.0, 0.0), 7.0 * size, IRON)
            .dot((-size, 1.4 * size), 3.4 * size, mix(s.col, WHITE, 0.65))
            .flat();
        fx.tool(bolt);
    }
    let mut lock = Tool::new(Place::facing(at(0.5 * dmath::PI, 6.0), 0.0));
    let q = |x: f64, y: f64| (x * size, y * size);
    lock.slab(
        &[q(-17.0, -10.0), q(17.0, -10.0), q(17.0, 10.0), q(-17.0, 10.0)],
        mix(s.col, WHITE, 0.12),
    )
    .metal()
    .dot(q(-9.5, 0.0), 3.6 * size, IRON)
    .flat()
    .dot(q(9.5, 0.0), 3.6 * size, IRON)
    .flat()
    .slab(
        &[q(-2.2, -5.0), q(2.2, -5.0), q(2.2, 5.0), q(-2.2, 5.0)],
        [40.0, 38.0, 54.0],
    )
    .flat();
    fx.tool(lock);
    fx.floor().disc(s.foot, 56.0 * s.size, [6.0, 5.0, 14.0], 0.35 * u);
}

/// A loose cord round its feet, open at the back, its two ends lying apart: one step at most.
fn hobble(fx: &mut Fx, s: &Shown) {
    let u = s.k.min(1.0);
    let (a0, a1) = (-0.30 * dmath::PI, 1.30 * dmath::PI);
    const N: u32 = 26;
    let point = |i: u32| {
        let v = f64::from(i) / f64::from(N);
        let a = lerp(a0, a1, v);
        // it hangs loose: nearer here, further there, and its ends turn away outward
        let end = (1.0 - seg(v, 0.0, 0.14)).max(seg(v, 0.86, 1.0));
        let r = 54.0 + 3.5 * dmath::sin(4.0 * a + s.seed as f64) + 13.0 * end * end;
        up(
            polar(s.foot, a, r * s.size),
            s.h + 6.0 + 3.0 * dmath::sin(5.0 * a) + 5.0 * end,
        )
    };
    // (it winds itself round from its middle)
    let half = (f64::from(N) / 2.0 * eo(u)).ceil() as u32;
    let line: Vec<_> = (N / 2 - half..=N / 2 + half)
        .map(|i| (point(i), 4.7 * s.size))
        .collect();
    fx.pipe(&line, s.col, 0.0);
    // the turns of the cord
    for &(p, _) in line.iter().skip(2).step_by(3) {
        let mut turn = Tool::new(Place::facing((p.0, p.1 + 5.0, p.2), 0.5));
        turn.rod(
            (0.0, -2.4 * s.size),
            (0.0, 2.4 * s.size),
            1.3 * s.size,
            mix(s.col, INK, 0.55),
        )
        .flat();
        fx.tool(turn);
    }
    for (p, _) in [line[0], line[line.len() - 1]] {
        let mut end = Tool::new(Place::facing((p.0, p.1 + 4.0, p.2), 0.0));
        end.dot((0.0, 0.0), 8.0 * u * s.size, mix(s.col, INK, 0.22))
            .dot((-1.5 * s.size, 2.0 * s.size), 3.0 * u * s.size, mix(s.col, WHITE, 0.7))
            .flat();
        fx.tool(end);
    }
    fx.pool(s.foot, 66.0 * s.size, s.col, 0.35 * u);
}

/// A dome of glass over it. As it goes, it cracks.
fn shield(fx: &mut Fx, s: &Shown) {
    let r = 61.0 * s.size * (0.86 + 0.14 * eo(s.k.min(1.0)));
    if s.h < 30.0 {
        fx.light().ring(s.foot, r + 2.0, 4.0, s.col, 0.5 * s.k.min(1.0));
    }
    fx.dome(Dome {
        foot: (s.foot.0, s.foot.1 - s.h),
        r,
        col: s.col,
        a: (0.85 * s.k).min(1.0),
        sheen: -1.4 + 2.8 * (s.b / 4.0).rem_euclid(1.0),
        crack: (if s.going { 1.0 - s.k.min(1.0) } else { 0.0 }, 0.6),
    });
}

/// Two arrow heads over its head, going up or down (`dir` 1 or -1): its hits are stronger or weaker.
fn arrows(fx: &mut Fx, s: &Shown, dir: f64) {
    let mid = head(s, 24.0);
    for i in 0..2 {
        let u = (s.b / 2.0 + 0.5 * f64::from(i)).rem_euclid(1.0);
        let size = s.size * s.k.min(1.0) * dmath::pow(bump(u), 0.6);
        let y = dir * 27.0 * s.size * (u - 0.5);
        let (w, thick) = (23.0 * size, 12.0 * size);
        if w < 3.0 {
            continue;
        }
        let mut one = Tool::new(Place::facing(mid, 0.0));
        let q = |x: f64, d: f64| (x, y + dir * d);
        one.slab(
            &[
                q(-w, -0.42 * w),
                q(0.0, 0.42 * w),
                q(w, -0.42 * w),
                q(w, -0.42 * w - thick),
                q(0.0, 0.42 * w - 1.25 * thick),
                q(-w, -0.42 * w - thick),
            ],
            s.col,
        );
        fx.tool(one);
    }
    fx.glow(mid, 36.0 * s.size, s.col, 0.22 * s.k);
}

/// No entry over its head: no special for it.
fn mute(fx: &mut Fx, s: &Shown) {
    let r = 15.5 * s.size * eo(s.k.min(1.0));
    let mut sign = Tool::new(Place::facing(head(s, 20.0), 0.0));
    let ring: Vec<_> = (0..=20)
        .map(|i| {
            let a = dmath::TAU * f64::from(i) / 20.0;
            (r * dmath::cos(a), r * dmath::sin(a))
        })
        .collect();
    let q = 0.68 * r;
    sign.dot((0.0, 0.0), 0.9 * r, mix(s.col, WHITE, 0.88))
        .flat()
        .rod((-q, q), (q, -q), 3.4 * s.size, s.col)
        .taper(&ring, 3.6 * s.size, 3.6 * s.size, s.col);
    fx.tool(sign);
}

/// Drops flying off it: it is scared.
fn sweat(fx: &mut Fx, s: &Shown) {
    for i in 0..6u64 {
        let u = (s.b * 0.9 + i as f64 / 6.0 + 0.07 * rnd(s.seed, i)).rem_euclid(1.0);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let row = (i / 2) as f64;
        // out from beside its head and down again
        let (x, y) = (
            side * (33.0 + (22.0 + 9.0 * row) * u),
            20.0 + 9.0 * row + 46.0 * u - 62.0 * u * u,
        );
        let r = 5.6 * s.k.min(1.0) * s.size * bump(0.12 + 0.8 * u);
        let place = Place::facing(above(s, 0.0), 0.0);
        let mut drop = Tool::new(Place {
            at: place.point((x * s.size, y * s.size)),
            ..place
        });
        // (its tail is where it comes from)
        let tail = (-side * 1.9 * r, -(46.0 - 124.0 * u) / 46.0 * 1.9 * r);
        drop.taper(&[tail, (0.0, 0.0)], 0.35 * r, r, s.col)
            .dot((0.0, 0.0), r, s.col)
            .dot((-0.25 * r, 0.3 * r), 0.42 * r, WHITE)
            .flat();
        fx.tool(drop);
    }
}

/// A bowler hat pulled down over it: it can walk but not hit.
fn hat(fx: &mut Fx, s: &Shown) {
    let u = s.k.min(1.0);
    let size = s.size;
    let drop = 60.0 * (1.0 - eo(u));
    let q = |x: f64, y: f64| (x * size, y * size);
    let mut hat = Tool::new(Place::facing(above(s, 20.0 + drop), 0.05 * dmath::sin(3.0 * s.b)));
    let felt = [66.0, 54.0, 84.0];
    hat.oval(q(0.0, 0.0), 47.0 * size, 13.0 * size, mix(felt, INK, 0.25))
        .slab(
            &[
                q(-32.0, 1.0),
                q(-31.0, 22.0),
                q(-21.0, 36.0),
                q(0.0, 41.0),
                q(21.0, 36.0),
                q(31.0, 22.0),
                q(32.0, 1.0),
                q(16.0, -4.0),
                q(-16.0, -4.0),
            ],
            felt,
        )
        .slab(
            &[
                q(-32.0, 1.0),
                q(-31.6, 11.0),
                q(0.0, 6.0),
                q(31.6, 11.0),
                q(32.0, 1.0),
                q(16.0, -4.0),
                q(-16.0, -4.0),
            ],
            s.col,
        )
        .slab(
            &[q(-20.0, 20.0), q(-15.0, 31.0), q(-9.0, 33.0), q(-14.0, 20.0)],
            mix(felt, WHITE, 0.45),
        )
        .flat();
    fx.tool(hat);
}

/// A cable from it to another ball, light running along it: what hurts one hurts the other.
fn cable(fx: &mut Fx, s: &Shown) {
    let Some(to) = s.to else { return };
    let from = up(s.foot, s.h + MID);
    const N: u32 = 16;
    let far = dmath::hypot(to.0 - from.0, to.1 - from.1);
    let sag = (0.18 * far).min(38.0) + 3.0 * dmath::sin(s.b * dmath::PI);
    let at = |u: f64| {
        (
            lerp(from.0, to.0, u),
            lerp(from.1, to.1, u) + 8.0,
            (lerp(from.2, to.2, u) - sag * bump(u)).max(5.0),
        )
    };
    let u = s.k.min(1.0);
    let line: Vec<_> = (0..=N).map(|i| (at(f64::from(i) / f64::from(N) * u), 4.6)).collect();
    fx.pipe(&line, mix(s.col, INK, 0.25), 0.0);
    for j in 0..3 {
        let v = (0.5 * s.b + f64::from(j) / 3.0).rem_euclid(1.0) * u;
        let p = at(v);
        let mut spark = Tool::new(Place::facing((p.0, p.1 + 4.0, p.2), 0.0));
        spark.dot((0.0, 0.0), 6.4, mix(s.col, WHITE, 0.45)).hot();
        fx.tool(spark);
        fx.glow(p, 26.0, s.col, 0.7 * s.k);
    }
}

/// A satellite over it, taking aim.
fn satellite(fx: &mut Fx, s: &Shown) {
    let u = s.k.min(1.0) * s.size;
    let a = dmath::TAU * s.b / 8.0;
    let at = head(s, 18.0);
    let p = (
        at.0 + 22.0 * dmath::cos(a),
        at.1 + 10.0 * dmath::sin(a),
        at.2 + 4.0 * dmath::sin(2.0 * a),
    );
    let q = |x: f64, y: f64| (x * u, y * u);
    let mut sat = Tool::new(Place::facing(p, 0.35 + 0.08 * dmath::sin(a)));
    for side in [-1.0, 1.0] {
        sat.slab(
            &[
                q(side * 36.0, -9.0),
                q(side * 13.0, -9.0),
                q(side * 13.0, 9.0),
                q(side * 36.0, 9.0),
            ],
            [66.0, 122.0, 232.0],
        );
        for x in [20.7, 28.3] {
            sat.rod(q(side * x, -8.0), q(side * x, 8.0), 0.9 * u, [34.0, 60.0, 140.0])
                .flat();
        }
    }
    sat.rod(q(-13.0, 0.0), q(13.0, 0.0), 3.0 * u, [190.0, 196.0, 214.0])
        .dot(q(0.0, 0.0), 10.5 * u, s.col)
        .metal()
        .slab(
            &[q(-8.0, -9.0), q(8.0, -9.0), q(4.5, -16.0), q(-4.5, -16.0)],
            [206.0, 212.0, 228.0],
        )
        .dot(q(0.0, -17.0), 3.2 * u, [255.0, 70.0, 60.0])
        .hot();
    fx.tool(sat);
    fx.glow(p, 34.0 * u, s.col, 0.3 * s.k);
    // the thin red line of its aim, blinking, and the cross it draws under it
    let on = (0.35 + 0.65 * s.pulse()) * s.k.min(1.0);
    fx.light()
        .ring(s.foot, 56.0 * s.size, 3.0, [255.0, 60.0, 50.0], 0.8 * on);
    for i in 0..4 {
        let a = dmath::TAU * f64::from(i) / 4.0 + dmath::PI / 4.0;
        fx.light().line(
            polar(s.foot, a, 50.0 * s.size),
            polar(s.foot, a, 68.0 * s.size),
            3.0,
            [255.0, 60.0, 50.0],
            0.8 * on,
        );
    }
}

/// The queen hornet, with her crown, over whomever she has picked.
fn crown(fx: &mut Fx, s: &Shown) {
    let u = s.k.min(1.0) * s.size;
    let at = head(s, 26.0);
    let p = (
        at.0 + 5.0 * dmath::sin(1.6 * s.b),
        at.1,
        at.2 + 3.0 * dmath::sin(s.b * dmath::PI),
    );
    let q = |x: f64, y: f64| (x * u, y * u);
    let mut bee = Tool::new(Place::facing(p, 0.12 * dmath::sin(2.0 * s.b)));
    let dark = [44.0, 30.0, 26.0];
    // her wings beat
    let beat = 5.0 * dmath::sin(s.t * 55.0);
    for side in [-1.0, 1.0] {
        bee.slab(
            &[
                q(side * 6.0, 7.0),
                q(side * 22.0, 24.0 + beat),
                q(side * 34.0, 21.0 + beat),
                q(side * 30.0, 7.0),
                q(side * 12.0, 1.0),
            ],
            [214.0, 236.0, 250.0],
        );
    }
    bee.taper(&[q(0.0, -15.0), q(0.0, -25.0)], 3.0 * u, 0.6 * u, dark)
        .oval(q(0.0, 0.0), 13.5 * u, 18.0 * u, s.col);
    for (y, w) in [(6.0, 12.8), (-1.5, 13.4), (-9.0, 11.6)] {
        bee.slab(&[q(-w, y), q(w, y), q(w - 0.6, y - 3.6), q(-w + 0.6, y - 3.6)], dark)
            .flat();
    }
    bee.dot(q(-5.0, 12.0), 2.6 * u, dark)
        .flat()
        .dot(q(5.0, 12.0), 2.6 * u, dark)
        .flat()
        .slab(
            &[
                q(-11.0, 17.0),
                q(-13.0, 31.0),
                q(-5.0, 23.0),
                q(0.0, 33.0),
                q(5.0, 23.0),
                q(13.0, 31.0),
                q(11.0, 17.0),
            ],
            [255.0, 226.0, 90.0],
        )
        .metal();
    fx.tool(bee);
    fx.glow(p, 38.0 * u, s.col, 0.28 * s.k);
}

/// Fog round it: banks of it roll before and beside the ball.
fn fog(fx: &mut Fx, s: &Shown) {
    let u = s.k.min(1.0);
    for i in 0..7u64 {
        let a = dmath::TAU * (i as f64 / 7.0 + 0.02 * s.b) + rnd(s.seed, i);
        let q = polar(s.foot, a, 38.0 * s.size);
        let h = s.h + 16.0 + 34.0 * rnd(s.seed, 9 + i) + 4.0 * dmath::sin(0.5 * s.b + i as f64);
        // (a puff thins out with its age: a bank stands at the start of its life)
        let age = 0.20 + 0.10 * dmath::sin(0.7 * s.b + i as f64) + 0.6 * (1.0 - u);
        fx.puff((q.0, q.1, h), 45.0 * s.size * (0.4 + 0.6 * u), s.col, age, s.seed + i);
    }
}

/// A stone arch standing over it, block on block.
fn arch(fx: &mut Fx, s: &Shown) {
    let u = eo(s.k.min(1.0));
    let (x, y) = s.foot;
    // from the left foot up, over and down: where a block's joint is, and which way out of the arch is
    let (half, tall) = (55.0 * s.size, 66.0 * s.size);
    let joint = |v: f64| {
        let side = |d: f64| (d * half, 0.0);
        if v < 0.24 {
            ((-half, tall * v / 0.24), side(-1.0).0.signum(), 0.0)
        } else if v > 0.76 {
            ((half, tall * (1.0 - v) / 0.24), 1.0, 0.0)
        } else {
            let a = dmath::PI * (1.0 - (v - 0.24) / 0.52);
            let (c, sn) = (dmath::cos(a), dmath::sin(a));
            ((half * c, tall + 1.16 * half * sn), c, sn)
        }
    };
    const BLOCKS: u32 = 15;
    let wide = 8.5 * s.size;
    for (deep, tone) in [(-24.0, 0.42), (17.0, 0.0)] {
        // (a standing sheet: across the stage and straight up)
        let page = Place {
            at: (x, y + deep, 0.0),
            x: (1.0, 0.0, 0.0),
            y: (0.0, 0.0, 1.0),
        };
        let mut stones = Tool::new(page);
        for i in 0..BLOCKS {
            let v = |j: u32| f64::from(j) / f64::from(BLOCKS);
            let ((ax, ah), ac, asn) = joint(v(i));
            let ((bx, bh), bc, bsn) = joint(v(i + 1));
            let rough = 0.12 * (rnd(s.seed + 5, u64::from(i)) - 0.5);
            let col = mix(mix(s.col, INK, tone + 0.10 * f64::from(i % 2)), WHITE, rough.max(0.0));
            let p = |x: f64, h: f64, c: f64, sn: f64, out: f64| (x + out * c, (h + out * sn) * u);
            stones.slab(
                &[
                    p(ax, ah, ac, asn, -wide),
                    p(ax, ah, ac, asn, wide),
                    p(bx, bh, bc, bsn, wide),
                    p(bx, bh, bc, bsn, -wide),
                ],
                col,
            );
        }
        fx.tool(stones);
    }
    fx.floor().disc((x - half, y), 16.0 * s.size, INK, 0.4 * u);
    fx.floor().disc((x + half, y), 16.0 * s.size, INK, 0.4 * u);
    fx.pool(s.foot, 64.0 * s.size, s.col, 0.45 * u);
}

/// A rubber plunger stuck on the ball, its stick wagging.
fn plunger(fx: &mut Fx, s: &Shown) {
    let u = s.k.min(1.0) * s.size;
    let turn = 0.5 + 0.12 * dmath::sin(7.0 * s.b);
    let q = |x: f64, y: f64| (x * u, y * u);
    let mut tool = Tool::new(Place::facing(up((s.foot.0, s.foot.1 + 20.0), s.h + 54.0), turn));
    tool.rod(q(0.0, 14.0), q(0.0, 64.0), 4.6 * u, [214.0, 166.0, 104.0])
        .slab(
            &[
                q(-23.0, -4.0),
                q(-17.0, 13.0),
                q(-6.0, 19.0),
                q(6.0, 19.0),
                q(17.0, 13.0),
                q(23.0, -4.0),
            ],
            s.col,
        )
        .oval(q(0.0, -4.0), 23.0 * u, 7.0 * u, mix(s.col, INK, 0.35));
    fx.tool(tool);
}

/// Three notes held over it, waiting.
fn chord(fx: &mut Fx, s: &Shown) {
    let mid = head(s, 32.0);
    let k = s.k.min(1.0);
    for i in 0..3u64 {
        let a = dmath::TAU * (i as f64 / 3.0 + s.b / 16.0);
        let p = (
            mid.0 + 36.0 * s.size * dmath::cos(a),
            mid.1 + 15.0 * s.size * dmath::sin(a),
            mid.2 + 3.0 * dmath::sin(2.0 * s.b + i as f64),
        );
        fx.note(p, 34.0 * k * s.size, s.col, 0.0);
        fx.glow(p, 24.0, s.col, 0.28 * k);
    }
    let low = (mid.0, mid.1, mid.2 - 6.0 * s.size);
    fx.ring3(low, 38.0 * s.size, 4.0, s.col, 0.7 * k);
}

/// A snake wound round it, its head up beside the ball.
fn coil(fx: &mut Fx, s: &Shown) {
    let u = s.k.min(1.0);
    let squeeze = 1.0 - 0.03 * s.pulse();
    const N: u32 = 46;
    let point = |i: u32| {
        let v = f64::from(i) / f64::from(N);
        // twice round from its tail on the boards to its head
        let a = dmath::PI * (0.86 + 3.6 * v) + 0.15 * dmath::sin(s.b);
        let r = lerp(56.0, 47.0, bump(0.5 * v + 0.25)) * squeeze * s.size;
        let q = polar(s.foot, a, r);
        (
            up(q, s.h + 5.0 + 58.0 * dmath::pow(v, 1.2)),
            (2.0 + 6.2 * bump((v + 0.14).min(0.5))) * s.size,
        )
    };
    let shown = (f64::from(N) * eo(u)).ceil().max(2.0) as u32;
    let body: Vec<_> = (0..=shown).map(point).collect();
    fx.pipe(&body, s.col, 0.0);
    // bands on its back
    for &(p, r) in body.iter().skip(4).step_by(5) {
        let mut band = Tool::new(Place::facing((p.0, p.1 + 7.0, p.2 + 1.0), 0.0));
        band.dot((0.0, 0.0), 0.42 * r, mix(s.col, INK, 0.5)).flat();
        fx.tool(band);
    }
    let (p, _) = body[body.len() - 1];
    let mut top = Tool::new(Place::facing((p.0, p.1 + 9.0, p.2 + 2.0), 0.15 * dmath::sin(2.0 * s.b)));
    let q = |x: f64, y: f64| (x * u * s.size, y * u * s.size);
    let flick = if (s.b * 2.0).rem_euclid(4.0) < 0.7 { 9.0 } else { 0.0 };
    top.rod(
        q(0.0, -9.0),
        q(0.0, -11.0 - flick),
        1.3 * u * s.size,
        [255.0, 70.0, 70.0],
    )
    .flat()
    .slab(
        &[
            q(-10.0, 6.0),
            q(-7.0, 12.0),
            q(7.0, 12.0),
            q(10.0, 6.0),
            q(7.0, -7.0),
            q(0.0, -12.0),
            q(-7.0, -7.0),
        ],
        s.col,
    )
    .dot(q(-4.6, 3.0), 2.6 * u * s.size, [250.0, 240.0, 120.0])
    .flat()
    .dot(q(4.6, 3.0), 2.6 * u * s.size, [250.0, 240.0, 120.0])
    .flat()
    .dot(q(-4.4, 2.4), 1.2 * u * s.size, INK)
    .flat()
    .dot(q(4.4, 2.4), 1.2 * u * s.size, INK)
    .flat();
    fx.tool(top);
    fx.pool(s.foot, 60.0 * s.size, s.col, 0.45 * u);
}
