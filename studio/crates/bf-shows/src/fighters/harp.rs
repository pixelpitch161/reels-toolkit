//! HARP's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is a harp seal, as in its Boxing: a fat
//! pearl seal, seen from above, with the dark harp on its back that the real animal has, and its glass ball on its nose.
//! Every trick earns it a fish.
//!
//! - Ordinary, GLISSANDO (curve, makes cover): it slides over on its belly, the page freezing under it, and does a trick, by
//!   turns: it tosses its ball up, whips round and slaps the enemy with its tail, and the enemy goes round like a top with
//!   the print of it on its cheek; or it is a curling stone, two brooms sweep before it with nobody at them, and it knocks
//!   the enemy out of the rings and stops in their middle; or the ball comes down on its own head, a fat salmon pops out of
//!   its mouth, and that slaps the enemy, left, right, left. For cover there stays a ridge of ice, another stone, or three
//!   salmon that went into the page head first.
//! - LV2, HARP SEAL (fan, dealt out): on its back, nose and tail in the air, strings in between, it is a harp and a hammock.
//!   The enemy gets in by itself and is rocked to sleep; then round and round it goes, wound up in the strings, and the
//!   seal's tail slaps the others in passing. All at once it unwinds, and the enemy falls out.
//! - LV3, SEALED (shield): every ball of its side goes into an envelope, and the enemy into a bigger one: the flap is licked
//!   (beside him: above him are the bars), a drop of wax falls, and the seal that is pressed into it is the seal, on its belly. It posts the letter with its tail;
//!   the letter comes back, with snow on it and a corner bitten off.
//! - LOW, ORCA-STRA (wave): it sits on an ice floe and a black fin goes round it. It throws its fish to the other side,
//!   and a whole row of orcas swims after it. One comes back with an enemy turning on its nose, and throws it home.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, HitKind, INK, LOW, MID, Place, Pose, Show, Strike, Tool, WHITE, Wear, Worn, blob,
    hex, jolt, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(glissando).hit(Hit { dust: 0.4, ..Hit::FULL }),
    lv2: Act::new(harp_seal).marks(polished).hit(Hit { dust: 0.4, ..Hit::FULL }),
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
const SALMON: Col = hex(0xff9468);
const SALMON_LO: Col = hex(0xc4482c);
const SALMONS: (Col, Col, f64) = (SALMON, SALMON_LO, 1.3);
/// The rings of a curling rink's house, and a stone of it.
const RINK: [(f64, Col); 4] = [
    (3.35, hex(0x2c6be0)),
    (2.45, hex(0xf2fbff)),
    (1.6, hex(0xe8283c)),
    (0.7, hex(0xf2fbff)),
];
const GRANITE: Col = hex(0xc3ccd6);
const WAX: Col = hex(0xc4223a);
const WAX_LO: Col = hex(0x7c1026);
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
    fish(fx, at, h, way, k, bent, (HERRING, HERRING_LO, 1.0));
}

/// Any fish: `(its skin, its stripe, how fat it is)`.
fn fish(fx: &mut Fx, at: P, h: f64, way: f64, k: f64, bent: f64, (skin, stripe, fat): (Col, Col, f64)) {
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
    .map(|&(x, v)| {
        let wide = if x > -0.5 { fat } else { 1.0 };
        (k * x, k * (wide * v + y(x)))
    })
    .collect();
    t.slab(&body, skin).metal();
    t.taper(
        &[
            (0.55 * k, 0.13 * k),
            (0.1 * k, (0.16 + y(0.1)) * k),
            (-0.5 * k, (0.05 + y(-0.5)) * k),
        ],
        0.075 * k,
        0.03 * k,
        stripe,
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

// ---- GLISSANDO: over on its belly, and round with the tail; or with the head; or it is the fish that does it

/// What becomes of the trick, by turns.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Trick {
    /// Its ball goes up, round it whips, its tail slaps you, and the ball comes down on its nose; you go round like a top, the
    /// print of its tail on your cheek.
    Tail,
    /// It is a curling stone: its ball on its back it comes turning over the ice, two brooms sweep before it like mad, it
    /// knocks you out of the rings and stops in the very middle of them.
    Head,
    /// Its ball comes down too early, on its own head: out of its mouth pops a salmon, and that slaps you, left, right, left.
    Bonk,
}

/// When its own ball comes down on its head, and when it has got over that, beats from the one.
const BONK: f64 = -1.0;
const AWAKE: f64 = 1.75;
/// The beats on which the salmon slaps, and how big that is.
const SLAPS: [f64; 3] = [0.0, 0.5, 1.0];
const FAT: f64 = 2.75;

fn glissando(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let half = 0.5 * LONG;
    let trick = if opening(s) {
        Trick::Tail
    } else {
        [Trick::Tail, Trick::Head, Trick::Bonk][s.nth % 3]
    };
    // how far before the enemy its middle stops: its tail slaps, its head butts, or a fish flies the rest
    let short = match trick {
        Trick::Tail => 0.75,
        Trick::Head => 0.02,
        Trick::Bonk => 2.9,
    };
    let tossed = if trick == Trick::Tail { -1.15 } else { -2.1 };
    let stops = polar(touch, way + PI, half + short);
    let far = (1.0 - (half + short) / shot.len.max(4.0)).max(0.2);
    let slide = eio(s.on(-3.0, if trick == Trick::Bonk { -1.3 } else { -0.62 }));
    let home = eio(s.on(2.1, 3.7));
    // the house of the rink round the enemy: ring after ring, on the beats
    let c = s.blows.first().map_or(polar(touch, way, 1.0), |b| b.at);
    if trick == Trick::Head {
        let melts = 1.0 - s.on(3.2, 4.0);
        for (i, &(r, col)) in RINK.iter().enumerate() {
            let r = r * pop(s.on(-3.6 + 0.5 * i as f64, -3.35 + 0.5 * i as f64));
            if r > 0.1 {
                fx.paper().disc(c, r + 0.1, INK, melts).disc(c, r, col, melts);
            }
        }
    }
    // the ice: it freezes before its nose, and melts when it is home
    let reach = if s.b < 0.0 { slide } else { 1.0 };
    let strip: Vec<P> = (0..=22).map(|i| shot.at(far * reach * f64::from(i) / 22.0).0).collect();
    if reach > 0.03 {
        ice(fx, &strip, 1.0 - s.on(3.3, 4.2), s.seed);
    }
    for w in &s.walls {
        let gone = 1.0 - s.on(3.5, 4.2);
        let u = pop(seg(w.age, 0.0, 0.16)) * gone;
        match trick {
            Trick::Tail => shards(fx, w.at, way, u, s.seed),
            Trick::Head => {
                // (another stone, that comes gliding after it)
                let on = eo(seg(w.age, 0.0, 0.9));
                stone(
                    fx,
                    along(polar(w.at, way + PI, 3.6), w.at, on),
                    way + 2.4 * on,
                    gone * seg(w.age, 0.0, 0.1),
                );
            }
            Trick::Bonk => tails(fx, w.at, way, u, s),
        }
    }
    // it comes to rest where its ball, behind it, lies over nobody else's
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
    let (turns, whirl) = match trick {
        Trick::Tail => (PI, ei(s.on(-1.0, 0.0))),
        Trick::Head => {
            let u = s.on(-3.0, -0.02);
            (TAU, lerp(u, eo(u), 0.25))
        }
        Trick::Bonk => (0.0, 0.0),
    };
    let ends = s.on(3.3, 3.75);
    let (mid, looks) = if s.b < 0.0 || s.age <= 0.0 {
        let u = far * slide;
        let (p, w) = shot.at(u);
        let w = if u < 0.02 { s.way } else { w };
        let p = if slide < 1.0 { p } else { stops };
        let p = along(polar(p, w + PI, half + 0.95), stops, ei(s.on(-1.4, -0.4)));
        (p, turn(w, way, s.on(-1.6, -0.6)) + turns * whirl)
    } else {
        // home again along the ice, its ball before it (or behind it, on its tail)
        let u = far * (1.0 - home);
        let (p, w) = shot.at(u);
        let domed = s.blows.first().is_some_and(|b| b.shielded);
        let back = if trick == Trick::Head && !domed {
            // (right into the middle, and not a finger further)
            along(stops, c, eo(s.on(0.0, 1.0)))
        } else {
            polar(stops, way + PI, 0.5 * eo(s.on(0.0, 0.6)))
        };
        let there = polar(s.me, s.way + PI, half + 0.95);
        let p = along(back, along(p, there, ei(home)), eo(s.on(2.1, 2.5)));
        let aside = if trick == Trick::Head { 0.0 } else { aside } * eio(s.on(0.15, 0.9)) * (1.0 - s.on(2.1, 2.5));
        let more = match trick {
            Trick::Tail => PI * ends,
            Trick::Head => 0.0,
            // it fetches the fish first, and turns to its ball
            Trick::Bonk => PI * eio(s.on(2.1, 2.5)) + PI * ends,
        };
        (p, turn(way, w, s.on(2.1, 2.5)) + turns + aside + more)
    };
    let out = pop(s.on(-4.0, -3.6)) * (1.0 - s.on(3.75, 4.1));
    let gulp = match trick {
        Trick::Bonk => s.on(AWAKE + 0.2, 2.9),
        _ => s.on(1.95, 2.9),
    };
    // (hit on the head it goes flat, and lies there)
    let knocked =
        s.on(BONK, BONK + 0.12) * (1.0 - s.on(AWAKE - 0.2, AWAKE)) * f64::from(u8::from(trick == Trick::Bonk));
    let mid = if trick == Trick::Bonk {
        polar(mid, way, 1.9 * bump(s.on(AWAKE - 0.1, AWAKE + 0.5)))
    } else {
        mid
    };
    let z = Seal {
        nose: polar(mid, looks, half * out),
        way: looks,
        tail: 0.9 * bump(s.on(-0.7, 0.5)) * f64::from(u8::from(trick == Trick::Tail))
            + 0.22 * sin(TAU * 1.5 * slide) * (1.0 - s.on(-1.2, -1.0))
            + 0.5 * ring(s.since(BONK), 3.0, 0.7) * knocked,
        flap: if trick == Trick::Head {
            // it holds quite still, as a stone does; then it claps
            0.25 + 0.9 * bump((2.0 * s.b).rem_euclid(1.0)) * s.on(0.95, 1.0) * (1.0 - s.on(2.0, 2.05))
        } else {
            0.3 + 0.7 * bump(s.on(-1.2, 0.3)).max(knocked) + 0.5 * bump(s.on(1.0, 1.5))
        },
        size: out,
        fat: 1.0 + 0.2 * knocked,
        open: if trick == Trick::Bonk {
            0.8 * bump(s.on(BONK - 0.05, BONK + 0.5)) + 0.9 * bump(s.on(AWAKE - 0.1, AWAKE + 0.4))
        } else {
            0.0
        },
        lump: if gulp > 0.0 && gulp < 1.0 {
            0.1 + 0.8 * gulp
        } else {
            -1.0
        },
        ..SEAL
    };
    // its ball: on its nose, and in the air from the toss to the catch
    let toss = if trick == Trick::Head { 0.0 } else { s.on(tossed, 1.0) };
    let on_nose = polar(z.nose, z.way, 0.95);
    let tossed_at = match trick {
        Trick::Tail => polar(shot.at(far).0, way + PI, 0.9),
        _ => polar(s.me, s.way, 0.4),
    };
    let caught_at = catches(aside);
    let crown = polar(z.nose, z.way + PI, 0.75);
    let (ball, lift) = if trick == Trick::Head {
        // up on its back, as a stone's handle; and off it again at home
        let (on, down) = (s.on(-3.55, -3.0), s.on(3.1, 3.6));
        let k = eio(on) * (1.0 - eio(down));
        (along(on_nose, polar(mid, looks, 0.1), k), 1.6 * (bump(on) + bump(down)))
    } else if toss <= 0.0 {
        (on_nose, 0.0)
    } else if toss >= 1.0 {
        match trick {
            Trick::Tail | Trick::Head => (on_nose, 0.0),
            Trick::Bonk => (along(caught_at, on_nose, eio(s.on(2.3, 2.6))), 0.0),
        }
    } else if trick == Trick::Bonk {
        // up; down on its own head; and off that, behind it
        let (u, v) = (s.on(tossed, BONK), s.on(BONK, 1.0));
        if v <= 0.0 {
            (along(tossed_at, polar(stops, way, half - 0.75), u), 5.0 * bump(u))
        } else {
            (along(crown, caught_at, v), 0.9 + 3.6 * bump(v) - 0.9 * v)
        }
    } else {
        (along(tossed_at, caught_at, toss), 6.0 * bump(toss))
    };
    let ball = if out < 1.0 || s.b > 3.7 { s.me } else { ball };
    // (in a match's first turn its ball is still in the air: it goes without)
    if !opening(s) {
        fx.pose(
            s.who,
            Pose {
                off: (ball.0 - s.me.0, ball.1 - s.me.1),
                lift,
                roll: match trick {
                    Trick::Tail => 360.0 * eio(toss),
                    Trick::Head => 360.0 * whirl,
                    Trick::Bonk => 720.0 * eio(toss),
                },
                squash: -0.25 * bump(s.on(BONK - 0.02, BONK + 0.12)) * f64::from(u8::from(trick == Trick::Bonk)),
                way: looks,
                ..Pose::REST
            },
        );
    }
    if slide > 0.05 && slide < 0.98 && trick != Trick::Head {
        fx.streaks(up(polar(mid, looks + PI, half), LOW), looks, 2.6, 1.3, WHITE, 0.9);
    }
    if trick == Trick::Head {
        curling(fx, s, c, way, mid, half);
    }
    seal(fx, &z, LOW + 0.4, slide * (1.0 - s.on(1.0, 2.0)));
    if trick == Trick::Tail && s.b > -0.35 && s.now < 0.28 {
        // the slap: the crescent its tail leaves
        let a = s.on(-0.35, -0.02) * (1.0 - seg(s.now, 0.05, 0.28));
        fx.blade(up(stops, MID), half + 0.6, way - 2.1, way + 0.1, 0.55, WHITE, a);
    }
    if trick == Trick::Bonk {
        bonked(fx, s, stops, half, touch, way, &z);
        return;
    }
    if trick == Trick::Tail {
        slapped(fx, s);
    }
    paid(fx, polar(z.nose, z.way + PI, 0.45), z.way, s.on(1.15, 2.0));
}

/// What the slap does to him: round he goes like a top, slower and slower, and the print of its tail stands on his cheek, red
/// hot, for as long as that takes.
fn slapped(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first().filter(|b| b.landed() && !b.popped && !b.shielded) else {
        return;
    };
    let d = s.dir();
    let left = 1.0 - s.on(0.0, 2.7);
    let spin = d * TAU * 3.0 * left * left;
    let reels = polar((0.0, 0.0), 0.5 * spin, 0.3 * left * s.on(0.0, 0.3));
    fx.pose(
        b.ball,
        Pose {
            off: reels,
            roll: spin * 180.0 / PI,
            ..Pose::REST
        },
    );
    let stays = pop(s.on(0.08, 0.3)) * (1.0 - ei(s.on(3.1, 3.45)));
    if stays < 0.05 {
        return;
    }
    let throbs = 1.0 + 0.09 * bump((2.0 * s.b).rem_euclid(1.0));
    let at = (b.at.0 + reels.0, b.at.1 + reels.1);
    let mut t = Tool::new(Place::facing(up(at, MID + 0.6), spin - 0.3 * d).scaled(stays * throbs, stays * throbs));
    let red = mix(hex(0xff4a52), WHITE, 0.7 * fade(s.since(0.1), 0.35));
    // its two flukes, spread, with the gaps between their toes, and the root of the tail
    let gap = mix(b.glass, WHITE, 0.25);
    for side in [-1.0, 1.0] {
        let (from, a) = ((0.1 * side, -0.3), PI / 2.0 - 0.72 * side);
        t.slab(&leaf(from, a, 1.3, 0.56), red).flat();
        for v in [-0.13, 0.11] {
            t.taper(&[off(from, a, 0.55, v), off(from, a, 1.32, 1.5 * v)], 0.05, 0.075, gap)
                .flat();
        }
    }
    t.slab(&leaf((0.0, -0.42), -PI / 2.0, 0.62, 0.5), red).flat();
    fx.tool(t);
}

/// A curling stone at `at`, its handle toward `way`.
fn stone(fx: &mut Fx, at: P, way: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(up(at, LOW), way).scaled(k, k));
    t.dot((0.0, 0.0), 0.98, GRANITE)
        .dot((0.0, 0.0), 0.7, hex(0xeef3f8))
        .flat()
        .rod((-0.42, 0.0), (0.5, 0.0), 0.2, hex(0xe8283c))
        .dot((-0.42, 0.0), 0.28, hex(0xe8283c));
    fx.tool(t);
}

