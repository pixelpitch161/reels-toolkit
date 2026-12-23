//! VIOLIN's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Bow blade (curve, plain hit): the bow arc.
//! - LV2, PIZZICATO (fan): five plucked notes in a fan.
//! - LV3, TREMOLO (3 shots): three quick bow strokes.
//! - LOW, SCREECH (wave): a screech across the enemy side.
//!
//! In Boxing the ring is its violin: it bows the ropes, lets them fire it, saws at them and makes all four scream. Here
//! the page is: the staff's lines are its strings, and one bow does everything. What is drawn: it salutes with the bow and
//! throws it like a sabre, and a moment after the clean cut the ball's rind falls open along it and snaps shut; the bow hooks the
//! staff's five lines and draws them back like rubber bands (Boxing's slingshot), and their notes burst on whom they meet,
//! full of ink; it saws to and fro on the enemy until it smokes, sparks and burns, and toasts a marshmallow in the fire;
//! and all its own balls put on ear defenders before a bow as long as the page is high is scraped over the staves: their
//! lines go wild and all glass cracks.

use bf_barfight::page::PAGE_H;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin, smooth,
    turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, SILVER, SMOKE, Shot, Show, Strike, Tool, WHITE, blob,
    hex, jolt, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(bow_blade).hit(CUT),
    lv2: Act::new(pizzicato).marks(blots).hit(Hit::SOFT),
    lv3: Act::new(tremolo).marks(burnt).hit(RUB),
    low: Act::new(screech).marks(jangled).hit(CRAZE),
    wears: None,
};

/// A clean cut: the slash is its light, and nothing is smashed.
const CUT: Hit = Hit {
    star: 0.0,
    chips: 0.4,
    dust: 0.0,
    ..Hit::FULL
};

/// A stroke that rubs: sparks and smoke, and no dust.
const RUB: Hit = Hit {
    chips: 0.3,
    dust: 0.0,
    ..Hit::FULL
};

/// Glass that cracks from a noise.
const CRAZE: Hit = Hit {
    star: 0.0,
    dust: 0.0,
    ..Hit::FULL
};

const WOOD: Col = hex(0xc25a2c);
const HAIR: Col = hex(0xfbf3df);
const EBONY: Col = hex(0x3a3244);
const PEARL: Col = hex(0xd8f0ff);
const VIOLET: Col = hex(0xb062ff);
const LILAC: Col = hex(0xe2c4ff);
/// The paper, for what covers up its print.
const PAPER: Col = hex(0xf4ecda);
/// Printer's ink, wet.
const WET: Col = hex(0x2c2340);
/// Fire, from its edge to its heart.
const FIRE: [Col; 3] = [hex(0xf0601c), hex(0xffbe2e), hex(0xfff6cc)];

// ---- the bow

/// How it is held: how long it is, how many times as thick as a real one, which side its hair is on (1: the right of the
/// way its tip points, -1: the left), how far its stick is bent away from the hair, and what its grip is wound with. (The
/// VIOLA eats with two of them.)
#[derive(Clone, Copy)]
pub(super) struct Bow {
    pub(super) long: f64,
    pub(super) k: f64,
    pub(super) hair: f64,
    pub(super) bend: f64,
    pub(super) grip: Col,
}

/// The bow it fights with.
const BOW: Bow = Bow {
    long: 4.8,
    k: 1.0,
    hair: 1.0,
    bend: 0.0,
    grip: VIOLET,
};

/// The bow with its middle at `at`, its tip pointing at `way`: a polished stick, a broad ribbon of white hair, the black
/// frog with its pearl eye, the pale head.
pub(super) fn bow(fx: &mut Fx, at: P3, way: f64, b: Bow) {
    let (k, from, to) = (b.k, -0.5 * b.long, 0.5 * b.long);
    let mut t = Tool::new(Place::facing(at, way).scaled(1.0, b.hair));
    let arch = |x: f64, y: f64| (x, y + b.bend * (1.0 - (2.0 * x / b.long) * (2.0 * x / b.long)));
    t.taper(
        &[(from + 0.4 * k, -0.33 * k), (to - 0.1 * k, -0.33 * k)],
        0.14 * k,
        0.13 * k,
        HAIR,
    );
    let stick: Vec<P> = (0..=10)
        .map(|i| arch(lerp(from, to, f64::from(i) / 10.0), 0.12 * k))
        .collect();
    t.taper(&stick, 0.17 * k, 0.12 * k, WOOD).metal();
    // the grip, wound in its own colour
    t.taper(
        &[arch(from + 0.62 * k, 0.12 * k), arch(from + 1.05 * k, 0.12 * k)],
        0.19 * k,
        0.19 * k,
        b.grip,
    );
    // the head
    t.slab(
        &[
            (to - 0.34 * k, 0.26 * k),
            (to + 0.16 * k, 0.24 * k),
            (to + 0.06 * k, -0.5 * k),
            (to - 0.2 * k, -0.48 * k),
        ],
        HAIR,
    );
    // the frog, its eye, its button
    t.bar(from + 0.02 * k, -0.52 * k, from + 0.66 * k, 0.22 * k, EBONY)
        .dot((from + 0.34 * k, -0.2 * k), 0.13 * k, PEARL)
        .bar(from - 0.24 * k, 0.0, from + 0.02 * k, 0.26 * k, SILVER)
        .metal();
    fx.tool(t);
}

// ---- Bow blade: a salute, a throw, a clean cut

/// How far before the ball the arm that swings the bow would stand, and how far the bow's middle is from it.
const ARM: (f64, f64) = (3.3, 2.5);

