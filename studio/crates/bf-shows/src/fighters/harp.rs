//! HARP's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is a harp seal, as in its Boxing: a fat
//! pearl seal, seen from above, with the dark harp on its back that the real animal has, and its glass ball on its nose.
//! Every trick earns it a fish.
//!
//! - Ordinary, GLISSANDO (curve, makes cover): it slides over on its belly, the page freezing under it, tosses its ball
//!   up, whips round and slaps the enemy with its tail; it does not even look. The ball comes down on its nose, and it is
//!   thrown a fish. The ice piles up to a ridge before the enemy. (One time in three it spins all the way over, like a
//!   curling stone; one time in three the fish lands on the ball, and it balances both.)
//! - LV2, HARP SEAL (fan, dealt out): it bends until nose and tail nearly meet, strings snap in between, and it shoots
//!   five herrings off them. Then it cannot bear to see them lie there: it slides through and eats them all.
//! - LV3, SEALED (shield): every ball of its side goes into an envelope. Golden wax drips on the enemy, drop by drop, and
//!   the seal that is pressed into it is the seal: it falls out of the sky on its belly.
//! - LOW, ORCA-STRA (wave): it sits on an ice floe and a black fin goes round it. It throws its fish to the other side,
//!   and a whole row of orcas swims after it. One comes back with the fish in its mouth.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, dist, ei, eio, eo, fade, lerp, off, polar, pop, rnd, rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, HIGH, Hit, HitKind, INK, LOW, MID, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wear, Worn, blob,
    hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(glissando).hit(Hit { dust: 0.4, ..Hit::FULL }),
    lv2: Act::new(harp_seal).marks(scales).hit(Hit { dust: 0.4, ..Hit::FULL }),
    lv3: Act::new(sealed).marks(wax_print).hit(Hit { dust: 0.4, ..Hit::FULL }),
    low: Act::new(orca_stra).marks(tide).hit(Hit {
        star: 0.55,
        dust: 0.0,
        ..Hit::FULL
    }),
    wears: Some(posted),
};

/// Its coat, the harp on its back and its face's dark; the ice; a herring; the wax and its shade; an orca; the sea.
const COAT: Col = hex(0xf2e6cc);
const FLIPPER: Col = hex(0xc9b48a);
const MARK: Col = hex(0x2b2430);
const STRING: Col = hex(0xffc83d);
const ICE: Col = hex(0xbfe6f5);
const ICE_LO: Col = hex(0x4f9fc4);
const HERRING: Col = hex(0x8fb4cf);
const HERRING_LO: Col = hex(0x44698c);
const WAX: Col = hex(0xf0a81e);
const WAX_LO: Col = hex(0x9c5c08);
const ORCA: Col = hex(0x1d2028);
const SEA: Col = hex(0x2f7fae);
const SEA_LO: Col = hex(0x174f78);
const LETTER: Col = hex(0xfdf6e3);
const LETTER_LO: Col = hex(0xd6c49c);

// ---- the seal

/// The seal from above.
#[derive(Clone, Copy)]
struct Seal {
    /// The tip of its nose on the page, and the way it looks.
    nose: P,
    way: f64,
    /// How far its body turns from its nose to its tail, radians.
    bend: f64,
    /// How far its front flippers stand out, 0 to 1, and how far its tail is swung aside, radians.
    flap: f64,
    tail: f64,
    /// How big and how fat it is (1: as it is), and how far its mouth is open, 0 to 1.
    size: f64,
    fat: f64,
    open: f64,
    /// Where in its body a swallowed fish is, 0 to 1 (none: below 0).
    lump: f64,
}

const SEAL: Seal = Seal {
    nose: (0.0, 0.0),
    way: 0.0,
    bend: 0.0,
    flap: 0.35,
    tail: 0.0,
    size: 1.0,
    fat: 1.0,
    open: 0.0,
    lump: -1.0,
};
/// How long it is from nose to tail, in balls, and how many pieces its back is reckoned in.
const LONG: f64 = 4.3;
const BACK: u32 = 24;

/// How wide it is at `u` of its length, to each side.
fn girth(u: f64) -> f64 {
    const AT: [(f64, f64); 12] = [
        (0.0, 0.1),
        (0.03, 0.27),
        (0.08, 0.44),
        (0.14, 0.52),
        (0.21, 0.5),
        (0.27, 0.54),
        (0.37, 0.78),
        (0.5, 0.9),
        (0.63, 0.78),
        (0.78, 0.48),
        (0.9, 0.24),
        (1.0, 0.17),
    ];
    for w in AT.windows(2) {
        if u <= w[1].0 {
            return lerp(w[0].1, w[1].1, seg(u, w[0].0, w[1].0));
        }
    }
    0.17
}

impl Seal {
    /// Itself behind the ball at `ball`, which lies on its nose, looking `way`.
    fn under(self, ball: P, way: f64) -> Seal {
        Seal {
            nose: polar(ball, way + PI, 0.95),
            way,
            ..self
        }
    }

    /// Its back: points from its nose to its tail, and the way back there.
    fn back(&self) -> Vec<(P, f64)> {
        let mut p = self.nose;
        let step = LONG * self.size / f64::from(BACK);
        (0..=BACK)
            .map(|i| {
                let u = f64::from(i) / f64::from(BACK);
                let w = self.way + PI + self.bend * u + self.tail * seg(u, 0.55, 1.0);
                let at = p;
                p = polar(p, w, step);
                (at, w)
            })
            .collect()
    }

    /// The point `u` along it and `x` of its width to its left (-1) or right (1).
    fn on(&self, back: &[(P, f64)], u: f64, x: f64) -> P {
        let i = ((u * f64::from(BACK)).round() as usize).min(back.len() - 1);
        let (p, w) = back[i];
        polar(p, w - PI / 2.0, x * self.wide(u))
    }

    fn wide(&self, u: f64) -> f64 {
        let lump = if self.lump >= 0.0 {
            0.26 * fade((u - self.lump).abs(), 0.16)
        } else {
            0.0
        };
        (girth(u) * lerp(1.0, self.fat, seg(u, 0.15, 0.4)) + lump) * self.size
    }
}

/// A leaf from `p` toward `way`, `long` and `wide`: a flipper, a fluke, a fin.
fn leaf(p: P, way: f64, long: f64, wide: f64) -> Vec<P> {
    [
        (0.0, -0.32),
        (0.3, -0.48),
        (0.7, -0.5),
        (0.95, -0.28),
        (1.0, 0.0),
        (0.93, 0.26),
        (0.65, 0.42),
        (0.3, 0.42),
        (0.0, 0.32),
    ]
    .iter()
    .map(|&(x, y)| off(p, way, x * long, y * wide))
    .collect()
}

