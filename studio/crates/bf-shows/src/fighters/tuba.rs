//! TUBA's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, The bell (curve, area): a big sound blast.
//! - LV2, OOMPAH (2 shots): oom on the one, pah on three.
//! - LV3, BRASS WALL (shield): a brass dome over the side.
//! - LOW, SUBSONIC (every ball): the page ripples like water under every enemy ball.
//!
//! What is drawn: it takes three gulps of air and blows its own bell off, clapper and all, which tolls on whom it hits;
//! in a felt hat it throws a mug full of orange soda (oom) and a pretzel (pah); riveted brass plates lock round its side's
//! balls and stand until a blow bursts them; and it pumps the page like a loudspeaker, a note so low that only whales hear
//! it: the paper under every enemy ball turns to water, and a whale comes up under it and blows it off its back.

use bf_picture::page::strike::geom::{
    P, PI, TAU, bump, cos, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, BRASS_LO, Blow, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, SMOKE, Shot, Show, Strike,
    Tool, WHITE, Wear, Worn, charge, hex, jagged, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(the_bell).hit(TOLL),
    lv2: Act::new(oompah).marks(spilt),
    lv3: Act::new(brass_wall).hit(CLAP),
    low: Act::new(subsonic).marks(cockled).hit(Hit {
        dust: 0.0,
        chips: 0.0,
        star: 0.0,
        ..Hit::FULL.in_col(WATER)
    }),
    wears: Some(plates),
};

/// The bell's hoops are its hit: no star and no second ring beside them.
const TOLL: Hit = Hit {
    light: 0.0,
    ..Hit::SOFT
};

/// A wall that claps shut.
const CLAP: Hit = Hit {
    dust: 1.5,
    light: 0.8,
    ..Hit::FULL
};

const GOLD: Col = hex(0xffc62e);
const SODA: Col = hex(0xff7a1c);
const FOAM: Col = hex(0xfff8e6);
const STRAW: Col = hex(0xe23a4a);
const GLASS: Col = hex(0xc4dbe8);
const DOUGH: Col = hex(0xb5652b);
const FELT: Col = hex(0x3f7d43);
const WATER: Col = hex(0x4f8dff);
const DEEP: Col = hex(0x16286c);

// ---- The bell: three gulps of air, and it blows its own bell off

fn the_bell(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    breath(fx, s, shot);
    if shot.flies() {
        // it is lobbed: up over the page and down on its mark, its mouth first
        let h = MID + 0.5 + 3.4 * bump(shot.u);
        let tail = shot.tail_at(shot.u - 2.2 / shot.len, 5.0);
        fx.trail(MID, &tail, 1.3, GOLD, 0.6);
        fx.streaks(
            up(off(shot.head, shot.way, -2.6, 0.0), h),
            shot.way,
            3.6,
            1.0,
            WHITE,
            0.9,
        );
        let wobble = 0.22 * sin(9.0 * shot.gone);
        bell(
            fx,
            up(off(shot.head, shot.way, -SHORT * shot.u, 0.0), h),
            shot.way + wobble,
            1.0,
            (1.0, 1.0),
            0.5 * sin(16.0 * shot.gone),
        );
        fx.pool(shot.head, 2.6, GOLD, 0.6);
    } else if shot.age >= 0.0 {
        toll(fx, s, shot);
    }
}

/// The tuba's bell, its mouth's middle at `at` and pointing at `way`, `k` its size, drawn `sq` as long and as wide, its
/// clapper swung `clap` to one side.
fn bell(fx: &mut Fx, at: P3, way: f64, k: f64, sq: (f64, f64), clap: f64) {
    let mut t = Tool::new(Place::along(at, way).scaled(k * sq.0, k * sq.1));
    let coil = smooth(
        &[(-2.45, 0.0), (-2.95, 0.12), (-3.2, 0.62), (-2.85, 1.05), (-2.35, 0.95)],
        5,
    );
    t.taper(&coil, 0.3 * k, 0.2 * k, BRASS).metal();
    t.bell(-2.55, 0.0, 0.36, 1.5, 0.62, BRASS);
    t.bar(-2.35, -0.48, -2.1, 0.48, BRASS_HI).metal();
    t.bar(-1.72, -0.5, -1.55, 0.5, BRASS_LO).metal();
    t.rod((-0.25, 0.25 * clap), (0.18, clap), 0.09 * k, BRASS_LO)
        .dot((0.28, 1.1 * clap), 0.3 * k, BRASS_HI)
        .metal();
    fx.tool(t);
}

/// How far before the ball's rim the middle of its mouth stops: its lip strikes the ball and does not cover it.
const SHORT: f64 = 0.45;