/// Three salmon that went head first into the page: their tails stand out of it and wag.
fn tails(fx: &mut Fx, at: P, way: f64, up_: f64, s: &Strike) {
    if up_ < 0.05 {
        return;
    }
    for i in 0..3u32 {
        let x = f64::from(i) - 1.0;
        let p = off(at, way, 0.2 * x * x, 0.85 * x);
        let wag = 0.3 * sin(TAU * s.b + 2.0 * f64::from(i)) + 0.12 * x;
        fx.paper().oval(p, 0.5 * up_, 0.24 * up_, 0.0, hex(0x2a1814), 0.9);
        let mut t = Tool::new(Place::facing(up(p, LOW + 0.05 * f64::from(i)), wag).scaled(up_, up_));
        t.slab(
            &[
                (-0.36, -0.1),
                (-0.16, 0.75),
                (-0.62, 1.5),
                (0.0, 1.22),
                (0.62, 1.5),
                (0.16, 0.75),
                (0.36, -0.1),
            ],
            SALMON,
        );
        t.taper(&[(0.0, 0.0), (0.0, 0.8)], 0.09, 0.04, SALMON_LO).flat();
        fx.tool(t);
    }
}

/// A broom, its brush at `at`, its handle leaning away toward `lean`.
fn broom(fx: &mut Fx, at: P, h: f64, lean: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(up(at, h), lean).scaled(k, k));
    t.rod((0.1, 0.0), (3.1, 0.0), 0.12, hex(0xffd23e))
        .rod((2.4, 0.0), (3.1, 0.0), 0.17, hex(0x2c6be0))
        .bar(-0.5, -0.78, -0.05, 0.78, hex(0xfffaf0))
        .bar(-0.14, -0.84, 0.2, 0.84, hex(0xe8283c));
    fx.tool(t);
}

/// What goes on round the stone that is a seal, whose middle is `mid`: two brooms sweep the ice before it with nobody at them;
/// the enemy glides out of the house round `c`, turning; the brooms jump for joy; and when nobody looks it glides back.
fn curling(fx: &mut Fx, s: &Strike, c: P, way: f64, mid: P, half: f64) {
    let there = pop(s.on(-3.1, -2.8)) * (1.0 - ei(s.on(2.3, 2.8)));
    let jumps = eio(s.on(-0.62, -0.25));
    let ahead = angle(mid, c);
    let ahead = if s.b < -0.1 && dist(mid, c) > 0.5 { ahead } else { way };
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let sweeps = 0.55 * sin(TAU * 3.0 * s.t / s.beat + 2.6 * i as f64) * (1.0 - jumps);
        // (up to his rim, not over it)
        let far = (half + 1.35 + 0.35 * i as f64).min(dist(mid, c) - 1.9);
        let front = off(mid, ahead, far, side * 0.45 + sweeps);
        let beside = off(c, way, -1.9, side * 3.1);
        let joy = bump((s.b).rem_euclid(0.5) * 2.0) * s.on(0.95, 1.0) * (1.0 - s.on(2.3, 2.35));
        let at = along(front, beside, jumps);
        let at = (at.0, at.1 - 0.7 * joy);
        let lean = lerp(0.0, 1.0, jumps);
        let swept = ahead + side * 0.85;
        let stands = -PI / 2.0 + side * 0.22 * way_up(way) + 0.25 * joy * side;
        broom(
            fx,
            at,
            MID + 0.3 + 1.2 * bump(jumps) + 1.2 * joy,
            turn(swept, stands, lean),
            there,
        );
        if s.b > -2.8 && jumps < 0.1 {
            // (what it sweeps up)
            fx.splash(
                up(at, 0.6),
                Some(ahead),
                (3.0 * s.t / s.beat + 0.5 * i as f64).fract() * 0.3,
                0.3,
                4,
                4.0,
                WHITE,
                s.seed + i as u64,
            );
        }
    }
    let Some(b) = s.blows.first().filter(|b| b.landed() && !b.popped && !b.shielded) else {
        return;
    };
    // out of the rings, to the side on which there is most room
    let room = |a: f64| {
        let p = polar(c, a, 3.5);
        let edge = (p.0.min(s.page.0 - p.0)).min(p.1.min(s.page.1 - p.1)) + 1.4;
        (s.foes.iter().chain(&s.mates))
            .filter(|f| f.ball != b.ball && f.ball != s.who)
            .map(|f| dist(f.at, p))
            .fold(edge.min(3.4), f64::min)
    };
    let to = [0.95, -0.95, 1.3, -1.3, 1.7, -1.7, 2.1, -2.1]
        .into_iter()
        .map(|d| way + d)
        .fold((way + 0.95, 0.0), |best, a| {
            if room(a) > best.1 + 0.15 { (a, room(a)) } else { best }
        })
        .0;
    let glides = eo(s.on(0.0, 1.3)) * (1.0 - eio(s.on(2.45, 3.4)));
    let turns = eo(s.on(0.0, 1.5)) + eio(s.on(2.45, 3.4));
    fx.pose(
        b.ball,
        Pose {
            off: polar((0.0, 0.0), to, 3.5 * glides),
            roll: 360.0 * turns,
            ..Pose::REST
        },
    );
}

