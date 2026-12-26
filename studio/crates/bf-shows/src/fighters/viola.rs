//! VIOLA's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Counting rests (straight, sticky): goes off after a rest.
//! - LV2, DOUBLE STOP (2 shots): two strings at once: two bows side by side.
//! - LV3, MELODY AT LAST (many shots): at last the tune: four notes, one a beat.
//! - LOW, VIOLA JOKE (crash): the punchline: a giant viola drops on one ball.
//!
//! Everybody makes viola jokes, so it makes its own, with a straight face and the timing of a clock: nothing hurries, and
//! the laugh comes on the beat. What is drawn:
//!
//! - Ordinary: a clock hops from its own head onto the enemy's, holds on, tick, tock, prints a rest for every beat they both
//!   wait, and ticks faster; then it goes off. Three clocks take turns: a wooden metronome (its front falls off, and a brass
//!   weight on a spring hangs over the page and strikes), a cuckoo clock with its two weights left and right of the ball (the
//!   cuckoo calls twice, looks at the ball and pecks), and a round alarm clock (it rings, hops up and comes down on the ball).
//! - DOUBLE STOP: two bows are a pair of chopsticks, which pick the enemy up, dunk it in a saucer of ink and put it back very
//!   neatly.
//! - MELODY AT LAST: it has the tune at last, and it is a music box. The place on its pin is empty; so the enemy is put on it,
//!   in a tutu, and turns a pirouette on each of the first three notes. On the fourth the lid falls on its head. If the enemy
//!   is gone the tutu goes on turning alone, and the box shuts on it, a corner looking out.
//! - VIOLA JOKE: it shuts the enemy up in a viola case, and when that opens again the enemy is a viola, and all the notes of
//!   the page laugh.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, BRASS_LO, Col, Fx, Given, Hit, INK, LOW, MID, Place, Pose, SILVER, Show, Strike, Tool, WHITE,
    Wear, Worn, hex, jolt, mix, thud, up,
};

use super::violin::{Bow, bow, quaver};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(counting_rests).hit(CLAMP),
    lv2: Act::new(double_stop).marks(tidy).hit(NIP),
    lv3: Act::new(melody_at_last).marks(danced).hit(PLINK),
    low: Act::new(viola_joke).marks(packed).hit(SLAM),
    wears: Some(ticking),
};

/// Four brass feet that take hold of a ball.
const CLAMP: Hit = Hit {
    star: 0.45,
    chips: 0.4,
    dust: 0.0,
    ..Hit::FULL
};

/// Two sticks that pick something up, and a dip in the ink.
const NIP: Hit = Hit {
    star: 0.0,
    chips: 0.3,
    dust: 0.0,
    jolt: 0.0,
    ..Hit::FULL
};

/// A tooth of a golden comb that rings; the show turns the ball itself.
const PLINK: Hit = Hit {
    star: 0.8,
    chips: 0.3,
    dust: 0.0,
    jolt: 0.0,
    ..Hit::FULL
};

/// A lid that shuts: its own dust is all there is to see.
const SLAM: Hit = Hit {
    star: 0.0,
    jolt: 0.0,
    ..Hit::FULL
};

/// Its teal, deep and bright; its varnish, and where the lamp falls on that; the cream of its paper and silk.
const TEAL: Col = hex(0x24c8b0);
const TEAL_LO: Col = hex(0x14786c);
const TEAL_HI: Col = hex(0x9ff0e2);
const VARNISH: Col = hex(0x7a3420);
const VARNISH_HI: Col = hex(0xa8502c);
const CREAM: Col = hex(0xfff4d6);
/// The black leather of its case.
const LEATHER: Col = hex(0x3c3448);
const LEATHER_HI: Col = hex(0x64587a);
/// Printer's ink, wet.
const WET: Col = hex(0x2c2340);
const BLUSH: Col = hex(0xff7896);

// ---- Counting rests: a metronome on your head

/// How high over a ball's middle its feet stand, how big it is, and the beat it hops off its own ball.
const HEAD: f64 = 0.86;
const BIG: f64 = 1.12;
const HOPS: f64 = -1.45;

/// How it stands: the angle of its arm (0 upright, above 0 to the right), how far its claws are shut, how far its key is
/// turned, and whether its front is still on.
#[derive(Clone, Copy)]
struct Metronome {
    /// Which of the three clocks it is: 0 a metronome, 1 a cuckoo clock, 2 an alarm clock.
    kind: usize,
    arm: f64,
    claws: f64,
    key: f64,
    front: bool,
}

/// How far aslant it stands on the ball at `at` (radians): in the top row it leans over to the page's middle, or its head
/// would be off the page.
fn lean(at: P) -> f64 {
    const MIDDLE: f64 = 16.4;
    1.3 * (1.0 - eio(seg(at.1, 4.2, 5.6))) * if at.0 < MIDDLE { 1.0 } else { -1.0 }
}

/// The page point `x` to the right of the ball at `at` and `y` over its middle, as the metronome on it stands.
fn over(at: P, x: f64, y: f64) -> P {
    let l = lean(at);
    (at.0 + x * cos(l) + y * sin(l), at.1 + x * sin(l) - y * cos(l))
}

/// The angle of the arm at the beat `b`: at the end of its swing on every beat.
fn swing(b: f64) -> f64 {
    0.74 * cos(PI * b)
}

/// The metronome with the middle of its foot at `place`: a varnished pyramid with a pale face, a teal key, brass feet that
/// hold on to what it stands on, and the steel arm with its brass weight.
fn metronome(fx: &mut Fx, place: Place, m: Metronome) {
    match m.kind {
        1 => return cuckoo_clock(fx, place, m),
        2 => return alarm_clock(fx, place, m, 0.0),
        _ => {}
    }
    let mut t = Tool::new(place);
    let open = 1.0 - m.claws;
    for side in [-1.0, 1.0] {
        let claw = [
            (0.78, 0.16),
            (1.02 + 0.22 * open, -0.22),
            (1.08 + 0.34 * open, -0.7),
            (0.95 + 0.42 * open, -1.02),
        ];
        let claw = claw.map(|(x, y)| (side * x, y));
        t.taper(&smooth(&claw, 4), 0.21, 0.17, VARNISH_HI);
        t.dot((side * claw[3].0.abs(), claw[3].1), 0.2, VARNISH);
    }
    // the key at its side
    let lobe = 0.3 * cos(m.key).abs().max(0.3);
    t.taper(&[(0.7, 1.0), (1.3, 1.0)], 0.09, 0.09, BRASS).metal();
    t.oval((1.42, 1.0 + lobe), 0.17, lobe, TEAL)
        .oval((1.42, 1.0 - lobe), 0.17, lobe, TEAL);
    t.slab(&[(-0.98, 0.2), (0.98, 0.2), (0.46, 2.6), (-0.46, 2.6)], VARNISH);
    t.bar(-1.12, -0.05, 1.12, 0.34, VARNISH_HI);
    t.slab(&[(-0.5, 2.52), (0.5, 2.52), (0.26, 2.92), (-0.26, 2.92)], VARNISH_HI);
    if m.front {
        t.slab(&FACE, CREAM).flat();
        scale(&mut t, 0.0);
    } else {
        t.slab(&FACE, INK).flat();
        t.dot((-0.18, 0.86), 0.34, BRASS)
            .metal()
            .dot((-0.18, 0.86), 0.12, BRASS_LO)
            .flat();
        t.dot((0.16, 1.62), 0.24, BRASS).metal();
    }
    let foot = (0.0, 0.58);
    let at = |d: f64| (foot.0 + d * sin(m.arm), foot.1 + d * cos(m.arm));
    let weight = |d: f64, w: f64| {
        let p = at(d);
        (p.0 + w * cos(m.arm), p.1 - w * sin(m.arm))
    };
    t.taper(&[at(0.0), at(2.75)], 0.09, 0.08, SILVER).metal();
    t.slab(
        &[
            weight(1.6, -0.28),
            weight(1.6, 0.28),
            weight(2.16, 0.4),
            weight(2.16, -0.4),
        ],
        BRASS,
    )
    .metal();
    t.dot(foot, 0.17, BRASS).metal();
    fx.tool(t);
}

/// A white dial round `c`, `r` out: four strokes, and its two hands, `turned` round by now.
fn dial(t: &mut Tool, c: P, r: f64, turned: f64) {
    t.dot(c, r, hex(0xfffaf0)).flat();
    for i in 0..4 {
        let a = f64::from(i) * PI / 2.0;
        t.taper(
            &[polar(c, a, 0.72 * r), polar(c, a, 0.9 * r)],
            0.075 * r,
            0.075 * r,
            TEAL_LO,
        )
        .flat();
    }
    for (a, long, w) in [
        (PI / 2.0 - turned, 0.72, 0.075),
        (PI / 2.0 + 0.9 - turned / 12.0, 0.48, 0.11),
    ] {
        t.taper(
            &[polar(c, a + PI, 0.12 * r), polar(c, a, long * r)],
            w * r,
            0.7 * w * r,
            INK,
        )
        .flat();
    }
    t.dot(c, 0.11 * r, BLUSH).flat();
}

/// The cuckoo clock with the middle of its foot at `place`: a pale little house under a teal roof, a white dial, a door in its
/// gable, and its two brass pine cones hang left and right of the ball it stands on, one up as the other goes down.
fn cuckoo_clock(fx: &mut Fx, place: Place, m: Metronome) {
    let mut t = Tool::new(place);
    let pale = hex(0xf7dfb4);
    for side in [-1.0, 1.0] {
        let y = -1.05 + 0.45 * side * m.arm / 0.74 + 0.75 * (1.0 - m.claws);
        let x = side * (1.36 + 0.3 * (1.0 - m.claws));
        t.taper(&[(side * 1.05, 0.45), (x, y + 0.45)], 0.06, 0.06, SILVER);
        t.oval((x, y), 0.34, 0.56, BRASS).metal();
        for i in 0..3 {
            let v = y + 0.26 - 0.26 * f64::from(i);
            t.taper(
                &[(x - 0.26, v + 0.08), (x, v - 0.06), (x + 0.26, v + 0.08)],
                0.045,
                0.045,
                BRASS_LO,
            )
            .flat();
        }
    }
    t.slab(
        &[(-1.12, 0.06), (1.12, 0.06), (1.12, 1.6), (0.0, 2.72), (-1.12, 1.6)],
        pale,
    );
    t.bar(-1.3, -0.1, 1.3, 0.22, VARNISH_HI);
    dial(&mut t, (0.0, 0.94), 0.62, m.key);
    // the door in its gable: two shutters, and it is dark behind them
    let open = f64::from(!m.front);
    t.slab(
        &[(-0.3, 1.62), (0.3, 1.62), (0.3, 2.12), (0.0, 2.36), (-0.3, 2.12)],
        INK,
    )
    .flat();
    for side in [-1.0, 1.0] {
        let x = side * lerp(0.02, 0.32, open);
        let to = side * lerp(0.3, 0.62, open);
        t.slab(&[(x, 1.62), (to, 1.62), (to, 2.12), (x, lerp(2.34, 2.12, open))], TEAL);
    }
    for side in [-1.0, 1.0] {
        t.taper(&[(0.0, 2.92), (side * 0.8, 2.12), (side * 1.62, 1.3)], 0.24, 0.2, TEAL);
        t.taper(
            &[(side * 0.12, 3.0), (side * 0.8, 2.32), (side * 1.55, 1.56)],
            0.08,
            0.06,
            TEAL_HI,
        )
        .flat();
    }
    t.dot((0.0, 3.02), 0.26, BLUSH);
    fx.tool(t);
}

