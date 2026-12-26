//! INTERMISSION: the red curtain falls shut before the whole stage, and nobody sees what makes those bumps.

use super::super::prelude::*;
use super::PLANK;

const VELVET: V3 = [206.0, 26.0, 44.0];
const LIT: V3 = [244.0, 74.0, 70.0];
const DEEP: V3 = [122.0, 8.0, 34.0];
const STEEL: V3 = [134.0, 146.0, 170.0];
const RUBBER: V3 = [226.0, 70.0, 40.0];

/// The curtain is shut from here on, still from there on, and it opens.
const SHUT: f64 = -3.0;
const STILL: f64 = -1.0;
const OPENS: f64 = -0.14;
const FOLDS: usize = 4;
const TALLER: f64 = 1.36;
/// The enemies roll out of their heap to where they lie in the end.
const ROLLS: f64 = 0.74;
const LIES: f64 = 1.04;

/// How far shut the curtain is at `b`, 0 to 1.
fn shut(b: f64) -> f64 {
    // (slow off the mark, and quick at the end)
    let close = dmath::pow(seg(b, -3.95, SHUT - 0.13), 1.35);
    close * (1.0 - eo(seg(b, OPENS, 0.3)))
}

/// Where the two halves of the curtain end, how high it is, and what line it hangs on.
struct Cloth {
    outer: f64,
    mid: f64,
    /// How much of the floor's width one sees.
    wide: f64,
    high: f64,
    y: f64,
}

impl Cloth {
    fn of(s: &Scene) -> Cloth {
        let mid = 0.5 * (s.geo.x0 + s.geo.x1());
        let wide = (s.geo.x1() - s.geo.x0).max(0.95 * s.geo.front());
        Cloth {
            outer: 0.5 * wide + 230.0,
            mid,
            wide,
            high: s.geo.front() + 470.0,
            y: s.geo.front() + 34.0,
        }
    }

    /// Whether who stands at floor point `p` is behind it.
    fn before(&self, p: (f64, f64), b: f64) -> bool {
        let side = if p.0 < self.mid { -1.0 } else { 1.0 };
        let ends = self.at(side, 1.0, (self.y - p.1 + 40.0).max(0.0), b).0;
        side * (p.0 - ends) + 34.0 > 0.0
    }

    /// Where the point `u` of its way from its outer end to its inner one hangs, `h` high.
    fn at(&self, side: f64, u: f64, h: f64, b: f64) -> P3 {
        // (its foot trails behind its rail, and swings on when that stands)
        let pace = (shut(b + 0.04) - shut(b - 0.12)) / 0.16;
        let after = (b - SHUT).max(0.0);
        let swing = if b < STILL {
            30.0 * dmath::sin(1.1 * dmath::TAU * after) * dmath::exp(-2.8 * after)
        } else {
            0.0
        };
        let foot = 1.0 - h / self.high;
        let shake = shake(b) * 9.0 * wave(9.0 * b + 0.9 * u);
        let x = self.outer * (1.0 - shut(b) * u) + 34.0 * foot * pace * u;
        (self.mid + side * x.max(0.0) + foot * (swing + shake), self.y, h)
    }
}

/// How hard the cloth shakes: at each blow behind it.
fn shake(b: f64) -> f64 {
    if b >= STILL - 0.05 {
        return 0.0;
    }
    BUMPS
        .iter()
        .map(|u| hop(b, u.at - 0.04, u.at + 0.4))
        .fold(0.0, f64::max)
}

/// One of the things that push into the curtain: when, for how long, and where: over the stage's width, and up the cloth.
struct Bump {
    at: f64,
    lasts: f64,
    x: f64,
    h: f64,
    what: What,
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    Ball,
    Anvil,
    Horse,
    Tiny,
}

const BUMPS: [Bump; 4] = [
    Bump {
        at: -2.0,
        lasts: 0.62,
        x: 0.24,
        h: 0.62,
        what: What::Ball,
    },
    Bump {
        at: -1.75,
        lasts: 0.5,
        x: 0.76,
        h: 0.5,
        what: What::Anvil,
    },
    Bump {
        at: -1.5,
        lasts: 0.46,
        x: 0.47,
        h: 0.34,
        what: What::Horse,
    },
    Bump {
        at: -0.54,
        lasts: 0.24,
        x: 0.6,
        h: 0.3,
        what: What::Tiny,
    },
];

