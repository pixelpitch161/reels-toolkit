//! TAXI!: a round yellow cab tears down a row, everybody jumps aside, and then its wheels hit the puddle.

use bf_picture::dive::air::{Panes, What};

use super::super::prelude::*;
use super::COBALT;
use super::umbrella::{Umbrella, WATER};

/// The big beat's hour before: it comes in, its wheels are in the puddle, and the water comes down. (As the rules have it.)
const COMES: f64 = -2.5;
const PUDDLE: f64 = -0.5;
/// How high the wall of water stands: two balls.
const WALL: f64 = 176.0;

const YELLOW: V3 = [255.0, 204.0, 24.0];
const AMBER: V3 = [226.0, 148.0, 12.0];
const GLASS: V3 = [150.0, 208.0, 246.0];
const TIRE: V3 = [40.0, 38.0, 54.0];
const DEEP: V3 = [24.0, 74.0, 206.0];
const FOAM: V3 = [226.0, 242.0, 255.0];

/// What the drawing knows of the row: its number, its columns, and where the puddle is.
struct Road {
    r: i8,
    puddle: f64,
}

impl Road {
    fn of(p: &Played) -> Option<Road> {
        let t = p.told("taxi")?;
        Some(Road {
            r: t.sq.first()?.r,
            puddle: t.n,
        })
    }

    /// The point of the row at column `c`.
    fn at(&self, s: &Scene, c: f64) -> (f64, f64) {
        s.geo.tc(c, f64::from(self.r))
    }

    /// At which column the middle of the taxi is.
    fn taxi(&self, s: &Scene, b: f64) -> f64 {
        let edge = f64::from(s.geo.cols) + 0.8;
        let fast = (edge - self.puddle) / (PUDDLE - COMES);
        if b < PUDDLE {
            edge - fast * (b - COMES)
        } else {
            // (it stands in the puddle for half a beat, water on both sides, and then it is off again)
            let u = (b - 0.02).max(0.0);
            self.puddle - 9.0 * u * u.sqrt()
        }
    }

    /// Whether there is a row on this side of it (-1: behind, 1: before).
    fn has(&self, s: &Scene, side: i8) -> bool {
        (0..i32::from(s.geo.cols)).any(|c| s.geo.on(c, i32::from(self.r + side)))
    }
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it stretches for the cab
        let k = there(b, -3.6, -2.4, 0.25);
        return Body {
            squash: (1.0 - 0.07 * k, 1.0 + 0.1 * k),
            ..Body::SAME
        };
    }
    let Some(road) = Road::of(p) else { return Body::SAME };
    let mut own = Body::SAME;
    if let Some(jump) = p.all("jumps").find(|t| t.who.contains(&who)) {
        // down with relief, and a look after it
        let safe = seg(b, jump.b + 0.12, jump.b + 0.45) * (1.0 - seg(b, -0.1, 0.0));
        let look = if s.foot(who).0 > road.at(s, road.puddle).0 {
            -1.0
        } else {
            1.0
        };
        own.squash = (1.0 + 0.1 * safe, 1.0 - 0.15 * safe);
        own.roll = 13.0 * look * safe;
        // (nowhere to go: it goes up)
        if jump.sq.first() == jump.sq.get(1) {
            own.by.2 = 95.0 * hop(b, jump.b - 0.4, jump.b + 0.4);
        }
    }
    if p.told("wave").is_some_and(|t| t.who.contains(&who)) && b >= 0.0 {
        let side = if s.foot(who).1 < road.at(s, 0.0).1 { 1.0 } else { -1.0 };
        let flat = 1.0 - spring(seg(b, 0.12, 0.8));
        let cold = there(b, 0.9, 2.3, 0.2);
        own.squash.0 *= 1.0 + 0.34 * flat;
        own.squash.1 *= 1.0 - 0.42 * flat;
        own.by.0 += 3.5 * cold * wave(6.0 * b);
        own.by.1 -= 12.0 * side * flat;
        own.tint = dyed(s.color(who), WATER, 0.6 * (1.0 - seg(b, 0.8, 2.4)));
    }
    own
}

