//! ENGLISH HORN's show ([`Show`]): its four attacks as Bar Fight's page draws them, all of them Boxing's swan of Tuonela
//! and its black water.
//!
//! - Ordinary, The swan (homing, plain hit): black water runs out over the page, and down it glides a swan with her
//!   cygnets, serene above and paddling like mad below. She turns her head away, claps the ball between her wings, and
//!   glides on; each cygnet gives it a peck in passing.
//! - LV2, RIVER OF TUONELA (wave): a dark river flows across the enemy side.
//! - LV3, STILL WATER (trap): a still pool forms under a ball and bursts next turn.
//! - LOW, NEITHER ENGLISH NOR A HORN (crash): a wooden stamp prints what it is not, in pictures: a cup of tea crossed
//!   out, a curled horn crossed out. Then its own black bell takes aim and stamps the ball: a seal with swans round it.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wear, Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(the_swan).marks(damp).hit(SLAP),
    lv2: Act::new(river).marks(river_bed).hit(DUNK),
    lv3: Act::new(still_water).marks(tides).hit(DROP),
    low: Act::new(three_stamps).marks(prints).hit(STAMPED),
    wears: Some(still),
};

/// Her blow: feathers fly, few chips.
const SLAP: Hit = Hit {
    star: 0.7,
    chips: 0.4,
    ..Hit::FULL.in_col(SHEEN)
};

/// The river's: the ball goes under, and water flies.
const DUNK: Hit = Hit {
    star: 0.0,
    chips: 0.3,
    ..Hit::FULL.in_col(SHEEN)
};
/// The still water's: hardly a blow. That comes later.
const DROP: Hit = Hit {
    star: 0.0,
    chips: 0.0,
    dust: 0.0,
    ..Hit::SOFT.in_col(SHEEN)
};

/// The last stamp's.
const STAMPED: Hit = Hit {
    star: 0.0,
    light: 0.35,
    ..Hit::FULL.in_col(STAMP)
};

/// The ink of its stamps: the wine colour of its own side.
const STAMP: Col = hex(0x8f2c66);
const SWAN: Col = hex(0xfafafe);
const SWAN_LO: Col = hex(0xc2cbe6);
const SWAN_DK: Col = hex(0x8d99c0);
const BEAK: Col = hex(0xf28c28);
const BEAK_LO: Col = hex(0xb45a14);
const YOUNG: Col = hex(0xc3c4cf);
const YOUNG_LO: Col = hex(0x8c90a6);
/// The river of the dead, its light and its rim.
const WATER: Col = hex(0x141a31);
const SHEEN: Col = hex(0x9fc0ee);

/// How far a way over the page looks toward the light, which comes from the top left.
fn lit(way: P) -> f64 {
    -0.45 * way.0 - 0.89 * way.1
}

// ---- the swan

/// Half a swan's body seen from above, from its tail to its breast; balls along it and to one side.
const BODY: [P; 6] = [
    (-1.5, 0.0),
    (-1.05, 0.34),
    (-0.4, 0.66),
    (0.25, 0.68),
    (0.76, 0.42),
    (1.0, 0.0),
];
/// A wing folded on its back and the same wing spread, point for point.
const FOLDED: [P; 10] = [
    (0.62, 0.1),
    (0.56, 0.46),
    (0.2, 0.74),
    (-0.3, 0.8),
    (-0.8, 0.66),
    (-1.2, 0.42),
    (-1.62, 0.14),
    (-1.1, 0.12),
    (-0.5, 0.1),
    (0.0, 0.08),
];
const SPREAD: [P; 10] = [
    (0.62, 0.2),
    (0.95, 1.1),
    (0.85, 2.1),
    (0.3, 3.0),
    (-0.05, 2.85),
    (-0.3, 2.5),
    (-0.5, 2.05),
    (-0.62, 1.55),
    (-0.7, 1.0),
    (-0.6, 0.2),
];
/// Her neck as she glides, and turned away with her head held high.
const NECK: [P; 6] = [
    (0.8, 0.0),
    (1.15, 0.26),
    (1.5, 0.26),
    (1.8, 0.0),
    (2.1, -0.12),
    (2.42, 0.0),
];
const ALOOF: [P; 6] = [
    (0.8, 0.0),
    (1.2, 0.0),
    (1.5, 0.22),
    (1.55, 0.62),
    (1.35, 0.98),
    (1.0, 1.24),
];

/// A swan as she is now, seen from above.
struct Swan {
    /// How big: 1 is a body 2.5 balls long.
    k: f64,
    /// How far her wings are open, 0 to 1, and how far they swing forward, to where 1 is together before her breast.
    open: f64,
    clap: f64,
    /// How far she looks away, 0 to 1, and to which side, 1 or -1.
    aloof: f64,
    side: f64,
    /// How high she is over the page.
    h: f64,
}

impl Swan {
    /// Draws her with her middle at `p`, swimming `way`; `now` is what her feet go by.
    fn draw(&self, fx: &mut Fx, p: P, way: f64, now: f64) {
        let k = self.k;
        let q = |x: f64, y: f64| off(p, way, k * x, k * y);
        paddle(fx, p, way, k, now, self.h - 0.2);
        let mut t = Tool::new(Place::page(self.h));
        // the tail, the body, its shaded half
        t.slab(
            &[
                q(-1.1, 0.3),
                q(-1.95, 0.24),
                q(-1.75, 0.0),
                q(-1.95, -0.24),
                q(-1.1, -0.3),
            ],
            SWAN_LO,
        );
        let half = |side: f64| -> Vec<P> { smooth(&BODY, 3).iter().map(|b| q(b.0, side * b.1)).collect() };
        let mut body = half(1.0);
        body.extend(half(-1.0).into_iter().rev());
        t.slab(&body, SWAN);
        for side in [-1.0, 1.0] {
            if lit(polar((0.0, 0.0), way + side * PI / 2.0, 1.0)) < 0.0 {
                t.slab(&half(side), mix(SWAN, SWAN_LO, 0.55)).flat();
            }
        }
        for side in [-1.0, 1.0] {
            self.wing(&mut t, &q, side, way);
        }
        self.neck(&mut t, &q, way);
        fx.tool(t);
    }

    /// Where the point `x` of a wing folded and `y` of it spread is now, before it is turned to her way.
    fn feather(&self, folded: P, spread: P) -> P {
        let (x, y) = along(folded, spread, self.open);
        // it swings about the shoulder, its tip furthest
        let (dx, dy) = (x - 0.45, y - 0.2);
        let a = self.clap * self.open * (0.42 + 0.33 * dy.max(0.0));
        (0.45 + dx * cos(a) + dy * sin(a), 0.2 + dy * cos(a) - dx * sin(a))
    }

    fn wing(&self, t: &mut Tool, q: &impl Fn(f64, f64) -> P, side: f64, way: f64) {
        let at = |i: usize| self.feather(FOLDED[i], SPREAD[i]);
        let on = |p: P| q(p.0, side * p.1);
        let pts: Vec<P> = (0..10).map(|i| on(at(i))).collect();
        let bright = lit(polar((0.0, 0.0), way + side * PI / 2.0, 1.0)) > 0.0;
        let col = if bright { SWAN } else { mix(SWAN, SWAN_LO, 0.45) };
        t.slab(&pts, col);
        // its quills: from its arm to the tips behind
        for i in 4..9 {
            let arm = along(at(1), at(2), 0.22 * (8 - i) as f64);
            let tip = at(i);
            t.taper(
                &[on(along(arm, tip, 0.35)), on(along(arm, tip, 0.96))],
                0.035 * self.k,
                0.05 * self.k,
                SWAN_DK,
            )
            .flat();
        }
        t.taper(&[on(at(0)), on(at(1)), on(at(2))], 0.07 * self.k, 0.07 * self.k, WHITE)
            .flat();
    }