/// The outline of something along `back` that is `wide(u)` at `u`.
fn outline(back: &[(P, f64)], wide: impl Fn(f64) -> f64) -> Vec<P> {
    let n = back.len() - 1;
    let side = |k: f64| {
        back.iter()
            .enumerate()
            .map(move |(i, &(p, w))| (i, p, w, k))
            .collect::<Vec<_>>()
    };
    let mut pts: Vec<P> = side(1.0)
        .into_iter()
        .map(|(i, p, w, k)| polar(p, w + k * PI / 2.0, wide(i as f64 / n as f64)))
        .collect();
    pts.extend(
        side(-1.0)
            .into_iter()
            .rev()
            .map(|(i, p, w, k)| polar(p, w + k * PI / 2.0, wide(i as f64 / n as f64))),
    );
    pts
}

/// Draws the seal, `h` over the page; `lit` of the harp on its back shines (0 to 1).
fn seal(fx: &mut Fx, z: &Seal, h: f64, lit: f64) {
    if z.size < 0.05 {
        return;
    }
    let back = z.back();
    let k = z.size;
    let mut t = Tool::new(Place::page(h));
    // its flippers and its tail, under it
    for side in [-1.0, 1.0] {
        let u = 0.34;
        let (_, w) = back[(u * f64::from(BACK)) as usize];
        let root = z.on(&back, u, 0.72 * side);
        t.slab(
            &leaf(root, w - side * lerp(0.35, 1.45, z.flap), 1.25 * k, 0.62 * k),
            FLIPPER,
        );
        let (p, w) = back[back.len() - 2];
        t.slab(&leaf(p, w - side * 0.42, 1.05 * k, 0.62 * k), FLIPPER);
    }
    t.slab(&outline(&back, |u| z.wide(u)), COAT);
    // the harp on its back: its two arms, joined over the shoulders, and the strings between
    let arm = |x: f64| {
        [0.7, 0.62, 0.54, 0.46, 0.39]
            .iter()
            .map(|&u| z.on(&back, u, x * lerp(0.42, 0.72, seg(u, 0.35, 0.66))))
            .collect::<Vec<_>>()
    };
    let mut line = arm(-1.0);
    line.push(z.on(&back, 0.335, 0.0));
    line.extend(arm(1.0).into_iter().rev());
    for (i, u) in [0.43, 0.5, 0.57, 0.64].into_iter().enumerate() {
        let x = 0.62;
        let on = seg(lit * 4.0, i as f64, i as f64 + 0.5);
        t.taper(
            &[z.on(&back, u, -x), z.on(&back, u, x)],
            lerp(0.035, 0.07, on) * k,
            lerp(0.035, 0.07, on) * k,
            mix(FLIPPER, STRING, on),
        )
        .flat();
    }
    t.taper(&smooth(&line, 3), 0.13 * k, 0.13 * k, MARK).flat();
    // its face: two big eyes, the nose, the whiskers
    for side in [-1.0, 1.0] {
        let eye = z.on(&back, 0.125, 0.56 * side);
        t.dot(eye, 0.135 * k, MARK).flat();
        t.dot(polar(eye, -PI / 2.0 - 0.6, 0.055 * k), 0.05 * k, WHITE).flat();
        for i in 0..2 {
            let from = z.on(&back, 0.045, 0.7 * side);
            let way = z.way + side * (1.2 + 0.45 * f64::from(i));
            t.taper(&[from, polar(from, way, 0.42 * k)], 0.018 * k, 0.012 * k, MARK)
                .flat();
        }
    }
    if z.open > 0.1 {
        // its mouth, wide open: the red of it, and a jaw on each side
        let hinge = z.on(&back, 0.1, 0.0);
        let gape = 0.62 * z.open;
        let tip = |side: f64| polar(hinge, z.way + side * gape, 0.92 * k);
        t.slab(&[polar(hinge, z.way + PI, 0.1 * k), tip(-1.0), tip(1.0)], hex(0xc23145))
            .flat();
        for side in [1.0, -1.0] {
            t.slab(&leaf(hinge, z.way + side * (gape + 0.18), 1.0 * k, 0.5 * k), COAT);
        }
        t.dot(polar(hinge, z.way - (gape + 0.18), 0.94 * k), 0.12 * k, MARK)
            .flat();
    } else {
        t.dot(polar(z.nose, z.way + PI, 0.09 * k), 0.13 * k, MARK).flat();
    }
    fx.tool(t);
}

/// A herring, its middle at `at` and `h` over the page, looking `way`, its tail bent aside by `bent`.
fn herring(fx: &mut Fx, at: P, h: f64, way: f64, k: f64, bent: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(up(at, h), way));
    let y = |x: f64| -bent * (x - 0.2).min(0.0) * (x - 0.2).min(0.0);
    let body: Vec<P> = [
        (0.95, 0.0),
        (0.72, 0.2),
        (0.35, 0.31),
        (-0.1, 0.29),
        (-0.55, 0.13),
        (-1.0, 0.36),
        (-0.86, 0.0),
        (-1.0, -0.36),
        (-0.55, -0.13),
        (-0.1, -0.29),
        (0.35, -0.31),
        (0.72, -0.2),
    ]
    .iter()
    .map(|&(x, v)| (k * x, k * (v + y(x))))
    .collect();
    t.slab(&body, HERRING).metal();
    t.taper(
        &[
            (0.55 * k, 0.13 * k),
            (0.1 * k, (0.16 + y(0.1)) * k),
            (-0.5 * k, (0.05 + y(-0.5)) * k),
        ],
        0.075 * k,
        0.03 * k,
        HERRING_LO,
    )
    .flat();
    t.dot((0.62 * k, 0.03 * k), 0.09 * k, WHITE).flat();
    t.dot((0.65 * k, 0.03 * k), 0.05 * k, INK).flat();
    fx.tool(t);
}

/// Whether this is a match's first turn: its balls land on their mats just before the one.
fn opening(s: &Strike) -> bool {
    s.t - s.now < 4.5 * s.beat
}

/// Whether its ball is still on its way from the fight bill to its mat.
fn not_there_yet(s: &Strike) -> bool {
    opening(s) && s.b < -0.15
}

/// The strip of ice along `pts`, `a` of it there.
fn ice(fx: &mut Fx, pts: &[P], a: f64, seed: u64) {
    if pts.len() < 2 || a <= 0.0 {
        return;
    }
    fx.paper()
        .stroke(pts, 1.24, 1.24, INK, a)
        .stroke(pts, 1.12, 1.12, hex(0x2f86c8), a)
        .stroke(pts, 0.94, 0.94, hex(0x74d2ff), a);
    fx.light().stroke(pts, 0.84, 0.84, hex(0x9fdcf5), 0.62 * a);
    for (i, w) in pts.windows(2).enumerate().step_by(3) {
        let n = i as u64;
        let way = angle(w[0], w[1]);
        let p = off(w[0], way, 0.0, 0.7 * rnd2(seed, n));
        fx.light().line(
            p,
            polar(p, way + 0.5, 0.5 + 0.4 * rnd(seed, n + 40)),
            0.07,
            WHITE,
            0.8 * a,
        );
    }
}