fn bow_blade(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    // the side it is swung from: so that it is laid back towards the page's middle, where it is seen
    let hand = if s.me.1 < s.page.1 / 2.0 { s.dir() } else { -s.dir() };
    if shot.gone < 0.0 {
        salute(fx, s, shot, hand);
        return;
    }
    let (touch, way) = shot.at(1.0);
    let hit = s.blows.first();
    let c = hit.map_or(off(touch, way, 0.25, 0.0), |b| b.at);
    // it swings round a point before the ball, aslant, through the ball's middle
    let slant = way - 0.5 * hand;
    let arm = polar(c, slant, -ARM.0);
    let age = shot.age;
    let start = slant - 1.5 * hand;
    if age < 0.0 {
        // thrown like a sabre, it whirls over the page; at the end it is swung as if by a hand
        let whirl = ((start - s.way) * hand).rem_euclid(TAU) + 2.0 * TAU;
        let swing = seg(age, -0.2, 0.0);
        let turned = if swing <= 0.0 {
            s.way + hand * whirl * seg(age, -shot.age + shot.gone, 0.0).max(shot.u)
        } else {
            start
        };
        let turned = if swing > 0.0 {
            lerp(start, slant + 0.42 * hand, ei(swing).max(0.4 * swing))
        } else {
            turned
        };
        let k = eio(seg(age, -0.32, -0.12));
        let at = along(shot.head, polar(arm, turned, ARM.1), k);
        let h = MID + 0.7 + 2.0 * bump(shot.u);
        // both its ends draw a crescent
        if swing <= 0.0 {
            for side in [0.0, PI] {
                let a = turned + side;
                fx.blade(
                    up(at, h - 0.1),
                    2.15,
                    a - 1.5 * hand,
                    a - 0.08 * hand,
                    0.55,
                    VIOLET,
                    0.85,
                );
            }
        } else {
            fx.blade(up(arm, LOW), ARM.0 + 0.4, start, turned, 1.3, VIOLET, 1.0);
        }
        fx.pool(at, 2.6, VIOLET, 0.35);
        bow(fx, up(at, h), turned, Bow { hair: hand, ..BOW });
        return;
    }
    // the cut: the crescent it leaves lies under the ball, the bow stands past it
    let through = eo(seg(age, 0.0, 0.22));
    let turned = slant + (0.42 + 0.95 * through) * hand;
    let a = 1.0 - seg(s.now, 0.16, 0.42);
    fx.blade(
        up(arm, LOW),
        ARM.0 + 0.4,
        start + 0.9 * hand * seg(s.now, 0.12, 0.42),
        slant + (0.5 + 0.8 * through) * hand,
        1.5 * (0.4 + 0.6 * a),
        VIOLET,
        a,
    );
    // home it goes, twice round, and back into the glass
    let home = seg(s.b, 0.75, 2.0);
    let from = polar(arm, turned, ARM.1);
    let at = off(along(from, s.me, eio(home)), slant, 0.0, -hand * 1.4 * bump(home));
    let k = 1.0 - ei(seg(home, 0.8, 1.0));
    if k > 0.05 {
        let spun = turned - hand * 2.0 * TAU * eio(home);
        let h = MID + 0.7 + 3.0 * bump(home);
        if (0.1..0.9).contains(&home) {
            for side in [0.0, PI] {
                let a = spun + side;
                fx.blade(
                    up(at, h - 0.1),
                    2.0 * k,
                    a + 1.2 * hand,
                    a + 0.08 * hand,
                    0.4,
                    VIOLET,
                    0.6,
                );
            }
        }
        let b = Bow {
            long: BOW.long * k,
            k: BOW.k * k.max(0.5),
            hair: hand,
            bend: 0.14 * ring(age, 7.0, 0.5),
            ..BOW
        };
        bow(fx, up(at, h), spun, b);
    }
    let back = s.since(2.0);
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.12 * fade(back, 0.25),
            roll: 14.0 * ring(back, 3.0, 0.5),
            ..Pose::REST
        },
    );
    // the page is cut with it
    let edge = slant + PI / 2.0;
    let open = eo(seg(age, 0.0, 0.1)) * (1.0 - s.on(2.2, 3.4));
    let long = if shot.on == On::Note { 1.9 } else { 3.2 };
    slit(fx, c, edge, long, 0.075 * open);
    if let Some(b) = hit.filter(|b| !b.popped && !b.shell && !b.shielded) {
        melon(fx, s, b, edge);
    }
}

/// The wind-up: the bow is drawn out of the glass and stands upright, a glint runs up it; then it is laid back over the
/// shoulder, trembles, and is thrown with a swing right round the ball.
fn salute(fx: &mut Fx, s: &Strike, shot: &Shot, hand: f64) {
    let leaves = s.b - shot.gone / s.beat;
    let out = eo(s.on(-4.0, -3.62));
    let back = s.way + PI - 0.75 * hand;
    let lay = eio(s.on(-3.45, -3.05));
    let swing = ei(s.on(leaves - 0.3, leaves));
    let still = s.on(leaves - 0.8, leaves - 0.3) * (1.0 - swing);
    let up_ = -PI / 2.0;
    let turned = turn(up_, back, lay) + hand * (PI - 0.75) * swing + 0.05 * still * sin(s.t * 75.0);
    // (upright beside the ball, all of it on the page; then round it)
    let beside = (
        s.me.0 + 1.35 * s.dir() * out,
        (s.me.1 - 0.2 - 0.9 * out).max(0.5 * BOW.long + 0.5),
    );
    let round = polar(s.me, turned, 3.0);
    let at = along(beside, round, lay);
    if swing > 0.0 {
        let a = back + hand * (PI - 0.75) * swing;
        fx.blade(up(s.me, MID + 0.4), 4.0, back, a, 1.2, VIOLET, 1.0);
    }
    bow(
        fx,
        up(at, MID + 0.8),
        turned,
        Bow {
            long: BOW.long * lerp(0.35, 1.0, out),
            hair: hand,
            ..BOW
        },
    );
    // the glint at its point, on the eighth
    let glint = s.since(-3.5);
    let point = polar(at, turned, 0.5 * BOW.long);
    fx.star(up(point, MID + 1.6), 1.15, WHITE, glint, s.seed);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -0.22 * lay * (1.0 - swing) + 0.3 * swing),
            roll: hand * (-12.0 * lay + 30.0 * swing),
            size: 1.0 + 0.06 * out,
            ..Pose::REST
        },
    );
}

/// A cut through the paper at `c` along the angle `edge`, `long` to each side and `wide` open in its middle.
fn slit(fx: &mut Fx, c: P, edge: f64, long: f64, wide: f64) {
    if wide <= 0.005 {
        return;
    }
    let lens = |k: f64, by: f64| -> Vec<P> {
        let side = |v: f64| {
            move |i: i32| {
                let x = f64::from(i) / 8.0;
                off(c, edge, x * long, by + v * k * (1.0 - x * x))
            }
        };
        (-8..=8).map(side(1.0)).chain((-8..=8).rev().map(side(-1.0))).collect()
    };
    fx.paper()
        .poly(&lens(wide + 0.09, 0.0), WHITE, 0.9)
        .poly(&lens(wide, 0.0), hex(0x1c1018), 1.0);
}

/// When the cut ball falls open and when it is shut again, in beats after the hit; how long before another blow on it it
/// is shut in any case, and how long it is open at least, else it stays shut.
const OPENS: f64 = 0.42;
const SHUTS: f64 = 1.72;
const AHEAD: f64 = 0.08;
const AT_LEAST: f64 = 0.35;

/// How far the halves lie apart, how far each has rolled over to show its flesh, and how big the ball that sits between
/// them is meanwhile, like the stone in the fruit: its instrument is seen all the time.
const APART: f64 = 0.62;
const ROLLED: f64 = 0.5;
const STONE: f64 = 0.74;

/// The ball as it notices: a bright line across the glass first; then its rind falls open along it, a melon in two halves
/// with notes for pips, which rock on the page beside it and snap shut again.
fn melon(fx: &mut Fx, s: &Strike, b: &Blow, edge: f64) {
    let at = jolt(b, 1.0).off;
    let c = (b.at.0 + at.0, b.at.1 + at.1);
    let falls = s.since(OPENS);
    // (a note that joins in, a shot thrown back: whatever strikes it next strikes a whole ball)
    let next = (s.blows.iter().filter(|x| x.ball == b.ball && x.age < b.age))
        .map(|x| (b.age - x.age) / s.beat - AHEAD)
        .fold(SHUTS, f64::min);
    let shut = s.since(if next < OPENS + AT_LEAST { OPENS } else { next });
    let line = eo(seg(b.now, 0.0, 0.07)) * (1.0 - seg(shut, 0.1, 0.35));
    if falls < 0.0 || shut >= 0.0 {
        // the line the edge went along
        let ends = [-1.0, -0.4, 0.4, 1.0].map(|x| (off(c, edge, 1.04 * x * line, 0.0), 0.075 - 0.04 * f64::abs(x)));
        fx.band(MID + 0.5, ends.to_vec(), WHITE, 1.0, false, line);
        let back = shut - 0.02;
        for on in [-1.0, 1.0] {
            fx.star(up(off(c, edge, on * 1.2, 0.0), MID + 1.0), 0.8, WHITE, back, s.seed + 9);
        }
        fx.pose(
            b.ball,
            Pose {
                squash: 0.2 * ring(shut, 4.0, 0.4),
                way: edge,
                roll: 9.0 * ring(shut, 3.0, 0.45),
                ..Pose::REST
            },
        );
        return;
    }
    // how far the halves have rolled back from each other, showing what is inside
    let open = pop(seg(falls, 0.0, 0.16)) * (1.0 - ei(seg(shut, -0.09, 0.0))) + 0.14 * ring(falls - 0.12, 2.6, 0.5);
    let tilt = ROLLED * open.max(0.0);
    let gap = APART * open.clamp(0.0, 1.2);
    let place = Place::facing(up(c, LOW), edge);
    let skin = b.glass;
    for side in [-1.0, 1.0] {
        let mid = side * (gap + tilt);
        let mut t = Tool::new(place);
        let dome: Vec<P> = (0..=16)
            .map(|i| {
                let a = PI * f64::from(i) / 16.0;
                (cos(a), mid + side * sin(a))
            })
            .chain((1..16).map(|i| {
                let a = PI * f64::from(i) / 16.0;
                (-cos(a), mid - side * tilt * sin(a))
            }))
            .collect();
        t.slab(&dome, skin);
        // skin, rind, flesh, and its pips
        for (rx, ry, col) in [
            (0.99, 0.99, mix(skin, INK, 0.28)),
            (0.91, 0.86, RIND),
            (0.77, 0.68, FLESH),
            (0.4, 0.34, mix(FLESH, WHITE, 0.3)),
        ] {
            t.oval((0.0, mid), rx, (ry * tilt).max(0.02), col).flat();
        }
        if tilt > 0.2 {
            for i in 0..7 {
                let a = TAU * (f64::from(i) + 0.25) / 7.0;
                let p = (0.58 * cos(a), mid + 0.5 * tilt * sin(a));
                t.oval(p, 0.085, 0.06, WET).flat();
            }
        }
        fx.tool(t);
    }
    fx.splash(up(c, MID + 0.6), None, falls, 0.45, 5, 6.5, FLESH, s.seed + 3);
    fx.pose(
        b.ball,
        Pose {
            size: lerp(1.0, STONE, open.clamp(0.0, 1.0)),
            ..Pose::REST
        },
    );
}