/// The alarm clock with its feet at `place`: round and teal, a white dial, two brass bells with a hammer between them, which
/// come off in the end, `loose`.
fn alarm_clock(fx: &mut Fx, place: Place, m: Metronome, loose: f64) {
    let c = (0.0, 1.2);
    let mut t = Tool::new(place);
    let open = 1.0 - m.claws;
    for side in [-1.0, 1.0] {
        t.taper(
            &[
                (side * 0.6, 0.45),
                (side * (0.98 + 0.25 * open), -0.2),
                (side * (1.1 + 0.35 * open), -0.62),
            ],
            0.18,
            0.15,
            BRASS,
        )
        .metal();
    }
    // the bells on their stalks, and the hammer that goes from one to the other
    for side in [-1.0, 1.0] {
        let struck = (side * m.arm / 0.6).max(0.0);
        let at = (
            side * (0.92 + 0.1 * struck + 2.4 * loose),
            2.62 + 0.05 * struck + 1.6 * loose - 2.8 * loose * loose,
        );
        let turned = -side * (0.55 + 0.14 * struck + 2.0 * loose);
        let (x, y) = (cos(turned), sin(turned));
        let q = |p: P| (at.0 + p.0 * x - p.1 * y, at.1 + p.0 * y + p.1 * x);
        if loose <= 0.0 {
            t.taper(&[(side * 0.55, 1.9), at], 0.13, 0.13, SILVER).metal();
        }
        let dome: Vec<P> = (0..=12)
            .map(|i| PI * f64::from(i) / 12.0)
            .map(|a| q((0.78 * cos(a), 0.74 * sin(a) - 0.1)))
            .collect();
        t.slab(&dome, BRASS).metal();
        t.taper(&[q((-0.8, -0.1)), q((0.8, -0.1))], 0.11, 0.11, BRASS_HI);
        t.dot(q((0.0, 0.76)), 0.15, BRASS_LO);
    }
    let head = (0.42 * m.arm / 0.6, 3.16);
    t.taper(&[(0.0, 2.1), head], 0.08, 0.08, SILVER).metal();
    t.dot(head, 0.24, BLUSH);
    t.dot(c, 1.3, TEAL);
    t.dot(c, 1.06, TEAL_LO).flat();
    dial(&mut t, c, 0.98, m.key);
    fx.tool(t);
}

/// Its face, which falls off in the end.
const FACE: [P; 4] = [(-0.72, 0.44), (0.72, 0.44), (0.36, 2.4), (-0.36, 2.4)];

/// The scale on its face, `y0` up.
fn scale(t: &mut Tool, y0: f64) {
    for i in 0..6 {
        let y = y0 + 0.95 + 0.24 * f64::from(i);
        t.bar(-0.24, y, 0.24, y + 0.06, TEAL_LO).flat();
    }
}

/// The sign for a beat of silence, `h` high round `c`; `up` is 1 where y runs up, -1 on the paper. Its zigzag and its
/// hook, each with how thick it starts and ends.
fn rest(c: P, h: f64, up: f64) -> [(Vec<P>, f64, f64); 3] {
    let at = |pts: &[P]| -> Vec<P> { pts.iter().map(|(x, y)| (c.0 + x * h, c.1 + y * h * up)).collect() };
    [
        (at(&[(-0.13, 0.5), (0.14, 0.2)]), 0.03 * h, 0.09 * h),
        (at(&[(0.14, 0.2), (-0.1, 0.0), (0.16, -0.24)]), 0.12 * h, 0.05 * h),
        (
            at(&[(0.16, -0.24), (-0.12, -0.18), (-0.14, -0.34), (0.04, -0.5)]),
            0.05 * h,
            0.09 * h,
        ),
    ]
}

/// Where the rest of the beat `i` is printed under the ball at `c`: four in a neat row.
fn rest_at(c: P, i: usize) -> P {
    (c.0 + 0.72 * (i as f64 - 1.5), c.1 + 1.85)
}

/// The rests it has counted under the ball at `c`, `b` beats after the first: each stamped on its beat.
fn counted(fx: &mut Fx, c: P, b: f64, n: usize) {
    for i in 0..n {
        let since = b - i as f64;
        if since < 0.0 {
            break;
        }
        let size = 1.2 * lerp(1.6, 1.0, eo(seg(since, 0.0, 0.2)));
        let mut pen = fx.paper();
        for (pts, w0, w1) in rest(rest_at(c, i), size, -1.0) {
            pen.stroke(&pts, 2.0 * w0, 2.0 * w1, WET, 1.0);
        }
    }
}

/// The same `gone` seconds after they are done with: they come off the paper and are blown away.
fn blown(fx: &mut Fx, c: P, gone: f64, n: usize, seed: u64) {
    let left = 1.0 - ei(seg(gone, 0.3, 0.8));
    if left <= 0.05 {
        return;
    }
    for i in 0..n {
        let u = eo(seg(gone, 0.0, 0.8));
        let at = rest_at(c, i);
        let at = off(at, angle(c, at) + 0.3 * rnd2(seed, i as u64), 2.6 * u, 0.0);
        let spun = 5.0 * rnd2(seed, 9 + i as u64) * u;
        let mut t = Tool::new(Place::facing(up(at, LOW + 2.6 * bump(u)), spun).scaled(left, left));
        for (pts, w0, w1) in rest((0.0, 0.0), 1.15, 1.0) {
            t.taper(&pts, w0, w1, WET);
        }
        fx.tool(t);
    }
}

/// The sound of a tick on the ball at `at`: two short curves beside the arm's end, `since` seconds after it.
fn tick(fx: &mut Fx, at: P, arm: f64, since: f64) {
    let k = fade(since, 0.22);
    if k > 0.0 {
        let c = up(over(at, 0.0, HEAD + 0.7), MID + 1.0);
        let a = lean(at) - PI / 2.0 + 1.15 * arm.signum();
        for i in 0..2 {
            let r = 2.7 + 0.5 * f64::from(i) + 0.4 * (1.0 - k);
            fx.arc3(c, r, a - 0.22, a + 0.22, 0.14, TEAL_HI, k);
        }
    }
}

fn counting_rests(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let d = s.dir();
    let kind = s.nth % 3;
    let stuck = s.given.iter().find(|g| g.what == Wear::Left);
    let from = over(s.me, 0.0, HEAD);
    let to = stuck.map_or_else(|| shot.at(1.0).0, |g| over(g.at, 0.0, HEAD));
    let key = 5.0 * s.on(-4.0, -3.4) * TAU;
    if s.b < HOPS {
        // on its own head first: it counts three of its own rests, as it has done all its life
        let grown = BIG * pop(s.on(-4.0, -3.6));
        if grown > 0.05 {
            let duck = eio(s.on(-1.8, HOPS));
            let place = Place::facing(up(from, MID + 0.8), lean(s.me))
                .scaled(grown * (1.0 + 0.16 * duck), grown * (1.0 - 0.26 * duck));
            let m = Metronome {
                kind,
                arm: swing(s.b),
                claws: 1.0 - duck,
                key,
                front: true,
            };
            metronome(fx, place, m);
        }
        counted(fx, s.me, s.b + 4.0, 3);
        tick(fx, s.me, swing(s.b.round()), s.since(s.b.floor()));
        fx.pose(
            s.who,
            Pose {
                roll: 13.0 * swing(s.b),
                ..Pose::REST
            },
        );
        return;
    }
    blown(fx, s.me, s.since(HOPS), 3, s.seed);
    if s.b < 0.0 {
        let u = s.on(HOPS, 0.0);
        let at = along(from, to, u);
        let h = MID + 0.8 + 3.4 * bump(u);
        let leans = lerp(lean(s.me), stuck.map_or(0.0, |g| lean(g.at)), u);
        let spun = leans + d * TAU * eio(seg(u, 0.05, 0.9));
        let mid = polar(at, spun - PI / 2.0, -1.3 * bump(u));
        let m = Metronome {
            kind,
            arm: swing(s.b),
            claws: 1.0 - bump(u),
            key: 0.0,
            front: true,
        };
        metronome(fx, Place::facing(up(mid, h), spun).scaled(BIG, BIG), m);
        return;
    }
    if let Some(g) = stuck {
        waits(fx, s, g);
    } else {
        // nobody there: it counts its rests all the same, and falls over
        let falls = ei(s.on(2.6, 3.0));
        let left = 1.0 - ei(s.on(3.6, 4.1));
        if left > 0.05 {
            let bounce = 0.12 * ring(s.since(3.0), 4.0, 0.4);
            let place = Place::facing(up(to, MID + 0.5), d * (1.5 * falls - bounce)).scaled(BIG * left, BIG * left);
            metronome(
                fx,
                place,
                Metronome {
                    kind,
                    arm: swing(s.b) * (1.0 - falls),
                    claws: 0.0,
                    key: 0.0,
                    front: true,
                },
            );
        }
        let row = (to.0, to.1 - 0.6);
        if s.b < 3.4 {
            counted(fx, row, s.b, 3);
        } else {
            blown(fx, row, s.since(3.4), 3, s.seed);
        }
    }
}

/// The beats after the metronome is put on: from the first it ticks twice as fast; on the next its front falls off; by the
/// third what was in it has come all the way out.
const HURRIES: f64 = 2.0;
const DING: f64 = 3.0;
const OUT: f64 = 3.3;

/// On which side of the ball at `at` there is room for what comes out: down the page where it leans over, else away from where
/// the numbers stand.
fn room(at: P) -> f64 {
    let leans = lean(at);
    if leans.abs() > 0.1 {
        leans.signum()
    } else if at.0 > 4.6 {
        -1.0
    } else {
        1.0
    }
}