/// The rest of its bad day: a star where the ball hit it, stars round its head, and the salmon that popped out of it, which
/// slaps the enemy on one cheek, on the other, on the first again, lies there, flaps, and is swallowed a second time.
fn bonked(fx: &mut Fx, s: &Strike, stops: P, half: f64, touch: P, way: f64, z: &Seal) {
    let head = polar(z.nose, z.way + PI, 0.6);
    fx.star(up(head, MID - 0.1), 1.7, hex(0xffe27a), s.since(BONK), s.seed);
    let dizzy = s.on(BONK + 0.25, BONK + 0.5) * (1.0 - s.on(AWAKE - 0.3, AWAKE - 0.1));
    if dizzy > 0.05 {
        for i in 0..3 {
            let a = 7.0 * s.t + TAU * f64::from(i) / 3.0;
            let p = (head.0 + 1.25 * cos(a), head.1 + 0.72 * sin(a));
            let mut t = Tool::new(Place::facing(up(p, MID + 0.9), a));
            let pts: Vec<P> = (0..10)
                .map(|j| {
                    polar(
                        (0.0, 0.0),
                        TAU * f64::from(j) / 10.0,
                        if j % 2 == 0 { 0.42 } else { 0.18 } * dizzy,
                    )
                })
                .collect();
            t.slab(&pts, hex(0xffe27a));
            fx.tool(t);
        }
    }
    let mouth = polar(stops, way, half + 0.2);
    let u = s.on(BONK + 0.02, 0.0);
    if u <= 0.0 {
        return;
    }
    let flat = way + PI / 2.0;
    let on = polar(touch, way, -0.5);
    if s.age <= 0.0 && s.b < 0.02 {
        // end over end, and broadside on him on the one
        let at = along(mouth, on, u);
        fx.streaks(up(polar(at, way, -0.6), MID), way, 1.8, 0.7, WHITE, 0.8 * u);
        fish(
            fx,
            at,
            MID + 0.5 + 1.6 * bump(u),
            flat - 3.0 * PI * (1.0 - u),
            lerp(1.3, FAT, u),
            0.45 * u,
            SALMONS,
        );
        return;
    }
    // on the other cheek, and on the first again
    let there = s.blows.first().filter(|b| !b.popped && !b.shielded);
    if s.b < SLAPS[2] + 0.14 && there.is_some() {
        let b = there.map_or(on, |b| b.at);
        let (u, from) = if s.b < SLAPS[1] {
            (s.on(SLAPS[0] + 0.1, SLAPS[1]), 0.0)
        } else {
            (s.on(SLAPS[1] + 0.08, SLAPS[2]), PI)
        };
        // (it swings over his head, its tail to the outside)
        let a = way + PI + from + PI * ei(u) * way_up(way);
        let arch = bump(ei(u));
        let at = off(polar(b, a, 1.55), way, 0.0, 1.0 * arch * -way_up(way));
        let struck = SLAPS
            .iter()
            .map(|&t| if s.b >= t { fade(s.since(t), 0.16) } else { 0.0 })
            .fold(0.0, f64::max);
        fish(
            fx,
            at,
            MID + 0.5 + 2.4 * arch,
            a + PI / 2.0,
            FAT,
            0.45 * struck - 0.5 * arch,
            SALMONS,
        );
        for (i, &t) in SLAPS.iter().enumerate().skip(1) {
            let cheek = polar(b, way + PI + PI * i as f64, 1.0);
            fx.star(up(cheek, MID + 0.2), 1.5, WHITE, s.since(t), s.seed + 60 + i as u64);
            fx.splash(
                up(cheek, MID + 0.4),
                None,
                s.since(t),
                0.5,
                7,
                6.0,
                ICE,
                s.seed + 70 + i as u64,
            );
        }
        return;
    }
    let side = if touch.1 > 0.6 * s.page.1 { -1.0 } else { 1.0 };
    let slips = if there.is_some() {
        eo(s.on(SLAPS[2] + 0.14, SLAPS[2] + 0.5))
    } else {
        eo(seg(s.age, 0.1, 0.5))
    };
    let lies = off(on, way, -0.95, 1.7 * side * way_up(way));
    let eaten = s.on(AWAKE + 0.05, AWAKE + 0.3);
    if eaten < 1.0 {
        let flops = 0.6 * sin(TAU * 2.0 * s.b) * (1.0 - s.on(1.6, 1.8)) * slips;
        let at = along(along(on, lies, slips), z.nose, ei(eaten));
        fish(
            fx,
            at,
            if slips < 0.6 { MID + 0.5 } else { LOW + 0.5 },
            flat + 1.1 * slips * side,
            FAT * (1.0 - 0.7 * eaten),
            0.5 * (1.0 - slips) + flops,
            SALMONS,
        );
    }
}

/// 1 where the right of the way `way` is down the screen, -1 where it is up.
fn way_up(way: f64) -> f64 {
    if cos(way) >= 0.0 { 1.0 } else { -1.0 }
}

// ---- HARP SEAL: on its back, nose and tail in the air, strings in between: a harp. And a hammock

/// When he has got in, and when it lets him out again: beats from the one.
const GETS_IN: f64 = -2.6;
const DROPS: f64 = 3.0;
/// Its strings, as a harp has them: red for one, black for one, the rest gold; and how deep each hangs under him, the
/// first two behind him.
const STRINGS: [(Col, f64); 5] = [
    (hex(0xe0383f), 0.05),
    (hex(0x3a3148), -0.3),
    (STRING, -0.28),
    (STRING, -0.66),
    (STRING, -1.04),
];

/// The seal on its back, from the side, bent like a boat round whoever lies in its strings.
#[derive(Clone, Copy)]
struct Cradle {
    /// Where he lies, how far all of it is turned round him, how big it is, and which way its tail points (1: right).
    at: P,
    turn: f64,
    size: f64,
    d: f64,
    /// How far its two ends are drawn together, 0 to 1, and how far its tail is stretched out beyond where it is, balls.
    shut: f64,
    reach: f64,
    /// How far its eyes are open, 0 to 1 (0: closed, and content), and its mouth.
    eyes: f64,
    open: f64,
}

/// The outline of a body along `pts`, each with its half width.
fn tube(pts: &[(P, f64)]) -> Vec<P> {
    let n = pts.len();
    let way = |i: usize| angle(pts[i.saturating_sub(1)].0, pts[(i + 1).min(n - 1)].0);
    let side = |i: usize, k: f64| polar(pts[i].0, way(i) + k * PI / 2.0, pts[i].1);
    (0..n)
        .map(|i| side(i, 1.0))
        .chain((0..n).rev().map(|i| side(i, -1.0)))
        .collect()
}

impl Cradle {
    fn place(&self, h: f64) -> Place {
        Place::facing(up(self.at, h), self.turn).scaled(self.size * self.d, self.size)
    }

    /// The point `v` of the way from its neck to its tail, on its own page.
    fn spine(&self, v: f64) -> P {
        let a = lerp(PI - 0.05 - 0.3 * self.shut, TAU + 0.14 + 0.3 * self.shut, v);
        let p = polar((0.0, 0.5), a, 2.38);
        (p.0, 0.5 + (p.1 - 0.5) * 0.98)
    }

    /// Where the page's angle of its tail is, from its middle, when it is not turned.
    fn tail_way(d: f64) -> f64 {
        angle((0.0, 0.0), (2.4 * d, -1.0))
    }

