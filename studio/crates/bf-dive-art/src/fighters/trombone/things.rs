//! What the Trombone works with: its slide with the fat brush of the Boxing ring or an eraser on its end, the canyon that it
//! paints, and what a child makes of somebody who was rubbed out.

use super::super::prelude::*;
use super::{BLUE, CREAM, RUBBER};
use bf_picture::dive::tricks::*;

type P2 = (f64, f64);

const NICKEL: V3 = [232.0, 236.0, 246.0];
const FERRULE: V3 = [236.0, 240.0, 252.0];
const BAND: V3 = [120.0, 74.0, 46.0];

/// What sits on the end of its slide.
#[derive(Clone, Copy)]
pub enum Head {
    /// A brush, full of paint in this colour.
    Brush(V3),
    Eraser,
}

/// The slide of `who`, shot out as long as it takes: two thin tubes out of its ball, the thick ones with their bend over
/// them, and on that a brush or an eraser. The tip of that is at `tip`.
pub fn slide(fx: &mut Fx, s: &Scene, who: usize, tip: P3, head: Head) {
    let mid = s.mid(who);
    let way = (tip.0 - mid.0, tip.1 - mid.1, tip.2 - mid.2);
    let far = (way.0 * way.0 + way.1 * way.1 + way.2 * way.2).sqrt();
    let l = far - 0.8 * MID;
    let long = match head {
        Head::Brush(_) => 66.0,
        Head::Eraser => 50.0,
    };
    // (close to its ball it is small: it comes out of there)
    let k = (l / (long + 12.0)).min(1.0);
    if k < 0.2 {
        return;
    }
    // (its page is at the tip, so it is seen before whoever stands there)
    let mut t = Tool::new(Place::axis(tip, way));
    let bend = -(long + 7.0) * k;
    let joint = lerp(-l, bend, 0.4);
    let w = 8.0 * k;
    for y in [w, -w] {
        t.rod((-l, y), (joint, y), 2.8 * k, NICKEL).metal();
    }
    for y in [w, -w] {
        t.rod((joint, y), (bend, y), 4.4 * k, BRASS).metal();
    }
    t.rod((joint + 4.0 * k, w), (joint + 4.0 * k, -w), 3.6 * k, BRASS)
        .metal();
    let round: Vec<P2> = (0..=6)
        .map(|i| polar((bend, 0.0), dmath::PI * (0.5 - f64::from(i) / 6.0), w))
        .collect();
    t.taper(&round, 4.4 * k, 4.4 * k, BRASS).metal();
    match head {
        Head::Brush(col) => brush(&mut t, k, col),
        Head::Eraser => eraser(&mut t, k),
    }
    fx.tool(t);
}

/// A flat brush, its tip in the page's middle and its handle to the left, `k` of its size: a white ferrule, a brown band,
/// and five locks of bristles that get wider and then run together.
fn brush(t: &mut Tool, k: f64, col: V3) {
    let k = 0.8 * k;
    let p = |r: f64, n: f64| (-r * k, n * k);
    t.slab(&[p(52.0, -25.0), p(84.0, -13.0), p(84.0, 13.0), p(52.0, 25.0)], FERRULE)
        .metal();
    t.slab(&[p(40.0, -27.0), p(53.0, -25.5), p(53.0, 25.5), p(40.0, 27.0)], BAND);
    let dark = col.iter().sum::<f64>() < 150.0;
    let other = if dark {
        mix(col, [126.0, 104.0, 176.0], 0.5)
    } else {
        col.map(|v| 0.74 * v)
    };
    for (i, tip) in [4.0, -2.0, -6.0, -1.0, 5.0].into_iter().enumerate() {
        let (a, z) = (0.4 * i as f64 - 1.0, 0.4 * i as f64 - 0.6);
        let col = if i % 2 == 0 { col } else { other };
        t.slab(
            &[
                p(41.0, 27.0 * a),
                p(24.0, 30.0 * a),
                p(tip, 12.0 * a),
                p(tip, 12.0 * z),
                p(24.0, 30.0 * z),
                p(41.0, 27.0 * z),
            ],
            col,
        )
        .flat();
    }
    t.slab(
        &[p(37.0, 17.0), p(24.0, 20.0), p(11.0, 12.0), p(24.0, 13.0)],
        mix(col, WHITE, if dark { 0.35 } else { 0.6 }),
    )
    .flat();
}

/// A pink eraser in its paper sleeve, its worn end in the page's middle, `k` of its size.
fn eraser(t: &mut Tool, k: f64) {
    let p = |r: f64, n: f64| (-r * k, n * k);
    t.slab(
        &[
            p(30.0, -19.0),
            p(5.0, -19.0),
            p(0.0, -13.0),
            p(-3.0, 14.0),
            p(3.0, 19.0),
            p(30.0, 19.0),
        ],
        RUBBER,
    );
    t.slab(
        &[p(9.0, -17.0), p(3.0, -13.0), p(0.0, 13.0), p(5.0, 17.0), p(9.0, 17.0)],
        mix(RUBBER, WHITE, 0.45),
    )
    .flat();
    t.slab(&[p(50.0, -17.0), p(27.0, -21.0), p(27.0, 21.0), p(50.0, 17.0)], BLUE);
    t.slab(&[p(43.0, -17.5), p(35.0, -19.0), p(35.0, 19.0), p(43.0, 17.5)], WHITE)
        .flat();
}