/// A melon's rind and its flesh.
const RIND: Col = hex(0xf6ffe0);
const FLESH: Col = hex(0xff7f92);

// ---- PIZZICATO: the staff's lines as five rubber bands

/// The page's staves as it prints them, in page units: the top line of each, how far apart its five lines are, and where
/// they start and end across the page.
const STAVES: [f64; 4] = [38.0, 130.0, 222.0, 314.0];
const GAP: f64 = 9.0;
const ENDS: (f64, f64) = (112.0, 608.0);

/// How many balls a page unit is.
fn unit(s: &Strike) -> f64 {
    s.page.1 / PAGE_H
}

/// The height of the line `i` of the staff that runs nearest to the page's row `y`.
fn line_near(s: &Strike, y: f64, i: usize) -> f64 {
    let u = unit(s);
    let top = (STAVES.into_iter())
        .min_by(|a, b| {
            let far = |t: &f64| ((t + 2.0 * GAP) * u - y).abs();
            far(a).total_cmp(&far(b))
        })
        .unwrap_or(STAVES[0]);
    (top + GAP * i as f64) * u
}

/// How many beats before a note lands its line lets go of it.
const TWANG: f64 = 1.0;
/// How far apart the lines are where the bow has them, and how far before its ball the notes sit on them: in two rows,
/// so that they do not cover each other.
const LINES: f64 = 0.8;
const SEATS: [f64; 5] = [1.75, 2.85, 1.75, 2.85, 1.75];

fn pizzicato(fx: &mut Fx, s: &Strike) {
    let d = s.dir();
    // the notes sit in the order they fly in, so that none cross; every line lets go of its own, one without a note goes
    // with the first
    let mut shots: Vec<&Shot> = s.shots.iter().take(5).collect();
    shots.sort_by(|a, b| a.at(1.0).0.1.total_cmp(&b.at(1.0).0.1));
    let first = -TWANG * s.beat;
    let gone: Vec<f64> = (0..5)
        .map(|i| shots.get(i).map_or(s.age - first, |shot| shot.age - first))
        .collect();
    let last = gone.iter().copied().fold(f64::MAX, f64::min);
    let held = last < 0.0;
    // three tugs, and it is held
    let pull = 0.34 * eo(s.on(-3.5, -3.2)) + 0.33 * eo(s.on(-2.75, -2.45)) + 0.33 * eo(s.on(-2.0, -1.7));
    let snap = if held { 0.0 } else { eo(last / 0.09) };
    let tight = pull * (1.0 - snap);
    let hook = eo(s.on(-4.0, -3.6));
    let tremble = if held { 0.05 * s.on(-1.7, -1.4) } else { 0.0 };
    let x_bow = s.me.0 - d * (1.35 + 1.75 * tight - 0.9 * snap);
    fx.pool(s.me, 3.2 + 1.2 * tight, VIOLET, 0.75 * tight);
    strings(fx, s, x_bow, hook, tight, &gone, tremble);
    // the bow stands across them, its hair in the lines; let go, it jumps, tumbles and goes home
    let fall = seg(last, 0.05, 1.3 * s.beat);
    if fall < 1.0 {
        let at = (
            x_bow - d * 1.2 * bump(fall) + tremble * sin(s.t * 80.0),
            s.me.1 - 0.6 * bump(fall),
        );
        let k = pop(s.on(-4.0, -3.7)) * (1.0 - ei(seg(fall, 0.75, 1.0)));
        let b = Bow {
            long: 5.0 * k,
            k: 1.05 * k,
            hair: -d,
            bend: -0.55 * tight,
            ..BOW
        };
        let h = MID + 1.0 + 2.0 * bump(fall);
        bow(
            fx,
            up(along(at, s.me, ei(fall)), h),
            -PI / 2.0 - d * 1.5 * TAU * eio(fall),
            b,
        );
    }
    // its ball leans back into the pull
    fx.pose(
        s.who,
        Pose {
            off: (
                d * (-0.55 * tight + 0.8 * ring(last, 2.2, 0.7)) + tremble * sin(s.t * 80.0),
                0.0,
            ),
            squash: 0.16 * tight,
            ..Pose::REST
        },
    );
    for (i, gone) in gone.iter().enumerate() {
        // it hops up on its line and slides back with it; one nobody shoots drops off as the lines let go
        let hop = s.on(-3.6 + 0.12 * i as f64, -3.3 + 0.12 * i as f64);
        let seat = (
            s.me.0 + d * (SEATS[i] + 1.5 * (1.0 - pull)),
            s.me.1 + LINES * (i as f64 - 2.0) - 0.32,
        );
        if *gone < 0.0 {
            quaver(
                fx,
                up(seat, MID + 0.6 + 1.6 * bump(hop)),
                1.5 * pop(hop),
                0.14 * d,
                VIOLET,
            );
        } else if let Some(shot) = shots.get(i) {
            flies(fx, s, shot, seat, seg(*gone, 0.0, TWANG * s.beat));
        }
    }
}