    fn draw(&self, fx: &mut Fx) {
        if self.size < 0.05 {
            return;
        }
        const WIDE: [f64; 13] = [
            0.5, 0.52, 0.62, 0.75, 0.84, 0.88, 0.86, 0.78, 0.66, 0.52, 0.38, 0.27, 0.2,
        ];
        let mut t = Tool::new(self.place(LOW + 0.3));
        let mut body: Vec<(P, f64)> = (0..13).map(|i| (self.spine(i as f64 / 12.0), WIDE[i])).collect();
        let (root, out) = (self.spine(1.0), angle((0.0, 0.0), self.spine(1.0)));
        if self.reach > 0.05 {
            for i in 1..=4 {
                body.push((polar(root, out, 0.25 * f64::from(i) * self.reach), 0.2));
            }
        }
        let end = polar(root, out, self.reach);
        // the tail's two flukes, the body, its dark patch, a flipper that lies on its belly
        let up_ = lerp(PI / 2.0, out, seg(self.reach, 0.0, 0.8));
        for side in [-1.0, 1.0] {
            t.slab(&leaf(end, up_ + 0.52 * side, 1.25, 0.8), FLIPPER);
        }
        t.slab(&tube(&body), COAT);
        let patch: Vec<(P, f64)> = (0..=8)
            .map(|i| {
                let v = 0.42 + 0.035 * f64::from(i);
                let p = self.spine(v);
                (
                    polar(p, angle(p, (0.0, 0.5)), -0.34),
                    0.02 + 0.24 * bump(f64::from(i) / 8.0),
                )
            })
            .collect();
        t.slab(&tube(&patch), MARK).flat();
        t.slab(&leaf(self.spine(0.25), -0.5, 1.3, 0.75), FLIPPER);
        // its head, and its face, which looks at us
        let neck = self.spine(0.0);
        let c = (neck.0 + 0.02, neck.1 + 0.62);
        t.oval(c, 0.92, 0.84, COAT);
        for side in [-1.0, 1.0] {
            let eye = (c.0 + 0.4 * side, c.1 + 0.2);
            if self.eyes > 0.3 {
                t.oval(eye, 0.2, 0.24 * self.eyes, MARK).flat();
                t.dot((eye.0 - 0.06, eye.1 + 0.09), 0.075, WHITE).flat();
            } else {
                t.taper(
                    &[
                        (eye.0 - 0.2, eye.1 + 0.03),
                        (eye.0, eye.1 - 0.1),
                        (eye.0 + 0.2, eye.1 + 0.03),
                    ],
                    0.055,
                    0.055,
                    MARK,
                )
                .flat();
            }
        }
        if self.open > 0.1 {
            t.oval((c.0, c.1 - 0.5), 0.3, 0.32 * self.open, hex(0xc23145)).flat();
        }
        for side in [-1.0, 1.0] {
            t.oval((c.0 + 0.2 * side, c.1 - 0.24), 0.27, 0.22, WHITE).flat();
            for i in 0..2 {
                let y = c.1 - 0.2 - 0.14 * f64::from(i);
                t.taper(
                    &[
                        (c.0 + 0.36 * side, y),
                        (c.0 + 1.0 * side, y + 0.1 - 0.16 * f64::from(i)),
                    ],
                    0.03,
                    0.02,
                    MARK,
                )
                .flat();
            }
        }
        t.oval((c.0, c.1 - 0.08), 0.17, 0.12, MARK).flat();
        fx.tool(t);
    }

    /// Its strings: `sag` 0 tight, as a harp's; 1 with somebody in them. `hum` is how they swing.
    fn strings(&self, fx: &mut Fx, k: f64, sag: f64, hum: impl Fn(usize) -> f64) {
        if self.size * k < 0.05 {
            return;
        }
        let mut under = Tool::new(self.place(LOW + 0.45));
        let mut over = Tool::new(self.place(MID + 0.3));
        for (i, (col, deep)) in STRINGS.into_iter().enumerate() {
            let y = 0.95 - 0.34 * i as f64;
            let ends = 1.0 - 0.17 * self.shut;
            let p = ((-1.86 + 0.04 * i as f64) * ends, y);
            let q = ((2.1 - 0.05 * i as f64) * ends, y + 0.12);
            let mid = lerp(y + 0.06, deep, sag) + hum(i);
            let q = along(p, q, k);
            let pts = curve(p, (0.12 * k, 2.0 * mid - 0.5 * (p.1 + q.1)), q, 12);
            let t = if i < 2 { &mut under } else { &mut over };
            t.taper(&pts, 0.075, 0.075, col).flat();
        }
        fx.tool(under);
        fx.tool(over);
    }

    /// Its strings wound up, `turns` times, with him in the middle of them or nobody.
    fn wound(&self, fx: &mut Fx, turns: f64, held: bool) {
        let mut t = Tool::new(self.place(MID + 0.3));
        let ends = 1.0 - 0.17 * self.shut;
        let rim = if held { 0.98 } else { 0.05 };
        for (from, to) in [((-1.86 * ends, 0.6), (-rim, 0.0)), ((2.1 * ends, 0.75), (rim, 0.0))] {
            for (k, col) in [STRINGS[1].0, STRINGS[0].0, STRING].into_iter().enumerate() {
                let pts: Vec<P> = (0..=14)
                    .map(|j| {
                        let u = f64::from(j) / 14.0;
                        let p = along(from, to, u);
                        let wave = sin(TAU * ((0.9 + 0.7 * turns) * u + k as f64 / 3.0));
                        (p.0, p.1 + 0.2 * wave * lerp(1.0, 0.55, u))
                    })
                    .collect();
                t.taper(&pts, 0.075, 0.075, col).flat();
            }
        }
        if held {
            let n = (3.0 + 2.0 * turns).round() as u32;
            for j in 0..n {
                let y = lerp(-0.86, 0.86, (f64::from(j) + 0.5) / f64::from(n));
                let pts = curve((-0.98, 0.0), (0.0, 2.0 * y), (0.98, 0.0), 10);
                let col = STRINGS[[2, 0, 3, 1][(j % 4) as usize]].0;
                t.taper(&pts, 0.07, 0.07, col).flat();
            }
        }
        fx.tool(t);
    }
}

/// How far the seal has gone round him, by when: it sets off on the one, its tail comes by each of the others on that
/// one's own hit, and it is back where it was after the last. And which way round.
fn rounds(s: &Strike, c: P, him: Option<usize>) -> Vec<(f64, f64)> {
    let own = || s.blows.iter().filter(|b| b.kind == HitKind::Own && !b.above);
    let last = own().map(|b| 0.5 * b.slot as f64).fold(0.0, f64::max);
    let runs = |dir: f64| {
        let mut all = vec![(0.0, 0.0)];
        for b in own().filter(|b| Some(b.ball) != him) {
            let &(t0, a0) = all.last().unwrap_or(&(0.0, 0.0));
            let t = 0.5 * b.slot as f64;
            let to = dir * (angle(c, b.at) - Cradle::tail_way(s.dir()));
            // the next time round that it points there, not before it can be there
            let least = a0 + 2.2 * (t - t0);
            let to = to + TAU * ((least - to) / TAU).ceil();
            all.push((t, to));
        }
        let &(t0, a0) = all.last().unwrap_or(&(0.0, 0.0));
        let ends = (last + 0.4).max(t0 + 0.4);
        let full = TAU * ((a0 + 3.4 * (ends - t0)) / TAU).round().max((a0 / TAU).ceil()).max(1.0);
        all.push((ends, full));
        all
    };
    // the way round on which it need not hurry
    let haste = |all: &[(f64, f64)]| {
        all.windows(2)
            .map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0).max(0.1))
            .fold(0.0, f64::max)
    };
    let (a, b) = (runs(1.0), runs(-1.0));
    if haste(&a) <= haste(&b) {
        a
    } else {
        b.into_iter().map(|(t, w)| (t, -w)).collect()
    }
}