    fn neck(&self, t: &mut Tool, q: &impl Fn(f64, f64) -> P, way: f64) {
        let k = self.k;
        let away = |p: P| (p.0, self.side * p.1);
        let line: Vec<P> = (0..6).map(|i| along(NECK[i], away(ALOOF[i]), self.aloof)).collect();
        let line: Vec<P> = smooth(&line, 4).iter().map(|p| q(p.0, p.1)).collect();
        t.taper(&line, 0.27 * k, 0.18 * k, SWAN);
        let shade: Vec<P> = line.iter().map(|p| (p.0 + 0.05 * k, p.1 + 0.09 * k)).collect();
        t.taper(&shade, 0.13 * k, 0.07 * k, mix(SWAN, SWAN_LO, 0.6)).flat();
        let n = line.len();
        let looks = turn(
            angle(line[n - 2], line[n - 1]),
            way + 2.4 * self.side,
            0.35 * self.aloof,
        );
        head(t, line[n - 1], looks, k, [SWAN, BEAK, BEAK_LO]);
    }
}

/// A swan's head from above at `p`, looking `way`: the black round her eyes, the beak and the knob on it.
fn head(t: &mut Tool, p: P, way: f64, k: f64, cols: [Col; 3]) {
    let h = |x: f64, y: f64| off(p, way, k * x, k * y);
    t.slab(
        &[
            h(0.3, 0.17),
            h(0.66, 0.15),
            h(1.0, 0.1),
            h(1.1, 0.0),
            h(1.0, -0.1),
            h(0.66, -0.15),
            h(0.3, -0.17),
        ],
        cols[1],
    );
    t.slab(
        &[h(0.3, 0.0), h(1.08, 0.0), h(1.0, 0.1), h(0.66, 0.15), h(0.3, 0.17)],
        cols[2],
    )
    .flat();
    t.slab(
        &[
            h(-0.3, 0.16),
            h(-0.02, 0.29),
            h(0.26, 0.23),
            h(0.42, 0.1),
            h(0.42, -0.1),
            h(0.26, -0.23),
            h(-0.02, -0.29),
            h(-0.3, -0.16),
        ],
        cols[0],
    );
    for side in [-1.0, 1.0] {
        t.slab(
            &[
                h(0.06, side * 0.17),
                h(0.2, side * 0.26),
                h(0.48, side * 0.14),
                h(0.44, side * 0.04),
            ],
            INK,
        )
        .flat();
    }
    t.dot(h(0.42, 0.0), 0.1 * k, INK).flat();
}

/// What nobody sees of a swan: her two orange feet going like mad beside her, and the foam they beat up behind.
fn paddle(fx: &mut Fx, p: P, way: f64, k: f64, now: f64, h: f64) {
    let q = |x: f64, y: f64| off(p, way, k * x, k * y);
    let mut t = Tool::new(Place::page(h));
    for side in [-1.0, 1.0] {
        let stroke = sin(34.0 * now + if side > 0.0 { PI } else { 0.0 });
        let f = (-0.45 + 0.5 * stroke, side * 1.0);
        let toe = |x: f64, y: f64| q(f.0 + x, f.1 + side * y);
        t.taper(&[q(-0.35, side * 0.5), q(f.0, f.1)], 0.09 * k, 0.08 * k, BEAK_LO);
        t.slab(
            &[
                toe(0.12, 0.0),
                toe(-0.3, 0.3),
                toe(-0.24, 0.08),
                toe(-0.44, 0.02),
                toe(-0.24, -0.1),
                toe(-0.34, -0.26),
            ],
            BEAK,
        );
    }
    fx.tool(t);
    for i in 0..7u64 {
        let u = (now * 2.4 + i as f64 / 7.0).fract();
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = q(-1.0 - 1.5 * u, side * (0.75 + 0.5 * u + 0.12 * rnd2(i, 3)));
        fx.paper()
            .disc(at, 0.17 * k * bump(u.min(0.999)) + 0.02, WHITE, 0.9 * (1.0 - u));
    }
}

/// One of her young: grey, all fluff, its feet too big for it. `peck` throws its head forward.
fn cygnet(fx: &mut Fx, p: P, way: f64, k: f64, peck: f64, now: f64, h: f64) {
    paddle(fx, p, way, 0.55 * k, 1.35 * now, h - 0.2);
    let q = |x: f64, y: f64| off(p, way, k * x, k * y);
    let mut t = Tool::new(Place::page(h));
    let round = |c: P, rx: f64, ry: f64, n: u32| -> Vec<P> {
        (0..n)
            .map(|i| {
                let a = f64::from(i) * TAU / f64::from(n);
                let fluff = if i % 2 == 0 { 1.06 } else { 0.94 };
                q(c.0 + rx * fluff * cos(a), c.1 + ry * fluff * sin(a))
            })
            .collect()
    };
    t.slab(&round((-0.1, 0.0), 0.62, 0.48, 14), YOUNG);
    for side in [-1.0, 1.0] {
        t.slab(
            &[
                q(0.2, side * 0.2),
                q(0.0, side * 0.5),
                q(-0.55, side * 0.3),
                q(-0.3, side * 0.12),
            ],
            YOUNG_LO,
        )
        .flat();
    }
    let on = 0.55 + 0.55 * peck;
    t.taper(&[q(0.3, 0.0), q(on, 0.0)], 0.2 * k, 0.18 * k, YOUNG);
    head(&mut t, q(on, 0.0), way, 0.78 * k, [YOUNG, hex(0x5a5c70), hex(0x3e4054)]);
    fx.tool(t);
}

// ---- her water

/// Black water along the line `pts`, `w` wide, `a` of it there: a pale rim, its light in chevrons that run with it.
fn water(fx: &mut Fx, pts: &[P], w: f64, a: f64, now: f64) {
    if pts.len() < 2 || a <= 0.02 || w <= 0.05 {
        return;
    }
    let long: f64 = pts.windows(2).map(|p| dist(p[0], p[1])).sum();
    let mut pen = fx.paper();
    pen.stroke(pts, w + 0.34, w + 0.34, mix(SHEEN, WATER, 0.35), 0.55 * a)
        .stroke(pts, w + 0.12, w + 0.12, WHITE, 0.75 * a)
        .stroke(pts, w, w, WATER, 0.96 * a);
    let step = 1.7;
    let n = (long / step) as u32 + 1;
    for i in 0..n {
        let on = (f64::from(i) + (1.1 * now).fract()) * step;
        let ends = seg(on, 0.0, 1.0) * seg(long - on, 0.2, 1.2);
        if ends <= 0.0 {
            continue;
        }
        let (p, way) = along_path(pts, on / long);
        for side in [-1.0, 1.0] {
            pen.line(p, off(p, way, -0.5, side * 0.36 * w), 0.09, SHEEN, 0.75 * a * ends);
        }
    }
}