/// The staff's five lines, from the bow at `x` past the ball and back down into the page: `hook` of them lifted, drawn
/// `pull` tight, each let go its `gone` seconds ago.
fn strings(fx: &mut Fx, s: &Strike, x: f64, hook: f64, pull: f64, gone: &[f64], tremble: f64) {
    let (d, u) = (s.dir(), unit(s));
    let (near, far) = if d > 0.0 { ENDS } else { (ENDS.1, ENDS.0) };
    let (near, far) = (near * u, far * u);
    for (i, gone) in gone.iter().copied().enumerate() {
        let printed = line_near(s, s.me.1, i);
        let lifted = s.me.1 + LINES * (i as f64 - 2.0);
        // let go, it swings to rest and is a printed line again
        let rests = seg(gone, 0.9 * s.beat, 2.6 * s.beat);
        if rests >= 1.0 {
            continue;
        }
        let there = if gone < 0.0 { hook } else { 1.0 - ei(rests) };
        let from = if gone < 0.0 { x } else { near };
        fx.paper().line((near, printed), (far, printed), 0.11, PAPER, there);
        let swing = if gone < 0.0 {
            0.0
        } else {
            (1.15 - 0.12 * i as f64) * fade(gone, 1.9 * s.beat)
        };
        let speed = 5.2 + 0.9 * i as f64;
        let pts: Vec<(P, f64)> = (0..=34)
            .map(|j| {
                let v = f64::from(j) / 34.0;
                let q = lerp(from, far, v);
                // (it comes down to its place in the page a few balls before the shooter)
                let down = eio(seg((q - s.me.0) * d, 3.2, 8.5));
                let y = if gone < 0.0 {
                    lerp(printed, lerp(lifted, printed, down), hook)
                } else {
                    printed
                };
                let wave = swing * sin(PI * 3.0 * v) * cos(TAU * speed * gone.max(0.0));
                let hum = 0.05 * pull * sin(TAU * 9.0 * v + s.t * 90.0);
                let wide = (0.075 + 0.02 * pull) * (1.0 - 0.6 * rests);
                ((q, y + wave + hum + tremble * sin(s.t * 70.0 + i as f64)), wide)
            })
            .collect();
        let col = mix(VIOLET, INK, 0.6 * rests);
        fx.band(
            LOW,
            pts,
            col,
            0.3 + 0.4 * pull,
            true,
            (3.0 * there).min(1.0) * (1.0 - 0.6 * rests),
        );
    }
    let first = gone.iter().copied().fold(f64::MIN, f64::max);
    fx.flash(up(s.me, 2.4), VIOLET, 1.2, 3.4, first);
}

/// A quaver, solid and black with a rim of `edge`, `size` high, leaning by `tilt`.
pub(super) fn quaver(fx: &mut Fx, at: P3, size: f64, tilt: f64, edge: Col) {
    if size < 0.1 {
        return;
    }
    let k = size / 2.0;
    let mut t = Tool::new(Place::facing(at, tilt).scaled(k, k));
    for (grown, col) in [(0.12, edge), (0.0, WET)] {
        let w = grown * k;
        t.taper(&[(0.42, -0.5), (0.42, 1.0)], 0.11 * k + w, 0.11 * k + w, col);
        t.taper(
            &smooth(&[(0.44, 1.0), (0.78, 0.62), (1.02, 0.3), (0.86, -0.12)], 4),
            0.2 * k + w,
            0.07 * k + w,
            col,
        );
        t.oval((0.0, -0.62), 0.56 + grown, 0.42 + grown, col);
    }
    t.oval((-0.16, -0.48), 0.2, 0.1, mix(WET, WHITE, 0.6)).flat();
    fx.tool(t);
}

/// One of the five, `u` of its way from its `seat` on its line: it whirls over the page and bursts on what it meets, full
/// of ink.
fn flies(fx: &mut Fx, s: &Strike, shot: &Shot, seat: P, u: f64) {
    let seed = s.seed + 31 * shot.i as u64;
    let (touch, way) = shot.at(1.0);
    if shot.age < 0.0 {
        let at = |u: f64| along(seat, touch, 0.5 * u + 0.5 * u * u);
        let p = at(u);
        let h = MID + 0.6 + 2.2 * bump(u);
        let tail: Vec<P> = (0..6).map(|i| at((u - 0.32 + 0.064 * f64::from(i)).max(0.0))).collect();
        fx.trail(MID, &tail, 0.7, VIOLET, 0.7);
        quaver(fx, up(p, h), 1.5 + 0.5 * u, 9.0 * u * s.dir(), VIOLET);
        return;
    }
    let now = shot.age + s.now - s.age;
    let hit = s
        .blows
        .iter()
        .find(|b| dist(b.rim, touch) < 0.6 || dist(b.at, touch) < 1.3);
    let (c, big) = if hit.is_some() {
        (off(touch, way, 0.25, 0.0), 2.6)
    } else {
        (touch, 1.7)
    };
    // ink, violet along its edge
    fx.crown(up(c, LOW), 1.12 * big, seg(now, -0.03, 0.62), VIOLET, seed);
    fx.crown(up(c, LOW + 0.05), big, seg(now, -0.03, 0.6), WET, seed);
    if shot.age > 0.012 {
        fx.splash(up(c, 1.6), None, shot.age, 0.8, 7, 8.0, WET, seed + 1);
    }
    if let Some(b) = hit.filter(|b| !b.popped && !b.shielded) {
        wet_glass(fx, s, b, seed);
    }
}

/// Ink on the ball's glass: a blot on the side it was hit from, that runs down and drips off.
fn wet_glass(fx: &mut Fx, s: &Strike, b: &Blow, seed: u64) {
    let left = 1.0 - s.on(2.2, 3.4);
    if left <= 0.0 || b.age < 0.0 {
        return;
    }
    let at = jolt(b, 1.0).off;
    let c = off((b.at.0 + at.0, b.at.1 + at.1), b.way, -0.34, 0.0);
    let run = seg(b.age, 0.15, 1.3);
    let mut t = Tool::new(Place::page(MID + 0.5));
    t.slab(&blob(c, 0.62 * left.sqrt() * eo(b.now / 0.08 + 0.3), 0.8, seed), WET)
        .flat();
    for (i, (x, long)) in [(-0.34, 0.5), (0.02, 0.85), (0.32, 0.62)].into_iter().enumerate() {
        let y = c.1 + 0.2 + long * run * left;
        let foot = (c.0 + x, y.min(b.at.1 + 0.98));
        t.taper(&[(c.0 + x, c.1), foot], 0.1 * left, 0.13 * left, WET).flat();
        if i == 1 {
            t.dot((foot.0, foot.1), 0.15 * left, WET).flat();
        }
    }
    t.oval((c.0 - 0.2, c.1 - 0.24), 0.16 * left, 0.09 * left, mix(WET, WHITE, 0.65))
        .flat();
    fx.tool(t);
}

/// What the pizzicato leaves: an ink blot where each note burst.
fn blots(fx: &mut Fx, s: &Strike) {
    for (i, m) in s.marks.iter().enumerate().filter(|(_, m)| m.age >= 0.0) {
        let seed = s.seed + 71 * i as u64;
        let r = 1.35 * eo(m.age / 0.3 + 0.3);
        fx.stain()
            .poly(&blob(m.at, 1.12 * r, 1.3, seed), mix(VIOLET, WHITE, 0.35), 0.8)
            .poly(&blob(m.at, r, 1.3, seed), mix(WET, WHITE, 0.12), 0.85);
        let mut pen = fx.stain();
        for j in 0..7u64 {
            let p = polar(m.at, rnd(seed, j) * TAU, r * (1.25 + 0.7 * rnd(seed, 20 + j)));
            pen.disc(p, 0.08 + 0.1 * rnd(seed, 40 + j), mix(WET, WHITE, 0.12), 0.85);
        }
    }
}

// ---- TREMOLO: a fire drill

/// How far to each side the bow is drawn, in balls.
const SAW: f64 = 1.5;

/// Where the bow stands in its stroke `b` beats after the first hit, -1 to 1: long strokes, then twice as many, then it is
/// drawn off for good.
fn stroke(b: f64) -> f64 {
    if b < 0.0 {
        0.0
    } else if b < 1.0 {
        sin(TAU * 2.0 * b)
    } else if b < 2.0 {
        sin(TAU * 3.0 * (b - 1.0))
    } else {
        1.7 * eo(seg(b, 2.0, 2.3))
    }
}

