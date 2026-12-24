//! ENGLISH HORN's show ([`Show`]): Boxing's swan of Tuonela and its black water, and what becomes of so much dignity.
//!
//! - Ordinary, The swan (homing, plain hit): black water runs out over the page, and down it glides a swan with her
//!   young, serene above and paddling like mad below. Three endings, by turns: she looks away, claps the enemy between her
//!   wings and glides on, and each of the young gives it a peck; or she sails past and does nothing at all, and the baby of
//!   the family, which is three times as big as she is, wants to play and rides on the enemy like on a space hopper; or she
//!   puts her head under water, all her young with her, and those are her feet, and they hit the enemy left, right, left.
//! - LV2, RIVER OF TUONELA (wave): five black lines run out of it like a staff and swell into one river with the moon in
//!   it. It floods the enemy side; the balls go under, and come up each sitting in an inflatable swan, whose air goes out.
//! - LV3, STILL WATER (trap): a drop, a drop, a drop, and the enemy sits in a black pool. Two swans come up out of it and
//!   make a heart of their necks round it. A kiss. Then one of them sees that the other has a look at the enemy, and
//!   swings. The slap is for the other swan. The enemy sits between them.
//! - LOW, SWAN SONG (crash): the lights go out but for one. In it a swan in a tutu dies, and takes her time: on tiptoe, a
//!   wing at her brow, this way, that way, and falls flat on the enemy. A wing lifts once more and slaps whoever is next to
//!   it. One eye opens: is anybody clapping? Roses. She is up at once, and bows.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wear, Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(the_swan).marks(damp).hit(SLAP),
    lv2: Act::new(river).marks(river_bed).hit(DUNK),
    lv3: Act::new(still_water).marks(tides).hit(DROP),
    low: Act::new(swan_song).marks(snow_angel).hit(FLOMP),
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

/// Her last fall's: all feathers and dust, no star.
const FLOMP: Hit = Hit {
    star: 0.0,
    light: 0.3,
    dust: 0.0,
    ..Hit::FULL.in_col(SHEEN)
};

const SWAN: Col = hex(0xfafafe);
const SWAN_LO: Col = hex(0xc2cbe6);
const SWAN_DK: Col = hex(0x8d99c0);
const BEAK: Col = hex(0xf28c28);
const BEAK_LO: Col = hex(0xb45a14);
/// Her young: their down, and their wings.
const YOUNG: Col = hex(0xffe88c);
const YOUNG_LO: Col = hex(0xffcb4d);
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

/// One of her young: all fluff, its feet too big for it. `peck` throws its head forward.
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
    head(&mut t, q(on, 0.0), way, 0.78 * k, [YOUNG, BEAK, BEAK_LO]);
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

/// The swan, three times: she claps it herself; she sails past and does nothing at all, and her baby rides on it; she dips, and
/// kicks it with both feet, and has not noticed.
fn the_swan(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let k = (0.15 * shot.len).clamp(0.7, 0.95);
    let Some((pts, halt, long)) = her_way(s, k) else { return };
    let time = s.nth % 3;
    let at = |on: f64| along_path(&pts, (on / long).clamp(0.0, 1.0));
    // one long glide, up to the ball and, after it, on (the time she does nothing she does not even stop)
    let glide = lerp(0.0, halt, eio(s.on(-4.1, -0.9)) * 0.5 + 0.5 * s.on(-3.9, -0.7));
    let on = match time {
        1 => lerp(0.0, 0.96 * long, 0.35 * eio(s.on(-4.1, 0.2)) + 0.65 * s.on(-3.9, 1.1)),
        2 => {
            // (there in good time: it takes a while to get one's behind up)
            let glide = lerp(0.0, halt, eio(s.on(-4.1, -1.4)) * 0.5 + 0.5 * s.on(-3.9, -1.3));
            glide + (long - halt) * eio(s.on(UP_AGAIN, 3.8))
        }
        _ => glide + (long - halt) * eio(s.on(0.5, 3.4)),
    };
    // the water runs ahead of her, and dries behind
    let front = (on + 3.4 + 0.6 * s.on(-4.0, -3.0)).min(long) * eo(s.on(-4.0, -3.4));
    let dries = (long - 0.4) * eio(if time == 0 { s.on(2.4, 4.4) } else { s.on(2.9, 4.4) });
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
    let hits = s.blows.first().map(|b| b.at);
    let (touch, way) = shot.at(1.0);
    let ball = hits.unwrap_or(polar(touch, way, 1.0));
    // her young come after her: two or three
    let brood = match time {
        0 => 2 + (2.0 * rnd(s.seed, 5)) as u32,
        1 => 2,
        _ => 3,
    };
    let behind = |i: u32| 2.6 * k + 1.25 * f64::from(i) + 0.4;
    for i in 0..brood {
        let (p, a) = at(on - behind(i));
        // (each dips after its mother, below)
        let dipped = time == 2 && s.b > dips(i) && s.b < UP_AGAIN;
        if dipped || on - behind(i) < 0.2 {
            continue;
        }
        let pecks = 1.5 + 0.5 * f64::from(i);
        let goes = eio(s.on(pecks - 0.45, pecks - 0.06)) * (1.0 - eio(s.on(pecks + 0.15, pecks + 0.7)));
        let (mut p, mut a) = (p, a);
        if let Some(c) = hits.filter(|_| time == 0) {
            // (it leaves the line for the ball, gives it one, and falls in again)
            let to = polar(c, angle(c, p) + 0.5 - 0.5 * f64::from(i), 2.15);
            p = along(p, to, goes);
            a = turn(a, angle(p, c), goes);
        }
        let peck = if time == 0 {
            bump(s.on(pecks - 0.12, pecks + 0.14))
        } else {
            0.0
        };
        // (when the big one comes down, the small ones leave the water)
        let hop = if time == 1 { quake(s) } else { 0.0 };
        let p = (p.0, p.1 - 0.5 * hop);
        cygnet(fx, p, a, 0.92 * k, peck, s.now + 0.37 * f64::from(i), LOW + 0.3 + hop);
    }
    // her
    let (p, a) = at(on);
    let shake = ring(s.age - 0.5, 9.0, 0.35);
    let side = if lit(polar((0.0, 0.0), a + PI / 2.0, 1.0)) > 0.0 {
        1.0
    } else {
        -1.0
    };
    let there = s.blows.iter().find(|b| !b.popped).filter(|_| hits.is_some());

    match time {
        0 => {
            // turns her head away, opens her wings without haste, draws them back, and claps
            // (at the ball she faces it, whichever way her path turns next)
            let a = turn(a, angle(p, ball), eio(s.on(-1.8, -1.1)) * (1.0 - eio(s.on(0.5, 1.4))));
            let open = eio(s.on(-1.3, -0.45)) * (1.0 - eio(seg(s.age, 0.16, 0.5)));
            let clap = -0.35 * eio(s.on(-0.45, -0.16)) * (1.0 - s.on(-0.16, -0.1))
                + ei(s.on(-0.16, 0.0)) * (1.0 - eo(seg(s.age, 0.1, 0.42)));
            let swan = Swan {
                k,
                open,
                clap,
                aloof: eio(s.on(-1.6, -0.9)) * (1.0 - eio(s.on(1.0, 1.9))),
                side,
                h: if s.b > -1.3 && s.age < 0.5 {
                    MID + 0.3
                } else {
                    LOW + 0.4
                },
            };
            swan.draw(fx, off(p, a, 0.0, 0.08 * shake), a, s.now);
            feathers(fx, ball, s.age, 9, s.seed);
            // (and it rocks at each peck of her young)
            let rocks: f64 = (0..brood)
                .map(|i| ring(s.since(1.5 + 0.5 * f64::from(i)), 6.0, 0.25))
                .sum();
            if let Some(b) = there {
                fx.pose(
                    b.ball,
                    Pose {
                        squash: 0.3 * bump(seg(s.age, -0.03, 0.14)),
                        way: angle(p, ball) + PI / 2.0,
                        off: polar((0.0, 0.0), a, 0.12 * rocks),
                        ..Pose::REST
                    },
                );
            }
        }
        1 => {
            // nothing. She has not even seen it
            let near = eio(s.on(-1.8, -1.0)) * (1.0 - eio(s.on(1.8, 2.6)));
            let from = lit(polar((0.0, 0.0), a + PI / 2.0, 1.0)) > 0.0;
            // (her beak away from the ball)
            let turned = off(p, a, 0.0, 1.0);
            let side = if dist(turned, ball) > dist(p, ball) || (hits.is_none() && from) {
                1.0
            } else {
                -1.0
            };
            let hop = 0.6 * quake(s);
            Swan {
                k,
                open: 0.0,
                clap: 0.0,
                aloof: near,
                side,
                h: LOW + 0.4 + hop,
            }
            .draw(fx, (p.0, p.1 - 0.4 * hop), a, s.now);
            big_baby(fx, s, ball, at(long - 0.7).0, there.map(|b| b.ball));
        }
        _ => {
            let d = if ball.0 >= p.0 { 1.0 } else { -1.0 };
            if s.b < DIPS || s.b >= UP_AGAIN {
                Swan {
                    k,
                    open: 0.0,
                    clap: 0.0,
                    aloof: eio(s.on(UP_AGAIN + 0.2, UP_AGAIN + 0.6)),
                    side,
                    h: LOW + 0.4,
                }
                .draw(fx, p, a, s.now);
            }
            // plop, plop, plop, and up they come again
            for i in 0..brood {
                let (q, _) = at(on - behind(i));
                if on - behind(i) > 0.2 {
                    let up_ = pop(s.on(dips(i), dips(i) + 0.22)) * (1.0 - ei(s.on(UP_AGAIN - 0.2, UP_AGAIN)));
                    bottom(fx, q, 0.62 * k, up_, d, None, s.now + 0.4 * f64::from(i), YOUNG);
                    plop(fx, q, 1.3, s.on(dips(i), dips(i) + 0.4), s.seed + u64::from(i));
                }
            }
            // (her neck and her head under water, before her)
            let deep = s.on(DIPS + 0.1, DIPS + 0.5) * (1.0 - s.on(UP_AGAIN - 0.3, UP_AGAIN));
            if deep > 0.0 {
                let q = |x: f64, y: f64| off(p, a, k * x, k * y);
                let neck = smooth(
                    &[q(0.6, 0.0), q(1.1, 0.34), q(1.6, 0.3), q(2.0, -0.02), q(2.4, -0.16)],
                    4,
                );
                let pale = mix(SWAN, WATER, 0.45);
                fx.paper()
                    .stroke(&neck, 0.5 * k, 0.36 * k, pale, deep)
                    .disc(q(2.5, -0.16), 0.28 * k, pale, deep)
                    .stroke(
                        &[q(2.66, -0.14), q(3.2, 0.0)],
                        0.3 * k,
                        0.08,
                        mix(BEAK, WATER, 0.35),
                        deep,
                    )
                    .disc(q(2.6, -0.24), 0.08 * k, WATER, deep);
            }
            let up_ = pop(s.on(DIPS, DIPS + 0.3)) * (1.0 - ei(s.on(UP_AGAIN - 0.2, UP_AGAIN)));
            bottom(fx, p, 1.25 * k, up_, d, Some((s, ball)), s.now, SWAN);
            for b in [DIPS, UP_AGAIN - 0.1] {
                plop(fx, p, 2.4, s.on(b, b + 0.5), s.seed + 9);
            }
            if s.age >= 0.0 && s.b < 2.0 {
                feathers(fx, ball, s.age, 5, s.seed);
                for (i, b) in KICKS.into_iter().enumerate() {
                    // her wet feet: drops at every kick
                    let hit = polar(ball, angle(ball, p) + 0.5 * d, 0.9);
                    fx.splash(
                        up(hit, MID + 0.8),
                        None,
                        s.since(b),
                        0.5,
                        7,
                        6.0,
                        SHEEN,
                        s.seed + 20 + i as u64,
                    );
                }
            }
            if let Some(b) = there {
                // it is run on, like a barrel
                let hit: f64 = KICKS.iter().map(|&b| fade(s.since(b), 0.17)).sum();
                fx.pose(
                    b.ball,
                    Pose {
                        squash: -0.26 * hit.min(1.0),
                        way: angle(p, ball) + 0.5 * d,
                        off: polar((0.0, 0.0), angle(p, ball), 0.3 * hit.min(1.0)),
                        roll: d * 1080.0 * eo(s.on(0.0, 2.3)),
                        ..Pose::REST
                    },
                );
            }
        }
    }
}

