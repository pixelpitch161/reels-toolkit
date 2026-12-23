//! VIOLA's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Counting rests (straight, sticky): goes off after a rest.
//! - LV2, DOUBLE STOP (2 shots): two strings at once: two bows side by side.
//! - LV3, MELODY AT LAST (many shots): at last the tune: four notes, one a beat.
//! - LOW, VIOLA JOKE (crash): the punchline: a giant viola drops on one ball.
//!
//! Everybody makes viola jokes, so it makes its own, with a straight face and the timing of a clock: nothing hurries, and
//! the laugh comes on the beat. What is drawn: a wooden metronome hops from its own head onto the enemy's, clamps itself
//! fast, tick, tock, prints a rest for every beat they both wait, and then its front falls off and a brass weight on a
//! spring goes boing; two bows are a pair of chopsticks, which pick the enemy up, dunk it in a saucer of ink and put it
//! back very neatly; when it gets the tune at last it gift-wraps the enemy in it, in a satin ribbon with the staff printed
//! on, and unwraps it with one tug; and it shuts the enemy up in a viola case, and when that opens again the enemy is a
//! viola, and all the notes of the page laugh.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, BRASS_LO, Col, Fx, Hit, INK, LOW, MID, Place, Pose, SILVER, Show, Strike, Tool, WHITE, Wear,
    Worn, hex, mix, thud, up,
};

use super::violin::{Bow, bow, quaver};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(counting_rests).hit(CLAMP),
    lv2: Act::new(double_stop).marks(tidy).hit(NIP),
    lv3: Act::new(melody_at_last).marks(unwrapped).hit(ZIP),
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