/// What the enemy wears until it goes off: tick, tock, and it nods along, three rests long, the last of them twice as fast.
/// Ding: the front falls off, and what comes out of it stands over the bare page beside the ball for a beat, for all to see,
/// before it strikes: a brass weight on a spring, a cuckoo, or two bells, for it is an alarm clock, in turn.
fn waits(fx: &mut Fx, s: &Strike, g: &Given) {
    let b = g.age / s.beat;
    let foot = over(g.at, 0.0, HEAD);
    let leans = lean(g.at);
    let side = room(g.at);
    let kind = s.nth % 3;
    let ding = g.age - DING * s.beat;
    // (it goes with the ball if that is gone before it goes off)
    if g.ended.is_some() && b < 3.9 {
        return;
    }
    let struck = g.age - 4.0 * s.beat;
    let arm = if b < HURRIES {
        swing(b)
    } else {
        lerp(swing(2.0 * b), 0.0, eio(seg(b, DING - 0.1, DING + 0.1)))
    };
    let clamp = fade(g.age, 0.22) + 0.6 * ring(ding, 7.0, 0.3);
    if struck < 0.0 {
        counted(fx, g.at, b, 3);
    } else {
        blown(fx, g.at, struck, 3, s.seed);
    }
    let out = seg(b, DING, OUT);
    let rattle = if kind == 2 {
        seg(b, DING + 0.1, DING + 0.3) * (1.0 - seg(b, 4.05, 4.2))
    } else {
        0.0
    };
    // the alarm clock hops higher and higher on the head it stands on, and comes down on it
    let jump = if kind == 2 {
        1.2 * bump(seg(b, 3.5, 4.0)) + 0.35 * rattle * sin(TAU * 4.0 * b).abs()
    } else {
        0.0
    };
    // (its arm is the hammer then)
    let arm = if kind == 2 && ding > 0.0 {
        0.6 * sin(TAU * 7.0 * g.age) * rattle
    } else {
        arm
    };
    let ducks = if ding > 0.0 && struck < 0.0 { 0.12 * out } else { 0.0 };
    fx.pose(
        g.ball,
        Pose {
            off: (0.09 * rattle * sin(s.t * 95.0), 0.0),
            roll: 15.0 * arm * (1.0 - rattle) - 16.0 * side * f64::from(kind != 2) * out * (1.0 - seg(b, 3.9, 4.0)),
            size: 1.0 - ducks,
            ..Pose::REST
        },
    );
    let at = over(g.at, 0.1 * rattle * sin(s.t * 95.0), HEAD + jump);
    let roll = leans + 0.07 * arm * (1.0 - rattle) + 0.13 * rattle * sin(s.t * 80.0);
    let place =
        Place::facing(up(at, MID + 0.8 + jump), roll).scaled(BIG * (1.0 + 0.12 * clamp), BIG * (1.0 - 0.2 * clamp));
    // (once it has gone off what is left of it is worn: [`ticking`])
    if g.ended.is_none() {
        // (a clock's hands go on with the beats, and round and round as it hurries)
        let hands = 0.5 * b + 5.0 * (b - HURRIES).max(0.0);
        metronome(
            fx,
            place,
            Metronome {
                kind,
                arm,
                claws: 1.0 - jump.min(1.0),
                key: if kind > 0 {
                    hands
                } else if ding > 0.0 {
                    9.0 * ding
                } else {
                    0.0
                },
                front: ding < 0.0,
            },
        );
    }
    if ding < 0.0 {
        let (beat, hurried) = if b < HURRIES {
            (b - b.floor(), arm)
        } else {
            ((2.0 * b).fract() / 2.0, arm)
        };
        tick(fx, g.at, hurried, beat * s.beat);
        return;
    }
    if kind == 0 {
        face(fx, foot, if leans.abs() > 0.1 { -leans.signum() } else { side }, ding);
    }
    let from = over(g.at, 0.0, HEAD + if kind == 1 { 2.05 } else { 1.3 } + jump);
    // over the bare page beside the ball it stands, and strikes on four; after that it goes back in
    let beside = over(g.at, 3.3 * side, HEAD + 1.0);
    let nod = 0.3 * sin(TAU * 2.0 * b) * seg(b, OUT, OUT + 0.1);
    let hangs = (beside.0, beside.1 + nod);
    let hits = over(g.at, 0.55 * side, 0.75);
    let back = seg(struck, 0.12 * s.beat, 0.75 * s.beat);
    match kind {
        0 => {
            let q = along(from, hangs, pop(out));
            let q = along(q, hits, ei(seg(b, 3.82, 4.0)));
            let bounces = 0.35 * bump(seg(struck, 0.0, 0.4 * s.beat));
            let q = along(along(q, hangs, bounces), from, ei(back));
            spring(fx, from, q, 1.0 - 0.9 * ei(back));
        }
        1 => {
            // cuckoo, cuckoo: it opens its beak on the eighths, looks at the ball, and pecks
            let u = pop(out) * (1.0 - ei(seg(b, 3.84, 4.0)));
            let q = along(along(from, hits, 0.42), hangs, u);
            let q = along(q, from, ei(back));
            let calls = bump(seg(b, 3.3, 3.5)) + bump(seg(b, 3.55, 3.75));
            let to = angle(
                q,
                if b < 3.72 {
                    off(q, 0.0, side, -0.1)
                } else {
                    over(g.at, 0.0, 0.3)
                },
            );
            cuckoo(fx, from, q, to, calls, 1.0 - 0.9 * ei(back));
        }
        _ => {
            if rattle > 0.1 {
                for i in 0..3 {
                    let own = (3.0 * s.t + f64::from(i) / 3.0).fract();
                    for on in [-1.0, 1.0] {
                        let c = place.point((1.5 * on, 2.7));
                        let a = leans - PI / 2.0 + 1.05 * on;
                        fx.arc3(
                            up(c, MID + 1.0),
                            1.2 + 1.1 * own,
                            a - 0.5,
                            a + 0.5,
                            0.17 * (1.0 - own),
                            TEAL_HI,
                            rattle,
                        );
                    }
                }
            }
        }
    }
    if struck >= 0.0 {
        fx.star(up(hits, MID + 0.6), 1.7, BRASS_HI, struck, s.seed + 5);
        fx.chips(up(from, MID + 1.0), None, struck, 0.7, 7, 6.0, BRASS, s.seed);
    }
}

/// Where the metronome lies once it has toppled off the ball at `at`: its foot.
fn toppled(at: P, side: f64) -> P {
    let foot = over(at, 0.0, HEAD);
    (foot.0 + 2.0 * side, foot.1 + 1.6)
}

/// What is left of it when it has gone off: empty, it topples off the ball, lies there, and is put away.
fn ticking(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    // (until it goes off the act draws it, which knows what is in it)
    let Some(gone) = w.ended.filter(|_| w.b >= 3.9) else {
        return;
    };
    let falls = ei(seg(gone, 0.3 * w.beat, 1.4 * w.beat));
    let left = 1.0 - ei(seg(gone, 0.85, 1.15));
    if left <= 0.05 {
        return;
    }
    let side = room(w.at);
    let at = along(over(w.at, 0.0, HEAD), toppled(w.at, side), falls);
    let bounce = 0.12 * ring(gone - 1.4 * w.beat, 4.0, 0.4);
    let roll = lean(w.at) - side * (1.5 * falls - bounce);
    let place = Place::facing(up(at, MID + 0.8), roll).scaled(BIG * left, BIG * left);
    let still = Metronome {
        kind: w.nth % 3,
        arm: 0.4 * sin(14.0 * gone) * fade(gone, 1.1),
        claws: 1.0,
        key: 9.0,
        front: false,
    };
    if still.kind == 2 {
        alarm_clock(fx, place, still, eo(seg(gone, 0.0, 0.5 * w.beat)));
    } else {
        metronome(fx, place, still);
    }
}

/// Its front, `since` seconds after it fell off: it comes at the viewer, turning over.
fn face(fx: &mut Fx, foot: P, side: f64, since: f64) {
    let u = seg(since, 0.0, 0.7);
    if since < 0.0 || u >= 1.0 {
        return;
    }
    let at = (foot.0 - side * 4.6 * eo(u), foot.1 - 1.3 + 2.8 * u * u);
    let k = BIG * (1.0 - ei(seg(u, 0.5, 1.0)));
    let mut t = Tool::new(Place::facing(up(at, MID + 1.4 + 3.4 * bump(u)), -side * 8.0 * u).scaled(k, k));
    t.slab(&FACE.map(|(x, y)| (x, y - 1.4)), CREAM);
    scale(&mut t, -1.4);
    fx.tool(t);
}

/// A coil from `p` to `q` with a brass weight at its end, `k` of its size.
fn spring(fx: &mut Fx, p: P, q: P, k: f64) {
    const COILS: f64 = 7.0;
    let (way, far) = (angle(p, q), dist(p, q));
    let coil: Vec<P> = (0..=84)
        .map(|i| {
            let v = f64::from(i) / 84.0;
            let a = TAU * COILS * v;
            off(p, way, far * v + 0.14 * sin(a), 0.42 * k * cos(a))
        })
        .collect();
    let mut t = Tool::new(Place::page(MID + 1.2));
    t.taper(&coil, 0.11, 0.11, WHITE).metal();
    t.dot(q, 1.12 * k, BRASS).metal();
    t.dot(q, 0.62 * k, BRASS_LO).flat().dot(q, 0.5 * k, BRASS_HI).flat();
    t.oval((q.0 - 0.42 * k, q.1 - 0.5 * k), 0.26 * k, 0.17 * k, WHITE)
        .flat();
    fx.tool(t);
}

/// A cuckoo at the end of a wooden slide out of `p`, its middle at `q`, looking at the angle `way`, its beak open by `calls`:
/// white, with teal wings.
fn cuckoo(fx: &mut Fx, p: P, q: P, way: f64, calls: f64, k: f64) {
    let mut t = Tool::new(Place::page(MID + 1.1));
    t.taper(&[p, q], 0.2 * k, 0.2 * k, VARNISH_HI);
    fx.tool(t);
    let h = MID + 1.3;
    let mut t = Tool::new(Place::along(up(q, h), way).scaled(k, k));
    let gape = 0.34 * calls.min(1.0);
    // its tail, its beak, its body, its head
    t.slab(
        &[
            (-0.8, 0.1),
            (-2.1, 0.75),
            (-2.25, 0.3),
            (-1.95, 0.1),
            (-2.1, -0.15),
            (-0.8, -0.35),
        ],
        TEAL,
    );
    t.slab(&[(1.05, 0.62), (2.05, 0.42 + 1.2 * gape), (1.0, 0.3)], BEAK);
    t.slab(&[(1.05, 0.36), (1.95, 0.3 - 1.2 * gape), (0.95, 0.06)], BEAK);
    t.oval((-0.1, -0.1), 1.12, 0.82, CREAM);
    t.dot((0.72, 0.42), 0.62, CREAM);
    // a tuft, an eye, a wing that flaps as it calls
    for (x, y) in [(0.3, 1.35), (0.62, 1.5), (0.92, 1.3)] {
        t.taper(&[(0.7, 0.9), (x, y)], 0.12, 0.05, TEAL);
    }
    t.dot((0.86, 0.56), 0.17, INK)
        .flat()
        .dot((0.91, 0.62), 0.06, WHITE)
        .flat();
    let lift = 0.9 * calls.min(1.0);
    t.slab(
        &smooth(
            &[
                (0.25, 0.1),
                (-0.35, 0.35 + lift),
                (-1.15, 0.2 + 1.3 * lift),
                (-0.75, -0.35),
                (0.0, -0.45),
                (0.25, 0.1),
            ],
            4,
        ),
        TEAL,
    );
    fx.tool(t);
}

