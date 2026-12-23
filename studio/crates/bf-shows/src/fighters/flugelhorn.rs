//! FLUGELHORN's show ([`Show`]): the softest horn there is, and it fights with softness. Its wings and feathers come from its
//! Boxing moves; what they do here (the pillows, the feather that weighs a ton, the owl with her egg) is new.
//!
//! - Ordinary, Wingbeat (wave, blast): the pillow it sleeps on grows two little wings, flutters over like a fat bumblebee,
//!   hovers over the enemy, folds its wings and drops: WHUMP. It lies there and sleeps on, wakes, and flutters home.
//! - LV2, FLANKING CALL (2 shots): a pillow fight. Its two doubles tiptoe round both sides of the enemy and stop dead on
//!   every beat; left on the one, right on the two; then they go on with each other over its head.
//! - LV3, FEATHER SHOWER (fan): it shakes a pillow, and feathers rock over the page, ever so softly. One settles on the
//!   enemy, and it weighs a ton: the page cracks. A breath of air takes it away again. The rest of the shower comes down
//!   where nobody is, and weighs nothing.
//! - LOW, TAKE WING (giant): a shadow glides over the quiet page, and out of the dark over the lamp drops a giant white owl,
//!   her eyes first. She takes the enemy for her egg: sits down with it between her claws, shuffles it into place, turns her
//!   head right round.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Pen, Place, Pose, Shot, Show, Strike, Tool, WHITE, colour, hex,
    land, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(wingbeat).marks(dent).hit(Hit {
        star: 0.0,
        dust: 1.6,
        chips: 0.5,
        ..Hit::SOFT
    }),
    lv2: Act::new(flanking_call).hit(Hit::NONE),
    lv3: Act::new(feather_shower).marks(sunk).hit(Hit {
        star: 0.0,
        dust: 1.6,
        jolt: 0.0,
        ..Hit::FULL
    }),
    low: Act::new(take_wing).marks(imprint).hit(Hit {
        star: 0.0,
        dust: 1.8,
        ..Hit::FULL
    }),
    wears: None,
};

const DOWN: Col = hex(0xfbf8ec);
/// Down in the shade.
const DUSK: Col = hex(0xe0dbea);
const SAGE: Col = hex(0x9cc08f);
const SAGE_LO: Col = hex(0x5e8a63);
/// A feather's shaft.
const SHAFT: Col = hex(0xa58d76);
const BARS: Col = hex(0xb79f7c);
const GOLD: Col = hex(0xffc12e);
const HORN: Col = hex(0xe39a1e);
/// What is pressed into the paper.
const PRINT: Col = hex(0xb79c86);

// ---- Pillows and feathers

/// How far a pillow's corners are from its middle, to the side and up.
const WIDE: f64 = 1.42;
const TALL: f64 = 1.0;

/// A pillow round the middle of a tool's page, `k` its size, pressed flat by `flat` (below 0 plumped up), its ends hanging
/// down by `limp`.
fn pillow(t: &mut Tool, k: f64, flat: f64, limp: f64) {
    let (w, h) = (1.0 + 0.24 * flat, 1.0 - 0.46 * flat);
    let hang = |x: f64, y: f64| (x * w, y * h - limp * (x * x) * 0.34);
    let edge = smooth(
        &[
            hang(-WIDE, TALL),
            hang(-0.7, 0.86),
            hang(0.0, 0.93),
            hang(0.7, 0.86),
            hang(WIDE, TALL),
            hang(1.24, 0.42),
            hang(1.28, -0.1),
            hang(1.22, -0.5),
            hang(WIDE, -TALL),
            hang(0.7, -0.86),
            hang(0.0, -0.93),
            hang(-0.7, -0.86),
            hang(-WIDE, -TALL),
            hang(-1.22, -0.5),
            hang(-1.28, 0.1),
            hang(-1.24, 0.42),
            hang(-WIDE, TALL),
        ],
        3,
    );
    t.slab(&edge, DOWN);
    // its ticking, and the creases in its corners
    for x in [-0.86, -0.3, 0.3, 0.86] {
        let line = smooth(&[hang(1.02 * x, 0.72), hang(1.18 * x, 0.0), hang(1.02 * x, -0.72)], 4);
        t.taper(&line, 0.09 * k, 0.09 * k, SAGE).flat();
    }
    for (x, y) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        t.taper(
            &[hang(1.26 * x, 0.86 * y), hang(1.0 * x, 0.58 * y)],
            0.07 * k,
            0.03 * k,
            SAGE_LO,
        )
        .flat();
    }
}

/// A little wing on a tool's page, growing out of `root` to the side `side` (1 right, -1 left), beaten up by `beat` (-1
/// down to 1 up), `long` its length.
fn little_wing(t: &mut Tool, root: P, side: f64, beat: f64, long: f64, k: f64) {
    if long <= 0.05 {
        return;
    }
    for (i, (a, l)) in [(-0.5, 0.72), (-0.12, 0.95), (0.26, 1.12), (0.62, 1.05)]
        .into_iter()
        .enumerate()
    {
        let an = a + 0.85 * beat;
        let tip = (root.0 + side * cos(an) * l * long, root.1 + sin(an) * l * long);
        t.taper(
            &[root, tip],
            0.16 * k,
            0.24 * k,
            if i % 2 == 0 { DOWN } else { mix(DOWN, SAGE, 0.35) },
        );
    }
}

/// The edge of a feather, its tip up: a wide vane and a narrow one, torn where such things tear.
const VANES: [P; 21] = [
    (0.02, 1.5),
    (0.27, 1.3),
    (0.46, 0.98),
    (0.55, 0.6),
    (0.17, 0.26),
    (0.56, 0.36),
    (0.55, 0.0),
    (0.46, -0.32),
    (0.16, -0.58),
    (0.4, -0.5),
    (0.3, -0.78),
    (0.0, -1.02),
    (-0.2, -0.86),
    (-0.34, -0.5),
    (-0.38, -0.16),
    (-0.13, -0.22),
    (-0.41, 0.08),
    (-0.43, 0.5),
    (-0.36, 0.92),
    (-0.2, 1.28),
    (0.02, 1.5),
];

/// A big feather, the middle of its shaft at `at`, turned by `roll` (its tip up at 0), `k` its size, bent by `bend`.
fn feather(fx: &mut Fx, at: P3, roll: f64, k: f64, bend: f64) {
    if k <= 0.02 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let bent = |(x, y): P| (x + 0.34 * bend * (y * y - 0.4), y);
    let shaft = |ys: &[f64]| -> Vec<P> { ys.iter().map(|&y| bent((0.0, y))).collect() };
    t.taper(&shaft(&[-0.8, -1.2, -1.62]), 0.085 * k, 0.05 * k, mix(DOWN, SHAFT, 0.4));
    t.slab(&VANES.map(bent), DOWN);
    t.taper(&shaft(&[1.2, 0.6, 0.0, -0.5, -1.05]), 0.035 * k, 0.075 * k, SHAFT)
        .flat();
    fx.tool(t);
}