/// A ribbon pulled tight.
///
/// (Its stars are the show's own: behind the shared one of a special stands a frame of ink, and the whole picture flashes.)
const ZIP: Hit = Hit {
    star: 0.0,
    chips: 0.4,
    dust: 0.0,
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
    let mut t = Tool::new(place);
    let open = 1.0 - m.claws;
    for side in [-1.0, 1.0] {
        let claw = [
            (0.72, 0.16),
            (1.02 + 0.3 * open, -0.2),
            (1.06 + 0.5 * open, -0.72),
            (0.84 + 0.7 * open, -1.2),
        ];
        let claw = claw.map(|(x, y)| (side * x, y));
        t.taper(&smooth(&claw, 4), 0.17, 0.1, BRASS).metal();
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
            arm: swing(s.b),
            claws: 1.0 - bump(u),
            key: 0.0,
            front: true,
        };
        metronome(fx, Place::facing(up(mid, h), spun).scaled(BIG, BIG), m);
        return;
    }
    if stuck.is_none() {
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

/// The beat after the metronome is put on that its front falls off on, and the one the weight has come up by.
const DING: f64 = 3.45;
const ROSE: f64 = 3.75;

/// What the enemy wears until it goes off: tick, tock, and it nods along. After the third rest the arm stops upright;
/// ding, the front falls off, and a brass weight rises out of it on a spring, looks round, and hits it on the head.
fn ticking(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    let b = w.age / w.beat;
    let foot = over(w.at, 0.0, HEAD);
    let leans = lean(w.at);
    let side = if leans.abs() > 0.1 {
        -leans.signum()
    } else if w.seed.is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    let ding = w.age - DING * w.beat;
    // where the weight is when it has come up, and where it strikes
    let high = over(w.at, 1.5 * side + 0.35 * sin(21.0 * w.age), HEAD + 3.9);
    let struck = over(w.at, 0.0, 0.35);
    let Some(gone) = w.ended else {
        let stop = eio(seg(b, 3.0, 3.3));
        let arm = lerp(swing(b.min(3.0)), 0.0, stop);
        let clamp = fade(w.age, 0.22) + 0.6 * ring(ding, 7.0, 0.3);
        counted(fx, w.at, b, 4);
        let ducks = eio(seg(b, ROSE, 4.0));
        fx.pose(
            w.ball,
            Pose {
                roll: 15.0 * arm - 20.0 * side * seg(b, DING, ROSE),
                size: 1.0 - 0.1 * ducks,
                ..Pose::REST
            },
        );
        let place = Place::facing(up(foot, MID + 0.8), leans + 0.07 * arm)
            .scaled(BIG * (1.0 + 0.12 * clamp), BIG * (1.0 - 0.2 * clamp));
        metronome(
            fx,
            place,
            Metronome {
                arm,
                claws: 1.0,
                key: 0.0,
                front: ding < 0.0,
            },
        );
        if b < DING {
            tick(fx, w.at, arm, (b - b.floor()) * w.beat);
            return;
        }
        let p = over(w.at, 0.0, HEAD + 1.3);
        let q = along(p, high, pop(seg(b, DING, ROSE)));
        let q = along(q, struck, ei(seg(b, 3.82, 4.0)));
        spring(fx, p, q, 1.0);
        face(fx, foot, side, ding);
        return;
    };
    let left = 1.0 - ei(seg(gone, 0.92, 1.2));
    if left <= 0.05 {
        return;
    }
    blown(fx, w.at, gone, 4, w.seed);
    face(fx, foot, side, ding);
    // it topples off the ball
    let falls = ei(seg(gone, 0.55, 0.95));
    let base = (foot.0 - 1.9 * side * falls, foot.1 + 1.5 * falls);
    let roll = leans - side * ((1.75 - leans.abs()) * falls + 0.12 * ring(gone, 6.0, 0.4));
    let m = Metronome {
        arm: 0.6 * side * sin(14.0 * gone),
        claws: 1.0 - falls,
        key: 0.0,
        front: false,
    };
    metronome(
        fx,
        Place::facing(up(base, MID + 0.8), roll).scaled(BIG * left, BIG * left),
        m,
    );
    // boing, oing, oing
    let p = along(over(w.at, 0.0, HEAD + 1.3), base, falls);
    let bounces = 0.75 * bump((gone / 0.21).rem_euclid(1.0)) * fade(gone, 0.62);
    let q = along(along(struck, high, bounces), (p.0 + side, p.1 - 0.6), falls);
    spring(fx, p, q, left);
    fx.chips(up(p, MID + 1.0), None, gone, 0.9, 7, 6.0, BRASS, w.seed);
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

/// A coil from `p` to `q` with a brass weight at its end.
fn spring(fx: &mut Fx, p: P, q: P, k: f64) {
    const COILS: f64 = 6.0;
    let (way, far) = (angle(p, q), dist(p, q));
    let coil: Vec<P> = (0..=72)
        .map(|i| {
            let v = f64::from(i) / 72.0;
            let a = TAU * COILS * v;
            off(p, way, far * v + 0.12 * sin(a), 0.32 * k * cos(a))
        })
        .collect();
    let mut t = Tool::new(Place::page(MID + 1.2));
    t.taper(&coil, 0.085, 0.085, SILVER).metal();
    t.dot(q, 0.66 * k, BRASS).metal();
    t.oval((q.0 - 0.21 * k, q.1 - 0.24 * k), 0.18 * k, 0.12 * k, BRASS_HI)
        .flat();
    fx.tool(t);
}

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

// ---- MELODY AT LAST: gift-wrapped

/// Half as wide as its ribbon is; how far it runs from one twist to the next, and how much of that shows its back.
const WIDE: f64 = 0.58;
const TWISTS: f64 = 3.4;
const BACK: f64 = 0.24;
/// The tune, as it stands on the ribbon: how high each note sits.
const TUNE: [f64; 8] = [-0.2, 0.0, 0.2, 0.1, 0.3, 0.1, -0.1, -0.3];

/// A satin ribbon along `pts` at the height `h`, cream with the staff and its tune on the front, teal on its back; `on`
/// is how far its twists have run along it.
fn ribbon(fx: &mut Fx, h: f64, pts: &[P], on: f64) {
    if pts.len() < 3 {
        return;
    }
    let mut t = Tool::new(Place::page(h));
    let mut run: Vec<P> = vec![pts[0]];
    let mut gone = 0.0;
    let part = |x: f64| ((x - on) / TWISTS).rem_euclid(1.0) < BACK;
    let mut back = part(0.0);
    for (i, q) in pts.windows(2).enumerate() {
        gone += dist(q[0], q[1]);
        run.push(q[1]);
        let next = part(gone);
        if next != back || i + 2 == pts.len() {
            piece(&mut t, &run, back, gone);
            run = vec![q[0], q[1]];
            back = next;
        }
    }
    fx.tool(t);
}

/// One piece of it between two twists: narrow at both ends.
fn piece(t: &mut Tool, run: &[P], back: bool, gone: f64) {
    let n = run.len();
    if n < 3 {
        return;
    }
    let side = |run: &[P], y: f64| -> Vec<P> {
        (0..run.len())
            .map(|i| {
                let a = angle(run[i.saturating_sub(1)], run[(i + 1).min(run.len() - 1)]);
                let v = i as f64 / (run.len() - 1) as f64;
                off(run[i], a, 0.0, y * WIDE * lerp(0.22, 1.0, bump(v).max(0.0).sqrt()))
            })
            .collect()
    };
    let strip = |y0: f64, y1: f64| -> Vec<P> {
        side(run, y0)
            .into_iter()
            .chain(side(run, y1).into_iter().rev())
            .collect()
    };
    t.slab(&strip(-1.0, 1.0), if back { TEAL_LO } else { CREAM }).flat();
    if back {
        t.slab(&strip(0.2, 0.75), mix(TEAL_LO, TEAL, 0.55)).flat();
        return;
    }
    // satin: its lower half a shade deeper, a teal hem on both sides, the staff and the tune
    t.slab(&strip(0.1, 1.0), mix(CREAM, VARNISH, 0.14)).flat();
    for y in [-0.88, 0.88] {
        t.taper(&side(run, y), 0.08, 0.08, TEAL).flat();
    }
    for y in [-0.46, 0.0, 0.46] {
        t.taper(&side(run, y), 0.02, 0.02, INK).flat().glass(0.3);
    }
    let first = (gone / 0.9) as usize;
    for (k, i) in (2..n - 2).step_by(5).enumerate() {
        let a = angle(run[i - 1], run[i + 1]);
        let p = off(run[i], a, 0.0, TUNE[(first + k) % TUNE.len()] * WIDE);
        t.oval(p, 0.16, 0.13, INK).flat();
        t.taper(&[off(p, a, 0.13, 0.0), off(p, a, 0.13, -0.45)], 0.035, 0.035, INK)
            .flat();
    }
}

/// The line beside `pts`, `from` balls to its right at its start and `to` at its end.
fn beside(pts: &[P], from: f64, to: f64) -> Vec<P> {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let a = angle(pts[i.saturating_sub(1)], pts[(i + 1).min(n - 1)]);
            off(pts[i], a, 0.0, lerp(from, to, i as f64 / (n - 1) as f64))
        })
        .collect()
}