/// A white feather, `k` its size, turned by `turn` and tilted by `tilt` as it swings.
fn feather(fx: &mut Fx, at: P3, turn: f64, tilt: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k * tilt));
    t.slab(
        &[
            (-0.5, 0.0),
            (-0.2, 0.2),
            (0.25, 0.2),
            (0.55, 0.0),
            (0.2, -0.16),
            (-0.25, -0.16),
        ],
        SWAN,
    )
    .slab(
        &[(-0.5, 0.0), (0.55, 0.0), (0.2, -0.16), (-0.25, -0.16)],
        mix(SWAN, SWAN_LO, 0.5),
    )
    .flat()
    .taper(&[(-0.8, 0.02), (0.4, 0.0)], 0.035, 0.02, SWAN_DK)
    .flat();
    fx.tool(t);
}

/// `n` feathers beaten up at `c` `age` seconds ago: up in a puff, then down in slow swings; they lie, and are gone.
fn feathers(fx: &mut Fx, c: P, age: f64, n: u64, seed: u64) {
    for i in 0..n {
        let ends = 1.7 + 0.6 * rnd(seed, i);
        if !(0.0..ends).contains(&age) {
            continue;
        }
        let an = (i as f64 + 0.7 * rnd(seed, 20 + i)) * TAU / n as f64;
        let far = (1.7 + 1.9 * rnd(seed, 40 + i)) * eo(seg(age, 0.0, 0.35));
        let high = 2.2 + 1.6 * rnd(seed, 60 + i);
        let fall = seg(age, 0.22, 1.25 + 0.3 * rnd(seed, 80 + i));
        let h = high * eo(seg(age, 0.0, 0.22)) * (1.0 - fall);
        let swing = sin(6.5 * age + 6.0 * rnd(seed, 100 + i)) * (1.0 - fall);
        let p = polar(c, an, far);
        let k = 0.95 * (1.0 - ei(seg(age, ends - 0.25, ends)));
        feather(
            fx,
            up((p.0 + 0.75 * swing, p.1), LOW + h),
            0.9 * rnd2(seed, 120 + i) + 0.7 * swing,
            0.45 + 0.5 * swing.abs().max(1.0 - fall * 0.4),
            k,
        );
    }
}

// ---- The swan

/// Her way: from under the shooter down the path to where she can reach the ball, then round it and off. With it, how
/// far along she stops, and how long it is.
fn her_way(s: &Strike, k: f64) -> Option<(Vec<P>, f64, f64)> {
    let shot = s.shots.first()?;
    let (touch, way) = shot.at(1.0);
    let c = polar(touch, way, 1.0);
    let stops = (shot.len + 1.0 - 3.25 * k).max(0.3);
    let mut pts = vec![s.me];
    let n = (stops / 0.8).ceil().max(2.0) as u32;
    pts.extend((1..=n).map(|i| shot.at(stops * f64::from(i) / f64::from(n) / shot.len.max(0.1)).0));
    let halt: f64 = pts.windows(2).map(|p| dist(p[0], p[1])).sum();
    // she goes round it on the side where nobody lies in her way
    let last = pts[pts.len() - 1];
    let (from, r0) = (angle(c, last), dist(c, last));
    let round = |side: f64| -> Vec<P> {
        (1..=9)
            .map(|i| {
                let u = f64::from(i) / 9.0;
                polar(c, from + side * 1.4 * u, lerp(r0, 3.7, eio(u)) + 0.8 * u * u)
            })
            .collect()
    };
    let room = |side: f64| {
        let near = |p: &P| -> f64 {
            let edge = p.1.min(s.page.1 - p.1).min(3.0);
            (s.foes.iter().filter(|f| dist(f.at, c) > 1.0))
                .map(|f| dist(f.at, *p))
                .fold(edge, f64::min)
        };
        round(side).iter().map(near).fold(f64::MAX, f64::min)
    };
    pts.extend(round(if room(1.0) >= room(-1.0) { 1.0 } else { -1.0 }));
    let long: f64 = pts.windows(2).map(|p| dist(p[0], p[1])).sum();
    Some((pts, halt, long))
}

fn the_swan(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let k = (0.15 * shot.len).clamp(0.7, 0.95);
    let Some((pts, halt, long)) = her_way(s, k) else { return };
    let at = |on: f64| along_path(&pts, (on / long).clamp(0.0, 1.0));
    // one long glide, up to the ball and, after it, on
    let glide = lerp(0.0, halt, eio(s.on(-4.1, -0.9)) * 0.5 + 0.5 * s.on(-3.9, -0.7));
    let on = glide + (long - halt) * eio(s.on(0.5, 3.4));
    // the water runs ahead of her, and dries behind
    let front = (on + 3.4 + 0.6 * s.on(-4.0, -3.0)).min(long) * eo(s.on(-4.0, -3.4));
    let dries = (long - 0.4) * eio(s.on(2.4, 4.4));
    if front > dries + 0.2 {
        let n = ((front - dries) / 0.5).ceil() as u32;
        let line: Vec<P> = (0..=n)
            .map(|i| {
                let d = lerp(dries, front, f64::from(i) / f64::from(n));
                let (p, a) = at(d);
                off(p, a, 0.0, 0.16 * sin(1.7 * d))
            })
            .collect();
        water(fx, &line, 2.1 * k, 1.0, s.now / s.beat);
    }
    // her young come after her, and each has its peck on its own eighth
    let hits = s.blows.first().map(|b| b.at);
    let brood = 2 + (2.0 * rnd(s.seed, 5)) as u32;
    for i in 0..brood {
        let behind = 2.6 * k + 1.25 * f64::from(i) + 0.4;
        let (p, a) = at(on - behind);
        if on - behind < 0.2 {
            continue;
        }
        let pecks = 1.5 + 0.5 * f64::from(i);
        let goes = eio(s.on(pecks - 0.45, pecks - 0.06)) * (1.0 - eio(s.on(pecks + 0.15, pecks + 0.7)));
        let (mut p, mut a) = (p, a);
        if let Some(c) = hits {
            // (it leaves the line for the ball, gives it one, and falls in again)
            let to = polar(c, angle(c, p) + 0.5 - 0.5 * f64::from(i), 2.15);
            p = along(p, to, goes);
            a = turn(a, angle(p, c), goes);
        }
        let peck = bump(s.on(pecks - 0.12, pecks + 0.14));
        cygnet(fx, p, a, 0.92 * k, peck, s.now + 0.37 * f64::from(i), LOW + 0.3);
    }
    // her: turns her head away, opens her wings without haste, draws them back, and claps
    let (p, a) = at(on);
    // (at the ball she faces it, whichever way her path turns next)
    let (touch, way) = shot.at(1.0);
    let ball = hits.unwrap_or(polar(touch, way, 1.0));
    let a = turn(a, angle(p, ball), eio(s.on(-1.8, -1.1)) * (1.0 - eio(s.on(0.5, 1.4))));
    let open = eio(s.on(-1.3, -0.45)) * (1.0 - eio(seg(s.age, 0.16, 0.5)));
    let clap = -0.35 * eio(s.on(-0.45, -0.16)) * (1.0 - s.on(-0.16, -0.1))
        + ei(s.on(-0.16, 0.0)) * (1.0 - eo(seg(s.age, 0.1, 0.42)));
    let shake = ring(s.age - 0.5, 9.0, 0.35);
    let swan = Swan {
        k,
        open,
        clap,
        aloof: eio(s.on(-1.6, -0.9)) * (1.0 - eio(s.on(1.0, 1.9))),
        side: if lit(polar((0.0, 0.0), a + PI / 2.0, 1.0)) > 0.0 {
            1.0
        } else {
            -1.0
        },
        h: if s.b > -1.3 && s.age < 0.5 {
            MID + 0.3
        } else {
            LOW + 0.4
        },
    };
    swan.draw(fx, off(p, a, 0.0, 0.08 * shake), a, s.now);
    feathers(fx, ball, s.age, 9, s.seed);
    if hits.is_some() {
        // it is squeezed between two wings, and rocks at each peck
        let flat = 0.3 * bump(seg(s.age, -0.03, 0.14));
        let rocks: f64 = (0..brood)
            .map(|i| ring(s.since(1.5 + 0.5 * f64::from(i)), 6.0, 0.25))
            .sum();
        for b in s.blows.iter().filter(|b| !b.popped) {
            fx.pose(
                b.ball,
                Pose {
                    squash: flat,
                    way: a + PI / 2.0,
                    off: polar((0.0, 0.0), a, 0.12 * rocks),
                    ..Pose::REST
                },
            );
        }
    }
}