/// The outline of an anvil 160 wide, its middle at (0, 0).
const ANVIL: [(f64, f64); 14] = [
    (-46.0, 62.0),
    (82.0, 62.0),
    (82.0, 30.0),
    (40.0, 22.0),
    (24.0, -6.0),
    (50.0, -36.0),
    (58.0, -62.0),
    (-46.0, -62.0),
    (-38.0, -36.0),
    (-12.0, -6.0),
    (-24.0, 20.0),
    (-62.0, 32.0),
    (-98.0, 54.0),
    (-70.0, 58.0),
];

/// The outline of a horse's head on its neck, looking left.
const HORSE: [(f64, f64); 27] = [
    (64.0, -100.0),
    (88.0, -58.0),
    (78.0, -44.0),
    (96.0, -14.0),
    (82.0, -2.0),
    (92.0, 28.0),
    (74.0, 38.0),
    (76.0, 66.0),
    (54.0, 74.0),
    (46.0, 92.0),
    (40.0, 128.0),
    (18.0, 98.0),
    (2.0, 124.0),
    (-8.0, 88.0),
    (-34.0, 62.0),
    (-66.0, 22.0),
    (-96.0, -10.0),
    (-104.0, -32.0),
    (-92.0, -50.0),
    (-74.0, -52.0),
    (-62.0, -44.0),
    (-38.0, -28.0),
    (-10.0, -20.0),
    (4.0, -30.0),
    (0.0, -56.0),
    (-14.0, -82.0),
    (-26.0, -100.0),
];

fn bump(fx: &mut Fx, s: &Scene, c: &Cloth, m: &Bump, b: f64) {
    let u = (b - m.at) / m.lasts;
    if !(-0.1..1.0).contains(&u) {
        return;
    }
    // (it is there with the beat, and slides back slower)
    let k = eo(seg(u, -0.1, 0.06)) * (1.0 + 0.1 * hop(u, 0.0, 0.3)) * (1.0 - ei(seg(u, 0.62, 1.0)));
    if k < 0.05 {
        return;
    }
    let big = (c.wide / 540.0).clamp(0.85, 1.6);
    let (x, h) = (c.mid + (m.x - 0.5) * c.wide, m.h * (s.geo.front() + 60.0));
    let line: Vec<(f64, f64)> = match m.what {
        What::Ball | What::Tiny => {
            let r = if m.what == What::Ball { 66.0 } else { 27.0 };
            let at = |i: u32| polar((0.0, 0.0), f64::from(i) * dmath::TAU / 20.0, r);
            (0..20).map(at).collect()
        }
        What::Anvil => ANVIL.to_vec(),
        What::Horse => HORSE.to_vec(),
    };
    let lean = match m.what {
        What::Anvil => -0.22,
        What::Horse => 0.1 * wave(3.0 * u),
        _ => 0.0,
    };
    let at = |(u, v): (f64, f64), size: f64, by: (f64, f64)| {
        let size = size * k * big;
        let (sn, cs) = (dmath::sin(lean), dmath::cos(lean));
        let (u, v) = (size * (u * cs + v * sn), size * (v * cs - u * sn));
        // (one looks down on the cloth: what is to look as high as it is wide must be higher)
        (x + u + by.0, c.y, h + TALLER * v + by.1)
    };
    let shape = |size: f64, by: (f64, f64)| line.iter().map(|&p| at(p, size, by)).collect::<Vec<_>>();
    let mut t = Tool::new(Place::facing((x, c.y + 340.0, 0.0), 0.0));
    // the cloth is drawn tight round it: a shadow under it, and light on it from above on the left
    let near = if m.what == What::Tiny { 0.5 } else { 1.0 };
    t.side(&shape(1.1, (9.0 * near * k, -15.0 * near * k)), DEEP).flat();
    t.side(&shape(1.0, (0.0, 0.0)), mix(VELVET, DEEP, 0.45));
    t.side(&shape(0.86, (-3.0 * near * k, 6.0 * near * k)), mix(VELVET, DEEP, 0.12))
        .flat();
    if matches!(m.what, What::Ball | What::Tiny) {
        t.side(&shape(0.42, (-22.0 * near * k, 34.0 * near * k)), LIT).flat();
    }
    if m.what == What::Horse {
        for (p, r) in [((-14.0, 46.0), 8.0), ((-82.0, -20.0), 6.0)] {
            let round: Vec<P3> = (0..8)
                .map(|i| polar(p, f64::from(i) * dmath::TAU / 8.0, r))
                .map(|p| at(p, 1.0, (0.0, 0.0)))
                .collect();
            t.side(&round, DEEP);
        }
    }
    fx.tool(t);
}