/// The yellow of a beak.
const BEAK: Col = hex(0xffb42e);

// ---- DOUBLE STOP: a pair of chopsticks

/// How long the sticks are; how far off a ball's middle they touch it; the beat they are over it.
const STICKS: f64 = 6.6;
const TOUCH: f64 = 1.16;
const OVER: f64 = -0.5;

/// How the sticks are held: the point between their tips, the way they point, how far apart the tips are and how high
/// over the page.
#[derive(Clone, Copy)]
struct Held {
    at: P,
    way: f64,
    open: f64,
    h: f64,
}

fn double_stop(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let line = angle(s.me, shot.at(1.0).0);
    // (they come in aslant, from the side with more room, and leave the shooter to be seen)
    let slant = if (s.me.1 < s.page.1 / 2.0) == (s.dir() > 0.0) {
        -0.42
    } else {
        0.42
    };
    let way = line + slant;
    let held = s.blows.iter().find(|b| b.slot == 0);
    let c = held.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let ball = held.filter(|b| !b.popped).map(|b| b.ball);
    let dips = held.is_some();
    let lost = held.is_some_and(|b| s.blows.iter().any(|o| o.ball == b.ball && o.popped && o.landed()));
    // where they are
    let hungry = off(s.me, line, 2.9, 0.0);
    let comes = eio(s.on(-1.9, OVER));
    let click = |b: f64| bump(s.on(b - 0.14, b + 0.14));
    let clicks = click(-3.5) + click(-3.25) + click(-2.5) + click(-2.25);
    let mut at = Held {
        at: along(hungry, c, comes),
        way: lerp(line, way, comes),
        open: lerp(lerp(0.75, 0.16, clicks.min(1.0)), 1.7, s.on(-1.6, -0.6)),
        h: MID + 0.9 + 1.4 * bump(comes),
    };
    let shut = ei(s.on(OVER + 0.2, 0.0));
    let nip = 0.24 * fade(s.since(0.0), 0.5) * f64::from(s.b >= 0.0);
    let lifted = lift(s.b);
    let shake = 0.3 * sin(TAU * 2.0 * (s.b - 1.5)) * bump(s.on(1.45, 2.05));
    let lets = eo(s.on(2.45, 2.65));
    if dips {
        at.open = lerp(at.open, TOUCH - nip, shut) + 0.7 * lets;
        at.h += lifted;
        at.at = off(at.at, way, 0.0, shake);
        if lost {
            // where is it? click? click-click?
            at.open *= 1.0 - 0.85 * (bump(s.on(1.55, 1.85)) + bump(s.on(2.0, 2.2)) + bump(s.on(2.2, 2.4)));
        }
    } else {
        // nothing to pick up: click? click-click?
        at.open = lerp(at.open, 0.16, shut) + 0.5 * (bump(s.on(0.4, 0.8)) + bump(s.on(0.9, 1.2)));
    }
    if dips {
        saucer_comes(fx, s, c, way);
    }
    if let Some(ball) = ball.filter(|_| s.b >= 0.0) {
        let up_ = lifted * (1.0 - s.on(2.3, 2.45));
        fx.pose(
            ball,
            Pose {
                off: (shake * cos(way + PI / 2.0), shake * sin(way + PI / 2.0)),
                lift: up_,
                squash: -0.9 * nip,
                way: way + PI / 2.0,
                roll: 40.0 * shake + 7.0 * sin(9.0 * s.age) * lifted / 2.6,
                white: 0.9 * fade(s.now, 0.12),
                ..Pose::REST
            },
        );
        if s.b > 0.98 && !lost {
            let c = off(c, way, 0.0, shake);
            dipped(fx, s, c, MID + 0.3 + up_);
        }
    }
    // laid down side by side, straight, and then they go home
    let laid = eio(s.on(2.65, 3.1));
    let side = if slant > 0.0 { -1.0 } else { 1.0 };
    let beside = off(c, way, -0.4, 2.1 * side);
    at.at = along(at.at, if dips { beside } else { at.at }, laid);
    at.open = lerp(at.open, 0.3, laid);
    at.h = lerp(at.h, MID + 0.2, laid);
    let home = ei(s.on(3.5, 4.1));
    at.at = along(at.at, s.me, home);
    sticks(
        fx,
        at,
        pop(s.on(-4.0, -3.7)) * (1.0 - home),
        0.3 + 0.2 * clicks.min(1.0),
    );
    bib(fx, s.me, pop(s.on(-3.9, -3.6)) * (1.0 - ei(s.on(3.7, 4.2))));
    if (OVER..0.0).contains(&s.b) {
        return;
    }
    // the dunk
    let dunk = s.since(1.0);
    if dips && dunk > -0.02 {
        let dunk = s.now - s.beat;
        fx.crown(up(c, LOW + 0.3), 4.0, seg(dunk, -0.03, 0.44), TEAL_LO, s.seed);
        fx.crown(up(c, LOW + 0.35), 3.6, seg(dunk, -0.03, 0.42), WET, s.seed);
        fx.splash(up(c, 1.6), None, dunk.max(0.0), 0.9, 12, 9.0, WET, s.seed + 1);
    }
}

/// How high the sticks hold the ball at the beat `b`: up at once, a look at it, down into the ink on two and out again.
fn lift(b: f64) -> f64 {
    2.6 * eio(seg(b, 0.12, 0.55)) * (1.0 - ei(seg(b, 0.8, 1.0)))
        + 2.2 * eio(seg(b, 1.16, 1.45)) * (1.0 - eio(seg(b, 2.0, 2.3)))
}

/// The two bows, `k` of their length grown; `spread` is how far apart their ends are held.
fn sticks(fx: &mut Fx, h: Held, k: f64, spread: f64) {
    if k <= 0.05 {
        return;
    }
    for side in [-1.0, 1.0] {
        let tip = off(h.at, h.way, 0.25, side * h.open);
        let end = off(h.at, h.way, 0.25 - STICKS * k, side * spread);
        bow(
            fx,
            up(along(end, tip, 0.5), h.h),
            angle(end, tip),
            Bow {
                long: STICKS * k,
                k: 1.25,
                hair: -side * cos(h.way).signum(),
                bend: 0.0,
                grip: TEAL,
            },
        );
    }
}

/// A white napkin tied round the shooter's neck, `k` of it.
fn bib(fx: &mut Fx, c: P, k: f64) {
    if k <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up((c.0, c.1 + 0.1), MID + 0.2), 0.0).scaled(k, k));
    for side in [-1.0, 1.0] {
        t.slab(&[(0.86 * side, 0.12), (1.5 * side, 0.52), (1.42 * side, -0.08)], WHITE);
    }
    let cloth = [
        (-1.0, 0.16),
        (0.0, -0.02),
        (1.0, 0.16),
        (0.86, -0.56),
        (0.46, -0.98),
        (0.0, -1.22),
        (-0.46, -0.98),
        (-0.86, -0.56),
    ];
    t.slab(&cloth, WHITE);
    for y in [-0.36, -0.66] {
        let x = 0.86 - 0.5 * (y + 0.36_f64).abs() - 0.08;
        t.bar(-x, y - 0.05, x, y + 0.05, TEAL).flat();
    }
    t.dot((0.92, 0.12), 0.14, WHITE).dot((-0.92, 0.12), 0.14, WHITE);
    fx.tool(t);
}

/// The saucer of ink: set down beside the ball, pushed under it while it is up in the air, and pulled away again.
fn saucer_comes(fx: &mut Fx, s: &Strike, c: P, way: f64) {
    // it waits where there is most room, away from the sticks
    let room = |a: f64| {
        let p = polar(c, a, 3.9);
        let near = (s.foes.iter().chain(&s.mates))
            .map(|b| dist(b.at, p))
            .filter(|d| *d > 0.0)
            .fold(6.0, f64::min);
        near.min(p.1 + 0.5).min(s.page.1 + 0.5 - p.1)
    };
    let a = [-1.1, 1.1, -0.4, 0.4, -1.7, 1.7].map(|a| way + a);
    let a = a
        .into_iter()
        .fold(a[0], |best, a| if room(a) > room(best) + 0.2 { a } else { best });
    let (waits, far) = (polar(c, a, 3.9), polar(c, a, 13.0));
    let comes = eo(s.on(-1.6, -0.9));
    let under = eio(s.on(0.35, 0.72));
    let away = ei(s.on(1.75, 2.35));
    if comes <= 0.0 || away >= 1.0 {
        return;
    }
    let at = along(along(along(far, waits, comes), c, under), far, away);
    let slosh = 0.12 * sin(s.t * 16.0) * (1.0 - s.on(0.75, 0.95));
    let mut t = Tool::new(Place::facing(up(at, LOW), way));
    t.oval((0.0, 0.0), 2.45, 2.45, CREAM);
    t.oval((0.0, 0.0), 2.2, 2.2, TEAL)
        .flat()
        .oval((0.0, 0.0), 2.0, 2.0, CREAM)
        .flat();
    t.oval((slosh, 0.4 * slosh), 1.62, 1.62, WET).flat();
    t.oval((-0.62 + slosh, 0.7), 0.5, 0.2, mix(WET, WHITE, 0.4)).flat();
    fx.tool(t);
}