/// The bell on its mark: it claps on, tolls, and is thrown off to roll away on the page.
fn toll(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (touch, way) = shot.at(1.0);
    let (c, r, age) = (off(touch, way, 0.9, 0.0), s.reach.max(2.4), shot.age);
    // thrown off after it has tolled twice
    let fly = seg(age, 0.2, 0.95);
    let swing = 0.3 * ring(age, 4.0, 0.7) * (1.0 - fly);
    let flat = fade(age, 0.12);
    let sq = (1.0 - 0.2 * flat + 0.1 * ring(age, 6.0, 0.5), 1.0 + 0.14 * flat);
    let side = if rnd(s.seed, 1) > 0.5 { 1.0 } else { -1.0 };
    let rolls = seg(age, 0.95, 2.2);
    let p = off(
        touch,
        way,
        -SHORT - 4.6 * eo(fly) - 0.5 * rolls,
        side * (2.2 * fly + 1.1 * eo(rolls)),
    );
    let h = if fly < 1.0 {
        MID + 0.7 + 3.6 * bump(fly) - 1.6 * fly
    } else {
        0.7
    };
    let turned = way + swing + side * (fly * 1.25 * TAU + 1.2 * eo(rolls));
    // its sound: a fat hoop out to where it reaches, the page shivering under it, and a thin one as it tolls again
    let run = seg(age, 0.0, 0.5);
    if run < 1.0 {
        fx.ripple(c, r * (0.5 + 0.7 * eo(run)), 1.0, 1.6, 0.2 * (1.0 - run));
    }
    for (from, w, col) in [(-0.02, 0.56, GOLD), (0.26, 0.26, GOLD)] {
        let u = seg(age, from, from + 0.5);
        if u > 0.0 && u < 1.0 {
            fx.ring3(
                up(c, LOW),
                r * (0.62 + 0.52 * eo(u)),
                w * (1.0 - 0.7 * u),
                col,
                (1.0 - u) * 1.8,
            );
        }
    }
    fx.cracks(
        c,
        1.05 * r,
        9,
        0.45 + 0.55 * eo(age / 0.12),
        0.9 * (1.0 - s.on(2.6, 4.2)),
        s.seed,
    );
    if fly < 0.4 {
        // it shakes: a mark on both its sides
        for dir in [-1.0, 1.0] {
            let a = turned + PI + dir * 1.35;
            let q = up(polar(p, turned + PI + dir * 1.5, 0.0), MID + 0.6);
            fx.arc3(q, 2.4, a - 0.5, a + 0.5, 0.26, WHITE, 0.95 * (1.0 - 2.5 * fly));
        }
    }
    bell(fx, up(p, h), turned, 1.0, sq, 0.75 * ring(age + 0.06, 4.0, 1.4));
    if fly >= 1.0 {
        fx.dust(p, 1.2, seg(age, 0.95, 1.4), s.seed + 3);
    }
    fx.flash(up(c, 2.6), GOLD, 1.8, r, age);
}

/// The wind-up: it gulps air on three eighths and swells, its bell opening before it; then it is all blown out.
fn breath(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let full: f64 = (0..3)
        .map(|i| eo(s.since(-4.0 + 0.5 * f64::from(i)) / 0.18) / 3.0)
        .sum();
    let gulp = (0..3)
        .map(|i| fade(s.since(-4.0 + 0.5 * f64::from(i)), 0.2))
        .fold(0.0, f64::max);
    let gone = shot.gone;
    if gone < 0.0 {
        // (it holds its breath, shaking, before it blows)
        let held = seg(gone, -0.3, 0.0);
        let k = (0.45 + 0.55 * full) * (1.0 + 0.1 * gulp);
        let at = polar(s.me, s.way, 0.85 + 1.5 * k);
        bell(
            fx,
            up(at, MID + 0.5),
            s.way + 0.05 * held * sin(s.t * 70.0),
            k,
            (1.0, 1.0),
            0.0,
        );
        for i in 0..9u64 {
            let own = (s.t * 2.4 + i as f64 / 9.0).fract();
            let an = s.way + 1.15 * rnd2(s.seed, i);
            let (r0, r1) = (3.6 * (1.0 - own), 3.6 * (1.0 - own) + 1.2);
            fx.trail(
                MID + 0.6,
                &[polar(at, an, r1), polar(at, an, r0)],
                0.22,
                WHITE,
                0.9 * bump(own) * (1.0 - held),
            );
        }
        fx.pose(
            s.who,
            Pose {
                size: 1.0 + 0.24 * full + 0.05 * gulp,
                off: polar((0.0, 0.0), s.way, -0.14 * held),
                ..Pose::REST
            },
        );
        return;
    }
    let blown = fade(gone, 0.45);
    let lips = polar(s.me, s.way, 1.5);
    fx.star(up(polar(s.me, s.way, 1.6), MID + 0.8), 1.6, GOLD, gone, s.seed);
    fx.blast(up(lips, MID + 0.2), s.way, 4.2, 0.75, GOLD, gone / 0.5, 4);
    for i in 0..6u64 {
        let u = seg(gone, 0.02 * i as f64, 0.7);
        let p = off(
            lips,
            s.way,
            0.2 + 2.6 * eo(u) * rnd(s.seed, 30 + i),
            1.2 * rnd2(s.seed, 20 + i) * eo(u),
        );
        if u > 0.0 {
            fx.puff(up(p, MID), 0.75, SMOKE, u, s.seed + i);
        }
    }
    fx.flash(up(lips, 2.4), GOLD, 1.4, 3.0, gone);
    fx.pose(
        s.who,
        Pose {
            size: 1.0 - 0.14 * blown,
            off: polar((0.0, 0.0), s.way, -0.42 * blown),
            squash: -0.26 * blown + 0.12 * ring(gone, 4.0, 0.6),
            way: s.way,
            ..Pose::REST
        },
    );
}

// ---- OOMPAH: in its felt hat, a stein on the one and a pretzel after it

fn oompah(fx: &mut Fx, s: &Strike) {
    band(fx, s);
    for shot in &s.shots {
        if shot.i % 2 == 0 {
            stein(fx, s, shot);
        } else {
            pretzel(fx, s, shot);
        }
    }
}

