//! MELLOPHONE's show ([`Show`]): the horn of the stadium at half time. In Boxing it throws little arcs and arrows, and there
//! is not much to see; everything here is new.
//!
//! - Ordinary, Slapback (plain): a giant foam hand waves hello, cartwheels over, cocks, and SLAPS. The slap comes back from
//!   the other side like an echo, in gold and smaller, and the last one only pats the enemy on its head.
//! - LV2, HORNS UP (3 shots): a T-shirt cannon. Every shirt it shoots is bigger than the last, and the enemy has to wear them
//!   all: its ball is the head that looks out of the collar.
//! - LV3, PRESS BOX (fan): five old press cameras pop up, and the enemies pose at every click. On the one the prints fly and
//!   slap into them, and each photograph shows the ball it hit.
//! - LOW, STADIUM ECHO (wave): one lonely foam hand tries to start the stadium wave. Up: nobody. Up: nobody. Then the whole
//!   stand does it, from the far edge back to the middle, and the enemies are tossed up from row to row.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Pen, Place, Pose, Shot, Show, Strike, Tool, WHITE, colour, hex,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(slapback).marks(slapped).hit(Hit {
        star: 1.1,
        dust: 0.8,
        ..Hit::FULL
    }),
    lv2: Act::new(horns_up).marks(laundry).hit(Hit {
        star: 0.0,
        dust: 1.0,
        ..Hit::FULL
    }),
    lv3: Act::new(press_box).marks(album).hit(Hit { star: 0.0, ..Hit::FULL }),
    low: Act::new(stadium_echo).marks(prints).hit(Hit {
        star: 0.0,
        dust: 1.4,
        ..Hit::FULL
    }),
    wears: None,
};

const BLUE: Col = hex(0x3f3af5);
const BLUE_LO: Col = hex(0x1b1690);
const GOLD: Col = hex(0xffd23a);
const GOLD_LO: Col = hex(0xb87a12);
const SNOW: Col = hex(0xf6f4ff);
const NIGHT: Col = hex(0x1c1a2e);
const STEEL: Col = hex(0xcfd6e4);

// ---- A foam hand

/// The outline of an open hand, its fingers up.
const PALM: [P; 24] = [
    (-0.72, -1.0),
    (-0.95, -0.35),
    (-1.0, 0.35),
    (-1.1, 0.95),
    (-0.92, 1.22),
    (-0.62, 1.12),
    (-0.44, 0.62),
    (-0.36, 1.2),
    (-0.2, 1.5),
    (0.14, 1.52),
    (0.28, 1.22),
    (0.34, 0.62),
    (0.52, 1.05),
    (0.76, 1.24),
    (1.02, 1.08),
    (1.02, 0.78),
    (0.88, 0.1),
    (0.98, -0.1),
    (1.25, 0.22),
    (1.52, 0.28),
    (1.66, 0.04),
    (1.5, -0.27),
    (1.0, -0.7),
    (0.72, -1.0),
];

/// A foam hand: its size `k`, how `wide` it is seen (below 0 its back, its thumb on the other side), its colour, and how far
/// its soft fingers `lag` behind its wrist.
#[derive(Clone, Copy)]
struct Foam {
    k: f64,
    wide: f64,
    col: Col,
    lag: f64,
}

/// The foam hand `f` with the middle of its palm at `at`, turned by `roll` (its fingers up at 0).
fn foam(fx: &mut Fx, at: P3, roll: f64, f: Foam) {
    let k = f.k;
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(f.wide * k, k));
    let lag = f.lag / f.wide.abs().max(0.3) * f.wide.signum();
    let bent = |(x, y): P| (x + 0.2 * lag * (y + 1.0).max(0.0).powi(2), y);
    t.slab(
        &[(-0.6, -1.62), (0.6, -1.62), (0.66, -0.9), (-0.66, -0.9)].map(bent),
        mix(f.col, INK, 0.28),
    );
    for (x0, x1, y) in [(-0.55, -0.8, 0.98), (0.0, 0.0, 1.3), (0.52, 0.76, 1.02)] {
        t.taper(
            &[(x0, 0.0), (0.4 * x0 + 0.6 * x1, 0.55 * y), (x1, y)].map(bent),
            0.33 * k,
            0.35 * k,
            f.col,
        );
    }
    t.taper(
        &[(0.5, -0.6), (1.02, -0.32), (1.4, 0.06)].map(bent),
        0.32 * k,
        0.31 * k,
        f.col,
    );
    let palm = [
        (-0.86, 0.36),
        (-0.94, -0.3),
        (-0.74, -1.08),
        (0.74, -1.08),
        (0.92, -0.4),
        (0.86, 0.36),
    ];
    t.slab(&palm.map(bent), f.col);
    if f.wide > 0.0 {
        // a star on its palm
        let pts: Vec<P> = (0..10)
            .map(|i| {
                let r = if i % 2 == 0 { 0.52 } else { 0.22 };
                bent(polar((0.0, -0.34), PI / 2.0 + f64::from(i) * TAU / 10.0, r))
            })
            .collect();
        t.slab(&pts, WHITE).flat().glass(0.99);
    }
    fx.tool(t);
}

/// A foam hand's print on the paper at `at`.
fn print(pen: &mut Pen<'_>, at: P, roll: f64, k: f64, col: Col, a: f64) {
    let pts: Vec<P> = PALM.iter().map(|&(x, y)| off(at, roll, x * k, -y * k)).collect();
    pen.poly(&pts, col, a);
}

// ---- Slapback: the slap that comes back

/// When the hand has cocked, and when it swings, in beats.
const COCKED: f64 = -0.62;
const SWINGS: f64 = -0.2;
/// The slaps: when each lands, in beats.
const SLAPS: [f64; 4] = [0.0, 0.5, 1.0, 1.25];
/// How far from the ball's middle the hand's palm is when it slaps, for a hand of size 1.
const REACH: f64 = 0.66;

/// Where a shot ends: the middle of the ball it hits, or the place on the page.
fn end_of(shot: &Shot) -> (P, bool) {
    let (touch, end) = shot.at(1.0);
    let hits = matches!(shot.on, On::Ball | On::Dome);
    (if hits { off(touch, end, 1.0, 0.0) } else { touch }, hits)
}