fn harp_seal(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    if not_there_yet(s) {
        return;
    }
    let (touch, way) = shot.at(1.0);
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    fx.no_ring();
    let him = s.blows.first().filter(|b| !b.shielded || b.i > 0 || s.blows.len() > 1);
    let ball = him.map(|b| b.ball);
    let d = s.dir();
    // since when he is no more, seconds
    let pops = (s.blows.iter()).find(|b| Some(b.ball) == ball && b.popped);
    let gone = pops.map(|b| b.age).filter(|&a| a >= 0.0);
    let trip = rounds(s, c, ball);
    let done = trip.last().map_or(0.4, |p| p.0);
    // over the ice on its belly, and over on its back
    let slide = eio(s.on(-4.0, -3.35));
    let from = polar(s.me, s.way + PI, 0.95);
    let to = (c.0 - 1.6 * d, c.1 + 0.4);
    if s.b < -3.2 {
        let runs = angle(s.me, to);
        let nose = along(polar(from, runs, 0.0), to, slide);
        let strip: Vec<P> = (0..=16).map(|i| along(from, nose, f64::from(i) / 16.0)).collect();
        ice(fx, &strip, 1.0 - s.on(-3.35, -3.2), s.seed);
        let rolls = s.on(-3.42, -3.2);
        let z = Seal {
            nose,
            way: turn(s.way, runs, s.on(-4.0, -3.8)),
            size: pop(s.on(-4.0, -3.8)) * 1.1 * (1.0 - 0.7 * ei(rolls)),
            flap: 0.3 + 0.7 * bump(s.on(-4.0, -3.4)),
            tail: 0.4 * sin(TAU * 2.5 * slide),
            ..SEAL
        };
        if rolls < 1.0 {
            seal(fx, &z, LOW + 0.4, 0.0);
        }
    }
    // rocked, one swing a beat; round and round; and still again
    let lulls = eio(s.on(GETS_IN, GETS_IN + 0.4)) * (1.0 - s.on(-0.6, -0.25));
    let rocks = 0.24 * lulls * sin(PI * (s.b + 3.0)) + 0.05 * ring(s.since(done), 2.4, 0.7);
    let mut round = 0.0;
    for w in trip.windows(2) {
        let u = s.on(w[0].0, w[1].0);
        let u = if w[1].0 >= done { eo(u) * 0.6 + 0.4 * u } else { u };
        round += (w[1].1 - w[0].1) * u;
    }
    let turns = round.abs() / TAU;
    // its tail comes by each of the others
    let reach = (s.blows.iter())
        .filter(|b| b.kind == HitKind::Own && !b.above && Some(b.ball) != ball)
        .map(|b| {
            let t = 0.5 * b.slot as f64;
            let far = (dist(c, b.at) - 1.0 - 2.6 - 1.1).max(0.0);
            far * eio(s.on(t - 0.3, t)) * (1.0 - eio(s.on(t, t + 0.3)))
        })
        .fold(0.0, f64::max);
    // it unwinds all at once, and he falls out; then off it goes, very pleased
    let loose = s.on(DROPS - 0.45, DROPS);
    let empties = gone.is_some() || ball.is_none();
    let leaves = eio(s.on(DROPS + 0.08, DROPS + 0.42));
    let aside = if empties { 0.0 } else { leaves };
    let at = (c.0 - 4.5 * d * aside, c.1 + 0.9 * aside);
    let plucked = |i: usize| -> f64 {
        let swings = |t: f64, k: f64| k * ring(s.since(t) - 0.02 * i as f64, 7.0, 0.5);
        0.35 * swings(-3.0, 1.0) + 0.16 * swings(GETS_IN + 0.3, 1.0) + 0.3 * swings(DROPS, 1.0)
    };
    let winds = !empties && s.b >= 0.0 && s.b < DROPS;
    let z = Cradle {
        at,
        turn: rocks + round,
        size: 1.02 * pop(s.on(-3.3, -3.0)) * (1.0 - ei(s.on(3.8, 4.1))),
        d,
        shut: if winds {
            (0.3 * turns).min(1.0) * (1.0 - loose)
        } else {
            0.0
        },
        reach,
        eyes: if s.b > -2.3 && s.b < -0.8 || (s.b > done + 0.2 && s.b < 2.6 && !empties) {
            0.0
        } else {
            1.0
        },
        open: bump(s.on(3.3, 3.75)) * f64::from(u8::from(!empties)),
    };
    z.draw(fx);
    if (0.0..=1.0).contains(&s.on(0.0, done)) && s.b > 0.0 && s.b < done {
        // the wind of its going round
        let on = z.turn + Cradle::tail_way(d);
        let by = if round < 0.0 { 1.0 } else { -1.0 };
        let long = 1.5 * bump(s.on(0.0, done)).min(0.8);
        let (a, b) = (on + by * 0.35, on + by * (0.35 + long));
        fx.arc3(up(c, LOW + 0.2), 3.5 + reach, a.min(b), a.max(b), 0.17, WHITE, 0.8);
        let (a, b) = (a + PI, b + PI);
        fx.arc3(up(c, LOW + 0.2), 3.4, a.min(b), a.max(b), 0.17, WHITE, 0.8);
    }
    let sinks = pop(s.on(GETS_IN, GETS_IN + 0.3));
    if winds {
        z.wound(fx, (turns * (1.0 - loose)).max(0.35), true);
    } else {
        let sag = if s.b < 0.0 {
            sinks * f64::from(u8::from(ball.is_some())) + 0.25 * bump(s.on(-0.5, 0.0))
        } else if empties {
            0.3 + 0.2 * ring(gone.unwrap_or(s.age), 3.0, 0.8)
        } else {
            0.0
        };
        z.strings(fx, s.on(-3.1, -2.95), sag, plucked);
    }
    fx.dim(0.34 * eio(s.on(-2.9, -1.6)) * (1.0 - eio(s.on(-0.2, 1.0))));
    lullaby(fx, s, c, &z, ball.is_some());
    if empties {
        // nobody in it any more: so the fish may lie there, and is rocked
        let since = pops.map_or(0.0, |b| 0.5 * b.slot as f64).max(done - 0.4);
        let (u, eaten) = (s.on(since + 0.4, since + 0.9), s.on(3.1, 3.35));
        if u > 0.0 && eaten < 1.0 {
            let lies = z.place(MID).point((0.1, -0.35));
            let mouth = z.place(MID).point((-2.0, 0.7));
            herring(
                fx,
                along((lies.0, lies.1 - 7.0 * (1.0 - u)), mouth, ei(eaten)),
                MID + 0.1 + 1.5 * bump(eaten),
                z.turn + 0.15 * sin(TAU * 0.5 * s.b),
                1.25 * (1.0 - 0.7 * eaten),
                0.0,
            );
        }
    } else {
        let mouth = z.place(MID).point((-2.35, 0.75));
        let u = s.on(3.3, 3.72);
        if u > 0.0 && u < 1.0 {
            herring(
                fx,
                along((mouth.0 - 1.0 * d, mouth.1 - 6.0), mouth, u),
                MID + 0.8 + 1.2 * bump(u),
                PI / 2.0 + 0.4 * d * bump(u),
                1.1 - 0.7 * seg(u, 0.75, 1.0),
                0.3 * sin(20.0 * u),
            );
        }
    }
    let Some(b) = him else { return };
    // he sees it, hops up, sinks in, and is asleep
    let hops = bump(s.on(GETS_IN - 0.5, GETS_IN));
    let asleep = eio(s.on(-2.0, -1.2)) * (1.0 - s.on(0.0, 0.05));
    let spun = 0.45 * round * 180.0 / PI;
    let mut p = Pose {
        lift: 1.5 * hops,
        off: (
            0.0,
            0.3 * sinks * (1.0 - s.on(-0.05, 0.05)) + 0.3 * bump(s.on(GETS_IN, GETS_IN + 0.3)),
        ),
        roll: d * 82.0 * asleep + rocks * 180.0 / PI * lulls,
        squash: -0.12 * bump(s.on(GETS_IN, GETS_IN + 0.35)),
        way: PI / 2.0,
        ..Pose::REST
    };
    if winds {
        let last = trip.last().map_or(0.0, |p| 0.45 * p.1 * 180.0 / PI);
        let back = if last < 0.0 { 720.0 } else { -720.0 };
        p.roll = lerp(spun, back, ei(loose));
        p.squash = (0.09 * turns * (1.0 - loose)).min(0.2);
        p.way = z.turn;
        // (it hangs there like a ham)
        p.off = (0.0, 0.12 * ring(s.since(done), 2.4, 0.8));
    } else if s.b >= DROPS {
        p.squash = -0.3 * (1.0 - s.on(DROPS + 0.1, DROPS + 0.45)) + 0.1 * ring(s.since(DROPS + 0.35), 4.0, 0.4);
        p.off = (0.0, 0.0);
        p.roll = 14.0 * ring(s.since(DROPS), 2.0, 0.6);
    }
    fx.pose(b.ball, p);
}

/// What rocks him to sleep: soft notes off its strings, on the beats, and the bubble at his nose, which bursts on the one.
fn lullaby(fx: &mut Fx, s: &Strike, c: P, z: &Cradle, he: bool) {
    let d = s.dir();
    for (i, at) in [-2.5, -2.0, -1.5, -1.0].into_iter().enumerate() {
        let u = s.on(at, at + 1.1);
        if u > 0.0 && u < 1.0 {
            let from = z.place(MID).point((0.9 - 0.6 * i as f64, 0.8));
            let p = (from.0 + 0.35 * sin(TAU * u + i as f64), from.1 - 2.4 * u);
            fx.note(
                up(p, MID + 0.8),
                0.62 * bump(0.12 + 0.88 * u),
                WHITE,
                0.2 * sin(TAU * u),
            );
        }
    }
    let k = s.on(-1.9, -1.3) * (0.72 + 0.28 * sin(PI * (s.b - 0.4)));
    if he && s.b < 0.0 && k > 0.05 {
        let r = 0.62 * k;
        let p = (c.0 + d * (0.62 + 0.8 * r), c.1 - 0.25 - 0.8 * r);
        let mut t = Tool::new(Place::facing(up(p, MID + 0.9), 0.0));
        t.dot((0.0, 0.0), r, hex(0xbfe6f5)).flat().glass(0.7);
        t.dot((-0.35 * r, 0.35 * r), 0.24 * r, WHITE).flat();
        fx.tool(t);
    }
    if he {
        fx.splash(
            up((c.0 + d, c.1 - 0.7), MID + 0.6),
            None,
            s.now,
            0.4,
            7,
            6.0,
            hex(0xbfe6f5),
            s.seed,
        );
    }
}

/// What stays of HARP SEAL: the ring it has polished into the page going round and round, and a string that snapped.
fn polished(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    let trip = rounds(s, c, s.blows.first().map(|b| b.ball));
    let done = trip.last().map_or(0.4, |p| p.0);
    let a = s.on(0.0, done);
    if a <= 0.0 {
        return;
    }
    fx.stain().ring(c, 2.75, 0.62, ICE_LO, 0.42 * a);
    let mut pen = fx.paper();
    for i in 0..7u64 {
        let from = TAU * rnd(s.seed, i);
        let long = 0.5 + 0.9 * rnd(s.seed, i + 20);
        let r = 2.4 + 0.7 * rnd(s.seed, i + 40);
        pen.arc(c, r, 0.07, from, from + long, WHITE, 0.55 * a);
    }
}

// ---- SEALED: every ball of its side in an envelope; and the enemy in a bigger one, licked, sealed, posted and returned

/// When the letter has him, when its flap is licked, when the tail posts it, when it is back and when it bursts: beats
/// from the one.
const SCOOPS: f64 = -2.55;
const LICKS: f64 = -2.0;
const POSTED: f64 = 1.5;
const RETURNS: f64 = 3.0;
const BURSTS: f64 = 3.5;
/// How much bigger his envelope is than those of its own side, and how big the seal is that handles it.
const LETTER_K: f64 = 1.2;
const CLERK: f64 = 0.9;

/// The enemy's letter: where he sits in it, how it lies, and what has been done to it.
#[derive(Clone, Copy)]
struct Letter {
    at: P,
    h: f64,
    /// Radians: at 0 its mouth is up the screen.
    turn: f64,
    size: f64,
    /// 1: its flap stands open, -1: it is folded over.
    flap: f64,
    /// How far along its flap is licked, how big its wax is, and how much of the harp in it there is: 0 to 1.
    wet: f64,
    wax: f64,
    harp: f64,
    /// Whether it has been away: shut, snow on it, a corner bitten off.
    back: bool,
    /// What of him is left in it, if that is broken glass: its colour.
    glass: Option<Col>,
}

impl Letter {
    fn place(&self, h: f64) -> Place {
        let k = self.size * LETTER_K;
        Place::facing(up(self.at, h), self.turn).scaled(k, k)
    }

    /// What of it lies under him: its back, and its flap as long as that stands open.
    fn under(&self, fx: &mut Fx) {
        if self.size < 0.05 || self.back {
            return;
        }
        let mut t = Tool::new(self.place(LOW));
        if self.flap > 0.0 {
            let y = 0.75 + 1.5 * self.flap;
            t.slab(&[(-2.0, 0.6), (-1.2, y), (1.2, y), (2.0, 0.6)], LETTER);
            let glue = |x: f64| (x, y - 0.24);
            t.taper(&[glue(-1.05), glue(1.05)], 0.13, 0.13, LETTER_LO).flat();
            if self.wet > 0.0 {
                let to = lerp(-1.05, 1.05, self.wet);
                t.taper(&[glue(-1.05), glue(to)], 0.17, 0.17, hex(0x9fd4ea)).flat();
                t.taper(&[(-1.0, y - 0.17), (to - 0.05, y - 0.17)], 0.05, 0.05, WHITE)
                    .flat();
            }
        }
        t.slab(
            &[(-2.05, 0.8), (2.05, 0.8), (2.05, -2.2), (-2.05, -2.2)],
            mix(LETTER_LO, INK, 0.35),
        )
        .flat();
        fx.tool(t);
    }