/// `n` little feathers thrown out from round `at`, `from` off its middle and `r` farther at most, `age` seconds ago: they
/// fly out fast, stop in the air, and rock down like little boats. (None in the frame of the blow itself: they would lie
/// over what is hit.)
fn fluff(fx: &mut Fx, at: P3, from: f64, r: f64, n: u64, age: f64, seed: u64) {
    const LIFE: f64 = 1.3;
    if age <= 0.0 || age >= LIFE {
        return;
    }
    let out = eo(seg(age, 0.0, 0.42));
    let sinks = seg(age, 0.4, LIFE);
    for i in 0..n {
        let a = (i as f64 + 0.8 * rnd(seed, i)) * TAU / n as f64;
        // (a burst up in the air goes up, and does not rain on what stands under it)
        let a = if from < 1.0 { PI + 0.5 * a } else { a };
        let sway = (age * (2.0 + rnd(seed, 80 + i)) + rnd(seed, 120 + i)) * PI;
        let p = polar((at.0, at.1), a, from + r * (0.4 + 0.6 * rnd(seed, 40 + i)) * out);
        // (they come down round the ball, not on it)
        let p = (
            p.0 + 0.3 * sin(sway) * sinks.min(0.3) / 0.3,
            p.1 + 0.5 * sinks * (1.0 + sin(a)),
        );
        let h = at.2 + 1.8 * bump(seg(age, 0.0, LIFE)) - 0.7 * sinks;
        let k = (0.32 + 0.14 * rnd(seed, 160 + i)) * eo(seg(age, 0.0, 0.07)) * (1.0 - ei(seg(age, 1.0, LIFE)));
        let bend = 0.5 * cos(sway) + 0.4;
        let bent = |(x, y): P| (x + 0.3 * bend * (y * y - 0.3), y);
        let turned = a + PI / 2.0 + 4.0 * out + 0.6 * cos(sway);
        let mut t = Tool::new(Place::facing(up(p, h.max(0.3)), turned).scaled(k, k));
        t.taper(
            &[bent((0.0, -0.5)), bent((0.0, -1.5))],
            0.08 * k,
            0.05 * k,
            mix(DOWN, SHAFT, 0.5),
        );
        t.slab(
            &[
                (0.0, 1.4),
                (0.34, 1.0),
                (0.46, 0.4),
                (0.36, -0.3),
                (0.0, -0.8),
                (-0.3, -0.3),
                (-0.36, 0.4),
                (-0.22, 1.0),
            ]
            .map(bent),
            if i % 3 == 0 { DUSK } else { DOWN },
        );
        fx.tool(t);
    }
}

/// Soft white puffs all round `at`: a blow that is all down.
fn whump(fx: &mut Fx, at: P, age: f64, r: f64, seed: u64) {
    let u = seg(age, 0.0, 0.5);
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for i in 0..8 {
        let a = (i as f64 + 0.5 * rnd(seed, 200 + i)) * TAU / 8.0;
        fx.puff(up(polar(at, a, r * (0.5 + 0.5 * eo(u))), LOW), 0.62, DOWN, u, seed + i);
    }
}

// ---- Wingbeat: a pillow with wings

/// When the pillow is over its enemy, and when it stops beating its wings, in beats.
const OVER: f64 = -0.95;
const FOLDS: f64 = -0.3;
/// When it wakes again.
const WAKES: f64 = 2.45;
/// How far above a ball's middle a pillow lies on it.
const RESTS: f64 = 1.45;
/// How fast it beats its wings, radians a second.
const BEATS: f64 = 34.0;

fn wingbeat(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let gone = s.b - shot.age / s.beat - 3.0;
    if s.b < gone + 0.5 {
        asleep(fx, s, gone);
    }
    let (touch, end) = shot.at(1.0);
    let on_ball = matches!(shot.on, On::Ball | On::Dome);
    let c = if on_ball { off(touch, end, 1.0, 0.0) } else { touch };
    if s.b >= gone && s.age < 0.0 {
        flutters(fx, s, shot, c, gone);
    } else if s.age >= 0.0 {
        lies(fx, s, c);
    }
}

/// The fighter asleep on its pillow, till at the beat `gone` the pillow flies off from under it.
fn asleep(fx: &mut Fx, s: &Strike, gone: f64) {
    let laid = pop(s.on(-4.0, -3.75));
    let bedded = laid * (1.0 - s.on(gone, gone + 0.2));
    let jolt = ring(s.since(gone + 0.12), 4.0, 0.4);
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -0.3 * bedded + 0.14 * jolt),
            roll: 24.0 * s.dir() * bedded + 9.0 * jolt,
            squash: -0.1 * bedded + 0.05 * sin(s.b * PI),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    if s.b < gone {
        let grown = pop(s.on(-3.6, -3.35));
        let mut t = Tool::new(Place::facing(up(bed(s), LOW - 0.1), 0.0).scaled(laid, laid));
        for side in [-1.0, 1.0] {
            little_wing(&mut t, (1.2 * side, 0.1), side, 0.8 * sin(s.b * TAU * 2.0), grown, laid);
        }
        pillow(&mut t, laid, 0.3, -0.5);
        fx.tool(t);
    }
}

/// Where the pillow lies that the fighter sleeps on.
fn bed(s: &Strike) -> P {
    (s.me.0, s.me.1 + 0.72)
}

