//! ACOUSTIC's show ([`Show`]): that guy with the guitar has lost his pick. He looks for it everywhere; it is red, it is big,
//! and it sticks on top of his own ball the whole time. SMASH HIT, JUST TUNING and LOST PICK come from his new world in
//! Boxing; its giant hand has no place in the bar, so there is WRONG PICK instead.
//!
//! - ordinary [`smash_hit`]: he throws a whole guitar at the enemy, one of three ways by count. The ball bursts up through its
//!   belly, wears it and makes it go round as a hula hoop, its neighbours skip over the neck, and at the end of that the
//!   lodger has the ride of its life, a mouse with its bundle or a snail; or it slips in under the ball, which bounces on
//!   its strings, higher each time, with a dust bunny; or it is an axe, and the
//!   ball stands on the chopping block: two halves, that clap together again and get a plaster.
//! - LV2 [`just_tuning`]: a tuning key as big as the ball, two loops like a wind-up toy's and a bit of string, goes into the
//!   enemy's side, and he tunes it. Creak, creak, creak: out jump four wheels, a nose with lamps, a tail with a wing. Let go,
//!   and it is a toy racing car with the ball at the wheel: it races round its mat till it has run down, and loses a wheel.
//!   (If the ball bursts at once, its four wheels roll away, and the last one comes back to the bare mat and lies down there
//!   like a coin.)
//! - LV3 [`wrong_pick`]: he needs a pick. He gets a toothpick (with cheese), a pickaxe, and a pickup truck, which picks the
//!   enemy up.
//! - LOW [`lost_pick`]: a guitar as big as the page is shaken out: a coin, the other sock, and then every pick there is, but
//!   for the red one. That one flies off his own head, and comes down on the head of the last enemy it buried.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, MID, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, hex, jagged, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(smash_hit).hit(Hit {
        star: 0.0,
        dust: 1.2,
        ..Hit::FULL
    }),
    lv2: Act::new(just_tuning).marks(tracks),
    lv3: Act::new(wrong_pick),
    low: Act::new(lost_pick).marks(litter).hit(Hit {
        star: 0.0,
        light: 0.4,
        ..Hit::FULL
    }),
    wears: None,
};

/// The one thing he owns that is red.
const RED: Col = hex(0xe5283a);
const CHROME: Col = hex(0xc3cede);
const CHROME_LO: Col = hex(0x7b879e);
const EBONY: Col = hex(0x4a2c25);
const BONE: Col = hex(0xf5ecd8);
const GOLD: Col = hex(0xf2bd3c);
const TEAL: Col = hex(0x2aa198);
const WOOD: Col = hex(0xc8894a);

// ---- The man

/// A pick's outline round `c`, its tip down (its own page looks up), about `r` from its middle to its corners.
fn plectrum(c: P, r: f64, roll: f64, n: u32) -> Vec<P> {
    let fourth = |x: f64| {
        let x = x.max(0.0) * x.max(0.0);
        x * x
    };
    (0..n)
        .map(|i| {
            let a = f64::from(i) * TAU / f64::from(n);
            let sum = fourth(cos(a - 0.5 * PI)) + fourth(cos(a + PI / 6.0)) + fourth(cos(a + 5.0 * PI / 6.0));
            let out = r / (1.45 * sum.sqrt().sqrt());
            let y = out * sin(a);
            let (x, y) = (out * cos(a), if y < 0.0 { 1.2 * y } else { 0.95 * y });
            (c.0 + x * cos(roll) - y * sin(roll), c.1 + x * sin(roll) + y * cos(roll))
        })
        .collect()
}

/// One pick, big enough to be looked at.
fn pick(fx: &mut Fx, at: P3, r: f64, roll: f64, col: Col) {
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(&plectrum((0.0, 0.0), r, 0.0, 30), col)
        .oval((-0.28 * r, 0.42 * r), 0.34 * r, 0.12 * r, mix(col, WHITE, 0.8))
        .flat();
    fx.tool(t);
}

/// Where the pick sits on him while he stands as `pose` has him, and how crooked.
fn seat(s: &Strike, pose: Pose) -> (P3, f64) {
    let out = 1.02 * pose.size;
    let lean = -0.42 * s.dir();
    let at = (
        s.me.0 + pose.off.0 + out * sin(lean),
        s.me.1 + pose.off.1 - out * cos(lean),
    );
    (up(at, MID + 1.2 + pose.lift), lean - 0.15 * s.dir())
}

/// Him, as he moves now, with the pick on his head.
fn man(fx: &mut Fx, s: &Strike, pose: Pose) {
    fx.pose(s.who, pose);
    let (at, roll) = seat(s, pose);
    let k = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(4.2, 4.5)));
    if k > 0.05 {
        pick(fx, at, 0.62 * k, roll + 0.12 * sin(s.t * 3.0), RED);
    }
}

/// How he stands when nothing else is said: he looks about for it, left, right, on every other beat.
fn looking(s: &Strike) -> Pose {
    let half = (s.b * 0.5).floor();
    let to = if half % 2.0 == 0.0 { 1.0 } else { -1.0 };
    let u = eio(seg(0.5 * s.b - half, 0.0, 0.25));
    let x = lerp(-to, to, u);
    Pose {
        off: (0.16 * x, 0.0),
        roll: 16.0 * x,
        way: 0.0,
        ..Pose::REST
    }
}

// ---- The guitar

/// What a guitar is made of.
#[derive(Clone, Copy)]
struct Skin {
    top: Col,
    edge: Col,
    guard: Col,
}

/// The three he can spare, and the one he cannot.
const SKINS: [Skin; 3] = [
    Skin {
        top: hex(0xeebd72),
        edge: hex(0x9c5a2c),
        guard: hex(0x7a3b22),
    },
    Skin {
        top: hex(0xf8f1e2),
        edge: hex(0x3a63c2),
        guard: hex(0x6f9df0),
    },
    Skin {
        top: hex(0x4fb3a5),
        edge: hex(0x23655f),
        guard: hex(0xf6e6b8),
    },
];
const BIGGEST: Skin = Skin {
    top: hex(0xf0a94a),
    edge: hex(0x8e4422),
    guard: hex(0x6b2c1c),
};

/// Half its outline, from its end to where the neck goes in: its middle is that of its lower half, its neck runs along x.
const SIDE: [P; 10] = [
    (-1.66, 0.0),
    (-1.56, 0.78),
    (-1.1, 1.42),
    (-0.2, 1.72),
    (0.66, 1.5),
    (1.34, 1.08),
    (1.95, 1.02),
    (2.6, 1.16),
    (3.08, 0.9),
    (3.24, 0.36),
];
/// Where its sound hole is, where its neck ends and where its head does.
const HOLE: f64 = 1.62;
const NUT: f64 = 5.2;
const HEAD: f64 = 6.35;

/// Its outline, all round.
fn outline(k: f64) -> Vec<P> {
    let half = smooth(&SIDE, 4);
    let mid = 0.8;
    let out = |&(x, y): &P| (mid + (x - mid) * k, y * k);
    let mut pts: Vec<P> = half.iter().map(out).collect();
    pts.extend(half.iter().rev().map(|p| out(&(p.0, -p.1))));
    pts
}

/// Its head, with the six pegs.
fn head(t: &mut Tool, at: &impl Fn(f64, f64) -> P) {
    for i in 0..3 {
        for up_side in [-1.0, 1.0] {
            let c = (5.5 + 0.3 * f64::from(i), 0.62 * up_side);
            let peg: Vec<P> = (0..12)
                .map(|j| polar(c, f64::from(j) * TAU / 12.0, 0.14))
                .map(|p| at(p.0, p.1))
                .collect();
            t.slab(&peg, CHROME);
        }
    }
    let head = [
        (NUT, -0.27),
        (5.4, -0.44),
        (HEAD, -0.5),
        (6.2, 0.0),
        (HEAD, 0.5),
        (5.4, 0.44),
        (NUT, 0.27),
    ];
    t.slab(&head.map(|p| at(p.0, p.1)), EBONY);
}

/// Its neck, over the body, with its frets.
fn neck(t: &mut Tool, at: &impl Fn(f64, f64) -> P) {
    let bar = |x0: f64, y0: f64, x1: f64, y1: f64| [at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)];
    t.slab(&bar(2.3, -0.27, NUT + 0.05, 0.27), EBONY);
    for x in [2.8, 3.35, 3.85, 4.3, 4.72] {
        t.slab(&bar(x, -0.27, x + 0.07, 0.27), CHROME).flat();
    }
    t.slab(&bar(NUT - 0.05, -0.29, NUT + 0.08, 0.29), BONE).flat();
}

/// Draws a guitar into `t`; `turn` takes a point of its page (the neck along x) to the tool's, `k` times as big.
fn guitar(t: &mut Tool, skin: Skin, k: f64, whole: bool, turn: impl Fn(P) -> P) {
    let at = |x: f64, y: f64| turn((k * x, k * y));
    let poly = |pts: &[P]| -> Vec<P> { pts.iter().map(|&(x, y)| at(x, y)).collect() };
    let bar = |x0: f64, y0: f64, x1: f64, y1: f64| poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
    let round = |x: f64, y: f64, r: f64| -> Vec<P> {
        poly(
            &(0..24)
                .map(|i| polar((x, y), f64::from(i) * TAU / 24.0, r))
                .collect::<Vec<_>>(),
        )
    };
    head(t, &at);
    t.slab(&poly(&outline(1.0)), skin.edge);
    t.slab(&poly(&outline(0.92)), skin.top);
    t.slab(
        &poly(&[
            (0.75, -0.6),
            (1.5, -0.62),
            (2.2, -0.36),
            (2.1, -0.9),
            (1.3, -0.92),
            (0.5, -1.15),
            (0.35, -0.85),
        ]),
        skin.guard,
    )
    .flat();
    t.slab(&round(HOLE, 0.0, 0.68), skin.guard).flat();
    t.slab(&round(HOLE, 0.0, 0.54), hex(0x1d1420)).flat();
    if whole {
        t.slab(&bar(-0.35, -0.72, -0.05, 0.72), EBONY);
    }
    neck(t, &at);
    if whole {
        for i in 0..4 {
            let y = 0.12 * (f64::from(i) - 1.5);
            t.slab(&bar(-0.2, y - 0.02, 5.6, y + 0.02), BONE).flat();
        }
    }
}

// ---- What is in a guitar

/// A striped sock, its toe to the right.
fn sock(t: &mut Tool, col: Col) {
    t.taper(&[(0.0, 0.75), (0.0, 0.0), (0.12, -0.2), (0.6, -0.3)], 0.27, 0.27, BONE)
        .bar(-0.3, 0.72, 0.3, 0.98, col)
        .bar(-0.27, 0.36, 0.27, 0.54, col)
        .dot((0.68, -0.31), 0.25, col);
}