fn curtain(fx: &mut Fx, c: &Cloth, b: f64) {
    if shut(b) < 0.02 {
        return;
    }
    for side in [-1.0, 1.0] {
        let mut t = Tool::new(Place::facing((c.mid, c.y + 300.0, 0.0), 0.0));
        let strip = |t: &mut Tool, u0: f64, u1: f64, (h0, h1): (f64, f64), col: V3| {
            let pts = [
                c.at(side, u0, h0, b),
                c.at(side, u0, h1, b),
                c.at(side, u1, h1, b),
                c.at(side, u1, h0, b),
            ];
            t.side(&pts, col);
        };
        let wide = 1.0 / FOLDS as f64;
        let mid = mix(VELVET, DEEP, 0.36);
        for i in 0..FOLDS {
            let u = |k: f64| (i as f64 + k) * wide;
            // (the light comes from the left on both halves)
            let tones = [
                (0.0, 0.2, mid),
                (0.2, 0.62, VELVET),
                (0.32, 0.46, LIT),
                (0.62, 0.84, mid),
                (0.84, 1.0, DEEP),
            ];
            for (a, z, col) in tones {
                let (a, z) = if side < 0.0 { (a, z) } else { (1.0 - z, 1.0 - a) };
                strip(&mut t, u(a), u(z), (34.0, c.high), col);
            }
            // the fringe
            for j in 0..5 {
                let (a, z) = (u(f64::from(j) / 5.0), u(f64::from(j + 1) / 5.0));
                let col = if j % 2 == 0 {
                    GOLD
                } else {
                    mix(GOLD, [150.0, 74.0, 10.0], 0.5)
                };
                let (l, r) = (c.at(side, a, 34.0, b), c.at(side, z, 34.0, b));
                let (l2, r2) = (c.at(side, a, 7.0, b), c.at(side, z, 7.0, b));
                let tip = c.at(side, 0.5 * (a + z), 0.0, b);
                t.side(&[l, r, r2, tip, l2], col);
            }
        }
        for (h0, h1, col) in [(34.0, 50.0, GOLD), (44.0, 50.0, mix(GOLD, WHITE, 0.55))] {
            let (p, q) = (c.at(side, 0.0, h0, b), c.at(side, 1.0, h0, b));
            let (r, v) = (c.at(side, 1.0, h1, b), c.at(side, 0.0, h1, b));
            t.side(&[p, q, r, v], col);
        }
        // its inner hem
        strip(&mut t, 0.978, 1.0, (50.0, c.high), GOLD);
        fx.tool(t);
    }
}

/// Where the `i`th of `n` enemies lies in the heap: from its middle, how high, and how it is turned.
fn heaped(i: usize, n: usize) -> ((f64, f64), f64, f64) {
    match (n, i) {
        (1, _) => ((0.0, 0.0), 0.0, 168.0),
        (2, 0) => ((-30.0, 0.0), 0.0, 196.0),
        (2, _) => ((24.0, 4.0), 56.0, 128.0),
        (3, 0) => ((-42.0, 0.0), 0.0, 170.0),
        (3, 1) => ((44.0, 0.0), 0.0, 100.0),
        (3, _) => ((2.0, 4.0), 66.0, 204.0),
        (_, 0) => ((-46.0, -6.0), 0.0, 200.0),
        (_, 1) => ((46.0, -6.0), 0.0, 96.0),
        (_, 2) => ((0.0, 40.0), 0.0, 172.0),
        _ => ((0.0, 2.0), 72.0, 140.0),
    }
}