/// A heap of ice, `up_` of it out of the page: shards that stand against each other.
fn shards(fx: &mut Fx, at: P, way: f64, up_: f64, seed: u64) {
    if up_ <= 0.02 {
        return;
    }
    for i in 0..6u32 {
        let n = u64::from(i);
        let x = (f64::from(i) - 2.5) * 0.52;
        let p = off(at, way, 0.3 * rnd2(seed, n), x);
        let tall = (1.0 + 0.7 * rnd(seed, n + 9)) * up_ * (1.0 - 0.12 * x.abs());
        let lean = 0.45 * rnd2(seed, n + 20);
        let mut t = Tool::new(Place::facing(up(p, LOW + 0.05 * f64::from(i)), lean));
        t.slab(
            &[
                (-0.34, -0.3),
                (-0.26, 0.5 * tall),
                (0.04, tall),
                (0.3, 0.42 * tall),
                (0.36, -0.3),
            ],
            if i % 2 == 0 { ICE } else { mix(ICE, ICE_LO, 0.3) },
        );
        t.slab(
            &[(-0.2, -0.1), (-0.14, 0.45 * tall), (0.02, 0.8 * tall), (0.0, -0.1)],
            WHITE,
        )
        .flat();
        fx.tool(t);
    }
}

/// A fish is thrown to the seal whose head is at `head`: `u` of its way.
fn paid(fx: &mut Fx, head: P, way: f64, u: f64) {
    if u > 0.0 && u < 1.0 {
        let from = polar(head, way + 1.9, 4.6);
        let on = angle(from, head);
        herring(
            fx,
            along(from, head, u),
            MID + 0.5 + 3.2 * bump(u) * (1.0 - 0.3 * u),
            on + TAU * (1.0 - u),
            1.1 - 0.75 * seg(u, 0.8, 1.0),
            0.35 * sin(20.0 * u),
        );
    }
}

// ---- GLISSANDO: over on its belly, and round with the tail

fn glissando(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let half = 0.5 * LONG;
    // one time in three it throws its ball ahead at once and spins all the way over, like a curling stone; one time in
    // three the fish lands on the ball on its nose, and it balances both
    let trick = if opening(s) { 0 } else { (3.0 * rnd(s.seed, 61)) as u32 };
    let (curls, balances) = (trick == 1, trick == 2);
    let tossed = if curls { -2.75 } else { -1.15 };
    // where the middle of its body stops, its tail as long as the way that is left
    let stops = polar(touch, way + PI, half + 0.75);
    let far = (1.0 - (half + 0.75) / shot.len.max(4.0)).max(0.2);
    let slide = eio(s.on(-3.0, -0.62));
    let home = eio(s.on(2.1, 3.7));
    // the ice: it freezes before its nose, and melts when it is home
    let reach = if s.b < 0.0 { slide } else { 1.0 };
    let strip: Vec<P> = (0..=22).map(|i| shot.at(far * reach * f64::from(i) / 22.0).0).collect();
    if reach > 0.03 {
        ice(fx, &strip, 1.0 - s.on(3.3, 4.2), s.seed);
    }
    for w in &s.walls {
        let u = pop(seg(w.age, 0.0, 0.16)) * (1.0 - s.on(3.5, 4.2));
        shards(fx, w.at, way, u, s.seed);
    }
    // it comes to rest where its ball, before its nose, lies over nobody else's
    let kicked = polar(stops, way + PI, 0.5);
    let catches = |aside: f64| polar(kicked, way + PI + aside, half + 0.95);
    let room = |aside: f64| {
        s.foes
            .iter()
            .chain(&s.mates)
            .filter(|b| b.ball != s.who)
            .map(|b| dist(b.at, catches(aside)))
            .fold(2.7, f64::min)
            - 0.2 * aside.abs()
    };
    let aside = [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2]
        .into_iter()
        .max_by(|&a, &b| room(a).total_cmp(&room(b)))
        .unwrap_or(0.0);
    // where its body's middle is, and where it looks
    let turns = PI * if curls { 5.0 } else { 1.0 };
    let whirl = if curls {
        let u = s.on(-2.75, 0.0);
        lerp(u, ei(u), 0.5)
    } else {
        ei(s.on(-1.0, 0.0))
    };
    let (mid, looks) = if s.b < 0.0 || s.age <= 0.0 {
        let u = far * slide;
        let (p, w) = shot.at(u);
        let w = if u < 0.02 { s.way } else { w };
        let p = if slide < 1.0 { p } else { stops };
        let p = along(polar(p, w + PI, half + 0.95), stops, ei(s.on(-1.4, -0.4)));
        (p, turn(w, way, s.on(-1.6, -0.6)) + turns * whirl)
    } else {
        // home again along the ice, its ball before it
        let u = far * (1.0 - home);
        let (p, w) = shot.at(u);
        let back = polar(stops, way + PI, 0.5 * eo(s.on(0.0, 0.6)));
        let there = polar(s.me, s.way + PI, half + 0.95);
        let p = along(back, along(p, there, ei(home)), eo(s.on(2.1, 2.5)));
        let ends = s.on(3.3, 3.75);
        let aside = aside * eio(s.on(0.15, 0.9)) * (1.0 - s.on(2.1, 2.5));
        (p, turn(way, w, s.on(2.1, 2.5)) + turns + aside + PI * ends)
    };
    let out = pop(s.on(-4.0, -3.6)) * (1.0 - s.on(3.75, 4.1));
    let gulp = if balances { s.on(3.0, 3.7) } else { s.on(1.95, 2.9) };
    let z = Seal {
        nose: polar(mid, looks, half * out),
        way: looks,
        tail: 0.9 * bump(s.on(-0.7, 0.5)) + 0.22 * sin(TAU * 1.5 * slide) * (1.0 - s.on(-1.2, -1.0)),
        flap: 0.3 + 0.7 * bump(s.on(-1.2, 0.3)) + 0.5 * bump(s.on(1.0, 1.5)),
        size: out,
        lump: if gulp > 0.0 && gulp < 1.0 {
            0.1 + 0.8 * gulp
        } else {
            -1.0
        },
        ..SEAL
    };
    // its ball: on its nose, and in the air from the toss to the catch
    let toss = s.on(tossed, 1.0);
    let on_nose = polar(z.nose, z.way, 0.95);
    let tossed_at = if curls {
        polar(s.me, s.way, 0.4)
    } else {
        polar(shot.at(far).0, way + PI, 0.9)
    };
    let caught_at = catches(aside);
    let ball = if toss <= 0.0 {
        on_nose
    } else if toss < 1.0 {
        along(tossed_at, caught_at, toss)
    } else {
        on_nose
    };
    let ball = if out < 1.0 || s.b > 3.7 { s.me } else { ball };
    // (in a match's first turn its ball is still in the air: it goes without)
    if !opening(s) {
        fx.pose(
            s.who,
            Pose {
                off: (ball.0 - s.me.0, ball.1 - s.me.1),
                lift: if toss < 1.0 { 6.0 * bump(toss) } else { 0.0 },
                roll: 360.0 * eio(toss) * if curls { 2.0 } else { 1.0 },
                ..Pose::REST
            },
        );
    }
    if slide > 0.05 && slide < 0.98 {
        fx.streaks(up(polar(mid, looks + PI, half), LOW), looks, 2.6, 1.3, WHITE, 0.9);
    }
    seal(fx, &z, LOW + 0.4, slide * (1.0 - s.on(1.0, 2.0)));
    // the slap: the crescent its tail leaves
    if s.b > -0.35 && s.now < 0.28 {
        let a = s.on(-0.35, -0.02) * (1.0 - seg(s.now, 0.05, 0.28));
        fx.blade(up(stops, MID), half + 0.6, way - 2.1, way + 0.1, 0.55, WHITE, a);
    }
    let head = polar(z.nose, z.way + PI, 0.45);
    if balances {
        // onto the ball it flies, there it lies and rocks, and down it slides
        paid(fx, on_nose, z.way, 0.97 * s.on(1.1, 1.8));
        let (lies, slips) = (s.on(1.8, 2.75), s.on(2.7, 3.0));
        if lies > 0.0 && slips < 1.0 {
            let at = along(on_nose, head, ei(slips));
            let rocks = 0.45 * sin(TAU * 2.0 * lies) * (1.0 - 0.6 * lies);
            herring(
                fx,
                at,
                MID + 1.4,
                z.way + PI / 2.0 + rocks,
                1.1 - 0.75 * slips,
                0.3 * rocks,
            );
        }
    } else {
        paid(fx, head, z.way, s.on(1.15, 2.0));
    }
}