/// A bunch of keys on a ring.
fn keys(t: &mut Tool) {
    for (roll, col) in [(-0.5, GOLD), (0.35, CHROME)] {
        let at = |x: f64, y: f64| {
            let (x, y) = (x, y - 0.35);
            (x * cos(roll) - y * sin(roll), 0.35 + x * sin(roll) + y * cos(roll))
        };
        t.rod(at(0.0, 0.0), at(0.0, -0.95), 0.09, col)
            .slab(&[at(0.0, -0.9), at(0.32, -0.9), at(0.32, -0.7), at(0.0, -0.7)], col)
            .dot(at(0.0, -0.05), 0.26, col)
            .dot(at(0.0, -0.05), 0.1, INK)
            .flat();
    }
    t.dot((0.0, 0.5), 0.24, CHROME_LO).dot((0.0, 0.5), 0.12, BONE).flat();
}

/// A comb.
fn comb(t: &mut Tool) {
    t.bar(-0.75, 0.05, 0.75, 0.36, TEAL);
    for i in 0..7 {
        let x = -0.7 + 0.21 * f64::from(i);
        t.bar(x, -0.4, x + 0.12, 0.1, TEAL);
    }
}

/// Something small that lived in it, `x` going the way `to` (1 or -1), `step` seconds into its walk.
fn lodger(fx: &mut Fx, at: P3, to: f64, which: u64, step: f64) {
    let hop = bump((step * 3.4).fract());
    let mut t = Tool::new(Place::facing((at.0, at.1 - 0.16 * hop, at.2), 0.0).scaled(1.15 * to, 1.15));
    match which {
        0 => {
            let grey = hex(0x9a94a6);
            let pink = hex(0xf2a9b0);
            let leg = 0.16 * sin(step * 21.0);
            t.taper(&[(-0.4, -0.2), (-0.8, -0.24), (-1.05, 0.02)], 0.07, 0.03, pink)
                .rod((-0.2, -0.3), (-0.2 + leg, -0.56), 0.07, pink)
                .rod((0.18, -0.3), (0.18 - leg, -0.56), 0.07, pink)
                .oval((0.0, -0.08), 0.52, 0.4, grey)
                .dot((0.14, 0.44), 0.25, grey)
                .dot((0.14, 0.44), 0.14, pink)
                .flat()
                .oval((0.48, 0.14), 0.36, 0.27, grey)
                .dot((0.84, 0.1), 0.08, pink)
                .dot((0.56, 0.22), 0.06, INK)
                .flat()
                .rod((0.42, -0.2), (-0.78, 0.66), 0.05, WOOD)
                .dot((-0.86, 0.6), 0.36, hex(0x3f74c9))
                .dot((-0.98, 0.7), 0.06, WHITE)
                .flat()
                .dot((-0.76, 0.52), 0.06, WHITE)
                .flat();
        }
        1 => {
            let fluff = hex(0xb9b4c6);
            let pts: Vec<P> = (0..22)
                .map(|i| {
                    polar(
                        (0.0, 0.0),
                        f64::from(i) * TAU / 22.0,
                        if i % 2 == 0 { 0.62 } else { 0.48 },
                    )
                })
                .collect();
            t.oval((-0.2, 0.72), 0.13, 0.4, fluff)
                .oval((0.18, 0.72), 0.13, 0.4, fluff)
                .slab(&pts, fluff)
                .dot((0.02, 0.12), 0.08, INK)
                .flat()
                .dot((0.36, 0.12), 0.08, INK)
                .flat()
                .dot((0.2, -0.04), 0.06, hex(0xf2a9b0))
                .flat();
        }
        _ => {
            let skin = hex(0xc9b25e);
            let shell = hex(0xb06a3c);
            t.taper(
                &[(-0.75, -0.42), (0.3, -0.42), (0.62, -0.2), (0.74, 0.12)],
                0.12,
                0.17,
                skin,
            )
            .rod((0.72, 0.2), (0.62, 0.56), 0.045, skin)
            .rod((0.82, 0.2), (0.96, 0.52), 0.045, skin)
            .dot((0.62, 0.58), 0.08, INK)
            .dot((0.96, 0.54), 0.08, INK)
            .dot((-0.12, 0.02), 0.52, shell)
            .dot((-0.06, 0.0), 0.33, mix(shell, WHITE, 0.45))
            .flat()
            .dot((-0.02, -0.02), 0.17, shell)
            .flat();
        }
    }
    fx.tool(t);
}

// ---- SMASH HIT

/// From here on it is the hit's own frame.
const EVE: f64 = -0.017;

/// Beats from the hit on the video's clock, which runs on while the picture stands still on the one.
fn clock(s: &Strike) -> f64 {
    s.now / s.beat
}

/// Above this row of the page the picture ends before one could hold a guitar up.
const TOP: f64 = 9.0;

/// The splinters that stand up round a ball that came through a guitar.
fn splinters(fx: &mut Fx, c: P, out: f64, seed: u64) {
    let mut t = Tool::new(Place::facing(up(c, MID + 0.1), 0.0));
    for i in 0..11_u64 {
        let a = (i as f64 + 0.4 * rnd2(seed, i)) * TAU / 11.0;
        let long = 1.0 + out * (0.34 + 0.3 * rnd(seed + 3, i));
        t.slab(
            &[
                polar((0.0, 0.0), a - 0.17, 0.98),
                polar((0.0, 0.0), a + 0.05 * rnd2(seed, i + 40), long),
                polar((0.0, 0.0), a + 0.17, 0.98),
            ],
            if i % 3 == 0 { hex(0xe2a765) } else { hex(0xf8dca6) },
        );
    }
    fx.tool(t);
}

/// Three things one can do to somebody with a guitar.
#[derive(Clone, Copy, PartialEq)]
enum Use {
    /// Over the head: he wears it.
    Hat,
    /// Under the feet: he bounces on its strings.
    Trampoline,
    /// It is an axe, and he stands on the block.
    Axe,
}

fn smash_hit(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let blow = s.blows.first();
    let c = blow.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let dome = blow.is_some_and(|b| b.shielded);
    // (a dome, or nobody at all: it breaks on that as a guitar does)
    let plain = blow.is_none_or(|b| b.shielded || b.kind != HitKind::Own);
    let (what, skin) = match s.nth % 3 {
        1 if !plain => (Use::Trampoline, SKINS[2]),
        2 if !plain => (Use::Axe, SKINS[1]),
        0 => (Use::Hat, SKINS[0]),
        k => (Use::Hat, SKINS[3 - k]),
    };
    // body first, its neck trailing back to him, and always a little up the page
    let lies = angle(c, s.me) - 0.35 * s.dir();
    let n = clock(s);
    // where its body is as it lands: round him, under him, or with its edge on him
    let lands = if what == Use::Axe { polar(c, lies, BITES) } else { c };
    if what == Use::Axe {
        block(fx, s, c, n);
    }
    thrown(fx, s, shot, skin, lands, lies, what);
    if s.now >= EVE {
        match what {
            Use::Hat => worn(fx, s, c, lies, skin, 2 * ((s.nth as u64 / 3) % 2), n, dome),
            Use::Trampoline => bounces(fx, s, c, lies, skin, n),
            Use::Axe => split(fx, s, c, lies, skin, n),
        }
    }
    // what was in it flies on, and hangs there
    for piece in s.shots.iter().filter(|p| p.from_hit) {
        // (while the picture stands still they are still in the guitar)
        if piece.gone < 0.02 {
            continue;
        }
        let u = eo(seg(piece.gone, 0.0, piece.gone - piece.age));
        let (at, h, roll) = if piece.flies() {
            (piece.head, MID + 1.0 + 3.0 * bump(u), 9.0 * piece.gone)
        } else {
            let slip = ei(seg(piece.age / s.beat, 1.6, 2.2));
            let rest = off(piece.at(1.0).0, piece.way, 0.25, 0.0);
            (
                (rest.0, rest.1 + 1.6 * slip),
                MID + 0.6,
                0.35 * ring(piece.age, 5.0, 0.8) + 0.3,
            )
        };
        let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(1.2, 1.2));
        match (what, s.nth % 3) {
            (Use::Axe, _) => firewood(&mut t),
            (Use::Trampoline, _) => keys(&mut t),
            (_, 0) => sock(&mut t, TEAL),
            _ => comb(&mut t),
        }
        fx.tool(t);
    }
}

/// He takes one out from behind his back, swings it back over his head, and lets it go: over the page, end over end, until its
/// body is at `lands` and its neck points along `lies`.
fn thrown(fx: &mut Fx, s: &Strike, shot: &Shot, skin: Skin, lands: P, lies: f64, what: Use) {
    let held = s.on(-3.6, -3.1);
    // over his head; in the top row it hangs under him, or the picture's edge has it
    let over = if s.me.1 < TOP { 0.5 * PI } else { -0.5 * PI };
    let swing = if s.me.1 < TOP { -s.dir() } else { s.dir() };
    let mut pose = looking(s);
    if s.b < -2.0 {
        let lift = eo(s.on(-3.1, -2.7));
        let back = ei(s.on(-2.5, -2.05));
        let way = over + swing * (0.75 - 0.6 * lift - 1.0 * back + 0.08 * ring(s.since(-2.7).max(0.0), 4.0, 0.4));
        let hand = polar(s.me, way, 0.5 + 0.4 * lift);
        let k = 0.95 * pop(held);
        let mut t = Tool::new(Place::page(1.2 + 3.0 * lift));
        guitar(&mut t, skin, k, true, |p| off(hand, way, (NUT - 0.4) * k - p.0, -p.1));
        fx.tool(t);
        pose = Pose {
            off: polar((0.0, 0.0), s.way, 0.25 * lift - 0.5 * back),
            squash: 0.12 * bump(held) - 0.12 * back,
            way: s.way,
            ..Pose::REST
        };
    } else if s.b < 0.0 {
        pose = Pose {
            off: polar((0.0, 0.0), s.way, 0.6 * fade(shot.gone, 0.4)),
            ..Pose::REST
        };
    }
    man(fx, s, pose);
    if shot.flies() && s.now < EVE {
        // out of the very swing he had it in
        let u = ei(shot.u).max(0.55 * shot.u);
        let back = over - 0.85 * swing;
        let from = polar(s.me, back, 0.9 + 0.95 * (NUT - 0.4));
        let turns = TAU + (swing * (lies - back - PI)).rem_euclid(TAU);
        let spin = back + PI + swing * turns * u;
        // (it turns about where it is heaviest)
        let heavy = |c: P, a: f64| polar(c, a, 1.4);
        let mid = along(heavy(from, back + PI), heavy(lands, lies), u);
        fx.streaks(
            up(mid, MID),
            angle(s.me, lands),
            2.6,
            1.3,
            WHITE,
            0.6 * seg(u, 0.0, 0.2),
        );
        // (one that slips in under him comes down low)
        let low = if what == Use::Trampoline { 0.9 } else { MID + 0.6 };
        let mut t = Tool::new(Place::page(lerp(4.2, low, u) + 3.0 * bump(u)));
        guitar(&mut t, skin, lerp(0.95, 1.0, u), true, |p: P| {
            off(mid, spin, p.0 - 1.4, p.1)
        });
        fx.tool(t);
    }
}