/// Water thrown up at `at` as far as `r`, `u` through its life; none before and none after.
fn plop(fx: &mut Fx, at: P, r: f64, u: f64, seed: u64) {
    if u > 0.0 && u < 1.0 {
        fx.crown(up(at, LOW), r, u, SHEEN, seed);
    }
}

// ---- The swan, the second time: the baby of the family

/// Its size, when its feet come down on the way, and when it lands on the ball.
const BIG: f64 = 1.55;
const STOMPS: [f64; 4] = [-2.5, -2.0, -1.5, -1.0];
const LEAPS: f64 = -0.5;
const HOPS: [f64; 3] = [0.0, 0.5, 1.0];
/// When it gets off again, and when it is back in the water.
const GETS_OFF: f64 = 1.65;
const SPLASHES: f64 = 3.0;

/// How far everybody else is thrown up as it comes down, 0 to 1.
fn quake(s: &Strike) -> f64 {
    STOMPS
        .iter()
        .chain(&HOPS)
        .map(|&b| (if b < -0.9 { 0.5 } else { 1.0 }) * bump(s.on(b, b + 0.4)))
        .sum()
}

/// The baby: it comes behind the others on foot, and the page shakes; it wants to play; it rides on the `ball` like on a space
/// hopper, once, twice, three times; sits, and misses its mother; and goes after her, into the water at `home`.
fn big_baby(fx: &mut Fx, s: &Strike, ball: P, home: P, whose: Option<usize>) {
    let d = s.dir();
    let k = BIG * pop(s.on(-3.2, -2.8)) * (1.0 - s.on(SPLASHES, SPLASHES + 0.12));
    let from = (s.me.0 + 1.4 * d, s.me.1 + 0.9);
    let edge = (ball.0 - 3.3 * d, ball.1 + 1.3);
    let seat = (ball.0 - 0.12 * d, ball.1 - 0.5);
    let foot = (ball.0 - 2.4 * d, ball.1 + 1.5);
    // (where its feet are, how high it is in the air, which foot is up, how it is squeezed)
    let (mut p, mut high, mut steps, mut looks) = (from, 0.0, 0.0, d);
    let landed = |b: f64| fade(s.since(b), 0.2);
    let mut squat = 0.0;
    if s.b < LEAPS {
        for (i, b) in STOMPS.into_iter().enumerate() {
            let u = s.on(b - 0.42, b);
            let (q, r) = (0.25 * i as f64, 0.25 * (i + 1) as f64);
            if u > 0.0 {
                p = along(from, edge, lerp(q, r, eio(u)));
                high = 0.45 * bump(u);
                steps = if i % 2 == 0 { 1.0 } else { -1.0 } * bump(u);
            }
            squat += 0.12 * landed(b);
            if s.b >= b {
                let q = along(from, edge, r);
                fx.dust(q, 2.3, seg(s.b, b, b + 0.7), s.seed + i as u64);
                fx.ripple(q, 0.8 + 7.0 * s.since(b), 1.1, 1.5, 0.3 * landed(b));
            }
        }
        squat += 0.24 * eio(s.on(-0.95, LEAPS - 0.06));
    } else if s.b < 0.0 {
        let u = s.on(LEAPS, 0.0);
        p = along(edge, seat, u);
        high = 2.3 * bump(u);
        squat = -0.12 * bump(u);
    } else if s.b < GETS_OFF {
        p = seat;
        for b in HOPS {
            high += if b < 1.0 {
                1.25 * bump(s.on(b + 0.1, b + 0.5))
            } else {
                0.0
            };
            squat += 0.26 * landed(b);
        }
        // sits, and looks for her
        looks = if s.b > 1.3 { -d } else { d };
        squat += 0.2 * eio(s.on(GETS_OFF - 0.2, GETS_OFF - 0.04));
    } else {
        let u = s.on(GETS_OFF, 2.05);
        let goes = s.on(2.05, 2.65);
        let jumps = s.on(2.7, SPLASHES);
        p = along(along(seat, foot, u), home, 0.72 * eio(goes) + 0.28 * jumps);
        high = 1.3 * bump(u) + 0.3 * bump((3.0 * goes).fract()) + 1.8 * bump(jumps);
        steps = sin(3.0 * TAU * goes);
        looks = if home.0 >= foot.0 { 1.0 } else { -1.0 };
        fx.dust(foot, 2.2, s.on(2.05, 2.7), s.seed + 8);
    }
    // its small wings: they flap for joy whenever it is in the air
    let joy = if s.b < GETS_OFF { high.min(1.0) } else { 0.0 };
    let wing = lerp(PI + 0.5, 2.0 + 0.5 * sin(s.t * 40.0), joy);
    duckling(
        fx,
        (p.0, p.1 - high),
        looks,
        k,
        (wing, lerp(0.62, 0.95, joy)),
        steps,
        squat,
        MID + 0.6 + 0.6 * high,
    );
    // and in: whoever is in there sits on dry land for a moment
    plop(fx, home, 3.5, s.on(SPLASHES, SPLASHES + 0.7), s.seed + 11);
    fx.splash(up(home, MID), None, s.since(SPLASHES), 0.8, 10, 8.0, SHEEN, s.seed + 12);
    if s.age < 0.0 {
        return;
    }
    for (i, b) in HOPS.into_iter().enumerate() {
        fx.dust(
            (ball.0, ball.1 + 0.4),
            2.9,
            seg(s.b, b, b + 0.6),
            s.seed + 30 + i as u64,
        );
        fx.ripple(ball, 1.2 + 9.0 * s.since(b).max(0.0), 1.2, 1.5, 0.4 * landed(b));
    }
    if let Some(whose) = whose {
        let flat: f64 = HOPS.iter().map(|&b| landed(b)).sum::<f64>().min(1.0);
        let sat = if s.b > 1.0 && s.b < GETS_OFF { 0.2 } else { 0.0 };
        fx.pose(
            whose,
            Pose {
                squash: -0.42 * flat - sat + 0.2 * bump(s.on(GETS_OFF, GETS_OFF + 0.3)),
                way: PI / 2.0,
                off: (0.0, 0.3 * flat.max(sat)),
                ..Pose::REST
            },
        );
    }
}

/// A duckling from the side, its feet at `p`, looking to the right (`dir` 1) or left (-1): fluff, a beak, and feet too big for it.
/// `wing` is the angle of its wing (a quarter turn is straight up) and how far it is stretched; `steps` (-1 to 1) which foot is
/// up; `squat` how far it is squeezed down.
#[allow(clippy::too_many_arguments)]
fn duckling(fx: &mut Fx, p: P, dir: f64, k: f64, wing: P, steps: f64, squat: f64, h: f64) {
    if k < 0.05 {
        return;
    }
    let lean = 0.13 * steps;
    let mut t = Tool::new(Place::facing(up(p, h), lean).scaled(dir * k * (1.0 + 0.8 * squat), k * (1.0 - squat)));
    for side in [-1.0, 1.0] {
        let lifts = (0.5 * steps * side).max(0.0);
        let (x, y) = (0.3 * side + 0.25 * lifts, lifts);
        t.taper(&[(0.22 * side, 0.5), (x, 0.12 + y)], 0.1 * k, 0.09 * k, BEAK_LO);
        t.slab(
            &[
                (x - 0.24, y - 0.02),
                (x + 0.2, y - 0.08),
                (x + 0.62, y - 0.02),
                (x + 0.5, 0.15 + y),
                (x, 0.26 + y),
            ],
            BEAK,
        );
    }
    t.slab(&[(-0.5, 1.2), (-1.24, 1.6), (-1.06, 1.16), (-0.6, 0.8)], YOUNG);
    // (down that stands out here and there)
    for (c, a) in [
        ((-0.6, 0.62), 3.7),
        ((-0.95, 1.2), 3.0),
        ((0.72, 0.8), 5.7),
        ((-0.22, 2.1), 2.8),
        ((-0.18, 1.72), 3.4),
    ] {
        t.taper(&[c, polar(c, a, 0.3)], 0.14 * k, 0.03 * k, YOUNG);
    }
    t.oval((-0.08, 1.02), 0.95, 0.76, YOUNG);
    t.oval((0.36, 1.98), 0.7, 0.66, YOUNG);
    for (x, lean) in [(0.2, -0.2), (0.38, 0.04), (0.52, 0.22)] {
        t.taper(&[(x, 2.52), (x + lean, 2.92)], 0.07 * k, 0.03 * k, YOUNG);
    }
    // its beak: always a little open, it always wants something
    t.slab(&[(0.9, 1.84), (1.3, 1.66), (0.92, 1.62)], BEAK_LO);
    t.slab(&[(0.9, 2.2), (1.52, 1.94), (1.46, 1.84), (0.9, 1.8)], BEAK);
    // a very big eye, and a red cheek
    t.dot((0.6, 2.14), 0.25 * k, INK).flat();
    t.dot((0.68, 2.23), 0.1 * k, WHITE).flat();
    t.dot((0.54, 2.05), 0.05 * k, WHITE).flat();
    t.oval((0.44, 1.74), 0.17, 0.1, hex(0xff9f7a)).flat();
    let (a, long) = wing;
    let at = |on: f64, across: f64| off((-0.05, 1.12), a, on * long, across);
    t.slab(
        &[
            at(-0.12, -0.24),
            at(0.5, -0.36),
            at(0.95, -0.3),
            at(0.86, -0.1),
            at(1.14, 0.0),
            at(0.88, 0.12),
            at(1.0, 0.3),
            at(0.5, 0.36),
            at(-0.12, 0.24),
        ],
        YOUNG_LO,
    );
    fx.tool(t);
}