// ---- HARP SEAL: it is the harp, and the strings shoot herrings

/// How big it is as a harp, and how far round its body goes.
const HARP_R: f64 = 2.25;

/// How long a herring flies, in beats.
const FLIES: f64 = 2.0;

/// The herrings: the shot whose way each takes, and how long ago it landed. (What the fan deals out to a ball after the
/// first one is told as a blow only.)
fn herrings(s: &Strike) -> Vec<(&Shot, f64)> {
    let mut all: Vec<(&Shot, f64)> = Vec::new();
    for b in s.blows.iter().filter(|b| b.kind == HitKind::Own && !b.above) {
        let near = |q: &&Shot| dist(q.at(1.0).0, b.rim);
        if let Some(q) = s.shots.iter().min_by(|p, q| near(p).total_cmp(&near(q))) {
            all.push((q, b.age));
        }
    }
    for q in &s.shots {
        if !all.iter().any(|&(_, age)| (age - q.age).abs() < 0.03) {
            all.push((q, q.age));
        }
    }
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    all
}

fn harp_seal(fx: &mut Fx, s: &Strike) {
    if s.shots.is_empty() || not_there_yet(s) {
        return;
    }
    let all = herrings(s);
    let last = all.iter().map(|q| q.1 - s.age).fold(0.0f64, f64::min).abs();
    let done = last / s.beat;
    // the middle of the harp, before its ball
    let o = polar(s.me, s.way, 0.75 + HARP_R);
    let bent = pop(s.on(-3.6, -2.9)) * (1.0 - eo(s.on(done + 0.1, done + 0.6)));
    let big = lerp(1.0, 1.5, bent) * pop(s.on(-4.0, -3.7));
    let round = 2.95;
    let top = polar(o, s.way - 0.5 * round + PI, HARP_R);
    let lies = polar(s.me, s.way + PI, 0.95);
    let left = s.b > done + 0.3;
    if !left {
        let z = Seal {
            nose: along(lies, top, bent),
            way: s.way + bent * (PI / 2.0 - 0.5 * round),
            bend: round * bent,
            size: big,
            fat: lerp(1.0, 0.72, bent),
            flap: 0.1,
            ..SEAL
        };
        // (its nose is up, its tail down, its back to its ball)
        seal(fx, &z, LOW + 0.4, s.on(-3.2, -2.4));
        strings(fx, s, &all, o, pop(s.on(-3.0, -2.7)) * bent);
    }
    // the herrings
    for (i, &(q, age)) in all.iter().enumerate() {
        let n = i as u64;
        let nock = polar(o, s.way, 0.35);
        let since = age + FLIES * s.beat;
        let u = since / (FLIES * s.beat);
        if since < 0.0 {
            // on the string, drawn back until it goes
            let u = seg(since, -0.55 * s.beat, 0.0);
            if u > 0.0 {
                let way = q.at(0.02).1;
                herring(
                    fx,
                    polar(nock, way, 0.3 - 0.9 * eo(u)),
                    MID + 0.4,
                    way,
                    1.05 * pop(u.min(0.4) / 0.4),
                    0.0,
                );
            }
        } else if u < 1.0 {
            let (p, way) = q.at(u);
            let p = along(nock, p, seg(u, 0.0, 0.25));
            fx.streaks(up(polar(p, way, -0.8), MID), way, 2.2, 0.6, WHITE, 0.8);
            herring(fx, p, MID + 0.4 + 1.2 * bump(u), way, 1.05, 0.5 * sin(50.0 * since));
        } else {
            // it slaps him broadside, tumbles off, and lies there
            let (p, way) = q.at(1.0);
            let u = seg(age, 0.0, 0.5);
            let side = lies_on(i);
            let at = off(
                p,
                way,
                -0.25 - 0.7 * eo(u),
                side * (0.2 + (1.7 + 0.5 * rnd(s.seed, n)) * eo(u)),
            );
            let turned = way + side * (1.35 + 3.4 * eo(u) + 0.6 * rnd2(s.seed, n + 7));
            let flop = 0.8 * sin(TAU * 1.6 * age / s.beat) * (1.0 - seg(age, 0.8, 1.6));
            let eaten = s.b > eaten_at(s, done, at);
            if !eaten {
                let h = if u < 0.35 { MID + 0.5 } else { LOW + 0.2 };
                herring(fx, at, h + 1.8 * bump(u), turned, 1.05, flop);
            }
        }
    }
    // it cannot see them lie there: through it slides, its mouth open
    if left && s.b > done + 0.5 {
        let (from, to) = eats(s);
        let u = s.on(done + 0.5, done + 2.1);
        if u < 1.0 {
            let way = angle(from, to);
            let nose = along(from, to, u);
            let back: Vec<P> = (0..=8).map(|i| polar(nose, way + PI, 0.8 * f64::from(i))).collect();
            ice(fx, &back, 0.8, s.seed);
            let z = Seal {
                nose,
                way,
                size: 1.15,
                fat: 1.0 + 0.25 * u,
                open: 0.55 + 0.45 * sin(TAU * 7.0 * u),
                flap: 0.5 + 0.4 * sin(TAU * 4.0 * u),
                tail: 0.3 * sin(TAU * 4.0 * u),
                lump: (u * 3.0).fract(),
                ..SEAL
            };
            seal(fx, &z, LOW + 0.5, 0.0);
        }
    }
}