/// The ink on the ball at `c`: black up to its waist, dripping, until it is dry.
fn dipped(fx: &mut Fx, s: &Strike, c: P, h: f64) {
    let left = 1.0 - eio(s.on(3.4, 4.2));
    if left <= 0.02 {
        return;
    }
    let waist = lerp(-0.96, 0.06, left);
    let mut t = Tool::new(Place::facing(up(c, h), 0.0));
    let deep = |y: f64| (0.97 * 0.97 - y * y).max(0.0).sqrt();
    let mut pts: Vec<P> = (0..=8)
        .map(|i| {
            let x = lerp(-1.0, 1.0, f64::from(i) / 8.0) * deep(waist);
            (x, waist + 0.07 * sin(4.2 * x + 5.0 * s.t))
        })
        .collect();
    let a = angle((0.0, 0.0), (deep(waist), waist));
    pts.extend((0..=16).map(|i| {
        let round = lerp(a, -PI - a, f64::from(i) / 16.0);
        (0.97 * cos(round), 0.97 * sin(round))
    }));
    t.slab(&pts, WET).flat();
    t.oval((-0.42, waist - 0.3), 0.2, 0.09, mix(WET, WHITE, 0.55)).flat();
    fx.tool(t);
    // it drips while it hangs there
    for i in 0..3 {
        let u = (s.b * 1.7 + 0.37 * f64::from(i)).rem_euclid(1.0);
        if (1.2..3.2).contains(&s.b) {
            let at = (c.0 + 0.5 * (f64::from(i) - 1.0), c.1 + 0.95 + 1.1 * u * u);
            let mut t = Tool::new(Place::page(MID));
            t.dot(at, 0.15 * (1.0 - u), WET);
            fx.tool(t);
        }
    }
}

/// What stays: the ring of the saucer, and beside it the prints of two sticks, straight.
fn tidy(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let k = 0.75 * s.on(1.9, 2.5);
    if k <= 0.02 {
        return;
    }
    let way = angle(s.me, m.at);
    let mut pen = fx.stain();
    pen.ring(m.at, 2.15, 0.26, mix(WET, TEAL_LO, 0.3), 0.55 * k)
        .ring(m.at, 1.7, 0.1, WET, 0.4 * k);
    for y in [2.75, 3.15] {
        pen.line(off(m.at, way, -2.6, y), off(m.at, way, 2.6, y), 0.16, WET, 0.6 * k);
    }
    for i in 0..5u64 {
        let p = polar(m.at, 6.2 * rnd(s.seed, i), 2.6 + 1.4 * rnd(s.seed, 10 + i));
        pen.disc(p, 0.1 + 0.16 * rnd(s.seed, 20 + i), WET, 0.8 * k);
    }
}

// ---- MELODY AT LAST: a music box, and the enemy is its dancer

/// The lacquer of the box, deep; its mirror; the dancer's satin, bright and deep.
const LACQUER: Col = hex(0x1fa392);
const LACQUER_LO: Col = hex(0x0f5f58);
const MIRROR: Col = hex(0x7fb4dc);
const SATIN: Col = hex(0xffa9c8);
const SATIN_LO: Col = hex(0xe0608f);
/// The beats its key is wound on; when its lid springs open; when it sets out for the enemy and when it is there; when
/// the enemy stands on its pin and has its tutu; the note its lid falls shut on; when it is put away.
const WOUND: [f64; 2] = [-3.5, -3.0];
const SPRINGS: f64 = -2.5;
const GOES: [f64; 2] = [-2.0, -1.0];
const DRESSED: f64 = -0.5;
const SHUTS: f64 = 3.0;
const AWAY: [f64; 2] = [3.5, 3.95];
/// How far the box's upper edge is under the middle of the ball that dances on it, how wide and how high the box is, and
/// how high its open lid stands.
const UNDER: f64 = 2.05;
const HALF: f64 = 2.5;
const DEEP: f64 = 1.85;
const LID: f64 = 3.75;
/// How often it turns round at each of its three notes, and how many pleats its tutu has.
const TURNS: [f64; 3] = [1.5, 2.0, 3.0];
const PLEATS: i32 = 12;

/// How far the dancer has turned at the beat `b`, radians: fast at each note, then slower, further every time.
fn pirouette(b: f64) -> f64 {
    (TURNS.iter().enumerate())
        .map(|(i, n)| TAU * n * eo(seg(b, i as f64, i as f64 + 1.0)))
        .sum()
}

/// How the box stands: how far its lid is up (1 open, 0 shut), how far its key is turned, which tooth of its comb rings
/// and how much, how big it all is, and on which side the key is (1: the right).
#[derive(Clone, Copy)]
struct Casket {
    lid: f64,
    key: f64,
    tooth: usize,
    rings: f64,
    k: f64,
    key_side: f64,
}

/// The front edge of its lid, over what is in it: `y` balls over the box's upper edge, `half` as wide.
fn lid_edge(t: &mut Tool, y: f64, half: f64) {
    t.bar(-half, y, half, y + 0.5, LACQUER);
    t.bar(-half - 0.06, y - 0.08, half + 0.06, y + 0.12, BRASS).metal();
    t.oval((0.0, y + 0.12), 0.32, 0.26, BRASS).metal();
}

/// The music box with the middle of its upper edge at `at`, seen from the front: teal lacquer with gold edges, in its front
/// the golden comb behind a window, at its side the key, behind it the lid with the mirror.
fn casket(fx: &mut Fx, at: P, m: Casket) {
    if m.k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, LOW), 0.0).scaled(m.k * m.key_side, m.k));
    // the key
    let lobe = 0.42 * cos(m.key).abs().max(0.25);
    t.taper(
        &[(HALF - 0.1, -0.95), (HALF + 0.62, -0.95)],
        0.12 * m.k,
        0.12 * m.k,
        BRASS,
    )
    .metal();
    t.oval((HALF + 0.72, -0.95 + lobe), 0.2, lobe, BRASS)
        .metal()
        .oval((HALF + 0.72, -0.95 - lobe), 0.2, lobe, BRASS)
        .metal();
    // the lid, its mirror towards us; the lower it comes, the nearer and the wider its front edge is
    let high = LID * m.lid;
    let wide = lerp(HALF + 0.3, HALF + 0.35, m.lid);
    if m.lid > 0.03 {
        t.slab(
            &[(-HALF, 0.1), (HALF, 0.1), (wide, high + 0.3), (-wide, high + 0.3)],
            LACQUER,
        );
        let inset = |x: f64, y: f64| (x * (HALF - 0.32 + 0.3 * y), 0.3 + (high - 0.32) * y);
        if high > 0.5 {
            t.slab(
                &[inset(-1.05, 0.0), inset(1.05, 0.0), inset(1.05, 1.0), inset(-1.05, 1.0)],
                BRASS,
            )
            .metal();
            t.slab(
                &[inset(-1.0, 0.0), inset(1.0, 0.0), inset(1.0, 0.95), inset(-1.0, 0.95)],
                MIRROR,
            )
            .flat();
            for (x, w) in [(-0.62, 0.2), (-0.3, 0.09), (0.66, 0.13)] {
                t.slab(
                    &[
                        inset(x - w, 0.04),
                        inset(x + w, 0.04),
                        inset(x + w + 0.3, 0.92),
                        inset(x - w + 0.3, 0.92),
                    ],
                    mix(MIRROR, WHITE, 0.6),
                )
                .flat();
            }
        }
    }
    // the plush inside, the plate that turns
    t.bar(-HALF + 0.1, -0.1, HALF - 0.1, 0.34, LACQUER_LO).flat();
    t.oval((0.0, 0.14), 0.95, 0.2, BRASS).metal();
    // its front
    t.bar(-HALF, -DEEP, HALF, 0.0, LACQUER);
    t.bar(-HALF - 0.1, -0.26, HALF + 0.1, 0.02, BRASS).metal();
    t.bar(-HALF - 0.1, -DEEP - 0.12, HALF + 0.1, -DEEP + 0.14, BRASS)
        .metal();
    for x in [-1.85, 1.85] {
        t.slab(&[(x - 0.3, -0.98), (x, -0.6), (x + 0.3, -0.98), (x, -1.36)], BRASS)
            .metal();
    }
    t.bar(-1.3, -1.5, 1.3, -0.5, BRASS).metal();
    t.bar(-1.16, -1.38, 1.16, -0.62, INK).flat();
    for i in 0..6usize {
        let x = -0.93 + 0.37 * i as f64;
        let rung = if i == m.tooth { m.rings } else { 0.0 };
        t.bar(
            x - 0.12,
            -1.36,
            x + 0.12,
            -0.78 + 0.1 * rung - 0.05 * i as f64,
            mix(BRASS_HI, WHITE, rung),
        )
        .flat();
    }
    fx.tool(t);
}

/// A white tutu round the middle of the ball at `c`: `flare` of it flung out by the turn, turned by `turned`; its `front` half
/// lies over the ball, the other one behind it.
fn tutu(fx: &mut Fx, c: P, k: f64, flare: f64, turned: f64, tilt: f64, front: bool) {
    if k < 0.06 {
        return;
    }
    let h = if front { MID + 0.35 } else { LOW + 0.3 };
    let mut t = Tool::new(Place::facing(up(c, h), tilt).scaled(k, k));
    let y0 = -0.34 + 0.3 * flare;
    let (rx, ry) = (1.85 + 0.35 * flare, 0.62 - 0.12 * flare);
    let from = if front { PI } else { 0.0 };
    let rim = |a: f64, m: f64| {
        let r = m * (1.0 + 0.055 * sin(f64::from(PLEATS) * (a - turned)));
        (rx * r * cos(a), y0 - 0.12 * (1.0 - flare) * m + ry * r * sin(a))
    };
    let waist = |a: f64| (0.94 * cos(a), y0 + 0.1 + 0.24 * sin(a));
    let half = |m: f64| -> Vec<P> {
        (0..=36)
            .map(|i| rim(from + PI * f64::from(i) / 36.0, m))
            .chain((0..=12).rev().map(|i| waist(from + PI * f64::from(i) / 12.0)))
            .collect()
    };
    t.slab(&half(1.0), if front { SATIN } else { mix(SATIN, SATIN_LO, 0.45) });
    t.slab(&half(0.87), if front { WHITE } else { mix(WHITE, SATIN, 0.5) })
        .flat();
    for i in 0..PLEATS {
        let a = (turned + TAU * f64::from(i) / f64::from(PLEATS)).rem_euclid(TAU);
        if (a >= PI) == front {
            let (p, q) = (waist(a), rim(a, 0.93));
            t.taper(&[along(p, q, 0.12), q], 0.02 * k, 0.06 * k, mix(SATIN, SATIN_LO, 0.35))
                .flat();
        }
    }
    if front {
        // a satin belt
        let belt: Vec<P> = (0..=12).map(|i| waist(PI + PI * f64::from(i) / 12.0)).collect();
        t.taper(&belt, 0.11 * k, 0.11 * k, SATIN_LO);
    }
    fx.tool(t);
}