fn melody_at_last(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let held = s.blows.iter().find(|b| b.slot == 0);
    let c = held.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let (way, far) = (angle(s.me, c), dist(s.me, c));
    // its moment: a warm spot, and it hums along
    let warm = eio(s.on(-3.6, -2.2)) * (1.0 - eio(s.on(3.2, 4.3)));
    fx.dim(0.3 * warm);
    fx.pool(s.me, 3.2, hex(0xffe2a0), 0.55 * warm);
    fx.lit(up(s.me, 3.0), hex(0xffd890), 0.9 * warm, 4.4);
    let sways = sin(PI * s.b) * warm;
    fx.pose(
        s.who,
        Pose {
            roll: 12.0 * sways,
            size: 1.0 + 0.08 * bump((s.b).rem_euclid(1.0)) * warm,
            ..Pose::REST
        },
    );
    // no more rests: they drop off it
    for i in 0..4 {
        let i_ = i as f64;
        let falls = seg(s.b, -3.7 + 0.22 * i_, -2.9 + 0.22 * i_);
        if s.b < -4.0 || falls >= 1.0 {
            continue;
        }
        let a = -PI / 2.0 + (i_ - 1.5) * 0.85;
        let at = polar(s.me, a, 1.75);
        let at = (
            at.0 + 0.5 * (i_ - 1.5) * falls,
            at.1 + 3.0 * ei(falls) - 0.5 * bump(falls),
        );
        let left = pop(s.on(-4.0, -3.8)) * (1.0 - ei(seg(falls, 0.6, 1.0)));
        let mut t = Tool::new(Place::facing(up(at, MID + 0.4), 1.6 * falls * (i_ - 1.5)).scaled(left, left));
        for (pts, w0, w1) in rest((0.0, 0.0), 1.2, 1.0) {
            t.taper(&pts, w0, w1, WET);
        }
        fx.tool(t);
    }
    // the ribbon: out in lazy waves, on with every turn, pulled tight, and home with one tug
    let runs = eio(s.on(-2.9, 0.0));
    let tug = ei(s.on(2.86, 3.0));
    let back = eo(s.on(3.02, 3.6));
    let taut = 0.55 * bump(seg(s.since(s.b.floor()), 0.0, 0.3)) * f64::from(s.b >= 0.0);
    let wave = 0.95 * (1.0 - 0.55 * s.on(-0.4, 0.0)) * (1.0 - taut) * (1.0 - tug) + 1.5 * bump(back);
    let reach = (far - 0.8) * runs * (1.0 - back);
    if s.b > -2.9 && back < 1.0 {
        let n = (reach / 0.2).ceil().max(3.0) as usize;
        let pts: Vec<P> = (0..=n)
            .map(|i| {
                let x = reach * i as f64 / n as f64;
                let v = x / far;
                let loose = bump(0.08 + 0.84 * v) + 0.4 * (1.0 - s.on(-0.5, 0.0)) * v;
                off(s.me, way, 0.8 + x, wave * loose * sin(1.25 * x - 7.0 * s.t))
            })
            .collect();
        ribbon(fx, MID + 0.7, &pts, 1.1 * s.t + 2.0 * back);
        if s.b < 0.0 {
            // its end feels its way ahead in a curl
            let tip = pts[n];
            let a = angle(pts[n - 1], tip);
            let curl: Vec<P> = (0..=18)
                .map(|i| {
                    let v = f64::from(i) / 18.0;
                    let round = a + 5.2 * v;
                    polar(polar(tip, a + PI / 2.0, 1.1), round - PI / 2.0, 1.1 - 0.7 * v)
                })
                .collect();
            ribbon(fx, MID + 0.75, &curl, -0.4);
        }
    }
    for (i, b) in s.blows.iter().enumerate() {
        fx.star(up(b.rim, LOW), 0.9, s.col, b.now, s.seed + 90 + i as u64);
    }
    let Some(b) = held else { return };
    match s.blows.iter().find(|o| o.ball == b.ball && o.popped && o.landed()) {
        // it was too tight: nothing left but confetti
        Some(o) => confetti(fx, s, c, o.age),
        None => parcel(fx, s, b.ball, c, way),
    }
}