/// Which way a thing goes that goes to `way`, as the side it goes to (1 right, -1 left) and how far it leans off the level.
fn lean(way: f64) -> (f64, f64) {
    let side = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    (side, angle((0.0, 0.0), (side * cos(way), side * sin(way))))
}

fn slapback(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (c, _) = end_of(shot);
    let way = shot.at(1.0).1;
    let (side, leans) = lean(way);
    let hello = (s.me.0, s.me.1 - 2.45);
    if s.b < COCKED {
        // hello! hello! and over, in a cartwheel
        let grown = pop(s.on(-4.0, -3.75));
        let flies = eio(s.on(-2.5, COCKED));
        let waves = 0.5 * sin((s.b + 3.75) * TAU) * (1.0 - s.on(-2.75, -2.5));
        let far = ((shot.len - 3.6) / shot.len.max(0.1)).clamp(0.1, 1.0);
        let p = along(hello, shot.at(flies * far).0, seg(flies, 0.0, 0.3));
        let p = (p.0, p.1 - 1.2 * bump(flies));
        let roll = waves + side * TAU * eio(seg(flies, 0.1, 0.9)) - 0.65 * side * seg(flies, 0.8, 1.0);
        let k = lerp(0.9, 1.2, flies) * grown;
        fx.pose(
            s.who,
            Pose {
                squash: 0.12 * ring(s.since(-4.0), 3.0, 0.5),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        foam(
            fx,
            up(p, MID + 0.8 + 1.4 * bump(flies)),
            roll,
            Foam {
                k,
                wide: side,
                col: BLUE,
                lag: -0.4 * waves,
            },
        );
        return;
    }
    if s.b > 4.0 {
        return;
    }
    let at = echo(s, c, side, leans, way);
    if at.k > 0.02 {
        let f = Foam {
            k: at.k,
            wide: at.wide,
            col: mix(BLUE, GOLD, at.gold),
            lag: at.lag,
        };
        for i in 1..=2 {
            // the wind it makes
            let q = polar(at.p, at.goes + PI, 0.7 + 0.6 * f64::from(i));
            fx.streaks(up(q, MID + 0.4), at.goes, 1.2, 1.6 * at.k, WHITE, 0.8 * at.fast);
        }
        foam(fx, up(at.p, MID + 0.9), at.roll, f);
    }
    let Some(b) = s.blows.first().filter(|b| b.landed() && !b.popped && !b.shielded) else {
        return;
    };
    // left, right, and pat, pat
    let [one, two, three, four] = SLAPS.map(|t| s.since(t));
    let turned = 130.0 * fade(one, 0.42) - 110.0 * fade(two, 0.4);
    let pats = fade(three, 0.16) + fade(four, 0.16);
    fx.pose(
        b.ball,
        Pose {
            off: (side * (0.35 * fade(one, 0.2) - 0.3 * fade(two, 0.2)), 0.22 * pats),
            roll: side * turned,
            squash: -0.24 * (fade(one, 0.16) + 0.8 * fade(two, 0.16)) - 0.2 * pats,
            way: if pats > 0.0 { PI / 2.0 } else { way },
            ..Pose::REST
        },
    );
    for (i, (from, age)) in [(-side, one), (side, two)].into_iter().enumerate() {
        if age >= 0.0 && i > 0 {
            fx.star(up(polar(c, way, 1.3), LOW), 1.7, BLUE, age, s.seed + 5);
        }
        // its cheek burns
        let a = seg(age, 0.05, 0.12) * (1.0 - s.on(2.4, 2.9));
        if a > 0.0 {
            let mut t = Tool::new(Place::facing(up((c.0 + 0.44 * from, c.1 + 0.08), MID), 0.0).scaled(0.3 * from, 0.3));
            t.slab(&PALM, if i == 0 { BLUE_LO } else { GOLD_LO })
                .flat()
                .glass(0.62 * a);
            fx.tool(t);
        }
    }
}

/// How the hand is held while it slaps: where it is, how it is turned, its size, how wide it is seen, how gold it is, how far
/// its fingers lag, and which way and how fast it goes (0 to 1).
struct Slap {
    p: P,
    roll: f64,
    k: f64,
    wide: f64,
    gold: f64,
    lag: f64,
    goes: f64,
    fast: f64,
}

/// Where the hand is from the moment it cocks: slap, over the top, slap, over the top again, pat, pat, goodbye, home.
fn echo(s: &Strike, c: P, side: f64, leans: f64, way: f64) -> Slap {
    const BIG: [f64; 3] = [1.2, 0.98, 0.78];
    let tilt = leans.clamp(-0.9, 0.9);
    // (at a steep slap its fingers come first, not its palm: it stops earlier, so the ball is seen)
    let touch = |k: f64| 1.0 + (REACH + 1.1 * (leans - tilt).abs()) * k;
    let from = |r: f64| polar(c, way + PI, r);
    let back = |r: f64| polar(c, way, r);
    let over = |r: f64| (c.0, c.1 - r);
    // (the palm is pressed flat as it slaps)
    let flat = |t: f64| 0.34 * fade(s.since(t), 0.16);
    if s.b < SLAPS[0] + 0.1 {
        let swing = ei(s.on(SWINGS, 0.0));
        let cock = eo(s.on(COCKED, SWINGS));
        return Slap {
            p: from(lerp(lerp(3.6, 4.1, cock), touch(BIG[0]) - 0.2 * flat(0.0), swing)),
            roll: tilt + side * lerp(-0.65 - 0.3 * cock, 0.12, swing),
            k: BIG[0],
            wide: side * (1.0 - flat(0.0)),
            gold: 0.0,
            lag: -0.9 * bump(s.on(SWINGS, 0.1)),
            goes: way,
            fast: if swing > 0.0 && s.b < 0.0 { 1.0 } else { 0.0 },
        };
    }
    if s.b < SLAPS[1] + 0.1 {
        // (round the ball, not over it: by the side that is up)
        let u = s.on(0.1, SLAPS[1]);
        let swing = ei(seg(u, 0.55, 1.0));
        let rise = eo(seg(u, 0.0, 0.55));
        let round = if sin(way + PI / 2.0) > 0.0 { PI } else { -PI };
        let far = lerp(touch(BIG[0]), touch(BIG[1]) - 0.2 * flat(0.5), u) + 1.9 * bump(seg(u, 0.0, 0.94));
        return Slap {
            p: polar(c, way + PI + round * (0.62 * rise + 0.38 * swing), far),
            roll: lerp(tilt + side * 0.12, tilt + side * 0.75, rise) - side * 0.87 * swing,
            k: lerp(BIG[0], BIG[1], u),
            // it turns over at the top, and is gold
            wide: side * lerp(1.0, -1.0, eio(seg(u, 0.2, 0.7))) * (1.0 - flat(0.5)),
            gold: seg(u, 0.35, 0.65),
            lag: 0.9 * bump(seg(u, 0.6, 1.0)),
            goes: way + PI,
            fast: if swing > 0.0 && s.b < 0.5 { 1.0 } else { 0.0 },
        };
    }
    // lying across over its head, its fingers to where it came from
    let lies = tilt - side * PI / 2.0;
    let home = eio(s.on(2.7, 3.6));
    if s.b < 1.5 {
        let u = eio(s.on(0.6, 0.86));
        let pat = |t: f64| ei(s.on(t - 0.12, t)) * (1.0 - eo(s.on(t + 0.03, t + 0.14)));
        let down = pat(SLAPS[2]).max(pat(SLAPS[3]));
        let (a, b) = (
            back(touch(BIG[1])),
            over(lerp(touch(BIG[2]) + 0.75, touch(BIG[2]) - 0.05, down)),
        );
        let p = along(a, b, u);
        return Slap {
            p: (p.0 + 0.9 * side * bump(u), p.1 - 0.4 * bump(u)),
            roll: lerp(tilt - side * 0.12, lies, u),
            k: lerp(BIG[1], BIG[2], u),
            wide: -side,
            gold: 1.0,
            lag: 0.0,
            goes: PI / 2.0,
            fast: 0.0,
        };
    }
    // goodbye, goodbye, and home in a cartwheel
    let up_ = eio(s.on(1.5, 1.8));
    let top = over(lerp(touch(BIG[2]) + 0.75, 2.55, up_));
    let p = along(top, (s.me.0, s.me.1 - 1.2), home);
    Slap {
        p: (p.0, p.1 - 2.4 * bump(home)),
        roll: lerp(lies, 0.5 * sin((s.b - 1.8) * TAU) * (1.0 - home), up_) - side * TAU * home,
        k: BIG[2] * (1.0 - ei(seg(home, 0.8, 1.0))),
        wide: -side,
        gold: 1.0,
        lag: 0.0,
        goes: 0.0,
        fast: 0.0,
    }
}

/// Where the hand slapped the page itself, its print stays.
fn slapped(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (c, hits) = end_of(shot);
    let a = seg(s.age, 0.0, 0.05);
    if hits || a <= 0.0 || !fx.seen(c, 3.0) {
        return;
    }
    let (side, tilt) = lean(shot.at(1.0).1);
    let at = (c.0 - side * (1.0 + REACH), c.1);
    print(
        &mut fx.stain(),
        at,
        tilt.clamp(-0.9, 0.9),
        1.0,
        mix(BLUE, WHITE, 0.45),
        0.4 * a,
    );
}

// ---- HORNS UP: free T-shirts

/// How big the three shirts are: too small, a size too big, a tent.
const SIZES: [f64; 3] = [0.66, 0.92, 1.36];
/// When the shirts are shot, in beats before each hits.
const SHOOTS: f64 = 1.0;
/// When the enemy gets rid of them, in beats.
const DROPS: f64 = 3.05;

/// The `i`th shirt's cloth and its print.
fn cloth(i: usize) -> (Col, Col) {
    [(BLUE, WHITE), (SNOW, BLUE), (GOLD, BLUE_LO)][i.min(2)]
}

/// Half the outline of a T-shirt hanging from its collar, the collar's middle at 0: `limp` lets its sleeves hang.
fn half_shirt(limp: f64) -> [P; 7] {
    [
        (0.5, 0.1),
        (0.95, 0.06),
        (1.95 - 0.35 * limp, -0.62 - 0.5 * limp),
        (1.62 - 0.4 * limp, -1.22 - 0.4 * limp),
        (1.12, -0.86),
        (1.16, -2.5),
        (0.0, -2.62),
    ]
}

/// A shirt on a tool's page, its collar's middle at 0.
fn shirt(t: &mut Tool, i: usize, limp: f64) {
    let (col, mark) = cloth(i);
    let half = half_shirt(limp);
    let mut pts: Vec<P> = half.to_vec();
    pts.extend(half.iter().rev().skip(1).map(|p| (-p.0, p.1)));
    t.slab(&pts, col);
    // the seams of its sleeves, and a big star
    for side in [-1.0, 1.0] {
        t.slab(
            &[
                (side * 1.0, 0.0),
                (side * 1.07, -0.04),
                (side * 1.16, -0.84),
                (side * 1.08, -0.84),
            ],
            mix(col, INK, 0.35),
        )
        .flat();
    }
    let star: Vec<P> = (0..10)
        .map(|i| {
            polar(
                (0.0, -1.5),
                PI / 2.0 + f64::from(i) * TAU / 10.0,
                if i % 2 == 0 { 0.66 } else { 0.28 },
            )
        })
        .collect();
    // (two coats of it: glass is clearer in its middle)
    for _ in 0..2 {
        t.slab(&star, mark).flat().glass(0.99);
    }
}

/// A shirt rolled up tight, two rubber bands round it, lying along `ang`.
fn roll_up(fx: &mut Fx, at: P3, ang: f64, i: usize, k: f64) {
    if k <= 0.03 {
        return;
    }
    let (col, mark) = cloth(i);
    let r = 0.4 + 0.06 * i as f64;
    let mut t = Tool::new(Place::along(at, ang).scaled(k, k));
    t.rod((-0.62, 0.0), (0.62, 0.0), r * k, col);
    for x in [-0.36, 0.36] {
        t.bar(x - 0.09, -r, x + 0.09, r, mark).flat();
    }
    t.oval((0.72, 0.0), 0.18, 0.7 * r, mix(col, INK, 0.3)).flat();
    fx.tool(t);
}

fn horns_up(fx: &mut Fx, s: &Strike) {
    stars(fx, s, 0.95);
    let aim = s.way;
    let lands: Vec<f64> = s.shots.iter().map(|shot| s.b - shot.age / s.beat).collect();
    let last = lands.last().copied().unwrap_or(0.0) - SHOOTS;
    cannon(fx, s, aim, &lands, last);
    for (i, shot) in s.shots.iter().enumerate() {
        let (c, hits) = end_of(shot);
        let shoots = lands[i] - SHOOTS;
        if s.b >= shoots && shot.age < 0.0 {
            let u = seg(s.b, shoots, lands[i]);
            let start = polar(s.me, aim, 2.6);
            let p = along(start, shot.at(u).0, seg(u, 0.0, 0.25));
            fx.streaks(up(p, MID), shot.at(u).1, 1.8, 1.2, WHITE, 0.7);
            roll_up(
                fx,
                up(p, MID + 0.8 + bump(u)),
                aim + TAU * 2.0 * u,
                i,
                1.0 + 0.12 * i as f64,
            );
        } else if shot.age >= 0.0 {
            let blow = s
                .blows
                .iter()
                .find(|b| (b.age - shot.age).abs() < 1e-3 && dist(b.at, c) < 0.7);
            put_on(fx, s, i, c, hits && blow.is_some_and(|b| !b.shielded), shot);
        }
    }
    dressed(fx, s, &lands);
}

/// The cannon in front of the fighter: three shirts hop into it, once an eighth, and out they go.
fn cannon(fx: &mut Fx, s: &Strike, aim: f64, lands: &[f64], last: f64) {
    let k = pop(s.on(-4.0, -3.75)) * (1.0 - ei(s.on(last + 1.0, last + 1.3)));
    if k <= 0.03 {
        return;
    }
    let fired = lands.iter().map(|b| fade(s.since(b - SHOOTS), 0.3)).fold(0.0, f64::max);
    let gulp = [-3.0, -2.5, -2.0]
        .map(|b| ring(s.since(b), 3.0, 0.3))
        .into_iter()
        .sum::<f64>();
    let grip = polar(s.me, aim, 1.95 - 0.7 * fired);
    let (side, _) = lean(aim);
    let mut t = Tool::new(Place::along(up(grip, MID + 0.4), aim).scaled(k, k * (1.0 + 0.16 * gulp + 0.12 * fired)));
    // its bottle of air under it, its handle, its fat barrel
    t.rod((-0.75, -0.86), (0.35, -0.86), 0.3 * k, GOLD).metal();
    t.dot((0.72, -0.86), 0.14 * k, STEEL).metal();
    t.taper(&[(-0.9, -0.3), (-1.2, -1.05)], 0.2 * k, 0.16 * k, NIGHT);
    t.slab(&[(-1.25, -0.52), (1.1, -0.62), (1.1, 0.62), (-1.25, 0.52)], BLUE);
    for x in [-0.75, -0.1, 0.55] {
        t.bar(x - 0.13, -0.55, x + 0.13, 0.55, WHITE).flat();
    }
    t.oval((1.12, 0.0), 0.3, 0.8, GOLD).metal();
    t.oval((1.18, 0.0), 0.19, 0.58, NIGHT).flat();
    fx.tool(t);
    let mouth = polar(s.me, aim, 3.2);
    for (i, b) in [-3.0, -2.5, -2.0].into_iter().enumerate() {
        // up out of nowhere, over, and in
        let u = s.on(b - 0.5, b);
        if u > 0.0 && u < 1.0 {
            let from = (s.me.0 - 0.6 * side, s.me.1 - 1.3);
            let p = along(from, mouth, u);
            let p = (p.0, p.1 - 2.6 * bump(u) * (1.0 - 0.3 * u));
            roll_up(
                fx,
                up(p, MID + 1.4),
                lerp(-PI / 2.0, aim + side * PI, u),
                i,
                pop(seg(u, 0.0, 0.3)) * (1.0 - 0.5 * ei(u)),
            );
        }
    }
    for (i, b) in lands.iter().enumerate() {
        let age = s.since(b - SHOOTS);
        if age < 0.0 {
            continue;
        }
        fx.puff(
            up(polar(mouth, aim, 0.7 * eo(seg(age, 0.0, 0.4))), MID + 0.5),
            1.0,
            WHITE,
            seg(age, 0.0, 0.45),
            s.seed + i as u64,
        );
        fx.star(up(mouth, MID + 0.6), 1.3, BLUE, age, s.seed + 9);
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), aim, -0.3 * fired),
            squash: -0.12 * fired,
            way: aim,
            ..Pose::REST
        },
    );
}