/// The dancer's legs under the ball at `c`: one on its point on the pin, the other bent, its knee going round.
fn legs(fx: &mut Fx, c: P, k: f64, turned: f64, tilt: f64) {
    if k < 0.06 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, LOW + 0.2), tilt).scaled(k, k));
    let foot = -UNDER + 0.2;
    let knee = (0.95 * cos(turned + 0.5), -1.18);
    let bent = |t: &mut Tool| {
        t.taper(&[(0.12, -0.7), knee, (0.06, -1.62)], 0.18 * k, 0.1 * k, SATIN);
        t.taper(
            &[along(knee, (0.06, -1.62), 0.55), (0.04, -1.66)],
            0.13 * k,
            0.07 * k,
            SATIN_LO,
        );
    };
    let behind = sin(turned + 0.5) > 0.0;
    if behind {
        bent(&mut t);
    }
    t.taper(&[(-0.04, -0.7), (0.0, -1.5)], 0.2 * k, 0.13 * k, SATIN);
    t.taper(&[(0.0, -1.42), (0.0, foot)], 0.17 * k, 0.06 * k, SATIN_LO);
    if !behind {
        bent(&mut t);
    }
    fx.tool(t);
}

/// Where it is first: beside the shooter, on its way, all of it on the page. (The point over its pin where the dancer stands.)
fn beside(s: &Strike) -> P {
    let p = polar(s.me, 0.6 * sin(s.way) + if s.dir() > 0.0 { 0.0 } else { PI }, 4.1);
    (
        p.0.clamp(HALF + 0.5, s.page.0 - HALF - 0.5),
        (p.1 - 1.7).clamp(LID - UNDER + 0.6, s.page.1 - UNDER - DEEP - 0.4),
    )
}

fn melody_at_last(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    let held = s.blows.iter().find(|b| b.slot == 0);
    let c = held.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let gone = held.and_then(|h| s.blows.iter().find(|o| o.ball == h.ball && o.popped && o.landed()));
    let alive = held.filter(|_| gone.is_none());
    // the lamp goes down for it
    let warm = eio(s.on(-3.6, -2.4)) * (1.0 - eio(s.on(3.0, 4.0)));
    fx.dim(0.32 * warm);
    // the shooter winds it up, looks into it, looks at the enemy
    let clicks = WOUND.iter().map(|b| fade(s.since(*b), 0.22)).fold(0.0, f64::max);
    let wound: f64 = WOUND.iter().map(|b| 0.75 * PI * pop(s.on(b - 0.12, b + 0.12))).sum();
    let peers = eio(s.on(-2.4, -2.2)) * (1.0 - eio(s.on(-1.6, -1.3)));
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, 0.22 * clicks + 0.5 * peers),
            roll: s.dir() * (18.0 * clicks + 20.0 * peers)
                + 9.0 * sin(PI * s.b) * s.on(-0.2, 0.2) * (1.0 - s.on(2.8, 3.2)),
            squash: -0.08 * clicks,
            way: s.way,
            ..Pose::REST
        },
    );
    // where the box is
    let goes = eio(s.on(GOES[0], GOES[1]));
    let hops = 0.55 * bump((2.0 * (s.b - GOES[0])).rem_euclid(1.0)) * f64::from((GOES[0]..GOES[1]).contains(&s.b));
    let from = beside(s);
    let at = along(from, c, goes);
    let at = (at.0, at.1 - hops);
    let away = ei(s.on(AWAY[0], AWAY[1]));
    let k = pop(s.on(-4.0, -3.75)) * (1.0 - away);
    // its lid: it springs open; it falls on the last note, onto the head of whom it finds
    let fell = s.since(SHUTS);
    let falls = ei(s.on(SHUTS - 0.3, SHUTS));
    let rests = if alive.is_some() { 0.6 } else { 0.0 };
    let bounce = 0.12 * bump(seg(fell, 0.02, 0.2));
    let open = if s.b < SPRINGS {
        0.0
    } else {
        pop(s.on(SPRINGS, SPRINGS + 0.28)) + 0.05 * ring(s.since(SPRINGS + 0.28), 3.0, 0.5)
    };
    let lid = lerp(open, rests, falls) + bounce;
    let note = s.b.floor().clamp(0.0, 3.0);
    let rung = if s.b >= 0.0 {
        fade(s.now - note * s.beat, 0.35)
    } else {
        0.0
    };
    let m = Casket {
        lid,
        key: if s.b < 0.0 { wound } else { -0.8 * TAU * s.b },
        tooth: [1, 4, 2, 5][note as usize],
        rings: rung,
        k,
        // (where the shooter winds it)
        key_side: -s.dir(),
    };
    let edge = (at.0, at.1 + UNDER);
    casket(fx, edge, m);
    // light falls out of it
    fx.lit(
        up((at.0, at.1), 2.6),
        hex(0xfff0c4),
        (0.3 + 0.35 * rung) * (lid * k).clamp(0.0, 1.0),
        4.4,
    );
    let slammed = s.b >= SHUTS - 0.3;
    if s.b < DRESSED {
        // the place on its pin is empty; it turns, with nobody on it
        let shows = seg(lid, 0.4, 0.9) * k;
        if shows > 0.05 && s.b < GOES[1] + 0.1 {
            let mut t = Tool::new(Place::facing(up(edge, LOW + 0.1), 0.0).scaled(k, k));
            t.taper(&[(0.0, 0.15), (0.0, 0.15 + 1.0 * shows)], 0.1 * k, 0.07 * k, BRASS)
                .metal();
            t.oval(
                (0.0, 0.15 + 1.12 * shows),
                0.24 * cos(5.0 * s.t).abs().max(0.3),
                0.2,
                BRASS,
            )
            .metal();
            fx.tool(t);
        }
        fx.star(
            up((edge.0 - 0.2, edge.1 - 2.2), LOW + 0.4),
            1.0,
            WHITE,
            s.since(-2.1),
            s.seed,
        );
    }
    if s.b > -1.3 {
        fx.no_ring();
    }
    // the enemy hops up as the box comes under it, and stands on the pin
    let up_ = s.on(-1.35, -0.75);
    let turned = pirouette(s.b);
    let speed = ((turned - pirouette(s.b - 0.05)) / 0.05 / 40.0).clamp(0.0, 1.0);
    let flare = eo(speed);
    let runs_down = eio(s.on(2.5, SHUTS - 0.1));
    let tilt = 0.05 * sin(turned) * (1.0 - runs_down) - 0.2 * s.dir() * runs_down;
    let squeezed = if s.b >= SHUTS { 1.0 - eio(s.on(3.4, 3.62)) } else { 0.0 };
    let by = held.map_or((0.0, 0.0), |h| {
        (s.blows.iter().filter(|b| b.ball == h.ball))
            .map(|b| jolt(b, 0.45).off)
            .fold((0.0, 0.0), |a, o| (a.0 + o.0, a.1 + o.1))
    });
    let leaps = 0.9 * bump(s.on(3.5, 3.9));
    let stands = -0.12 + 0.42 * squeezed - leaps;
    let body = (c.0 + by.0, c.1 + by.1 + stands);
    if let Some(b) = alive {
        let hop = bump(up_);
        fx.pose(
            b.ball,
            Pose {
                off: (by.0, by.1 + stands * s.on(-1.2, -0.8) * (1.0 - s.on(3.85, 4.1))),
                lift: 1.6 * hop,
                roll: 360.0 * s.dir() * eio(up_) + 57.0 * tilt + 10.0 * sin(turned) * flare,
                squash: if squeezed > 0.0 { -0.42 * squeezed } else { 0.12 * flare },
                way: PI / 2.0,
                white: 0.9 * fade(s.now - note * s.beat, 0.1) * f64::from(s.b >= 0.0 && s.b < 3.4),
                ..Pose::REST
            },
        );
    }
    // its tutu and its legs, pop
    let dressed = pop(s.on(DRESSED - 0.12, DRESSED + 0.12)) * (1.0 - ei(s.on(3.6, 3.95)));
    let bows = if squeezed > 0.0 { 0.35 * squeezed } else { 0.0 };
    if gone.is_some() && s.b >= SHUTS {
        // shut: a corner of the tutu looks out of it
        frill(fx, edge, k);
    } else if s.b >= DRESSED - 0.12 {
        let flare = if gone.is_some() { flare.max(0.25) } else { flare } + bows;
        legs(fx, body, dressed * (1.0 - squeezed), turned, tilt);
        tutu(fx, body, dressed, flare, turned, tilt, false);
        tutu(fx, body, dressed, flare, turned, tilt, true);
    }
    if slammed && k > 0.05 {
        // the lid's edge in front of all of it
        let mut t = Tool::new(Place::facing(up(edge, MID + 0.9), 0.0).scaled(k, k));
        lid_edge(&mut t, LID * lid + 0.02, HALF + 0.3);
        fx.tool(t);
        fx.dust((edge.0, edge.1 + 0.4), 2.8, seg(fell, 0.0, 0.5), s.seed + 3);
    }
    if s.b >= 0.0 {
        whirl(fx, body, turned, flare * (1.0 - s.on(2.7, 2.9)));
        for i in 0..3 {
            plink(fx, s, body, i);
        }
    }
}

/// What a turn on the point leaves in the air: two bright swings round the tutu's edge, seen aslant, `k` strong.
fn whirl(fx: &mut Fx, c: P, turned: f64, k: f64) {
    if k < 0.06 {
        return;
    }
    for part in 0..2 {
        let a0 = turned + PI * f64::from(part);
        // (only its near side: the far one is behind the ball)
        let pts: Vec<(P, f64)> = (0..=16)
            .map(|j| {
                let v = f64::from(j) / 16.0;
                let a = a0 - 1.7 * v;
                let near = sin(a).max(0.0);
                (
                    (c.0 + 2.45 * cos(a), c.1 + 0.3 + 0.8 * sin(a)),
                    0.17 * (1.0 - v) * k * near.sqrt(),
                )
            })
            .collect();
        fx.band(MID + 0.5, pts, WHITE, 0.7, true, k);
    }
}

/// The note `i` of its tune: it jumps out of the box and rises beside the ball, on the left and on the right in turn.
fn plink(fx: &mut Fx, s: &Strike, c: P, i: usize) {
    let u = s.on(i as f64, i as f64 + 1.35);
    if s.b < i as f64 || u >= 1.0 {
        return;
    }
    let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
    let from = (c.0 + 1.7 * side, c.1 + 1.9);
    let at = (
        from.0 + side * (1.9 * eo(u) + 0.25 * sin(7.0 * u)),
        from.1 - 0.6 - 2.6 * eo(u),
    );
    let k = pop(seg(u, 0.0, 0.14)) * (1.0 - ei(seg(u, 0.7, 1.0)));
    quaver(fx, up(at, MID + 0.8), 1.6 * k, 0.25 * sin(9.0 * u + i as f64), BRASS_HI);
}