/// The ball `ball` at `c` as a parcel: a turn round it on the one, one across on two, a bow on three; all of it off with
/// one tug on four, which spins it like a top.
fn parcel(fx: &mut Fx, s: &Strike, ball: usize, c: P, way: f64) {
    let off_ = s.since(3.0);
    if off_ < 0.0 {
        let squeeze = fade(s.since(s.b.floor()), 0.2) * f64::from(s.b >= 0.0);
        for (i, a) in [way + PI / 2.0 + 0.25, way + 0.25].into_iter().enumerate() {
            let on = s.on(i as f64 - 0.08, i as f64 + 0.05);
            if on > 0.0 {
                strap(fx, c, a, on, 1.05 - 0.05 * squeeze);
            }
        }
        let tied = pop(s.on(1.9, 2.15));
        if tied > 0.05 {
            gift_bow(fx, (c.0, c.1 - 0.95), 0.92 * tied, 0.12 * sin(5.0 * s.t));
        }
        return;
    }
    let spin = eo(s.on(3.0, 4.4));
    fx.pose(
        ball,
        Pose {
            roll: 360.0 * 5.0 * spin,
            squash: -0.12 * bump(s.on(3.0, 3.5)),
            way,
            ..Pose::REST
        },
    );
    let fast = 1.0 - spin;
    for i in 0..3 {
        let a = 9.0 * TAU * spin + TAU * f64::from(i) / 3.0;
        let r = 1.35 + 0.22 * f64::from(i);
        fx.arc3(
            up(c, MID + 0.3),
            r,
            a,
            a + 1.9,
            0.2,
            [CREAM, TEAL, WHITE][i as usize],
            (2.0 * fast).min(1.0),
        );
    }
    confetti(fx, s, c, off_);
    // the bow is thrown off
    let u = seg(off_, 0.0, 0.75);
    if u < 1.0 {
        let at = (c.0 - 2.2 * u * cos(way), c.1 - 0.95 - 3.4 * bump(0.8 * u) + 1.6 * u);
        gift_bow(fx, at, 1.0 - ei(u), 7.0 * u);
    }
    // and it is dizzy
    for i in 0..3 {
        let k = pop(s.on(3.3, 3.6)) * (1.0 - ei(s.on(4.1, 4.4)));
        let a = 5.5 * s.age + TAU * f64::from(i) / 3.0;
        quaver(
            fx,
            up((c.0 + 1.5 * cos(a), c.1 - 1.0 + 0.5 * sin(a)), MID + 1.0),
            0.95 * k,
            0.2 * sin(a),
            TEAL_HI,
        );
    }
}

/// What is left of a ribbon, `age` seconds after it was torn.
fn confetti(fx: &mut Fx, s: &Strike, c: P, age: f64) {
    fx.scraps(up(c, 1.4), age, 1.1, 16, 7.0, TEAL, s.seed);
    fx.scraps(up(c, 1.4), age, 1.1, 14, 6.0, CREAM, s.seed + 5);
}