/// Which side of its way the `i`th herring falls to.
fn lies_on(i: usize) -> f64 {
    if (i / 2).is_multiple_of(2) { 1.0 } else { -1.0 }
}

/// The way it slides as it eats them: past the enemies, on the side it shot from, from below the picture to above it.
fn eats(s: &Strike) -> (P, P) {
    let n = s.shots.len().max(1) as f64;
    let mid = s.shots.iter().fold((0.0, 0.0), |a, q| {
        let p = q.at(1.0).0;
        (a.0 + p.0 / n, a.1 + p.1 / n)
    });
    let x = mid.0 - 0.75 * s.dir();
    ((x - 1.5 * s.dir(), mid.1 + 11.0), (x, mid.1 - 12.0))
}

/// When its mouth is where the fish at `at` lies, in beats.
fn eaten_at(s: &Strike, done: f64, at: P) -> f64 {
    let (from, to) = eats(s);
    lerp(done + 0.5, done + 2.1, seg(from.1 - at.1, 0.0, from.1 - to.1))
}

/// The harp's strings between its nose and its tail, `k` of them there; each swings after its herring has left.
fn strings(fx: &mut Fx, s: &Strike, all: &[(&Shot, f64)], o: P, k: f64) {
    const COLS: [Col; 4] = [hex(0xd23a3a), hex(0x2b2430), hex(0xffc83d), hex(0xd23a3a)];
    for (i, col) in COLS.into_iter().enumerate() {
        let d = -0.75 + 0.5 * i as f64;
        let long = 1.72 * k * (1.0 - 0.16 * d * d);
        let c = polar(o, s.way, d);
        let (mut pull, mut swing) = (0.0, 0.0);
        for (n, &(_, age)) in all.iter().enumerate() {
            let gone = age + FLIES * s.beat;
            if n % 4 == i {
                if gone < 0.0 {
                    pull += 0.8 * eo(seg(gone, -0.55 * s.beat, 0.0));
                } else {
                    swing += 0.4 * sin(95.0 * gone) * fade(gone, 0.45);
                }
            }
        }
        let belly = swing - pull;
        let pts: Vec<(P, f64)> = (0..=12)
            .map(|j| {
                let v = f64::from(j) / 6.0 - 1.0;
                (off(c, s.way, belly * (1.0 - v * v), v * long), 0.09)
            })
            .collect();
        fx.band(LOW + 0.6, pts, col, 0.15, true, 1.0);
    }
}

/// What stays of HARP SEAL: a handful of scales, and a fishbone, picked clean.
fn scales(fx: &mut Fx, s: &Strike) {
    for (i, (q, age)) in herrings(s).into_iter().enumerate().step_by(2) {
        if age < 0.0 {
            continue;
        }
        let (p, way) = q.at(1.0);
        let side = lies_on(i);
        let at = off(p, way, -0.95, side * (1.9 + 0.5 * rnd(s.seed, i as u64)));
        let turned = way + side * (4.75 + 0.6 * rnd2(s.seed, i as u64 + 7));
        let a = s.on(3.2, 3.6) * 0.75;
        let mut pen = fx.paper();
        pen.line(polar(at, turned, 0.6), polar(at, turned, -0.7), 0.09, HERRING_LO, a);
        for j in 0..4 {
            let c = polar(at, turned, 0.35 - 0.28 * f64::from(j));
            let w = 0.3 - 0.05 * f64::from(j);
            pen.line(
                polar(c, turned + PI / 2.0, w),
                polar(c, turned - PI / 2.0, w),
                0.07,
                HERRING_LO,
                a,
            );
        }
        pen.disc(polar(at, turned, 0.72), 0.2, HERRING_LO, a);
        pen.poly(
            &[
                polar(at, turned, -0.62),
                off(at, turned, -1.0, 0.3),
                off(at, turned, -0.88, 0.0),
                off(at, turned, -1.0, -0.3),
            ],
            HERRING_LO,
            a,
        );
    }
}

// ---- SEALED: every ball of its side in an envelope, and the seal is the seal

fn sealed(fx: &mut Fx, s: &Strike) {
    for g in s.given.iter().filter(|g| g.what == Wear::Shield && g.age < 0.0) {
        let u = pop(s.on(-3.6, -3.0));
        envelope(fx, g.at, u, 0.0, 0.0);
    }
    let Some(shot) = s.shots.first() else { return };
    if not_there_yet(s) {
        return;
    }
    let (touch, way) = shot.at(1.0);
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    // the wax: a drop on every beat, a puddle that grows, and the splat
    for (i, b) in [-3.0, -2.0, -1.0].into_iter().enumerate() {
        let p = polar(c, way + PI + 0.7 * (i as f64 - 1.0), 1.5);
        let u = s.on(b - 0.6, b);
        if u > 0.0 && u < 1.0 {
            let mut t = Tool::new(Place::facing(up(p, MID + HIGH * (1.0 - ei(u))), 0.0));
            t.slab(
                &[
                    (0.0, 1.1),
                    (0.28, 0.35),
                    (0.42, -0.1),
                    (0.3, -0.45),
                    (0.0, -0.6),
                    (-0.3, -0.45),
                    (-0.42, -0.1),
                    (-0.28, 0.35),
                ],
                WAX,
            )
            .metal();
            fx.tool(t);
        }
        let v = s.since(b);
        if (0.0..0.35).contains(&v) {
            fx.crown(up(p, LOW), 1.0, v / 0.35, WAX, s.seed + i as u64);
        }
    }
    let r = 0.55 * eo(s.on(-3.0, -2.8)) + 0.55 * eo(s.on(-2.0, -1.8)) + 0.5 * eo(s.on(-1.0, -0.8));
    let r = r + 1.0 * eo(seg(s.age, 0.0, 0.12));
    let under = polar(c, way + PI, 1.05);
    wax(fx, under, r, 1.0, s.seed);
    if s.age > 0.0 {
        fx.crown(up(under, LOW), 3.6, seg(s.now, 0.0, 0.5), WAX, s.seed);
    }
    // the seal: off its mat, up, out of the picture nearly, and down on its belly across the wax
    let lands = polar(touch, way + PI, 0.35);
    let u = s.on(-2.6, 0.0);
    let z = if s.b < -2.6 {
        let crouch = bump(s.on(-3.2, -2.6));
        Seal {
            size: pop(s.on(-4.0, -3.6)) * (1.0 - 0.12 * crouch),
            fat: 1.0 + 0.25 * crouch,
            flap: 0.35 + 0.65 * s.on(-3.0, -2.6),
            ..SEAL.under(s.me, s.way)
        }
    } else {
        Seal {
            nose: along(polar(s.me, s.way + PI, 0.95), polar(lands, way, 0.45), u),
            way: along((s.way, 0.0), (way, 0.0), u).0,
            flap: 1.0,
            fat: 1.0 + 0.3 * fade(s.age.max(0.0), 0.5) * f64::from(u8::from(s.b >= 0.0)),
            tail: 0.25 * sin(s.t * 14.0) * (1.0 - u),
            ..SEAL
        }
    };
    let h = LOW + 0.5 + 9.0 * bump(lerp(u, eo(u), 0.25));
    if s.b < 0.0 || s.age <= 0.0 {
        if u > 0.75 {
            fx.streaks(up(z.nose, MID + 1.0), way, 2.0, 1.4, WHITE, u - 0.6);
        }
        seal(fx, &z, if u >= 1.0 { MID + 0.2 } else { h }, 0.0);
    } else {
        // it peels itself off, and slides home, wax on its belly
        let v = eio(s.on(0.9, 2.6));
        let to = polar(s.me, s.way + PI, 0.95);
        let peel = bump(s.on(0.6, 1.2));
        let z = Seal {
            nose: along(z.nose, to, v),
            way: way + 0.12 * sin(TAU * 3.0 * s.on(0.4, 1.0)) * peel,
            size: 1.0 - s.on(3.6, 4.1),
            flap: 1.0 - 0.6 * v,
            tail: 0.4 * sin(TAU * 2.0 * v),
            ..z
        };
        seal(fx, &z, if s.b < 0.9 { MID + 0.2 } else { LOW + 0.4 }, 0.0);
    }
    if s.age > 0.0 {
        print(fx, polar(under, way + PI, 1.15), way, s.on(1.0, 1.5), false);
    }
}