/// The wind-up: it dances, heavy on the oom and light on the pah, in a felt hat with a feather.
fn band(fx: &mut Fx, s: &Strike) {
    let half = (s.b * 2.0).floor();
    let since = s.since(half / 2.0);
    let oom = half.rem_euclid(2.0) < 0.5;
    let dance = eo(s.on(-4.0, -3.8)) * (1.0 - s.on(3.0, 3.6));
    let hop = if oom { 0.0 } else { 0.55 * bump(since / (0.5 * s.beat)) };
    let lean = if (half / 2.0).floor().rem_euclid(2.0) < 0.5 {
        1.0
    } else {
        -1.0
    };
    let sway = lean * 0.3 * eio(since / (0.5 * s.beat)).min(1.0);
    let thump = if oom { fade(since, 0.22) } else { 0.0 };
    let pose = Pose {
        off: (sway * dance, 0.0),
        lift: 0.9 * hop * dance,
        squash: -0.2 * thump * dance,
        way: PI / 2.0,
        roll: 13.0 * sway / 0.3 * dance,
        ..Pose::REST
    };
    fx.pose(s.who, pose);
    if oom && s.b < 3.0 {
        fx.dust(s.me, 1.5, seg(since, 0.0, 0.4), s.seed + (half + 20.0) as u64);
        fx.shock(s.me, 2.4, seg(since, 0.0, 0.35), mix(GOLD, WHITE, 0.4));
    }
    let on = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(3.2, 3.8)));
    if on > 0.05 {
        let (c, lift) = ((s.me.0 + pose.off.0, s.me.1), pose.lift);
        let top = (
            c.0 + 0.16 + 0.25 * sway,
            c.1 - (0.86 + 0.1 * thump + 0.12 * hop) * (1.0 + 0.07 * lift),
        );
        // it falls on from above, and hops a little later than its wearer
        let drop = 2.2 * (1.0 - eo(s.on(-4.0, -3.75)));
        let roll = 0.2 + 0.24 * sway / 0.3 * dance;
        let mut t = Tool::new(
            Place::facing(up((top.0, top.1 - drop), MID + 1.0 + lift), roll).scaled(on, on * (1.0 - 0.18 * thump)),
        );
        t.taper(&[(0.42, 0.2), (0.72, 0.72), (0.95, 1.28)], 0.17, 0.05, WHITE)
            .taper(&[(0.38, 0.16), (0.6, 0.6)], 0.13, 0.12, hex(0xd8324a))
            .oval((0.0, 0.0), 1.02, 0.25, mix(FELT, INK, 0.25))
            .slab(
                &[
                    (-0.6, 0.02),
                    (-0.5, 0.66),
                    (-0.2, 0.82),
                    (0.02, 0.7),
                    (0.3, 0.84),
                    (0.52, 0.62),
                    (0.62, 0.02),
                ],
                FELT,
            )
            .slab(&[(-0.6, 0.04), (-0.57, 0.26), (0.6, 0.26), (0.62, 0.04)], hex(0xf0c040))
            .flat();
        fx.tool(t);
    }
}

/// A mug full of orange soda, foam on it and a red straw in it, standing at `at` turned by `roll`, `k` its size.
fn mug(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.taper(
        &smooth(&[(0.6, 0.42), (1.12, 0.45), (1.22, 0.0), (1.05, -0.45), (0.6, -0.5)], 5),
        0.14 * k,
        0.14 * k,
        GLASS,
    )
    .bar(-0.72, -1.0, 0.72, 0.62, GLASS)
    .bar(-0.6, -0.84, 0.6, 0.62, SODA)
    .flat();
    for x in [-0.38, 0.0, 0.38] {
        t.bar(x - 0.09, -0.74, x + 0.06, 0.44, hex(0xffc074)).flat();
    }
    t.taper(&[(0.18, 0.5), (0.5, 1.95)], 0.13 * k, 0.13 * k, STRAW);
    for (x, y, r) in [
        (-0.66, 0.42, 0.2),
        (0.62, 0.5, 0.18),
        (-0.5, 0.72, 0.32),
        (0.48, 0.74, 0.32),
        (0.0, 0.84, 0.42),
        (-0.2, 0.62, 0.3),
        (0.26, 0.62, 0.28),
    ] {
        t.dot((x, y), r * k, FOAM);
    }
    fx.tool(t);
}

/// How far before the ball's rim the middles of the mug and of the pretzel are as they strike it: they touch it and do not
/// cover it.
const FOOT: f64 = 1.15;
const LOOP: f64 = 1.25;

/// OOM: the mug, thrown end over end, smashed on whom it hits.
fn stein(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (touch, way) = shot.at(1.0);
    let k = 1.3;
    // it strikes with its foot, the straw and the foam behind it
    let last = way - PI / 2.0 + 0.35;
    if shot.flies() {
        let h = MID + 0.5 + 3.6 * bump(shot.u);
        let turn = last - (1.0 - shot.u) * 2.0 * TAU;
        fx.trail(MID, &shot.tail_at(shot.u - 1.0 / shot.len, 4.5), 1.2, SODA, 0.7);
        // what it spills on its way
        let every = 0.09;
        for i in 0..7 {
            let left = (shot.gone / every).floor() * every - every * f64::from(i);
            if left > 0.0 {
                let from = shot.at(shot.u - (shot.gone - left) / shot.gone.max(1e-6) * shot.u).0;
                let seed = s.seed + (left / every) as u64;
                fx.splash(
                    up(from, 2.5),
                    Some(shot.way + PI),
                    shot.gone - left,
                    0.6,
                    3,
                    4.0,
                    SODA,
                    seed,
                );
            }
        }
        mug(fx, up(off(shot.head, shot.way, -FOOT * shot.u, 0.0), h), turn, k);
        return;
    }
    let age = shot.age;
    if age < 0.0 {
        return;
    }
    let c = off(touch, way, 1.0, 0.0);
    // the soda bursts out from under the ball, foam on it
    fx.crown(up(c, LOW), 3.5, seg(age, -0.03, 0.62), SODA, s.seed + 64);
    fx.crown(up(c, LOW + 0.1), 2.2, seg(age, -0.03, 0.5), FOAM, s.seed + 65);
    if age < 0.03 {
        mug(fx, up(off(touch, way, -FOOT, 0.0), MID + 0.7), last, k);
    } else {
        // only its handle is left, and flies off
        let fly = seg(age, 0.03, 0.9);
        let p = off(touch, way, -1.0 - 3.0 * eo(fly), -1.8 * fly);
        let mut t = Tool::new(Place::facing(up(p, MID + 3.4 * bump(fly) - 1.3 * fly), last - 9.0 * fly).scaled(k, k));
        t.taper(
            &smooth(
                &[(-0.4, 0.46), (0.12, 0.45), (0.22, 0.0), (0.05, -0.45), (-0.4, -0.5)],
                5,
            ),
            0.14 * k,
            0.14 * k,
            GLASS,
        );
        fx.tool(t);
    }
    let seed = s.seed + 60;
    if age > 0.012 {
        fx.splash(up(c, 1.6), None, age, 0.9, 6, 9.5, SODA, seed);
        fx.chips(up(touch, 1.8), None, age, 1.3, 10, 9.0, GLASS, seed + 2);
    }
    for i in 0..5u64 {
        let u = seg(age, 0.0, 0.75 + 0.3 * rnd(seed, i));
        let p = polar(
            c,
            i as f64 * TAU / 5.0 + rnd(seed, 40 + i),
            1.2 + (0.5 + 1.2 * rnd(seed, 50 + i)) * eo(u),
        );
        fx.puff(up(p, 0.9), 0.5, FOAM, u, seed + i);
    }
    fx.flash(up(c, 2.4), SODA, 1.6, 3.0, age);
}