// ---- The swan, the third time: bottoms up

/// When her head goes under, when each of her young does it after her, when her feet hit, and when they all come up again.
const DIPS: f64 = -1.25;
const KICKS: [f64; 4] = [0.0, 0.5, 1.0, 1.5];
const UP_AGAIN: f64 = 2.15;

fn dips(i: u32) -> f64 {
    DIPS + 0.3 + 0.2 * f64::from(i)
}

/// What there is to be seen of one that feeds, its head and neck under water at `p`: its behind, straight up (`up_` of it), the
/// tail on top, and two orange feet that go to and fro in the air. With a `ball`, those kick it by turns.
#[allow(clippy::too_many_arguments)]
fn bottom(fx: &mut Fx, p: P, k: f64, up_: f64, d: f64, kicks: Option<(&Strike, P)>, now: f64, col: Col) {
    if up_ < 0.05 {
        return;
    }
    // (the ring it stands in)
    for i in 0..2 {
        let u = (0.9 * now + 0.5 * f64::from(i)).fract();
        let pts: Vec<P> = (0..=24)
            .map(|j| f64::from(j) * TAU / 24.0)
            .map(|a| (p.0 + (1.0 + 0.8 * u) * k * cos(a), p.1 + (0.5 + 0.4 * u) * k * sin(a)))
            .collect();
        fx.paper().stroke(&pts, 0.12, 0.12, WHITE, 0.9 * (1.0 - u) * up_);
    }
    let rock = 0.07 * sin(9.0 * now);
    let place = Place::facing(up(p, MID + 0.4), rock).scaled(k * d, k * up_);
    let leg = |fx: &mut Fx, near: bool| {
        // its hip, and where its foot is
        let hip = place.point(if near { (0.85, 1.2) } else { (-0.35, 1.75) });
        let h = if near { MID + 0.6 } else { MID + 0.2 };
        let (way, long) = match kicks {
            Some((s, ball)) => {
                // on the ball at its own kicks, high in the air between them
                let hit = angle(hip, polar(ball, angle(ball, hip) - 0.35 * d, 0.95));
                let far = (dist(hip, ball) - 0.95).max(0.8);
                let mine = |i: usize| i.is_multiple_of(2) == near;
                let mut lifted = eio(s.on(DIPS + 0.35, -0.3));
                for (_, b) in KICKS.into_iter().enumerate().filter(|(i, _)| mine(*i)) {
                    lifted *= 1.0 - ei(s.on(b - 0.2, b)) * (1.0 - eio(s.on(b + 0.16, b + 0.5)));
                }
                let paddles = 0.16 * sin(17.0 * now + if near { 0.0 } else { PI }) * lifted;
                (hit - d * 1.75 * lifted + paddles, lerp(far, 1.5 * k, lifted))
            }
            None => {
                let swings = 0.55 * sin(21.0 * now + if near { 0.0 } else { PI });
                let lean = if near { 0.45 } else { -0.35 };
                (-PI / 2.0 + d * lean + swings, 1.25 * k)
            }
        };
        let ankle = polar(hip, way, long * up_);
        let mut t = Tool::new(Place::page(h));
        t.taper(&[hip, ankle], 0.2 * k, 0.15 * k, BEAK_LO);
        // the foot, three toes and the web between them, flat to what it hits
        let toe = |x: f64, y: f64| off(ankle, way + 0.5 * d, k * x, k * y * d);
        t.slab(
            &[
                toe(-0.16, 0.0),
                toe(0.3, -0.66),
                toe(0.55, -0.72),
                toe(0.62, -0.36),
                toe(0.86, 0.0),
                toe(0.62, 0.36),
                toe(0.55, 0.72),
                toe(0.3, 0.66),
            ],
            BEAK,
        );
        for y in [-0.6, 0.0, 0.6] {
            t.taper(
                &[toe(0.0, 0.0), toe(0.62 - 0.12 * f64::abs(y), y)],
                0.06 * k,
                0.07 * k,
                BEAK_LO,
            )
            .flat();
        }
        fx.tool(t);
    };
    leg(fx, false);
    let mut t = Tool::new(place);
    // the tail, one point of feathers; the behind itself, round where the water has it; the wings laid along it
    t.slab(
        &[
            (-0.46, 1.8),
            (-0.34, 2.62),
            (-0.16, 2.5),
            (0.06, 3.15),
            (0.2, 2.52),
            (0.4, 2.6),
            (0.46, 1.8),
        ],
        mix(col, SWAN_LO, 0.3),
    );
    let half: [P; 7] = [
        (1.2, 0.0),
        (1.42, 0.45),
        (1.38, 0.95),
        (1.06, 1.45),
        (0.72, 1.86),
        (0.4, 2.22),
        (0.0, 2.42),
    ];
    let mut body: Vec<P> = smooth(&half, 4);
    let other: Vec<P> = body.iter().rev().map(|q| (-q.0, q.1)).collect();
    body.extend(other);
    body.extend(
        (1..10)
            .map(|i| PI + PI * f64::from(i) / 10.0)
            .map(|a| (1.2 * cos(a), 0.46 * sin(a))),
    );
    t.slab(&body, col);
    let shade = if col == SWAN { SWAN_LO } else { YOUNG_LO };
    for side in [-1.0, 1.0] {
        t.slab(
            &[
                (side * 1.16, -0.1),
                (side * 1.5, 0.5),
                (side * 1.34, 1.12),
                (side * 0.8, 1.8),
                (side * 0.3, 2.3),
                (side * 0.66, 1.4),
                (side * 0.84, 0.7),
                (side * 0.82, 0.0),
            ],
            mix(col, shade, 0.6),
        );
    }
    // what a behind has
    t.taper(&[(0.0, 1.5), (0.03, 0.8)], 0.04 * k, 0.08 * k, shade).flat();
    fx.tool(t);
    // the water in front of it
    let mut t = Tool::new(Place::facing(up(p, MID + 0.5), 0.0).scaled(k, k));
    for (r, w, col) in [(1.0, 0.36, WATER), (1.09, 0.1, RIM)] {
        let front: Vec<P> = (0..=16)
            .map(|i| PI + PI * f64::from(i) / 16.0)
            .map(|a| (1.36 * r * cos(a), 0.5 * r * sin(a) + 0.06 * sin(5.0 * a + 6.0 * now)))
            .collect();
        t.taper(&front, w * k, w * k, col).flat();
    }
    fx.tool(t);
    leg(fx, true);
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

/// How far the still pool reaches round its ball, to the sides and up and down.
const POOL: P = (4.0, 3.8);
/// The light on its rim.
const RIM: Col = hex(0xb8a2ff);

/// A fat drop of black water with a bright skin, its middle at `p`, falling `way`, `r` big; drawn out behind by `tail`, and
/// pressed flat by `flat`.
fn fat_drop(fx: &mut Fx, p: P, h: f64, way: f64, r: f64, tail: f64, flat: f64) {
    if r < 0.05 {
        return;
    }
    let shape = |r: f64| -> Vec<P> {
        (0..28)
            .map(|i| {
                let a = f64::from(i) * TAU / 28.0;
                let back = seg(-cos(a), 0.35, 1.0);
                off(
                    p,
                    way,
                    r * cos(a) * (1.0 - 0.35 * flat + 1.1 * tail * back * back),
                    r * sin(a) * (1.0 + 0.3 * flat - 0.12 * tail),
                )
            })
            .collect()
    };
    let mut t = Tool::new(Place::page(h));
    t.slab(&shape(r), RIM).flat();
    t.slab(&shape(0.8 * r), WATER).flat();
    // (a gloss along its upper edge, and a small one across from it: in its middle it would be an eye)
    let gloss = |a0: f64, a1: f64, far: f64| -> Vec<P> {
        (0..=6)
            .map(|i| polar(p, lerp(a0, a1, f64::from(i) / 6.0), far * r))
            .collect()
    };
    t.taper(&gloss(-2.75, -1.35, 0.57), 0.07 * r, 0.12 * r, WHITE).flat();
    t.taper(&gloss(0.35, 1.15, 0.62), 0.05 * r, 0.05 * r, RIM).flat();
    fx.tool(t);
}

/// The pool round `c`, `k` of its size: black, dead still, its rim bright; `b` beats a ring runs out over it.
fn still_pool(fx: &mut Fx, c: P, k: f64, b: f64) {
    if k < 0.03 {
        return;
    }
    let (rx, ry) = (POOL.0 * k, POOL.1 * k);
    let mut pen = fx.paper();
    pen.oval(c, rx + 0.34, ry + 0.34, 0.0, INK, 0.55)
        .oval(c, rx + 0.24, ry + 0.24, 0.0, RIM, 1.0)
        .oval(c, rx + 0.06, ry + 0.06, 0.0, WHITE, 0.95)
        .oval(c, rx, ry, 0.0, WATER, 1.0);
    // the lamp in it, and one ring that goes out over it on every beat
    pen.oval(
        (c.0 - 0.56 * rx, c.1 - 0.62 * ry),
        0.17 * rx,
        0.075 * ry,
        -0.62,
        RIM,
        0.8,
    );
    let u = b.rem_euclid(1.0);
    for (w, a) in [(0.1, 0.55), (0.04, 0.8)] {
        let r = lerp(0.36, 0.97, u);
        let line: Vec<P> = (0..=36)
            .map(|i| {
                let a = f64::from(i) * TAU / 36.0;
                (c.0 + r * rx * cos(a), c.1 + r * ry * sin(a))
            })
            .collect();
        pen.stroke(&line, w, w, SHEEN, a * (1.0 - u));
    }
}

/// The left of the two swans' necks, balls from the ball between them, from the water to her head: as it has come up; as one
/// half of a heart; bent down to a kiss on the glass; drawn back in jealousy, and further; and what comes of that. The
/// right one is the same, mirrored.
const RISEN: [P; 6] = [
    (-2.5, 2.7),
    (-2.75, 1.6),
    (-2.75, 0.4),
    (-2.6, -0.9),
    (-2.7, -2.0),
    (-2.45, -2.75),
];
const HEART: [P; 6] = [
    (-0.4, 3.2),
    (-1.95, 1.95),
    (-3.2, 0.1),
    (-3.05, -2.1),
    (-1.85, -3.0),
    (-1.0, -2.25),
];
const KISS: [P; 6] = [
    (-0.4, 3.2),
    (-1.95, 1.95),
    (-3.2, 0.2),
    (-3.1, -1.8),
    (-2.2, -2.7),
    (-1.6, -1.8),
];
const JEALOUS: [P; 6] = [
    (-0.4, 3.2),
    (-1.95, 2.0),
    (-3.15, 0.5),
    (-3.45, -1.5),
    (-3.1, -2.9),
    (-2.2, -3.25),
];
const COILED: [P; 6] = [
    (-0.5, 3.2),
    (-2.1, 2.2),
    (-3.3, 1.1),
    (-3.9, -0.6),
    (-4.0, -2.2),
    (-3.3, -3.1),
];
const SLAPPED: [P; 6] = [
    (-0.4, 3.2),
    (-1.9, 2.5),
    (-3.0, 1.5),
    (-3.2, 0.2),
    (-2.6, -0.8),
    (-1.7, -0.75),
];
/// Where nobody is between them their heads are lower, over the empty mat: as they ask each other, and in a kiss.
const ASKING: [P; 6] = [
    (-0.4, 3.2),
    (-1.95, 1.95),
    (-3.2, 0.2),
    (-3.1, -1.8),
    (-2.3, -2.4),
    (-1.75, -1.1),
];
const CLOSE: [P; 6] = [
    (-0.4, 3.2),
    (-1.95, 1.95),
    (-3.2, 0.2),
    (-3.0, -1.7),
    (-2.1, -2.0),
    (-1.42, -0.62),
];

/// One swan's neck and head out of the water.
struct Neck {
    /// -1 for the left one, 1 for the right one.
    side: f64,
    line: [P; 6],
    /// How much of it is out of the water, 0 to 1.
    out: f64,
    /// Which way she looks: 0 across to the other one, above it down, below it up.
    looks: f64,
    /// Whether she has turned her back on the other one.
    away: bool,
    eye: Eye,
}

impl Neck {
    fn draw(&self, fx: &mut Fx, c: P, h: f64) {
        if self.out < 0.04 {
            return;
        }
        let foot = self.line[0].1;
        let line = self
            .line
            .map(|p| (c.0 - self.side * p.0, c.1 + foot + (p.1 - foot) * self.out));
        // (rings where she stands in it)
        for r in [0.62, 0.95] {
            fx.paper()
                .oval((line[0].0, line[0].1 + 0.1), r, 0.45 * r, 0.0, RIM, 0.35 / r);
        }
        fx.paper()
            .oval((line[0].0, line[0].1 + 0.1), 0.5, 0.22, 0.0, WATER, 1.0);
        let mut t = Tool::new(Place::page(h));
        let line = smooth(&line, 5);
        t.taper(&line, 0.44, 0.33, SWAN);
        let shade: Vec<P> = line.iter().map(|p| (p.0 + 0.12, p.1 + 0.06)).collect();
        t.taper(&shade[1..line.len() - 3], 0.14, 0.09, mix(SWAN, SWAN_LO, 0.8))
            .flat();
        // (she faces the middle, or turns her back on it)
        let right = (self.side < 0.0) != self.away;
        let looks = if right { self.looks } else { PI - self.looks };
        let top = if right { -1.0 } else { 1.0 };
        profile(&mut t, &|p| p, line[line.len() - 1], (looks, top), 1.2, self.eye, 1.0);
        fx.tool(t);
    }
}

/// When the two come up out of the water, and when they have found each other, beats from the one; sooner where nobody is
/// left between them since `bare`.
fn meets(bare: Option<f64>) -> (f64, f64) {
    bare.map_or((0.9, 1.65), |b| (b + 0.4, b + 1.3))
}

/// When the left one's beak is on the glass, beats from the one.
const KISSES: f64 = 2.35;

/// The two swans round `c`, `b` beats after the one: they come up, they find each other, and make their heart. Then the
/// left one gives the ball between them a kiss, and the right one has seen it: `hit` seconds ago it slapped it. Where
/// nobody is between them (`bare`), they look for it, look at each other, and give the kiss to each other.
fn duet(fx: &mut Fx, c: P, b: f64, bare: Option<f64>, hit: Option<f64>, t: f64) {
    let (comes, met) = meets(bare);
    let after = hit.unwrap_or(-1.0);
    let sinks = match bare {
        None => ei(seg(after, 0.86, 1.1)),
        Some(at) => ei(seg(b, at + 3.2, at + 3.7)),
    };
    let h = MID + 0.4;
    for side in [1.0, -1.0] {
        let left = side < 0.0;
        let late = if left { 0.0 } else { 0.08 };
        let out = pop(seg(b, comes + late, comes + 0.36 + late)) * (1.0 - sinks);
        let u = eio(seg(b, met - 0.6 + 0.5 * late, met - 0.08));
        let sway = 0.07 * sin(1.7 * t + side);
        let mut line = bend(RISEN, if bare.is_some() { ASKING } else { HEART }, u);
        let mut looks = lerp(-0.25, if bare.is_some() { 0.75 } else { 0.92 }, u);
        let mut eye = Eye {
            open: 1.0 - seg(b, met - 0.25, met - 0.1),
            look: 1.0,
            cross: 0.0,
        };
        let mut away = false;
        if bare.is_some() {
            // nobody there? they look, they look at each other; well then
            let asks = seg(b, met + 0.05, met + 0.12) * (1.0 - seg(b, met + 0.5, met + 0.55));
            let kiss = eio(seg(b, met + 0.5, met + 0.65)) * (1.0 - eio(seg(b, met + 1.3, met + 1.7)));
            line = bend(line, CLOSE, kiss);
            looks = lerp(looks, 0.12, kiss);
            eye.open = eye.open.max(asks);
        } else if left {
            let kiss = eio(seg(b, 2.15, KISSES)) * (1.0 - eio(seg(b, 2.65, 2.9)));
            line = bend(line, KISS, kiss);
            looks = lerp(looks, 0.78, kiss);
            // (oh. She has been seen; and when it comes, she is out of its way)
            let caught = eio(seg(b, 3.2, 3.32));
            let duck = eio(seg(b, 3.82, 4.0));
            line = bend(line, RISEN, duck);
            looks = lerp(lerp(looks, 0.2, caught), -0.1, duck);
            eye.open = eye.open.max(seg(b, 3.2, 3.26));
        } else {
            // she sees it, she looks daggers, she draws back slowly, she trembles with it; and then
            let seen = eio(seg(b, 2.5, 2.7));
            let back = eio(seg(b, 2.95, 3.35)) + 0.05 * sin(40.0 * t) * seg(b, 3.3, 3.5);
            let swing = ei(seg(b, 3.8, 4.0));
            line = bend(bend(bend(line, JEALOUS, seen), COILED, back), SLAPPED, swing);
            looks = lerp(lerp(looks, 0.62, seen), 0.15, swing);
            eye = Eye {
                open: eye.open.max(seg(b, 2.45, 2.52)),
                look: 1.0,
                cross: seg(b, 2.68, 2.8),
            };
        }
        if after >= 0.0 {
            // back to back, beaks in the air, not a look
            let turns = seg(after, 0.4, 0.56);
            line = bend(line, RISEN, eio(turns));
            away = turns > 0.4;
            looks = lerp(looks, -0.75, seg(after, 0.4, 0.48));
            eye = Eye {
                open: if turns > 0.4 { 0.0 } else { 1.0 },
                look: 1.0,
                cross: if turns > 0.4 || left { 0.0 } else { 1.0 },
            };
        }
        let line = line.map(|p| (p.0 + sway * seg(-p.1, -3.0, 2.0), p.1));
        Neck {
            side,
            line,
            out,
            looks,
            away,
            eye,
        }
        .draw(fx, c, h);
    }
}

/// From where on nobody is on the pool: since the ball it was for popped, or was not there; else it wears it ([`still`]).
fn nobody(s: &Strike) -> Option<f64> {
    if !s.given.iter().any(|g| g.what == Wear::Left) {
        return Some(0.0);
    }
    (s.blows.iter())
        .find(|b| b.popped && b.i == s.blows.iter().position(|x| x.ball == b.ball && x.popped).unwrap_or(b.i))
        .filter(|b| s.given.iter().any(|g| g.ball == b.ball))
        .map(|b| 0.5 * b.slot as f64)
}

fn still_water(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, end) = shot.at(1.0);
    let c = s.blows.first().map_or(off(touch, end, 1.0, 0.0), |b| b.at);
    // a drop swells out of its bell, and goes over the page in leaps, a beat each, bigger every time it has touched it
    let stops = [(-3.5, 0.0), (-3.0, 0.14), (-2.0, 0.42), (-1.0, 0.7), (0.0, 1.0)];
    let high = [0.7, 1.7, 2.3, 4.6];
    let swells = s.on(-4.0, -3.5);
    fx.pose(
        s.who,
        Pose {
            roll: 26.0 * s.dir() * (eio(swells) - eio(s.on(-3.4, -2.8))),
            squash: 0.12 * bump(s.on(-3.6, -3.2)),
            way: s.way,
            ..Pose::REST
        },
    );
    for (i, (b, u)) in stops[1..4].iter().enumerate() {
        let age = s.since(*b);
        let dries = 1.0 - seg(age, 0.9, 1.7);
        if age < 0.0 || dries <= 0.0 {
            continue;
        }
        let p = shot.at(*u).0;
        let r = (0.6 + 0.12 * i as f64) * pop(seg(age, 0.0, 0.16));
        fx.paper()
            .oval(p, 1.3 * r + 0.16, r + 0.14, 0.0, RIM, 0.95 * dries)
            .oval(p, 1.3 * r, r, 0.0, WATER, dries)
            .oval(
                (p.0 - 0.4 * r, p.1 - 0.3 * r),
                0.3 * r,
                0.12 * r,
                -0.3,
                SHEEN,
                0.9 * dries,
            );
        fx.crown(
            up(p, LOW - 0.2),
            1.7 + 0.25 * i as f64,
            seg(age, 0.0, 0.34),
            RIM,
            s.seed + i as u64,
        );
        fx.shock(p, 2.4, seg(age, 0.0, 0.4), RIM);
    }
    if s.age < 0.0 {
        if s.b < -3.5 {
            let p = polar(s.me, s.way, 0.9 + 0.5 * swells);
            fat_drop(fx, p, MID + 0.4, s.way, 0.85 * pop(swells), 0.7 * swells, 0.0);
        } else {
            let i = stops.iter().rposition(|x| s.b >= x.0).unwrap_or(0).min(3);
            let f = s.on(stops[i].0, stops[i + 1].0);
            let (mut p, way) = shot.at(lerp(stops[i].1, stops[i + 1].1, f));
            if i == 3 {
                p = along(p, c, f);
            }
            let r = 0.85 + 0.17 * i as f64;
            let flat = if i > 0 { fade(s.since(stops[i].0), 0.18) } else { 0.0 };
            let h = high[i] * bump(f);
            fx.pool(p, 1.6 * r, RIM, 0.5);
            fat_drop(fx, (p.0, p.1 - 0.35 * h), MID + 0.3 + h, way, r, 0.75 * bump(f), flat);
        }
        return;
    }
    let bare = nobody(s);
    for b in &s.blows {
        if b.age < 0.0 || dist(b.at, c) > 0.7 {
            continue;
        }
        let one = s.seed + 3 * b.i as u64;
        if b.slot == 0 {
            // SPLASH, in the very frame of the one
            let u = seg(b.now, 0.0, 0.42).max(0.16);
            fx.crown(up(c, LOW), 4.6, u, RIM, one);
            fx.crown(up(c, LOW + 0.1), 3.7, u, WATER, one);
            fx.splash(up(c, MID), None, b.now, 0.9, 13, 9.0, RIM, one);
        } else {
            // plip: the last of it
            fx.crown(up(c, LOW + 0.2), 2.1, seg(b.age, 0.0, 0.4).max(0.05), RIM, one);
            fx.shock(c, 3.4, seg(b.age, 0.0, 0.5), SHEEN);
        }
    }
    if let Some(b) = s
        .blows
        .iter()
        .find(|b| b.above && b.slot > 0 && b.age < 0.0 && dist(b.at, c) < 0.7)
    {
        let u = seg(b.age, -0.42, 0.0);
        if u > 0.0 {
            fat_drop(
                fx,
                (c.0, c.1 - 3.0 * (1.0 - ei(u))),
                MID + 0.5 + 5.0 * (1.0 - ei(u)),
                PI / 2.0,
                0.5,
                0.8,
                0.0,
            );
        }
    }
    if s.blows.is_empty() {
        fx.crown(up(c, LOW), 4.2, seg(s.now, 0.0, 0.6).max(0.1), RIM, s.seed);
    }
    // the ball wears the rest of it ([`still`]); where it is gone, it plays without it
    if let Some(at) = bare.filter(|&at| s.b >= at) {
        still_pool(
            fx,
            c,
            pop(seg(s.age, 0.0, 0.34)) * (1.0 - eio(s.on(at + 3.5, 4.4))),
            s.b,
        );
        duet(fx, c, s.b, Some(at), None, s.t);
    }
}