/// A puddle of golden wax at `c`, `r` round.
fn wax(fx: &mut Fx, c: P, r: f64, a: f64, seed: u64) {
    if r < 0.05 {
        return;
    }
    fx.paper()
        .poly(&blob(c, r + 0.13, 1.3, seed), INK, a)
        .poly(&blob(c, r, 1.3, seed), hex(0xc07a10), a)
        .poly(&blob((c.0 - 0.08, c.1 - 0.13), r * 0.88, 1.3, seed), hex(0xffd23c), a)
        .arc(c, r * 0.68, 0.13, -2.6, -1.4, mix(WAX, WHITE, 0.8), a)
        .arc(c, r * 0.68, 0.13, -1.2, -1.0, mix(WAX, WHITE, 0.8), a);
}

/// The harp pressed into wax at `c`, `a` of it there; `small` for an envelope's.
fn print(fx: &mut Fx, c: P, way: f64, a: f64, small: bool) {
    if a <= 0.0 {
        return;
    }
    let k = if small { 0.4 } else { 1.0 };
    let line: Vec<P> = [
        (-0.75, 0.62),
        (-0.2, 0.62),
        (0.3, 0.42),
        (0.5, 0.0),
        (0.3, -0.42),
        (-0.2, -0.62),
        (-0.75, -0.62),
    ]
    .iter()
    .map(|&(x, y)| off(c, way, k * x, k * y))
    .collect();
    let mut pen = fx.paper();
    pen.stroke(&smooth(&line, 3), 0.16 * k, 0.16 * k, WAX_LO, a);
    for i in 0..4 {
        let x = -0.62 + 0.27 * f64::from(i);
        pen.line(
            off(c, way, k * x, -0.5 * k),
            off(c, way, k * x, 0.5 * k),
            0.07 * k,
            WAX_LO,
            a,
        );
    }
}

/// An envelope round the ball at `c`, `u` of it there, its seal `stamped`; `gone` from 0 to 1 as it is torn.
fn envelope(fx: &mut Fx, c: P, u: f64, stamped: f64, gone: f64) {
    if u < 0.03 || gone >= 1.0 {
        return;
    }
    let k = u * (1.0 - gone);
    let drop = 2.2 * (1.0 - u.min(1.0));
    let at = (c.0, c.1 + drop);
    // the back of it, with its flap up, behind the ball
    let mut t = Tool::new(Place::facing(up(at, LOW), 0.0).scaled(k, k));
    t.slab(&[(-2.05, 0.75), (-0.25, 2.0), (0.25, 2.0), (2.05, 0.75)], LETTER_LO);
    t.slab(
        &[(-2.05, 0.8), (2.05, 0.8), (2.05, -1.75), (-2.05, -1.75)],
        mix(LETTER_LO, INK, 0.25),
    )
    .flat();
    fx.tool(t);
    // the front of it: the ball looks out over the fold
    let mut t = Tool::new(Place::facing(up(at, MID + 0.25), 0.0).scaled(k, k));
    t.slab(
        &[
            (-1.95, 0.72),
            (-0.95, 0.0),
            (0.0, -0.42),
            (0.95, 0.0),
            (1.95, 0.72),
            (1.95, -1.65),
            (-1.95, -1.65),
        ],
        LETTER,
    );
    for side in [-1.0, 1.0] {
        t.taper(&[(1.9 * side, -1.6), (0.2 * side, -0.72)], 0.03, 0.03, LETTER_LO)
            .flat();
    }
    if stamped > 0.0 {
        let r = 0.56 * stamped;
        let edge: Vec<P> = (0..28)
            .map(|i| {
                let a = f64::from(i) * TAU / 28.0;
                polar((0.0, -0.86), a, r * (1.0 + 0.06 * sin(a * 7.0) + 0.05 * sin(a * 3.0)))
            })
            .collect();
        t.slab(&edge, WAX).metal();
        let harp: Vec<P> = [
            (-0.24, -0.26),
            (-0.24, 0.02),
            (-0.12, 0.2),
            (0.0, 0.24),
            (0.12, 0.2),
            (0.24, 0.02),
            (0.24, -0.26),
        ]
        .iter()
        .map(|&(x, y)| (x * stamped, -0.86 + y * stamped))
        .collect();
        t.taper(&harp, 0.05, 0.05, WAX_LO).flat();
    }
    fx.tool(t);
}

/// What SEALED leaves on a ball of its side: its envelope, until a shot tears it.
fn posted(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Shield {
        return;
    }
    if let Some(e) = w.ended {
        envelope(fx, w.at, 1.0, 1.0, seg(e, 0.0, 0.14));
        if e < 1.1 {
            fx.scraps(up(w.at, MID), e, 1.0, 16, 7.0, LETTER, w.seed);
            fx.chips(up(w.at, MID), w.blow, e, 0.8, 5, 6.0, WAX, w.seed);
        }
        return;
    }
    let thump = 1.0 + 0.08 * bump(seg(w.age, 0.0, 0.25));
    let stamped = lerp(1.7, 1.0, eo(seg(w.age, 0.0, 0.12)));
    envelope(fx, w.at, thump, stamped, 0.0);
}