/// It has slipped in under the ball, and he bounces on its strings, higher each time, and turns over in the air; and with him,
/// at the other end, a dust bunny out of the sound hole.
fn bounces(fx: &mut Fx, s: &Strike, c: P, lies: f64, skin: Skin, n: f64) {
    let Some(first) = s.blows.first() else { return };
    // when he comes down: on the beats, and on his own mat at last; or where a blow bursts him
    let bursts = s
        .blows
        .iter()
        .find(|b| b.ball == first.ball && b.popped)
        .map(|b| s.b - b.age / s.beat);
    let mut downs = vec![0.0, 1.0, 2.0, 3.0];
    if let Some(at) = bursts {
        downs.retain(|d| *d < at - 0.05);
        downs.push(at);
    }
    let since = n - downs.iter().rfind(|d| n >= **d).copied().unwrap_or(0.0);
    // the guitar gives under him and springs back; then it slips out and goes home
    let on_it = n < 2.95;
    let give = if on_it { fade(since, 0.45) } else { 0.0 };
    let home = ei(seg(n, 2.55, 3.45));
    let at = along(c, s.me, home);
    let way = lies + 0.09 * ring(since * s.beat, 3.0, 0.6) * f64::from(u8::from(on_it)) + 5.0 * home * s.dir();
    let k = (1.0 - 0.06 * give) * (1.0 - 0.75 * seg(n, 3.2, 3.5));
    let turn = |p: P| off(at, way, p.0, p.1);
    if n < 3.5 {
        let mut t = Tool::new(Place::page(0.8));
        guitar(&mut t, skin, k, true, turn);
        fx.tool(t);
        // its strings, still ringing
        for i in 0..4 {
            let y = 0.3 * (f64::from(i) - 1.5);
            let swing = (0.16 + 0.42 * give) * give;
            let line: Vec<(P, f64)> = (0..=14)
                .map(|j| {
                    let x = lerp(-0.6, 4.6, f64::from(j) / 14.0);
                    let wave = bump(f64::from(j) / 14.0) * swing * sin(s.t * 90.0 + 1.7 * f64::from(i));
                    (turn((k * x, k * (y + wave))), 0.05)
                })
                .collect();
            fx.band(1.0, line, WHITE, 0.6, true, 1.0);
        }
        // and the ring of it
        for side in [-1.0, 1.0] {
            if give > 0.05 && n >= 0.0 {
                let a = way + side * 0.5 * PI;
                fx.arc3(
                    up(c, 1.2),
                    2.0 + 1.3 * (1.0 - give),
                    a - 0.5,
                    a + 0.5,
                    0.13,
                    WHITE,
                    give,
                );
            }
        }
    }
    let gone = s.blows.iter().any(|b| b.ball == first.ball && b.popped && b.landed());
    if !gone {
        // up he goes: a little, more, and once more, over and over
        let i = downs.iter().rposition(|d| n >= *d).unwrap_or(0);
        if let Some(&next) = downs.get(i + 1) {
            let from = if i == 0 { s.held / s.beat } else { downs[i] };
            let long = next - downs[i];
            let u = seg(n, from, next);
            let high = [2.1, 3.0, 2.2][i.min(2)] * long.min(1.0);
            let whole = [1.0, 2.0, 1.0][i.min(2)];
            fx.pose(
                first.ball,
                Pose {
                    off: (0.0, -high * bump(u)),
                    lift: 1.7 * high * bump(u),
                    squash: 0.16 * bump(seg(u, 0.0, 0.35)) - 0.24 * fade(u, 0.12),
                    way: 0.5 * PI,
                    roll: 360.0 * whole * u * s.dir(),
                    ..Pose::REST
                },
            );
        } else {
            fx.pose(
                first.ball,
                Pose {
                    squash: -0.22 * ring((n - 3.0) * s.beat, 3.0, 0.5),
                    way: 0.5 * PI,
                    ..Pose::REST
                },
            );
        }
    }
    // the dust bunny
    if n > 0.1 && n < 3.5 {
        let u = since.clamp(0.0, 1.0);
        let up_ = if on_it { bump(seg(u, 0.04, 0.96)) } else { 0.0 };
        let seat = turn((4.1 * k, 0.0));
        let to = if cos(lies) >= 0.0 { -1.0 } else { 1.0 };
        let small = pop(seg(n, 0.1, 0.4)) * (1.0 - home);
        if small > 0.1 {
            let hop = (seat.0, seat.1 - 0.5 - 2.4 * up_, MID + 0.8 + 2.0 * up_);
            lodger(fx, hop, to, 1, 0.0);
        }
    }
}

/// How far from the ball's middle the axe's is as it strikes, and once it has bitten.
const BITES: f64 = 2.62;
const BITTEN: f64 = 1.72;

/// The chopping block that comes up under the enemy: cream wood with its rings, bark all round. It sinks away in the end.
fn block(fx: &mut Fx, s: &Strike, c: P, n: f64) {
    let k = pop(s.on(-1.75, -1.45)) * (1.0 - ei(seg(n, 3.35, 3.8)));
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(0.35));
    let bark: Vec<P> = (0..28)
        .map(|i| {
            let a = f64::from(i) * TAU / 28.0;
            polar(
                c,
                a,
                k * (2.3 + 0.1 * sin(3.0 * a) + if i % 2 == 0 { 0.09 } else { -0.07 }),
            )
        })
        .collect();
    t.slab(&bark, hex(0x6b3d22));
    t.dot(c, 1.92 * k, hex(0xffe6b8));
    for (r, col) in [
        (1.6, 0xc98a48),
        (1.46, 0xffe6b8),
        (1.12, 0xc98a48),
        (0.98, 0xffe6b8),
        (0.6, 0xc98a48),
        (0.46, 0xffe6b8),
    ] {
        t.dot((c.0 + 0.08, c.1 - 0.05), r * k, hex(col)).flat();
    }
    if n > 0.0 {
        // the cut in it
        let a = angle(c, s.me) - 0.35 * s.dir();
        let long = 1.5 * eo(seg(n, 0.1, 0.25)) * k;
        t.slab(
            &[
                polar(c, a, long),
                off(c, a, 0.0, 0.13),
                polar(c, a + PI, long),
                off(c, a, 0.0, -0.13),
            ],
            hex(0x4a2a1c),
        )
        .flat();
    }
    fx.tool(t);
    fx.dust(c, 2.0, seg(s.since(-1.6), 0.0, 0.45), s.seed + 61);
}

/// Half a ball, its round side along `way` from `at`; `open` how much of the cut one sees.
fn half_ball(fx: &mut Fx, at: P3, way: f64, open: f64, glass: Col) {
    let mut t = Tool::new(Place::along(at, way));
    let round: Vec<P> = (0..=12)
        .map(|i| polar((0.0, 0.0), PI * (f64::from(i) / 12.0 - 0.5), 1.04))
        .collect();
    t.slab(&round, glass);
    t.oval((0.66, 0.32), 0.13, 0.2, mix(glass, WHITE, 0.85)).flat();
    let face = 0.1 + 0.34 * open;
    t.oval((0.0, 0.0), face, 1.04, hex(0xfff6df));
    t.oval((0.0, 0.0), 0.68 * face, 0.8, mix(glass, WHITE, 0.45)).flat();
    t.oval((0.0, 0.0), 0.3 * face, 0.34, mix(glass, INK, 0.45)).flat();
    fx.tool(t);
}

/// Chop: the axe goes through him into the block and stays there, and he falls in two halves, that rock on their backs. They
/// look at each other, hop together, clap, and a plaster goes on it. Where he burst, the block puts out a leaf.
fn split(fx: &mut Fx, s: &Strike, c: P, lies: f64, skin: Skin, n: f64) {
    let Some(first) = s.blows.first() else { return };
    let since = s.now - s.held;
    let cut = eo(seg(since, 0.0, 0.07));
    let gone = s.blows.iter().any(|b| b.ball == first.ball && b.popped && b.landed());
    // the axe, still trembling; then it is pulled out and lies beside the block, so that one sees what it did
    let out = eio(seg(n, 0.6, 1.0));
    let home = ei(seg(n, 2.75, 3.5));
    let at = along(polar(c, lies, lerp(BITES, BITTEN, cut) + 2.7 * out), s.me, home);
    let way = lies + 0.14 * ring(since.max(0.0), 6.0, 0.7) + 4.0 * home * s.dir();
    if n < 3.5 {
        let k = 1.0 - 0.75 * seg(n, 3.2, 3.5);
        let mut t = Tool::new(Place::page(if cut < 1.0 { MID + 0.4 } else { 1.2 }));
        guitar(&mut t, skin, k, true, |p: P| off(at, way, p.0, p.1));
        fx.tool(t);
    }
    fx.chips(up(c, MID + 1.0), None, s.age, 0.9, 12, 7.5, hex(0xffe3ad), s.seed);
    if gone {
        // a leaf, and another one
        let k = pop(seg(s.b, 1.3, 1.7)) * (1.0 - ei(seg(n, 3.3, 3.7)));
        if k > 0.05 {
            let mut t = Tool::new(Place::facing(up((c.0, c.1 + 0.2), MID), 0.1 * sin(3.0 * s.t)).scaled(k, k));
            let green = hex(0x6fce4a);
            t.taper(&[(0.0, 0.0), (0.06, 0.7), (0.0, 1.25)], 0.13, 0.09, green);
            for side in [-1.0, 1.0] {
                t.slab(
                    &[
                        (0.0, 1.15),
                        (0.45 * side, 1.75),
                        (1.15 * side, 1.95),
                        (0.95 * side, 1.35),
                        (0.4 * side, 1.1),
                    ],
                    green,
                );
            }
            fx.tool(t);
        }
        return;
    }
    if since <= 0.0 {
        return;
    }
    // apart, and together again
    let back = eio(seg(n, 2.35, 2.75));
    if n < 2.75 {
        let wide = lerp(0.12, 1.42, pop(seg(since, 0.0, 0.22))) * (1.0 - back);
        let hop = bump(back) + 0.7 * bump(seg(since, 0.0, 0.22));
        let rocks = 0.34 * ring(since, 2.4, 1.5) * (1.0 - back);
        // (they shiver a little before they dare)
        let shiver = 0.05 * sin(70.0 * s.t) * bump(seg(n, 1.7, 2.3));
        for side in [-1.0, 1.0] {
            let to = lies + side * 0.5 * PI;
            let at = off(c, to, wide + shiver, -0.25 * side * wide);
            let at = (at.0, at.1 - 0.5 * hop);
            let open = (1.0 - back) * eo(seg(since, 0.05, 0.25));
            half_ball(fx, up(at, MID + 0.5 + 1.5 * hop), to + side * rocks, open, first.glass);
        }
        fx.pose(
            first.ball,
            Pose {
                size: 0.0,
                ..Pose::REST
            },
        );
        return;
    }
    // clap
    let clap = n - 2.75;
    fx.dust(c, 1.6, seg(clap * s.beat, 0.0, 0.4), s.seed + 62);
    let pose = Pose {
        squash: -0.24 * ring(clap * s.beat, 3.0, 0.5),
        way: lies + 0.5 * PI,
        ..Pose::REST
    };
    fx.pose(first.ball, pose);
    let k = pop(seg(clap, 0.12, 0.3)) * (1.0 - ei(s.on(4.1, 4.4)));
    if k > 0.05 {
        // (one, across the crack)
        let mut t = Tool::new(Place::facing(up(c, MID + 1.0), lies + 0.5 * PI).scaled(k, k));
        t.slab(&chip((-0.92, -0.29), (0.92, 0.29), 0.2), hex(0xffbf94));
        t.bar(-0.3, -0.21, 0.3, 0.21, hex(0xfff3e0)).flat();
        for x in [-0.66, -0.48, 0.48, 0.66] {
            t.dot((x, 0.0), 0.05, hex(0xc9764e)).flat();
        }
        fx.tool(t);
    }
}