fn tremolo(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    let b0 = s.b - s.shots[0].gone / s.beat;
    if s.b < b0 {
        rosin(fx, s, b0);
        return;
    }
    // the stroke it is at, and where that lands
    let now = s.shots.iter().rposition(|shot| shot.age >= 0.0);
    let shot = now.map_or(first, |i| &s.shots[i]);
    let (touch, way) = shot.at(1.0);
    let across = way + PI / 2.0;
    let hair = Bow {
        long: 5.4,
        k: 1.1,
        hair: -1.0,
        bend: 0.12,
        ..BOW
    };
    if first.age < 0.0 {
        // over the page like a boomerang, and down across the glass
        let u = first.u;
        let (p, _) = first.at(u);
        let lands = eio(seg(u, 0.72, 1.0));
        let turned = across - (1.0 - eo(u)) * 2.5 * TAU;
        let at = along(p, polar(touch, way, -0.35), lands);
        fx.streaks(
            up(off(p, first.way, -1.0, 0.0), MID),
            first.way,
            2.6,
            1.1,
            LILAC,
            0.9 * (1.0 - lands),
        );
        for side in [0.0, PI] {
            fx.blade(
                up(at, MID + 0.6),
                2.7,
                turned + side - 1.2,
                turned + side - 0.05,
                0.5,
                VIOLET,
                0.8 * (1.0 - lands),
            );
        }
        bow(fx, up(at, MID + 0.8 + 2.2 * bump(u)), turned, hair);
        return;
    }
    let hit = s.blows.iter().rev().find(|b| b.age >= 0.0);
    let c = hit.map_or(off(touch, way, 1.0, 0.0), |b| b.at);
    let third = s.b >= 2.0;
    let x = SAW * stroke(s.b);
    let hot = s.on(0.0, 2.0);
    if !third {
        // the hair along the rim, to and fro
        let at = off(polar(c, way, -1.42), across, x, 0.0);
        for (k, a) in [(0.05, 0.5), (0.1, 0.3)] {
            let was = off(polar(c, way, -1.42), across, SAW * stroke((s.b - k).max(0.0)), 0.0);
            let (p, q) = (off(was, across, -2.6, -0.3), off(was, across, 2.6, -0.3));
            fx.band(MID + 0.4, vec![(p, 0.16), (q, 0.16)], LILAC, 0.5, false, a);
        }
        bow(fx, up(at, MID + 0.7), across, hair);
        rub(fx, s, c, way, x, hot);
    }
    if let Some(b) = hit.filter(|b| !b.popped) {
        // the ball turns under it like the stick of a fire drill
        let speed = if third { 0.0 } else { 1.0 };
        fx.pose(
            b.ball,
            Pose {
                roll: 75.0 * x * speed + 720.0 * eo(s.on(2.0, 3.4)) * f64::from(u8::from(third)),
                off: polar((0.0, 0.0), way, 0.05 * sin(s.t * 60.0) * speed),
                ..Pose::REST
            },
        );
    }
    let alive = hit.filter(|b| !b.popped).map(|b| b.ball);
    if third {
        campfire(fx, s, c, alive);
    } else if alive.is_some() {
        soot(fx, c, s.on(1.0, 2.0), s.seed);
    }
}

/// The wind-up: it chalks its bow like a billiard player, a cake of violet rosin going to and fro along the hair. The bow
/// is over the ball, or under it near the page's top.
fn rosin(fx: &mut Fx, s: &Strike, until: f64) {
    let out = pop(s.on(-4.0, -3.75));
    let over = if s.me.1 < 0.4 * s.page.1 { 1.0 } else { -1.0 };
    let at = (s.me.0 + 0.7 * s.dir(), s.me.1 + 1.75 * over);
    let throws = ei(s.on(until - 0.25, until));
    let tilt = s.dir() * over * (0.12 + 0.9 * throws);
    let way = if s.dir() > 0.0 { tilt } else { PI + tilt };
    let side = -over * s.dir();
    let b = Bow {
        long: 5.4 * out,
        k: 1.1 * out,
        hair: side,
        bend: 0.1,
        ..BOW
    };
    bow(fx, up(at, MID + 0.8), way, b);
    let x = 1.5 * sin(TAU * 1.0 * (s.b + 4.0) - PI / 2.0) * s.dir();
    if throws <= 0.0 && s.b > -3.85 {
        let p = off(at, way, x, 0.62 * side);
        let mut t = Tool::new(Place::facing(up(p, MID + 1.0), way).scaled(1.0, side));
        t.bar(-0.55, -0.3, 0.55, 0.34, hex(0x7b3fd0))
            .bar(-0.42, -0.06, 0.42, 0.36, LILAC)
            .glass(0.8);
        fx.tool(t);
        for i in 0..5u64 {
            let own = (s.t * 2.6 + i as f64 / 5.0).fract();
            let q = (p.0 + 0.5 * rnd2(s.seed, i), p.1 + 0.3 + 1.3 * own);
            fx.puff(up(q, MID), 0.4, mix(HAIR, LILAC, 0.4), own, s.seed + i);
        }
    }
    fx.pose(
        s.who,
        Pose {
            roll: 8.0 * x,
            off: (0.0, 0.12),
            ..Pose::REST
        },
    );
}

/// Where the hair rubs: smoke that grows from a wisp to a cloud, sparks thrown off to the side the bow goes.
fn rub(fx: &mut Fx, s: &Strike, c: P, way: f64, x: f64, hot: f64) {
    let p = polar(c, way, -1.05);
    let across = way + PI / 2.0;
    for i in 0..9u64 {
        let own = (s.t * 1.5 + i as f64 / 9.0).fract();
        if (i as f64) < 3.0 + 7.0 * hot {
            let q = (
                p.0 + 0.35 * rnd2(s.seed, i) + 0.5 * own * rnd2(s.seed, 20 + i),
                p.1 - 0.4 - (1.6 + 1.6 * hot) * own,
            );
            fx.puff(
                up(q, MID + 1.2),
                0.45 + 0.35 * hot,
                mix(SMOKE, WHITE, 0.45 - 0.4 * hot),
                own,
                s.seed + i,
            );
        }
    }
    let to = if x > 0.0 { across } else { across + PI };
    for i in 0..3u64 {
        let every = 0.12;
        let age = (s.t / every + i as f64 / 3.0).fract() * every * 3.0;
        fx.embers(
            up(p, MID + 0.6),
            Some(to),
            age,
            0.36,
            4,
            8.0,
            FIRE[1],
            s.seed + i + (s.t / every) as u64,
        );
    }
    fx.lit(up(p, 2.2), FIRE[1], 0.5 + 0.8 * hot, 2.4);
}

/// A comic flame standing on `at`, `h` high and `w` wide, flickering by itself.
fn flame(fx: &mut Fx, at: P3, h: f64, w: f64, t: f64, seed: u64) {
    if h < 0.1 {
        return;
    }
    let mut tool = Tool::new(Place::facing(at, 0.0));
    let q = |n: u64| sin(t * (9.0 + 3.0 * rnd(seed, n)) + TAU * rnd(seed, 30 + n));
    for (i, col) in FIRE.into_iter().enumerate() {
        let k = [1.0, 0.68, 0.36][i];
        let (w, h) = (w * k, h * (k + 0.06));
        let sway = 0.16 * w * q(1);
        let pts = smooth(
            &[
                (0.0, -0.06 * h),
                (0.44 * w, 0.02 * h),
                (0.54 * w, 0.26 * h),
                (0.34 * w + 0.08 * w * q(2), 0.5 * h),
                (0.36 * w, 0.72 * h + 0.05 * h * q(3)),
                (0.12 * w + sway, 0.62 * h),
                (0.02 * w + 1.6 * sway, h * (1.0 + 0.08 * q(4))),
                (-0.2 * w + sway, 0.6 * h),
                (-0.38 * w, 0.8 * h + 0.06 * h * q(5)),
                (-0.4 * w, 0.45 * h),
                (-0.54 * w, 0.24 * h),
                (-0.42 * w, 0.02 * h),
                (0.0, -0.06 * h),
            ],
            3,
        );
        tool.slab(&pts, col).flat();
    }
    fx.tool(tool);
}