/// What stays of it: the damp where her water ran, with its tide line.
fn damp(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let k = (0.15 * shot.len).clamp(0.7, 0.95);
    let Some((pts, _, long)) = her_way(s, k) else { return };
    let line: Vec<P> = (0..=20)
        .map(|i| {
            let d = long * f64::from(i) / 20.0;
            let (p, a) = along_path(&pts, d / long);
            off(p, a, 0.0, 0.16 * sin(1.7 * d))
        })
        .collect();
    let mut pen = fx.stain();
    pen.stroke(&line, 2.2 * k, 2.2 * k, hex(0x9a93ad), 0.5)
        .stroke(&line, 1.95 * k, 1.95 * k, hex(0xe6e0ea), 0.6);
}

// ---- RIVER OF TUONELA

/// How fast the flood runs, balls a beat.
const RUNS: f64 = 8.0;
/// How many rows its front is drawn in.
const ROWS: i32 = 26;

/// Where the river lies before it bursts its bank: the middle of the page, in front of its player.
fn source(s: &Strike) -> P {
    (s.me.0 + 5.6 * s.dir(), lerp(s.me.1, 0.5 * s.page.1, 0.7))
}

/// The flood now: its front from the page's top to its bottom, and its bank behind, row by row.
fn flood(s: &Strike) -> (Vec<P>, Vec<P>) {
    let (d, h) = (s.dir(), s.page.1);
    let edge = if d > 0.0 { s.page.0 + 0.6 } else { -0.6 };
    let rows = |i: i32| lerp(-0.6, h + 0.6, f64::from(i) / f64::from(ROWS));
    let back: Vec<P> = (0..=ROWS)
        .map(|i| (source(s).0 + d * (0.5 * sin(0.8 * rows(i) + 1.0) - 1.2), rows(i)))
        .collect();
    let front = (back.iter())
        .map(|&(bank, y)| {
            let x = s.front(y, RUNS) + d * (0.3 * sin(1.9 * y + 7.0 * s.t) + 0.2 * sin(3.7 * y - 5.0 * s.t));
            (x.clamp(bank.min(edge), bank.max(edge)), y)
        })
        .collect();
    (front, back)
}