/// The pillow on its way to the ball at `c` since the beat `gone`, like a fat bumblebee: one time it is too heavy, sinks
/// and bounces off the page halfway, another time it is so proud that it flies a loop. It hovers, folds its wings, drops.
fn flutters(fx: &mut Fx, s: &Strike, shot: &Shot, c: P, gone: f64) {
    let dir = s.dir();
    let u = seg(s.b, gone, OVER);
    let proud = rnd(s.seed, 9) < 0.5;
    let (sinks, turn) = if proud {
        (0.0, TAU * eio(seg(u, 0.26, 0.7)))
    } else {
        (bump(seg(u, 0.34, 0.62)), 0.0)
    };
    let bounced = if proud { -1.0 } else { s.since(lerp(gone, OVER, 0.48)) };
    let beat = sin(s.t * BEATS);
    let folded = eo(s.on(FOLDS, FOLDS + 0.14));
    let drop = ei(s.on(FOLDS + 0.12, 0.0));
    let flies = |u: f64| {
        let p = shot.at(0.94 * eio(u)).0;
        let p = along(bed(s), p, seg(u, 0.0, 0.16));
        along(p, (c.0, c.1 - 2.8), eio(seg(u, 0.72, 1.0)))
    };
    let p = flies(u);
    let hover = 0.16 * sin(s.t * BEATS - 0.8) * (1.0 - folded) - 0.35 * bump(s.on(FOLDS, FOLDS + 0.2));
    let p = (
        p.0 + 1.4 * dir * sin(turn),
        p.1 - 1.4 * (1.0 - cos(turn)) + 0.7 * sinks + hover,
    );
    let p = along(p, (c.0, c.1 - RESTS), drop);
    // (out from under its sleeper first)
    let high = MID + 1.0 + 1.9 * bump(u).max(seg(u, 0.5, 1.0)) - 2.0 * sinks - 1.6 * drop;
    let h = if u < 0.07 { LOW - 0.1 } else { high.max(0.6) };
    let lean = (0.16 * dir * bump(u) + 0.08 * beat) * (1.0 - folded) - dir * turn;
    let mut t = Tool::new(Place::facing(up(p, h), lean));
    for side in [-1.0, 1.0] {
        let wing = lerp(beat * 0.9, 1.35, folded);
        little_wing(&mut t, (1.2 * side, 0.3), side, wing, 1.25 * (1.0 - 0.5 * folded), 1.0);
    }
    let flat = 0.3 * ring(bounced, 3.0, 0.5) - 0.16 * folded * (1.0 - drop);
    pillow(&mut t, 1.0, flat, 0.24 * (1.0 - drop) - 0.4 * drop);
    fx.tool(t);
    fx.dust((p.0, p.1 + 0.9), 1.3, seg(bounced, 0.0, 0.4), s.seed + 1);
    // it loses a feather here and there
    for i in 0..3 {
        let b = lerp(gone, OVER, 0.24 + 0.24 * f64::from(i));
        let age = s.since(b);
        if (0.0..0.9).contains(&age) {
            let q = flies(seg(b, gone, OVER));
            let q = (q.0 + 0.4 * sin(age * 7.0), q.1 + 1.1 * age);
            feather(
                fx,
                up(q, 1.0 + 1.4 * (0.9 - age)),
                0.9 * sin(age * 7.0),
                0.4 * (1.0 - ei(seg(age, 0.7, 0.9))),
                0.6,
            );
        }
    }
    if drop > 0.0 {
        fx.streaks(up((p.0, p.1 - 1.2), MID), PI / 2.0, 2.2, 2.0, WHITE, 0.9);
    }
    // whoever stands under it makes itself small
    for foe in s.foes.iter().filter(|f| dist(f.at, c) < 0.7) {
        fx.pose(
            foe.ball,
            Pose {
                off: (0.0, 0.1 * folded),
                squash: -0.14 * folded,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// WHUMP: the pillow on the ball at `c`, or on the page where there is none. It plumps itself up and sleeps on; then one
/// wing wakes, then the other, and it flutters home.
fn lies(fx: &mut Fx, s: &Strike, c: P) {
    let dir = s.dir();
    let under = s.blows.first().filter(|b| b.landed() && !b.popped && !b.shielded);
    let wake = s.on(WAKES, WAKES + 0.5);
    let home = eio(s.on(WAKES + 0.5, 4.1));
    let beat = sin(s.t * BEATS);
    let rest = (c.0, if under.is_some() { c.1 - RESTS } else { c.1 + 0.2 });
    let p = if home > 0.0 {
        let q = along((rest.0, rest.1 - 0.5), s.me, home);
        (q.0, q.1 - 2.2 * bump(home) + 0.16 * beat)
    } else {
        (rest.0, rest.1 - 0.5 * eo(wake))
    };
    let k = 1.0 - ei(seg(home, 0.86, 1.0));
    if k > 0.03 {
        let lean = 0.05 * sin(s.b * PI) - 0.12 * dir * bump(home);
        let mut t = Tool::new(Place::facing(up(p, MID + 0.6 + 1.6 * bump(home)), lean).scaled(k, k));
        for (side, at) in [(1.0, 0.0), (-1.0, 0.25)] {
            let awake = pop(s.on(WAKES + at, WAKES + at + 0.2));
            little_wing(
                &mut t,
                (1.2 * side, 0.2),
                side,
                lerp(-1.3, beat * 0.9, awake),
                0.62 + 0.6 * awake,
                k,
            );
        }
        let plumps = ring(s.since(0.75), 3.0, 0.35) + ring(s.since(1.0), 3.0, 0.4);
        let flat = 0.9 * fade(s.age, 0.3) - 0.35 * ring(s.age - 0.1, 3.4, 0.6) - 0.2 * plumps;
        let breath = (0.14 - 0.1 * sin(s.b * PI)) * (1.0 - wake);
        let droops = if under.is_some() {
            0.5 * (1.0 - wake) * (1.0 - fade(s.age, 0.25))
        } else {
            0.0
        };
        pillow(&mut t, k, flat + breath, droops);
        fx.tool(t);
    }
    fluff(fx, up(c, MID), 1.25, 3.0, 13, s.age, s.seed + 3);
    whump(fx, c, s.age, 2.5, s.seed + 20);
    if let Some(b) = under {
        // under it one gets sleepy
        let doze = seg(s.b, 0.7, 1.4) * (1.0 - s.on(WAKES + 0.3, WAKES + 0.45));
        let press = fade(s.age, 0.34);
        fx.pose(
            b.ball,
            Pose {
                off: (0.0, 0.26 * press),
                squash: -0.34 * press + 0.04 * doze * sin(s.b * PI),
                way: PI / 2.0,
                roll: 16.0 * doze * dir + 10.0 * ring(s.since(WAKES + 0.4), 4.0, 0.5),
                ..Pose::REST
            },
        );
    }
}

/// What the pillow leaves: a few feathers lying about.
fn dent(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let a = seg(s.b, 1.8, 2.4);
    if a <= 0.0 || !fx.seen(b.at, 4.0) {
        return;
    }
    let mut pen = fx.paper();
    for i in 0..4 {
        let q = polar(
            b.at,
            (i as f64 + 0.8 * rnd(s.seed, i)) * TAU / 4.0,
            1.8 + 1.2 * rnd(s.seed, 40 + i),
        );
        lying(&mut pen, q, TAU * rnd(s.seed, 80 + i), 0.44, a);
    }
}

/// A feather lying on the paper, its tip to `way`, `k` its size.
fn lying(pen: &mut Pen<'_>, at: P, way: f64, k: f64, a: f64) {
    let bent = |y: f64| 0.3 * (y * y - 0.4);
    let vanes = |grown: f64| -> Vec<P> {
        VANES
            .iter()
            .map(|&(x, y)| {
                off(
                    at,
                    way,
                    y * k + grown * y.signum(),
                    (x + bent(y)) * k + grown * x.signum(),
                )
            })
            .collect()
    };
    let shaft = |y: f64| off(at, way, y * k, bent(y) * k);
    pen.line(shaft(-0.9), shaft(-1.7), 0.13, hex(0x8a6f5a), 0.85 * a)
        .poly(&vanes(0.05), hex(0x8a6f5a), 0.85 * a)
        .poly(&vanes(0.0), DUSK, a)
        .line(shaft(1.0), shaft(0.0), 0.05, SHAFT, a)
        .line(shaft(0.0), shaft(-1.0), 0.06, SHAFT, a);
}

// ---- FLANKING CALL: a pillow fight

/// How far from the enemy's middle the two of them stand.
const FLANK: f64 = 3.45;
/// The eighths on which the two go for each other.
const MEET: [f64; 3] = [2.0, 2.5, 3.0];
/// How many times they stop on their way.
const STOPS: f64 = 6.0;

fn flanking_call(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    let second = s.shots.get(1).unwrap_or(first);
    let middle = |shot: &Shot| {
        let (touch, end) = shot.at(1.0);
        if matches!(shot.on, On::Ball | On::Dome) {
            off(touch, end, 1.0, 0.0)
        } else {
            touch
        }
    };
    let whom = [middle(first), middle(second)];
    let dir = s.dir();
    // whistled up, they part from it
    let called = pop(s.on(-4.0, -3.8));
    let start = s.since(-4.0);
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.1 * fade(start, 0.3),
            squash: 0.14 * ring(start, 4.0, 0.5),
            ..Pose::REST
        },
    );
    let k = called * (1.0 - ei(s.on(3.7, 4.15)));
    if k > 0.03 {
        for (i, c) in whom.into_iter().enumerate() {
            let side = if i == 0 { -dir } else { dir };
            let (p, stands) = tiptoes(s, i, (c.0 + side * FLANK, c.1 + 0.15), c);
            fighter(fx, s, i, side, p, k, stands);
        }
    }
    // the blows, each from its own side
    let hit = Hit {
        star: 0.0,
        dust: 1.2,
        chips: 0.5,
        ..Hit::FULL
    };
    for b in &s.blows {
        let j = b.slot / 2;
        if b.friendly || b.slot % 2 > 0 || j > 1 || dist(b.at, whom[j]) > 0.7 {
            // (a dome's answer, a note that joins in, what flew on: none of the two's)
            land(fx, s, b, &hit);
            continue;
        }
        let way = if (j == 0) == (dir > 0.0) { 0.0 } else { PI };
        let from = Blow {
            way,
            rim: polar(b.at, way + PI, 1.0),
            ..*b
        };
        land(fx, s, &from, &hit);
        fluff(fx, up(b.at, MID + 0.4), 1.3, 3.4, 9, b.age, s.seed + 30 + j as u64);
        whump(fx, from.rim, b.age, 1.9, s.seed + 50 + j as u64);
        if b.landed() && !b.popped && !b.shielded {
            let tilt = ring(b.age, 1.4, 0.9);
            fx.pose(
                b.ball,
                Pose {
                    off: (0.42 * cos(way) * tilt, 0.0),
                    roll: 24.0 * cos(way) * tilt,
                    squash: -0.2 * fade(b.age, 0.2),
                    way,
                    ..Pose::REST
                },
            );
        }
    }
    // and then each other, over its head
    if dist(whom[0], whom[1]) < 0.5 {
        let q = (whom[0].0, whom[0].1 - 2.7);
        for (i, b) in MEET.into_iter().enumerate() {
            fluff(fx, up(q, MID + 0.8), 0.6, 2.6, 4, s.since(b), s.seed + 60 + i as u64);
            whump(fx, q, s.since(b), 1.2, s.seed + 70 + i as u64);
        }
    }
}

/// Where the `i`th of the two is on its way to its place `post` beside the ball at `c`, and whether it stands there: a few
/// quick steps on tiptoe, then dead still (nobody here), and on. The near one goes straight there, the far one all round.
fn tiptoes(s: &Strike, i: usize, post: P, c: P) -> (P3, bool) {
    // (round the side of the ball where the page has more room)
    let bulge = if s.me.1 > 0.5 * s.page.1 { -1.0 } else { 1.0 };
    let turn = if i == 0 {
        (0.5 * (s.me.0 + post.0), 0.5 * (s.me.1 + post.1) - 2.6 * bulge)
    } else {
        (c.0 + 0.4 * s.dir(), c.1 + 5.4 * bulge)
    };
    let path = curve(s.me, turn, post, 20);
    let v = seg(s.b, -3.5, if i == 0 { -0.75 } else { -0.35 }) * STOPS;
    let (gone, f) = (v.floor(), v - v.floor());
    let step = seg(f, 0.1, 0.62);
    let u = ((gone + eio(step)) / STOPS).min(1.0);
    let q = (u * 20.0).min(19.999);
    let p = along(path[q as usize], path[q as usize + 1], q.fract());
    if u >= 1.0 {
        return (up(p, MID + 0.6), true);
    }
    let hop = bump((step * 2.0).fract());
    let shiver = if f > 0.7 { 0.04 * sin(s.t * 80.0) } else { 0.0 };
    (up((p.0 + shiver, p.1 - 0.34 * hop), MID + 0.6 + hop), false)
}

/// One of the two (0 strikes on the one, 1 on the two) at `at`, on the side `side` of the enemy (-1 left, 1 right), with
/// its pillow over its shoulder; when it `stands` in its place it swings it over the top, and hits.
fn fighter(fx: &mut Fx, s: &Strike, i: usize, side: f64, at: P3, k: f64, stands: bool) {
    const UP: f64 = -PI / 2.0;
    let hit = i as f64;
    let ready = eio(s.on(hit - 0.55, hit - 0.2));
    let swing = ei(s.on(hit - 0.2, hit));
    let back = eio(s.on(hit + 0.35, hit + 0.8));
    let rest = UP + side * 0.75;
    let mut an = lerp(lerp(rest, UP + side * 1.25, ready), UP - side * 1.2, swing);
    an = lerp(an, rest, back);
    // the tag: up and against each other
    let mut leap = 0.0;
    for b in MEET {
        let go = ei(s.on(b - 0.22, b)) * (1.0 - eo(s.on(b + 0.02, b + 0.22)));
        an = lerp(an, UP - side * 0.62, go);
        leap = f64::max(leap, go);
    }
    let lunge = if stands {
        0.3 * swing * (1.0 - back) + 1.3 * leap
    } else {
        0.0
    };
    let body = (at.0 - side * lunge, at.1 - 0.6 * leap);
    let press = fade(s.since(hit), 0.22) + MEET.iter().map(|&b| 0.7 * fade(s.since(b), 0.16)).sum::<f64>();
    fx.ghost(s.side, up(body, at.2), 0.96 * k, 0.95);
    let mid = polar(body, an, 0.86 + 1.1 * k);
    let mut t = Tool::new(Place::along(up(mid, at.2 + 0.5), an).scaled(0.92 * k, 0.92 * k));
    pillow(&mut t, 0.92 * k, 0.55 * press, 0.0);
    fx.tool(t);
    // it holds it by a corner
    let mut grip = Tool::new(Place::along(up(polar(body, an, 0.86), at.2 + 0.55), an));
    grip.dot((0.0, 0.0), 0.2 * k, SAGE_LO);
    fx.tool(grip);
    if swing > 0.0 && swing < 1.0 {
        let from = UP + side * 1.25;
        fx.blade(
            up(body, at.2 + 0.3),
            2.5,
            from.min(an).max(an - 1.1),
            from.max(an).min(an + 1.1),
            0.7,
            WHITE,
            0.8,
        );
    }
}

// ---- FEATHER SHOWER: how heavy is a feather?

/// How long a feather hangs over its place before it touches, in beats.
const HANGS: f64 = 0.55;
/// When the breath of air takes it, in beats after it has touched.
const BLOWN: f64 = 2.3;

fn feather_shower(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    // a pillow shaken over its head, once an eighth: a feather each time
    let over = (s.me.0, s.me.1 - 1.9);
    let there = pop(s.on(-4.0, -3.8)) * (1.0 - ei(s.on(-1.7, -1.4)));
    let shakes = [-3.5, -3.0, -2.5, -2.0];
    let shake = shakes
        .map(|b| bump(s.on(b - 0.2, b + 0.14)))
        .into_iter()
        .fold(0.0, f64::max);
    if there > 0.03 {
        let lean = 0.5 * dir * (shake - 0.3) + 0.1 * sin(s.b * PI * 5.0);
        let mut t = Tool::new(Place::facing(up((over.0, over.1 - 0.7 * shake), MID + 0.9), lean).scaled(there, there));
        pillow(&mut t, there, 0.1 - 0.3 * shake, 0.5 * (1.0 - shake));
        fx.tool(t);
        for (i, b) in shakes.into_iter().enumerate() {
            fluff(fx, up(over, MID + 0.6), 1.3, 1.5, 3, s.since(b), s.seed + 90 + i as u64);
        }
    }
    fx.pose(
        s.who,
        Pose {
            off: (0.0, 0.1 * shake),
            squash: -0.08 * shake,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    for (i, shot) in s.shots.iter().enumerate() {
        if shot.age < 0.0 {
            drifts(fx, s, shot, i, over);
        } else {
            settles(fx, s, shot, i);
        }
    }
    for i in 0..LIGHT {
        weightless(fx, s, i, over);
    }
}

/// How many feathers of the shower are as light as they look.
const LIGHT: usize = 5;

/// The `i`th of those: it rocks down to an empty place over there, slower than all the others, lies there, and nothing
/// happens at all.
fn weightless(fx: &mut Fx, s: &Strike, i: usize, over: P) {
    let seed = s.seed + 300 + 11 * i as u64;
    let (w, h) = s.page;
    let free = |p: P| s.foes.iter().chain(s.mates.iter()).all(|f| dist(f.at, p) > 2.6);
    // (the places are spread down the half of the page, each in its own fifth)
    let place = |t: u64| {
        let (x, y) = (rnd(seed, 2 * t), rnd(seed, 2 * t + 1));
        (
            w * (0.5 + s.dir() * lerp(0.06, 0.43, x)),
            lerp(3.0, h - 1.6, (i as f64 + y) / LIGHT as f64),
        )
    };
    let Some(c) = (0..8).map(place).find(|&p| free(p)) else {
        return;
    };
    let born = -3.5 + 0.5 * (i % 4) as f64;
    let lands = 1.6 + 0.32 * i as f64;
    let u = s.on(born, lands);
    if u <= 0.0 {
        return;
    }
    let side = if rnd(seed, 40) > 0.5 { 1.0 } else { -1.0 };
    let line = curve(over, (0.5 * (over.0 + c.0), over.1.min(c.1) - 5.0), c, 16);
    let q = (eo(u) * 16.0).min(15.999);
    let p = along(line[q as usize], line[q as usize + 1], q.fract());
    let rock = side * sin(s.b * PI * 1.1 + 1.7 * i as f64) * (1.0 - u * u);
    feather(
        fx,
        up(
            (p.0 + 0.9 * rock, p.1 + 0.3 * rock.abs()),
            lerp(MID + 2.4, LOW - 0.3, ei(u)),
        ),
        side * PI / 2.0 + 0.7 * rock + 0.3 * rnd2(seed, 41),
        0.56 * pop(seg(u, 0.0, 0.12)) * (1.0 - ei(s.on(3.5, 3.95))),
        0.9 * side,
    );
}

/// Where the feather of `shot` settles: on top of a ball, or on the page (never beside it: the wood does not crack).
fn seat(s: &Strike, shot: &Shot) -> (P, bool) {
    const EDGE: f64 = 1.6;
    let (touch, end) = shot.at(1.0);
    let hits = matches!(shot.on, On::Ball | On::Dome);
    let page = (
        touch.0.clamp(EDGE, s.page.0 - EDGE),
        touch.1.clamp(EDGE, s.page.1 - EDGE),
    );
    (if hits { off(touch, end, 1.0, 0.0) } else { page }, hits)
}

/// Which way the `i`th feather lies, and leaves: to the right (1) or to the left (-1).
fn lies_to(s: &Strike, i: usize) -> f64 {
    if rnd(s.seed + 17 * i as u64, 1) > 0.5 {
        1.0
    } else {
        -1.0
    }
}

/// The `i`th feather on its way: up out of the pillow at `over`, across in a wide soft bow, rocking like a boat, and down.
fn drifts(fx: &mut Fx, s: &Strike, shot: &Shot, i: usize, over: P) {
    let n = s.shots.len().max(1) as f64;
    let i_ = i as f64;
    let lands = s.b - shot.age / s.beat;
    let born = -3.5 + 1.5 * (i_ / (n - 1.0).max(1.0) * 3.0).round() / 3.0;
    let rise = eo(s.on(born, born + 0.8));
    let (c, hits) = seat(s, shot);
    if rise <= 0.0 || (!hits && !fx.seen(c, 3.0) && s.b > lands - 0.4) {
        return;
    }
    let side = lies_to(s, i);
    let wait = polar(over, -PI / 2.0 + 0.55 * (i_ - 0.5 * (n - 1.0)), 2.7);
    let v = eio(seg(s.b, lands - 1.9, lands - HANGS));
    let top = (c.0, c.1 - if hits { 1.0 } else { 0.0 });
    let hang = (top.0, top.1 - 1.7);
    let line = curve(wait, (0.5 * (wait.0 + hang.0), wait.1.min(hang.1) - 0.8), hang, 16);
    let q = (v * 16.0).min(15.999);
    let p = along(over, along(line[q as usize], line[q as usize + 1], q.fract()), rise);
    let settle = s.on(lands - HANGS, lands);
    let rock = side * sin(s.b * PI * 1.6 + i_);
    let p = (
        p.0 + 0.55 * rock * (1.0 - settle * settle),
        p.1 + 0.2 * rock.abs() + 1.7 * settle,
    );
    let h = MID + 1.2 + 2.6 * bump(0.5 * rise + 0.5 * v) * (1.0 - settle);
    let roll = side * PI / 2.0 + 0.62 * rock * (1.0 - 0.8 * settle);
    feather(fx, up(p, h), roll, lerp(0.5, 0.96, rise), 0.9 * side);
}

/// The `i`th feather has touched. It weighs a ton: the page cracks, whoever stands near is thrown up, and what is under it
/// is flat, trembles, and tries to lift it: once, twice. Then a breath of air takes it.
fn settles(fx: &mut Fx, s: &Strike, shot: &Shot, i: usize) {
    let (c, hits) = seat(s, shot);
    if !hits && !fx.seen(c, 3.0) {
        return;
    }
    let seed = s.seed + 17 * i as u64;
    let (age, lands) = (shot.age, s.b - shot.age / s.beat);
    let blow = s
        .blows
        .iter()
        .find(|b| (b.age - age).abs() < 1e-3 && dist(b.at, c) < 0.7);
    let col = blow.map_or(s.col, |b| colour(s, b, None));
    fx.cracks(
        c,
        3.3,
        9,
        eo(seg(age, 0.0, 0.14)),
        1.0 - 0.5 * s.on(lands + 1.5, lands + 3.0),
        seed,
    );
    fx.ripple(
        c,
        7.0 * eo(seg(age, 0.0, 0.5)),
        1.5,
        2.0,
        0.28 * (1.0 - seg(age, 0.0, 0.5)),
    );
    fx.shock(c, 4.2, seg(age, 0.0, 0.42), col);
    fx.dust(c, 2.6, seg(age, 0.0, 0.6), seed + 3);
    fx.chips(up(c, 0.5), None, age, 0.9, 10, 9.0, hex(0xe9d6b2), seed + 4);
    for other in s.foes.iter().chain(s.mates.iter()) {
        let d = dist(other.at, c);
        if d > 1.0 && d < 9.0 {
            let jump = bump(seg(age, 0.02 * d, 0.02 * d + 0.24)) * (1.0 - d / 10.0);
            fx.pose(
                other.ball,
                Pose {
                    off: (0.0, -0.4 * jump),
                    lift: 0.5 * jump,
                    ..Pose::REST
                },
            );
        }
    }
    let mut lies = if hits { c } else { (c.0, c.1 - 0.12) };
    if let Some(b) = blow.filter(|b| b.landed() && !b.popped && !b.shielded) {
        let press = 1.0 - pop(s.on(lands + BLOWN + 0.1, lands + BLOWN + 0.3));
        let tries = [1.0, 1.75]
            .map(|t| bump(s.on(lands + t, lands + t + 0.45)))
            .into_iter()
            .sum::<f64>();
        let boing = ring(s.since(lands + BLOWN + 0.2), 3.4, 0.7);
        fx.pose(
            b.ball,
            Pose {
                off: (
                    0.04 * tries * sin(s.t * 70.0),
                    0.5 * press - 0.12 * tries - 0.3 * boing.max(0.0),
                ),
                squash: -0.62 * press + 0.18 * tries + 0.26 * boing,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        lies = (c.0, c.1 - 1.12 + 0.95 * press - 0.24 * tries);
    }
    // as if nothing had happened
    let side = lies_to(s, i);
    let lifts = s.on(lands + BLOWN, lands + BLOWN + 1.3);
    let away = eio(lifts);
    let p = (
        lies.0 + side * 3.2 * away + 0.4 * sin(TAU * 1.2 * lifts) * away,
        lies.1 - 2.4 * bump(0.6 * away) - 0.3 * away,
    );
    let roll = side * PI / 2.0 + 0.05 * sin(s.b * PI + rnd2(seed, 5)) + side * 3.0 * away;
    feather(
        fx,
        up(p, MID + 0.7 + 2.4 * away),
        roll,
        0.96 * (1.0 - ei(seg(lifts, 0.7, 1.0))),
        0.9 * side,
    );
}

/// What so heavy a feather leaves: the cracks.
fn sunk(fx: &mut Fx, s: &Strike) {
    for (i, shot) in s.shots.iter().enumerate() {
        let (c, hits) = seat(s, shot);
        if hits && s.b - shot.age / s.beat + 3.0 < s.b && fx.seen(c, 4.0) {
            fx.cracks(c, 2.6, 7, 1.0, 0.5, s.seed + 17 * i as u64);
        }
    }
}

// ---- TAKE WING: the owl and her egg

/// When she drops out of the dark over the lamp and when its light begins to reach her, when she takes off again, when the
/// light has lost her and when she is gone, in beats.
const DROPS: f64 = -1.0;
const LIT: f64 = -0.62;
const LEAVES: f64 = 3.2;
const LOST: f64 = 4.1;
const GONE: f64 = 4.4;
/// How high over the ball she comes from and goes to: out of the picture.
const HIGH: f64 = 18.0;
/// What she looks like up there: as dark as the room. Only her eyes glow.
const GLOOM: Col = hex(0x2c1f33);

fn take_wing(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, end) = shot.at(1.0);
    let on_ball = matches!(shot.on, On::Ball | On::Dome);
    let c = if on_ball { off(touch, end, 1.0, 0.0) } else { touch };
    fx.dim(0.24 * s.on(-4.0, -3.2) * (1.0 - s.on(-0.1, 1.0)));
    if s.b < 0.0 {
        circles(fx, s, c);
    }
    let falls = s.on(DROPS, 0.0);
    if falls <= 0.0 || s.b > GONE {
        return;
    }
    let rises = s.on(LEAVES, GONE);
    let fluffed = 0.05 * bump(s.on(0.9, 1.3)) + 0.02 * sin(s.b * PI);
    let far = if s.b < 0.0 { 1.0 - falls } else { rises };
    let at = (c.0, c.1 - HIGH * far * far * (0.6 + 0.4 * far));
    let sits = falls >= 1.0 && rises <= 0.0;
    let o = Owl {
        k: (1.0 + 1.4 * far * far) * (1.0 + fluffed),
        open: 1.0 - 0.94 * eio(s.on(0.55, 1.0)) * (1.0 - eo(s.on(LEAVES - 0.35, LEAVES - 0.05))),
        beat: if s.b > LEAVES - 0.1 {
            sin((s.b - LEAVES) * TAU * 1.6)
        } else {
            0.25 * ring(s.age, 3.0, 0.6)
        },
        // she looks about, right round, and then at what she sits on
        look: TAU * eio(s.on(1.45, 2.35)) + 0.5 * bump(s.on(0.95, 1.35)),
        puzzled: 0.42 * s.dir() * eio(s.on(2.6, 2.75)) * (1.0 - s.on(LEAVES - 0.3, LEAVES - 0.1)),
        blink: [1.2, 2.5, 3.0]
            .map(|b| bump(s.on(b, b + 0.16)))
            .into_iter()
            .fold(0.0, f64::max),
        lean: 0.09 * sin(s.b * TAU * 2.0) * s.on(1.0, 1.1) * (1.0 - s.on(1.4, 1.5)),
        dusk: 1.0 - eio(s.on(LIT, -0.05)) * (1.0 - eio(s.on(LEAVES + 0.2, LOST))),
    };
    owl(fx, up(at, if sits { LOW - 0.1 } else { MID + 2.0 }), &o);
    if sits && on_ball {
        claws(
            fx,
            up((c.0, c.1 + 0.26 * fade(s.age, 0.4)), MID + 0.5),
            eo(s.on(-0.05, 0.05)) * (1.0 - s.on(LEAVES - 0.1, LEAVES)),
        );
    }
    fluff(fx, up(c, MID), 1.4, 5.6, 16, s.age, s.seed + 5);
    fluff(fx, up((c.0, c.1 - 2.5), MID), 1.0, 5.0, 10, s.since(LEAVES), s.seed + 6);
    whump(fx, c, s.age, 3.6, s.seed + 7);
    if let Some(b) = s.blows.first().filter(|b| b.landed() && !b.popped && !b.shielded) {
        // her egg: pressed, then shuffled into place
        let press = fade(s.age, 0.4);
        let turned = [1.0, 1.5, 2.0]
            .map(|t| ring(s.since(t), 1.6, 0.45))
            .into_iter()
            .sum::<f64>();
        let warm = s.on(0.6, 1.0) * (1.0 - s.on(LEAVES, LEAVES + 0.1));
        fx.pose(
            b.ball,
            Pose {
                off: (0.2 * turned, 0.24 * press),
                roll: 34.0 * turned,
                squash: -0.32 * press + 0.05 * warm,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// Before she comes: her shadow, in from behind, one round over the page, then over the ball at `c`, smaller and sharper;
/// whoever it passes over ducks. And one feather, down out of nowhere.
fn circles(fx: &mut Fx, s: &Strike, c: P) {
    let dir = s.dir();
    let u = eio(s.on(-4.0, -1.1));
    let line = curve(
        (s.me.0 - 9.0 * dir, s.me.1 + 4.0),
        (0.55 * s.page.0, 0.24 * s.page.1),
        c,
        24,
    );
    let q = (u * 24.0).min(23.999);
    let p = along(line[q as usize], line[q as usize + 1], q.fract());
    let near = s.on(-1.1, 0.0);
    let k = lerp(1.35, 0.95, near) * s.on(-4.0, -3.6).max(0.05);
    shadow(
        fx,
        p,
        k,
        0.25 * dir * (1.0 - u) + 0.012 * sin(s.b * PI),
        0.24 + 0.2 * near,
    );
    for other in s.foes.iter().chain(s.mates.iter()) {
        let d = 1.0 - (dist(other.at, p) / 4.0).min(1.0);
        fx.pose(
            other.ball,
            Pose {
                size: 1.0 - 0.1 * d,
                squash: -0.08 * d,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    let f = s.on(-2.6, -0.3);
    if f > 0.0 && f < 1.0 {
        let sways = TAU * 1.3 * f;
        let q = (c.0 - 1.8 * dir + 0.9 * sin(sways), c.1 - 4.4 + 4.6 * f);
        feather(
            fx,
            up(q, MID + 3.0 * (1.0 - f)),
            1.2 * sin(sways + 0.8),
            0.8 * (1.0 - ei(seg(f, 0.88, 1.0))),
            0.8,
        );
    }
}

/// The shadow of her wings on the page.
fn shadow(fx: &mut Fx, at: P, k: f64, roll: f64, a: f64) {
    let half = [
        (0.0, -1.5),
        (0.8, -1.35),
        (1.4, -0.7),
        (3.0, -1.25),
        (4.7, -1.0),
        (5.6, -0.2),
        (5.2, 0.45),
        (4.4, 0.35),
        (3.9, 0.75),
        (3.1, 0.55),
        (2.5, 0.95),
        (1.5, 0.75),
        (1.0, 1.6),
        (0.9, 2.3),
        (0.0, 2.5),
    ];
    let mut pts: Vec<P> = half.to_vec();
    pts.extend(half.iter().rev().map(|p| (-p.0, p.1)));
    let mut pen = fx.stain();
    for (g, b) in [(1.08, 0.4), (1.0, 0.6)] {
        let ring: Vec<P> = pts.iter().map(|p| off(at, roll, p.0 * k * g, p.1 * k * g)).collect();
        pen.poly(&ring, hex(0x4e4a66), a * b);
    }
}

/// How the owl holds herself: her size `k`, how far her wings are `open` and where they are in their `beat`, which way she
/// `look`s (an angle: 0 at us, half a turn away), how `puzzled` she tilts her head, how far her eyes are shut by a `blink`,
/// how far she `lean`s, and how much of her but her eyes is still in the `dusk` over the lamp.
struct Owl {
    k: f64,
    open: f64,
    beat: f64,
    look: f64,
    puzzled: f64,
    blink: f64,
    lean: f64,
    dusk: f64,
}

/// The owl, sitting behind the ball whose middle is `at`.
fn owl(fx: &mut Fx, at: P3, o: &Owl) {
    let k = o.k;
    let mut t = Tool::new(Place::facing(at, o.lean).scaled(k, k));
    // her tail
    for i in -2..=2 {
        let a = -PI / 2.0 + 0.26 * f64::from(i);
        t.taper(
            &[polar((0.0, 0.0), a, 0.6), polar((0.0, 0.0), a, 2.15)],
            0.3 * k,
            0.36 * k,
            if i % 2 == 0 { DOWN } else { mix(DOWN, BARS, 0.3) },
        );
        t.dot(polar((0.0, 0.0), a, 1.95), 0.16 * k, BARS).flat();
    }
    // her wings, a fan of quills each
    for side in [-1.0, 1.0] {
        let root = (side * 1.25, 1.75);
        for i in (0..7).rev() {
            let u = f64::from(i) / 6.0;
            let spread = lerp(-0.62, 0.62, u) + 0.34 * o.beat;
            let shut = lerp(-1.75, -1.36, u);
            let an = lerp(shut, spread, o.open);
            let long = lerp(
                lerp(2.0, 2.5, u),
                lerp(2.7, 4.5, 1.0 - (u - 0.72) * (u - 0.72) * 1.9),
                o.open,
            );
            let tip = |d: f64| (root.0 + side * cos(an) * d, root.1 + sin(an) * d);
            t.taper(
                &[root, tip(long)],
                0.32 * k,
                0.4 * k,
                if i % 2 == 0 { DOWN } else { mix(DOWN, BARS, 0.22) },
            );
            for d in [0.62, 0.82] {
                t.taper(&[tip(d * long - 0.1), tip(d * long + 0.12)], 0.26 * k, 0.26 * k, BARS)
                    .flat();
            }
        }
        t.dot(root, 0.8 * k, DOWN);
    }
    // her body, freckled
    t.oval((0.0, 0.75), 1.72, 2.0, DOWN);
    for (x, y) in [
        (-0.9, 1.7),
        (-0.3, 1.86),
        (0.3, 1.86),
        (0.9, 1.7),
        (-1.25, 1.1),
        (1.25, 1.1),
        (-0.62, 1.36),
        (0.0, 1.42),
        (0.62, 1.36),
        (-1.4, 0.4),
        (1.4, 0.4),
    ] {
        t.taper(
            &[(x - 0.12, y + 0.07), (x, y - 0.07), (x + 0.12, y + 0.07)],
            0.075 * k,
            0.075 * k,
            BARS,
        )
        .flat();
    }
    // her head, and her face going round on it
    let (hc, tilt) = ((0.0, 2.86), o.puzzled);
    let on = |x: f64, y: f64| {
        (
            hc.0 + x * cos(tilt) - y * sin(tilt),
            hc.1 + x * sin(tilt) + y * cos(tilt),
        )
    };
    t.oval(hc, 1.44, 1.2, DOWN);
    t.tint(GLOOM, o.dusk);
    let dusky = |c: Col| mix(c, GLOOM, o.dusk);
    let ring_ = |r: f64, at: P, squeeze: f64| -> Vec<P> {
        (0..14)
            .map(|i| {
                let a = f64::from(i) * TAU / 14.0;
                on(at.0 + r * squeeze * cos(a), at.1 + r * sin(a))
            })
            .collect()
    };
    for side in [-1.0, 1.0] {
        // an eye sits a little to one side of where she looks
        let a = o.look + side * 0.46;
        let (x, near) = (1.34 * sin(a), cos(a));
        if near > 0.12 {
            let q = 0.35 + 0.65 * near;
            t.slab(&ring_(0.62, (x, 0.02), q), dusky(mix(DOWN, BARS, 0.4))).flat();
            t.slab(&ring_(0.42, (x, 0.04), q), INK).flat();
            t.slab(&ring_(0.35, (x, 0.04), q), GOLD).flat();
            t.slab(&ring_(0.2, (x, 0.04 - 0.1 * (o.puzzled.abs() * 2.0).min(1.0)), q), INK)
                .flat();
            t.slab(&ring_(0.07, (x - 0.1 * q, 0.16), q), WHITE).flat();
            if o.blink > 0.05 {
                let lid = |y: f64| on(x, y);
                let w = 0.44 * q;
                let low = 0.48 - 0.9 * o.blink;
                t.slab(
                    &[
                        on(x - w, 0.5),
                        on(x + w, 0.5),
                        on(x + w, low),
                        lid(low - 0.05),
                        on(x - w, low),
                    ],
                    dusky(mix(DOWN, BARS, 0.25)),
                )
                .flat();
            }
        }
    }
    let (x, near) = (1.4 * sin(o.look), cos(o.look));
    if near > 0.05 {
        let w = 0.2 * (0.4 + 0.6 * near);
        t.slab(&[on(x - w, -0.04), on(x + w, -0.04), on(x, -0.56)], dusky(HORN));
    } else {
        // the back of her head
        for (x, y) in [
            (-0.7, 0.4),
            (0.0, 0.56),
            (0.7, 0.4),
            (-0.36, 0.02),
            (0.36, 0.02),
            (0.0, -0.46),
        ] {
            t.taper(
                &[on(x - 0.13, y + 0.07), on(x, y - 0.07), on(x + 0.13, y + 0.07)],
                0.08 * k,
                0.08 * k,
                dusky(BARS),
            )
            .flat();
        }
    }
    fx.tool(t);
}

/// Her claws round the ball at `at` from below, three to a foot, closed by `k`: they hold it by its rim.
fn claws(fx: &mut Fx, at: P3, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    for side in [-1.0, 1.0] {
        for a in [0.36, 0.74, 1.14] {
            let toe = |r: f64| (side * r * sin(a), -r * cos(a));
            let tip = lerp(1.35, 0.78, k);
            t.taper(&[toe(1.42), toe(lerp(1.42, tip, 0.62))], 0.2, 0.16, HORN);
            t.taper(&[toe(lerp(1.42, tip, 0.62)), toe(tip)], 0.13, 0.04, hex(0x4a3a35));
        }
    }
    fx.tool(t);
}

/// What she leaves, as an owl leaves it in snow: her wings, every quill, in the paper.
fn imprint(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, end) = shot.at(1.0);
    let c = off(touch, end, 1.0, 0.0);
    let a = seg(s.age, 0.0, 0.2);
    if a <= 0.0 || !fx.seen(c, 6.0) {
        return;
    }
    let mut pen = fx.stain();
    for side in [-1.0, 1.0] {
        let root = (c.0 + side * 1.4, c.1 - 1.7);
        for i in 0..7 {
            let u = f64::from(i) / 6.0;
            let an = -lerp(-0.62, 0.62, u);
            let long = lerp(2.7, 4.5, 1.0 - (u - 0.72) * (u - 0.72) * 1.9);
            let tip = |d: f64| (root.0 + side * cos(an) * d, root.1 + sin(an) * d);
            pen.line(tip(0.45 * long), tip(long), 0.4, PRINT, 0.34 * a).line(
                tip(0.45 * long),
                tip(0.98 * long),
                0.09,
                mix(PRINT, INK, 0.3),
                0.55 * a,
            );
        }
    }
}