/// The `i`th shirt has hit: it bursts open, and the ball whose middle is `c` wears it (or it lies on the page there).
fn put_on(fx: &mut Fx, s: &Strike, i: usize, c: P, worn: bool, shot: &Shot) {
    let size = SIZES[i.min(2)];
    let off_ = s.on(DROPS, DROPS + 0.6);
    let open = pop(seg(shot.age, 0.0, 0.16));
    let flap = ring(shot.age, 2.5, 0.8);
    // (the next one goes on over it)
    let at = if worn {
        (c.0, c.1 + 0.62 + 0.5 * off_)
    } else {
        (c.0, c.1 - 1.2 * size)
    };
    let k = size * lerp(0.45, 1.0, open) * (1.0 - 0.35 * ei(off_));
    if off_ >= 1.0 {
        return;
    }
    let sway = 0.1 * sin(s.b * PI + i as f64) * f64::from(u8::from(worn));
    let limp = if worn {
        0.55 + 0.45 * flap - 0.3 * bump(s.on(2.6, 3.0))
    } else {
        0.1
    };
    let mut t = Tool::new(
        Place::facing(
            up(at, LOW - 0.3 + 0.05 * i as f64),
            sway + lie(s, i) * if worn { ei(off_) } else { 1.0 },
        )
        .scaled(k * (1.0 + 0.2 * flap), k * (1.0 - 0.16 * flap)),
    );
    shirt(&mut t, i, limp);
    fx.tool(t);
}