/// On three it burns: the ball sits in a fire, sooty, and the bow comes round with a marshmallow on its point. When that is
/// golden the fire goes out and the bow takes it home.
fn campfire(fx: &mut Fx, s: &Strike, c: P, ball: Option<usize>) {
    let lit = pop(seg(s.since(2.0), 0.0, 0.14)) * (1.0 - ei(s.on(3.45, 3.85)));
    for (i, (x, y, h)) in [
        (-0.95, 0.15, 1.5),
        (0.95, 0.15, 1.6),
        (-0.5, -0.45, 2.1),
        (0.55, -0.45, 2.0),
        (0.0, -0.6, 2.6),
    ]
    .into_iter()
    .enumerate()
    {
        let one = i as u64;
        flame(
            fx,
            up((c.0 + x, c.1 + y), LOW),
            h * lit,
            1.35,
            s.t + 0.7 * i as f64,
            s.seed + one,
        );
    }
    fx.lit(up(c, 2.6), FIRE[1], 1.5 * lit * (0.94 + 0.06 * sin(s.t * 23.0)), 4.0);
    fx.embers(
        up(c, MID),
        Some(-PI / 2.0),
        s.since(2.0),
        0.9,
        12,
        8.0,
        FIRE[1],
        s.seed + 5,
    );
    // out it goes, in a puff
    for i in (0..4u64).filter(|_| s.b > 3.45) {
        let q = (c.0 + 0.9 * rnd2(s.seed, 60 + i), c.1 - 0.9 - 1.6 * s.on(3.5, 4.5));
        fx.puff(
            up(q, MID + 0.6),
            0.75,
            mix(SMOKE, WHITE, 0.55),
            s.on(3.35 + 0.1 * i as f64, 4.4),
            s.seed + i,
        );
    }
    if ball.is_some() {
        soot(fx, c, s.on(1.4, 2.2) * (1.0 - s.on(3.6, 4.3)), s.seed);
    }
    // the bow, gone off to the shooter's side, holds its point into the flames from below and goes home
    let d = s.dir();
    let comes = eo(s.on(2.25, 2.65));
    let goes = eio(s.on(3.4, 4.1));
    let held = -0.5 + 0.05 * sin(s.t * 6.0);
    let way = if d > 0.0 { held } else { PI - held };
    let over = (c.0 - 1.45 * d, c.1 - 0.95);
    let near = off(over, way, -7.0 * (1.0 - comes), 0.0);
    let point = along(near, off(s.me, way, 2.0, 0.0), goes);
    let k = pop(s.on(2.2, 2.5)) * (1.0 - ei(s.on(3.9, 4.15)));
    if k <= 0.05 {
        return;
    }
    let spun = way - d * TAU * eio(s.on(3.4, 4.0));
    let b = Bow {
        long: 4.6 * k,
        k,
        hair: d,
        bend: 0.08,
        ..BOW
    };
    let h = MID + 1.4 + 2.0 * bump(goes);
    bow(fx, up(polar(point, spun, -0.5 * b.long), h), spun, b);
    marshmallow(
        fx,
        up(polar(point, spun, 0.42 * k), h + 0.1),
        spun,
        k,
        s.on(2.65, 3.35),
        s.t,
    );
}

/// A marshmallow on the point of the bow, `done` from white to golden brown, turning as it toasts.
fn marshmallow(fx: &mut Fx, at: P3, way: f64, k: f64, done: f64, t: f64) {
    // (a square with round corners)
    let body = |rx: f64, ry: f64, c: P| -> Vec<P> {
        let round = |v: f64| if v < 0.0 { -(-v).sqrt() } else { v.sqrt() };
        (0..24)
            .map(|i| TAU * f64::from(i) / 24.0)
            .map(|a| (c.0 + rx * round(cos(a)), c.1 + ry * round(sin(a))))
            .collect()
    };
    let white = hex(0xfff6ee);
    let toast = mix(white, hex(0xe0963c), done);
    let mut m = Tool::new(Place::facing(at, way).scaled(k, k));
    m.slab(&body(0.52, 0.44, (0.0, 0.0)), toast);
    // the browned side of it comes round and goes again
    let side = 0.2 * sin(t * 5.0);
    m.slab(&body(0.4, 0.13, (0.02, side)), mix(toast, hex(0x8a4a1c), 0.75 * done))
        .flat();
    m.slab(&body(0.3, 0.05, (-0.04, 0.29)), WHITE).flat();
    fx.tool(m);
}

/// Soot on the glass at `c`, `a` strong.
fn soot(fx: &mut Fx, c: P, a: f64, seed: u64) {
    if a < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(MID + 0.4));
    for (i, (x, y, r)) in [(-0.32, -0.42, 0.42), (0.4, -0.2, 0.34), (-0.1, 0.45, 0.3)]
        .into_iter()
        .enumerate()
    {
        t.slab(&blob((c.0 + x, c.1 + y), r, 1.0, seed + i as u64), INK)
            .flat()
            .glass(0.42 * a);
    }
    fx.tool(t);
}

/// What the tremolo leaves: the bow's burnt track in the paper, brown at its edge, and its hair's five fine lines.
fn burnt(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let a = s.on(0.2, 2.2);
    if a <= 0.0 {
        return;
    }
    let way = s.shots.first().map_or(s.way, |shot| shot.at(1.0).1);
    let c = polar(m.at, way, -0.15);
    let across = way + PI / 2.0;
    let long = |r: f64, k: f64| -> Vec<P> {
        (0..=14)
            .map(|i| f64::from(i) / 7.0 - 1.0)
            .map(|x| (x, 1.0))
            .chain((0..=14).map(|i| (1.0 - f64::from(i) / 7.0, -1.0)))
            .enumerate()
            .map(|(i, (x, v))| {
                let wild = 0.8 + 0.4 * rnd(s.seed, i as u64);
                off(c, across, r * x, v * k * wild * (1.0 - 0.75 * x * x))
            })
            .collect()
    };
    fx.stain()
        .poly(&long(2.7, 0.8), hex(0xb98a4e), 0.5 * a)
        .poly(&long(2.3, 0.52), hex(0x6b4426), 0.6 * a)
        .poly(&long(1.8, 0.26), hex(0x2c1c18), 0.7 * a);
}

// ---- SCREECH: a bow as long as the page is high

/// When the great bow lands on the page, starts and has run off it, in beats; how many beats of its way before the first
/// ball it stands.
const LANDS: f64 = -2.6;
const STARTS: f64 = -1.5;
const LEAVES: f64 = 1.25;
const BEFORE: f64 = 1.9;
/// How many strokes it is drawn a beat, and how far each way, in balls.
const STROKES: f64 = 2.0;
const DRAWN: f64 = 1.1;

/// Where the great bow is.
struct Great {
    /// How many balls a beat it runs over the page.
    speed: f64,
    /// The straight line that comes nearest to the wave's own front: how far it is ahead in the page's middle row, and how
    /// much it leans, in balls a ball down the page.
    line: (f64, f64),
    /// How far it has run since the first ball was reached, and how far short of it it stood before it started.
    ahead: f64,
    stood: f64,
    /// How far it is drawn down the page.
    drawn: f64,
}