/// How far they have rolled out of the heap.
fn rolled(b: f64) -> f64 {
    let u = seg(b, ROLLS, LIES);
    u * u * (3.0 - 2.0 * u)
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let c = Cloth::of(s);
    let foot = s.foot(who);
    if (-4.0..=0.3).contains(&b) && c.before(foot, b) {
        return Body {
            bar: 0.0,
            ring: 0.0,
            ..Body::SAME
        };
    }
    if who == p.who {
        // it hums a tune, and looks the other way
        let calm = there(b, 0.3, 1.3, 0.12);
        return Body {
            roll: 9.0 * calm * wave(1.6 * b),
            by: (0.0, 0.0, 9.0 * calm * wave(1.6 * b).abs()),
            ..Body::SAME
        };
    }
    let Some(t) = p.told("heap") else { return Body::SAME };
    let Some(i) = t.who.iter().position(|v| *v == who) else {
        return Body::SAME;
    };
    if !(-1.5..LIES).contains(&b) {
        return Body::SAME;
    }
    let Some(&mid) = t.sq.first() else { return Body::SAME };
    let mid = s.at(mid);
    let ((dx, dy), h, lies) = heaped(i, t.who.len());
    let u = rolled(b);
    // (a last kick, and the heap settles)
    let sag = spring(seg(b, 0.0, 0.6));
    let (x, y) = (mid.0 + dx - foot.0, mid.1 + dy - foot.1);
    let way = if x > 0.0 { -1.0 } else { 1.0 };
    let turns = (dmath::hypot(x, y) / (2.0 * dmath::PI * 42.0)).round();
    Body {
        by: (x * (1.0 - u), y * (1.0 - u), h * (1.0 - ei(seg(b, ROLLS, ROLLS + 0.2)))),
        roll: lerp(lies, way * 360.0 * turns.max(if lies > 180.0 { 1.0 } else { 0.0 }), u)
            + 5.0 * wave(3.0 * b + i as f64) * there(b, 0.0, ROLLS, 0.2),
        squash: (1.0 + 0.1 * (1.0 - sag), 1.0 - 0.14 * (1.0 - sag)),
        bar: seg(b, 0.06, 0.2),
        ring: u,
        ..Body::SAME
    }
}

/// A plunger, its cup at `at`, tipped by `lean`; its cup is as flat as `press`.
fn plunger(fx: &mut Fx, at: P3, lean: f64, press: f64) {
    let mut t = Tool::new(Place::facing(at, lean));
    let (w, h) = (25.0 * (1.0 + 0.3 * press), 26.0 * (1.0 - 0.45 * press));
    t.rod((0.0, h), (0.0, h + 62.0), 5.5, PLANK);
    t.dot((0.0, h + 62.0), 7.5, mix(PLANK, WHITE, 0.3));
    let cup = [
        (-w, 0.0),
        (-w * 0.96, h * 0.4),
        (-w * 0.62, h * 0.85),
        (0.0, h * 1.05),
        (w * 0.62, h * 0.85),
        (w * 0.96, h * 0.4),
        (w, 0.0),
    ];
    t.slab(&cup, RUBBER);
    t.slab(
        &[(-w * 1.1, -4.0), (-w * 1.1, 4.0), (w * 1.1, 4.0), (w * 1.1, -4.0)],
        mix(RUBBER, [80.0, 0.0, 20.0], 0.4),
    );
    t.rod(
        (-w * 0.55, h * 0.45),
        (-w * 0.3, h * 0.75),
        3.0,
        mix(RUBBER, WHITE, 0.6),
    );
    fx.tool(t);
}

/// What it did it with goes behind its back: a big hammer, that slips once.
fn hammer(fx: &mut Fx, s: &Scene, me: usize, b: f64, side: f64) {
    if !(OPENS..1.5).contains(&b) {
        return;
    }
    let foot = s.foot(me);
    let hides = eo(seg(b, 0.12, 0.34));
    let slips = hop(b, 0.62, 0.86);
    let gone = ei(seg(b, 1.1, 1.4));
    // (first beside it in plain sight, then behind it with its head over the shoulder)
    let x = foot.0 + side * lerp(66.0, 24.0 + 16.0 * slips, hides);
    let y = foot.1 + lerp(12.0, -30.0, hides);
    let h = lerp(20.0, 30.0 - 26.0 * slips - 90.0 * gone, hides);
    let mut t = Tool::new(Place::facing((x, y, h), side * lerp(0.1, 0.34 + 0.3 * slips, hides)));
    t.rod((0.0, -10.0), (0.0, 84.0), 6.0, PLANK);
    t.slab(&[(-40.0, 72.0), (-40.0, 116.0), (40.0, 116.0), (40.0, 72.0)], STEEL);
    t.slab(
        &[(-40.0, 100.0), (-40.0, 116.0), (40.0, 116.0), (40.0, 100.0)],
        mix(STEEL, WHITE, 0.55),
    );
    for x in [-40.0, 30.0] {
        t.slab(
            &[(x, 68.0), (x, 120.0), (x + 10.0, 120.0), (x + 10.0, 68.0)],
            mix(STEEL, [40.0, 40.0, 80.0], 0.4),
        );
    }
    fx.tool(t);
}