pub fn taxi(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(road) = Road::of(p) else { return };
    let spot = road.at(s, road.puddle);
    puddle(fx, spot, eo(seg(b, -3.6, -3.0)) * (1.0 - seg(b, 0.2, 0.9)));
    lamps(fx, s, &road, b);
    // the cab
    let c = road.taxi(s, b);
    let at = road.at(s, c);
    let lift = over_the_others(fx, s, p, at);
    if (COMES - 0.1..1.0).contains(&b) {
        let rolls = c * Geo::SQ / 19.0;
        let shakes = if (PUDDLE..0.0).contains(&b) {
            0.0
        } else {
            1.6 * wave(5.0 * b)
        };
        cab(
            fx,
            up((at.0, at.1 + 4.0), lift + shakes),
            rolls,
            if b < PUDDLE { 0.02 } else { 0.0 },
        );
        if !(PUDDLE..0.05).contains(&b) {
            for i in 0..4u32 {
                let u = (3.0 * b + f64::from(i) / 4.0).rem_euclid(1.0);
                fx.puff(
                    (at.0 + 104.0 + 74.0 * u, at.1 + 8.0, 14.0 + 16.0 * u),
                    18.0,
                    SMOKE,
                    0.1 + 0.85 * u,
                    u64::from(p.sn + i),
                );
            }
            fx.streaks(up((at.0 + 60.0, at.1), 52.0 + lift), dmath::PI, 90.0, 30.0, WHITE, 0.55);
        }
    }
    for side in [-1_i8, 1] {
        if road.has(s, side) {
            wall(fx, s, &road, f64::from(side), b, p.sn);
        }
    }
    wets(fx, s, p, &road, b);
    dry(fx, s, p, b);
}