/// A corner of the tutu that looks out of the shut box, its upper edge at `at`.
fn frill(fx: &mut Fx, at: P, k: f64) {
    let mut t = Tool::new(Place::facing(up(at, MID + 0.8), 0.0).scaled(k, k));
    for (r, col) in [(1.0, SATIN), (0.8, WHITE)] {
        let pts: Vec<P> = (0..=16)
            .map(|i| {
                let a = PI * (0.62 + 0.86 * f64::from(i) / 16.0);
                let wave = 1.0 + 0.12 * sin(5.0 * a * 2.0);
                (-HALF + 0.35 + 1.15 * r * wave * cos(a), 0.12 + 0.75 * r * wave * sin(a))
            })
            .chain([(-HALF + 0.5, 0.05), (-HALF + 0.5, 0.3)])
            .collect();
        t.slab(&pts, col);
    }
    for a in [2.35, 2.9, 3.45, 4.0] {
        let p = (-HALF + 0.3, 0.12);
        t.taper(
            &[p, (p.0 + 0.95 * cos(a), p.1 + 0.6 * sin(a))],
            0.02 * k,
            0.05 * k,
            SATIN_LO,
        )
        .flat();
    }
    fx.tool(t);
}

/// What stays: where it danced, its tutu printed in the paper like a doily, and the ring its point drew.
fn danced(fx: &mut Fx, s: &Strike) {
    let held = s.blows.iter().find(|b| b.slot == 0);
    let Some(c) = held.map(|b| b.at).or(s.marks.first().map(|m| m.at)) else {
        return;
    };
    let k = 0.6 * eio(s.on(3.3, 4.0));
    if k <= 0.02 {
        return;
    }
    let mut pen = fx.stain();
    pen.ring(c, 2.72, 0.12, SATIN_LO, k).ring(c, 1.75, 0.1, SATIN_LO, k);
    for i in 0..PLEATS {
        let a = TAU * f64::from(i) / f64::from(PLEATS) + 0.2;
        pen.ring(polar(c, a, 3.0), 0.72, 0.14, SATIN_LO, 0.8 * k);
        pen.line(polar(c, a + 0.26, 1.8), polar(c, a + 0.26, 2.7), 0.1, TEAL_LO, k);
        pen.disc(polar(c, a, 2.25), 0.16, TEAL_LO, k);
    }
}

// ---- VIOLA JOKE: how do you keep your ball from being stolen? Put it in a viola case

/// One long side of the case, of the hollow in its plush, and of a viola: x from the ball in its belly towards the neck.
const CASE: [P; 13] = [
    (-2.2, 0.0),
    (-1.95, 1.15),
    (-0.95, 1.95),
    (0.3, 2.0),
    (1.2, 1.6),
    (1.75, 1.48),
    (2.4, 1.62),
    (3.1, 1.45),
    (3.7, 0.98),
    (4.4, 0.85),
    (5.7, 0.85),
    (6.25, 0.6),
    (6.4, 0.0),
];
const BODY: [P; 15] = [
    (-1.16, 0.0),
    (-1.0, 0.6),
    (-0.42, 1.08),
    (0.35, 1.08),
    (0.88, 0.74),
    (1.25, 0.64),
    (1.7, 0.84),
    (2.2, 0.84),
    (2.58, 0.5),
    (2.75, 0.2),
    (4.3, 0.15),
    (4.4, 0.28),
    (4.85, 0.33),
    (5.12, 0.18),
    (5.16, 0.0),
];
/// How far from the ball's middle the case's hinges are.
const HINGE: f64 = 2.05;

/// The whole outline of which `half` is one side, each point `grown` balls farther out.
fn outline(half: &[P], grown: f64) -> Vec<P> {
    let line = smooth(half, 4);
    let (first, last) = (line[0].0, line[line.len() - 1].0);
    let mid = (first + last) / 2.0;
    let out = |p: &P| {
        let x = p.0 + grown * ((p.0 - mid) / (last - first) * 2.0);
        (x, if p.1 > 0.01 { p.1 + grown } else { p.1 })
    };
    let side: Vec<P> = line.iter().map(out).collect();
    let other: Vec<P> = side.iter().rev().map(|p| (p.0, -p.1)).collect();
    [side, other].concat()
}

/// How the case lies: the angle from the ball to its neck, and on which side of that way its hinges are (1 or -1).
#[derive(Clone, Copy)]
struct Lies {
    way: f64,
    hinge: f64,
}

/// It lies where the fewest others do, a little aslant, its neck towards the page's outer edge if there is room.
fn lies(s: &Strike, c: P) -> Lies {
    let others = || {
        s.foes
            .iter()
            .chain(&s.mates)
            .map(|b| b.at)
            .filter(|p| dist(*p, c) > 0.5)
    };
    let room = |way: f64| {
        let near = (0..5)
            .flat_map(|i| others().map(move |p| (i, p)))
            .map(|(i, p)| dist(off(c, way, 1.6 * f64::from(i), 0.0), p))
            .fold(9.0, f64::min);
        let end = off(c, way, 6.4, 0.0);
        let inside = end.0.min(s.page.0 - end.0).min(end.1 - 1.0).min(s.page.1 - 1.0 - end.1);
        near.min(4.0 + inside.min(0.0))
    };
    let first = if s.dir() > 0.0 { 0.0 } else { PI };
    let way = [first - 0.16, first + 0.16, PI - first + 0.16, PI - first - 0.16]
        .into_iter()
        .fold((f64::MIN, first), |best, a| {
            if room(a) > best.0 + 0.4 { (room(a), a) } else { best }
        })
        .1;
    // the hinges on the side the page is wider on: from there it is pushed under the ball
    let down = off((0.0, 0.0), way, 0.0, 1.0).1 > 0.0;
    let hinge = if (c.1 < s.page.1 / 2.0) == down { 1.0 } else { -1.0 };
    Lies { way, hinge }
}

/// How far its lid stands open at the beat `b`, 0 to 1 (flat on the page): it falls open, claps shut on the one, is
/// bumped from inside twice, and springs open again.
fn lid(b: f64) -> f64 {
    if b < -0.3 {
        let u = seg(b, -2.0, -1.35);
        return ei(u) - 0.07 * ring(b + 1.35, 3.0, 0.5) * f64::from(b > -1.35);
    }
    if b < 0.0 {
        return 1.0 - ei(seg(b, -0.3, 0.0));
    }
    let bumps = 0.055 * bump(seg(b, 1.0, 1.22)) + 0.075 * bump(seg(b, 1.5, 1.74));
    bumps + eo(seg(b, 2.0, 2.16)) - 0.06 * ring(b - 2.16, 3.0, 0.5) * f64::from(b > 2.16)
}