/// PAH: the pretzel, spinning flat over the page, bitten in two by the blow.
fn pretzel(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (touch, way) = shot.at(1.0);
    let k = 1.35;
    if shot.flies() {
        fx.trail(
            MID,
            &shot.tail_at(shot.u - 1.0 / shot.len, 4.5),
            0.9,
            hex(0xe8a45c),
            0.6,
        );
        fx.streaks(
            up(off(shot.head, shot.way, -1.2, 0.0), MID),
            shot.way,
            2.6,
            1.0,
            WHITE,
            0.9,
        );
        let at = off(shot.head, shot.way, -LOOP * shot.u, 0.0);
        knot(fx, up(at, MID + 0.6), 15.0 * shot.gone, k, 1.0);
        return;
    }
    let age = shot.age;
    if age < 0.0 {
        return;
    }
    let fly = seg(age, 0.03, 0.75);
    let again = seg(age, 0.75, 1.0);
    let p = off(touch, way, -LOOP - 2.6 * eo(fly) - 0.4 * again, 1.9 * fly + 0.2 * again);
    let h = if fly < 1.0 {
        lerp(MID + 0.7, 0.3, fly) + 3.6 * bump(fly)
    } else {
        0.3 + 0.6 * bump(again)
    };
    let flat = 1.0 - 0.3 * fade(age, 0.12);
    knot(fx, up(p, h), 0.4 + 11.0 * eo(fly) + 0.7 * again, k, flat);
    if age > 0.012 {
        fx.chips(up(touch, 1.8), None, age, 1.4, 12, 8.0, DOUGH, s.seed + 80);
        fx.chips(up(touch, 1.8), None, age, 1.4, 7, 9.0, WHITE, s.seed + 81);
    }
}

/// The pretzel itself.
fn knot(fx: &mut Fx, at: P3, roll: f64, k: f64, flat: f64) {
    const LINE: [P; 15] = [
        (-0.44, -0.6),
        (-0.02, 0.0),
        (0.16, 0.42),
        (0.52, 0.72),
        (0.92, 0.5),
        (0.95, -0.02),
        (0.6, -0.52),
        (0.0, -0.74),
        (-0.6, -0.52),
        (-0.95, -0.02),
        (-0.92, 0.5),
        (-0.52, 0.72),
        (-0.16, 0.42),
        (0.02, 0.0),
        (0.44, -0.6),
    ];
    let line = smooth(&LINE, 4);
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k * flat));
    t.taper(&line, 0.2 * k, 0.2 * k, DOUGH);
    // the strand that crosses lies on top, and salt all over
    t.taper(&line[line.len() - 9..], 0.2 * k, 0.17 * k, DOUGH);
    for (i, p) in line.iter().enumerate().skip(2).step_by(4) {
        let side = 0.07 * rnd2(5, i as u64);
        t.dot((p.0 + side, p.1 - side), 0.045 * k, FOAM).flat();
    }
    fx.tool(t);
}

/// What the oompah leaves: the soda soaked into the page with its ring of foam, and crumbs.
fn spilt(fx: &mut Fx, s: &Strike) {
    for (i, m) in s.marks.iter().enumerate().filter(|(_, m)| m.age >= 0.0) {
        let seed = s.seed + 100 * i as u64;
        if i % 2 == 0 {
            let r = 2.3 * eo(m.age / 0.35 + 0.35);
            let dry = seg(m.age, 1.0, 8.0);
            fx.soak(m.at, r, hex(0xf0b24c), lerp(1.0, 0.72, dry), seed);
            let mut pen = fx.paper();
            for j in 0..16u64 {
                let p = polar(
                    m.at,
                    j as f64 * TAU / 16.0 + 0.3 * rnd(seed, 60 + j),
                    r * (0.84 + 0.12 * rnd(seed, 80 + j)),
                );
                pen.disc(
                    p,
                    (0.1 + 0.12 * rnd(seed, 90 + j)) * (1.0 - 0.6 * dry),
                    FOAM,
                    0.9 * (1.0 - 0.7 * dry),
                );
            }
        } else {
            let mut pen = fx.paper();
            for j in 0..18u64 {
                let p = polar(m.at, rnd(seed, j) * TAU, 0.6 + 2.2 * rnd(seed, 20 + j));
                let k = 0.06 + 0.1 * rnd(seed, 40 + j);
                pen.disc((p.0 + 0.03, p.1 + 0.04), k + 0.03, INK, 0.5).disc(
                    p,
                    k,
                    if j % 4 == 0 { FOAM } else { DOUGH },
                    1.0,
                );
            }
        }
    }
}