/// What stays of SEALED: the wax, gone hard, and the harp in it.
fn wax_print(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    if s.b < 3.0 {
        return;
    }
    let (touch, way) = shot.at(1.0);
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    let under = polar(c, way + PI, 1.05);
    wax(fx, under, 2.6, 1.0, s.seed);
    print(fx, polar(under, way + PI, 1.15), way, 1.0, false);
}

// ---- ORCA-STRA: it is not the seal they want, it is the fish

/// How long an orca is, in balls.
const ORCA_LONG: f64 = 6.4;

/// An orca from above, its nose at `nose`, looking `way`; `swim` moves its tail, `k` is its size, `bend` how far its
/// body turns from nose to tail.
fn orca(fx: &mut Fx, nose: P, way: f64, k: f64, swim: f64, h: f64, bend: f64) {
    if k < 0.05 {
        return;
    }
    let mut p = nose;
    let step = ORCA_LONG * k / f64::from(BACK);
    let back: Vec<(P, f64)> = (0..=BACK)
        .map(|i| {
            let u = f64::from(i) / f64::from(BACK);
            let w = way + PI + bend * u + 0.35 * sin(swim - 2.0 * u) * u;
            let at = p;
            p = polar(p, w, step);
            (at, w)
        })
        .collect();
    let wide = |u: f64| {
        let r = if u < 0.35 {
            lerp(0.22, 1.12, sin(0.5 * PI * seg(u, 0.0, 0.35)))
        } else {
            lerp(1.12, 0.16, ei(seg(u, 0.3, 1.0)).max(seg(u, 0.35, 1.0) * 0.75))
        };
        r * k
    };
    let on = |u: f64, x: f64| {
        let (p, w) = back[(u * f64::from(BACK)) as usize];
        polar(p, w - PI / 2.0, x * wide(u))
    };
    let mut t = Tool::new(Place::page(h));
    for side in [-1.0, 1.0] {
        let (_, w) = back[7];
        t.slab(&leaf(on(0.3, 0.8 * side), w - side * 0.95, 1.7 * k, 1.0 * k), ORCA);
        let (p, w) = back[back.len() - 1];
        t.slab(&leaf(p, w - side * 0.95, 1.5 * k, 0.85 * k), ORCA);
    }
    t.slab(&outline(&back, wide), ORCA);
    // the white of it: over the eyes, along the flanks; the grey saddle; the fin
    for side in [-1.0, 1.0] {
        let (p, q) = (on(0.13, 0.6 * side), on(0.23, 0.66 * side));
        t.taper(&[p, along(p, q, 0.5), q], 0.13 * k, 0.21 * k, WHITE).flat();
        let f = [on(0.5, 0.92 * side), on(0.58, 0.72 * side), on(0.68, 0.86 * side)];
        t.taper(&f, 0.1 * k, 0.16 * k, WHITE).flat();
    }
    t.taper(&[on(0.46, 0.0), on(0.58, 0.0)], 0.34 * k, 0.2 * k, hex(0x8a93a3))
        .flat();
    fx.tool(t);
    let (p, w) = back[9];
    fin(fx, p, w, 1.5 * k, (h + 0.8).min(MID - 0.1));
}

/// A tall black fin at `p` whose tip lies toward `way`.
fn fin(fx: &mut Fx, p: P, way: f64, k: f64, h: f64) {
    let mut t = Tool::new(Place::page(h));
    t.slab(
        &[
            off(p, way, -0.42 * k, -0.05 * k),
            off(p, way, 0.1 * k, -0.34 * k),
            off(p, way, 0.75 * k, -0.52 * k),
            off(p, way, 1.05 * k, -0.42 * k),
            off(p, way, 0.72 * k, -0.18 * k),
            off(p, way, 0.55 * k, 0.12 * k),
        ],
        mix(ORCA, HERRING_LO, 0.25),
    );
    fx.tool(t);
}

/// The rows the orcas swim in: one for every enemy ball, and more where there is room between.
fn rows(s: &Strike) -> Vec<f64> {
    let mut y: Vec<f64> = s.foes.iter().map(|f| f.at.1).collect();
    y.sort_by(f64::total_cmp);
    let mut all = Vec::new();
    let mut last = -6.0;
    for v in y.into_iter().chain([s.page.1 + 6.0]) {
        let gap: f64 = v - last;
        let n = (gap / 4.2).floor() as i32;
        for i in 1..n {
            all.push(last + gap * f64::from(i) / f64::from(n));
        }
        if v < s.page.1 + 5.0 && (all.last().is_none_or(|&l| v - l > 2.0)) {
            all.push(v);
        }
        last = v;
    }
    all
}