fn viola_joke(fx: &mut Fx, s: &Strike) {
    let hit = s.blows.first();
    let Some(c) = hit.map(|b| b.at).or(s.aim) else { return };
    let how = lies(s, c);
    // where the case is: it comes sliding along, stops beside the enemy, and is pushed under it like a dustpan
    let comes = eo(s.on(-4.0, -3.4));
    let under = eio(s.on(-1.1, -0.55));
    let aside = off(c, how.way, 11.0 * (1.0 - comes), 4.7 * how.hinge * (1.0 - under));
    let hops = 0.1 * (bump(s.on(1.0, 1.2)) + bump(s.on(1.5, 1.7)));
    let at = (aside.0, aside.1 - hops);
    let open = lid(s.b);
    // it is stamped into the page in the end
    let sinks = eio(s.on(3.7, 4.3));
    if sinks < 1.0 {
        tray(fx, at, how, open, 1.0 - sinks);
    }
    if (-0.75..-0.25).contains(&s.b) {
        // it looks to the left, it looks to the right
        let looks = 26.0 * sin(TAU * seg(s.b, -0.75, -0.25));
        if let Some(b) = hit {
            fx.pose(
                b.ball,
                Pose {
                    roll: looks,
                    ..Pose::REST
                },
            );
        }
    }
    thud(fx, off(aside, how.way, 2.0, 0.0), 2.4, s.since(-3.4), s.seed + 3);
    fx.dust(off(c, how.way, 1.5, 2.6 * how.hinge), 1.8, s.on(-0.7, 0.2), s.seed + 4);
    match hit.filter(|_| s.b >= 2.0) {
        Some(b) if b.popped && sinks < 1.0 => {
            // nothing in it but a rest
            let mut t = Tool::new(Place::facing(up(c, LOW + 0.1), 0.0));
            for (pts, w0, w1) in rest((0.0, 0.0), 2.0, 1.0) {
                t.taper(&pts, w0, w1, WET).flat();
            }
            fx.tool(t);
        }
        Some(b) if !b.popped && !b.shielded => joke(fx, s, c, how, b.ball, b.glass),
        _ => {}
    }
    if sinks < 1.0 {
        cover(fx, s, at, how, open, 1.0 - sinks);
    }
    // tss: dust from under its edge all round
    let slam = s.since(0.0);
    if slam >= 0.0 {
        fx.ripple(c, 2.0 + 16.0 * slam, 1.6, 2.0, 0.7 * fade(slam, 0.55));
        for (i, p) in outline(&CASE, 0.5).iter().step_by(6).enumerate() {
            let p = on_page(c, how, *p);
            let u = seg(slam, 0.0, 0.5 + 0.3 * rnd(s.seed, 40 + i as u64));
            let out = polar(p, angle(off(c, how.way, 2.0, 0.0), p), 1.7 * eo(u));
            fx.puff(
                up(out, LOW + 0.4),
                0.62 + 0.4 * rnd(s.seed, i as u64),
                hex(0xefe4cc),
                u,
                s.seed + i as u64,
            );
        }
    }
    if s.b >= 2.15 {
        laughter(fx, s, c, how);
    }
    // it takes a bow
    fx.pose(
        s.who,
        Pose {
            squash: -0.28 * bump(s.on(2.9, 3.6)),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// The page point of the point `p` of the case that lies at `c`.
fn on_page(c: P, how: Lies, p: P) -> P {
    off(c, how.way, p.0, p.1 * how.hinge)
}

/// The place of the case's own page: x towards its neck, y towards its hinges.
fn flat(c: P, how: Lies, h: f64) -> Place {
    let place = Place::facing(up(c, h), how.way);
    place.scaled(1.0, -how.hinge)
}

/// The lower half: black leather, teal plush, the hollow of a viola in it.
fn tray(fx: &mut Fx, c: P, how: Lies, open: f64, k: f64) {
    let mut t = Tool::new(flat(c, how, LOW));
    t.slab(&outline(&CASE, 0.0), LEATHER).glass(k);
    if open > 0.02 {
        t.slab(&outline(&CASE, -0.26), TEAL).flat().glass(k);
        t.slab(&outline(&BODY, 0.24), TEAL_LO).flat().glass(k);
        t.slab(&outline(&BODY, 0.06), hex(0x1a9584)).flat().glass(k);
    }
    fx.tool(t);
}

/// The lid, `open` of its way over: black leather outside with a handle and two latches, plush inside.
fn cover(fx: &mut Fx, s: &Strike, c: P, how: Lies, open: f64, k: f64) {
    let a = PI * open;
    let mut cos_ = cos(a);
    if cos_.abs() < 0.13 {
        cos_ = 0.13 * if cos_ < 0.0 { -1.0 } else { 1.0 };
    }
    let turned = |pts: &[P]| -> Vec<P> { pts.iter().map(|p| (p.0, HINGE - (HINGE - p.1) * cos_)).collect() };
    let h = if open > 0.97 && s.b > -1.35 {
        LOW + 0.05
    } else {
        MID + 0.7 + 2.0 * sin(a)
    };
    let mut t = Tool::new(flat(c, how, h));
    if cos_ > 0.0 {
        t.slab(&turned(&outline(&CASE, 0.0)), LEATHER).glass(k);
        // its edges, sewn; its swell, polished
        t.slab(&turned(&outline(&CASE, -0.34)), LEATHER_HI).flat().glass(k);
        t.slab(&turned(&outline(&CASE, -0.46)), LEATHER).flat().glass(k);
        let shine: Vec<P> = [(-1.2, 0.9), (-0.4, 1.32), (0.4, 1.3), (1.1, 1.0)].to_vec();
        t.taper(&smooth(&turned(&shine), 4), 0.05, 0.14, mix(LEATHER_HI, WHITE, 0.35))
            .flat()
            .glass(k);
        t.taper(
            &turned(&[(2.1, 0.95), (2.9, 0.9)]),
            0.1,
            0.05,
            mix(LEATHER_HI, WHITE, 0.35),
        )
        .flat()
        .glass(k);
        t.taper(
            &turned(&[(4.4, 0.35), (5.6, 0.35)]),
            0.07,
            0.05,
            mix(LEATHER_HI, WHITE, 0.25),
        )
        .flat()
        .glass(k);
    } else {
        t.slab(&turned(&outline(&CASE, 0.0)), LEATHER).glass(k);
        t.slab(&turned(&outline(&CASE, -0.26)), TEAL_LO).flat().glass(k);
        // buttoned plush
        for (x, y) in [
            (-1.0, 0.0),
            (0.2, 0.9),
            (0.2, -0.9),
            (1.4, 0.0),
            (2.6, 0.7),
            (2.6, -0.7),
            (3.8, 0.0),
            (5.2, 0.0),
        ] {
            t.dot(turned(&[(x, y)])[0], 0.13, TEAL).flat().glass(k);
        }
    }
    // the edge that opens, with its latches and the handle
    let edge = |x: f64, y: f64| turned(&[(x, -y)])[0];
    if cos_ > 0.0 {
        let handle = [(1.0, 1.55), (1.15, 2.15), (1.75, 2.3), (2.35, 2.15), (2.5, 1.55)];
        let handle: Vec<P> = handle.iter().map(|p| edge(p.0, p.1)).collect();
        t.taper(&smooth(&handle, 4), 0.17, 0.17, VARNISH_HI).glass(k);
    }
    for (i, x) in [-0.55, 3.55].into_iter().enumerate() {
        let i_ = i as f64;
        // ba, dum; shut again with two clicks; and burst
        let up_ =
            s.on(-3.0 + 0.5 * i_, -2.9 + 0.5 * i_) * (1.0 - s.on(0.5 + 0.25 * i_, 0.58 + 0.25 * i_)) + s.on(1.97, 2.0);
        let y = if i == 0 { 1.72 } else { 1.05 };
        let out = y + 0.42 * up_.min(1.0);
        t.slab(
            &[
                edge(x - 0.3, y - 0.42),
                edge(x + 0.3, y - 0.42),
                edge(x + 0.26, out + 0.3),
                edge(x - 0.26, out + 0.3),
            ],
            BRASS,
        )
        .metal()
        .glass(k);
    }
    fx.tool(t);
    for (i, beat) in [-3.0, -2.5, 0.5, 0.75].into_iter().enumerate() {
        let x = if i % 2 == 0 { -0.55 } else { 3.55 };
        let p = on_page(c, how, (x, -2.0));
        let since = s.since(beat);
        let k = fade(since, 0.25);
        if k > 0.0 {
            let out = angle(c, off(c, how.way, 0.0, -how.hinge));
            for j in [-0.7, 0.0, 0.7] {
                let q = polar(p, out + j, 0.5 + 0.5 * (1.0 - k));
                fx.band(
                    MID + 1.2,
                    vec![(q, 0.1 * k), (polar(q, out + j, 0.55), 0.03)],
                    TEAL_HI,
                    0.6,
                    true,
                    k,
                );
            }
        }
    }
}

/// And there it is: the enemy is a viola. It blushes, and at the end it is round again, plop.
fn joke(fx: &mut Fx, s: &Strike, c: P, how: Lies, ball: usize, glass: Col) {
    let plop = s.on(3.55, 3.8);
    let k = 1.0 - ei(plop);
    let red = eio(s.on(2.5, 2.9)) * k;
    let shake = 0.05 * sin(TAU * 4.0 * s.b) * f64::from(s.b > 2.4) * k;
    if k > 0.03 {
        let body: Vec<P> = outline(&BODY, 0.0)
            .iter()
            .map(|p| (if p.0 > 0.8 { lerp(0.8, p.0, k) } else { p.0 }, p.1 * lerp(0.9, 1.0, k)))
            .collect();
        let at = |x: f64| if x > 0.8 { lerp(0.8, x, k) } else { x };
        let mut t = Tool::new(Place::facing(up(c, LOW + 0.2), how.way + shake));
        let tint = mix(glass, BLUSH, 0.75 * red);
        t.slab(&body, tint);
        t.slab(
            &body.iter().map(|p| (p.0 * 0.96 + 0.05, p.1 * 0.8)).collect::<Vec<P>>(),
            mix(tint, WHITE, 0.28),
        )
        .flat();
        t.taper(&[(at(1.0), 0.0), (at(4.3), 0.0)], 0.17, 0.12, INK).flat();
        t.dot((at(4.8), 0.0), 0.2, mix(tint, INK, 0.35));
        for (x, y) in [(4.5, 0.34), (4.72, -0.36), (4.5, -0.34), (4.72, 0.36)] {
            t.dot((at(x), y), 0.12, INK);
        }
        fx.tool(t);
        // its strings and its bridge over the belly
        let mut t = Tool::new(Place::facing(up(c, MID + 0.15), how.way + shake));
        for y in [-0.12, -0.04, 0.04, 0.12] {
            t.taper(&[(-0.95, 0.8 * y), (-0.1, 1.6 * y), (at(4.4), y)], 0.022, 0.022, WHITE)
                .flat();
        }
        t.taper(&[(-0.1, -0.42), (-0.1, 0.42)], 0.07, 0.07, CREAM);
        for side in [-1.0, 1.0] {
            let f = [(0.42, 0.52), (0.3, 0.68), (0.0, 0.6), (-0.3, 0.68), (-0.42, 0.56)].map(|(x, y)| (x, side * y));
            t.taper(&smooth(&f, 3), 0.05, 0.05, INK).flat();
        }
        fx.tool(t);
    }
    fx.pool(c, 3.0, BLUSH, 0.5 * red);
    let round = ring(s.since(3.78), 5.0, 0.4) * f64::from(s.b > 3.78);
    fx.pose(
        ball,
        Pose {
            size: 1.0 + 0.1 * round,
            roll: 57.0 * shake,
            ..Pose::REST
        },
    );
    let pops = s.since(3.75);
    fx.star(up(c, MID), 1.5, TEAL_HI, pops, s.seed);
}

/// All the notes of the page have jumped up and shake with laughter; two lie on their backs, and one goes on too long.
fn laughter(fx: &mut Fx, s: &Strike, c: P, how: Lies) {
    let middle = off(c, how.way, 1.6, 0.0);
    let taken = |p: P| {
        (s.foes.iter().chain(&s.mates)).any(|b| dist(b.at, p) < 1.9)
            || p.0 < 1.2
            || p.1 < 1.4
            || p.0 > s.page.0 - 1.2
            || p.1 > s.page.1 - 1.4
    };
    for i in 0..26u64 {
        // two rows of them all round the case
        let (n, far) = if i < 14 { (14.0, 0.0) } else { (12.0, 2.3) };
        let a = TAU * (i as f64 + 0.3 * rnd2(s.seed, i)) / n;
        let (on, across) = (
            6.0 + far + 0.4 * rnd2(s.seed, 20 + i),
            4.2 + far + 0.4 * rnd2(s.seed, 40 + i),
        );
        let p = off(middle, how.way, on * cos(a), across * sin(a));
        if taken(p) {
            continue;
        }
        let last = i == 5;
        let starts = 2.18 + 0.3 * rnd(s.seed, 60 + i);
        let ends = if last { 4.35 } else { 3.5 + 0.5 * rnd(s.seed, 80 + i) };
        let k = pop(s.on(starts, starts + 0.2)) * (1.0 - ei(s.on(ends, ends + 0.12)));
        if k <= 0.05 {
            continue;
        }
        let ha = sin(TAU * (2.0 * s.b + rnd(s.seed, 100 + i)));
        let hop = 0.42 * ha.abs();
        let on_back = i % 6 == 3;
        let tilt = if on_back {
            2.6 + 0.3 * ha
        } else {
            0.42 * ha + 0.2 * rnd2(s.seed, 120 + i)
        };
        let size = (1.6 + 0.45 * rnd(s.seed, 140 + i)) * k;
        fx.paper().oval(
            (p.0, p.1 + 0.62 * size * 0.8),
            0.42 * size,
            0.16 * size,
            0.0,
            INK,
            0.16 * k,
        );
        quaver(fx, up((p.0, p.1 - hop), MID + 0.2 + hop), size, tilt, CREAM);
    }
}

/// What stays: the open case pressed flat into the page, and the enemy sits in its plush for the rest of the match.
fn packed(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let k = eio(s.on(3.6, 4.2));
    if k <= 0.02 {
        return;
    }
    let how = lies(s, m.at);
    let shape = |half: &[P], grown: f64, open: bool| -> Vec<P> {
        (outline(half, grown).into_iter())
            .map(|p| on_page(m.at, how, if open { (p.0, 2.0 * HINGE - p.1) } else { p }))
            .collect()
    };
    fx.press(&shape(&CASE, 0.0, false), 0.6 * k);
    fx.stain()
        .poly(&shape(&CASE, 0.0, true), hex(0xb9b2bd), 0.5 * k)
        .poly(&shape(&CASE, -0.26, true), hex(0x9fd8cc), 0.5 * k)
        .poly(&shape(&CASE, 0.0, false), hex(0x8f889c), 0.8 * k)
        .poly(&shape(&CASE, -0.26, false), hex(0x8fd9ca), 0.9 * k)
        .poly(&shape(&BODY, 0.24, false), hex(0x63b3a4), 0.9 * k);
}