impl Great {
    fn new(s: &Strike) -> Great {
        // as fast as the balls it hits lie apart, so that its hair stays as straight as it can
        let n = s.blows.len().max(1) as f64;
        let (x, slot) = (s.blows.iter()).fold((0.0, 0.0), |(x, t), b| (x + b.at.0 / n, t + b.slot as f64 / n));
        let (up_, down) = s.blows.iter().fold((0.0, 0.0), |(a, d), b| {
            let t = b.slot as f64 - slot;
            (a + t * (b.at.0 - x) * s.dir(), d + t * t)
        });
        let speed = if down > 0.0 {
            (2.0 * up_ / down).clamp(3.0, 7.0)
        } else {
            4.0
        };
        let mid = s.page.1 / 2.0;
        let leads: Vec<P> = (s.blows.iter())
            .map(|b| (b.at.1 - mid, b.at.0 * s.dir() - speed * 0.5 * b.slot as f64))
            .collect();
        let line = if leads.is_empty() {
            (s.to.0 * s.dir(), 0.0)
        } else {
            nearest_line(&leads)
        };
        // from rest to its speed as the first ball is reached, and off with a rush at the end
        let h = -STARTS;
        let u = seg(s.b, STARTS, 0.0);
        let way = if s.b < 0.0 {
            -BEFORE * (2.0 * u * u * u - 3.0 * u * u + 1.0) + h * (u * u * u - u * u)
        } else {
            let more = (s.b - LEAVES).max(0.0);
            s.b + 3.0 * more * more
        };
        // one short scratch to try it, then to and fro without a rest
        let tries = bump(s.on(-2.2, -1.9)) * 0.7;
        let goes = seg(s.b, STARTS, STARTS + 0.3);
        Great {
            speed,
            line,
            ahead: speed * way,
            stood: -speed * BEFORE,
            drawn: DRAWN * goes * sin(TAU * STROKES * (s.b - STARTS)) + tries,
        }
    }

    /// The line of its hair in the page's row `y` as it reaches the balls: nearly straight, bent a little by those it
    /// hangs on.
    fn row(&self, s: &Strike, y: f64) -> f64 {
        let straight = s.dir() * (self.line.0 + self.line.1 * (y - s.page.1 / 2.0));
        let bent = s.front(y, self.speed) - s.dir() * self.speed * s.b;
        lerp(straight, bent, 0.3)
    }

    /// Where its hair is in the row `y`.
    fn hair(&self, s: &Strike, y: f64) -> f64 {
        self.row(s, y) + s.dir() * self.ahead
    }

    /// Where it stood in that row.
    fn start(&self, s: &Strike, y: f64) -> f64 {
        self.row(s, y) + s.dir() * self.stood
    }
}

/// The straight line nearest to these points: its height at 0 and how steep it is, which is held so that a bow still
/// stands more or less upright.
fn nearest_line(pts: &[P]) -> (f64, f64) {
    let n = pts.len() as f64;
    let (x, y) = pts.iter().fold((0.0, 0.0), |(x, y), p| (x + p.0 / n, y + p.1 / n));
    let (up_, down) = (pts.iter()).fold((0.0, 0.0), |(a, d), p| {
        (a + (p.0 - x) * (p.1 - y), d + (p.0 - x) * (p.0 - x))
    });
    let steep = if down > 0.0 { (up_ / down).clamp(-0.3, 0.3) } else { 0.0 };
    (y - steep * x, steep)
}

fn screech(fx: &mut Fx, s: &Strike) {
    let great = Great::new(s);
    for (i, m) in s.mates.iter().enumerate() {
        muffs(fx, s, m.ball, m.at, i);
    }
    jagged_staves(fx, s, &great);
    for b in &s.blows {
        crazed(fx, s, b);
    }
    great_bow(fx, s, &great);
}

/// The great bow over the whole height of the page: down it comes with a thump, is tried once, and runs over the enemy.
fn great_bow(fx: &mut Fx, s: &Strike, g: &Great) {
    let d = s.dir();
    let falls = s.on(LANDS - 0.5, LANDS);
    if falls <= 0.0 || s.b > 2.6 {
        return;
    }
    let (top, foot) = (-0.6, s.page.1 + 0.6);
    let h = MID + 0.9 + 9.0 * (1.0 - ei(falls)) + 0.5 * bump(s.on(LANDS, LANDS + 0.25));
    let row = |y: f64| g.hair(s, y.clamp(1.0, s.page.1 - 1.0));
    const N: i32 = 16;
    let rows: Vec<P> = (0..=N)
        .map(|i| {
            let y = lerp(top, foot, f64::from(i) / f64::from(N));
            (row(y), y + g.drawn)
        })
        .collect();
    // the stick runs behind the hair, bent away from it in its middle
    let behind = |p: &P, i: usize| {
        let v = i as f64 / f64::from(N) * 2.0 - 1.0;
        (p.0 - d * (1.3 + 0.75 * (1.0 - v * v)), p.1)
    };
    let stick: Vec<P> = rows.iter().enumerate().map(|(i, p)| behind(p, i)).collect();
    let mut t = Tool::new(Place::page(h));
    t.taper(&rows, 0.36, 0.36, HAIR);
    for by in [-0.13, 0.13] {
        let line: Vec<P> = rows.iter().map(|p| (p.0 + by, p.1)).collect();
        t.taper(&line, 0.035, 0.035, mix(HAIR, WOOD, 0.35)).flat();
    }
    t.taper(&stick, 0.34, 0.5, WOOD).metal();
    t.taper(&stick[13..16], 0.56, 0.56, VIOLET);
    // its head at the top, its frog at the foot
    let (a, b) = (rows[0], stick[0]);
    t.slab(
        &[
            (b.0 - 0.5 * d, b.1 + 0.9),
            (b.0 - 0.45 * d, b.1 - 0.5),
            (a.0 + 0.65 * d, a.1 - 0.2),
            (a.0 + 0.6 * d, a.1 + 0.55),
        ],
        HAIR,
    );
    let (a, b) = (rows[N as usize], stick[N as usize]);
    let (x0, x1) = (b.0 - 0.75 * d, a.0 + 0.6 * d);
    t.bar(x0.min(x1), a.1 - 1.9, x0.max(x1), a.1 + 0.4, EBONY)
        .dot((0.5 * (x0 + x1), a.1 - 0.8), 0.5, PEARL)
        .bar(b.0 - 0.4, a.1 + 0.4, b.0 + 0.4, a.1 + 1.1, SILVER)
        .metal();
    fx.tool(t);
    // it thumps down, and rosin snows off it
    let c = (row(0.5 * s.page.1), 0.5 * s.page.1);
    let down = s.since(LANDS);
    for i in 0..5u64 {
        let p = rows[2 + 3 * i as usize];
        fx.dust((p.0, p.1), 1.5, seg(down, -0.02, 0.7), s.seed + i);
    }
    let moves = s.on(STARTS, STARTS + 0.4) * (1.0 - s.on(1.8, 2.2));
    for i in 0..(12.0 * moves) as u64 {
        let own = (s.t * 2.2 + rnd(s.seed, i)).fract();
        let p = rows[1 + (i as usize * 5) % 14];
        let q = (p.0 - d * (3.0 + 2.2 * own), p.1 + 0.8 * rnd2(s.seed, 30 + i));
        fx.puff(up(q, MID + 0.4), 0.42, mix(HAIR, LILAC, 0.25), own, s.seed + i);
    }
    // the noise runs ahead of it in jagged fronts
    for i in 0..3 {
        let own = (s.b * 2.0 + f64::from(i) / 3.0).rem_euclid(1.0);
        let a = moves * (1.0 - own) * 0.9;
        let line: Vec<(P, f64)> = (0..=36)
            .map(|j| {
                let y = lerp(top, foot, f64::from(j) / 36.0);
                let spike = if j % 2 == 0 { 0.45 } else { -0.45 };
                ((row(y) + d * (0.9 + 4.2 * own + spike), y), 0.07 + 0.05 * (1.0 - own))
            })
            .collect();
        fx.band(LOW, line, VIOLET, 0.4, false, a);
    }
    fx.lit(up(c, 2.4), LILAC, 1.1 * moves, 5.0);
}