// ---- BRASS WALL: a bank vault shuts round every ball of its side

/// How many wedges a vault has, and how far out they lie: their inner and outer edge.
const WEDGES: usize = 8;
const VAULT: (f64, f64) = (1.12, 1.92);
/// What shines through its seams.
const VIOLET: Col = hex(0x8d6bff);

fn brass_wall(fx: &mut Fx, s: &Strike) {
    the_bell(fx, s);
    for (j, g) in s.given.iter().enumerate().filter(|(_, g)| g.what == Wear::Shield) {
        let seed = s.seed + 40 * j as u64;
        if g.age >= 0.0 {
            // the clang as it locks
            fx.star(up(g.at, LOW), 3.0, BRASS_HI, g.age, seed);
            fx.shock(g.at, 3.6, seg(g.age, 0.0, 0.36), GOLD);
            fx.flash(up(g.at, 2.6), GOLD, 1.3, 2.8, g.age);
            continue;
        }
        // on every beat two pairs of wedges slam in, each from its own two sides
        let lit = s.on(-3.5, 0.0);
        fx.pool(g.at, 2.5, VIOLET, 0.8 * lit);
        for i in 0..WEDGES {
            let b = -4.0 + 0.75 * (i % 4) as f64;
            let age = s.since(b);
            if age < 0.0 {
                continue;
            }
            let an = wedge_at(i);
            let in_ = ei(seg(age, 0.0, 0.17));
            let shut = VAULT.0 + 2.6 * (1.0 - in_) + 0.10 * ring(age - 0.17, 6.0, 0.25);
            wedge(
                fx,
                g.at,
                an,
                shut,
                pop(seg(age, 0.0, 0.12)),
                0.75 * fade(age - 0.17, 0.12),
                0.0,
            );
            for side in [-0.3, 0.3] {
                let u = seg(age, 0.17, 0.55);
                if u > 0.0 {
                    fx.puff(
                        up(polar(g.at, an + side, 1.95 + 0.7 * eo(u)), 0.4),
                        0.42,
                        SMOKE,
                        u,
                        seed + i as u64,
                    );
                }
            }
        }
        // its wheel drops on from above and spins shut as the one falls
        let fall = s.on(-1.0, -0.62);
        if fall > 0.0 {
            let turn = 2.6 * (1.0 - eio(s.on(-0.62, 0.0)));
            wheel(fx, up(g.at, MID + 0.6 + 4.0 * (1.0 - ei(fall))), turn, 1.0, 0.0);
        }
    }
}

/// Where the wedge `i` stands round the ball: the first four a quarter apart, the others over against each other.
fn wedge_at(i: usize) -> f64 {
    ((i % 4) as f64 + 4.0 * (i / 4) as f64) * TAU / WEDGES as f64 - PI / 2.0
}

/// One wedge of the vault round `c`, at the angle `an`, its inner edge `r` out, `k` its size, `hot` white, and turned
/// by `spin` about itself.
fn wedge(fx: &mut Fx, c: P, an: f64, r: f64, k: f64, hot: f64, spin: f64) {
    let mid = (VAULT.1 - VAULT.0) / 2.0;
    let place = Place::facing(up(polar(c, an, r + mid), MID + 0.3), an + PI / 2.0 + spin);
    fx.tool(wedge_on(place.scaled(k, k), hot));
}

fn wedge_on(place: Place, hot: f64) -> Tool {
    let (r0, r1) = VAULT;
    let mid = (r1 - r0) / 2.0;
    // (edge to edge, a seam of light between them)
    let half = |r: f64| r * 0.4142 - 0.035;
    let shape = |g: f64| {
        [
            (-half(r0 + g) + g, g - mid),
            (half(r0 + g) - g, g - mid),
            (half(r1 - g) - g, mid - g),
            (-half(r1 - g) + g, mid - g),
        ]
    };
    let warm = |col: Col| mix(col, WHITE, hot);
    let mut t = Tool::new(place);
    t.slab(&shape(0.0), warm(BRASS_LO)).metal();
    t.slab(&shape(0.13), warm(BRASS)).metal();
    for x in [-0.46, 0.0, 0.46] {
        t.dot((x, mid - 0.3), 0.085, warm(BRASS_HI));
    }
    t
}

/// The vault's wheel round the glass, turned by `turn`, `k` its size: the instrument is seen through its middle.
fn wheel(fx: &mut Fx, at: P3, turn: f64, k: f64, hot: f64) {
    let steel = mix(hex(0xc9d2e2), WHITE, hot);
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k));
    for i in 0..5 {
        let an = f64::from(i) * TAU / 5.0;
        let p = |r: f64| polar((0.0, 0.0), an, r);
        t.rod(p(1.0), p(1.42), 0.1 * k, steel).metal();
        t.dot(p(1.5), 0.19 * k, mix(hex(0xb02a3a), WHITE, hot));
    }
    let hoop: Vec<P> = (0..=28)
        .map(|i| polar((0.0, 0.0), f64::from(i) * TAU / 28.0, 1.0))
        .collect();
    t.taper(&hoop, 0.13 * k, 0.13 * k, steel).metal();
    fx.tool(t);
}