    /// What of it lies over him: its front, its flap once it is folded, the wax; and all of it when it is back.
    fn over(&self, fx: &mut Fx) {
        if self.size < 0.05 {
            return;
        }
        let mut t = Tool::new(self.place(self.h));
        let line = |t: &mut Tool, pts: &[P]| {
            t.taper(pts, 0.045, 0.045, LETTER_LO).flat();
        };
        if self.back {
            // (whoever had it out there has tried it: a round bite with every tooth in it)
            let mut edge = vec![(-2.05, 1.3), (2.05, 1.3), (2.05, -0.05)];
            edge.extend((1..=20).map(|i| {
                let u = f64::from(i) / 20.0;
                let r = 1.75 - 0.3 * sin(PI * 4.0 * u).abs();
                polar((2.2, -1.85), PI / 2.0 + PI / 2.0 * u, r)
            }));
            edge.push((-2.05, -1.7));
            t.slab(&edge, LETTER);
            // (its rim is wet still)
            t.taper(&edge[3..edge.len() - 1], 0.09, 0.09, hex(0x9fc9dc)).flat();
            line(&mut t, &[(-1.95, -1.6), (-0.55, -0.1)]);
            line(&mut t, &[(-1.95, 1.2), (0.0, -0.55), (1.95, 1.2)]);
        } else {
            for (i, x) in [-0.75, 0.1, 0.8].into_iter().enumerate() {
                if let Some(glass) = self.glass {
                    let (w, y) = (0.3 + 0.08 * i as f64, 1.15 - 0.35 * (i % 2) as f64);
                    t.slab(
                        &[(x - w, -0.6), (x - 0.25 * w, y), (x + w, -0.6)],
                        mix(glass, WHITE, 0.3),
                    );
                }
            }
            t.slab(
                &[
                    (-2.0, 0.72),
                    (-1.0, 0.0),
                    (-0.45, -0.32),
                    (0.0, -0.4),
                    (0.45, -0.32),
                    (1.0, 0.0),
                    (2.0, 0.72),
                    (2.0, -2.15),
                    (-2.0, -2.15),
                ],
                LETTER,
            );
            for side in [-1.0, 1.0] {
                line(&mut t, &[(1.9 * side, -2.05), (0.3 * side, -1.05)]);
            }
            if self.flap < 0.0 {
                // over it goes, up to his chin
                let y = 0.5 * -0.4 + self.flap * 1.25;
                t.slab(
                    &[
                        (-2.0, 0.74),
                        (-1.0, 0.02),
                        (-0.45, -0.3),
                        (0.0, -0.38),
                        (0.45, -0.3),
                        (1.0, 0.02),
                        (2.0, 0.74),
                        (0.5, y),
                        (-0.5, y),
                    ],
                    mix(LETTER, LETTER_LO, 0.28),
                );
            }
        }
        if self.wax > 0.0 {
            let c = if self.back { (0.0, -0.5) } else { (0.0, -1.3) };
            stamp(&mut t, c, 0.86 * self.wax, self.harp);
        }
        if self.back {
            t.slab(
                &[
                    (-2.3, 1.1),
                    (-2.15, 1.5),
                    (-1.35, 1.75),
                    (-0.45, 1.6),
                    (0.5, 1.8),
                    (1.45, 1.62),
                    (2.2, 1.5),
                    (2.3, 1.05),
                    (1.9, 0.8),
                    (1.5, 1.05),
                    (1.05, 0.62),
                    (0.55, 0.98),
                    (0.05, 0.72),
                    (-0.45, 1.05),
                    (-0.95, 0.6),
                    (-1.4, 1.0),
                    (-1.85, 0.7),
                ],
                WHITE,
            );
        }
        fx.tool(t);
    }
}

/// The harp's lines in the wax: its frame, then its strings, for one `r` big round `c`; `y` is 1 where up is up, -1 on the
/// page.
fn emblem(c: P, r: f64, y: f64) -> [Vec<P>; 4] {
    let at = |p: &(f64, f64)| (c.0 + r * p.0, c.1 + y * r * p.1);
    let run = |pts: &[(f64, f64)]| pts.iter().map(at).collect::<Vec<P>>();
    [
        run(&[
            (-0.28, -0.52),
            (-0.38, 0.4),
            (-0.1, 0.28),
            (0.18, 0.44),
            (0.48, 0.32),
            (-0.28, -0.52),
        ]),
        run(&[(-0.12, 0.3), (-0.12, -0.3)]),
        run(&[(0.06, 0.36), (0.06, -0.1)]),
        run(&[(0.24, 0.42), (0.24, 0.08)]),
    ]
}

/// A seal of wine red wax round `c` of the tool's own page, `r` big, with so much of the `harp` pressed into it.
fn stamp(t: &mut Tool, c: P, r: f64, harp: f64) {
    if r < 0.05 {
        return;
    }
    let edge: Vec<P> = (0..32)
        .map(|i| {
            let a = f64::from(i) * TAU / 32.0;
            polar(
                c,
                a,
                r * (1.02 + 0.055 * sin(7.0 * a + 0.6) + 0.035 * sin(4.0 * a + 1.0)),
            )
        })
        .collect();
    t.slab(&edge, WAX);
    t.dot(c, 0.74 * r, mix(WAX, WAX_LO, 0.75 * harp)).flat();
    let shine: Vec<P> = (0..=6)
        .map(|i| polar(c, 1.75 + 0.17 * f64::from(i), 0.86 * r))
        .collect();
    t.taper(&shine, 0.06 * r, 0.06 * r, mix(WAX, WHITE, 0.6)).flat();
    if harp > 0.3 {
        for (i, line) in emblem(c, r, 1.0).iter().enumerate() {
            let w = if i == 0 { 0.075 } else { 0.04 } * r;
            t.taper(line, w, w, mix(WAX, hex(0xffe6d0), 0.9 * harp)).flat();
        }
    }
}

/// Where the letter is and what it looks like, for one that is meant for whoever stands at `c`.
fn letter(s: &Strike, c: P) -> Letter {
    let d = s.dir();
    let w = angle(s.me, c);
    let first = s.blows.first();
    let far = (c.0 + 14.0 * d, c.1 - 3.5);
    let mut l = Letter {
        at: c,
        h: MID + 0.25,
        turn: 0.0,
        size: pop(s.on(-3.8, -3.45)),
        flap: 1.0,
        wet: eio(s.on(LICKS - 0.08, LICKS + 0.28)),
        wax: 0.0,
        harp: 0.0,
        back: s.b > 2.3,
        glass: None,
    };
    if s.b < SCOOPS {
        // its mouth ahead, over the ice
        let u = s.on(-3.45, SCOOPS);
        l.at = along(polar(s.me, w, 3.3), c, lerp(u, u * u, 0.6));
        l.turn = turn(0.0, w + PI / 2.0, 1.0);
    } else {
        // round it goes with him in it, its mouth to the one who licks it; and upright under the drop of wax
        l.turn = turn(w + PI / 2.0, -d * PI / 2.0, pop(s.on(SCOOPS, SCOOPS + 0.34)));
        l.turn = turn(l.turn, 0.0, eio(s.on(-1.5, -1.15)));
    }
    if s.b > -1.55 {
        // the flap claps over; a thick drop; and what comes down on that
        l.flap = 1.0 - 2.0 * eio(s.on(-1.55, -1.28));
        l.flap -= 0.12 * ring(s.since(-1.28), 5.0, 0.25);
        l.wax = 0.62 * pop(s.on(-1.0, -0.82)) + 0.38 * eo(seg(s.age, 0.0, 0.08));
        l.harp = eo(s.on(0.45, 0.8));
    }
    if let Some(b) = first.filter(|b| b.landed()) {
        if s.b < POSTED && !b.shielded {
            let j = jolt(b, 0.6);
            l.at = off(l.at, 0.0, j.off.0, j.off.1);
            l.size *= 1.0 + 0.05 * ring(b.now, 7.0, 0.4);
        }
        l.glass = s
            .blows
            .iter()
            .any(|q| q.ball == b.ball && q.popped && q.age > 0.12)
            .then_some(b.glass);
    }
    if s.b >= POSTED {
        let u = s.on(POSTED, POSTED + 0.55);
        l.at = along(c, far, u);
        l.turn = d * TAU * 1.6 * u;
        l.h = MID + 0.25 + 2.5 * bump(u);
        l.size = if u >= 1.0 { 0.0 } else { 1.0 };
    }
    if l.back {
        let u = s.on(2.55, RETURNS);
        l.at = along(far, c, u);
        l.turn = -d * TAU * 1.5 * (1.0 - u) + 0.1 * d;
        l.h = MID + 0.25 + 4.0 * bump(0.5 + 0.5 * u);
        // it lies there, and what is in it wants out
        let frets = s.on(RETURNS + 0.1, BURSTS);
        l.turn += 0.09 * frets * sin(70.0 * s.t);
        l.size = if u <= 0.0 || s.b >= BURSTS { 0.0 } else { 1.0 }
            * (1.0 - 0.1 * ring(s.since(RETURNS) + 0.02, 5.0, 0.3) + 0.12 * ei(frets));
    }
    l
}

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
    let first = s.blows.first();
    fx.no_ring();
    // (a dome takes it: the letter is torn, and nobody is posted)
    let torn = first.is_some_and(|b| b.shielded && b.age > 0.05);
    let l = letter(s, c);
    let w = angle(s.me, c);
    // the ice it pushes it over
    let runs = polar(s.me, w, 1.2);
    let to = along(runs, polar(c, w + PI, 2.4), s.on(-3.45, SCOOPS));
    ice(
        fx,
        &(0..=16)
            .map(|i| along(runs, to, f64::from(i) / 16.0))
            .collect::<Vec<_>>(),
        s.on(-3.45, -3.3) * (1.0 - s.on(-2.1, -1.4)),
        s.seed,
    );
    if !torn {
        l.under(fx);
        l.over(fx);
    } else if let Some(b) = first {
        fx.scraps(up(c, MID + 0.5), b.age, 1.1, 18, 8.0, LETTER, s.seed);
    }
    // the drop of wax: thick, and slow to let go
    let u = s.on(-1.42, -1.0);
    let drips = (c.0, c.1 + 1.3 * LETTER_K);
    if u > 0.0 && u < 1.0 {
        let mut t = Tool::new(Place::facing(up(drips, MID + 0.6 + HIGH * (1.0 - ei(u))), 0.0));
        t.slab(
            &[
                (0.0, 1.35),
                (0.2, 0.55),
                (0.46, 0.0),
                (0.4, -0.42),
                (0.0, -0.64),
                (-0.4, -0.42),
                (-0.46, 0.0),
                (-0.2, 0.55),
            ],
            WAX,
        );
        t.oval((-0.16, -0.1), 0.1, 0.2, mix(WAX, WHITE, 0.7)).flat();
        fx.tool(t);
    }
    if s.now > 0.0 && !torn {
        // it wells out from under the seal, in fat round lobes, and draws back as it sets
        let wells = 1.62 * eo(seg(s.now, 0.0, 0.1)) * (1.0 - eio(s.on(0.5, 0.95)));
        if wells > 0.9 {
            let edge: Vec<P> = (0..48)
                .map(|i| {
                    let a = f64::from(i) * TAU / 48.0;
                    polar((0.0, 0.0), a, wells * (1.0 + 0.13 * sin(9.0 * a) + 0.05 * sin(4.0 * a)))
                })
                .collect();
            let mut t = Tool::new(Place::facing(up(drips, MID + 0.3), 0.0).scaled(1.12, 0.95));
            t.slab(&edge, WAX);
            t.taper(
                &(0..=5)
                    .map(|i| polar((0.0, 0.0), 2.3 + 0.14 * f64::from(i), 0.86 * wells))
                    .collect::<Vec<_>>(),
                0.09,
                0.09,
                mix(WAX, WHITE, 0.6),
            )
            .flat();
            fx.tool(t);
        }
        fx.splash(up(drips, MID + 0.5), None, s.now, 0.6, 7, 6.5, WAX, s.seed);
    }
    clerk(fx, s, c, &l, torn);
    fallen(fx, s, c, first.is_some_and(|b| b.landed()));
    // what he does in it
    let Some(b) = first.filter(|b| !b.shielded) else { return };
    let mut p = Pose {
        lift: 0.7 * bump(s.on(SCOOPS - 0.12, SCOOPS + 0.3)),
        squash: -0.16 * bump(s.on(-1.32, -1.1)) - 0.1 * bump(s.on(-1.0, -0.8)),
        way: PI / 2.0,
        off: (
            0.045 * sin(80.0 * s.t) * s.on(-0.9, -0.3) * f64::from(u8::from(s.b < 0.0)),
            0.0,
        ),
        roll: -90.0 * s.dir() * pop(s.on(SCOOPS, SCOOPS + 0.34)) * (1.0 - eio(s.on(-1.5, -1.15))),
        ..Pose::REST
    };
    if s.b >= POSTED {
        // away with it; and out of it again, on his mat
        let drops = s.on(BURSTS, BURSTS + 0.3);
        p = Pose {
            off: (l.at.0 - c.0, l.at.1 - c.1),
            roll: l.turn * 180.0 / PI,
            size: if l.back || l.size <= 0.0 { 0.02 } else { 1.0 },
            ..Pose::REST
        };
        if s.b >= BURSTS {
            p = Pose {
                lift: 2.6 * (1.0 - drops * drops) + 0.5 * bump(s.on(BURSTS + 0.3, BURSTS + 0.5)),
                squash: -0.2 * bump(s.on(BURSTS + 0.27, BURSTS + 0.42)),
                way: PI / 2.0,
                roll: 40.0 * ring(s.since(BURSTS), 2.5, 0.5),
                ..Pose::REST
            };
        }
    }
    fx.pose(b.ball, p);
}