/// A turn of the ribbon round the ball at `c`, running at the angle `a`, `on` of the way round it.
fn strap(fx: &mut Fx, c: P, a: f64, on: f64, r: f64) {
    let half = 0.3;
    let end = (r * r - half * half).sqrt();
    let to = lerp(-end, end, on);
    let mut t = Tool::new(Place::page(MID + 0.5));
    let at = |x: f64, y: f64| off(c, a, x, y);
    t.slab(
        &[
            at(-end, -half),
            at(to, -half),
            at(to + 0.05, 0.0),
            at(to, half),
            at(-end, half),
            at(-end - 0.05, 0.0),
        ],
        CREAM,
    )
    .flat();
    for y in [-0.84, 0.84] {
        t.taper(&[at(-end, y * half), at(to, y * half)], 0.06, 0.06, TEAL)
            .flat();
    }
    t.taper(&[at(-end, 0.0), at(to, 0.0)], 0.018, 0.018, INK)
        .flat()
        .glass(0.3);
    for (i, y) in TUNE.iter().take(4).enumerate() {
        let x = -end + 0.28 + 0.5 * i as f64;
        if x < to - 0.1 {
            t.dot(at(x, 0.5 * y), 0.1, INK).flat();
        }
    }
    fx.tool(t);
}

/// The big bow on the parcel, its knot at `at`, `k` of its size: two loops, two ends.
fn gift_bow(fx: &mut Fx, at: P, k: f64, roll: f64) {
    let mut t = Tool::new(Place::facing(up(at, MID + 1.0), roll).scaled(k, k));
    for side in [-1.0, 1.0] {
        let x = |pts: &[P]| -> Vec<P> { pts.iter().map(|p| (side * p.0, p.1)).collect() };
        t.taper(
            &smooth(&x(&[(0.1, -0.05), (0.5, -0.55), (0.95, -0.7), (1.2, -1.2)]), 4),
            0.16,
            0.3,
            CREAM,
        );
        t.taper(
            &smooth(&x(&[(0.45, -0.5), (0.95, -0.7), (1.2, -1.2)]), 4),
            0.05,
            0.07,
            TEAL,
        )
        .flat();
        let round = [
            (0.1, 0.0),
            (0.7, 0.75),
            (1.5, 0.95),
            (1.85, 0.4),
            (1.5, -0.12),
            (0.7, -0.2),
            (0.1, 0.0),
        ];
        t.slab(&smooth(&x(&round), 4), CREAM);
        let hollow = [
            (0.75, 0.16),
            (1.15, 0.6),
            (1.55, 0.55),
            (1.5, 0.18),
            (1.1, 0.06),
            (0.75, 0.16),
        ];
        t.slab(&smooth(&x(&hollow), 4), TEAL_LO).flat();
        t.taper(
            &smooth(&x(&[(0.3, 0.32), (0.8, 0.72), (1.45, 0.82), (1.72, 0.42)]), 4),
            0.05,
            0.05,
            TEAL,
        )
        .flat();
    }
    t.oval((0.0, 0.02), 0.32, 0.36, TEAL);
    fx.tool(t);
}

/// What stays: the ribbon in loose curls round the ball's place, its tune still to be read.
fn unwrapped(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let k = 0.85 * s.on(3.2, 3.9);
    if k <= 0.02 {
        return;
    }
    let way = angle(s.me, m.at);
    let pts: Vec<P> = (0..=46)
        .map(|i| {
            let v = f64::from(i) / 46.0;
            let a = way + PI + 1.35 * TAU * v;
            polar(m.at, a, 3.0 - 1.15 * v + 0.35 * sin(5.0 * a))
        })
        .collect();
    let mut pen = fx.stain();
    pen.stroke(&pts, 1.1, 0.9, hex(0x8a745c), 0.5 * k)
        .stroke(&pts, 0.98, 0.78, hex(0xf3e2bd), k);
    for y in [-0.42, 0.42] {
        pen.stroke(&beside(&pts, y, 0.8 * y), 0.09, 0.08, TEAL_LO, 0.75 * k);
    }
    for y in [-0.2, 0.0, 0.2] {
        pen.stroke(&beside(&pts, y, 0.8 * y), 0.04, 0.04, INK, 0.45 * k);
    }
    for (i, j) in (2..pts.len() - 2).step_by(3).enumerate() {
        let a = angle(pts[j - 1], pts[j + 1]);
        let p = off(pts[j], a, 0.0, 0.8 * TUNE[i % TUNE.len()]);
        pen.disc(p, 0.12, WET, 0.8 * k);
        pen.line(p, off(p, a, 0.0, -0.4), 0.05, WET, 0.8 * k);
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