/// The still water round a ball until its charge goes off, the two swans and their heart over it, and the slap.
fn still(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    let c = w.at;
    let goes = w.ended.unwrap_or(-1.0);
    if goes >= 0.0 && w.b - goes / w.beat < 3.7 {
        // (it popped before: its turn draws the rest, without it)
        return;
    }
    let b = if goes < 0.0 { w.b.min(3.99) } else { 4.0 };
    let k = pop(seg(w.age, 0.0, 0.34)) * (1.0 - eio(seg(goes, 0.84, 1.18)));
    still_pool(fx, c, k, w.b);
    duet(fx, c, b, None, w.ended, w.t);
    // it floats there, and does not know where to look; the kiss makes it blush, and what comes then it sees too late
    let floats = seg(b, 0.6, 1.2) * if goes < 0.0 { 1.0 } else { 0.0 };
    let tick = ring(w.age - KISSES * w.beat, 5.0, 0.35);
    let slap = if goes < 0.0 {
        0.0
    } else {
        eo(seg(goes, 0.0, 0.12)) * (1.0 - eio(seg(goes, 0.3, 0.65)))
    };
    fx.pose(
        w.ball,
        Pose {
            off: (
                0.12 * floats * sin(2.1 * w.t) - 0.75 * slap,
                0.1 * floats * sin(1.6 * w.t + 1.0) + 0.1 * tick + 0.2 * slap,
            ),
            size: 1.0 - 0.06 * floats,
            squash: if goes < 0.0 { 0.0 } else { -0.3 * fade(goes, 0.16) },
            way: 0.25,
            roll: 7.0 * floats * sin(1.9 * w.t) + 8.0 * tick - 34.0 * slap,
            ..Pose::REST
        },
    );
    if goes < 0.0 {
        // the kiss: a small bright ring on the glass
        let u = seg(b, KISSES, KISSES + 0.45);
        if u > 0.0 && u < 1.0 {
            let at = polar(c, -PI * 0.68, 0.85);
            fx.ring3(
                up(at, MID + 0.9),
                0.3 + 0.75 * eo(u),
                0.12 * (1.0 - u),
                hex(0xff8fb4),
                1.0,
            );
            fx.lit(up(c, 3.0), hex(0xff8fb4), 0.8 * bump(u), 3.5);
        }
        return;
    }
    // SLAP
    fx.star(up(polar(c, -0.35, 1.25), LOW + 0.3), 2.3, WHITE, goes, w.seed);
    fx.splash(up(c, LOW), Some(PI), goes, 0.8, 9, 7.0, RIM, w.seed + 1);
    feathers(fx, (c.0 + 1.6, c.1 - 0.6), goes, 6, w.seed + 3);
}