pub fn intermission(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let c = Cloth::of(s);
    curtain(fx, &c, b);
    for m in &BUMPS {
        bump(fx, s, &c, m, b);
    }
    let seed = u64::from(p.sn) * 131;
    let Some(t) = p.told("heap") else { return };
    let Some(&mid) = t.sq.first() else { return };
    let mid = s.at(mid);
    let mine = s.foot(p.who);
    hammer(fx, s, p.who, b, if mid.0 >= mine.0 { 1.0 } else { -1.0 });
    if b < OPENS {
        return;
    }
    // what lay on the floor behind it flies up as it opens
    for i in 0..10u64 {
        let way = dice(p.sn, i) * dmath::TAU;
        let far = 60.0 + 80.0 * dice(p.sn, i + 20);
        let u = seg(b, 0.02 * i as f64 - 0.1, 0.7 + 0.03 * i as f64);
        let (x, y) = polar(mid, way, far * (0.7 + 0.5 * eo(u)));
        fx.puff((x, y, 14.0 + 30.0 * u), 46.0, [226.0, 206.0, 196.0], u, seed + i);
    }
    // the anvil lies there too, on its side, until the heap falls apart
    let away = if mid.0 >= mine.0 { 1.0 } else { -1.0 };
    if b < 1.3 {
        let u = seg(b, 1.0, 1.3);
        let wide = if t.who.len() > 1 { 118.0 } else { 88.0 };
        let mut t = Tool::sized(
            Place::facing((mid.0 - away * wide, mid.1 + 26.0, 24.0 - 80.0 * ei(u)), -0.5 * away),
            0.56,
        );
        t.slab(&ANVIL, STEEL);
        t.slab(
            &[(-70.0, 58.0), (-46.0, 62.0), (82.0, 62.0), (82.0, 48.0), (-84.0, 48.0)],
            mix(STEEL, WHITE, 0.5),
        );
        fx.tool(t);
    }
    // on top the plunger, which lets go in the end
    let n = t.who.len();
    let Some(&top) = t.who.iter().last() else { return };
    let flies = seg(b, 1.12, 1.72);
    if b < 1.8 {
        let (x, y, h) = s.top(top);
        let sways = 0.32 * wave(2.2 * b) * dmath::exp(-1.6 * b.max(0.0)) + 0.12;
        if flies <= 0.0 {
            let pull = hop(b, 1.0, 1.24);
            plunger(fx, (x, y + 2.0, h - 5.0), sways, 0.5 - 0.8 * pull);
        } else {
            let at = (
                x + 74.0 * away * flies,
                y + 20.0,
                h - 5.0 + 170.0 * flies - (170.0 + h) * flies * flies,
            );
            plunger(fx, at, 0.12 + 5.0 * away * flies, 0.0);
            if let Some(u) = after(b, 1.12, 0.3) {
                fx.ring3((x, y, h), 14.0 + 40.0 * eo(u), 6.0 * (1.0 - u), WHITE, 1.0 - u);
            }
        }
    } else if let Some(u) = after(b, 1.8, 0.2) {
        fx.puff(
            (s.top(top).0 + 74.0 * away, s.foot(top).1 + 20.0, 10.0),
            30.0,
            SMOKE,
            u,
            seed,
        );
    }
    if (0.25..1.0).contains(&b) {
        for v in t.who.iter().take(if n > 2 { 1 } else { n }) {
            dizzy(fx, s.top(*v), 0.9 * b, there(b, 0.25, 1.0, 0.2), GOLD);
        }
    }
}