/// How far up and down the lines of the staves have been thrown where the bow went over them `by` balls ago: wild behind
/// it, and jagged for good.
fn wild(by: f64) -> f64 {
    0.16 + 0.75 * fade(by.max(0.0), 6.0)
}

/// The staves' lines in the enemy's half, from where the bow stood to `to(y)`: each a jagged line, thrown about by `how`
/// at the point the bow left so many balls ago.
fn jagged_lines(s: &Strike, g: &Great, to: impl Fn(f64) -> f64, how: impl Fn(f64) -> f64) -> Vec<Vec<P>> {
    let (d, u) = (s.dir(), unit(s));
    let far = if d > 0.0 { ENDS.1 } else { ENDS.0 } * u;
    let mut all = Vec::new();
    for (k, top) in STAVES.into_iter().enumerate() {
        for i in 0..5 {
            let y = (top + GAP * f64::from(i)) * u;
            let (from, now) = (g.start(s, y), to(y));
            let to = if (now - far) * d > 0.0 { far } else { now };
            let long = (to - from) * d;
            if long < 0.4 {
                continue;
            }
            let n = (long / 0.36).ceil() as u64;
            let one = s.seed + 100 * k as u64 + 7 * i as u64;
            let pts = (0..=n)
                .map(|j| {
                    let x = lerp(from, to, j as f64 / n as f64);
                    let edge = seg((x - from) * d, 0.0, 1.2);
                    let up_ = if j % 2 == 0 { 1.0 } else { -1.0 };
                    let throw = up_ * (0.45 + 0.75 * rnd(one, j)) * how((now - x) * d) * edge;
                    (x, y + throw)
                })
                .collect();
            all.push(pts);
        }
    }
    all
}

/// The lines go wild behind the bow.
fn jagged_staves(fx: &mut Fx, s: &Strike, g: &Great) {
    if s.b < STARTS || s.b > 4.0 {
        return;
    }
    let shakes = 0.6 + 0.4 * sin(s.t * 70.0);
    let calm = 1.0 - s.on(1.5, 3.5);
    let lines = jagged_lines(
        s,
        g,
        |y| g.hair(s, y),
        |by| wild(by) * lerp(1.0, shakes, calm * fade(by.max(0.0), 5.0)),
    );
    let dry = s.on(1.4, 3.4);
    let mut pen = fx.paper();
    for pts in &lines {
        pen.stroke(
            pts,
            lerp(0.1, FINE, dry),
            lerp(0.1, FINE, dry),
            mix(VIOLET, PRINT, dry),
            1.0,
        );
    }
}

/// How the lines are printed once they are dry again: a little darker than the page's own.
const PRINT: Col = hex(0x7a6a68);
const FINE: f64 = 0.06;

/// What the screech leaves: the enemy's staves will never be straight again.
fn jangled(fx: &mut Fx, s: &Strike) {
    if s.b < 3.4 {
        return;
    }
    let g = Great::new(s);
    let end = if s.dir() > 0.0 { s.page.0 } else { 0.0 };
    let lines = jagged_lines(s, &g, |_| end, |_| wild(99.0));
    let mut pen = fx.stain();
    for pts in &lines {
        pen.stroke(pts, FINE, FINE, PRINT, 0.9);
    }
}

/// Ear defenders, clapped on the ball `ball` at `at`; when all is quiet the first of them lifts one side to listen, and
/// off they come.
fn muffs(fx: &mut Fx, s: &Strike, ball: usize, at: P, i: usize) {
    let b = -4.0 + 0.22 * i as f64;
    let on = ei(s.on(b, b + 0.22));
    let away = ei(s.on(3.5, 4.0));
    if on <= 0.0 || away >= 1.0 {
        return;
    }
    let clapped = s.since(b + 0.22);
    let shut = ring(clapped, 6.0, 0.3);
    let listens = if i == 0 {
        eio(s.on(2.5, 2.75)) * (1.0 - eio(s.on(3.2, 3.4)))
    } else {
        0.0
    };
    let wince = 0.07 * (s.on(STARTS, STARTS + 0.2) - s.on(1.6, 2.0) + bump(s.on(-2.25, -1.85)));
    let y = -3.0 * (1.0 - on) - 3.0 * away;
    let wide = 1.12 + 0.35 * (1.0 - on) + 0.12 * shut + 0.3 * away - wince;
    let k = 1.0 - away;
    let shake = wince * sin(s.t * 88.0 + i as f64);
    let mut t = Tool::new(Place::facing(up((at.0 + shake, at.1 + y), MID + 0.7), 0.0).scaled(k, k));
    let band: Vec<P> = (0..=12)
        .map(|j| {
            let an = PI * f64::from(j) / 12.0;
            (wide * cos(an), 0.1 + 1.12 * sin(an))
        })
        .collect();
    t.taper(&band, 0.14, 0.14, EBONY).metal();
    for side in [-1.0, 1.0] {
        let lifted = if side > 0.0 { listens } else { 0.0 };
        let x = side * (wide + 0.75 * lifted);
        let y = 0.55 * lifted;
        t.oval((x - 0.14 * side, y), 0.26, 0.56, EBONY)
            .oval((x + 0.12 * side, y), 0.32, 0.64, VIOLET)
            .oval((x + 0.18 * side, y + 0.1), 0.1, 0.3, LILAC);
    }
    fx.tool(t);
    fx.pose(
        ball,
        Pose {
            off: (shake, 0.0),
            squash: -0.12 * fade(clapped, 0.2) - wince,
            way: 0.0,
            roll: -12.0 * listens,
            ..Pose::REST
        },
    );
}

/// The ball's glass crazed from rim to rim, trembling; it has healed by the end of the bar.
fn crazed(fx: &mut Fx, s: &Strike, b: &Blow) {
    if b.age < 0.0 || b.popped || b.shielded {
        return;
    }
    let left = 1.0 - seg(s.b, 2.6, 3.6);
    let rings_ = sin(b.now * 190.0) * fade(b.now, 1.3);
    fx.pose(
        b.ball,
        Pose {
            off: (0.12 * rings_, 0.0),
            roll: 5.0 * rings_,
            ..Pose::REST
        },
    );
    if left <= 0.0 {
        return;
    }
    let grown = eo(seg(b.now, 0.0, 0.12));
    let c = (b.at.0 + 0.12 * rings_, b.at.1);
    let seed = s.seed + 13 * b.ball as u64;
    let heart = polar(c, TAU * rnd(seed, 1), 0.22);
    const RAYS: u64 = 7;
    let ray = |i: u64, step: u64| {
        let a = TAU * ((i % RAYS) as f64 + 0.7 * rnd(seed, 10 + i % RAYS)) / RAYS as f64;
        let bent = 0.5 * rnd2(seed, 40 + i % RAYS + 9 * step);
        // (from the heart of it out to the rim)
        along(
            heart,
            polar(c, a + bent, 0.97),
            [0.0, 0.42, 0.72, 1.0][step as usize] * grown,
        )
    };
    let mut lines: Vec<Vec<P>> = (0..RAYS).map(|i| (0..4).map(|step| ray(i, step)).collect()).collect();
    // two arcs between them, neither quite round
    lines.push((0..5).map(|i| ray(i, 1)).collect());
    lines.push((3..8).map(|i| ray(i, 2)).collect());
    for pts in &lines {
        for (by, wide, col) in [(0.05, 0.045, WHITE), (0.0, 0.032, mix(INK, VIOLET, 0.3))] {
            let line: Vec<(P, f64)> = pts.iter().map(|p| ((p.0 + by, p.1 + by), wide * left)).collect();
            fx.band(MID + 0.4, line, col, 0.0, false, 1.0);
        }
    }
}