/// How the `i`th shirt lies on the page in the end: its turn.
fn lie(s: &Strike, i: usize) -> f64 {
    0.9 * rnd2(s.seed, 60 + i as u64)
}

/// What the ball in the shirts does: each blow turns it, the last shirt is so big that it looks down at itself, left and
/// right, shakes, and is out of them.
fn dressed(fx: &mut Fx, s: &Strike, lands: &[f64]) {
    // (the shirts' own blows: nothing that joins in later)
    let shirts =
        |b: &&Blow| (s.shots.iter()).any(|shot| (b.age - shot.age).abs() < 1e-3 && dist(b.at, end_of(shot).0) < 0.7);
    let own = || s.blows.iter().filter(shirts);
    let Some(b) = own().rfind(|b| b.landed() && !b.popped && !b.shielded) else {
        return;
    };
    let n = own().filter(|o| o.landed() && o.ball == b.ball).count();
    let shocked = lands.iter().map(|&t| ring(s.since(t), 2.0, 0.5)).sum::<f64>();
    let looks = bump(s.on(2.3, 2.6)) - bump(s.on(2.6, 2.9));
    let shakes = if s.b > DROPS && s.b < DROPS + 0.4 {
        sin(s.t * 60.0)
    } else {
        0.0
    };
    let sinks = if n > 2 {
        0.16 * s.on(2.05, 2.2) * (1.0 - s.on(DROPS, DROPS + 0.1))
    } else {
        0.0
    };
    fx.pose(
        b.ball,
        Pose {
            off: (0.1 * shakes, sinks),
            roll: 16.0 * shocked + 26.0 * looks + 9.0 * shakes,
            ..Pose::REST
        },
    );
}