/// What stays of it: three lines the water left as it dried.
fn tides(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let line = |k: f64| -> Vec<P> {
        (0..=40)
            .map(|i| {
                let a = f64::from(i) * TAU / 40.0;
                (b.at.0 + k * POOL.0 * cos(a), b.at.1 + k * POOL.1 * sin(a))
            })
            .collect()
    };
    let mut pen = fx.stain();
    for (k, a) in [(1.0, 0.5), (0.8, 0.4), (0.58, 0.35)] {
        pen.poly(&line(k), hex(0xcfc8da), a);
    }
    let mut pen = fx.paper();
    for k in [1.0, 0.8, 0.58] {
        pen.stroke(&line(k), 0.08, 0.08, hex(0x6d6580), 0.5);
    }
}

// ---- SWAN SONG

/// Satin shoes, silk stockings, and the pink of the lowest skirt of her tutu.
const SATIN: Col = hex(0xf2608f);
const SILK: Col = hex(0xffd2d6);
const TULLE: Col = hex(0xf6cfe0);
/// The roses she gets, their leaves and their paper.
const ROSE: Col = hex(0xe3263f);
const LEAF: Col = hex(0x4aa352);
/// How big she is, standing on her toes: 1 is 5.6 balls from them to the top of her head.
const DIVA: f64 = 0.9;

/// Her neck as she stands: proud, thrown back in her grief, stretched up as she dies, and hanging. From its root in her
/// breast to her head, balls to the way she looks and up from her toes.
const PROUD: [P; 6] = [
    (0.22, 2.8),
    (0.72, 3.3),
    (0.6, 3.95),
    (0.12, 4.45),
    (0.12, 5.0),
    (0.5, 5.25),
];
const GRIEF: [P; 6] = [
    (0.2, 2.8),
    (0.42, 3.4),
    (0.15, 3.95),
    (-0.4, 4.3),
    (-0.72, 4.75),
    (-0.5, 5.15),
];
const LAST: [P; 6] = [
    (0.2, 2.8),
    (0.36, 3.45),
    (0.28, 4.1),
    (0.16, 4.75),
    (0.2, 5.3),
    (0.36, 5.75),
];
const HANGS: [P; 6] = [
    (0.25, 2.8),
    (0.85, 3.3),
    (1.5, 3.3),
    (1.95, 2.85),
    (2.05, 2.25),
    (2.0, 1.8),
];

/// How far the lamp goes down for her last scene, and how much brighter her colours must be there to stay what they are: she
/// has a light of her own, and is the whitest thing on the page.
const DARK: f64 = 0.5;

fn darkness(s: &Strike) -> f64 {
    DARK * eio(s.on(-4.0, -2.4)) * (1.0 - eio(s.on(2.8, 4.4)))
}

fn shine(s: &Strike) -> f64 {
    1.0 / (1.0 - 0.75 * darkness(s))
}

fn bright(col: Col, shine: f64) -> Col {
    col.map(|c| c * shine)
}

/// Point for point from `a` to `b`.
fn bend(a: [P; 6], b: [P; 6], u: f64) -> [P; 6] {
    std::array::from_fn(|i| along(a[i], b[i], u))
}

/// A great wing along the arm `at` (shoulder, elbow, tip), its feathers hanging to the side `side` of it, `w` long: spread
/// like fingers at its tip, close at the shoulder. `q` lays it on the tool's page, `k` is how big that makes it.
fn arm(t: &mut Tool, q: &impl Fn(P) -> P, at: [P; 3], side: f64, (w, k): (f64, f64), col: Col) {
    let lead = smooth(&at, 4);
    let n = lead.len() - 1;
    let feather = |i: usize| -> (P, P) {
        let u = i as f64 / n as f64;
        let way = angle(lead[i.saturating_sub(1)], lead[(i + 1).min(n)]);
        let to = polar(lead[i], way + side * lerp(1.75, 0.3, u), w * lerp(0.62, 1.12, u));
        (lead[i], to)
    };
    let mut pts = lead.clone();
    for i in (0..=n).rev() {
        let (root, tip) = feather(i);
        pts.push(tip);
        if i > 0 {
            // (the notch between this feather and the next)
            let (r2, t2) = feather(i - 1);
            pts.push(along(along(root, r2, 0.5), along(tip, t2, 0.5), 0.74));
        }
    }
    t.slab(&pts.iter().map(|&p| q(p)).collect::<Vec<_>>(), col);
    for i in 1..=n {
        let (root, tip) = feather(i);
        t.taper(
            &[q(along(root, tip, 0.3)), q(along(root, tip, 0.86))],
            0.035 * k,
            0.045 * k,
            SWAN_DK,
        )
        .flat();
    }
    t.taper(&lead.iter().map(|&p| q(p)).collect::<Vec<_>>(), 0.2 * k, 0.09 * k, col);
}