fn river(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let d = s.dir();
    let c = source(s);
    let now = s.now / s.beat;
    let stays = 1.0 - s.on(2.9, 4.1);
    // five black lines run out of it like a staff, wet and swelling, till they are one water
    let runs = eo(s.on(-4.0, -2.8));
    let swells = eio(s.on(-2.9, -0.9));
    if s.b < 0.6 {
        let a = angle(s.me, c);
        let far = dist(s.me, c);
        let gone = 1.0 - s.on(0.0, 0.6);
        let mut pen = fx.paper();
        for coat in 0..2 {
            for i in 0..5 {
                let side = f64::from(i - 2) * lerp(0.42, 0.36, swells);
                let line: Vec<P> = (0..=16)
                    .map(|j| {
                        let u = f64::from(j) / 16.0 * runs;
                        off(
                            s.me,
                            a,
                            0.6 + u * far,
                            side + 0.2 * (1.0 - 0.6 * swells) * sin(5.0 * u - 6.0 * s.t + 0.5 * f64::from(i)),
                        )
                    })
                    .collect();
                let w = lerp(0.13, 0.44, swells);
                if coat == 0 {
                    pen.stroke(&line, w + 0.16, w + 0.16, SHEEN, 0.6 * gone);
                } else {
                    pen.stroke(&line, w, w, WATER, gone);
                }
            }
        }
    }
    // it gathers in the middle of the page, the moon in it, its edge bulging
    let gathers = eo(s.on(-2.9, -1.2));
    if gathers > 0.0 && s.b < 0.4 {
        let bulge = 0.12 * sin(TAU * now) + 0.5 * ei(s.on(-0.8, -0.1));
        let r = 2.5 * gathers + bulge;
        let edge = |r: f64| -> Vec<P> {
            (0..26)
                .map(|i| {
                    let an = f64::from(i) * TAU / 26.0;
                    polar(
                        c,
                        an,
                        r * (1.0 + 0.05 * sin(5.0 * an + 6.0 * s.t) + 0.04 * sin(3.0 * an - 4.0 * s.t)),
                    )
                })
                .collect()
        };
        fx.paper().poly(&edge(r + 0.2), SHEEN, 0.7).poly(&edge(r), WATER, 1.0);
    }
    // then over its bank and over all that side of the page
    let (front, back) = flood(s);
    let there = front.iter().zip(&back).any(|(f, b)| (f.0 - b.0) * d > 0.2);
    if there && stays > 0.0 {
        let mut all = front.clone();
        all.extend(back.iter().rev());
        let mut pen = fx.paper();
        pen.poly(&all, WATER, 0.94 * stays);
        for (w, f) in back.windows(2).zip(&front) {
            if (f.0 - w[0].0) * d > 0.2 {
                pen.line(w[0], w[1], 0.14, SHEEN, 0.8 * stays);
            }
        }
        // its light runs in chevrons with it
        for i in 0..9 {
            for j in 0..6 {
                let own = f64::from(i * 7 + j * 3);
                let y = (f64::from(i) + 0.5) * s.page.1 / 9.0 + 0.5 * sin(own);
                let x = back[0].0 + d * ((f64::from(j) * 2.7 + 1.1 * f64::from(i) + 1.7 * now).rem_euclid(16.2));
                let head = front[((y / s.page.1 * f64::from(ROWS)) as usize).min(ROWS as usize)].0;
                let a = seg((head - x) * d, 0.6, 1.6) * seg((x - back[0].0) * d, 0.0, 1.5);
                if a > 0.0 {
                    pen.line((x, y), (x - 0.5 * d, y - 0.36), 0.1, SHEEN, 0.55 * a * stays);
                    pen.line((x, y), (x - 0.5 * d, y + 0.36), 0.1, SHEEN, 0.55 * a * stays);
                }
            }
        }
        // a white lip on its front, foam thrown off its foot
        let runs_on = front.iter().any(|f| if d > 0.0 { f.0 < s.page.0 } else { f.0 > 0.0 });
        if runs_on {
            for (w, b) in front.windows(2).zip(&back) {
                if (w[0].0 - b.0) * d > 0.3 {
                    pen.line(w[0], w[1], 0.42, SHEEN, 0.9).line(w[0], w[1], 0.2, WHITE, 1.0);
                }
            }
            for i in 0..16u64 {
                let u = (2.6 * s.now + rnd(s.seed, i)).fract();
                let k = (rnd(s.seed, 30 + i) * f64::from(ROWS)) as usize;
                let p = front[k];
                if (p.0 - back[k].0) * d > 0.3 {
                    fx.paper().disc(
                        (p.0 + d * (0.2 + 1.1 * u), p.1 + rnd2(s.seed, 60 + i)),
                        0.16 * (1.0 - u) + 0.03,
                        WHITE,
                        0.95,
                    );
                }
            }
        }
    }
    // the moon lies on it, broken by the ripples
    let moon = gathers * stays;
    if moon > 0.05 {
        let r = 1.35 * gathers;
        let mut pen = fx.paper();
        pen.disc(c, r + 0.12, SHEEN, 0.55 * moon)
            .disc(c, r, hex(0xeef2fd), 0.95 * moon);
        for i in 0..4 {
            let y = c.1 + r * (0.05 + 0.25 * f64::from(i));
            let x = c.0 + 0.3 * sin(4.0 * s.t + 1.9 * f64::from(i));
            let half = r * (0.55 + 0.12 * f64::from(i));
            pen.line((x - half, y), (x + half, y), 0.07 + 0.045 * f64::from(i), WATER, moon);
        }
    }
    // ball after ball goes under, and comes up again in a swan to float in
    for b in &s.blows {
        if b.age < 0.0 || b.shielded {
            continue;
        }
        let one = s.seed + 11 * b.i as u64;
        fx.crown(up(b.at, LOW), 2.7, seg(b.age, 0.0, 0.5).max(0.01), SHEEN, one);
        fx.splash(up(b.at, LOW), None, b.age, 0.8, 9, 6.5, WATER, one);
        // (hit again by the note that joins a chord, it sits in its swan already)
        if s.blows.iter().any(|x| x.ball == b.ball && x.i < b.i) {
            continue;
        }
        let bobs = eo(seg(b.age, 0.2, 0.4)) * (1.0 - s.on(3.3, 3.8));
        let drift = (
            0.26 * sin(2.3 * b.age + b.i as f64) * bobs,
            0.2 * sin(3.1 * b.age) * bobs,
        );
        let under = seg(b.age, 0.0, 0.05) * (1.0 - eo(seg(b.age, 0.14, 0.3)));
        if !b.popped {
            fx.pose(
                b.ball,
                Pose {
                    off: drift,
                    size: 1.0 - 0.3 * under + 0.12 * bump(seg(b.age, 0.24, 0.5)),
                    roll: 14.0 * sin(2.7 * b.age + 1.0) * bobs,
                    ..Pose::REST
                },
            );
            if under > 0.02 {
                let mut t = Tool::new(Place::page(MID + 0.1));
                t.oval(b.at, 1.02, 1.02, WATER).glass(0.72 * under);
                fx.tool(t);
            }
        }
        let k = pop(seg(b.age, 0.2, 0.45)) * (1.0 - ei(s.on(3.3, 3.7)));
        // (at the end the air goes out of it)
        let hiss = s.on(3.2, 3.35) * (1.0 - s.on(3.6, 3.7));
        if k > 0.05 {
            let c = (b.at.0 + drift.0 + 0.08 * hiss * sin(90.0 * s.t), b.at.1 + drift.1);
            let looks = 0.5 * rnd2(one, 3) + 0.35 * sin(1.7 * b.age + one as f64) + if d > 0.0 { 0.0 } else { PI };
            float(fx, c, looks, k * (1.0 + 0.05 * sin(6.0 * b.age)));
        }
    }
}

/// A swan to float in, blown up, round what lies at `c`, `k` its size, its head toward `way`.
fn float(fx: &mut Fx, c: P, way: f64, k: f64) {
    let q = |x: f64, y: f64| off(c, way, k * x, k * y);
    let mut t = Tool::new(Place::page(LOW + 0.2));
    t.slab(
        &[
            q(-1.35, 0.55),
            q(-2.25, 0.3),
            q(-2.0, 0.0),
            q(-2.25, -0.3),
            q(-1.35, -0.55),
        ],
        SWAN,
    );
    for side in [-1.0, 1.0] {
        t.slab(
            &[
                q(0.7, side * 1.3),
                q(0.35, side * 1.95),
                q(-0.5, side * 2.2),
                q(-1.3, side * 1.75),
                q(-0.9, side * 1.2),
            ],
            SWAN,
        );
        t.taper(
            &[q(0.2, side * 1.7), q(-0.75, side * 1.85)],
            0.05 * k,
            0.03 * k,
            SWAN_DK,
        )
        .flat();
    }
    // the ring: round, tight, shaded on the side away from the lamp
    t.oval(c, 1.72 * k, 1.72 * k, SWAN);
    let arc = |r: f64, a0: f64, a1: f64| -> Vec<P> {
        (0..=9)
            .map(|i| polar(c, lerp(a0, a1, f64::from(i) / 9.0), r * k))
            .collect()
    };
    t.taper(&arc(1.52, -0.35, 1.95), 0.13 * k, 0.13 * k, SWAN_LO).flat();
    t.taper(&arc(1.4, 3.5, 4.6), 0.09 * k, 0.09 * k, WHITE).flat();
    t.oval(c, 1.08 * k, 1.08 * k, WATER).flat();
    // its neck and head: Boxing's swan, in plastic, with the plug it was blown up by
    let line: Vec<P> = smooth(&[(1.35, 0.0), (1.8, 0.34), (2.2, 0.2), (2.35, -0.12), (2.7, -0.1)], 4)
        .iter()
        .map(|p| q(p.0, p.1))
        .collect();
    t.taper(&line, 0.36 * k, 0.24 * k, SWAN);
    head(&mut t, line[line.len() - 1], way, 0.95 * k, [SWAN, BEAK, BEAK_LO]);
    t.dot(q(-1.38, 0.42), 0.13 * k, BEAK);
    fx.tool(t);
}

/// What stays of it: the river's bed, dark and rippled, with a hard rim where its bank was.
fn river_bed(fx: &mut Fx, s: &Strike) {
    let (front, back) = flood(s);
    let mut all = front;
    all.extend(back.iter().rev());
    let d = s.dir();
    fx.stain().poly(&all, hex(0xc4bed6), 0.55);
    let mut pen = fx.paper();
    for w in back.windows(2) {
        pen.line(w[0], w[1], 0.12, hex(0x5a5470), 0.6);
    }
    for i in 0..7 {
        let y = (f64::from(i) + 0.5) * s.page.1 / 7.0;
        for j in 0..4 {
            let x = back[0].0 + d * (1.6 + 2.9 * f64::from(j) + 1.3 * f64::from(i % 2));
            pen.line(
                (x, y),
                (x - 0.5 * d, y - 0.36),
                0.08,
                hex(0x5a5470),
                0.4 * s.on(1.5, 2.5),
            );
            pen.line(
                (x, y),
                (x - 0.5 * d, y + 0.36),
                0.08,
                hex(0x5a5470),
                0.4 * s.on(1.5, 2.5),
            );
        }
    }
}