/// The shirts it threw off lie about, for good.
fn laundry(fx: &mut Fx, s: &Strike) {
    for (i, shot) in s.shots.iter().enumerate() {
        let (c, hits) = end_of(shot);
        let a = s.on(DROPS + 0.55, DROPS + 0.65);
        if a <= 0.0 || shot.age <= 0.0 || !fx.seen(c, 4.0) {
            continue;
        }
        let at = if hits {
            polar(c, 0.5 + 2.1 * i as f64 + rnd(s.seed, 70), 2.0)
        } else {
            c
        };
        let k = 0.42 * SIZES[i.min(2)].min(1.0);
        let (col, mark) = cloth(i);
        let half = half_shirt(0.3);
        let shape = |g: f64| -> Vec<P> {
            let mut pts: Vec<P> = half.to_vec();
            pts.extend(half.iter().rev().skip(1).map(|p| (-p.0, p.1)));
            pts.iter()
                .map(|&(x, y)| {
                    off(
                        at,
                        lie(s, i),
                        x * k + g * x.signum(),
                        -(y + 1.2) * k - g * (y + 1.2).signum(),
                    )
                })
                .collect()
        };
        let mut pen = fx.paper();
        pen.poly(&shape(0.05), BLUE_LO, 0.8 * a).poly(&shape(0.0), col, a).disc(
            off(at, lie(s, i), 0.0, 0.2 * k),
            0.4 * k,
            mark,
            a,
        );
    }
}

/// The star of every blow, `r` in radius: the show's own, because the shared one of a special comes with a frame of ink, and
/// the page must not flash.
fn stars(fx: &mut Fx, s: &Strike, r: f64) {
    for b in &s.blows {
        // (on a dome it stands on the dome, in ice)
        let (at, col) = if b.shielded {
            (polar(b.at, b.way + PI, 1.8), hex(0xa8e2ff))
        } else {
            (b.rim, colour(s, b, None))
        };
        fx.star(up(at, LOW), r, col, b.now, s.seed + 70 + b.i as u64);
    }
}

// ---- PRESS BOX: hold it...

/// When the cameras fire their prints, in beats.
const FIRES: f64 = -0.62;

/// How many cameras there are, however many of them have somebody to shoot.
const CAMERAS: usize = 5;

/// The camera that takes the shot `shot`: they are spread among them all, and none shoots across another.
fn whose(s: &Strike, shot: &Shot, n: usize) -> usize {
    let across = |o: &Shot| sin(o.at(0.0).1 - s.way);
    let rank = (s.shots.iter())
        .filter(|o| (across(o), o.i) < (across(shot), shot.i))
        .count();
    ((rank as f64 + 0.5) * n as f64 / s.shots.len() as f64) as usize
}

fn press_box(fx: &mut Fx, s: &Strike) {
    stars(fx, s, 1.1);
    let n = s.shots.len().max(CAMERAS);
    for i in 0..n {
        let taken = s.shots.iter().find(|o| whose(s, o, n) == i);
        let lands = taken.map_or(0.0, |shot| s.b - shot.age / s.beat);
        let across = i as f64 - 0.5 * (n as f64 - 1.0);
        let stand = polar(s.me, s.way + 0.66 * across, 2.75);
        // up they pop, an eighth apart, and click
        let comes = -3.5 + 2.0 * i as f64 / (n as f64 - 1.0).max(1.0);
        let k = pop(s.on(comes, comes + 0.2)) * (1.0 - ei(s.on(1.2 + 0.1 * i as f64, 1.6 + 0.1 * i as f64)));
        let fires = lands + FIRES;
        let clicks = [comes + 0.25, fires].map(|b| s.since(b));
        camera(fx, stand, k, clicks, s.seed + i as u64);
        if let Some(shot) = taken.filter(|_| s.b >= fires) {
            photograph(fx, s, shot, shot.i, stand);
        }
    }
    poses(fx, s, n);
}