/// Her eye: how far it is open (0 shut, her lashes on her cheek), and where it looks, -1 back to 1 ahead.
#[derive(Clone, Copy)]
struct Eye {
    open: f64,
    look: f64,
    /// How cross she is, 0 to 1: her brow comes down over it.
    cross: f64,
}

const ASLEEP: Eye = Eye {
    open: 0.0,
    look: 0.0,
    cross: 0.0,
};

/// Her head from the side at `at`, looking `looks`, `top` 1 with its crown to the left of that way and -1 to the right.
fn profile(t: &mut Tool, q: &impl Fn(P) -> P, at: P, (looks, top): (f64, f64), k: f64, eye: Eye, shine: f64) {
    let h = |x: f64, y: f64| q(off(at, looks, k * x, k * top * y));
    let all = |pts: &[P]| -> Vec<P> { pts.iter().map(|p| h(p.0, p.1)).collect() };
    t.slab(
        &all(&[
            (0.34, 0.22),
            (0.62, 0.18),
            (0.98, 0.02),
            (1.34, -0.1),
            (1.36, -0.24),
            (1.0, -0.27),
            (0.34, -0.26),
        ]),
        bright(BEAK, shine),
    )
    .slab(
        &all(&[(0.34, -0.08), (1.32, -0.18), (1.0, -0.28), (0.34, -0.28)]),
        BEAK_LO,
    )
    .flat();
    let skull = [
        (-0.54, -0.02),
        (-0.44, 0.3),
        (-0.12, 0.47),
        (0.24, 0.42),
        (0.5, 0.18),
        (0.52, -0.1),
        (0.3, -0.34),
        (-0.1, -0.4),
        (-0.42, -0.28),
    ];
    t.slab(&all(&skull), bright(SWAN, shine));
    t.slab(
        &all(&[(0.22, 0.02), (0.44, 0.27), (0.66, 0.18), (0.6, -0.26), (0.38, -0.28)]),
        INK,
    )
    .flat();
    t.dot(h(0.56, 0.24), 0.13 * k, INK).flat();
    // the eye, painted as for the stage: lashes one sees from the last row
    let e = (0.06, 0.1);
    if eye.open < 0.2 {
        let lid: Vec<P> = smooth(&[h(-0.16, 0.12), h(0.04, -0.03), h(0.26, 0.1)], 3);
        t.taper(&lid, 0.055 * k, 0.055 * k, INK).flat();
        for (x, y) in [(-0.2, -0.16), (0.02, -0.26), (0.24, -0.16)] {
            t.taper(&[h(e.0 + 0.7 * x, -0.02), h(e.0 + x, y)], 0.04 * k, 0.025 * k, INK)
                .flat();
        }
    } else {
        let r = 0.27 * eye.open;
        t.dot(h(e.0, e.1), (r + 0.06) * k, INK).flat();
        t.dot(h(e.0, e.1), r * k, WHITE).flat();
        t.dot(h(e.0 + 0.12 * eye.look, e.1 - 0.02), 0.13 * k, INK).flat();
        for (x, y) in [(-0.3, 0.24), (-0.1, 0.38), (0.12, 0.38)] {
            t.taper(
                &[h(e.0 + 0.6 * x, e.1 + 0.6 * y), h(e.0 + x, e.1 + y)],
                0.045 * k,
                0.03 * k,
                INK,
            )
            .flat();
        }
        if eye.cross > 0.0 {
            // (half an eye is under it)
            let y = lerp(0.42, 0.24, eye.cross);
            t.slab(
                &all(&[(-0.3, y + 0.1), (0.4, y - 0.12), (0.34, y + 0.1), (-0.12, y + 0.2)]),
                SWAN,
            )
            .flat();
            t.taper(&[h(-0.32, y + 0.14), h(0.42, y - 0.12)], 0.06 * k, 0.09 * k, INK)
                .flat();
        }
    }
}

/// A ballet skirt round `c`, `rx` by `ry`: three stiff frills, one over the other. `q` lays it on the tool's page.
fn tutu(t: &mut Tool, q: &impl Fn(P) -> P, c: P, (rx, ry): P, down: f64, shine: f64) {
    for (i, (r, dy, col)) in [(1.0, 0.3, TULLE), (0.97, 0.12, SWAN_LO), (0.92, -0.08, SWAN)]
        .into_iter()
        .enumerate()
    {
        let frill: Vec<P> = (0..32)
            .map(|j| {
                let a = (f64::from(j) + 0.5 * i as f64) * TAU / 32.0;
                let r = r * if j % 2 == 0 { 1.0 } else { 0.86 };
                q((c.0 + r * rx * cos(a), c.1 + r * ry * sin(a) + down * dy * ry))
            })
            .collect();
        t.slab(&frill, bright(col, shine));
    }
}

/// The swan as a ballerina, on the tips of her toes, seen from the side.
struct Diva {
    /// Which way she looks: 1 to the right, -1 to the left.
    dir: f64,
    k: f64,
    /// How far she leans forward from her hips, radians.
    lean: f64,
    neck: [P; 6],
    /// Which way her head looks: 0 straight ahead, above it up.
    looks: f64,
    eye: Eye,
    /// Her wings, the far one and the near one: elbow and tip.
    far: [P; 2],
    near: [P; 2],
    /// Whether the feathers of the near one hang to its other side, away from her neck: when it is at her brow.
    turned: bool,
    /// Where she is in her small quick steps, and how big they are.
    steps: (f64, f64),
    shine: f64,
}

/// How long her legs are under what was drawn on her knees.
const LEGS: f64 = 0.75;

/// Wings as she holds them: let down behind her, one at her brow, thrown up, folded before her breast.
const DOWN: [P; 2] = [(-0.95, 2.45), (-1.75, 2.2)];
const BROW: [P; 2] = [(1.75, 3.5), (0.35, 5.35)];
const AWAY: [P; 2] = [(-1.2, 3.2), (-2.3, 3.35)];
const FLUNG: [P; 2] = [(-1.0, 3.9), (-1.5, 5.1)];
const HIGH_UP: [P; 2] = [(0.95, 3.9), (1.45, 5.0)];

fn hold(a: [P; 2], b: [P; 2], u: f64) -> [P; 2] {
    [along(a[0], b[0], u), along(a[1], b[1], u)]
}

impl Diva {
    /// Draws her standing on her toes at `p`, `h` high.
    fn draw(&self, fx: &mut Fx, p: P, h: f64) {
        let k = self.k;
        let mut t = Tool::new(Place::facing(up(p, h), 0.0).scaled(self.dir * k, k));
        // (what is over her hips leans)
        let (c, s) = (cos(-self.lean), sin(-self.lean));
        let q = |p: P| -> P {
            let (x, y) = (p.0, p.1 - 1.7);
            (x * c - y * s, 1.7 + LEGS + x * s + y * c)
        };
        let still = |p: P| (p.0, p.1 + LEGS);
        let own = |col: Col| bright(col, self.shine);
        // her legs, in silk, and her shoes: two steps a moment, on their very tips
        for i in 0..2 {
            let side = if i == 0 { 1.0 } else { -1.0 };
            let u = side * sin(self.steps.0);
            let x = side * 0.2 + 0.2 * self.steps.1 * u;
            let y = 0.18 * self.steps.1 * u.max(0.0);
            t.taper(
                &[(side * 0.16, 1.7 + LEGS), (x + 0.05, 1.4 + y), (x, 0.5 + y)],
                0.2,
                0.14,
                own(SILK),
            );
            t.slab(
                &[
                    (x - 0.21, 0.72 + y),
                    (x + 0.21, 0.72 + y),
                    (x + 0.21, 0.34 + y),
                    (x + 0.1, y),
                    (x - 0.1, y),
                    (x - 0.21, 0.34 + y),
                ],
                own(SATIN),
            );
            for (a, b) in [(0.84, 1.06), (1.06, 0.84)] {
                t.taper(&[(x - 0.14, a + y), (x + 0.15, b + y)], 0.045, 0.045, SATIN)
                    .flat();
            }
        }
        let far = [(0.1, 2.75), self.far[0], self.far[1]];
        arm(&mut t, &q, far, 1.0, (0.85, 1.0), own(SWAN_LO));
        // her tail over the skirt, then her breast
        t.slab(
            &[
                (-0.4, 1.95),
                (-1.35, 2.75),
                (-1.2, 2.35),
                (-1.65, 2.3),
                (-1.3, 2.0),
                (-0.4, 1.75),
            ]
            .map(q),
            own(SWAN_LO),
        );
        let tilt = |p: P| -> P { along(still(p), q(p), 0.45) };
        tutu(&mut t, &tilt, (-0.05, 1.8), (2.05, 0.5), -1.0, self.shine);
        let breast = [
            (-0.42, 1.8),
            (-0.66, 2.2),
            (-0.6, 2.7),
            (-0.25, 3.05),
            (0.25, 3.15),
            (0.68, 2.85),
            (0.76, 2.35),
            (0.46, 1.8),
        ]
        .map(q);
        t.slab(&smooth(&breast, 3), own(SWAN));
        t.taper(&[q((0.62, 2.7)), q((0.62, 2.35)), q((0.42, 1.98))], 0.07, 0.05, SWAN_LO)
            .flat();
        let line: Vec<P> = smooth(&self.neck, 4).into_iter().map(q).collect();
        t.taper(&line, 0.34, 0.23, own(SWAN));
        let shade: Vec<P> = line.iter().map(|p| (p.0 + 0.1, p.1 - 0.06)).collect();
        t.taper(&shade[..line.len() - 2], 0.1, 0.06, mix(SWAN, SWAN_LO, 0.75))
            .flat();
        let tip = line[line.len() - 1];
        let looks = (self.looks - self.lean, 1.0);
        profile(&mut t, &|p| p, tip, looks, 0.95, self.eye, self.shine);
        let near = [(-0.1, 2.78), self.near[0], self.near[1]];
        let side = if self.turned { -1.0 } else { 1.0 };
        arm(&mut t, &q, near, side, (0.9, 1.0), own(SWAN));
        fx.tool(t);
    }
}

/// Her neck as she lies there: straight up yet, and flopped down beside her. Balls beside and below the ball she fell on,
/// `x` to the side she came from.
const STILL_UP: [P; 6] = [
    (0.35, -0.95),
    (0.4, -1.7),
    (0.15, -2.3),
    (0.05, -2.9),
    (0.2, -3.4),
    (0.5, -3.65),
];
const FLOPPED: [P; 6] = [
    (0.6, -0.85),
    (1.6, -1.5),
    (2.75, -1.3),
    (3.35, -0.3),
    (3.3, 0.85),
    (3.05, 1.7),
];