/// The vault as it stands round a ball, a glint going round it, and as a blow bursts it.
fn plates(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Shield {
        return;
    }
    let Some(gone) = w.ended else {
        let slam = ring(w.age, 7.0, 0.35);
        fx.pool(w.at, 2.4, VIOLET, 0.55 + 0.25 * sin(w.t * 3.0 + w.ball as f64));
        let glint = (w.t * 0.8 + 0.13 * w.ball as f64).fract() * 2.4 * WEDGES as f64;
        for i in 0..WEDGES {
            let an = wedge_at(i);
            let near = (glint - (an + PI / 2.0).rem_euclid(TAU) / TAU * WEDGES as f64).abs();
            let hot = (0.55 * (1.0 - near).max(0.0)).max(0.8 * fade(w.age, 0.2));
            wedge(fx, w.at, an, VAULT.0 + 0.06 * slam, 1.0, hot, 0.0);
        }
        wheel(fx, up(w.at, MID + 0.6), 0.5 * slam, 1.0, 0.5 * fade(w.age, 0.2));
        return;
    };
    // the wedges the blow meets flash and fly farthest
    let from = w.blow.map(|b| b + PI);
    let shrink = 1.0 - ei(seg(gone, 0.85, 1.2));
    if shrink > 0.02 {
        for i in 0..WEDGES {
            let (an, one) = (wedge_at(i), i as u64);
            let hit = from.map_or(0.5, |f| 0.5 + 0.5 * cos(an - f));
            let fly = seg(gone, 0.02 + 0.03 * (1.0 - hit), 0.75 + 0.2 * rnd(w.seed, one));
            let out = VAULT.0 + 0.4 + (1.4 + 1.8 * hit + rnd(w.seed, 10 + one)) * eo(fly);
            let h = MID + 0.4 + (2.0 + 2.0 * hit) * bump(fly) - (MID + 0.1) * fly;
            let spin = (1.5 + 4.0 * rnd(w.seed, 20 + one)) * fly;
            let p = polar(w.at, an + 0.3 * rnd2(w.seed, 30 + one) * fly, out);
            let place = Place::facing(up(p, h), an + PI / 2.0 + spin);
            // (tumbling, it is seen edge on by turns)
            let tilt = 0.4 + 0.6 * cos(1.7 * spin).abs();
            fx.tool(wedge_on(place.scaled(shrink, shrink * tilt), fade(gone, 0.2) * hit));
        }
        let fly = eo(seg(gone, 0.02, 0.9));
        let way = w.blow.unwrap_or(0.6);
        wheel(
            fx,
            up(
                polar(w.at, way + 0.5, 3.4 * fly),
                MID + 0.8 + 3.4 * bump(fly) - 2.0 * fly,
            ),
            9.0 * fly,
            shrink,
            fade(gone, 0.2),
        );
    }
    if gone > 0.012 {
        fx.chips(up(w.at, MID), w.blow, gone, 1.0, 12, 10.0, BRASS_HI, w.seed);
    }
    fx.shock(w.at, 4.2, seg(gone, 0.0, 0.36), BRASS_HI);
}

// ---- SUBSONIC: it pumps the page until the paper is water, and the whales answer

fn subsonic(fx: &mut Fx, s: &Strike) {
    fx.dim(0.45 * eio(s.on(-4.0, -2.0)) * (1.0 - eio(s.on(2.6, 3.8))));
    charge(fx, s, WATER, 1.0, -0.1);
    speaker(fx, s);
    for blow in &s.blows {
        whale(fx, s, blow);
    }
}

/// The shooter as the cone of a loudspeaker: every beat it is driven down and a swell runs out over the whole page.
fn speaker(fx: &mut Fx, s: &Strike) {
    let out = pop(s.on(-4.0, -3.6)) * (1.0 - ei(s.on(2.4, 3.2)));
    let beat = s.b.floor().min(1.0);
    let since = s.since(beat);
    let grown = seg(s.b, -4.0, 0.0);
    let push = (0.4 + 0.6 * grown) * fade(since, 0.32);
    for b in [-4.0, -3.0, -2.0, -1.0, 0.0, 1.0] {
        let age = s.since(b);
        let k = 0.3 + 0.7 * seg(b, -4.0, 0.0);
        if (0.0..1.5).contains(&age) {
            fx.ripple(s.me, 1.4 + 10.0 * age, 2.3, 1.6, 0.42 * k * (1.0 - age / 1.5));
        }
        fx.shock(s.me, 3.2 + 2.2 * k, seg(age, 0.0, 0.5), WATER);
    }
    if out > 0.05 {
        // the driver: a black rubber ring, a ribbed cone, bolts round it
        let mut pen = fx.paper();
        pen.disc(s.me, 2.75 * out, INK, 0.95)
            .disc(s.me, 2.62 * out, hex(0x3a3f52), 1.0);
        for i in 0..8 {
            let p = polar(s.me, f64::from(i) * TAU / 8.0 + 0.2, 2.42 * out);
            pen.disc(p, 0.12, INK, 1.0)
                .disc((p.0 - 0.02, p.1 - 0.02), 0.08, hex(0xb9c2d8), 1.0);
        }
        for (r, col) in [
            (2.2, 0x14141f),
            (2.02, 0x2b2f42),
            (1.8, 0x14141f),
            (1.68, 0x353b52),
            (1.46, 0x2a2f44),
            (1.3, 0x1c1f30),
        ] {
            pen.disc(s.me, (r + 0.14 * push) * out, hex(col), 1.0);
        }
        for a0 in [-2.6, 0.5] {
            pen.arc(s.me, (1.92 + 0.14 * push) * out, 0.1, a0, a0 + 1.1, hex(0x8f9abc), 0.9);
        }
    }
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.2 * push,
            squash: 0.06 * ring(since, 9.0, 0.4),
            way: 0.0,
            glow: grown * out,
            ..Pose::REST
        },
    );
}