/// The seal's own way through it: it pushes the letter, licks it, leaps off, comes down on it, claps, posts it with its
/// tail, is paid, and makes itself comfortable on the place that is free now, until the letter comes back.
fn clerk(fx: &mut Fx, s: &Strike, c: P, l: &Letter, torn: bool) {
    let d = s.dir();
    let ahead = if d > 0.0 { 0.0 } else { PI };
    let w = angle(s.me, c);
    let half = 0.5 * LONG * CLERK;
    let behind = |p: P, way: f64, far: f64| (polar(p, way + PI, far + half), way);
    let to = |a: (P, f64), b: (P, f64), u: f64| (along(a.0, b.0, u), turn(a.1, b.1, u));
    let home = behind(s.me, s.way, 0.95);
    let pushes = behind(l.at, w, 2.3 * LETTER_K);
    // (at the open flap, which stands toward it: beside him, where no bar and no banner is)
    let licks = behind((c.0 - 3.4 * d, c.1 + 0.5), ahead, 0.0);
    let lies = ((c.0, c.1 + 0.55 + half), -PI / 2.0);
    let beside = ((c.0 - 3.1 * d, c.1 + 4.0), ahead + PI);
    let curled = ((c.0 - 0.6 * d, c.1 + 0.9), ahead + PI);
    let away = ((c.0 - 11.0 * d, c.1 + 5.0), ahead + PI);
    let mut z = Seal { size: CLERK, ..SEAL };
    let mut h = MID + 0.5;
    let (mut mid, mut way);
    if s.b < SCOOPS {
        (mid, way) = to(home, pushes, eio(s.on(-3.8, -3.45)));
        z.size = CLERK * pop(s.on(-4.0, -3.7));
        z.tail = 0.3 * sin(TAU * 2.0 * s.b);
        z.flap = 0.35 + 0.65 * bump((2.0 * s.b).rem_euclid(1.0));
        h = LOW + 0.4;
    } else if s.b < LICKS + 0.4 {
        let u = eio(s.on(SCOOPS + 0.05, LICKS - 0.12));
        (mid, way) = to(pushes, licks, u);
        mid = polar(mid, w - d * PI / 2.0, 0.6 * bump(u));
        // one long lick, along the flap from its one end to its other, and its head goes along
        let along_ = eio(s.on(LICKS - 0.08, LICKS + 0.28));
        mid.1 += d * 0.9 * (0.5 - along_) * u;
        let out = eo(s.on(LICKS - 0.24, LICKS - 0.1)) * (1.0 - ei(s.on(LICKS + 0.28, LICKS + 0.4)));
        if out > 0.03 {
            let nose = polar(mid, way, half - 0.2);
            let tip = (c.0 - 2.45 * d, c.1 + d * 1.35 * (1.0 - 2.0 * along_));
            let tip = along(nose, tip, out);
            // (it bends after its tip)
            let drags = d * 0.75 * bump(along_) * out;
            let pts = smooth(
                &[
                    nose,
                    (lerp(nose.0, tip.0, 0.55), lerp(nose.1, tip.1, 0.3)),
                    tip,
                    (tip.0 + 0.55 * d * out, tip.1 + drags),
                ],
                4,
            );
            let mut t = Tool::new(Place::page(h - 0.1));
            t.taper(&pts, 0.28, 0.52, hex(0xf47a98));
            t.taper(&pts[..pts.len() - 4], 0.05, 0.05, hex(0xc4486a)).flat();
            fx.tool(t);
        }
        fx.splash(
            up((c.0 - 2.5 * d, c.1 - 1.5 * d), MID + 0.6),
            Some(-d * PI / 2.0),
            s.since(LICKS + 0.22),
            0.45,
            7,
            6.5,
            hex(0x9fd4ea),
            s.seed,
        );
    } else if s.b < 0.0 {
        // up it goes, past the lamp; one sees where it will come down
        let u = s.on(LICKS + 0.4, -1.05);
        (mid, way) = licks;
        way -= 0.5 * d * ei(u);
        mid = (mid.0 - 2.0 * d * u, mid.1 - 11.0 * ei(u));
        z.size = CLERK * (1.0 + 1.1 * ei(u)) * f64::from(u8::from(u < 1.0));
        z.flap = 1.0;
        let falls = s.on(-0.48, 0.0);
        let shade = eio(s.on(-1.0, -0.05));
        if shade > 0.0 {
            let own = Seal {
                nose: polar(lies.0, lies.1, half),
                way: lies.1,
                size: CLERK * lerp(0.25, 1.0, shade),
                flap: 1.0,
                fat: 1.2,
                ..SEAL
            };
            shadow(fx, &own, 0.5 * shade);
        }
        if falls > 0.0 {
            (mid, way) = lies;
            mid.1 -= 11.0 * (1.0 - falls);
            z.size = CLERK * (1.0 + 0.9 * (1.0 - falls * falls));
        }
    } else if torn {
        (mid, way) = to(lies, away, ei(s.on(0.6, 2.2)));
        z.flap = 1.0;
    } else {
        // splat; it lies there like a sack, slides off, and is very pleased
        z.fat = 1.0 + 0.32 * (1.0 - s.on(0.5, 0.9)) * (1.0 + 0.35 * ring(s.age, 5.0, 0.6));
        let (p, q) = to(lies, beside, eio(s.on(0.5, 0.95)));
        (mid, way) = (p, q);
        let claps = bump(s.on(0.92, 1.12)) + bump(s.on(1.12, 1.32));
        z.flap = 1.0 + 1.3 * claps;
        // the tail: back, and SLAP
        let back = bump(s.on(1.2, 1.5));
        let slap = eo(s.on(1.42, POSTED + 0.03)) * (1.0 - eio(s.on(1.9, 2.2)));
        z.tail = d * (0.7 * back - 1.25 * slap);
        way -= d * 0.45 * slap;
        z.lump = if s.b > 2.05 && s.b < 2.9 {
            0.1 + 0.8 * s.on(2.05, 2.9)
        } else {
            -1.0
        };
        if s.b > 2.1 {
            let u = eio(s.on(2.1, 2.55));
            let there = to((mid, way), curled, u);
            (mid, way) = there;
            z.bend = -1.5 * d * u;
            z.flap = lerp(1.0, 0.1, u);
            h = LOW + 0.5;
        }
        if s.b >= RETURNS {
            // (that hurt)
            let u = s.on(RETURNS, RETURNS + 0.75);
            (mid, way) = to(curled, away, lerp(u, ei(u), 0.4));
            z.bend = -1.5 * d * (1.0 - eo(3.0 * u));
            z.flap = 1.0;
            z.tail = 0.5 * sin(TAU * 3.0 * u);
            z.size = CLERK * (1.0 - s.on(3.85, 4.1));
        }
    }
    z.nose = polar(mid, way, 0.5 * LONG * z.size);
    z.way = way;
    seal(fx, &z, h, 0.0);
    let slaps = s.since(POSTED);
    if (-0.04..0.22).contains(&slaps) && !torn {
        let (a, b) = (ahead + 0.9 * d, ahead - 1.1 * d);
        let c0 = polar(mid, way + PI, 0.4);
        let a_ = seg(slaps, -0.04, 0.0) * (1.0 - seg(slaps, 0.05, 0.22));
        fx.blade(up(c0, MID + 0.6), 3.0, a, b, 0.5, WHITE, a_);
    }
    if !torn {
        paid(fx, polar(z.nose, z.way + PI, 0.4), z.way, s.on(1.6, 2.05));
    }
}