/// A split log.
fn firewood(t: &mut Tool) {
    t.slab(&chip((-0.8, -0.36), (0.62, 0.36), 0.12), hex(0x9a5f33));
    t.oval((0.62, 0.0), 0.26, 0.38, hex(0xffe3ad));
    t.oval((0.62, 0.0), 0.12, 0.2, hex(0xd9a35f)).flat();
    t.bar(-0.6, 0.02, 0.2, 0.09, hex(0x5e351d)).flat();
}

/// How often the guitar has gone round him at the beat `n`, and how fast it goes (1 at its fastest): it gets going, goes
/// round, and runs out.
fn goes_round(n: f64) -> (f64, f64) {
    const SOFT: f64 = 0.3;
    let u = seg(n, 1.05, 3.2);
    let v = u.min(1.0 - u);
    let slow = v * v / (2.0 * SOFT * (1.0 - SOFT));
    let far = if u < SOFT {
        slow
    } else if u > 1.0 - SOFT {
        1.0 - slow
    } else {
        (u - 0.5 * SOFT) / (1.0 - SOFT)
    };
    (2.0 * far, (v / SOFT).min(1.0))
}

/// The ball looks out of the guitar it wears; its lodger moves out.
#[allow(clippy::too_many_arguments)]
fn worn(fx: &mut Fx, s: &Strike, c: P, lies: f64, skin: Skin, which: u64, n: f64, dome: bool) {
    let popped = s.blows.first().is_some_and(|b| b.popped);
    let on = s
        .blows
        .first()
        .filter(|b| b.landed() && !b.popped && !b.shielded && b.kind == HitKind::Own);
    // it rocks on him, and falls in two in the end
    let rock = 0.16 * ring(s.now, 3.0 / s.beat / 2.0, 1.6 * s.beat);
    let apart = ei(s.on(3.3, 4.0)) + if dome { 1.4 * eo(s.on(0.0, 1.0)) } else { 0.0 };
    // and what does one do with a ring round one's belly? One makes it go round
    let hula = on.is_some();
    let (rounds, going) = if hula { goes_round(n) } else { (0.0, 0.0) };
    let way = lies + rock + s.dir() * TAU * rounds;
    let h = 1.25;
    let jolt = 1.0 + 0.1 * fade(s.now, 0.12);
    for up_side in [1.0, -1.0] {
        let mut t = Tool::new(Place::page(h));
        let slip = 0.9 * apart * up_side;
        let turn = |p: P| off(c, way + 0.1 * apart * up_side, p.0, p.1 + slip);
        if apart == 0.0 {
            if up_side < 0.0 {
                break;
            }
            guitar(&mut t, skin, jolt, false, turn);
        } else {
            half(&mut t, skin, up_side, turn);
        }
        if on.is_some() || popped {
            t.slab(
                &jagged((c.0, c.1 + 0.02), 1.32, 11, 0.86, 0.1, 0.0, s.seed),
                hex(0x24161c),
            )
            .flat();
        }
        fx.tool(t);
    }
    if let Some(b) = on {
        // (he keeps it up with his hips, always away from the neck; whoever sits near enough skips over that)
        fx.pose(
            b.ball,
            Pose {
                off: polar((0.0, 0.0), way + PI, 0.34 * going),
                roll: -40.0 * ring(s.now, 1.5 / s.beat, 1.6 * s.beat) + 16.0 * going * sin(way),
                ..Pose::REST
            },
        );
        for f in s.foes.iter().filter(|f| f.ball != b.ball && dist(c, f.at) < HEAD + 0.6) {
            let short = turn(angle(c, f.at), way, 1.0) - angle(c, f.at);
            let hop = going * bump(seg(short * s.dir(), -1.5, 1.1));
            fx.pose(
                f.ball,
                Pose {
                    off: (0.0, -0.75 * hop),
                    lift: 2.2 * hop,
                    squash: 0.14 * hop,
                    way: 0.5 * PI,
                    ..Pose::REST
                },
            );
        }
        // the wind of it, behind the neck
        for r in [3.4, 4.9, 6.1] {
            let behind = way - s.dir() * 0.16;
            let (a0, a1) = (behind - s.dir() * 0.75 * going, behind);
            if going > 0.3 {
                fx.arc3(up(c, 1.2), r, a0.min(a1), a0.max(a1), 0.12, WHITE, 0.75 * going);
            }
        }
        if apart < 0.5 {
            splinters(fx, c, pop(seg(s.now, 0.0, 0.1)), s.seed);
        }
    }
    let chips = polar(c, lies, 0.4);
    fx.chips(up(chips, MID + 1.0), None, s.age, 0.9, 12, 7.0, hex(0xf8dca6), s.seed);
    fx.chips(up(chips, MID + 1.0), None, s.age, 0.8, 7, 5.5, skin.top, s.seed + 9);
    // a string or two let go
    for i in 0..3_u64 {
        let out = eo(seg(s.age, 0.0, 0.18));
        let curl: Vec<(P, f64)> = (0..9)
            .map(|j| {
                let u = f64::from(j) / 8.0;
                let swing = 0.35 * sin(5.0 * u + s.t * 9.0 * fade(s.age, 1.5 * s.beat) + i as f64);
                (
                    off(
                        c,
                        way + 0.3 * rnd2(s.seed, i),
                        1.0 + out * (0.3 + 1.6 * u),
                        0.5 * (i as f64 - 1.0) + swing,
                    ),
                    0.05,
                )
            })
            .collect();
        if n < 3.4 {
            fx.band(MID + 0.4, curl, BONE, 0.7, true, 1.0);
        }
    }
    // out of the sound hole comes who lived there, goes down the neck and hops off its end (as it all goes round it is
    // slung out there, and has the ride of its life)
    let comes = if hula { 0.55 } else { 1.2 };
    if (comes..4.5).contains(&n) && !dome {
        let slow: f64 = if which == 2 { 0.3 } else { 1.0 };
        let rise = pop(seg(n, comes, comes + 0.35));
        let walk = if hula {
            slow.max(0.8) * eio(seg(n, 1.05, 1.9))
        } else {
            slow * seg(n, 1.7, 3.6)
        };
        let leap = if which == 2 { 0.0 } else { seg(n, 3.5, 3.9) };
        let on_it = off(c, way, lerp(HOLE, HEAD, walk) + 1.3 * leap, 0.0);
        let to = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
        let at = (on_it.0, on_it.1 - 0.45 * rise + 0.45 * leap);
        let walks = (n > 1.7 && which != 2 && !hula) as u8 as f64;
        let mut p = up(at, MID + 0.8 + 1.4 * bump(leap));
        p.1 += 0.5 * (1.0 - rise);
        if rise > 0.05 {
            lodger(fx, p, to, which, walks * (s.now - 1.7 * s.beat));
        }
    }
}

/// One half of a guitar that has come apart along its middle.
fn half(t: &mut Tool, skin: Skin, up_side: f64, turn: impl Fn(P) -> P) {
    let edge = |k: f64| -> Vec<P> {
        let mut pts: Vec<P> = smooth(&SIDE, 4)
            .iter()
            .map(|&(x, y)| turn((0.8 + (x - 0.8) * k, up_side * y * k)))
            .collect();
        for i in 0..12 {
            let x = 3.2 - 0.4 * f64::from(i);
            pts.push(turn((
                0.8 + (x - 0.8) * k,
                up_side * if i % 2 == 0 { 0.16 } else { -0.1 },
            )));
        }
        pts
    };
    let at = |x: f64, y: f64| turn((x, y));
    if up_side > 0.0 {
        head(t, &at);
    }
    t.slab(&edge(1.0), skin.edge).slab(&edge(0.92), skin.top);
    if up_side > 0.0 {
        neck(t, &at);
    }
}

// ---- JUST TUNING

/// Mother-of-pearl.
const PEARL: Col = hex(0xfff0cf);

/// The key he tunes with, its post along x to its end at the origin: two big loops of pearl like a toy's, a collar, and round
/// the post what is left of a string. `face` is how much of its loops looks at us, -1 to 1.
fn peg(fx: &mut Fx, at: P3, way: f64, face: f64, k: f64) {
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.rod((-1.2, 0.0), (0.0, 0.0), 0.2, hex(0xd3ddec)).metal();
    // the string's loose end, a curl
    let curl: Vec<P> = (0..=12)
        .map(|i| f64::from(i) / 12.0)
        .map(|u| {
            (
                -0.4 - 0.5 * u + 0.16 * sin(9.0 * u),
                -0.2 - 0.95 * u + 0.12 * cos(9.0 * u),
            )
        })
        .collect();
    t.taper(&curl, 0.08, 0.055, GOLD);
    // its two loops: seen flat, or on their edge
    let wide = 0.22 + 0.78 * face.abs();
    for y in [-0.8 * wide, 0.8 * wide] {
        t.oval((-1.86, y), 0.76, 0.84 * wide, PEARL);
    }
    t.oval((-1.7, 0.0), 0.5, 0.42 * wide, PEARL);
    for y in [-0.86 * wide, 0.86 * wide] {
        t.oval((-1.88, y), 0.36, 0.42 * wide, hex(0x4a2140)).flat();
    }
    t.bar(-1.3, -0.36, -1.0, 0.36, GOLD).metal();
    for (i, x) in [-0.74, -0.54, -0.34].into_iter().enumerate() {
        let col = if i % 2 == 0 { GOLD } else { hex(0xffe08a) };
        t.rod((x - 0.05, -0.26), (x + 0.05, 0.26), 0.095, col);
    }
    fx.tool(t);
}