/// The great flat swan on whoever lies under her.
struct Flat {
    /// The side she came from: 1 to the right of the ball, -1 to the left: her neck falls there.
    side: f64,
    /// How far her neck is down, 0 to 1.
    neck: f64,
    eye: Eye,
    /// For each wing, the left and the right one: which way it lies (radians off straight to the side), and how far it is
    /// lifted, 0 to 1.
    wings: [(f64, f64); 2],
    /// How flat she is: 1 lying, more as she strikes the page.
    flat: f64,
    shine: f64,
}

impl Flat {
    /// The two wings' arms round `c`: shoulder, elbow, tip, and the side their feathers hang to.
    fn arms(&self, c: P) -> [([P; 3], f64); 2] {
        std::array::from_fn(|i| {
            let side = if i == 0 { -1.0 } else { 1.0 };
            let (turned, lifted) = self.wings[i];
            let way = if i == 0 { PI - turned } else { turned };
            let far = self.flat * (1.0 - 0.45 * lifted);
            let from = (c.0 + side * 0.75, c.1 + 0.15);
            let elbow = off(from, way, 2.3 * far, -side * 0.55);
            ([from, elbow, off(from, way, 4.7 * far, -side * 0.1)], side)
        })
    }

    /// The part under the ball: her legs, her skirt, her wings, her breast.
    fn under(&self, fx: &mut Fx, c: P, h: f64, k: f64) {
        let q = |p: P| -> P { (c.0 + k * (p.0 - c.0), c.1 + k * (p.1 - c.1)) };
        let at = |x: f64, y: f64| q((c.0 + x, c.1 + y));
        let own = |col: Col| bright(col, self.shine);
        let mut t = Tool::new(Place::page(h));
        for side in [-1.0, 1.0] {
            let (knee, toe) = ((side * 0.75, 3.5), (side * 1.5, 4.55));
            t.taper(
                &[at(side * 0.4, 2.4), at(knee.0, knee.1), at(toe.0, toe.1)],
                0.22 * k,
                0.15 * k,
                own(SILK),
            );
            let way = 0.5 * PI - side * 0.75;
            let toe = (c.0 + toe.0, c.1 + toe.1);
            let shoe = [
                (-0.2, 0.22),
                (0.3, 0.22),
                (0.72, 0.1),
                (0.72, -0.1),
                (0.3, -0.22),
                (-0.2, -0.22),
            ]
            .map(|p| q(off(toe, way, p.0, p.1)));
            t.slab(&shoe, own(SATIN));
        }
        t.slab(
            &[
                at(-0.5, 3.0),
                at(-0.7, 4.1),
                at(-0.2, 3.75),
                at(0.0, 4.35),
                at(0.2, 3.75),
                at(0.7, 4.1),
                at(0.5, 3.0),
            ],
            own(SWAN_LO),
        );
        tutu(&mut t, &q, (c.0, c.1 + 2.35), (2.35 * self.flat, 1.2), 1.0, self.shine);
        for (arm_, side) in self.arms(c) {
            arm(&mut t, &q, arm_, side, (1.8, k), own(SWAN));
        }
        t.oval(at(0.0, 0.7), 1.6 * k, 2.0 * k, own(SWAN));
        t.taper(
            &[at(-1.2, 1.35), at(-0.7, 2.2), at(0.0, 2.5), at(0.7, 2.2), at(1.2, 1.35)],
            0.06 * k,
            0.06 * k,
            SWAN_LO,
        )
        .flat();
        fx.tool(t);
    }

    /// The part over it: the feathers of her breast it looks out of, her neck, her head.
    fn over(&self, fx: &mut Fx, c: P, h: f64) {
        let mut t = Tool::new(Place::page(h));
        // (a ruff of her breast's feathers over its lower rim: it lies under her, not on her)
        let mut ruff: Vec<P> = (0..=12)
            .map(|i| {
                let u = f64::from(i) / 12.0;
                let tuft = if i % 2 == 0 { 0.0 } else { 0.24 };
                (c.0 + lerp(-1.15, 1.15, u), c.1 + 0.34 + 0.42 * bump(u) - tuft)
            })
            .collect();
        ruff.extend((0..=10).map(|i| {
            let u = f64::from(i) / 10.0;
            polar(c, lerp(0.3, PI - 0.3, u), lerp(1.2, 1.62, bump(u)))
        }));
        t.slab(&ruff, bright(SWAN, self.shine));
        let line = bend(STILL_UP, FLOPPED, self.neck).map(|p| (c.0 + self.side * p.0, c.1 + p.1));
        let line = smooth(&line, 4);
        t.taper(&line, 0.4, 0.29, bright(SWAN, self.shine));
        let shade: Vec<P> = line.iter().map(|p| (p.0 + 0.06, p.1 + 0.12)).collect();
        t.taper(&shade[2..line.len() - 2], 0.12, 0.08, mix(SWAN, SWAN_LO, 0.75))
            .flat();
        // (her head follows her neck down; it lies on its side, its beak in the dust)
        let looks = if self.side > 0.0 {
            lerp(-0.3, 1.35, self.neck)
        } else {
            lerp(PI + 0.3, PI - 1.35, self.neck)
        };
        profile(
            &mut t,
            &|p| p,
            line[line.len() - 1],
            (looks, -self.side),
            1.25,
            self.eye,
            self.shine,
        );
        fx.tool(t);
    }
}

/// A bunch of roses in its paper, the flowers at `at`, `way` where they point.
fn roses(fx: &mut Fx, at: P3, way: f64, k: f64) {
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    for (x, y) in [(-0.35, 0.95), (0.35, 0.85), (0.6, 0.0), (0.3, -0.9), (-0.4, -0.95)] {
        t.oval((x, y), 0.42, 0.26, LEAF);
    }
    t.slab(
        &[
            (-2.1, 0.32),
            (-1.9, 0.0),
            (-2.1, -0.32),
            (-0.1, -1.0),
            (0.1, 0.0),
            (-0.1, 1.0),
        ],
        CORSAGE,
    );
    t.slab(
        &[(-2.1, -0.32), (-1.9, 0.0), (0.1, 0.0), (-0.1, -1.0)],
        mix(CORSAGE, SWAN_DK, 0.35),
    )
    .flat();
    t.bar(-1.55, -0.42, -1.2, 0.42, SATIN);
    for (x, y) in [(-0.1, 0.62), (0.32, 0.36), (-0.1, -0.62), (0.32, -0.36), (0.1, 0.0)] {
        t.dot((x, y), 0.36, ROSE);
        t.dot((x + 0.03, y + 0.04), 0.17, mix(ROSE, WHITE, 0.45)).flat();
        t.dot((x + 0.05, y + 0.02), 0.08, ROSE).flat();
    }
    fx.tool(t);
}
const CORSAGE: Col = hex(0xfdf3dc);

/// Where she comes down: on the ball it hits.
fn middle(s: &Strike) -> P {
    s.blows.first().map_or(s.spot(), |b| b.at)
}

/// The beat from which the ball she fell on is gone, if it is.
fn left_bare(s: &Strike) -> Option<f64> {
    let c = middle(s);
    (s.blows.iter())
        .find(|b| b.popped && dist(b.at, c) < 0.7)
        .map(|b| 0.5 * b.slot as f64)
        .or(s.blows.is_empty().then_some(0.0))
}

/// When she is on her feet again: at once, as the roses come; sooner where nobody is left under her.
fn gets_up(s: &Strike) -> f64 {
    left_bare(s).map_or(2.55, |b| (b + 0.6).max(0.9))
}

/// Where the roses land, and when.
fn thanks(s: &Strike) -> (P, f64) {
    let c = middle(s);
    let y = (c.1 + 3.3).min(s.page.1 - 0.9);
    (
        (c.0 + 0.9 * s.dir(), y),
        gets_up(s) + if left_bare(s).is_some() { 0.75 } else { -0.25 },
    )
}

/// How her wings lie: each toward the ball that its blow strikes, and lifted until then; else straight to the side.
fn wings(s: &Strike) -> [(f64, f64); 2] {
    let c = middle(s);
    let mut lie = [(0.1, 0.0), (0.1, 0.0)];
    for (i, lies) in lie.iter_mut().enumerate() {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let hit = (s.blows.iter()).find(|b| dist(b.at, c) > 1.0 && (b.at.0 - c.0) * side >= 0.0 && dist(b.at, c) < 7.0);
        if let Some(b) = hit {
            let a = angle((0.0, 0.0), ((b.at.0 - c.0).abs(), b.at.1 - c.1));
            let when = 0.5 * b.slot as f64;
            // (it lies beside her first, rises before its blow, and comes down on it)
            let up_ = eio(s.on(when - 0.45, when - 0.12)) * (1.0 - ei(s.on(when - 0.12, when)));
            let goes = eio(s.on(when - 0.45, when - 0.1));
            *lies = (lerp(0.1, a.clamp(-1.25, 1.1), goes), up_);
        }
    }
    lie
}

/// How long she falls, beats: some frames, for so much white may not be there all at once.
const FALLS: f64 = 0.36;

fn swan_song(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let (c, d) = (middle(s), s.dir());
    let ups = gets_up(s);
    fx.dim(darkness(s));
    // where she stands: she comes on in little steps, staggers one way, staggers the other, and stops beside the ball
    let lane = |u: f64| {
        let p = along(s.me, c, u);
        (p.0, (p.1 + 2.8).clamp(6.0, s.page.1 - 0.4))
    };
    let over = (c.0 - 2.3 * d, (c.1 + 2.3).clamp(6.0, s.page.1 - 0.4));
    let far = dist(s.me, c).max(1.0);
    let marks = [
        (-4.0, lane(0.06)),
        (-3.35, lane(0.42 - 0.9 / far)),
        (-2.75, lane(0.42 - 1.7 / far)),
        (-2.3, lane(0.42 + 1.1 / far)),
        (-1.7, lane(0.42 + 1.9 / far)),
        (-1.05, over),
    ];
    let i = marks.iter().rposition(|m| s.b >= m.0).unwrap_or(0).min(marks.len() - 2);
    let toes = along(marks[i].1, marks[i + 1].1, eio(s.on(marks[i].0, marks[i + 1].0)));
    // the one lamp that is left follows her
    let light = eio(s.on(-3.9, -3.2)) * (1.0 - eio(s.on(3.3, 4.3)));
    let round = along((toes.0, toes.1 - 2.6), (c.0, c.1 + 0.8), eio(s.on(-0.3, 0.5)));
    if light > 0.02 {
        let r = lerp(3.4, 6.0, eio(s.on(0.0, 1.0))) * lerp(0.6, 1.0, light);
        fx.light()
            .disc(round, r, hex(0xfff3d8), 0.17 * light)
            .disc(round, 0.93 * r, hex(0xfff3d8), 0.13 * light);
        fx.lit(up(round, 4.0), hex(0xfff3e0), 0.75 * light, 1.3 * r);
    }
    // its player plays her tune, swaying with it
    let plays = s.on(-4.0, -3.5) * (1.0 - s.on(-0.4, 0.0));
    fx.pose(
        s.who,
        Pose {
            roll: 13.0 * plays * sin(0.5 * PI * s.b),
            off: (0.16 * plays * sin(0.5 * PI * s.b), 0.0),
            size: 1.0 + 0.05 * plays * bump((0.5 * s.b).rem_euclid(1.0)),
            ..Pose::REST
        },
    );
    if s.b < -FALLS {
        dies(fx, s, toes);
    } else {
        lies_there(fx, s, c, ups, over);
    }
}