// ---- STILL WATER

/// How far the still pool reaches round its ball.
const POOL: f64 = 2.9;

/// A swan's neck standing up out of the water at `base` like a periscope, `rise` of it out, its head turned to `looks`.
fn periscope(fx: &mut Fx, base: P, rise: f64, looks: f64, k: f64, h: f64) {
    let lean = 0.26 * k * cos(looks);
    neck_up(fx, base, (base.0 + lean, base.1 - 1.95 * k), rise, looks, k, h);
}

/// A swan's neck out of the water at `base`, bent over to its head at `to`, `rise` of it out.
fn neck_up(fx: &mut Fx, base: P, to: P, rise: f64, looks: f64, k: f64, h: f64) {
    if rise < 0.03 {
        return;
    }
    // (it stands up first and leans over then, as a neck does)
    let top = (0.5 * (base.0 + to.0), base.1.min(to.1 + 1.4 * k) - 1.5 * k);
    let lean = 0.1 * (to.0 - base.0);
    let line: Vec<P> = smooth(
        &[
            (base.0, base.1 + 0.1),
            (base.0 - lean, base.1 - 0.75 * k),
            along(top, to, 0.5),
            to,
        ],
        5,
    )
    .iter()
    .map(|p| (p.0, base.1 + (p.1 - base.1) * rise))
    .collect();
    let mut t = Tool::new(Place::page(h));
    t.taper(&line, 0.24 * k, 0.17 * k, SWAN);
    let shade: Vec<P> = line.iter().map(|p| (p.0 + 0.09 * k, p.1)).collect();
    t.taper(&shade, 0.09 * k, 0.06 * k, SWAN_LO).flat();
    head(&mut t, line[line.len() - 1], looks, 0.95 * k, [SWAN, BEAK, BEAK_LO]);
    fx.tool(t);
}

fn still_water(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    // a bead of black water rolls over the page without a sound; out of it looks a swan's neck, left and right
    if s.age < 0.0 {
        let u = 0.12 * s.on(-3.7, -2.9) + 0.88 * eio(s.on(-3.2, 0.0));
        let (p, a) = shot.at(u);
        let p = off(p, a, 0.5 - 0.5 * u, 0.0);
        let grown = pop(s.on(-4.0, -3.5));
        let roll = 0.06 * sin(9.0 * s.t);
        let mut t = Tool::new(Place::page(LOW + 0.2));
        t.oval(p, (1.2 + roll) * grown, (1.05 - roll) * grown, WATER);
        t.oval((p.0 - 0.42, p.1 - 0.4), 0.34 * grown, 0.2 * grown, SHEEN).flat();
        t.oval((p.0 - 0.46, p.1 - 0.44), 0.18 * grown, 0.1 * grown, WHITE)
            .flat();
        t.taper(
            &[(p.0 + 0.2, p.1 + 0.78), (p.0 + 0.75, p.1 + 0.45)],
            0.05 * grown,
            0.05 * grown,
            SHEEN,
        )
        .flat();
        fx.tool(t);
        // up; to one side, to the other, straight on; it has seen its ball, and down
        let rise = pop(s.on(-3.4, -3.05)) * (1.0 - ei(s.on(-0.62, -0.4)));
        let to = if s.dir() > 0.0 { 0.0 } else { PI };
        let mut looks = to;
        for (b, way) in [(-2.7, PI - to), (-1.9, to), (-1.45, PI - to), (-1.1, to)] {
            looks = turn(looks, way, eio(s.on(b, b + 0.28)));
        }
        periscope(fx, (p.0, p.1 - 0.15), rise, looks, 0.95, MID + 0.2);
    }
    if s.blows.is_empty() && s.age > 0.0 {
        fx.crown(up(shot.end(), LOW), 2.0, seg(s.age, 0.0, 0.42), WATER, s.seed);
    }
    // it slips under the ball and lies down round it, dead still (the rest is `still`, for as long as it lies there)
    for b in &s.blows {
        if b.age > 0.0 {
            fx.crown(up(b.at, LOW), POOL, seg(b.age, 0.0, 0.42), WATER, s.seed);
        }
        let sinks = eo(seg(b.age, 0.0, 0.25));
        if !b.popped && !b.shielded {
            fx.pose(
                b.ball,
                Pose {
                    size: 1.0 - 0.12 * sinks * (1.0 - s.on(3.6, 4.0)),
                    ..Pose::REST
                },
            );
        }
    }
}

/// The still water round a ball until it bursts: a mirror; now here and now there the neck comes up behind the ball,
/// has a look at it, and goes down before it can be seen. Then it comes up for good.
fn still(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    let c = w.at;
    let goes = w.ended.unwrap_or(-1.0);
    let r = POOL * pop(seg(w.age, 0.0, 0.35)) * (1.0 - eio(seg(goes, 0.35, 1.0)));
    if r < 0.1 {
        return;
    }
    let mut pen = fx.paper();
    pen.disc(c, r + 0.22, SHEEN, 0.6)
        .disc(c, r + 0.08, WHITE, 0.7)
        .disc(c, r, WATER, 0.97);
    // the lamp in it, and one ring that goes out over it on every beat
    pen.oval(
        (c.0 - 0.5 * r, c.1 - 0.55 * r),
        0.2 * r,
        0.1 * r,
        -0.6,
        hex(0xe9eefc),
        0.9,
    );
    let u = (w.age / w.beat).fract();
    pen.ring(c, r * lerp(0.4, 0.98, u), 0.07, SHEEN, 0.6 * (1.0 - u));
    let beats = w.age / w.beat;
    if goes < 0.0 {
        for (b, x, y) in [(0.9, -1.9, 0.1), (2.1, 1.9, 0.5)] {
            let u = seg(beats, b, b + 0.9);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let rise = pop(seg(beats, b, b + 0.25)) * (1.0 - ei(seg(beats, b + 0.78, b + 0.9)));
            let base = (c.0 + x, c.1 + y);
            let to = angle(base, (c.0, c.1 + 1.0));
            // (it looks about first, then down at the ball)
            let looks = turn(if x < 0.0 { PI } else { 0.0 }, to, eio(seg(beats, b + 0.3, b + 0.5)));
            fx.paper().ring(base, 0.45 + 0.9 * u, 0.08, SHEEN, 0.8 * (1.0 - u));
            periscope(fx, base, rise, looks, 1.0, MID + 0.2);
        }
    }
    // the third time it comes up tall behind the ball, draws back, and pecks: once with its charge, twice for good measure
    let comes = pop(seg(beats, 3.3, 3.6)).max(if goes >= 0.0 { 1.0 } else { 0.0 });
    let rise = comes * (1.0 - ei(seg(goes, 0.75, 1.0)));
    let base = (c.0 - 2.0, c.1 + 0.7);
    let high = (c.0 - 1.7, c.1 - 2.6);
    let touch = polar(c, PI + 0.7, 2.05);
    let pecks: f64 = [0.0, 0.2, 0.4]
        .map(|t| 1.0 - eo(seg((goes - t).abs(), 0.03, 0.1)))
        .into_iter()
        .sum();
    let waits = if goes < 0.0 { 0.12 * sin(TAU * beats) } else { 0.0 };
    let to = along((high.0 + waits, high.1), touch, if goes < -0.5 { 0.0 } else { pecks });
    let looks = turn(
        PI,
        angle(to, c),
        eio(seg(beats, 3.6, 3.8)).max(if goes >= 0.0 { 1.0 } else { 0.0 }),
    );
    neck_up(fx, base, to, rise, looks, 1.35, MID + 0.2);
    if goes < 0.0 {
        return;
    }
    let one = w.seed + 3;
    fx.crown(up(c, LOW), 3.6, seg(goes, 0.0, 0.45).max(0.01), WATER, one);
    fx.splash(up(c, LOW), None, goes, 0.9, 14, 8.0, WATER, one);
    feathers(fx, c, goes, 5, one);
    fx.pose(
        w.ball,
        Pose {
            off: polar(
                (0.0, 0.0),
                0.7,
                0.3 * (ring(goes - 0.2, 7.0, 0.2) + ring(goes - 0.4, 7.0, 0.25)),
            ),
            lift: 1.8 * bump(seg(goes, 0.02, 0.2)),
            ..Pose::REST
        },
    );
}