/// The page turned to water under an enemy's ball. What answers a note so low is a whale: its shadow comes up under the
/// ball, on the hit its back breaks out of the page, and what it blows off throws the ball up.
fn whale(fx: &mut Fx, s: &Strike, b: &Blow) {
    let col = if b.friendly { hex(0xff5a5a) } else { WATER };
    let age = b.age;
    let seed = s.seed + b.ball as u64 * 17;
    let r = 3.15 * eio(seg(age, -1.5, -0.3)) * (1.0 - eio(seg(age, 1.0, 1.9)));
    if r > 0.05 {
        pool(fx, s, b, r, col);
    }
    // it swims away from the shooter, as a rule along the page: the next ball stands above or below
    let way = s.way + 0.35 * rnd2(seed, 3);
    let (near, deep) = (seg(age, -1.1, -0.02), seg(age, 0.42, 1.0));
    if near > 0.0 && deep < 1.0 {
        // its shadow in the deep: up under the ball, and down again
        let k = if age < 0.0 {
            0.35 + 0.6 * ei(near)
        } else {
            0.7 - 0.4 * deep
        };
        let from = polar(b.at, way, -1.6 * (1.0 - eo(near)) + 0.7 * deep);
        let place = Place::along(up(from, 0.0), way + 0.12 * sin(3.0 * s.t) * (1.0 - near));
        let a = (0.3 + 0.55 * near) * (1.0 - deep);
        for shape in whale_shapes() {
            let pts: Vec<P> = shape.iter().map(|p| place.point((p.0 * k, p.1 * k))).collect();
            fx.paper().poly(&pts, hex(0x0a1236), a);
        }
    }
    if age < 0.0 {
        // the ball bobs on the water, and is lifted by the swell before it
        let on = eio(seg(age, -1.4, -0.4));
        fx.pose(
            b.ball,
            Pose {
                lift: 0.3 * on * sin(s.t * 6.0 + b.i as f64) + 0.5 * ei(seg(age, -0.3, 0.0)),
                roll: 9.0 * on * sin(s.t * 4.0 + 2.0 * b.i as f64),
                ..Pose::REST
            },
        );
    }
    if age >= 0.0 {
        breach(fx, b, way, col, seed);
    }
    if age < 0.0 {
        return;
    }
    let drops = mix(col, WHITE, 0.35);
    if age > 0.012 {
        fx.splash(up(b.at, 1.4), None, age, 1.0, 14, 12.0, drops, seed);
        fx.splash(up(b.at, 0.6), None, age - 0.7, 0.6, 9, 6.5, drops, seed + 1);
    }
    fx.shock(b.at, 3.0, seg(age, 0.7, 1.05), WATER);
    for from in [0.0, 0.7] {
        let since = age - from;
        if (0.0..1.1).contains(&since) {
            let k = if from > 0.0 { 0.6 } else { 1.0 };
            fx.ripple(b.at, 2.4 + 8.0 * since, 1.5, 2.0, 0.5 * k * (1.0 - since / 1.1));
        }
    }
    if !b.popped {
        let toss = seg(age, 0.0, 0.7);
        fx.pose(
            b.ball,
            Pose {
                lift: 0.7 * fade(age, 0.05) + 6.0 * bump(toss),
                roll: 360.0 * eio(toss),
                size: 1.0 - 0.14 * fade(age - 0.7, 0.2),
                ..Pose::REST
            },
        );
    }
}

/// The water under the ball, `r` out: deep in the middle, its edge lapping, rings running out over it.
fn pool(fx: &mut Fx, s: &Strike, b: &Blow, r: f64, col: Col) {
    let shape = |k: f64, wild: f64| -> Vec<P> {
        (0..36)
            .map(|i| {
                let an = f64::from(i) * TAU / 36.0;
                let w = 1.0 + wild * (0.05 * sin(5.0 * an + 5.0 * s.t) + 0.035 * sin(9.0 * an - 7.0 * s.t));
                polar(b.at, an, r * k * w)
            })
            .collect()
    };
    let mut pen = fx.paper();
    pen.poly(&shape(1.05, 1.0), INK, 0.9)
        .poly(&shape(1.0, 1.0), mix(col, WHITE, 0.35), 1.0)
        .poly(&shape(0.93, 1.0), mix(DEEP, col, 0.55), 1.0)
        .poly(&shape(0.72, 1.2), mix(DEEP, col, 0.3), 1.0)
        .poly(&shape(0.46, 1.4), mix(DEEP, col, 0.12), 1.0);
    for i in 0..3 {
        let u = (s.t * 0.9 + f64::from(i) / 3.0).fract();
        let q = r * (0.42 + 0.5 * u);
        for a0 in [-2.9, -0.4, 1.7] {
            let a = a0 + 0.7 * f64::from(i);
            pen.arc(b.at, q, 0.07, a, a + 1.0 + 0.5 * u, mix(col, WHITE, 0.6), 0.9 * bump(u));
        }
    }
}

/// The outlines of a whale as it is known from above, its nose at 3 and its tail at -3: its two flippers swept back, and
/// its body with the broad head and the two flukes, the notch between them.
fn whale_shapes() -> [Vec<P>; 3] {
    let side = smooth(
        &[
            (3.0, 0.0),
            (2.94, 0.78),
            (2.5, 1.36),
            (1.6, 1.68),
            (0.5, 1.66),
            (-0.6, 1.34),
            (-1.4, 0.8),
            (-1.9, 0.36),
            (-2.05, 0.42),
            (-2.25, 1.0),
            (-2.75, 1.7),
            (-3.15, 2.05),
        ],
        3,
    );
    let behind = smooth(&[(-3.15, 2.05), (-3.2, 1.3), (-3.3, 0.6), (-2.85, 0.0)], 3);
    let half: Vec<P> = side.into_iter().chain(behind.into_iter().skip(1)).collect();
    let other: Vec<P> = half.iter().rev().skip(1).map(|p| (p.0, -p.1)).collect();
    let flipper = |k: f64| {
        let pts = [
            (1.45, 1.2),
            (1.15, 2.0),
            (0.5, 2.65),
            (-0.35, 3.0),
            (-0.75, 2.85),
            (-0.45, 2.35),
            (0.1, 1.85),
            (0.3, 1.2),
        ];
        smooth(&pts, 3).into_iter().map(|p| (p.0, k * p.1)).collect()
    };
    [flipper(1.0), flipper(-1.0), half.into_iter().chain(other).collect()]
}