/// A small plate with its corners off, from (`x0`, `y0`) to (`x1`, `y1`).
fn chip((x0, y0): P, (x1, y1): P, r: f64) -> [P; 8] {
    [
        (x0 + r, y0),
        (x1 - r, y0),
        (x1, y0 + r),
        (x1, y1 - r),
        (x1 - r, y1),
        (x0 + r, y1),
        (x0, y1 - r),
        (x0, y0 + r),
    ]
}

/// Where the four wheels of the car sit, its nose along x, and how big each is: a hot rod's, the hind ones fat. The first is
/// the one it loses.
const WHEELS: [(P, f64); 4] = [
    ((1.3, 1.2), 0.98),
    ((1.3, -1.2), 0.98),
    ((-1.12, 1.26), 1.28),
    ((-1.12, -1.26), 1.28),
];

/// Its paint, and the stripes on it.
const CREAM: Col = hex(0xfff1d6);
const STRIPE: Col = hex(0x14a89c);

/// A toy's wheel, `long` and `wide` (halves): a white wall round it, its tread running as it has `rolled`. As far as it lies
/// on its side (`flat`) one sees its hub.
fn wheel(t: &mut Tool, (x, y): P, k: f64, rolled: f64, flat: f64) {
    let (long, wide) = (0.54 * k, lerp(0.33, 0.54, flat) * k);
    if flat > 0.05 {
        t.oval((x, y), long, wide, PEARL);
        t.oval((x, y), 0.76 * long, 0.76 * wide, TYRE).flat();
        t.oval((x, y), 0.42 * long, 0.42 * wide, GOLD).flat();
        return;
    }
    t.slab(&chip((x - long, y - wide), (x + long, y + wide), 0.14 * k), PEARL);
    t.slab(
        &chip(
            (x - 0.92 * long, y - 0.62 * wide),
            (x + 0.92 * long, y + 0.62 * wide),
            0.06 * k,
        ),
        TYRE,
    )
    .flat();
    for j in 0..3_u8 {
        let u = (rolled + f64::from(j) / 3.0).fract();
        let x = x + long * (1.6 * u - 0.8);
        t.bar(
            x - 0.06 * k,
            y - 0.5 * wide,
            x + 0.06 * k,
            y + 0.5 * wide,
            hex(0x8f8aa8),
        )
        .flat();
    }
}

/// The toy car round its ball, seen from above, its nose first: how far its wheels, its nose and its tail are out (`out`),
/// `rolled` how far it has run. One of its wheels comes off in the end (`loose`).
fn car(fx: &mut Fx, at: P, nose: f64, out: [f64; 3], rolled: f64, loose: f64) {
    let [feet, front, back] = out;
    let mut t = Tool::new(Place::along(up(at, 0.9), nose));
    if feet > 0.05 {
        for (i, &((x, y), k)) in WHEELS.iter().enumerate() {
            if !(i == 0 && loose > 0.0) {
                wheel(
                    &mut t,
                    (x * lerp(0.6, 1.0, feet), y * feet.min(1.1)),
                    k * feet.min(1.15),
                    rolled,
                    0.0,
                );
            }
        }
    }
    // the tail: two pipes, and a wing across it
    let (xb, xf) = (lerp(-0.6, -1.72, back), lerp(0.6, 2.26, front));
    if back > 0.05 {
        for y in [-0.52, 0.52] {
            t.rod((xb + 0.2, y), (xb - 0.34, y), 0.17, CHROME).metal();
        }
    }
    if front > 0.05 || back > 0.05 {
        t.slab(
            &[
                (xb, -0.74),
                (xb + 0.24, -0.98),
                (xf - 0.8, -0.94),
                (xf - 0.16, -0.64),
                (xf, -0.28),
                (xf, 0.28),
                (xf - 0.16, 0.64),
                (xf - 0.8, 0.94),
                (xb + 0.24, 0.98),
                (xb, 0.74),
            ],
            CREAM,
        );
        for y in [-0.24, 0.24] {
            t.bar(xb + 0.06, y - 0.14, xf - 0.1, y + 0.14, STRIPE).flat();
        }
    }
    if back > 0.05 {
        t.bar(xb - 0.2, -1.36 * back, xb + 0.2, 1.36 * back, STRIPE);
        for y in [-1.36, 1.36] {
            t.bar(xb - 0.3, y * back - 0.13, xb + 0.34, y * back + 0.13, CREAM);
        }
    }
    if front > 0.05 {
        // its lamps, two eyes wide open, and the windscreen before its driver
        for y in [-0.56, 0.56] {
            t.oval((xf - 0.2, y * front), 0.27, 0.25, hex(0xffe04a)).hot();
        }
        t.slab(
            &[
                (0.86, -0.72 * front),
                (1.24, -0.56 * front),
                (1.24, 0.56 * front),
                (0.86, 0.72 * front),
            ],
            hex(0x9fe6ff),
        )
        .flat();
    }
    fx.tool(t);
    if loose > 0.0 {
        // it rolls on by itself, round a bend, and lies down
        let a = nose + 0.9 * loose;
        let k = feet * WHEELS[0].1;
        let on = off(at, nose, WHEELS[0].0.0, -WHEELS[0].0.1 * feet);
        let at = off(on, a, 3.1 * eo(loose), 0.0);
        let mut t = Tool::new(Place::along(up(at, 0.7), a));
        wheel(&mut t, (0.0, 0.0), k, 9.0 * eo(loose), eo(seg(loose, 0.6, 1.0)));
        fx.tool(t);
    }
}

/// The ball burst before it was wound up: there never was a car, but its wheels are there. Three roll away to three sides and lie
/// down; the fourth comes back, goes round the bare mat, and lies down in its middle like a coin.
fn scattered(fx: &mut Fx, s: &Strike, c: P, way: f64, n: f64) {
    for i in 0..4_u8 {
        let v = f64::from(i);
        let (starts, lies) = (0.05, if i == 3 { 1.7 } else { 1.05 + 0.12 * v });
        let u = seg(n, starts, lies);
        if u <= 0.0 {
            continue;
        }
        let at = |u: f64| -> P {
            if i == 3 {
                let r = lerp(0.6, 2.5, eo(seg(u, 0.0, 0.3))) * (1.0 - eio(seg(u, 0.35, 1.0)));
                polar(c, way + s.dir() * (2.4 + 1.6 * TAU * u), r)
            } else {
                polar(c, way + s.dir() * (0.9 + 1.7 * v + 0.45 * eo(u)), 0.6 + 2.9 * eo(u))
            }
        };
        let (p, q) = (at((u - 0.03).max(0.0)), at((u + 0.03).min(1.0)));
        let falls = seg(n, lies - 0.1, lies + 0.5);
        // (it rings down like a coin)
        let flat =
            (eo(falls) + 0.3 * ring((n - lies) * s.beat, 5.0, 0.5) * f64::from(u8::from(n > lies))).clamp(0.0, 1.0);
        let spins = if i == 3 { 5.0 * eo(falls) } else { 0.0 };
        let mut t = Tool::new(Place::along(
            up(at(u), 0.7 + 1.6 * bump(seg(u, 0.0, 0.25))),
            angle(p, q) + spins,
        ));
        wheel(&mut t, (0.0, 0.0), 1.3, 7.0 * eo(u), flat);
        fx.tool(t);
    }
}

/// Where the wound-up ball is on its way round its mat, `go` of the way, and where its nose looks.
fn drives(s: &Strike, c: P, way: f64, go: f64) -> (P, f64) {
    let run = 1.0 - (1.0 - go) * (1.0 - go);
    let turned = way + s.dir() * (TAU * 1.25 * run - 0.5 * PI);
    let r = 1.9 * bump(go.sqrt()).sqrt();
    (polar(c, turned, r), turned + s.dir() * 0.5 * PI)
}

/// The tracks of its tyres stay on the table.
fn tracks(fx: &mut Fx, s: &Strike) {
    let go = seg(s.age / s.beat, 2.0, 3.55);
    let Some(first) = s.blows.first().filter(|b| !b.shielded) else {
        return;
    };
    if go <= 0.02 {
        return;
    }
    let way = angle(s.me, first.at);
    for side in [-1.26, 1.26] {
        let steps = 90;
        let pts: Vec<P> = (0..=steps)
            .map(|i| {
                let (at, nose) = drives(s, first.at, way, go * f64::from(i) / f64::from(steps));
                off(at, nose, 0.0, side)
            })
            .collect();
        fx.paper().stroke(&pts, 0.26, 0.26, hex(0x17111f), 0.42);
    }
}