/// The rock of the canyon from its rim down, as it is in the Boxing ring, and what is at its bottom.
const ROCK: [V3; 6] = [
    [240.0, 158.0, 88.0],
    [214.0, 118.0, 62.0],
    [186.0, 88.0, 52.0],
    [146.0, 62.0, 50.0],
    [104.0, 42.0, 50.0],
    [66.0, 26.0, 50.0],
];
const DEEP: V3 = [36.0, 16.0, 44.0];
const RIVER: V3 = [72.0, 186.0, 246.0];
/// The black paint that it is at first.
const PAINT: V3 = [38.0, 24.0, 58.0];

/// A painted hole.
pub struct Canyon {
    pub at: P2,
    /// How much of its black paint is there: once round.
    pub swept: f64,
    /// How deep it is by now, 0 (paint) to 1.
    pub open: f64,
    pub size: f64,
    /// How much it flaps like a rug that is pulled.
    pub flaps: f64,
}

impl Canyon {
    /// It lies there, as deep as it is.
    pub fn there(at: P2, size: f64) -> Canyon {
        Canyon {
            at,
            swept: 1.0,
            open: 1.0,
            size,
            flaps: 0.0,
        }
    }

    pub fn draw(&self, fx: &mut Fx, b: f64) {
        /// How wide it is, and how far toward the viewer its bottom is seen under its rim.
        const R: f64 = 50.0;
        const DOWN: f64 = 0.4;
        if self.size <= 0.03 || self.swept <= 0.0 {
            return;
        }
        let page = Place::level((self.at.0, self.at.1 - 1.0, 1.5), 0.0);
        let mut t = Tool::sized(page, self.size);
        // (up its page is toward the wall)
        let ring = |r: f64, down: f64, i: f64| -> Vec<P2> {
            (0..32)
                .map(|j| {
                    let a = f64::from(j) * dmath::TAU / 32.0;
                    let own = 0.05 * dmath::sin(4.0 * a + 1.7 * i) + 0.03 * dmath::sin(9.0 * a + 2.9 * i);
                    let k = 1.0
                        + 0.05 * dmath::sin(3.0 * a + 0.8)
                        + 0.035 * dmath::sin(5.0 * a + 2.1)
                        + 0.06 * self.flaps * dmath::sin(4.0 * a - 12.0 * b)
                        + if i > 0.0 { own } else { 0.0 };
                    let (x, y) = polar((0.0, 0.0), a, r * k);
                    (x, y - down)
                })
                .collect()
        };
        if self.swept < 1.0 {
            // black paint, once round
            let n = 1 + (24.0 * self.swept) as u32;
            let mut pts = vec![(0.0, 0.0)];
            pts.extend((0..=n).map(|i| {
                let u = (f64::from(i) / 24.0).min(self.swept);
                polar((0.0, 0.0), -dmath::TAU * u, R + 3.0)
            }));
            t.slab(&pts, PAINT).flat();
            fx.tool(t);
            return;
        }
        t.slab(&ring(R + 4.0, 0.0, 0.0), CREAM).flat();
        if self.open <= 0.0 {
            t.slab(&ring(R, 0.0, 0.0), PAINT).flat();
            fx.tool(t);
            return;
        }
        for (i, col) in ROCK.into_iter().chain([DEEP]).enumerate() {
            let u = i as f64 / ROCK.len() as f64 * self.open;
            t.slab(&ring(R * (1.0 - 0.5 * u), R * DOWN * u, i as f64), col).flat();
        }
        // the river
        let (mid, wide) = (-R * DOWN * self.open, R * (1.0 - 0.5 * self.open));
        let bend = |x: f64| (x * wide, mid + 4.0 * dmath::sin(3.6 * x + 0.8) - 5.0 * x);
        let river: Vec<P2> = (0..=10).map(|i| bend(0.2 * f64::from(i) - 1.0)).collect();
        t.taper(&river, 3.2, 4.8, RIVER).flat();
        for i in 0..2 {
            let u = (0.4 * b + 0.5 * f64::from(i)).rem_euclid(1.0);
            t.dot(bend(1.7 * u - 0.85), 2.4, WHITE).flat();
        }
        fx.tool(t);
    }
}

/// A line of dashes where a ball with its middle at `mid` was: those of them that `shows` says, by where they are from its
/// middle, in its radii.
pub fn dashes(fx: &mut Fx, mid: P3, a: f64, shows: impl Fn(P2) -> bool) {
    const N: u32 = 12;
    let mut t = Tool::new(Place::facing(behind(mid, 6.0), 0.0));
    let mut any = false;
    for i in 0..N {
        let at = |u: f64| (f64::from(i) + u) * dmath::TAU / f64::from(N);
        if shows(polar((0.0, 0.0), at(0.28), 1.0)) {
            let line = [0.0, 0.28, 0.56].map(|u| polar((0.0, 0.0), at(u), MID - 3.0));
            t.taper(&line, 3.0, 3.0, [244.0 * a, 238.0 * a, 250.0 * a]).flat();
            any = true;
        }
    }
    if any {
        fx.tool(t);
    }
}