/// The shadow of the seal over a letter that lies there: its whole outline, flippers and all.
fn shadow(fx: &mut Fx, z: &Seal, a: f64) {
    let back = z.back();
    let mut shapes = vec![outline(&back, |u| z.wide(u))];
    for side in [-1.0, 1.0] {
        let (_, w) = back[8];
        shapes.push(leaf(
            z.on(&back, 0.34, 0.5 * side),
            w - side * 1.4,
            1.4 * z.size,
            0.7 * z.size,
        ));
        let (p, w) = back[back.len() - 2];
        shapes.push(leaf(p, w - side * 0.42, 1.1 * z.size, 0.7 * z.size));
    }
    let mut t = Tool::new(Place::page(MID + 0.4));
    for pts in &shapes {
        fx.paper().poly(pts, INK, 0.6 * a);
        t.slab(pts, INK).flat().glass(a);
    }
    fx.tool(t);
}

/// What falls out of it: at the return snow, and as it bursts paper, more snow, and the wax, which sticks on his forehead.
fn fallen(fx: &mut Fx, s: &Strike, c: P, hit: bool) {
    let lands = s.since(RETURNS);
    fx.splash(up(c, MID + 0.6), None, lands, 0.7, 10, 8.0, WHITE, s.seed + 5);
    fx.dust(c, 2.8, seg(lands, 0.0, 0.4), s.seed);
    let bursts = s.since(BURSTS);
    // (thrown wide: he lies in the middle of it)
    for i in 0..9u64 {
        let way = TAU * (i as f64 + 0.6 * rnd(s.seed, i)) / 9.0;
        let from = polar(c, way, 1.3);
        fx.scraps(up(from, MID + 0.8), bursts, 0.85, 2, 3.0, LETTER, s.seed + 60 + i);
        let u = seg(bursts, 0.0, 0.5);
        if u > 0.0 && u < 1.0 {
            let mut t = Tool::new(Place::facing(
                up(polar(c, way + 0.3, 1.0 + 2.9 * eo(u)), MID + 0.8),
                way + 5.0 * u,
            ));
            let k = 0.55 * (1.0 - ei(u));
            t.slab(
                &[
                    (-k, -0.7 * k),
                    (0.9 * k, -0.9 * k),
                    (1.1 * k, 0.6 * k),
                    (-0.3 * k, 0.9 * k),
                ],
                if i % 3 == 0 { WHITE } else { LETTER },
            );
            fx.tool(t);
        }
    }
    if bursts > 0.0 && hit {
        let falls = eio(s.on(3.95, 4.15));
        let lift = 2.6 * (1.0 - s.on(BURSTS, BURSTS + 0.3)) + 0.4;
        let at = along((c.0 - 0.1, c.1 - 0.5), medal_lies(s, c), falls);
        let mut t = Tool::new(Place::facing(
            up(at, MID + lift + 1.2 * bump(falls)),
            0.25 * (1.0 + falls),
        ));
        stamp(&mut t, (0.0, 0.0), 0.56, 1.0);
        fx.tool(t);
    }
}

/// Where the wax ends up that sealed whoever stands at `c`.
fn medal_lies(s: &Strike, c: P) -> P {
    (c.0 - 1.75 * s.dir() - 0.2 * rnd(s.seed, 3), c.1 + 1.55)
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
        stamp(&mut t, (0.0, -0.88), 0.58 * stamped, 1.0);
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

/// What stays of SEALED: the wax, gone hard, with the harp in it, where it fell off his forehead.
fn wax_print(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    if s.b < 4.15 || !s.blows.iter().any(|b| b.landed()) || s.blows.first().is_some_and(|b| b.shielded) {
        return;
    }
    let (touch, way) = shot.at(1.0);
    let c = medal_lies(s, s.aim.unwrap_or(polar(touch, way, 1.0)));
    let mut pen = fx.paper();
    pen.poly(&blob(c, 0.68, 0.5, s.seed), INK, 1.0)
        .poly(&blob(c, 0.57, 0.5, s.seed), WAX, 1.0)
        .disc(c, 0.4, WAX_LO, 0.8);
    for (i, line) in emblem(c, 0.62, -1.0).iter().enumerate() {
        let w = if i == 0 { 0.1 } else { 0.06 };
        pen.stroke(line, w, w, mix(WAX, hex(0xffe6d0), 0.9), 1.0);
    }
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
    // (and has seen enough, when one of them does its own trick, and better)
    let look = if s.b < -2.2 {
        an + 0.0
    } else {
        ahead + PI * eio(s.on(1.8, 2.2))
    };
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
    let back = juggled(s);
    if let Some(b) = back {
        // one of them comes back with him on its nose, turning: that is how it is done
        let mut c = b.at;
        let swims = ahead + PI;
        let (u, v) = (s.on(TRICK.0 - 0.75, TRICK.0), eio(s.on(TRICK.0, TRICK.1)));
        let home = b.at;
        c.0 -= d * 2.8 * v;
        let throws = bump(s.on(TRICK.1 - 0.25, TRICK.1 + 0.25));
        let on = (c.0 + 0.95 * d + 9.0 * d * (1.0 - u), c.1 + 0.18 * sin(5.0 * s.t));
        let leaves = ei(s.on(TRICK.1 + 0.1, 3.7));
        let nose = (on.0 - 11.0 * d * leaves, on.1 + 3.0 * leaves);
        let k = pop(s.on(TRICK.0 - 0.75, TRICK.0 - 0.35)) * (1.0 - s.on(3.3, 3.7));
        orca(
            fx,
            nose,
            swims - d * (0.5 * throws + 0.35 * leaves),
            0.95 * k,
            12.0 * s.t,
            LOW + 0.35,
            0.35 * d * throws,
        );
        for i in 0..3u64 {
            fx.splash(
                up(on, LOW + 0.4),
                Some(ahead),
                s.since(TRICK.0 + 0.3 * i as f64),
                0.6,
                6,
                6.0,
                mix(SEA, WHITE, 0.6),
                s.seed + i,
            );
        }
        let flies = s.on(TRICK.1, TRICK.1 + 0.6);
        if s.b < TRICK.0 {
            // (the first one tosses him up as the others are tossed, and down he comes on the nose of this one)
            let u = seg(b.age, 0.0, (TRICK.0 - 0.1 - 0.5 * b.slot as f64) * s.beat);
            fx.pose(
                b.ball,
                Pose {
                    lift: 3.6 * bump(u),
                    roll: 360.0 * d * eo(u),
                    ..Pose::REST
                },
            );
        } else {
            let p = along(c, home, flies);
            fx.pose(
                b.ball,
                Pose {
                    off: (p.0 - home.0, p.1 - home.1 + 0.18 * sin(5.0 * s.t) * (1.0 - flies)),
                    lift: 0.7 * (1.0 - flies) * s.on(TRICK.0, TRICK.0 + 0.1) + 4.2 * bump(flies),
                    roll: -d * 1440.0 * (0.72 * s.on(TRICK.0, TRICK.1) + 0.28 * flies),
                    squash: -0.2 * bump(s.on(TRICK.1 + 0.58, TRICK.1 + 0.8)),
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
    } else if !s.blows.iter().any(|b| b.last) {
        // nobody left to play with: it comes back past the empty place, the fish in its mouth: that was all it wanted
        let from = s
            .blows
            .iter()
            .filter(|b| b.kind == HitKind::Own)
            .map(|b| 0.5 * b.slot as f64)
            .fold(0.0, f64::max);
        let u = s.on((from + 0.6).max(1.3), 3.5);
        if u > 0.0 && u < 1.0 {
            let c = s.blows.first().map_or(s.to, |b| b.at);
            let nose = (c.0 + d * lerp(9.0, -16.0, u), c.1 + 0.4 * sin(TAU * u));
            let way = ahead + PI + 0.06 * sin(12.0 * s.t);
            orca(fx, nose, way, 0.95, 12.0 * s.t, LOW + 0.35, 0.0);
            herring(
                fx,
                polar(nose, way, 0.12),
                LOW + 0.9,
                way + PI / 2.0,
                1.35,
                0.5 * sin(16.0 * s.t),
            );
        }
    }
    // they are tossed from nose to nose, as orcas do with seals
    for b in s.blows.iter().filter(|b| b.landed() && !b.popped && !b.shielded) {
        if back.is_some_and(|q| q.ball == b.ball) {
            continue;
        }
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

/// When the orca that comes back has him on its nose, and when it throws him home, beats from the one.
const TRICK: (f64, f64) = (1.5, 2.6);

/// Whom it does its trick with: one who still stands, and whom nothing more happens to before he is home.
fn juggled(s: &Strike) -> Option<&Blow> {
    let quiet = |b: &&Blow| {
        (s.blows.iter())
            .filter(|q| q.ball == b.ball)
            .all(|q| !q.shielded && (q.slot <= 1 && !q.popped || q.slot >= 7))
    };
    let middle = 0.5 * s.page.1;
    (s.blows.iter())
        .filter(|b| b.slot <= 1 && !b.friendly)
        .filter(quiet)
        .min_by(|a, b| (a.at.1 - middle).abs().total_cmp(&(b.at.1 - middle).abs()))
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