fn just_tuning(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let n = clock(s);
    let first = s.blows.first();
    let c = first.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let way = angle(s.me, c);
    let rim = polar(c, way, -0.72);
    // he holds it before him and turns it, a quarter on every eighth: is that it? is that it?
    let mut tries = 0.0;
    for k in [-3.5, -3.0, -2.5] {
        tries += eo(s.on(k, k + 0.2));
    }
    let mut pose = looking(s);
    if s.b < -2.0 {
        let out = pop(s.on(-4.0, -3.7));
        let kick = fade(s.since(((s.b * 2.0).floor() * 0.5).max(-3.5)), 0.16);
        pose = Pose {
            off: polar((0.0, 0.0), way, -0.12 + 0.12 * kick),
            roll: 9.0 * kick * s.dir(),
            way,
            ..Pose::REST
        };
        peg(
            fx,
            up(polar(s.me, way, 1.35 + 1.5 * out), MID + 0.8),
            way,
            cos(0.5 * PI * tries),
            1.15 * out,
        );
        if s.b >= -3.5 {
            let at = up(polar(s.me, way, 0.9), MID + 1.0);
            fx.arc3(
                at,
                1.0 + 0.8 * (1.0 - kick),
                way - 0.5,
                way + 0.5,
                0.1,
                WHITE,
                0.8 * kick,
            );
        }
    }
    man(fx, s, pose);
    if shot.flies() && s.now < EVE {
        let u = ei(shot.u).max(0.5 * shot.u);
        let at = along(polar(s.me, way, 2.85), rim, u);
        fx.streaks(up(off(at, way, -2.2, 0.0), MID), way, 2.6, 0.9, WHITE, 0.8);
        peg(fx, up(at, MID + 0.8 + 1.6 * bump(u)), way, cos(TAU * 2.5 * u), 1.2);
        return;
    }
    if s.now < EVE {
        return;
    }
    let burst = first.is_some_and(|b| b.popped);
    if burst || first.is_none_or(|b| b.shielded) {
        // it clanks off the dome, or there is nothing left to wind up: there it lies
        let u = seg(s.age, 0.0, 0.6);
        let at = if burst {
            // (clear of the mat, which its wheels have, and of whoever stands about)
            let near = |p: P| {
                let others = s.foes.iter().filter(|f| dist(f.at, c) > 0.5);
                others.map(|f| dist(f.at, p)).fold(9.0, f64::min)
            };
            let spots = [2.2, 3.1, 4.0, 1.4].map(|a| polar(c, way + a * s.dir(), 2.9));
            let free = spots
                .into_iter()
                .fold(spots[0], |a, b| if near(b) > near(a) + 0.4 { b } else { a });
            along(rim, free, eo(u))
        } else {
            off(polar(c, way, -1.9), way, -1.8 * eo(u), 1.0 * u)
        };
        peg(
            fx,
            up(at, 0.5 + 3.0 * bump(u) + 0.8 * (1.0 - u)),
            way + 6.0 * eo(u),
            cos(9.0 * eo(u)),
            1.2,
        );
        if burst {
            scattered(fx, s, c, way, n);
        }
        return;
    }
    let ball = first.map_or(0, |b| b.ball);
    let gone = |b: &Blow| b.popped && b.landed();
    let popped = s.blows.iter().any(gone);
    // wound up, creak by creak, tighter and tighter
    let mut wound = 0.0;
    for k in [0.5, 1.0, 1.5] {
        wound += eo(seg(n, k, k + 0.28));
    }
    let go = seg(n, 2.0, 3.55);
    if go <= 0.0 {
        let creak = fade(s.now - s.beat * 0.5 * (n * 2.0).floor(), 0.3) * f64::from(u8::from(n >= 0.5));
        let shake = 0.045 * wound * sin(s.t * 75.0);
        if !popped {
            fx.pose(
                ball,
                Pose {
                    off: polar((0.0, 0.0), way + 0.5 * PI, shake),
                    size: 1.0 - 0.055 * wound,
                    squash: -0.07 * wound,
                    way,
                    roll: -52.0 * wound * s.dir(),
                    ..Pose::REST
                },
            );
        }
        // what it is being made into: four wheels jump out at the first creak, its nose and lamps at the next, and its tail with
        // a wing on it at the last
        let out = [0.5, 1.0, 1.5].map(|k| pop(seg(n, k, k + 0.24)));
        car(fx, polar(c, way + 0.5 * PI, shake), way, out, 0.0, 0.0);
        let behind = -0.72 - 1.0 * out[2];
        peg(fx, up(off(c, way, behind, shake), MID + 0.5), way, cos(PI * wound), 1.3);
        if creak > 0.0 {
            // the turn of it, and how tight it is
            for side in [0.0, PI] {
                let a = way + side + 0.4 + 1.2 * (1.0 - creak);
                fx.arc3(
                    up(c, MID + 0.9),
                    1.45 + 0.1 * wound,
                    a,
                    a + 1.5,
                    0.13 + 0.03 * wound,
                    GOLD,
                    creak,
                );
            }
        }
        return;
    }
    // the string comes off in curls
    for i in 0..3_u64 {
        let u = seg(n, 2.0, 2.9);
        if u > 0.0 && u < 1.0 {
            let a = way + PI + 1.1 * (i as f64 - 1.0) + 0.4 * rnd2(s.seed, i);
            let from = polar(c, a, 1.0 + 3.2 * eo(u));
            let curl: Vec<(P, f64)> = (0..14)
                .map(|j| {
                    let v = f64::from(j) / 13.0;
                    (
                        off(from, a + 3.0 * u, 1.9 * v, 0.42 * sin(9.0 * v + 7.0 * u)),
                        0.085 * (1.0 - u),
                    )
                })
                .collect();
            fx.band(MID + 1.2, curl, GOLD, 0.6, true, 1.0);
        }
    }
    // let go: it is a car, it drives round its mat, its key whirling on its back, and runs down
    let run = 1.0 - (1.0 - go) * (1.0 - go);
    let (here, nose) = drives(s, c, way, go);
    let down = ei(seg(n, 3.6, 3.9));
    let out = 1.0 - ei(seg(n, 4.2, 4.5));
    if out > 0.05 {
        // its lamps go before it
        let on = (1.0 - seg(n, 3.3, 3.6)) * out;
        for side in [-0.5, 0.5] {
            let lamp = off(here, nose, 2.1, side);
            let far = off(here, nose, 5.0, 1.9 * side);
            fx.light().poly(
                &[
                    lamp,
                    off(far, nose, 0.0, -0.75),
                    off(far, nose, 0.35, 0.0),
                    off(far, nose, 0.0, 0.75),
                ],
                hex(0xffe9a0),
                0.32 * on,
            );
        }
        car(fx, here, nose, [out; 3], 14.0 * run, seg(n, 3.45, 4.3));
    }
    // (if a blow in between breaks it, the wheels and the key drive on without it)
    if !popped {
        let trot = bump((s.now * 9.0).fract()) * (1.0 - go);
        let tilt = eo(seg(n, 3.45, 3.6));
        fx.pose(
            ball,
            Pose {
                off: (here.0 - c.0, here.1 - c.1 - 0.12 * trot),
                lift: 0.25 * trot,
                size: lerp(0.88, 1.0, eo(seg(n, 3.9, 4.4))),
                squash: 0.16 * (1.0 - go),
                way: nose,
                roll: 57.3 * (nose - way) - 156.0 * s.dir() * (1.0 - go)
                    + 9.0 * tilt * s.dir()
                    + 14.0 * ring(s.now - 3.45 * s.beat, 5.0, 0.6),
                ..Pose::REST
            },
        );
    }
    for i in 0..6_u64 {
        let ago = 0.05 * (i as f64 + 1.0);
        let was = seg(n - ago / s.beat, 2.0, 3.55);
        if was <= 0.0 || go >= 1.0 {
            continue;
        }
        let (at, nose) = drives(s, c, way, was);
        let at = off(at, nose, -1.0, 0.0);
        fx.puff(up(at, 0.8), 0.5, hex(0xe9dfc9), 0.16 * (i as f64 + 1.0), s.seed + i);
    }
    // in the end the key drops out of its back
    let back = polar(here, nose, -1.72 - 0.9 * down);
    let fallen = (back.0, back.1 + 0.7 * down);
    peg(
        fx,
        up(fallen, lerp(MID + 0.5, 0.6, down)),
        nose + 0.9 * down,
        cos(46.0 * run + PI),
        1.3,
    );
}

// ---- WRONG PICK

/// A cocktail stick with a cube of cheese and a grape; its point is the origin, it flies along x.
fn toothpick(t: &mut Tool) {
    t.taper(&[(-3.3, 0.0), (-0.5, 0.0), (0.0, 0.0)], 0.11, 0.03, hex(0xe9c88f));
    for i in 0..5 {
        let a = 0.5 * (f64::from(i) - 2.0);
        t.taper(
            &[(-3.2, 0.0), (-3.2 - 0.62 * cos(a), 0.62 * sin(a))],
            0.05,
            0.13,
            if i % 2 == 0 { TEAL } else { GOLD },
        );
    }
    t.dot((-2.2, 0.0), 0.44, hex(0x6fb043))
        .dot((-2.32, 0.16), 0.11, hex(0xd9f0b0))
        .flat()
        .slab(
            &[(-1.72, -0.5), (-0.74, -0.44), (-0.8, 0.5), (-1.68, 0.46)],
            hex(0xf7c83a),
        )
        .dot((-1.42, 0.16), 0.13, hex(0xc98f1c))
        .flat()
        .dot((-1.04, -0.14), 0.1, hex(0xc98f1c))
        .flat();
}

/// A pickaxe, its handle back along x from its head at the origin; the point that strikes is [`TIP`].
fn pickaxe(t: &mut Tool) {
    t.rod((-3.1, 0.0), (0.1, 0.0), 0.17, WOOD)
        .bar(-3.2, -0.2, -2.7, 0.2, hex(0x8c5a2e));
    let arc = |out: f64| -> Vec<P> {
        (0..=12)
            .map(|i| {
                let y = -1.0 + f64::from(i) / 6.0;
                (0.22 - 0.72 * y * y + out * (1.0 - 0.92 * y * y), 1.7 * y)
            })
            .collect()
    };
    let mut head = arc(0.3);
    head.extend(arc(-0.3).into_iter().rev());
    t.slab(&head, hex(0x8d97ab))
        .metal()
        .bar(-0.22, -0.32, 0.6, 0.32, CHROME_LO)
        .metal();
}
const TIP: P = (-0.5, -1.7);

const PAINT: Col = hex(0x3aa6d6);
const PAINT_LO: Col = hex(0x1f6d9c);
const TYRE: Col = hex(0x2b2836);
/// How big the truck is; where a ball sits in it, from its bumper.
const TRUCK: f64 = 1.16;
const BED: P = (-4.12, 0.62);

/// A pickup truck from the side, its bumper at the origin, driving along x; `near` only its near side wall, which stands
/// before what it carries. `lamp` is how bright it looks, `bob` how far its springs are down.
fn pickup(t: &mut Tool, near: bool, bob: f64, roll: f64) {
    let y = |v: f64| v - bob;
    if near {
        t.bar(-5.55, y(-0.5), -2.78, y(0.36), PAINT)
            .bar(-5.4, y(-0.12), -2.95, y(0.06), PAINT_LO)
            .flat()
            .bar(-5.62, y(0.3), -2.74, y(0.46), mix(PAINT, WHITE, 0.35));
        return;
    }
    // what is behind the ball: the far side wall
    t.bar(-5.5, y(0.2), -2.8, y(0.72), PAINT_LO)
        .slab(
            &[
                (-2.9, y(-0.55)),
                (-2.9, y(0.5)),
                (-2.62, y(1.5)),
                (-1.7, y(1.52)),
                (-1.22, y(0.56)),
                (-0.32, y(0.44)),
                (0.0, y(0.1)),
                (0.0, y(-0.55)),
            ],
            PAINT,
        )
        .slab(
            &[(-2.56, y(0.55)), (-2.42, y(1.3)), (-1.8, y(1.32)), (-1.42, y(0.55))],
            hex(0xd8f1f8),
        )
        .flat()
        .dot((-2.28, y(1.08)), 0.2, hex(0x9a94a6))
        .oval((-2.06, y(0.8)), 0.3, 0.24, hex(0x9a94a6))
        .dot((-1.76, y(0.76)), 0.07, hex(0xf2a9b0))
        .dot((-2.0, y(0.88)), 0.06, INK)
        .flat()
        .bar(-2.86, y(-0.1), -0.02, y(0.02), PAINT_LO)
        .flat()
        .bar(-5.7, y(-0.62), 0.16, y(-0.4), CHROME)
        .metal()
        .dot((-0.14, y(0.2)), 0.2, hex(0xfff1b0))
        .hot();
    for x in [-1.15, -4.35] {
        t.dot((x, -0.72), 0.62, TYRE).dot((x, -0.72), 0.3, BONE);
        for i in 0..3 {
            let a = roll + f64::from(i) * TAU / 3.0;
            t.dot(polar((x, -0.72), a, 0.17), 0.06, CHROME_LO).flat();
        }
    }
}