/// The whale out of the water, swimming `way`, `b` the blow it deals: its back under the ball in a ring of foam, its
/// spout, and it is gone again.
fn breach(fx: &mut Fx, b: &Blow, way: f64, col: Col, seed: u64) {
    let age = b.age;
    let foam = 1.0 - ei(seg(age, 0.2, 0.62));
    if foam > 0.03 {
        let wide = (3.1 + 0.9 * eo(age / 0.2 + 0.25)) * (0.6 + 0.4 * foam);
        // (bright water inside its ring, for the dark whale to stand out from)
        let edge = |k: f64, inner: f64, n: u64| -> Vec<P> {
            let mut pts = jagged((0.0, 0.0), wide * k, 14, inner, 0.4, 0.3, seed + n);
            pts.push(pts[0]);
            smooth(&pts, 3)
        };
        let mut t = Tool::new(Place::facing(up(b.at, 0.3), 0.0));
        t.slab(&edge(1.0, 0.88, 0), WHITE)
            .slab(&edge(0.9, 0.9, 1), mix(col, WHITE, 0.7))
            .flat()
            .slab(&edge(0.82, 0.93, 2), mix(col, WHITE, 0.3))
            .flat();
        fx.tool(t);
    }
    for i in 0..9u64 {
        // spray rolling off it
        let an = (i as f64 + 0.6 * rnd(seed, 60 + i)) * TAU / 9.0;
        let u = seg(age, -0.03, 0.6 + 0.15 * rnd(seed, 70 + i));
        let at = polar(b.at, an, 2.9 + (1.2 + 0.6 * rnd(seed, 80 + i)) * eo(u));
        fx.puff(up(at, 0.45), 0.62, mix(WHITE, col, 0.05), u, seed + i);
    }
    let dive = eio(seg(age, 0.34, 0.66));
    if dive < 1.0 {
        back(fx, b, way, dive);
    }
    // its spout, under the ball it throws up
    let spray = mix(col, WHITE, 0.62);
    fx.crown(
        up(b.at, LOW + 0.9),
        1.5 + 0.7 * eo(age / 0.25),
        seg(b.now, -0.03, 0.62),
        spray,
        seed + 5,
    );
}

/// The whale's back as it lies in the water, `dive` of it under again: nose first.
fn back(fx: &mut Fx, b: &Blow, way: f64, dive: f64) {
    let k = 1.0 + 0.05 * bump(seg(b.age, 0.0, 0.3)) - 0.36 * dive;
    let skin = mix(hex(0x3f62b4), hex(0x16286c), 0.75 * dive);
    let (line, pale) = (mix(skin, INK, 0.5), mix(skin, WHITE, 0.55));
    let place = Place::along(up(polar(b.at, way, 0.7 * dive), LOW), way).scaled(k, k);
    let mut t = Tool::new(place);
    let [left, right, body] = whale_shapes();
    t.slab(&left, skin).slab(&right, skin).slab(&body, skin);
    // the lip round its broad head, the ridges on its nose, the line down its back with the little fin, its pale spots
    let lip: Vec<P> = (-8..=8)
        .map(|i| {
            let an = f64::from(i) * 0.17;
            (1.35 + 1.36 * cos(an), 1.34 * sin(an))
        })
        .collect();
    t.taper(&lip, 0.08, 0.08, line).flat();
    for y in [-0.24, 0.24] {
        t.taper(&[(2.45, 0.5 * y), (1.2, y)], 0.06, 0.1, pale).flat();
    }
    t.taper(&[(-1.0, 0.0), (-2.5, 0.0)], 0.12, 0.05, line).flat();
    t.slab(&[(-1.15, 0.0), (-1.75, 0.16), (-1.68, 0.0), (-1.75, -0.16)], line)
        .flat();
    for (x, y, r) in [(-0.95, 0.6, 0.12), (-1.25, 0.36, 0.07), (-1.05, -0.62, 0.09)] {
        t.oval((x, y), r, r, pale).flat();
    }
    for y in [-1.0, 1.0] {
        // the leading edge of a fluke, and an eye
        t.taper(&[(-2.2, 0.2 * y), (-2.9, 1.5 * y)], 0.09, 0.03, line).flat();
        t.oval((1.8, 1.4 * y), 0.21, 0.21, WHITE)
            .oval((1.86, 1.44 * y), 0.1, 0.1, INK)
            .flat();
    }
    fx.tool(t);
}

/// What the subsonic leaves: the page dried in rings where it was water, cockled and stained.
fn cockled(fx: &mut Fx, s: &Strike) {
    for b in &s.blows {
        let a = seg(b.age, 1.2, 2.0);
        if a <= 0.0 || !fx.seen(b.at, 3.0) {
            continue;
        }
        let seed = s.seed + b.ball as u64 * 17;
        let mut pen = fx.stain();
        for (k, w, col, on) in [
            (0.52, 1.0, hex(0xd3dcf0), 0.8),
            (1.0, 0.13, hex(0x5a6fae), 0.75),
            (0.9, 0.34, hex(0xaebbe0), 0.7),
            (0.62, 0.08, hex(0x7085bd), 0.7),
        ] {
            let pts: Vec<P> = (0..=36u64)
                .map(|i| {
                    let an = (i % 36) as f64 * TAU / 36.0;
                    let wild = 0.94 + 0.09 * sin(3.0 * an + seed as f64) + 0.06 * rnd(seed, i % 36);
                    polar(b.at, an, 2.4 * k * wild)
                })
                .collect();
            pen.stroke(&pts, w, w, col, on * a);
        }
    }
}