/// Up to the one: her great scene.
fn dies(fx: &mut Fx, s: &Strike, toes: P) {
    let d = s.dir();
    let (left, right, last) = (
        eio(s.on(-3.3, -2.95)) * (1.0 - eio(s.on(-2.7, -2.35))),
        eio(s.on(-2.35, -1.95)) * (1.0 - eio(s.on(-1.65, -1.2))),
        eio(s.on(-1.15, -0.75)),
    );
    let falls = s.on(-FALLS - 0.3, -FALLS);
    let trembles = last * (1.0 - falls);
    let walks = [(-4.0, -3.3), (-2.72, -2.32), (-1.72, -1.05)]
        .iter()
        .map(|&(a, b)| bump(s.on(a, b)))
        .fold(0.0, f64::max);
    let neck = bend(bend(bend(PROUD, GRIEF, left), HANGS, 0.75 * right), LAST, last);
    let shake = trembles * sin(s.t * 74.0);
    let who = Diva {
        dir: d,
        k: DIVA * pop(s.on(-4.0, -3.55)).max(0.05),
        lean: -0.3 * left + 0.24 * right + 0.06 * shake + 0.75 * ei(falls) - 0.12 * last,
        neck,
        looks: 0.95 * left - 1.0 * right + 1.15 * last,
        eye: ASLEEP,
        far: hold(hold(hold(DOWN, AWAY, left), FLUNG, right), HIGH_UP, last),
        near: hold(hold(hold(DOWN, BROW, left), AWAY, right), FLUNG, last),
        turned: left > 0.4,
        steps: (s.t * 38.0, 0.25 + 0.75 * walks + 0.4 * trembles),
        shine: shine(s),
    };
    let jump = 1.5 * eo(falls);
    let p = (toes.0 + 0.05 * shake + 1.1 * d * falls, toes.1 - jump);
    who.draw(fx, p, MID + 0.6 + 2.0 * jump);
    // what falls off her, on every beat a feather more
    for (i, b) in [-2.9, -2.4, -1.95, -1.4, -0.8].into_iter().enumerate() {
        let age = s.since(b);
        if age <= 0.0 {
            continue;
        }
        let fall = seg(age, 0.0, 0.85);
        let swing = sin(6.0 * age + i as f64) * (1.0 - fall);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        // (from where she was then)
        let p = (
            toes.0 - d * 0.5 * f64::from(i as u32 % 3) + 1.5 * side * eo(fall) + 0.5 * swing,
            toes.1 - 3.2 + 3.4 * fall,
        );
        feather(
            fx,
            up(p, LOW + 2.2 * (1.0 - fall)),
            0.5 * side + 0.7 * swing,
            0.6 + 0.4 * swing.abs(),
            0.9,
        );
    }
}

/// From the one on: flat on it. Then one eye opens; roses; and she is up, and bows.
fn lies_there(fx: &mut Fx, s: &Strike, c: P, ups: f64, over: P) {
    let d = s.dir();
    let bare = left_bare(s);
    let comes = s.on(-FALLS, 0.0);
    let rises = eio(s.on(ups - 0.12, ups + 0.16));
    if rises < 0.98 {
        let falls = 5.0 * (1.0 - ei(comes));
        let plop = seg(s.b, 0.26, 0.5);
        let after = ring(s.since(0.5), 4.5, 0.4);
        let peeks = pop(s.on(1.75, 1.95));
        let who = Flat {
            side: -d,
            neck: ei(plop) - 0.05 * after,
            eye: Eye {
                open: if bare.is_none() { peeks } else { 0.0 },
                look: 1.0 - 2.0 * eio(s.on(2.1, 2.3)),
                cross: 0.0,
            },
            wings: wings(s),
            flat: 1.0 + 0.07 * ring(s.age, 5.0, 0.4) - 0.35 * rises,
            shine: shine(s),
        };
        let k = (1.0 - 0.75 * rises) * lerp(0.4, 1.0, eio(comes));
        who.under(fx, c, if s.b < 0.0 { MID + falls } else { LOW + 0.1 }, k);
        if s.b >= 0.0 && rises < 0.3 {
            who.over(fx, c, MID + 0.5);
        }
        // her head on the page: plop
        if s.b > 0.45 {
            fx.dust((c.0 - 3.1 * d, c.1 + 2.0), 1.0, seg(s.since(0.5), 0.0, 0.4), s.seed + 5);
        }
    }
    if s.b >= 0.0 {
        feathers(fx, c, s.now, 11, s.seed);
    }
    // whoever is under her: pressed flat, then it looks out
    if let Some(b) = s.blows.first().filter(|_| bare.is_none()) {
        fx.pose(
            b.ball,
            Pose {
                size: 1.0 - 0.14 * bump(seg(s.age, -0.02, 0.3)) + 0.1 * bump(s.on(ups, ups + 0.4)),
                roll: 9.0 * sin(5.0 * s.age) * s.on(0.8, 1.0) * (1.0 - s.on(ups - 0.3, ups)),
                ..Pose::REST
            },
        );
    }
    // roses from the dark, end over end, to her feet
    let (to, when) = thanks(s);
    let u = s.on(when - 0.75, when);
    if u > 0.0 {
        let from = (to.0 + 5.0 * d, to.1 + 9.0);
        let leaves = 1.0 - ei(s.on(3.9, 4.35));
        let p = along(from, to, u);
        let hop = 0.35 * bump(s.on(when, when + 0.3));
        let way = if d > 0.0 { -0.5 } else { PI + 0.5 };
        roses(
            fx,
            up((p.0, p.1 - hop), LOW + 0.3 + 5.0 * bump(u) + 2.0 * hop),
            way - d * TAU * (1.0 - u),
            1.05 * leaves,
        );
        fx.dust(to, 1.3, seg(s.since(when), 0.0, 0.4), s.seed + 7);
        fx.scraps(up(to, 0.6), s.since(when), 0.8, 9, 5.0, ROSE, s.seed + 8);
    }
    if s.b < ups - 0.05 {
        return;
    }
    // up, as if nothing had been: she looks who that was for, and bows, and bows
    let comes = pop(s.on(ups - 0.05, ups + 0.22));
    let goes = 1.0 - ei(s.on(3.95, 4.4));
    let looks_under = bare.map_or(0.0, |_| {
        eio(s.on(ups, ups + 0.22)) * (1.0 - eio(s.on(ups + 0.6, ups + 0.8)))
    });
    let first = ups + if bare.is_some() { 0.95 } else { 0.45 };
    let bows: f64 = [first, first + 0.6, first + 1.2]
        .iter()
        .filter(|&&b| b < 3.9)
        .map(|&b| eio(s.on(b - 0.2, b)) * (1.0 - eio(s.on(b + 0.14, b + 0.36))))
        .fold(0.0, f64::max);
    let who = Diva {
        dir: d,
        k: DIVA * comes.max(0.05) * goes,
        lean: 0.85 * bows + 0.5 * looks_under,
        neck: bend(PROUD, HANGS, bows.max(looks_under)),
        looks: 0.25 * (1.0 - bows) - 0.55 * bows - 1.1 * looks_under,
        eye: Eye {
            open: looks_under,
            look: if s.b < ups + 0.42 { 1.0 } else { -1.0 },
            cross: 0.0,
        },
        far: hold(DOWN, FLUNG, bows),
        near: hold(hold(DOWN, AWAY, 0.6 * (1.0 - looks_under)), FLUNG, 0.8 * bows),
        turned: false,
        steps: (s.t * 30.0, 0.5 * s.on(3.85, 3.95)),
        shine: shine(s),
    };
    if goes > 0.03 {
        who.draw(fx, (over.0 - 0.5 * d, over.1 + 0.2), MID + 0.6);
    }
}

/// What stays of it: a swan in the paper, wings spread, as one leaves an angel in the snow.
fn snow_angel(fx: &mut Fx, s: &Strike) {
    let c = middle(s);
    let a = s.on(gets_up(s) - 0.05, gets_up(s) + 0.2);
    if a <= 0.0 || !fx.seen(c, 6.0) {
        return;
    }
    let flat = Flat {
        side: -s.dir(),
        neck: 1.0,
        eye: ASLEEP,
        wings: wings(s),
        flat: 1.0,
        shine: 1.0,
    };
    let (dark, pale) = (hex(0x54446a), hex(0xd3c8e2));
    let mut pen = fx.paper();
    for (k, col, a) in [(1.0, dark, 0.8 * a), (0.94, pale, 0.85 * a)] {
        let grow = 0.12 * (k - 0.94) / 0.06;
        for (at, side) in flat.arms(c) {
            let lead = smooth(&at, 4);
            let n = lead.len() - 1;
            let quill: Vec<(P, P)> = (0..=n)
                .map(|i| {
                    let u = i as f64 / n as f64;
                    let way = angle(lead[i.saturating_sub(1)], lead[(i + 1).min(n)]);
                    (
                        lead[i],
                        polar(lead[i], way + side * lerp(1.75, 0.3, u), 1.75 * lerp(0.62, 1.12, u)),
                    )
                })
                .collect();
            for (p, q) in quill {
                pen.line(p, q, 0.3 + 2.0 * grow, col, a);
            }
        }
        pen.oval((c.0, c.1 + 0.75), 1.6 + grow, 2.0 + grow, 0.0, col, a);
        pen.oval((c.0, c.1 + 2.5), 2.2 + grow, 1.1 + grow, 0.0, col, a);
        let line = smooth(&FLOPPED.map(|p| (c.0 - s.dir() * p.0, c.1 + p.1)), 3);
        pen.stroke(&line, 0.6 + 2.0 * grow, 0.45 + 2.0 * grow, col, a);
    }
}