/// Pink crumbs on the boards round `foot`, `much` (0 to 1) of them.
pub fn crumbs(fx: &mut Fx, foot: P2, much: f64, size: f64, seed: u32) {
    const N: u32 = 15;
    for i in 0..N {
        let d = |k: u64| dice(seed, 3 * u64::from(i) + k);
        let at = polar(foot, d(0) * dmath::TAU, 14.0 + 34.0 * d(1));
        let r = (3.8 + 3.6 * d(2)) * size * seg(much * f64::from(N), f64::from(i), f64::from(i) + 1.0);
        if r > 0.5 {
            fx.floor().disc((at.0, at.1 + 1.5), r + 1.6, INK, 0.7);
            fx.floor().disc(at, r, if i % 4 == 0 { WHITE } else { RUBBER }, 1.0);
        }
    }
}

/// What the crayon of somebody in the colour `own` leaves.
fn wax(own: V3) -> V3 {
    let most = own[0].max(own[1]).max(own[2]).max(1.0);
    mix(own.map(|v| v * 235.0 / most), INK, 0.22)
}

/// What a child draws of `who`: a wobbly ball with arms and legs as thin as sticks. `u` (0 to 1) of the ball is drawn, by a
/// crayon that goes once round, then `limbs` (0 to 1) of the rest. It stands on `foot` and wobbles by the beat `b`.
pub fn child_draws(fx: &mut Fx, s: &Scene, who: usize, foot: P3, (u, limbs): (f64, f64), b: f64, seed: u32) -> P3 {
    let walks = seg(limbs, 0.8, 1.0);
    let sway = wave(b) * walks;
    let mid = up((foot.0, foot.1), foot.2 + MID + 24.0 * limbs + 7.0 * sway.abs());
    let page = Place::facing(mid, 0.14 * sway);
    let col = wax(s.color(who));
    if limbs > 0.05 {
        let k = limbs;
        let mut t = Tool::new(page.moved(behind(mid, 6.0)));
        for side in [-1.0, 1.0] {
            let lifts = 9.0 * (side * sway).max(0.0);
            let foot = -36.0 - 24.0 * k + lifts;
            t.taper(
                &[
                    (12.0 * side, -34.0),
                    (15.0 * side, -34.0 - 12.0 * k),
                    (14.0 * side, foot),
                    (25.0 * side, foot),
                ],
                3.4,
                3.4,
                col,
            )
            .flat();
            let wag = 11.0 * wave(b + 0.25 * side);
            let hand = ((40.0 + 23.0 * k) * side, 8.0 + wag);
            t.taper(
                &[(36.0 * side, 0.0), ((40.0 + 10.0 * k) * side, -3.0), hand],
                3.4,
                3.4,
                col,
            )
            .flat();
            for a in [-0.7, 0.0, 0.7] {
                let a = if side > 0.0 { a } else { dmath::PI - a };
                t.rod(hand, polar(hand, a + 0.5 * side, 9.0 * k), 2.4, col).flat();
            }
        }
        fx.tool(t);
    }
    let card = Card::crayon(who, page, seed + (b * 3.0).floor().max(0.0) as u32);
    if u >= 1.0 {
        fx.card(card);
        return mid;
    }
    // round and round, as a child draws
    let to = dmath::PI / 2.0 - dmath::TAU * u;
    let mut slice = vec![(0.0, 0.0)];
    slice.extend((0..=20).map(|i| polar((0.0, 0.0), lerp(dmath::PI / 2.0, to, f64::from(i) / 20.0), 1.7)));
    fx.card(card.only(&slice));
    let at = behind(page.point(polar((0.0, 0.0), to, MID)), -20.0);
    crayon(fx, Place::facing(at, 0.62 + 0.2 * wave(4.0 * b)), col);
    mid
}

/// A fat wax crayon, its tip in the middle of its page and the rest up from there.
fn crayon(fx: &mut Fx, page: Place, col: V3) {
    let mut t = Tool::new(page);
    let across = |w: f64, a: f64, v: f64, z: f64| [(-w, a), (w, a), (v, z), (-v, z)];
    t.slab(&across(3.0, 0.0, 9.0, 17.0), col);
    t.slab(&across(12.0, 17.0, 12.0, 24.0), col);
    t.slab(&across(12.0, 23.0, 12.0, 75.0), mix(col, WHITE, 0.62));
    t.slab(&across(12.0, 28.0, 12.0, 34.0), col.map(|v| 0.6 * v)).flat();
    t.slab(&across(12.0, 64.0, 12.0, 70.0), col.map(|v| 0.6 * v)).flat();
    t.slab(&across(11.0, 75.0, 10.0, 86.0), col);
    fx.tool(t);
}