fn orca_stra(fx: &mut Fx, s: &Strike) {
    if not_there_yet(s) {
        return;
    }
    let d = s.dir();
    let ahead = if d > 0.0 { 0.0 } else { PI };
    // the hole in the page round its mat, black water, and its floe
    let sea = pop(s.on(-4.0, -3.5)) * (1.0 - s.on(3.2, 4.0));
    if sea > 0.02 {
        fx.paper()
            .poly(&blob(s.me, 4.05 * sea, 0.25, s.seed), INK, 1.0)
            .poly(&blob(s.me, 3.9 * sea, 0.25, s.seed), SEA_LO, 1.0)
            .poly(&blob(s.me, 3.3 * sea, 0.3, s.seed + 1), SEA, 1.0)
            .poly(&blob(s.me, 2.42 * sea, 0.5, s.seed + 2), INK, 1.0)
            .poly(&blob(s.me, 2.28 * sea, 0.5, s.seed + 2), ICE, 1.0)
            .poly(
                &blob((s.me.0 - 0.1, s.me.1 - 0.15), 1.98 * sea, 0.5, s.seed + 2),
                WHITE,
                1.0,
            );
    }
    // the fin goes round it, faster and faster, until it sees the fish
    let circle = 0.6 * s.on(-3.8, -3.0) + 0.9 * s.on(-3.0, -1.9);
    let an = ahead + PI + TAU * circle;
    if s.b > -3.8 && s.b < -1.2 {
        let u = ei(s.on(-1.9, -1.2));
        let p = polar(s.me, an, 3.25);
        let p = (p.0 + 7.0 * d * u, p.1);
        let way = lerp(an + PI / 2.0, ahead + TAU * (circle.round()), u);
        let wake: Vec<P> = (0..8).map(|i| polar(s.me, an - 0.14 * f64::from(i), 3.25)).collect();
        if u < 0.05 {
            fx.paper().stroke(&wake, 0.3, 0.05, WHITE, 0.9);
        }
        let k = pop(s.on(-3.8, -3.4)) * (1.0 - ei(u));
        orca(fx, p, way, 0.62 * k, 12.0 * s.t, LOW + 0.2, -1.15 * (1.0 - u));
    }
    // the seal on the floe looks where the fin is, trembling, its ball held high
    let look = if s.b < -2.2 { an + 0.0 } else { ahead };
    let out = pop(s.on(-4.0, -3.7)) * (1.0 - s.on(3.6, 4.0));
    let shiver = 0.05 * sin(s.t * 60.0) * s.on(-3.6, -3.2) * (1.0 - s.on(-2.0, -1.6));
    let z = Seal {
        nose: polar(s.me, look, 0.95 + 0.45),
        way: look + shiver,
        size: 0.62 * out,
        flap: 0.4 + 0.5 * bump(s.on(-2.4, -1.9)) + 0.5 * sin(TAU * 2.0 * s.on(1.0, 3.0)).max(0.0),
        fat: 1.1,
        ..SEAL
    };
    seal(fx, &z, MID + 0.3, 0.0);
    // the fish it throws them
    let thrown = s.on(-2.1, -0.9);
    if thrown > 0.0 && thrown < 1.0 {
        let to = (0.5 * s.page.0 + 3.0 * d, s.me.1);
        herring(
            fx,
            along(polar(s.me, ahead, 1.5), to, thrown),
            MID + 0.5 + 4.0 * bump(thrown),
            ahead + 9.0 * thrown * d,
            1.25,
            0.4 * sin(24.0 * thrown),
        );
    }
    waves(fx, s, d, ahead);
    // one of them comes back past him, the fish in its mouth: that was all they wanted
    // (after the last blow, if there is time, and not into a K.O.)
    let ends = s.blows.iter().map(|b| (s.age - b.age) / s.beat).fold(0.0, f64::max);
    let u = s.on((ends + 0.3).max(1.9), 3.95);
    if u > 0.0 && u < 1.0 && ends < 2.6 && !s.blows.iter().any(|b| b.last) {
        let c = s.blows.first().map_or(s.to, |b| b.at);
        let y = c.1 + if c.1 > 0.62 * s.page.1 { -2.75 } else { 2.75 };
        let nose = (c.0 + d * lerp(9.0, -16.0, u), y);
        let way = ahead + PI + 0.06 * sin(12.0 * s.t);
        orca(fx, nose, way, 0.8, 12.0 * s.t, LOW + 0.35, 0.0);
        herring(
            fx,
            polar(nose, way, 0.12),
            LOW + 0.9,
            way + PI / 2.0,
            1.15,
            0.5 * sin(16.0 * s.t),
        );
    }
    // he is tossed from nose to nose, as they do with seals
    for b in s.blows.iter().filter(|b| b.landed() && !b.popped && !b.shielded) {
        let u = seg(b.age, 0.0, 0.8);
        fx.pose(
            b.ball,
            Pose {
                lift: 3.6 * bump(u),
                roll: 360.0 * d * eo(u),
                ..Pose::REST
            },
        );
    }
}

/// The row of orcas and the water they drive before them.
fn waves(fx: &mut Fx, s: &Strike, d: f64, ahead: f64) {
    const SPEED: f64 = 7.5;
    if s.b < -2.0 {
        return;
    }
    let middle = 0.5 * s.page.0;
    let a = 1.0 - s.on(2.6, 3.8);
    let line: Vec<P> = (-2..=20)
        .map(|i| 1.6 * f64::from(i))
        .map(|y| (s.front(y, SPEED), y))
        .collect();
    // the page is under water behind the front, from the middle on
    let wet: Vec<P> = line
        .iter()
        .map(|&(x, y)| (middle + ((x - middle) * d).max(0.0) * d, y))
        .collect();
    let far = wet.iter().map(|p| (p.0 - middle).abs()).fold(0.0, f64::max);
    if far > 0.05 && a > 0.0 {
        let mut area = wet.clone();
        area.extend((0..=90).rev().map(|i| {
            let y = -3.2 + 0.4 * f64::from(i);
            let behind = ((s.front(y, SPEED) - middle) * d - 7.5).max(0.0) + 0.5 * sin(1.3 * y + 3.0 * s.t);
            (middle + d * behind, y)
        }));
        fx.stain().poly(&area, SEA, 0.62 * a);
        fx.ridge(&wet, 1.8, 0.3 * a);
        // it breaks in scallops: dark water, blue, and white foam on its edge
        let edge = |out: f64, deep: f64| -> Vec<P> {
            let mut pts: Vec<P> = (0..=150)
                .map(|i| {
                    let y = -2.0 + 0.24 * f64::from(i);
                    let v = (y / 1.9 + 0.13 * sin(5.0 * s.t)).rem_euclid(1.0);
                    let x = ((s.front(y, SPEED) - middle) * d).max(0.0);
                    (middle + d * (x + out * (0.35 + 0.75 * bump(v).sqrt())), y)
                })
                .collect();
            pts.extend(wet.iter().rev().map(|&(x, y)| (x - deep * d, y)));
            pts
        };
        fx.paper()
            .poly(&edge(1.0, 1.2), INK, a)
            .poly(&edge(0.88, 1.1), WHITE, a)
            .poly(&edge(0.5, 1.0), mix(SEA, WHITE, 0.45), a)
            .poly(&edge(0.12, 0.9), SEA, a);
    }
    for (i, y) in rows(s).into_iter().enumerate() {
        let x = s.front(y, SPEED) - 0.95 * d;
        let from = (x - middle) * d;
        if from < 0.3 || !fx.seen((x, y), 8.0) {
            continue;
        }
        let k = pop(seg(from, 0.3, 3.4)) * a;
        let swim = 11.0 * s.t + 2.1 * i as f64;
        orca(fx, (x, y), ahead + 0.07 * sin(swim), 0.92 * k, swim, LOW + 0.35, 0.0);
    }
}

/// What stays of ORCA-STRA: tide lines where the water stood, and a floe that has melted round its mat.
fn tide(fx: &mut Fx, s: &Strike) {
    let d = s.dir();
    let a = s.on(2.6, 3.8);
    if a <= 0.0 {
        return;
    }
    let middle = 0.5 * s.page.0;
    for n in 0..3u32 {
        let x = middle + d * (1.2 + 4.4 * f64::from(n));
        let pts: Vec<P> = (-1..=24)
            .map(|i| {
                let y = 1.3 * f64::from(i);
                (x + 0.6 * sin(0.8 * y + 2.0 * f64::from(n)) + 0.25 * sin(2.1 * y), y)
            })
            .collect();
        fx.stain().stroke(&pts, 0.16, 0.16, SEA, 0.5 * a);
    }
    fx.stain().poly(&blob(s.me, 2.9, 0.4, s.seed), SEA, 0.22 * a);
}