/// How high the taxi has to be to get over whoever still stands in its row at floor point `at`: its own side, and gaps.
fn over_the_others(fx: &Fx, s: &Scene, p: &Played, at: (f64, f64)) -> f64 {
    let bow = |d: f64, wide: f64| {
        let u = (1.0 - d.abs() / wide).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    let jumps = |v: usize| {
        p.all("jumps")
            .any(|t| t.who.contains(&v) && t.sq.first() != t.sq.get(1))
    };
    let mut high = 0.0_f64;
    for v in 0..8 {
        if s.there(v) && !jumps(v) && (s.foot(v).1 - at.1).abs() < 40.0 {
            high = high.max(112.0 * bow(s.foot(v).0 - at.0, 230.0));
        }
    }
    let gap = (-2..=2)
        .filter(|&i| !fx.over_boards((at.0 + 50.0 * f64::from(i), at.1)))
        .count();
    let inside = at.0 > s.geo.x0 + 60.0 && at.0 < s.geo.x1() - 60.0;
    high.max(if inside { 7.0 * gap as f64 } else { 0.0 })
}

/// A puddle on the boards at `at`, `k` of it there.
fn puddle(fx: &mut Fx, at: (f64, f64), k: f64) {
    if k <= 0.02 {
        return;
    }
    for (x, y, rx, ry) in [
        (0.0, 2.0, 62.0, 30.0),
        (-44.0, 10.0, 34.0, 18.0),
        (42.0, -8.0, 38.0, 20.0),
    ] {
        let c = (at.0 + x * k, at.1 + y);
        fx.floor().ellipse(c, (rx + 5.0) * k, (ry + 5.0) * k, INK, 0.8);
    }
    for (x, y, rx, ry) in [
        (0.0, 2.0, 62.0, 30.0),
        (-44.0, 10.0, 34.0, 18.0),
        (42.0, -8.0, 38.0, 20.0),
    ] {
        let c = (at.0 + x * k, at.1 + y);
        fx.floor().ellipse(c, rx * k, ry * k, DEEP, 1.0);
        fx.light().ellipse(c, 0.8 * rx * k, 0.7 * ry * k, WATER, 0.25);
    }
    for (x, y, l) in [(-26.0, -8.0, 26.0), (14.0, 12.0, 34.0), (30.0, -10.0, 16.0)] {
        let c = (at.0 + x * k, at.1 + y);
        fx.light().line(c, (c.0 + l * k, c.1), 5.0, FOAM, 0.5);
    }
}

/// Two headlights shine in from the right, and twice: honk, honk.
fn lamps(fx: &mut Fx, s: &Scene, road: &Road, b: f64) {
    if !(-3.4..PUDDLE + 0.1).contains(&b) {
        return;
    }
    let honk = hop(b, -3.05, -2.8) + hop(b, -2.8, -2.52);
    let on = seg(b, -3.4, -3.0) * (0.45 + 0.55 * honk) + 0.4 * seg(b, -2.6, -2.4);
    let on = on.min(1.0) * (1.0 - seg(b, PUDDLE - 0.1, PUDDLE + 0.1));
    let nose = road.at(s, road.taxi(s, b.max(COMES))).0.min(s.geo.x1() + 90.0) - 96.0;
    let y = road.at(s, 0.0).1;
    for off in [-14.0, 16.0] {
        for (far, k) in [(330.0, 0.16), (230.0, 0.2), (120.0, 0.24)] {
            fx.light().poly(
                &[
                    (nose, y + off - 7.0),
                    (nose - far, y + off - 34.0),
                    (nose - far, y + off + 34.0),
                    (nose, y + off + 7.0),
                ],
                [255.0, 226.0, 120.0],
                k * on,
            );
        }
    }
    if b < COMES + 0.3 {
        let at = up((s.geo.x1() - 6.0, y), 34.0);
        for off in [-16.0, 16.0] {
            fx.glow(
                (at.0, at.1 + off, at.2),
                30.0 + 26.0 * honk,
                [255.0, 240.0, 170.0],
                0.75 * on,
            );
        }
    }
}

/// The cab from its left side, on the boards at `at`: a round roof with a lit lamp, a chequered stripe, two windows with somebody's cap
/// behind the wheel, no letters. Its wheels have turned by `rolls`; it leans by `lean`.
fn cab(fx: &mut Fx, at: P3, rolls: f64, lean: f64) {
    let mut t = Tool::new(Place::facing(at, lean));
    // the wheels' dark arches lie under all of it
    t.slab(&[(-98.0, 12.0), (-98.0, 30.0), (98.0, 30.0), (98.0, 12.0)], TIRE);
    // its body, round as a loaf
    t.slab(
        &[
            (-100.0, 16.0),
            (-106.0, 26.0),
            (-105.0, 44.0),
            (-96.0, 54.0),
            (-72.0, 61.0),
            (-52.0, 63.0),
            (-40.0, 84.0),
            (-28.0, 98.0),
            (-12.0, 104.0),
            (30.0, 104.0),
            (48.0, 98.0),
            (60.0, 84.0),
            (68.0, 64.0),
            (90.0, 58.0),
            (102.0, 48.0),
            (105.0, 30.0),
            (100.0, 16.0),
        ],
        YELLOW,
    );
    t.slab(&[(-105.0, 16.0), (-105.0, 27.0), (105.0, 27.0), (102.0, 16.0)], AMBER)
        .flat();
    // the windows
    for w in [
        [(-44.0, 64.0), (-31.0, 88.0), (-21.0, 95.0), (4.0, 95.0), (4.0, 64.0)],
        [(12.0, 64.0), (12.0, 95.0), (32.0, 95.0), (44.0, 88.0), (56.0, 64.0)],
    ] {
        for i in 0..5 {
            t.rod(w[i], w[(i + 1) % 5], 2.6, TIRE).flat();
        }
        t.slab(&w, GLASS);
    }
    // who drives: a round head and a flat cap
    t.dot((-15.0, 72.0), 9.0, [255.0, 206.0, 168.0])
        .slab(
            &[(-26.0, 76.0), (-22.0, 85.0), (-8.0, 85.0), (-5.0, 76.0)],
            [60.0, 66.0, 96.0],
        )
        .taper(&[(-30.0, 76.0), (-18.0, 77.0)], 2.4, 3.0, [60.0, 66.0, 96.0]);
    t.slab(
        &[(20.0, 64.0), (31.0, 95.0), (38.0, 93.0), (28.0, 64.0)],
        [214.0, 238.0, 255.0],
    )
    .flat();
    // the stripe: two rows of squares
    t.slab(&[(-94.0, 40.0), (-94.0, 54.0), (92.0, 54.0), (92.0, 40.0)], WHITE)
        .flat();
    for i in 0..19 {
        let x = -94.0 + 9.8 * f64::from(i);
        let y = if i % 2 == 0 { 40.0 } else { 47.0 };
        t.slab(&[(x, y), (x, y + 7.0), (x + 9.8, y + 7.0), (x + 9.8, y)], TIRE)
            .flat();
    }
    // the door, its handle, the lamps, the bumpers
    t.rod((8.0, 24.0), (8.0, 97.0), 1.5, AMBER).flat();
    t.rod((-54.0, 36.0), (-50.0, 60.0), 1.5, AMBER).flat();
    t.rod((-4.0, 34.0), (3.0, 34.0), 2.6, [240.0, 244.0, 250.0]).metal();
    t.oval((-101.0, 37.0), 7.0, 9.0, [255.0, 250.0, 214.0]).hot();
    t.oval((102.0, 38.0), 5.0, 8.0, [232.0, 40.0, 40.0]);
    t.rod((-108.0, 20.0), (-84.0, 20.0), 5.0, [206.0, 214.0, 228.0]).metal();
    t.rod((86.0, 20.0), (107.0, 20.0), 5.0, [206.0, 214.0, 228.0]).metal();
    // the lamp on its roof
    t.slab(&[(-14.0, 103.0), (-14.0, 108.0), (32.0, 108.0), (32.0, 103.0)], TIRE)
        .slab(
            &[(-11.0, 107.0), (-8.0, 126.0), (26.0, 126.0), (29.0, 107.0)],
            [255.0, 236.0, 130.0],
        );
    for (x, y) in [(-5.0, 110.0), (9.0, 110.0), (2.0, 116.0), (16.0, 116.0)] {
        t.slab(&[(x, y), (x, y + 6.0), (x + 7.0, y + 6.0), (x + 7.0, y)], TIRE)
            .flat();
    }
    for x in [-60.0, 62.0] {
        t.dot((x, 21.0), 27.0, AMBER).flat();
        t.dot((x, 19.0), 23.0, TIRE);
        t.dot((x, 19.0), 12.0, [222.0, 228.0, 240.0]);
        for k in 0..3 {
            let (dx, dy) = polar((0.0, 0.0), -rolls + f64::from(k) * dmath::TAU / 3.0, 9.0);
            t.rod((x, 19.0), (x + dx, 19.0 + dy), 2.0, [128.0, 138.0, 160.0]).flat();
        }
    }
    fx.tool(t);
}

/// The water on one `side` of the taxi: up in no time, it stands there like a wall one can look through, and comes down on the row
/// beside it.
fn wall(fx: &mut Fx, s: &Scene, road: &Road, side: f64, b: f64, seed: u32) {
    const N: usize = 26;
    const UP: f64 = PUDDLE - 0.14;
    if !(UP..0.55).contains(&b) {
        return;
    }
    let (from, to) = (s.geo.x0 + 4.0, s.geo.x1() - 4.0);
    let mid = road.at(s, road.puddle);
    let falls = ei(seg(b, -0.2, 0.0));
    let turn = 0.5 * dmath::PI * falls;
    let fades = 1.0 - seg(b, 0.02, 0.5);
    let crest = |i: usize| {
        let x = lerp(from, to, i as f64 / N as f64);
        let off = (x - mid.0).abs();
        let up_now = eo(seg(b, UP + 0.0002 * off, UP + 0.12 + 0.0002 * off));
        let jag =
            0.8 + 0.2 * wave(0.0062 * x + 0.13 * f64::from(seed % 5) + 0.25 * side).abs() + 0.05 * dice(seed, i as u64);
        let high = WALL * (1.0 - 0.42 * (off / 420.0).min(1.0)) * jag * up_now;
        (x, lerp(high, 128.0 * up_now, falls))
    };
    let base = mid.1 + side * 40.0;
    // (a point of it: how far up it, 0 to 1)
    let point = |i: usize, u: f64| {
        let (x, long) = crest(i);
        let (out, high) = (dmath::sin(turn) * long * u, dmath::cos(turn) * long * u);
        (x, base + side * (out + 26.0 * eo(seg(b, 0.0, 0.5))), high + 3.0)
    };
    let strip = |a: f64, z: f64| -> Vec<P3> {
        let mut pts: Vec<P3> = (0..=N).map(|i| point(i, a)).collect();
        pts.extend((0..=N).rev().map(|i| point(i, z)));
        pts
    };
    let at = (mid.0, base, 20.0);
    let mut panes = vec![
        (strip(0.0, 0.96), WATER, 0.42 * fades),
        (strip(0.0, 0.3), DEEP, 0.4 * fades),
    ];
    // (the jets it is made of, thick below and thin above, away from the wheels)
    for i in 0..13usize {
        let u = |k: u64| dice(seed, 80 + 5 * i as u64 + k);
        let foot = 1 + 2 * i.min(11);
        let leans = if point(foot, 0.0).0 < mid.0 { -1.0 } else { 1.0 };
        let (low, high) = (0.05 + 0.2 * u(1), 0.62 + 0.3 * u(2));
        let (a, z) = (point(foot, low), point(foot, high));
        panes.push((
            vec![
                (a.0 - 6.0, a.1, a.2),
                (a.0 + 6.0, a.1, a.2),
                (z.0 + 9.0 * leans, z.1, z.2),
            ],
            FOAM,
            0.6 * fades * (1.0 - 0.7 * falls),
        ));
    }
    fx.air(
        at,
        What::Panes(Panes {
            edge: strip(0.0, 0.96),
            panes,
            glint: 0.0,
        }),
    );
    // foam on its crest: one white band with curling tips, all of them away from the wheels, and pale blue under it
    let melts = 1.0 - ei(seg(b, 0.06, 0.46));
    if melts > 0.04 {
        let spread = lerp(1.0, 1.5, falls) * melts;
        let mut t = Tool::new(Place::facing((mid.0, base + 40.0, 40.0), 0.0));
        let on = |x: f64, v: f64| {
            let k = ((x - from) / (to - from) * N as f64).clamp(0.0, N as f64 - 0.001);
            let (p, q) = (point(k as usize, 0.97), point(k as usize + 1, 0.97));
            let c = between(p, q, k.fract());
            (x, c.1, c.2 + v * spread * seg(c.2, -20.0, 60.0).max(falls))
        };
        for (deep, col) in [(16.0, mix(WATER, FOAM, 0.55)), (0.0, FOAM)] {
            let mut pts = Vec::new();
            const TIPS: usize = 13;
            let wide = (to - from) / TIPS as f64;
            for i in 0..TIPS {
                let x = from + wide * i as f64;
                let way = if x + 0.5 * wide < mid.0 { -1.0 } else { 1.0 };
                let high = 22.0 + 20.0 * dice(seed, 50 + i as u64) + 5.0 * wave(1.5 * b + 0.3 * i as f64);
                // (a tip that leans over and curls)
                let mut tip = [
                    (0.0, 0.1),
                    (0.3, 0.72),
                    (0.62, 1.0),
                    (0.96, 0.92),
                    (1.12, 0.62),
                    (0.84, 0.66),
                    (0.86, 0.3),
                ];
                if way < 0.0 {
                    tip.reverse();
                    tip = tip.map(|(u, v)| (1.0 - u, v));
                }
                pts.extend(tip.map(|(u, v)| on((x + u * wide).clamp(from, to), v * high - deep)));
            }
            for i in (0..=TIPS).rev() {
                let x = from + wide * i as f64;
                pts.push(on(x, -13.0 - 9.0 * dice(seed, 90 + i as u64) - deep));
            }
            t.side(&pts, col);
        }
        fx.tool(t);
    }
    if b < 0.0 {
        for i in 0..12usize {
            let c = point(2 * i + 1, 1.0);
            let hangs = eo(seg(b, UP, UP + 0.3)) * (24.0 + 40.0 * dice(seed, 300 + i as u64)) * (1.0 - falls);
            super::umbrella::drop(
                fx,
                (c.0, c.1, c.2 + hangs),
                (0.0, 0.0, 1.0),
                4.0 + 3.0 * dice(seed, 330 + i as u64),
            );
        }
    }
    if b >= 0.0 {
        let age = b * s.beat;
        for i in 0..7u32 {
            let x = lerp(from + 30.0, to - 30.0, f64::from(i) / 6.0);
            let foot = (x, mid.1 + side * Geo::SQ);
            if fx.over_boards(foot) {
                let one = seed * 11 + i + if side > 0.0 { 40 } else { 0 };
                fx.splash(up(foot, 8.0), age, 0.7, 5, 270.0, WATER, one.into());
                fx.puff(
                    up((foot.0, foot.1 + 34.0 * side), 16.0),
                    34.0,
                    FOAM,
                    seg(b, 0.0, 0.7),
                    one.into(),
                );
            }
        }
    }
}

/// Whoever the wave gets, and what drips off it.
fn wets(fx: &mut Fx, s: &Scene, p: &Played, road: &Road, b: f64) {
    let y = road.at(s, 0.0).1;
    for (i, &v) in p.told("wave").iter().flat_map(|t| &t.who).enumerate() {
        let foot = s.foot(v);
        if b < 0.0 || !s.there(v) {
            continue;
        }
        let (at, way) = s.side(v, (foot.0, y));
        fx.blow(at, Some(way), COBALT, 1.2, b * s.beat, u64::from(p.sn) + i as u64);
        for k in 0..4u32 {
            let from = 0.55 + 0.32 * f64::from(k);
            if let Some(u) = after(b, from, 0.4) {
                let x = [-24.0, 18.0, -6.0, 28.0][k as usize];
                super::umbrella::drop(
                    fx,
                    (foot.0 + x, foot.1 + 34.0, lerp(38.0, 2.0, ei(u))),
                    (0.0, 0.0, -1.0),
                    5.0,
                );
            }
        }
    }
}

/// The gentleman: the umbrella goes up for the cab, and opens over his head just before the splash. He stays dry.
fn dry(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (x, y, h) = s.top(p.who);
    let room = headroom(s, (x, y, 0.0));
    let hails = there(b, -3.7, -1.0, 0.3);
    if b < -1.0 {
        let top = (h + 34.0).min(room - 60.0);
        let at = (x + 34.0, y + 20.0, lerp(MID, top, spring(seg(b, -3.7, -3.2))));
        Umbrella::upright(
            at,
            0.3 + 0.3 * wave(b) * there(b, -3.3, -1.6, 0.3),
            eo(2.0 * hails).min(1.0),
            0.0,
        )
        .draw(fx);
        return;
    }
    let open = spring(seg(b, -0.75, -0.35)) * (1.0 - ei(seg(b, 1.5, 1.8)));
    let k = eo(seg(b, -1.0, -0.8)) * (1.0 - ei(seg(b, 1.9, 2.2)));
    let at = (x + 6.0, y + 24.0, (h - 2.0).min(room - 40.0));
    Umbrella::upright(at, 0.08 * wave(0.5 * b), 0.82 * k, open).draw(fx);
    // it only patters on it
    for i in 0..5u32 {
        let start = 0.02 + 0.13 * f64::from(i);
        if let Some(u) = after(b, start, 0.42) {
            let dx = (f64::from(i) - 2.0) * 30.0;
            let fly = Throw::new((x + dx, y + 26.0, at.2 + 40.0), (x + 2.3 * dx, y + 40.0, 6.0), 26.0);
            super::umbrella::drop(fx, fly.at(u), fly.way(u), 5.5);
        }
    }
}

/// The boards the wave came down on are wet for a round.
pub fn wet(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let k = eo(seg(b, 0.0, 0.3)) * (1.0 - seg(b, it.goes - 1.5, it.goes + 0.5));
    if k <= 0.0 {
        return;
    }
    for (i, &q) in it.came.sq.iter().enumerate() {
        let (x, y) = s.at(q);
        for n in 0..3u64 {
            let d = |m: u64| dice(it.id * 31 + i as u32, 10 * n + m);
            let c = (x + 56.0 * (d(1) - 0.5), y + 60.0 * (d(2) - 0.5));
            let (rx, ry) = (
                (18.0 + 20.0 * d(3)) * (0.5 + 0.5 * k),
                (10.0 + 9.0 * d(4)) * (0.5 + 0.5 * k),
            );
            fx.floor().ellipse(c, rx, ry, DEEP, 0.4 * k);
            fx.light().line(
                (c.0 - 0.5 * rx, c.1 - 0.3 * ry),
                (c.0 + 0.2 * rx, c.1 - 0.3 * ry),
                4.0,
                WATER,
                0.45 * k,
            );
        }
    }
}