fn wrong_pick(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let n = clock(s);
    let dir = s.dir();
    let c = s.blows.first().map_or_else(|| shot.at(1.0).0, |b| b.at);
    let way = angle(s.me, c);
    let hit = |i: usize| s.blows.iter().filter(|b| b.kind == HitKind::Own).nth(i);
    // he digs about behind him; what he does not want goes over his shoulder
    let mut pose = looking(s);
    if s.b < -2.0 {
        let kick = fade(s.since(((s.b * 2.0).floor() * 0.5).max(-3.5)), 0.2);
        pose = Pose {
            off: polar((0.0, 0.0), way, -0.2 - 0.12 * kick),
            roll: -14.0 * kick * dir,
            way,
            ..Pose::REST
        };
    }
    for (i, k) in [-3.5, -3.0, -2.5].into_iter().enumerate() {
        let u = s.on(k, k + 1.6);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let at = (
            s.me.0 - dir * (0.6 + 3.4 * u),
            s.me.1 - 4.4 * u * (1.0 - u) * 1.3 + (1.6 + 0.5 * i as f64) * u * u,
        );
        let mut t = Tool::new(
            Place::facing(up(at, MID + 1.0 + 2.0 * bump(u)), -7.0 * u * dir)
                .scaled(1.0 - 0.6 * ei(u), 1.0 - 0.6 * ei(u)),
        );
        match i {
            0 => sock(&mut t, TEAL),
            1 => keys(&mut t),
            _ => comb(&mut t),
        }
        fx.tool(t);
    }
    man(fx, s, pose);
    let bumped = seg(n, 2.0, 2.75);
    // a toothpick
    let stuck = polar(c, way + PI + 0.3 * dir, 0.86);
    if shot.flies() && s.now < EVE {
        let u = ei(shot.u).max(0.6 * shot.u);
        let at = along(polar(s.me, way, 1.5), stuck, u);
        fx.streaks(up(off(at, way, -3.4, 0.0), MID), way, 2.4, 0.5, WHITE, 0.8);
        let mut t = Tool::new(Place::along(up(at, MID + 1.0 + 1.5 * bump(u)), way));
        toothpick(&mut t);
        fx.tool(t);
    } else if s.now >= EVE && bumped < 1.0 {
        let quiver = 0.16 * ring(s.now, 9.0, 0.7);
        let fly = eo(bumped);
        let at = off(stuck, way, -2.6 * fly, -1.2 * bump(bumped));
        let mut t = Tool::new(
            Place::along(
                up(at, MID + 0.6 + 2.0 * bump(bumped)),
                way + 0.12 * dir + quiver - 5.0 * fly * dir,
            )
            .scaled(1.0 - 0.5 * ei(bumped), 1.0 - 0.5 * ei(bumped)),
        );
        toothpick(&mut t);
        fx.tool(t);
    }
    // a pickaxe
    if s.shots
        .iter()
        .filter(|x| !x.from_hit)
        .nth(1)
        .is_some_and(|x| x.gone >= 0.0)
    {
        let bite = (c.0 - 0.34 * dir, c.1 - 0.8);
        let u = seg(n, 1.0 - 2.0, 1.0);
        let done = n >= 1.0;
        let sink = if done { 0.0 } else { 1.0 };
        let rush = ei(u).max(0.5 * u);
        let spin = if done {
            0.05 * ring(s.now - s.beat, 7.0, 0.4)
        } else {
            -dir * (1.0 - rush) * TAU * 1.5
        };
        // its point is where it strikes; it flies turning about its middle
        let tip = |roll: f64| {
            let (x, y) = (TIP.0 * dir, -TIP.1);
            (x * cos(roll) - y * sin(roll), x * sin(roll) + y * cos(roll))
        };
        let k = 1.12;
        let goal = {
            let p = tip(spin);
            (bite.0 - k * p.0, bite.1 - k * p.1)
        };
        let fly = eo(bumped);
        let at = along(polar(s.me, way, 1.0), goal, rush);
        let at = (at.0 - 3.0 * dir * fly, at.1 - 1.6 * bump(bumped));
        if bumped < 1.0 {
            let shrink = 1.0 - 0.5 * ei(bumped);
            let mut t = Tool::new(
                Place::facing(
                    up(at, MID + 0.7 + 3.0 * bump(rush) * sink + 2.0 * bump(bumped)),
                    spin - 6.0 * fly * dir,
                )
                .scaled(k * dir * shrink, k * shrink),
            );
            pickaxe(&mut t);
            fx.tool(t);
        }
        if done {
            fx.cracks(c, 3.0, 7, eo(seg(n, 1.0, 1.15)), 0.8 * (1.0 - s.on(3.4, 4.2)), s.seed);
            fx.embers(up(bite, MID + 1.0), None, s.now - s.beat, 0.5, 12, 7.0, GOLD, s.seed);
        }
    }
    // and a pickup truck, which picks it up
    if n > 0.0 {
        let on = hit(2)
            .or(hit(1))
            .or(hit(0))
            .filter(|b| !b.shielded && !s.blows.iter().any(|x| x.popped && x.landed()));
        let under = -BED.0 * TRUCK;
        let comes = ei(seg(n, 0.6, 2.0));
        let through = eio(seg(n, 2.0, 2.6));
        let leaves = ei(seg(n, 3.15, 4.3));
        let front = -1.0 - (dist(s.me, c) + 7.0) * (1.0 - comes) + (1.0 + under) * through + 16.0 * leaves;
        let bob = 0.2 * ring(s.now - 2.75 * s.beat, 3.2, 0.7)
            + 0.08 * bump((s.now * 7.0).fract()) * f64::from(u8::from(comes < 1.0 || leaves > 0.0));
        let at = off(c, way, front, BED.1 * TRUCK * if cos(way) >= 0.0 { 1.0 } else { -1.0 });
        let roll = -front / 0.72;
        for near in [false, true] {
            let mut t = Tool::new(Place::along(up(at, if near { MID + 0.5 } else { 1.3 }), way).scaled(TRUCK, TRUCK));
            pickup(&mut t, near, bob, roll);
            fx.tool(t);
        }
        if comes < 1.0 || leaves > 0.0 {
            let tail = off(at, way, -6.0 * TRUCK, 0.6);
            fx.streaks(up(tail, 1.0), way, 3.0, 1.2, WHITE, 0.7);
            for i in 0..3_u64 {
                let u = (s.now * 3.0 + i as f64 / 3.0).fract();
                fx.puff(
                    up(off(tail, way, -1.6 * u, 0.5 * rnd2(s.seed, i)), 0.9),
                    0.55,
                    hex(0xd9cfc0),
                    u,
                    s.seed + i,
                );
            }
        }
        if let Some(b) = on.filter(|_| n >= 2.0) {
            // up over its bonnet, plump into its bed, and down again as it drives away
            let toss = bump(seg(n, 2.0, 2.75));
            let drop = seg(n, 3.3, 3.62);
            let sits = seg(n, 2.7, 2.75) * (1.0 - drop);
            fx.pose(
                b.ball,
                Pose {
                    off: (0.0, -1.7 * toss - 0.5 * bump(drop) + bob * 0.8 * sits),
                    lift: 4.0 * toss + 0.5 * sits + 0.8 * bump(drop),
                    roll: dir * (360.0 * eo(seg(n, 2.0, 2.75)) + 20.0 * ring(s.now - 2.75 * s.beat, 3.0, 0.8)),
                    squash: -0.16 * fade(s.now - 3.62 * s.beat, 0.2)
                        - 0.14 * fade((s.now - 2.75 * s.beat).max(0.0), 0.2) * sits,
                    way: 0.5 * PI,
                    ..Pose::REST
                },
            );
        }
    }
}

// ---- LOST PICK

/// Every colour a pick comes in, but one.
const PICKS: [Col; 7] = [
    hex(0x2aa198),
    hex(0x3f74c9),
    hex(0xf4c531),
    hex(0x5cb84a),
    hex(0x8b5fc9),
    hex(0xf5ecd8),
    hex(0x35344a),
];

/// How big the biggest one is.
const GIANT: f64 = 2.42;

/// Where the giant guitar's sound hole is when it hangs over the page.
fn mouth(s: &Strike) -> P {
    (0.5 * s.page.0 - 1.0 * s.dir(), 8.4)
}

/// One more pick in a heap, in ink and in its colour.
fn heap(t: &mut Tool, c: P, r: f64, roll: f64, thin: f64, col: Col) {
    let flat = |r: f64| -> Vec<P> {
        plectrum((0.0, 0.0), r, roll, 14)
            .iter()
            .map(|&(x, y)| (c.0 + x * thin, c.1 + y))
            .collect()
    };
    t.slab(&flat(1.22 * r), INK).flat().slab(&flat(r), col);
}

fn lost_pick(fx: &mut Fx, s: &Strike) {
    let n = clock(s);
    let dir = s.dir();
    let hole = mouth(s);
    // -- the guitar: down out of the dark, shaken, slapped, tipped out, gone
    let comes = eio(s.on(-4.0, -3.05));
    let goes = ei(seg(n, 0.45, 1.6));
    let mut shake = 0.0;
    for k in [-3.0, -2.5, -2.0, -1.5] {
        if s.b >= k {
            shake += ring(s.now - k * s.beat, 1.0 / s.beat * 1.5, 0.45 * s.beat);
        }
    }
    let slap = fade((s.now + s.beat).max(0.0), 0.25) * f64::from(u8::from(s.b >= -1.0));
    let tip = eio(s.on(-0.9, -0.45)) * (1.0 - eio(seg(n, 0.35, 1.2)));
    let roll = dir * (0.05 + 0.13 * shake + 0.5 * tip);
    let high = 15.5 * (1.0 - comes + goes);
    let at = (hole.0 + 0.9 * shake * dir, hole.1 - high - 1.3 * slap);
    if high < 15.4 {
        let mut t = Tool::new(Place::facing(up(at, 4.0 + slap), roll));
        guitar(&mut t, BIGGEST, GIANT / 1.35, true, |p| {
            (-p.1, p.0 - HOLE * GIANT / 1.35)
        });
        // out of the dark, and back into it
        t.tint(hex(0x1a1428), 0.85 * (1.0 - s.on(-3.6, -2.7)).max(seg(n, 0.7, 1.5)));
        fx.tool(t);
    }
    // -- a coin; nothing; the other sock; nothing
    for (k, i) in [(-3.0, 0), (-2.0, 1)] {
        let u = s.on(k, k + 0.7);
        if u <= 0.0 || n > 0.4 {
            continue;
        }
        let to = (
            hole.0 + dir * (4.2 + 0.8 * f64::from(i)),
            hole.1 + 5.2 + 1.8 * f64::from(i),
        );
        let hop = bump(seg(u, 0.7, 1.0));
        let at = along(hole, to, ei(seg(u, 0.0, 0.7)));
        let mut t =
            Tool::new(Place::facing(up(at, 0.6 + 5.0 * (1.0 - u) + 0.8 * hop), 6.0 * (1.0 - u)).scaled(1.3, 1.3));
        if i == 0 {
            t.dot((0.0, 0.0), 0.5, GOLD)
                .metal()
                .dot((0.0, 0.0), 0.3, mix(GOLD, WHITE, 0.4))
                .flat();
        } else {
            sock(&mut t, TEAL);
        }
        fx.tool(t);
    }
    // -- the avalanche: it pours out of the hole, fans out, and every pick lies down where the front has passed
    avalanche(fx, s, n, hole);
    flown(fx, s, n);
}