/// What stays of it: three lines the water left as it dried.
fn tides(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let mut pen = fx.stain();
    for (k, a) in [(1.0, 0.5), (0.8, 0.4), (0.58, 0.35)] {
        pen.disc(b.at, k * POOL, hex(0xcfc8da), a);
    }
    let mut pen = fx.paper();
    for k in [1.0, 0.8, 0.58] {
        pen.ring(b.at, k * POOL, 0.07, hex(0x6d6580), 0.5);
    }
}

// ---- NEITHER ENGLISH NOR A HORN

/// Where the last stamp comes down: on the ball it hits.
fn middle(s: &Strike) -> P {
    s.blows.first().map_or(s.spot(), |b| b.at)
}

/// What the wooden stamp says it is not, without a word: each a small picture, crossed out.
#[derive(Clone, Copy)]
enum Not {
    /// English: a cup of tea.
    Tea,
    /// A horn: one curled up, with its bell.
    Horn,
}

/// The wooden stamp's two prints: what each says, where it comes down, and how it is turned.
fn squares(s: &Strike) -> [(Not, P, f64); 2] {
    let aim = s.aim.unwrap_or(s.to);
    let at = |u: f64, y: f64| {
        let p = along(s.me, aim, u);
        (p.0, (p.1 + y).clamp(2.8, s.page.1 - 2.8))
    };
    [(Not::Tea, at(0.42, -2.7), -0.14), (Not::Horn, at(0.5, 2.7), 0.1)]
}
/// When each comes down, beats from the one.
const DOWN: [f64; 2] = [-3.0, -2.0];
/// When the wooden stamp is out of the picture again.
const LEFT: f64 = DOWN[1] + 1.2;
/// Half how wide and how high the wooden stamp is.
const SQUARE: P = (2.6, 2.4);
/// The black ink the two pictures are printed in; what crosses them out is red ([`STAMP`]).
const BLACK: Col = hex(0x2a1f33);

/// A cup of tea on its saucer, steaming, or a curled horn, in a box from -1.3 to 1.3 that `q` lays on the page.
fn picture(pen: &mut bf_picture::page::strike::Pen<'_>, what: Not, turned: f64, q: impl Fn(f64, f64) -> P) {
    let a = 0.9;
    match what {
        Not::Tea => {
            let bowl: Vec<P> = smooth(
                &[
                    (-1.05, -0.28),
                    (-0.98, 0.25),
                    (-0.62, 0.72),
                    (0.02, 0.78),
                    (0.4, 0.62),
                    (0.7, 0.2),
                    (0.76, -0.28),
                ],
                4,
            )
            .into_iter()
            .map(|p| q(p.0, p.1))
            .collect();
            pen.poly(&bowl, BLACK, a)
                .arc(q(0.8, 0.1), 0.36, 0.2, turned - 1.45, turned + 1.5, BLACK, a)
                .line(q(-1.3, 1.02), q(1.0, 1.02), 0.2, BLACK, a);
            for x in [-0.6, -0.12, 0.36] {
                let steam: Vec<P> = smooth(&[(x, -0.5), (x + 0.16, -0.78), (x - 0.1, -1.02), (x + 0.06, -1.32)], 4)
                    .into_iter()
                    .map(|p| q(p.0, p.1))
                    .collect();
                pen.stroke(&steam, 0.15, 0.06, BLACK, a);
            }
        }
        Not::Horn => {
            pen.ring(q(-0.15, 0.0), 0.68, 0.24, BLACK, a);
            // the pipe with its mouthpiece, over the top; and the bell, out of the bottom of the curl
            pen.stroke(&[q(-0.1, -0.68), q(-0.8, -0.72), q(-1.24, -0.86)], 0.22, 0.14, BLACK, a)
                .disc(q(-1.28, -0.88), 0.15, BLACK, a);
            let bell = [(-0.15, 0.68), (0.4, 0.62), (0.78, 0.36), (1.12, -0.06)].map(|p| q(p.0, p.1));
            pen.stroke(&smooth(&bell, 4), 0.24, 0.62, BLACK, a)
                .line(q(0.68, -0.4), q(1.46, 0.18), 0.17, BLACK, a);
        }
    }
}

/// How many swans swim round the seal, and how far out.
const SWANS: (u32, f64) = (8, 2.3);

/// The prints there are by now: the two pictures crossed out, and the seal round the ball.
fn prints(fx: &mut Fx, s: &Strike) {
    for ((what, c, turned), down) in squares(s).into_iter().zip(DOWN) {
        if s.b < down {
            continue;
        }
        let q = |x: f64, y: f64| off(c, turned, x, y);
        let mut pen = fx.paper();
        picture(&mut pen, what, turned, |x, y| q(1.05 * x, 1.05 * y));
        // (the sign everybody reads as no)
        pen.ring(c, 1.98, 0.32, STAMP, 0.9)
            .line(q(-1.36, 1.36), q(1.36, -1.36), 0.32, STAMP, 0.9);
    }
    if s.b < 0.0 {
        return;
    }
    // what it is, all round the ball, like a notary's seal: a swan
    let c = middle(s);
    let mut pen = fx.paper();
    pen.ring(c, 3.12, 0.2, STAMP, 0.88).ring(c, 1.55, 0.12, STAMP, 0.88);
    for i in 0..36 {
        let an = f64::from(i) * TAU / 36.0;
        pen.poly(
            &[polar(c, an - 0.05, 3.2), polar(c, an, 3.48), polar(c, an + 0.05, 3.2)],
            STAMP,
            0.88,
        );
    }
    let (n, far) = SWANS;
    for i in 0..n {
        let an = -PI / 2.0 + f64::from(i) * TAU / f64::from(n);
        // (each swims after the one before it, its head outward)
        let q = |x: f64, y: f64| polar(c, an + x / far, far - y);
        let way = an + PI / 2.0;
        pen.oval(q(-0.08, 0.2), 0.52, 0.27, way, STAMP, 0.9)
            .poly(&[q(-0.4, 0.3), q(-0.82, -0.12), q(-0.3, 0.0)], STAMP, 0.9)
            .stroke(
                &smooth(&[q(0.3, 0.16), q(0.52, -0.06), q(0.4, -0.3), q(0.5, -0.52)], 3),
                0.17,
                0.12,
                STAMP,
                0.9,
            )
            .disc(q(0.52, -0.52), 0.12, STAMP, 0.9)
            .stroke(&[q(0.56, -0.52), q(0.84, -0.44)], 0.11, 0.03, STAMP, 0.9);
    }
}