/// The enemies pose at every click: chin up, profile, on their toes, and then they hold it.
fn poses(fx: &mut Fx, s: &Strike, n: usize) {
    if s.b >= 0.0 {
        return;
    }
    for (j, foe) in s.foes.iter().enumerate() {
        let (mut roll, mut tall) = (0.0, 0.0);
        for i in 0..n {
            let at = -3.25 + 2.0 * i as f64 / (n as f64 - 1.0).max(1.0);
            let u = eo(s.on(at - 0.12, at + 0.02));
            roll = lerp(roll, 34.0 * rnd2(s.seed + j as u64, 10 + i as u64), u);
            tall = lerp(tall, 0.2 * rnd2(s.seed + j as u64, 30 + i as u64), u);
        }
        let holds = eio(s.on(-1.1, -0.85));
        fx.pose(
            foe.ball,
            Pose {
                off: (0.0, -0.12 * holds),
                roll: lerp(roll, -14.0 * s.dir(), holds),
                squash: lerp(tall, 0.16, holds),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// An old press camera standing at `at`, `k` its size: a black box, a lens, a silver bowl with a bulb that pops when it
/// `clicks` (seconds since each).
fn camera(fx: &mut Fx, at: P, k: f64, clicks: [f64; 2], seed: u64) {
    if k <= 0.03 {
        return;
    }
    let click = clicks.map(|a| ring(a, 3.0, 0.3)).into_iter().sum::<f64>();
    let mut t =
        Tool::new(Place::facing(up(at, MID), 0.06 * click).scaled(k * (1.0 + 0.1 * click), k * (1.0 - 0.14 * click)));
    t.taper(&[(0.72, -0.3), (0.72, 0.6)], 0.1 * k, 0.1 * k, STEEL).metal();
    t.bar(-0.72, -0.62, 0.62, 0.46, NIGHT);
    t.bar(-0.5, 0.46, -0.1, 0.68, NIGHT);
    t.bar(-0.72, -0.62, 0.62, -0.46, mix(NIGHT, BLUE, 0.7)).flat();
    t.dot((-0.06, -0.06), 0.42 * k, STEEL).metal();
    t.dot((-0.06, -0.06), 0.28 * k, BLUE_LO);
    t.dot((-0.15, 0.04), 0.08 * k, WHITE).flat();
    t.dot((0.72, 0.86), 0.46 * k, STEEL).metal();
    t.dot((0.72, 0.86), 0.18 * k, SNOW).flat();
    fx.tool(t);
    for age in clicks {
        let bowl = up((at.0 + 0.72 * k, at.1 - 0.86 * k), MID + 0.6);
        fx.star(bowl, 1.15, SNOW, age, seed);
    }
}

/// The print the `i`th camera at `from` shoots: it spins over, slaps into the ball, sticks to it by an edge, and in it the
/// picture comes up: what it saw.
fn photograph(fx: &mut Fx, s: &Strike, shot: &Shot, i: usize, from: P) {
    let (c, hits) = end_of(shot);
    let lands = s.b - shot.age / s.beat;
    let way = shot.at(1.0).1;
    let rests = sits(s, i, c, way, hits);
    let tilt = 0.24 * rnd2(s.seed, 90 + i as u64);
    if shot.age < 0.0 {
        let u = seg(s.b, lands + FIRES, lands);
        let p = along(from, rests, u);
        let k = lerp(0.4, 1.0, eo(seg(u, 0.0, 0.4)));
        fx.streaks(up(p, MID), angle(from, rests), 1.6, 1.2, WHITE, 0.7);
        card(
            fx,
            s,
            up(p, MID + 0.8 + bump(u)),
            tilt + TAU * 1.5 * (1.0 - u) * s.dir(),
            k,
            None,
        );
        return;
    }
    if s.b > lands + ALBUM {
        return;
    }
    let blow = s
        .blows
        .iter()
        .find(|b| (b.age - shot.age).abs() < 1e-3 && dist(b.at, c) < 0.7);
    let shown = seg(shot.age, 0.12, 0.55);
    let shiver = 0.08 * ring(shot.age, 5.0, 0.5);
    let h = MID + 0.5 - (MID - 0.1) * eio(s.on(lands + 1.0, lands + 1.4));
    card(fx, s, up(rests, h), tilt + shiver, 1.0, Some((shown, blow)));
}

/// A photograph's size: its sides are about one and a half times and twice this.
const PRINT: f64 = 1.2;
/// How long a print is a thing before it is a mark on the page, in beats after it has hit.
const ALBUM: f64 = 2.5;

/// Where the `i`th print comes to rest: leaning against the ball at `c` on the side it came from, or on the page.
fn sits(s: &Strike, i: usize, c: P, way: f64, hits: bool) -> P {
    if hits {
        polar(c, way + PI, 1.95)
    } else {
        (c.0 + 0.3 * rnd2(s.seed, 95 + i as u64), c.1)
    }
}

/// A photograph. `shows` is how far its picture has come up, and the blow it shows (none: an empty stave).
fn card(fx: &mut Fx, s: &Strike, at: P3, roll: f64, k: f64, shows: Option<(f64, Option<&Blow>)>) {
    let k = k * PRINT;
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.bar(-0.78, -0.98, 0.78, 0.92, SNOW);
    let (shown, blow) = shows.unwrap_or((0.0, None));
    t.bar(-0.62, -0.58, 0.62, 0.76, mix(NIGHT, hex(0x8fa0d8), shown)).flat();
    if shown > 0.0 {
        if blow.is_some() {
            let pts: Vec<P> = (0..16)
                .map(|i| {
                    polar(
                        (0.0, 0.09),
                        f64::from(i) * TAU / 16.0,
                        (if i % 2 == 0 { 0.66 } else { 0.5 }) * shown,
                    )
                })
                .collect();
            t.slab(&pts, SNOW).flat();
        } else {
            for y in 0..5 {
                let y = -0.24 + 0.17 * f64::from(y);
                t.bar(-0.62, y - 0.025, 0.62, y + 0.025, SNOW).flat();
            }
        }
    }
    let place = t.place();
    fx.tool(t);
    if let Some(b) = blow.filter(|_| shown > 0.3) {
        let q = place.point((0.0, 0.09));
        fx.ghost(
            if b.friendly { s.side } else { 1 - s.side },
            up(q, at.2 + 0.02),
            0.46 * PRINT,
            seg(shown, 0.3, 0.8),
        );
    }
}

/// The prints stay where they fell, like evidence.
fn album(fx: &mut Fx, s: &Strike) {
    for (i, shot) in s.shots.iter().enumerate() {
        let lands = s.b - shot.age / s.beat;
        if s.b <= lands + ALBUM {
            continue;
        }
        let (c, hits) = end_of(shot);
        let at = sits(s, i, c, shot.at(1.0).1, hits);
        if !fx.seen(at, 2.0) {
            continue;
        }
        let tilt = 0.24 * rnd2(s.seed, 90 + i as u64);
        let quad = |x0: f64, y0: f64, x1: f64, y1: f64| {
            [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| off(at, tilt, x * PRINT, y * PRINT))
        };
        let mut pen = fx.paper();
        pen.poly(&quad(-0.84, -0.98, 0.84, 1.04), hex(0x6a5a50), 0.8)
            .poly(&quad(-0.78, -0.92, 0.78, 0.98), SNOW, 1.0)
            .poly(&quad(-0.62, -0.76, 0.62, 0.58), hex(0x8fa0d8), 1.0);
        if hits {
            let q = off(at, tilt, 0.0, -0.09 * PRINT);
            pen.disc(q, 0.62 * PRINT, SNOW, 1.0)
                .disc(q, 0.48 * PRINT, NIGHT, 1.0)
                .disc(q, 0.41 * PRINT, STEEL, 1.0);
        }
    }
}

// ---- STADIUM ECHO: the wave

/// How long a hand of the wave goes up before its beat, and how long it takes to go down, in beats.
const RISES: f64 = 0.55;
const SINKS: f64 = 0.7;
/// How far apart the hands stand in the stand.
const SEATS: (f64, f64) = (2.45, 2.75);

/// The blows of the wave itself, each ball's first: no dome's answer, no note that joins in, nothing that flew on.
fn rolls(s: &Strike) -> Vec<&Blow> {
    let mut out: Vec<&Blow> = Vec::new();
    for b in s.blows.iter().filter(|b| !b.friendly) {
        if out.iter().all(|o| o.ball != b.ball) {
            out.push(b);
        }
    }
    out
}

/// When the wave passes a place on the page: from the blows, each of which has its own eighth.
struct Wave {
    hits: Vec<(P, f64)>,
    /// Its beat where x is 0, and how many beats it takes a ball's radius on.
    zero: f64,
    pace: f64,
}

impl Wave {
    fn new(s: &Strike) -> Wave {
        let rolls = rolls(s);
        let hits: Vec<(P, f64)> = rolls.iter().map(|b| (b.at, 0.5 * b.slot as f64)).collect();
        // the straight line that fits them best
        let n = hits.len().max(1) as f64;
        let (mx, mt) = hits.iter().fold((0.0, 0.0), |m, h| (m.0 + h.0.0 / n, m.1 + h.1 / n));
        let (over, under) = hits.iter().fold((0.0, 0.0), |m, h| {
            (m.0 + (h.0.0 - mx) * (h.1 - mt), m.1 + (h.0.0 - mx) * (h.0.0 - mx))
        });
        let pace = if under > 1.0 { over / under } else { 0.0 };
        // (hits one above the other say nothing: it rolls the way the blows do)
        let left = rolls.first().map_or(s.dir(), |b| cos(b.way)) < 0.0;
        let pace = pace.abs().max(0.09) * if left { -1.0 } else { 1.0 };
        Wave {
            zero: mt - pace * mx,
            pace,
            hits,
        }
    }

    /// The beat on which it passes `p`: near a ball it is that ball's own.
    fn at(&self, p: P) -> f64 {
        let line = |p: P| self.zero + self.pace * p.0;
        let (mut sum, mut all) = (0.0, 0.4);
        for &(q, b) in &self.hits {
            let k = 1.0 / (0.2 + dist(p, q).powi(2));
            (sum, all) = (sum + k * (b - line(q)), all + k);
        }
        line(p) + sum / all
    }
}

fn stadium_echo(fx: &mut Fx, s: &Strike) {
    stars(fx, s, 1.0);
    let wave = Wave::new(s);
    alone(fx, s);
    // the whole stand: everybody but where a ball is
    let (w, h) = s.page;
    let (nx, ny) = ((w / SEATS.0) as i32, (h / SEATS.1) as i32);
    let right = s.to.0 > 0.5 * w;
    for ix in 0..=nx {
        for iy in 0..=ny {
            let p = (
                (f64::from(ix) + 0.5) * SEATS.0,
                (f64::from(iy) + 0.5 + 0.5 * f64::from(ix % 2)) * SEATS.1,
            );
            if (p.0 > 0.5 * w + 0.6) != right || (p.0 - 0.5 * w).abs() < 0.6 || p.0 > w - 0.6 || p.1 > h - 0.4 {
                continue;
            }
            if s.foes.iter().chain(s.mates.iter()).any(|f| dist(f.at, p) < 2.0) {
                continue;
            }
            let at = wave.at(p);
            if at < -0.6 {
                // (nobody before the wave has begun)
                continue;
            }
            raised(
                fx,
                p,
                s.b - at,
                0.86,
                (ix + iy) % 2 == 0,
                s.seed + (ix * 31 + iy) as u64,
            );
        }
    }
    for b in rolls(s) {
        tossed(fx, s, b, wave.pace.signum());
    }
    // and the echo: its own balls do it too
    for mate in &s.mates {
        let hop = bump(s.on(3.0 + 0.06 * mate.at.1, 3.35 + 0.06 * mate.at.1));
        fx.pose(
            mate.ball,
            Pose {
                off: (0.0, -0.5 * hop),
                lift: 0.6 * hop,
                ..Pose::REST
            },
        );
    }
}

/// One hand of the wave at `p`, `b` beats after its beat: up, stretched, and down again, under every ball. It swells, and
/// nobody is quite as quick as the next: a whole row there at once would flash.
fn raised(fx: &mut Fx, p: P, b: f64, k: f64, gold: bool, seed: u64) {
    let b = b - 0.14 * rnd(seed, 4);
    if !(-RISES..SINKS).contains(&b) {
        return;
    }
    let u = seg(b, -RISES, 0.0);
    let rise = if b < 0.0 {
        u * (2.0 - u)
    } else {
        1.0 - ei(seg(b, 0.12, SINKS))
    };
    let k = k * (0.92 + 0.16 * rnd(seed, 1)) * (rise + 0.1 * bump(u));
    let sway = 0.16 * rnd2(seed, 2) + 0.12 * sin(b * TAU);
    let col = if gold { GOLD } else { BLUE };
    foam(
        fx,
        up((p.0, p.1 + 1.0 - 1.5 * rise), LOW - 0.35 + 0.1 * rise),
        sway,
        Foam {
            k,
            wide: if rnd(seed, 3) > 0.5 { 1.0 } else { -1.0 },
            col,
            lag: -0.4 * (1.0 - rise),
        },
    );
}

/// The one who tries to start it: up, looks about, down again; once more; and then they all come, from the far side.
fn alone(fx: &mut Fx, s: &Strike) {
    // (it stands before the fighter, where the picture is as long as it tries, clear of every ball)
    let near = |(x, y): P| (s.me.0 + s.dir() * x, s.me.1 + y);
    let spot = [
        (3.4, 0.6),
        (3.4, 2.8),
        (3.4, -1.8),
        (4.6, 0.6),
        (4.6, 2.8),
        (4.6, -1.8),
        (2.4, 3.6),
        (2.4, -2.8),
    ]
    .map(near)
    .into_iter()
    .find(|p| {
        p.0 > 0.9
            && p.0 < s.page.0 - 0.9
            && p.1 > 2.0
            && p.1 < s.page.1 - 1.0
            && s.foes.iter().chain(s.mates.iter()).all(|f| dist(f.at, *p) > 2.1)
    })
    .unwrap_or(near((3.4, 0.6)));
    if !(-4.0..0.4).contains(&s.b) {
        return;
    }
    // up, up, up: and each time a look to the left and to the right
    let tries = [(-4.0, -3.1), (-2.8, -1.9), (-1.6, 0.4)];
    for (i, (from, to)) in tries.into_iter().enumerate() {
        let u = seg(s.b, from, to);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let rise = pop(seg(s.b, from, from + 0.2)) * (1.0 - ei(seg(s.b, to - 0.22, to)));
        // it droops when nobody follows
        let droop = if i < 2 { eio(seg(u, 0.55, 0.8)) } else { 0.0 };
        let looks = if i < 2 {
            bump(seg(u, 0.25, 0.42)) - bump(seg(u, 0.42, 0.6))
        } else {
            0.3 * sin(s.b * TAU * 2.0)
        };
        let k = 0.95 * rise;
        foam(
            fx,
            up((spot.0, spot.1 - 0.6 * rise + 0.3 * droop), MID + rise),
            0.35 * looks + 0.25 * droop,
            Foam {
                k,
                wide: lerp(1.0, 0.55, looks.abs()),
                col: BLUE,
                lag: 1.1 * droop,
            },
        );
    }
}

/// A ball the wave takes: three hands under it throw it up, it turns over in the air (to the side `dir`, as the wave
/// goes), comes down into them, hops, hops.
fn tossed(fx: &mut Fx, s: &Strike, b: &Blow, dir: f64) {
    let at = 0.5 * b.slot as f64;
    let since = s.b - at;
    for (i, (x, y)) in [(-1.35, 1.15), (0.0, 1.75), (1.35, 1.15)].into_iter().enumerate() {
        let p = (b.at.0 + x, b.at.1 + y);
        // up to it, and again when it comes down
        let again = [0.0, 1.0, 1.75]
            .map(|t| since - t)
            .into_iter()
            .rfind(|v| *v >= -RISES * 0.8)
            .unwrap_or(-9.0);
        let reach = if again < 0.0 {
            ei(seg(again, -0.44, 0.0))
        } else {
            1.0 - ei(seg(again, 0.1, 0.5))
        };
        if reach > 0.02 {
            foam(
                fx,
                up((p.0, p.1 + 0.7 - 0.7 * reach), LOW - 0.2 + 0.02 * i as f64),
                0.34 * x,
                Foam {
                    k: 0.95 * reach,
                    wide: if i == 0 { -1.0 } else { 1.0 },
                    col: if (b.slot + i).is_multiple_of(2) { GOLD } else { BLUE },
                    lag: 0.0,
                },
            );
        }
    }
    if !b.landed() || b.popped || b.shielded {
        return;
    }
    let hop = |from: f64, to: f64| bump(seg(since, from, to));
    let high = 1.9 * hop(0.0, 1.0) + 0.9 * hop(1.0, 1.75) + 0.35 * hop(1.75, 2.25);
    let turned = eio(seg(since, 0.0, 1.0)) + eio(seg(since, 1.0, 1.75));
    let caught = fade(s.since(at), 0.14) + fade(s.since(at + 1.0), 0.18) + 0.7 * fade(s.since(at + 1.75), 0.18);
    fx.pose(
        b.ball,
        Pose {
            off: (0.0, -0.75 * high),
            lift: high,
            roll: 360.0 * turned * dir,
            squash: -0.24 * caught,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// Where the wave has been: rows of hands on the paper, pale.
fn prints(fx: &mut Fx, s: &Strike) {
    for (j, b) in rolls(s).into_iter().enumerate() {
        let a = seg(b.age, 0.1, 0.4);
        if a <= 0.0 || !fx.seen(b.at, 4.0) {
            continue;
        }
        let gold = j % 2 == 0;
        for (i, (x, y)) in [(-1.35, 1.2), (1.35, 1.2)].into_iter().enumerate() {
            let col = if (i == 0) == gold {
                mix(GOLD, GOLD_LO, 0.4)
            } else {
                mix(BLUE, WHITE, 0.4)
            };
            print(&mut fx.stain(), (b.at.0 + x, b.at.1 + y), 0.34 * x, 0.6, col, 0.32 * a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_left_leans_like_what_goes_right() {
        assert_eq!(lean(0.0), (1.0, 0.0));
        let (side, tilt) = lean(PI);
        assert!(side < 0.0 && tilt.abs() < 1e-9);
        let (side, tilt) = lean(PI - 0.4);
        assert!(side < 0.0 && (tilt + 0.4).abs() < 1e-9);
    }
}