fn avalanche(fx: &mut Fx, s: &Strike, n: f64, hole: P) {
    if n < -0.6 {
        return;
    }
    let dir = s.dir();
    let sinks = s.on(3.4, 4.2);
    let edge = if dir > 0.0 { s.page.0 } else { 0.0 };
    let lands = lands(s);
    let hop = bump(seg(n, lands, lands + 0.3));
    let mut low = Tool::new(Place::page(0.5 + 1.6 * hop));
    let mut top = Tool::new(Place::page(MID + 0.6));
    let hurry = 9.0;
    for i in 0..150_u64 {
        let y = lerp(0.8, s.page.1 - 0.8, rnd(s.seed, 5 * i));
        let rest = (lerp(hole.0 + 1.5 * dir, edge - 1.0 * dir, rnd(s.seed, 5 * i + 1)), y);
        let lag = 2.6 * rnd(s.seed, 5 * i + 2);
        let rides = s.front(y, hurry) - lag * dir;
        let there = (rides - rest.0) * dir >= 0.0;
        let x = if there { rest.0 } else { rides };
        let far = (x - hole.0) * dir;
        if far <= 0.0 {
            continue;
        }
        let u = (far / ((rest.0 - hole.0) * dir)).min(1.0);
        let fan = lerp(hole.1, y, eo(u.min(1.0)));
        let col = PICKS[(rnd(s.seed, 5 * i + 3) * 7.0) as usize % 7];
        let r = 0.52 + 0.16 * rnd(s.seed, 5 * i + 4);
        if there {
            let k = r * (1.0 - sinks);
            if k > 0.05 {
                heap(&mut low, (x, y), k, 6.0 * rnd(s.seed, 7 * i + 900), 1.0, col);
            }
        } else {
            let turn = 6.0 * rnd(s.seed, 7 * i + 900) + 2.2 * (rest.0 - x);
            heap(
                &mut top,
                (x, fan),
                1.15 * r,
                turn,
                0.35 + 0.65 * cos(1.7 * x + i as f64).abs(),
                col,
            );
        }
    }
    fx.tool(low);
    fx.tool(top);
    // each of them up to its neck in them
    for foe in &s.foes {
        let Some(b) = s.blows.iter().find(|b| b.ball == foe.ball && b.landed()) else {
            continue;
        };
        let k = pop(seg(b.age, 0.0, 0.2)) * (1.0 - sinks);
        if k <= 0.0 {
            continue;
        }
        let mut t = Tool::new(Place::facing(up((foe.at.0, foe.at.1 - 0.25 * hop), MID + 0.5), 0.0));
        for i in 0..15_u64 {
            let a = 1.06 * PI + 0.88 * PI * (i as f64 + 0.5) / 15.0 + 0.1 * rnd2(s.seed + 5, i);
            let out = if i % 2 == 0 { 1.5 } else { 1.16 };
            let p = polar((0.0, 0.0), a, out * lerp(1.3, 1.0, k));
            let col = PICKS[((i + foe.ball as u64) % 7) as usize];
            heap(&mut t, p, 0.6 * k, 6.0 * rnd(s.seed + 6, i), 1.0, col);
        }
        fx.tool(t);
    }
}

/// The one it comes down on: the ball that ends the match, if one does; else the last one it buries that is still there;
/// else the last one.
fn buried(s: &Strike) -> Option<&Blow> {
    let own = || s.blows.iter().filter(|b| b.kind == HitKind::Own);
    let alive = |b: &&Blow| !s.blows.iter().any(|x| x.ball == b.ball && x.popped);
    (s.blows.iter().find(|b| b.last))
        .or_else(|| own().filter(alive).max_by_key(|b| b.slot))
        .or_else(|| own().max_by_key(|b| b.slot))
}

/// The beat it comes down on: when nothing more happens to that ball.
fn lands(s: &Strike) -> f64 {
    let Some(on) = buried(s) else { return 99.0 };
    let over = (s.blows.iter().filter(|b| b.ball == on.ball)).map(|b| 0.5 * b.slot as f64 + 0.6);
    over.fold(2.0, f64::max).min(if on.last { 3.9 } else { 3.4 })
}

/// The fourth time he shakes it nothing comes out, but the red one goes off his own head. Up it goes, everybody forgets
/// it, and it comes down on the last one he buried. There it sticks, just as it stuck on him. He is still looking.
fn flown(fx: &mut Fx, s: &Strike, n: f64) {
    let dir = s.dir();
    let mut pose = looking(s);
    let mut loose = 0.0;
    if s.b < -0.9 && s.b > -3.1 {
        // he shakes the guitar with all he has, and it sits looser every time
        let half = (s.b * 2.0).floor() * 0.5;
        let tug = fade(s.since(half), 0.2);
        loose = tug * (0.3 + 0.2 * (half + 3.0));
        pose = Pose {
            off: (0.0, -0.45 * bump(1.0 - tug) - 0.1),
            squash: 0.14 * tug,
            way: 0.5 * PI,
            ..Pose::REST
        };
    }
    let Some(last) = buried(s).filter(|_| n >= -1.5) else {
        fx.pose(s.who, pose);
        let (at, roll) = seat(s, pose);
        let k = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(4.2, 4.5)));
        pick(
            fx,
            up((at.0, at.1 - 0.3 * loose), at.2),
            0.62 * k.max(0.05),
            roll + loose * dir,
            RED,
        );
        return;
    };
    fx.pose(s.who, pose);
    let (from, lean) = seat(s, Pose::REST);
    // up and away
    let rises = seg(n, -1.5, -0.3);
    if rises < 1.0 {
        let u = 1.0 - (1.0 - rises) * (1.0 - rises);
        let at = (from.0 + 5.5 * dir * rises, from.1 - 13.0 * u);
        let roll = lean + dir * 11.0 * rises;
        pick(fx, up(at, 6.5 + 2.0 * u), 0.62 + 0.5 * u, roll, RED);
        return;
    }
    // and down again
    let lands = lands(s);
    let falls = seg(n, lands - 0.6, lands);
    if falls <= 0.0 {
        return;
    }
    let since = (n - lands).max(0.0);
    let there = falls >= 1.0;
    // it shakes itself, left, right, left: it sticks
    let shakes = if there { seg(since, 0.75, 1.5) } else { 0.0 };
    let wag = bump(shakes) * sin(5.0 * TAU * shakes);
    let press = if there { ring(since * s.beat, 5.0, 0.16) } else { 0.0 };
    let seated = if last.popped {
        // nobody left to sit on: it lies on the heap
        (last.at.0, last.at.1 - 0.1)
    } else {
        let pose = Pose {
            off: (0.2 * wag, 0.22 * press),
            squash: 0.2 * press,
            way: 0.5 * PI,
            roll: 15.0 * wag,
            ..Pose::REST
        };
        if there {
            fx.pose(last.ball, pose);
        }
        let out = if last.shielded { 1.3 } else { 1.05 };
        let a = lean + 0.26 * wag;
        (
            last.at.0 + pose.off.0 + out * sin(a),
            last.at.1 + pose.off.1 - out * cos(a),
        )
    };
    let goes = if last.last { 0.0 } else { ei(seg(n, 4.15, 4.5)) };
    let (at, h) = (
        (
            seated.0 - 2.4 * dir * (1.0 - falls),
            seated.1 - 11.0 * (1.0 - ei(falls)),
        ),
        MID + 1.4 + 5.0 * (1.0 - ei(falls)),
    );
    let roll = lean + 0.26 * wag - dir * 7.0 * (1.0 - falls) + 0.3 * press;
    pick(fx, up(at, h), 1.02 * (1.0 - goes).max(0.05), roll, RED);
    // so that is where it is
    let k = bump(seg(since, 0.3, 0.95));
    if k > 0.0 {
        let mut t = Tool::new(Place::facing(up((at.0 + 0.55, at.1 - 0.6), h + 1.0), 0.5 * n));
        t.slab(&jagged((0.0, 0.0), 0.95 * k, 4, 0.24, 0.0, 0.0, 0), WHITE)
            .flat();
        fx.tool(t);
    }
    // and one clean chord
    for i in 0..3 {
        let u = seg(since - 0.16 * f64::from(i), 0.0, 1.0);
        if u > 0.0 && u < 1.0 {
            fx.ring3(
                up(last.at, MID - 0.4),
                1.2 + 6.5 * eo(u),
                0.2 * (1.0 - u) + 0.05,
                GOLD,
                1.0 - u,
            );
        }
    }
}

/// Some of them are found again years later.
fn litter(fx: &mut Fx, s: &Strike) {
    let k = pop(seg(s.age / s.beat, 3.2, 3.8));
    if k <= 0.0 {
        return;
    }
    let dir = s.dir();
    let hole = mouth(s);
    let edge = if dir > 0.0 { s.page.0 } else { 0.0 };
    for i in 0..16_u64 {
        let c = (
            lerp(hole.0 + 2.0 * dir, edge - 1.5 * dir, rnd(s.seed + 77, 2 * i)),
            lerp(1.2, s.page.1 - 1.2, rnd(s.seed + 77, 2 * i + 1)),
        );
        let (roll, r) = (6.0 * rnd(s.seed + 78, i), 0.5 * k);
        fx.paper().poly(&plectrum(c, 1.24 * r, roll, 16), INK, 0.9).poly(
            &plectrum(c, r, roll, 16),
            PICKS[(i % 7) as usize],
            1.0,
        );
    }
}