/// The square rubber stamp seen from above, its rubber down, at `at`, turned by `turned`.
fn square_stamp(fx: &mut Fx, at: P3, turned: f64, k: f64) {
    let (w, h) = SQUARE;
    let mut t = Tool::new(Place::facing(at, turned).scaled(k, k));
    t.slab(&[(-w, -h), (w, -h), (w, h), (-w, h)], hex(0xc9853f))
        .slab(
            &[
                (-w + 0.25, -h + 0.25),
                (w - 0.25, -h + 0.25),
                (w - 0.25, h - 0.25),
                (-w + 0.25, h - 0.25),
            ],
            hex(0xe3a558),
        )
        .flat();
    for i in 0..5 {
        let y = lerp(-0.76, 0.76, f64::from(i) / 4.0) * h;
        t.taper(&[(-w + 0.4, y), (w - 0.4, y + 0.08)], 0.04, 0.04, hex(0xb3702f))
            .flat();
    }
    // the turned knob one holds it by, and a brass corner on each side
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = |a: f64, b: f64| (x * (w - a), y * (h - b));
        t.slab(&[p(0.0, 0.0), p(0.75, 0.0), p(0.0, 0.75)], hex(0xf0cf6a))
            .metal();
    }
    t.oval((0.0, 0.0), 1.42, 1.42, hex(0x7c4420))
        .oval((0.0, 0.05), 1.12, 1.12, hex(0xa8602c))
        .flat()
        .oval((0.0, 0.1), 0.78, 0.78, hex(0xc67c3e))
        .flat()
        .oval((-0.35, 0.45), 0.3, 0.2, hex(0xf6cf96))
        .flat();
    fx.tool(t);
}

/// Its own bell, black with silver rings, seen from above: a round stamp with a hole through its middle.
fn bell_stamp(fx: &mut Fx, c: P, h: f64, k: f64) {
    let round = |r: f64, w: f64| -> Vec<(P, f64)> {
        (0..=28)
            .map(|i| (polar(c, f64::from(i) * TAU / 28.0, r * k), w * k))
            .collect()
    };
    fx.pipe(h, &round(2.95, 0.3), hex(0xc9d2e6), 0.35);
    fx.pipe(h + 0.05, &round(2.05, 0.84), hex(0x35303f), 0.0);
    // (the lamp on its black shoulder)
    let shine = |r: f64, a0: f64, a1: f64, w: f64| -> Vec<(P, f64)> {
        (0..=8)
            .map(|i| {
                let u = f64::from(i) / 8.0;
                (polar(c, lerp(a0, a1, u), r * k), w * k * bump(u))
            })
            .collect()
    };
    fx.band(h + 0.1, shine(2.35, 3.4, 4.9, 0.16), hex(0xb9b4c9), 0.0, false, 0.95);
    fx.band(h + 0.1, shine(1.75, 0.3, 1.6, 0.09), hex(0x6b6480), 0.0, false, 0.95);
    fx.pipe(h + 0.12, &round(1.24, 0.15), hex(0xc9d2e6), 0.35);
}

fn three_stamps(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    if s.b < 0.0 {
        prints(fx, s);
    }
    let two = squares(s);
    // one stamp for the two of them: thump; a look at what it says; thump
    let high = 7.0;
    // (it leaves the picture, not only the page: so big and light a thing must not be gone all at once)
    let off_page = (two[1].1.0, two[1].1.1 + 24.0);
    let place = |b: f64| -> (P, f64, f64) {
        let (one, other) = ((two[0].1, two[0].2), (two[1].1, two[1].2));
        if b < DOWN[0] {
            return (one.0, one.1, high * (1.0 - ei(seg(b, DOWN[0] - 0.4, DOWN[0]))));
        }
        if b < DOWN[1] {
            let u = eio(seg(b, DOWN[0] + 0.25, DOWN[1] - 0.35));
            let h =
                0.8 * high * eo(seg(b, DOWN[0] + 0.22, DOWN[0] + 0.5)) * (1.0 - ei(seg(b, DOWN[1] - 0.35, DOWN[1])));
            return (along(one.0, other.0, u), lerp(one.1, other.1, u), h);
        }
        let u = seg(b, DOWN[1] + 0.3, LEFT);
        let u = u * u;
        (
            along(other.0, off_page, u),
            other.1 + 0.8 * u,
            high * eo(seg(b, DOWN[1] + 0.22, DOWN[1] + 0.6)),
        )
    };
    for (i, down) in DOWN.into_iter().enumerate() {
        let c = two[i].1;
        fx.dust(c, SQUARE.0, seg(s.since(down), 0.001, 0.55), s.seed + i as u64);
    }
    if s.b < LEFT {
        let (p, turned, h) = place(s.b);
        let comes = pop(s.on(-4.0, -3.6));
        let thumps: f64 = DOWN.map(|d| ring(s.since(d), 9.0, 0.16)).into_iter().sum();
        square_stamp(fx, up(p, MID + 0.2 + h), turned, comes * (1.0 + 0.05 * thumps));
    }
    let c = middle(s);
    // a breath; then its own bell, the last of the three, comes over the ball, takes aim, draws back and falls
    let lifts = eo(seg(s.age, 0.34, 0.75));
    let gone = 1.0 - ei(seg(s.age, 0.55, 0.85));
    if s.b > -1.7 && gone > 0.02 {
        let aims = 1.1 * sin(TAU * (s.b + 1.6) / 0.8) * (1.0 - s.on(-1.6, -0.6));
        let hangs = lerp(11.0, 6.0, eo(s.on(-1.7, -1.2))) + 1.6 * eo(s.on(-0.42, -0.2));
        let h = if s.age < 0.0 {
            hangs * (1.0 - ei(s.on(-0.2, 0.0)))
        } else {
            high * lifts
        };
        let rocks = 0.14 * ring(s.age, 5.0, 0.4);
        let p = (c.0 + aims + rocks, c.1 + 0.4 * aims - 1.2 * lifts);
        bell_stamp(fx, p, MID + 0.2 + h, eo(s.on(-1.7, -1.45)) * gone * (1.0 + 0.05 * h));
    }
    if s.age > 0.0 {
        fx.crown(up(c, LOW - 0.1), 4.4, seg(s.age, 0.0, 0.5), STAMP, s.seed);
        fx.splash(up(c, LOW), None, s.age, 0.9, 14, 9.0, STAMP, s.seed + 1);
    }
    // the ball has seen the shadow grow; it is pressed flat, and springs up again
    let shivers = s.on(-0.6, -0.1) * f64::from(s.age < 0.0);
    let Some(b) = s.blows.first() else { return };
    fx.pose(
        b.ball,
        Pose {
            off: (0.08 * shivers * sin(80.0 * s.t), 0.05 * shivers * cos(67.0 * s.t)),
            size: 1.0 - 0.16 * bump(seg(s.age, -0.02, 0.3)) + 0.2 * bump(seg(s.age, 0.3, 0.65)),
            ..Pose::REST
        },
    );
}
