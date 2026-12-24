//! PICCOLO's show ([`Show`]): its four attacks as Bar Fight's page draws them. The smallest one makes the greatest noise:
//! it is the baby in the bar. Its ball wears a frilled bonnet and a dummy, and its attacks are a baby's day: it is fed, it
//! plays, it is changed, it screams.
//!
//! - Ordinary, Here comes the plane (bank, pierce): a spoon with wings brings the dinner. The baby shakes its head, the
//!   spoon bounces off the dummy, banks round the page's edge and feeds the enemy. It is another dinner every time: mashed
//!   peas, SPLAT, and the bib comes too late; a whole broccoli, that takes root on its head and grows; and the bowl itself, upside
//!   down on its head, that leaves a haircut of noodles, while the meatball rolls on to the one behind.
//! - LV2, SHAPE NOTES (3 shots): the wooden toy with the holes. A squeaky hammer bangs the round enemy into the triangle,
//!   into the star, and into the square one it goes: a square ball looks out of it, until it pops out again. (If it bursts, its
//!   pieces fit: a triangle, a star, a square.)
//! - LV3, QUICK CHANGE (giant, weakens): three puffs of powder, three corners of a nappy, and a safety pin as long as the
//!   ball is wide snaps shut on the one. It has to shoot in it, and its mates move away from it. (Nobody in it any more: it
//!   comes down on the bare mat, and was not empty.)
//! - LOW, GLASS SHATTER (every ball): every enemy sits in a big glass with a paper umbrella. The dummy falls out. Nothing. The
//!   baby takes a breath, and screams: its noise runs over the page, and glass after glass bursts. The dummy goes back in, and
//!   there is peace.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Stand, Strike, Tool, WHITE,
    Wants, Wear, Worn, hex, jagged, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(plane).hit(SPLAT),
    lv2: Act::new(shape_notes).marks(stamped).hit(BONK),
    lv3: Act::new(quick_change).marks(powdered).hit(CLACK),
    // (its dummy falls out, it takes its breath and screams, and at the end the dummy goes back in)
    low: Act::new(glass_shatter)
        .marks(swept)
        .hit(BURST)
        .camera(Wants::Shooter((0.0, 0.3), 2.4), -4.0, 3.0),
    wears: Some(in_nappy),
};

/// It is mash that hits: the crown of it is the star.
const SPLAT: Hit = Hit {
    star: 0.0,
    light: 0.6,
    dust: 0.0,
    ..Hit::FULL
};

/// A toy hammer on glass.
const BONK: Hit = Hit {
    star: 0.8,
    dust: 0.4,
    ..Hit::FULL
};
/// The powder is the star; the pin only pricks.
const CLACK: Hit = Hit {
    star: 0.0,
    light: 0.5,
    dust: 0.0,
    ..Hit::FULL
};
/// The glass and the drink are the star.
const BURST: Hit = Hit {
    star: 0.0,
    light: 0.7,
    dust: 0.0,
    ..Hit::FULL
};

/// The bonnet, its shade and its frill; the ribbon and the dummy; the dummy's ring; its teat; the curl.
const BONNET: Col = hex(0x7cc6f2);
const BONNET_LO: Col = hex(0x3f8fcf);
const FRILL: Col = hex(0xffffff);
const FRILL_LO: Col = hex(0xb9d3ea);
const PINK: Col = hex(0xff6fa0);
const PINK_LO: Col = hex(0xc93a72);
const RING: Col = hex(0xffd94a);
const TEAT: Col = hex(0xf3b25c);
const CURL: Col = hex(0xd9772b);
/// Steel of a spoon.
const SPOON: Col = hex(0xd5dbe6);
const SPOON_LO: Col = hex(0x8e99ad);

// ---- the baby

/// How the baby is in this frame: a real ball, posed, and what it wears.
#[derive(Clone, Copy)]
struct Baby {
    pose: Pose,
    /// How far the dummy is in its mouth: 1 as it should be, 0 gone.
    dummy: f64,
    /// How far it is sucked in (below 0) or pushed out, balls.
    suck: f64,
    /// How far its bonnet is blown back, 0 to 1.
    blown: f64,
}

impl Baby {
    /// Content, sucking on the beats.
    fn good(s: &Strike) -> Baby {
        Baby {
            pose: Pose::REST,
            dummy: 1.0,
            suck: 0.07 * sin(TAU * s.b),
            blown: 0.0,
        }
    }
}

/// The shooter as the baby, for the whole turn: the bonnet comes on at the aim and goes with the turn.
fn baby(fx: &mut Fx, s: &Strike, b: &Baby) {
    fx.pose(s.who, b.pose);
    let there = pop(s.on(-4.25, -3.9)) * (1.0 - ei(s.on(3.9, 4.3)));
    if there < 0.05 {
        return;
    }
    let c = (s.me.0 + b.pose.off.0, s.me.1 + b.pose.off.1);
    let roll = b.pose.roll.to_radians();
    let k = b.pose.size;
    let h = MID + b.pose.lift;
    bonnet(fx, up(c, h + 0.05), roll, k, there, b.blown);
    if b.dummy > 0.05 {
        let mut t = Tool::new(Place::facing(up(c, h + 0.1), roll).scaled(k, k));
        dummy_in(&mut t, (0.0, -0.42 - b.suck), (1.0 + 0.9 * b.suck) * b.dummy * there);
        fx.tool(t);
    }
}

/// The bonnet round a ball of the size `k` at `at`: its cap behind, its frill, a curl that looks out, the bow under the
/// chin. `there` is how much of it has come on, `blown` how far the wind has it.
fn bonnet(fx: &mut Fx, at: P3, roll: f64, k: f64, there: f64, blown: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    // its cap: a crescent that is thickest at the top
    let far = |a: f64| 1.02 + there * (0.2 + 0.36 * sin(a).max(0.0) + 0.5 * blown * sin(a).max(0.0));
    let a_of = |i: u32, n: u32| lerp(-0.5, PI + 0.5, f64::from(i) / f64::from(n));
    let mut cap: Vec<P> = (0..=22)
        .map(|i| polar((0.0, 0.0), a_of(i, 22), far(a_of(i, 22))))
        .collect();
    cap.extend((0..=22).rev().map(|i| polar((0.0, 0.0), a_of(i, 22), 1.0)));
    t.slab(&cap, BONNET);
    // its seams
    for a in [0.9, PI / 2.0, PI - 0.9] {
        t.rod(
            polar((0.0, 0.0), a, 1.1),
            polar((0.0, 0.0), a, far(a) - 0.1),
            0.04,
            BONNET_LO,
        )
        .flat();
    }
    // the ribbon round the chin, and its bow
    let chin: Vec<P> = (0..=12)
        .map(|i| polar((0.0, 0.0), lerp(-0.5, -PI + 0.5, f64::from(i) / 12.0), 1.05))
        .collect();
    t.taper(&chin, 0.09 * there, 0.09 * there, PINK);
    // the frill
    const N: u32 = 11;
    for i in 0..N {
        let a = a_of(i, N - 1);
        t.dot(polar((0.0, 0.0), a, 1.08), 0.235 * there, FRILL);
    }
    for i in 0..N - 1 {
        let a = 0.5 * (a_of(i, N - 1) + a_of(i + 1, N - 1));
        t.rod(polar((0.0, 0.0), a, 0.97), polar((0.0, 0.0), a, 1.2), 0.035, FRILL_LO)
            .flat();
    }
    for d in [-1.0, 1.0] {
        t.taper(&[(0.0, -1.12), (0.28 * d, -1.62)], 0.08 * there, 0.12 * there, PINK);
        t.oval((0.3 * d, -1.12), 0.3 * there, 0.2 * there, PINK);
        t.oval((0.3 * d, -1.12), 0.13 * there, 0.07 * there, PINK_LO).flat();
    }
    t.dot((0.0, -1.12), 0.14 * there, PINK);
    fx.tool(t);
    // one curl
    let mut t = Tool::new(Place::facing(up((at.0, at.1), at.2 + 0.02), roll).scaled(k, k));
    let curl: Vec<P> = (0..=14)
        .map(|i| f64::from(i) / 14.0)
        .map(|u| polar((0.02, 0.62), PI / 2.0 - 7.2 * u, lerp(0.34, 0.05, u)))
        .collect();
    t.taper(&curl, 0.085 * there, 0.05 * there, CURL);
    fx.tool(t);
}

/// The dummy as it sits in the mouth, seen from the front: its shield, its knob, the ring that hangs from it.
fn dummy_in(t: &mut Tool, c: P, k: f64) {
    let q = |x: f64, y: f64| (c.0 + k * x, c.1 + k * y);
    t.oval(c, 0.56 * k, 0.35 * k, PINK);
    for d in [-1.0, 1.0] {
        t.oval(q(0.34 * d, 0.0), 0.08 * k, 0.1 * k, PINK_LO).flat();
    }
    let hoop: Vec<P> = (0..=16)
        .map(|i| polar(q(0.0, -0.24), TAU * f64::from(i) / 16.0, 0.27 * k))
        .collect();
    t.taper(&hoop, 0.075 * k, 0.075 * k, RING);
    t.dot(c, 0.17 * k, RING);
}

/// The dummy on its own, seen from the side: its teat to the right, its shield, its ring.
fn dummy(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let hoop: Vec<P> = (0..=16)
        .map(|i| polar((-0.52, 0.0), TAU * f64::from(i) / 16.0, 0.32))
        .collect();
    t.taper(&hoop, 0.09, 0.09, RING);
    t.taper(&[(0.1, 0.0), (0.42, 0.0)], 0.16, 0.13, TEAT)
        .dot((0.6, 0.0), 0.24, TEAT);
    t.oval((0.0, 0.0), 0.17, 0.6, PINK).oval((-0.18, 0.0), 0.12, 0.2, RING);
    fx.tool(t);
}

// ---- Here comes the plane

/// What is on the spoon: it is another thing every time, and so is what becomes of the enemy.
#[derive(Clone, Copy, PartialEq)]
enum Load {
    /// Mashed peas: SPLAT, and the bib comes too late.
    Peas,
    /// A whole broccoli: it is planted on the enemy's head, and grows.
    Broccoli,
    /// Not the spoon but the whole bowl: it is on the enemy's head upside down, and as it is lifted off there is a haircut.
    Noodles,
}

/// What this turn has on the spoon: one after the other.
fn load(s: &Strike) -> Load {
    [Load::Peas, Load::Broccoli, Load::Noodles][s.nth % 3]
}

/// The baby's dish, its shade and the band round it; tomato sauce; a meatball, its shade and its light.
const DISH: Col = hex(0xfffaf0);
const DISH_LO: Col = hex(0xc9d6e8);
const BAND: Col = hex(0x2f86e8);
const SAUCE: Col = hex(0xf0602a);
const MEAT: [Col; 3] = [hex(0xa45a2e), hex(0x6e3318), hex(0xdd9a62)];

impl Load {
    /// Its colour, its dark, its light one.
    fn cols(self) -> [Col; 3] {
        match self {
            Load::Peas => [hex(0x7ccb2e), hex(0x3f8a1c), hex(0xc4f06c)],
            Load::Broccoli => [hex(0x4cae3a), hex(0x1f6b2c), hex(0x9fdc62)],
            Load::Noodles => [hex(0xffe39a), hex(0xcf9a3e), hex(0xfff7d2)],
        }
    }

    /// What its wings are painted.
    fn wing(self) -> Col {
        match self {
            Load::Peas => hex(0xee3b3b),
            Load::Broccoli => hex(0xffc928),
            Load::Noodles => hex(0x2f86e8),
        }
    }
}

/// The spoon as an aeroplane, seen from above: its middle at `at`, its nose along `way`.
struct Spoon {
    at: P3,
    way: f64,
    /// How far it leans into a bend: 1 level, 0 on its edge.
    level: f64,
    /// How far its tail stands up: 1 flat, 0 straight up.
    long: f64,
    load: Load,
    /// How much is on it, 0 to 1; how much of its wings, and whether its propeller turns.
    full: f64,
    wings: f64,
    t: f64,
    k: f64,
}

/// How far its nose is from its middle.
const NOSE: f64 = 2.0;

impl Spoon {
    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        let red = self.load.wing();
        let mut t = Tool::new(
            Place::along(self.at, self.way).scaled(self.k * self.long.max(0.2), self.k * self.level.max(0.2)),
        );
        // the tail, the handle, the wings
        t.taper(&[(-2.2, 0.0), (0.4, 0.0)], 0.17, 0.13, SPOON).metal();
        if self.wings > 0.05 {
            for d in [-1.0, 1.0] {
                let y = |v: f64| d * v * self.wings;
                t.slab(
                    &[
                        (-1.95, y(0.08)),
                        (-1.5, y(0.08)),
                        (-1.62, y(0.72)),
                        (-1.82, y(0.86)),
                        (-2.08, y(0.72)),
                    ],
                    red,
                );
                t.slab(
                    &[
                        (-0.62, y(0.06)),
                        (0.42, y(0.06)),
                        (0.36, y(1.5)),
                        (0.12, y(1.92)),
                        (-0.32, y(1.92)),
                        (-0.54, y(1.6)),
                    ],
                    red,
                );
                t.dot((-0.08, y(1.3)), 0.27 * self.wings, WHITE).flat();
                t.dot((-0.08, y(1.3)), 0.13 * self.wings, red).flat();
            }
            t.taper(&[(-2.2, 0.0), (0.5, 0.0)], 0.17, 0.13, SPOON).metal();
        }
        // the bowl, and what is in it
        if self.load == Load::Noodles {
            t.dot((0.98, 0.0), 1.04, DISH);
            t.dot((0.98, 0.0), 0.9, BAND).flat();
            t.dot((0.98, 0.0), 0.8, DISH_LO).flat();
            heap(&mut t, (0.98, 0.0), self.load, self.full);
        } else {
            t.oval((1.1, 0.0), 0.9, 0.66, SPOON).metal();
            t.oval((1.1, 0.0), 0.7, 0.47, SPOON_LO).flat();
            heap(&mut t, (1.1, 0.0), self.load, self.full);
        }
        if self.wings > 0.5 {
            // the propeller, a blur with two blades in it
            let turn = sin(38.0 * self.t);
            t.oval((NOSE + 0.08, 0.0), 0.12, 0.92, hex(0xe8eef6)).flat().glass(0.35);
            t.slab(
                &[
                    (NOSE - 0.02, 0.92 * turn),
                    (NOSE + 0.2, 0.86 * turn),
                    (NOSE + 0.2, -0.86 * turn),
                    (NOSE - 0.02, -0.92 * turn),
                ],
                hex(0x6b4a2e),
            );
            t.dot((NOSE + 0.02, 0.0), 0.17, red);
        }
        fx.tool(t);
    }
}

/// What the spoon carries, heaped round `c`, `k` of it.
fn heap(t: &mut Tool, c: P, load: Load, k: f64) {
    if k < 0.05 {
        return;
    }
    let [col, lo, hi] = load.cols();
    let q = |x: f64, y: f64| (c.0 + k * x, c.1 + k * y);
    match load {
        Load::Peas => {
            for (x, y, r) in [
                (-0.38, 0.05, 0.36),
                (0.36, -0.02, 0.38),
                (0.0, 0.2, 0.4),
                (0.0, -0.2, 0.38),
            ] {
                t.dot(q(x, y), r * k, col);
            }
            t.oval(q(0.0, 0.0), 0.46 * k, 0.3 * k, col).flat();
            for (x, y) in [(-0.3, 0.16), (0.22, 0.22), (0.34, -0.14), (-0.08, -0.18)] {
                t.dot(q(x, y), 0.13 * k, lo)
                    .flat()
                    .dot(q(x - 0.03, y + 0.04), 0.08 * k, hi)
                    .flat();
            }
        }
        Load::Broccoli => {
            t.taper(&[q(-0.75, 0.0), q(0.0, 0.0)], 0.2 * k, 0.26 * k, hi);
            for (x, y, r) in [
                (0.1, 0.46, 0.34),
                (0.1, -0.46, 0.34),
                (0.52, 0.3, 0.36),
                (0.52, -0.3, 0.36),
                (0.74, 0.0, 0.34),
                (0.3, 0.0, 0.42),
            ] {
                t.dot(q(x, y), r * k, lo)
                    .dot(q(x - 0.03, y + 0.05), 0.72 * r * k, col)
                    .flat();
            }
            for (x, y) in [(0.2, 0.14), (0.56, 0.24), (0.5, -0.2), (0.12, -0.36)] {
                t.dot(q(x, y), 0.09 * k, hi).flat();
            }
        }
        Load::Noodles => {
            // a nest of them, the sauce in the middle, and one meatball on top of it all
            t.dot(c, 0.74 * k, col).flat();
            for (r, a, long, tone) in [
                (0.62, 0.3, 4.6, lo),
                (0.5, 2.2, 4.4, hi),
                (0.38, 4.0, 4.8, lo),
                (0.66, 3.6, 2.4, hi),
            ] {
                let strand: Vec<P> = (0..=14)
                    .map(|i| {
                        polar(
                            c,
                            a + long * f64::from(i) / 14.0,
                            r * k * (1.0 + 0.07 * sin(1.7 * f64::from(i))),
                        )
                    })
                    .collect();
                t.taper(&strand, 0.05 * k, 0.05 * k, tone).flat();
            }
            let blot: Vec<P> = (0..10)
                .map(|i| polar(c, TAU * f64::from(i) / 10.0, k * if i % 2 == 0 { 0.5 } else { 0.36 }))
                .collect();
            t.slab(&smooth(&[blot.clone(), vec![blot[0]]].concat(), 2), SAUCE)
                .flat();
            meatball_in(t, c, 0.31 * k);
        }
    }
}

/// A meatball round `c`, `r` big: lumpy, a cap of sauce on top of it.
fn meatball_in(t: &mut Tool, c: P, r: f64) {
    let [col, lo, hi] = MEAT;
    let q = |x: f64, y: f64| (c.0 + r * x, c.1 + r * y);
    for i in 0..7u32 {
        t.dot(polar(c, TAU * f64::from(i) / 7.0 + 0.3, 0.72 * r), 0.36 * r, col);
    }
    t.dot(c, 0.86 * r, col).flat();
    for (x, y, k) in [
        (0.42, -0.42, 0.13),
        (-0.4, -0.5, 0.12),
        (0.02, -0.72, 0.1),
        (0.72, -0.05, 0.1),
    ] {
        t.dot(q(x, y), k * r, lo).flat();
    }
    t.oval(q(-0.55, -0.12), 0.16 * r, 0.12 * r, hi).flat();
    t.slab(
        &smooth(
            &[
                q(-0.72, 0.66),
                q(-0.5, 0.36),
                q(-0.24, 0.56),
                q(0.04, 0.16),
                q(0.32, 0.54),
                q(0.56, 0.34),
                q(0.74, 0.66),
                q(0.38, 1.0),
                q(-0.38, 1.0),
                q(-0.72, 0.66),
            ],
            3,
        ),
        SAUCE,
    )
    .flat();
}

/// How the spoon flies on the beat `b`, where it bounces off the dummy on the beat `leaves`: a round over the baby, in for
/// its mouth, and off along the shot's way, the corner at the page's edge flown as a bend. Where it is, how high, which
/// way, and how level.
fn flown(s: &Strike, shot: &Shot, (b, leaves): (f64, f64), d: f64) -> (P, f64, f64, f64) {
    let nose_at = (s.me.0 + d, s.me.1 + 0.38);
    let stop = (nose_at.0 + (NOSE + 0.1) * d, nose_at.1);
    if b < leaves {
        // down out of the lamp's light, round the baby, and in for its mouth
        let q = |x: f64, y: f64| (s.me.0 + x * d, s.me.1 + y);
        let pts = smooth(
            &[
                q(-4.6, 1.6),
                q(-3.6, -1.8),
                q(-1.0, -3.4),
                q(2.4, -3.3),
                q(5.0, -1.6),
                q(5.2, 0.2),
                stop,
            ],
            8,
        );
        let u = seg(b, -4.05, leaves);
        let (p, way) = along_path(&pts, lerp(u, eio(u), 0.4));
        return (
            p,
            MID + 0.6 + 4.5 * (1.0 - eo(u)),
            way,
            0.72 + 0.28 * eio(seg(u, 0.75, 1.0)),
        );
    }
    // (what is drawn is its middle: its nose flies the shot's way and is there on the one)
    let even = seg(b, leaves, 0.0);
    let u = lerp(even, ei(even), 0.35);
    let soft = 0.13 * bump(u).min(0.8);
    let mean = |u: f64| {
        let (a, b, c) = (shot.at(u - soft).0, shot.at(u).0, shot.at(u + soft).0);
        ((a.0 + b.0 + c.0) / 3.0, (a.1 + b.1 + c.1) / 3.0)
    };
    let (p, q) = (mean((u - 0.03).max(0.0)), mean((u + 0.03).min(1.0)));
    let way = angle(p, q);
    let from = if d > 0.0 { PI } else { 0.0 };
    let turned = eio(seg(even, 0.0, 0.24));
    let way_now = turn(from, way, turned);
    let nose = mean(u);
    let mid = off(nose, way_now, -NOSE, 0.0);
    let mid = along(stop, mid, eio(seg(even, 0.0, 0.55)));
    // the sharper its way bends, the more it leans
    let (w0, w1) = (angle(mean((u - 0.1).max(0.0)), p), angle(q, mean((u + 0.1).min(1.0))));
    let bend = (w1 - w0 + PI).rem_euclid(TAU) - PI;
    let level = 1.0 - 0.6 * (bend.abs() / 0.9).min(1.0) * bump(even);
    (mid, MID + 0.6 + 2.2 * bump(even), way_now, level)
}

fn plane(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let d = s.dir();
    let load = load(s);
    let [col, ..] = load.cols();
    // the baby: no, no, no; and afterwards it is very pleased with itself
    let no = sin(TAU * 1.5 * (s.b + 3.2)) * bump(s.on(-3.2, -2.1));
    let doink = fade(s.since(-2.5), 0.25);
    let glee = if s.b > 0.4 {
        bump((s.b).fract()) * (1.0 - s.on(3.0, 3.8))
    } else {
        0.0
    };
    let mut b = Baby::good(s);
    b.pose = Pose {
        off: (0.16 * no - 0.22 * d * doink, -0.18 * glee),
        roll: 17.0 * no,
        lift: 0.9 * glee,
        squash: -0.2 * doink,
        ..Pose::REST
    };
    baby(fx, s, &b);
    if s.age < 0.0 {
        let leaves = s.b - shot.gone / s.beat;
        let (p, h, way, level) = flown(s, shot, (s.b, leaves), d);
        // it putters: a little cloud behind it, every so often
        for i in 0..5u32 {
            let ago = (s.b * 4.0).rem_euclid(1.0) / 4.0 + f64::from(i) * 0.25;
            if s.b - ago < -3.9 {
                continue;
            }
            let (q, _, w, _) = flown(s, shot, (s.b - ago, leaves), d);
            fx.puff(
                up(off(q, w, -2.2, 0.0), MID - 0.2),
                0.42,
                hex(0xe6e2e8),
                seg(ago, 0.0, 1.25),
                s.seed + u64::from(i),
            );
        }
        Spoon {
            at: up(p, h),
            way,
            level,
            long: 1.0,
            load,
            full: 1.0,
            wings: 1.0,
            t: s.t,
            k: pop(s.on(-4.1, -3.8)),
        }
        .draw(fx);
        fx.pool(p, 2.4, col, 0.25);
        return;
    }
    fed(fx, s, shot, load, d);
}

/// SPLAT, and what comes after: the wings come off, and the enemy has it: on its face, or on its head.
fn fed(fx: &mut Fx, s: &Strike, shot: &Shot, load: Load, d: f64) {
    let [col, lo, _] = load.cols();
    let (touch, way) = shot.at(1.0);
    let hit = s.blows.first().filter(|b| b.age >= 0.0);
    let c = hit.map_or(touch, |b| b.at);
    if load == Load::Broccoli {
        fx.chips(up(touch, MID + 0.4), Some(way), s.now, 0.7, 9, 6.0, col, s.seed);
        fx.chips(up(touch, MID + 0.4), None, s.now, 0.8, 7, 5.0, lo, s.seed + 1);
    } else {
        let wet = if load == Load::Noodles { SAUCE } else { col };
        fx.crown(up(touch, MID - 0.3), 2.5, seg(s.now, 0.0, 0.85), wet, s.seed);
    }
    match hit {
        Some(b) if b.shielded => {}
        Some(b) => match load {
            Load::Peas if b.popped => {
                // nobody there any more: the bib comes all the same, and lies on the bare mat
                let on = pop(s.on(0.6, 0.9)) * (1.0 - ei(s.on(3.3, 3.7)));
                let falls = 1.0 - eo(s.on(0.5, 1.4));
                let sways = 0.5 * sin(9.0 * falls) * falls;
                bib(
                    fx,
                    up((c.0 + 1.2 * sways, c.1 - 0.3 - 2.4 * falls), LOW + 3.0 * falls),
                    sways,
                    on,
                    load,
                );
            }
            Load::Peas => smeared(fx, s, b, load, d),
            Load::Broccoli => planted(fx, s, b, touch, 1.0),
            Load::Noodles => bowl_cut(fx, s, b, touch, d),
        },
        None => {}
    }
    // the spoon: its tail goes up, it stands on its nose, falls over beside the ball and lies there
    let tips = eo(seg(s.age, 0.0, 0.16));
    let falls = eio(s.on(0.35, 0.95));
    let gone = 1.0 - ei(s.on(3.3, 3.7));
    let lies = (c.0 - 2.3 * d, c.1 + 1.9);
    let nose = off(touch, way, -0.1, 0.0);
    let stood = off(nose, way, -NOSE * lerp(1.0, 0.42, tips), 0.0);
    let bounce = 0.5 * bump(s.on(0.95, 1.25));
    let at = up(
        along(stood, lies, falls),
        MID + 0.5 - 1.0 * falls + 2.0 * bump(falls) + bounce,
    );
    let turned = turn(way, if d > 0.0 { 0.35 } else { PI - 0.35 }, falls);
    if load == Load::Noodles && s.age > 0.0 {
        // (the bowl is on the enemy's head: what is left is the fork that stuck in it)
        fork(fx, at, turned, gone);
    } else {
        Spoon {
            at,
            way: turned,
            level: 1.0,
            long: lerp(lerp(1.0, 0.42, tips), 1.0, falls),
            load,
            full: 1.0 - eo(seg(s.age, 0.0, 0.1)),
            wings: if s.age > 0.0 { 0.0 } else { 1.0 },
            t: s.t,
            k: gone,
        }
        .draw(fx);
    }
    // the wings and the propeller go their own ways
    if s.age > 0.0 {
        for side in [-1.0, 1.0] {
            let u = s.on(0.0, 1.5);
            let p = off(
                off(touch, way, -1.6, 1.0 * side),
                way + PI + side * 0.9,
                3.4 * eo(u),
                0.0,
            );
            let mut t = Tool::new(
                Place::facing(up(p, LOW + 3.4 * bump(u)), way + side * (0.4 + 9.0 * eo(u))).scaled(gone, gone),
            );
            t.slab(
                &[
                    (-0.5, -0.9),
                    (0.5, -0.9),
                    (0.46, 0.5),
                    (0.22, 0.95),
                    (-0.22, 0.95),
                    (-0.42, 0.6),
                ],
                load.wing(),
            );
            t.dot((0.02, 0.35), 0.27, WHITE)
                .flat()
                .dot((0.02, 0.35), 0.13, load.wing())
                .flat();
            fx.tool(t);
        }
        let u = s.on(0.0, 1.8);
        let p = (touch.0 + 1.6 * d * u, touch.1 - 3.4 * eo(u));
        let mut t = Tool::new(Place::facing(up(p, MID + 4.0 * bump(u)), 30.0 * u * d).scaled(1.0 - ei(u), 1.0 - ei(u)));
        t.oval((0.0, 0.5), 0.15, 0.5, hex(0x6b4a2e))
            .oval((0.0, -0.5), 0.15, 0.5, hex(0x6b4a2e))
            .dot((0.0, 0.0), 0.18, load.wing());
        fx.tool(t);
    }
    // what the enemy did not catch flies on to the one behind it: a glob, a floret, the meatball
    for shot in s.shots.iter().skip(1) {
        // (from the far side of the ball on: it does not cover it)
        if shot.flies() && shot.u * dist(shot.at(0.0).0, shot.at(1.0).0) > 1.5 {
            let (p, w) = shot.at(shot.u);
            let at = up(p, MID + 0.8 + 1.4 * bump(shot.u));
            match load {
                Load::Peas => glob(fx, at, w, 0.62, load, s.t),
                Load::Broccoli => {
                    let mut t = Tool::new(Place::facing(at, 14.0 * shot.gone * d));
                    tree_in(&mut t, (0.0, -0.6), 0.62);
                    fx.tool(t);
                }
                Load::Noodles => {
                    let mut t = Tool::new(Place::facing(at, 16.0 * shot.gone * d));
                    meatball_in(&mut t, (0.0, 0.0), 0.62);
                    fx.tool(t);
                }
            }
        }
        let on = shot.at(1.0).0;
        let next = (s.blows.iter()).find(|b| b.slot > 0 && b.age >= 0.0 && dist(b.at, on) < 1.8);
        if let (true, Some(b)) = (shot.age >= 0.0, next) {
            if load == Load::Broccoli {
                fx.chips(up(on, MID + 0.4), None, b.now, 0.6, 8, 5.0, col, s.seed + 5);
            } else {
                let wet = if load == Load::Noodles { SAUCE } else { col };
                fx.crown(up(on, MID - 0.3), 1.7, seg(b.now, 0.0, 0.7), wet, s.seed + 5);
            }
            if b.shielded {
                continue;
            }
            match load {
                Load::Peas if b.popped => {}
                Load::Peas => smeared(fx, s, b, load, 0.0),
                Load::Broccoli => planted(fx, s, b, on, 0.56),
                Load::Noodles => {
                    // it bounces off its head, and sits down on it
                    let u = seg(b.age, 0.0, 0.45);
                    let sits = (b.at.0, b.at.1 - if b.popped { 0.0 } else { 1.02 });
                    let p = along(on, sits, eo(u));
                    let k = 1.0 - ei(s.on(3.3, 3.7));
                    let mut t = Tool::new(
                        Place::facing(
                            up((p.0, p.1 - 1.4 * bump(u)), MID + 0.3 + 1.6 * bump(u)),
                            7.0 * d * eo(u) + 0.12 * sin(TAU * s.b) * u,
                        )
                        .scaled(k, k),
                    );
                    meatball_in(&mut t, (0.0, 0.0), 0.6);
                    fx.tool(t);
                }
            }
        }
    }
}

/// The fork that stuck in the noodles: its middle at `at`, its tines along `way`.
fn fork(fx: &mut Fx, at: P3, way: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.taper(&[(-2.0, 0.0), (0.5, 0.0)], 0.2, 0.12, BAND);
    t.slab(
        &[
            (0.4, -0.16),
            (0.8, -0.42),
            (1.1, -0.42),
            (1.1, 0.42),
            (0.8, 0.42),
            (0.4, 0.16),
        ],
        SPOON,
    )
    .metal();
    for y in [-0.33, 0.0, 0.33] {
        t.rod((1.0, y), (1.8, y), 0.09, SPOON);
    }
    fx.tool(t);
}

/// A broccoli that stands on `c`, `k` big: about 2 balls high and as wide.
fn tree_in(t: &mut Tool, c: P, k: f64) {
    let [col, lo, hi] = Load::Broccoli.cols();
    let q = |x: f64, y: f64| (c.0 + k * x, c.1 + k * y);
    // the stalk, and two boughs
    t.taper(&[q(0.0, -0.1), q(0.0, 0.9)], 0.34 * k, 0.3 * k, hi);
    for d in [-1.0, 1.0] {
        t.taper(&[q(0.0, 0.5), q(0.62 * d, 1.0)], 0.2 * k, 0.17 * k, hi);
    }
    // the crown: dark curls behind, lighter ones on top of them
    for (x, y, r) in [
        (-0.95, 1.12, 0.46),
        (0.95, 1.12, 0.46),
        (-0.62, 1.66, 0.5),
        (0.62, 1.66, 0.5),
        (0.0, 1.98, 0.5),
        (-0.4, 1.2, 0.46),
        (0.4, 1.2, 0.46),
        (0.0, 1.5, 0.52),
    ] {
        t.dot(q(x, y), r * k, lo)
            .dot(q(x - 0.05, y + 0.07), 0.76 * r * k, col)
            .flat();
    }
    for (x, y) in [
        (-0.98, 1.24),
        (-0.66, 1.82),
        (0.0, 2.14),
        (0.56, 1.8),
        (0.88, 1.24),
        (-0.1, 1.6),
    ] {
        t.dot(q(x, y), 0.1 * k, hi).flat();
    }
}

/// The broccoli on the ball that `b` hit: from where it touched, `from`, it goes to the top of its head, takes root there
/// and grows, `big` of it; and it nods with the beat. Of a ball that is gone it stands on the mat, a tree.
fn planted(fx: &mut Fx, s: &Strike, b: &Blow, from: P, big: f64) {
    let gone = 1.0 - ei(s.on(3.3, 3.7));
    if gone < 0.05 {
        return;
    }
    let u = eo(seg(b.age, 0.0, 0.2));
    let beats = b.age / s.beat;
    let grows = lerp(0.62, 1.0, pop(seg(beats, 0.7, 1.05)));
    let nod = if beats > 1.3 {
        ring(s.since(s.b.floor()), 1.6, 0.8 * s.beat)
    } else {
        0.0
    };
    let head = if b.popped {
        (b.at.0, b.at.1 + 0.75)
    } else {
        // (askew to the shooter's side: the number stands on the other)
        (b.at.0 - 0.26 * s.dir(), b.at.1 - 0.84)
    };
    let lean = if b.popped { 0.0 } else { -0.26 * s.dir() };
    let p = along(from, head, u);
    let lands = ring(b.age - 0.2, 2.5, 0.6) * f64::from(u8::from(b.age > 0.2));
    let k = big * grows * gone;
    let roll = lerp(-2.6 * s.dir(), lean, u) + 0.2 * lands + 0.17 * nod;
    let mut t =
        Tool::new(Place::facing(up(p, MID + 0.2 + 2.0 * bump(u)), roll).scaled(1.0 - 0.06 * nod, 1.0 + 0.1 * nod));
    tree_in(&mut t, (0.0, 0.0), k);
    fx.tool(t);
    if !b.popped {
        fx.pose(
            b.ball,
            Pose {
                squash: -0.1 * fade(s.since(s.b.floor()), 0.25) * f64::from(u8::from(beats > 0.9)) * gone,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// The bowl upside down on the ball that `b` hit, the noodles down to its ears. Then the bowl is lifted off: it is a haircut.
fn bowl_cut(fx: &mut Fx, s: &Strike, b: &Blow, from: P, d: f64) {
    let gone = 1.0 - ei(s.on(3.3, 3.7));
    if gone < 0.05 || b.age <= 0.0 {
        return;
    }
    let [col, lo, hi] = Load::Noodles.cols();
    let u = eo(seg(b.age, 0.0, 0.2));
    let wob = ring((b.age - 0.2).max(0.0), 3.0, 0.7) * f64::from(u8::from(b.age > 0.2));
    let h = MID + 0.25;
    let hair = !b.popped;
    if hair && u > 0.4 {
        let mut t = Tool::new(Place::facing(up(b.at, h), 0.1 * wob).scaled(gone, gone));
        // the back of the head, then the strands, all from its crown: down to the ears at the sides, a straight fringe over
        // the brow
        let cap: Vec<P> = (0..=16)
            .map(|i| polar((0.0, 0.0), lerp(-0.25, PI + 0.25, f64::from(i) / 16.0), 1.27))
            .chain([(-0.98, 0.1), (-0.8, 0.36), (0.0, 0.46), (0.8, 0.36), (0.98, 0.1)])
            .collect();
        t.slab(&cap, col);
        const N: u32 = 17;
        for i in 0..N {
            // (from both sides to the middle: the fringe lies on top)
            let v = (1.0 - f64::from(i / 2) / 8.0) * if i % 2 == 0 { 1.0 } else { -1.0 };
            let ear = v.abs() > 0.74;
            let end = (
                1.2 * v,
                if ear {
                    -0.62 - 0.12 * f64::from(i % 3)
                } else {
                    0.3 + 0.05 * f64::from(i % 3)
                },
            );
            let swing = (0.14 * wob * d * f64::from(u8::from(ear)), 0.0);
            let strand = curve((0.1 * v, 1.24), (1.36 * v, 1.16), (end.0 + swing.0, end.1), 8);
            t.taper(&strand, 0.07, 0.085, [hi, col, lo][(i / 2 % 3) as usize]);
        }
        fx.tool(t);
    }
    // the bowl: over the ball in one turn, and later up, off, and down beside it
    let lifts = if b.popped { 0.0 } else { s.on(1.5, 2.35) };
    let on = (b.at.0, b.at.1 - if b.popped { -0.55 } else { 0.62 });
    let beside = (b.at.0 - 2.5 * d, b.at.1 - 1.3);
    let p = along(along(from, on, u), beside, eio(seg(lifts, 0.25, 1.0)));
    let rise = 1.3 * bump(lifts);
    let roll = -d * PI * (1.0 - u) + 0.16 * wob - d * PI * eio(seg(lifts, 0.35, 1.0));
    let lands = 0.3 * bump(s.on(2.35, 2.6)) * f64::from(u8::from(lifts > 0.0));
    let mut t = Tool::new(
        Place::facing(
            up((p.0, p.1 - rise - lands), h + 0.3 + 1.6 * bump(u) + 2.0 * bump(lifts)),
            roll,
        )
        .scaled(gone, gone),
    );
    // seen from the side, its foot up
    t.slab(
        &smooth(
            &[
                (-1.36, -0.08),
                (-1.28, 0.38),
                (-0.98, 0.86),
                (-0.52, 1.12),
                (0.52, 1.12),
                (0.98, 0.86),
                (1.28, 0.38),
                (1.36, -0.08),
                (-1.36, -0.08),
            ],
            2,
        ),
        DISH,
    );
    t.slab(&[(-1.29, 0.3), (1.29, 0.3), (1.12, 0.62), (-1.12, 0.62)], BAND)
        .flat();
    t.bar(-0.55, 1.05, 0.55, 1.28, DISH_LO);
    t.bar(-1.42, -0.16, 1.42, 0.06, DISH);
    fx.tool(t);
}

/// A lump of it in the air.
fn glob(fx: &mut Fx, at: P3, way: f64, r: f64, load: Load, t: f64) {
    let [col, lo, hi] = load.cols();
    let mut g = Tool::new(Place::along(at, way));
    let w = 0.1 * sin(30.0 * t);
    g.taper(&[(-2.2 * r, 0.0), (0.0, 0.0)], 0.3 * r, (1.0 + w) * r, col);
    g.dot((0.15 * r, 0.25 * r), 0.3 * r, hi)
        .flat()
        .dot((-0.4 * r, -0.2 * r), 0.24 * r, lo)
        .flat();
    fx.tool(g);
}

/// The mash on the ball that `b` hit, running down it slowly, and, where `side_` is not 0, the bib that comes too late.
fn smeared(fx: &mut Fx, s: &Strike, b: &Blow, load: Load, side_: f64) {
    let [col, lo, hi] = load.cols();
    let k = 1.0 - ei(seg(b.age, 3.2 * s.beat, 3.7 * s.beat));
    if k < 0.05 {
        return;
    }
    let side = b.way + PI;
    let runs = eo(seg(b.age, 0.0, 2.6 * s.beat));
    let mut t = Tool::new(Place::facing(up(b.at, MID + 0.15), 0.0));
    let c = (0.62 * cos(side), -0.62 * sin(side));
    let edge: Vec<P> = (0..18u64)
        .map(|i| {
            let a = TAU * i as f64 / 18.0;
            let r = 0.5 + 0.2 * rnd(s.seed, i) + if i % 3 == 0 { 0.16 } else { 0.0 };
            let p = polar(c, a, r * k);
            // what hangs lowest runs down
            (
                p.0,
                p.1 - if i % 3 == 0 && sin(a) < 0.2 {
                    0.55 * runs * rnd(s.seed, 30 + i)
                } else {
                    0.0
                },
            )
        })
        .map(|p| {
            let far = dist((0.0, 0.0), p);
            if far > 1.12 {
                (p.0 * 1.12 / far, p.1 * 1.12 / far)
            } else {
                p
            }
        })
        .collect();
    t.slab(&smooth(&[edge.clone(), vec![edge[0]]].concat(), 2), col);
    for i in 0..4u64 {
        let p = polar(c, TAU * rnd(s.seed, 50 + i), 0.32 * k);
        t.dot(p, 0.13 * k, lo)
            .flat()
            .dot((p.0 - 0.03, p.1 + 0.04), 0.075 * k, hi)
            .flat();
    }
    fx.tool(t);
    if side_ != 0.0 {
        let falls = 1.0 - eo(s.on(0.8, 1.1));
        let on = pop(s.on(1.0, 1.3)) * (1.0 - ei(s.on(3.3, 3.7)));
        let roll = 0.12 * side_ * ring(s.since(1.1), 3.0, 0.7);
        bib(
            fx,
            up((b.at.0, b.at.1 - 2.0 * falls), MID + 0.3 + 3.0 * falls),
            roll,
            on,
            load,
        );
    }
}

/// The bib round a ball's neck, the ball's middle at `at`: a scalloped hem, and a star on it.
fn bib(fx: &mut Fx, at: P3, roll: f64, k: f64, load: Load) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    for i in 0..9u32 {
        let a = PI + PI * f64::from(i) / 8.0;
        t.dot((0.74 * cos(a), -0.12 + 0.82 * sin(a)), 0.17, PINK);
    }
    let shape: Vec<P> = (0..=16)
        .map(|i| PI + PI * f64::from(i) / 16.0)
        .map(|a| (0.74 * cos(a), -0.12 + 0.82 * sin(a)))
        .chain([(0.74, 0.12), (0.4, -0.06), (0.0, -0.13), (-0.4, -0.06), (-0.74, 0.12)])
        .collect();
    t.slab(&shape, WHITE);
    let star: Vec<P> = (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { 0.34 } else { 0.15 };
            polar((0.0, -0.5), PI / 2.0 + TAU * f64::from(i) / 10.0, r)
        })
        .collect();
    t.slab(&star, load.wing()).flat();
    fx.tool(t);
}

// ---- SHAPE NOTES

/// The toy: how far apart its three holes are, how long and how wide its board is on each side of the middle one, and
/// how wide the square hole is on each side of its own middle.
const APART: f64 = 3.0;
const BOARD: P = (4.7, 1.85);
const SQUARE: f64 = 0.79;
/// Its board, the edge of it, the paint round its holes, the dark in them.
const TOY: Col = hex(0x2fa3e6);
const TOY_LO: Col = hex(0x1c6db0);
const PAINT: [Col; 3] = [hex(0x4cc24a), hex(0xff5a4e), hex(0xffd23c)];
const DARK: Col = hex(0x24163a);
/// When it goes in at the square hole, when it jumps out of the toy, still square, and when it is round again.
const IN: f64 = 2.0;
const OUT: f64 = 2.9;
const ROUND: f64 = 4.05;

/// The square hole's yellow edge round a ball at `at` that has gone in: all one sees of the ball is square.
fn squared(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let (e, f) = (SQUARE, 1.22);
    for i in 0..4 {
        let q = |x: f64, y: f64| match i {
            0 => (x, y),
            1 => (y, -x),
            2 => (-x, -y),
            _ => (-y, x),
        };
        t.slab(&[q(-f, f), q(f, f), q(e, e), q(-e, e)], PAINT[2]);
    }
    fx.tool(t);
}

/// The outline of the toy's hole `i` round its middle, `r` of its size: a triangle, a star, a square.
fn hole(i: usize, r: f64) -> Vec<P> {
    let corners = |n: u32, far: &dyn Fn(u32) -> f64, from: f64| -> Vec<P> {
        (0..n)
            .map(|j| polar((0.0, 0.0), from + TAU * f64::from(j) / f64::from(n), far(j)))
            .collect()
    };
    match i {
        0 => corners(3, &|_| 1.62 * r, PI / 2.0),
        1 => corners(10, &|j| if j % 2 == 0 { 1.62 * r } else { 0.86 * r }, PI / 2.0),
        _ => corners(4, &|_| SQUARE * std::f64::consts::SQRT_2 * r, PI / 4.0),
    }
}

/// The toy's board at the height `h` with the hole `under` at `at`. Where `open`, its square hole is cut out: what lies
/// under it looks out of it.
fn toy(fx: &mut Fx, at: P, h: f64, under: f64, d: f64, (roll, k): (f64, f64), open: bool) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(k * d, k));
    let x0 = -under * APART + APART;
    let (w, y) = BOARD;
    let cut = APART + x0;
    if open {
        // the board without the square under the ball: left of it, right of it, and four pieces round it
        let e = SQUARE;
        let f = 1.35;
        t.slab(
            &[
                (x0 - w + 0.4, -y),
                (cut - f, -y),
                (cut - f, y),
                (x0 - w + 0.4, y),
                (x0 - w, y - 0.4),
                (x0 - w, 0.4 - y),
            ],
            TOY,
        );
        t.slab(
            &[
                (cut + f, -y),
                (x0 + w - 0.4, -y),
                (x0 + w, 0.4 - y),
                (x0 + w, y - 0.4),
                (x0 + w - 0.4, y),
                (cut + f, y),
            ],
            TOY,
        );
        for turn in 0..4 {
            let q = |x: f64, y: f64| {
                let (x, y) = match turn {
                    0 => (x, y),
                    1 => (y, -x),
                    2 => (-x, -y),
                    _ => (-y, x),
                };
                (cut + x, y)
            };
            let far = if turn % 2 == 0 { y } else { f };
            let side = if turn % 2 == 0 { f } else { y };
            t.slab(&[q(-side, far), q(side, far), q(e, e), q(-e, e)], TOY).flat();
            t.slab(
                &[q(-e - 0.27, e + 0.27), q(e + 0.27, e + 0.27), q(e, e), q(-e, e)],
                PAINT[2],
            );
        }
    } else {
        t.slab(
            &[
                (x0 - w + 0.4, -y),
                (x0 + w - 0.4, -y),
                (x0 + w, 0.4 - y),
                (x0 + w, y - 0.4),
                (x0 + w - 0.4, y),
                (x0 - w + 0.4, y),
                (x0 - w, y - 0.4),
                (x0 - w, 0.4 - y),
            ],
            TOY,
        );
    }
    t.bar(x0 - w + 0.35, 0.16 - y, x0 + w - 0.35, 0.34 - y, TOY_LO).flat();
    for (i, &paint) in PAINT.iter().enumerate() {
        if open && i == 2 {
            continue;
        }
        let c = (x0 + APART * (i as f64 - 1.0), 0.0);
        let shape = |r: f64| -> Vec<P> { hole(i, r).into_iter().map(|p| (c.0 + p.0, c.1 + p.1)).collect() };
        t.slab(&shape(if i == 2 { 1.34 } else { 1.22 }), paint).flat();
        t.slab(&shape(1.0), DARK).flat();
    }
    fx.tool(t);
}

/// The toy hammer: the middle of its head at `at`, its handle toward the shooter, turned by `roll` (up and back below 0).
fn hammer(fx: &mut Fx, at: P3, d: f64, roll: f64, k: f64, press: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, (roll - LEAN) * d).scaled(k * d, k));
    t.taper(&[(-4.1, 0.0), (0.0, 0.0)], 0.2, 0.17, hex(0xffd23c));
    t.taper(&[(-4.2, 0.0), (-3.1, 0.0)], 0.27, 0.24, PINK);
    // its head: a bellows that squeaks between two caps
    let y = 1.0 - 0.42 * press;
    let wide = 0.72 + 0.16 * press;
    t.slab(&[(-wide, -y), (wide, -y), (wide, y), (-wide, y)], hex(0xf23c3c));
    for i in 0..3 {
        let v = lerp(-0.45, 0.45, f64::from(i) / 2.0) * y;
        t.bar(-wide, v - 0.07, wide, v + 0.07, hex(0xa81c2c)).flat();
    }
    for e in [-1.0, 1.0] {
        t.slab(
            &[
                (-0.92, e * y),
                (0.92, e * y),
                (0.92, e * (y + 0.24)),
                (0.74, e * (y + 0.42)),
                (-0.74, e * (y + 0.42)),
                (-0.92, e * (y + 0.24)),
            ],
            hex(0xffd23c),
        );
    }
    fx.tool(t);
}

/// How far the middle of the hammer's head is from the ball's as it strikes, and how long its handle is: it swings about
/// the handle's end.
const HEAD: f64 = 2.38;
const HANDLE: f64 = 4.2;

/// How far it leans to the shooter's side as it strikes, radians: it is clear of the score, the banner and the numbers.
const LEAN: f64 = 0.8;

/// The hammer over the ball at `c`, `k` big, swung up by `up_` (radians).
fn swung(c: P, d: f64, up_: f64, k: f64) -> P {
    let head = (c.0, c.1 - 1.0 - (HEAD - 1.0) * k);
    let pivot = (head.0 - HANDLE * k * d, head.1);
    let p = polar(pivot, if d > 0.0 { -up_ } else { PI + up_ }, HANDLE * k);
    polar(c, angle(c, p) - LEAN * d, dist(c, p))
}

fn shape_notes(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    let d = s.dir();
    // what each of the three blows is meant for: the ball it hits, else where it comes down
    let meant: Vec<P> = (0..3)
        .map(|i| {
            let shot = s.shots.iter().filter(|q| !q.from_hit).nth(i).unwrap_or(first);
            (s.blows.iter())
                .find(|b| b.slot == 2 * i && !b.above)
                .map_or(shot.at(1.0).0, |b| b.at)
        })
        .collect();
    let struck = |i: usize| {
        s.blows
            .iter()
            .find(|b| b.slot == 2 * i && !b.above && !b.popped && !b.shielded)
    };
    let held = struck(2).filter(|_| !s.blows.iter().any(|b| b.slot < 4 && b.popped));
    // where it bursts, its splinters are what the toy has been waiting for
    let burst = s.blows.iter().find(|b| b.popped && b.slot <= 4 && b.age >= 0.0);
    // the board: over the table to the enemy, a hole farther after each blow
    let (one, mut two) = (eio(s.on(0.2, 0.62)), eio(s.on(1.2, 1.62)));
    if let Some(b) = burst {
        let from = 0.5 * b.slot as f64;
        // (all three of its holes in the picture)
        two = if b.slot < 4 {
            0.0
        } else {
            1.0 - eio(s.on(from + 0.15, from + 0.6))
        };
    }
    let under = one + two;
    let comes = 1.0 - eo(s.on(-4.1, -3.35));
    let at = along(along(meant[0], meant[1], one), meant[2], two);
    let knock = (0..3).map(|i| fade(s.since(f64::from(i)), 0.22)).fold(0.0, f64::max);
    let inside = held.is_some() && s.b >= IN && s.b < OUT;
    let struggles = if inside {
        bump(s.on(2.35, 2.55)) + bump(s.on(2.6, 2.8)) + 0.8 * s.on(2.8, OUT)
    } else {
        0.0
    };
    let goes = if burst.is_some() {
        ei(s.on(3.45, 4.0))
    } else {
        ei(s.on(3.0, 3.6))
    };
    let spot = (at.0 - 15.0 * d * comes - 14.0 * d * goes, at.1 + 0.12 * knock);
    let wob = 0.02 * sin(60.0 * s.t) * struggles + 0.05 * knock * sin(40.0 * s.t);
    toy(
        fx,
        spot,
        if inside { MID + 0.12 } else { LOW },
        under,
        d,
        (wob, 1.0 + 0.06 * struggles),
        inside,
    );
    if comes > 0.0 && comes < 1.0 {
        fx.dust((spot.0 - 4.0 * d, spot.1 + 1.4), 1.6, comes, s.seed);
    }
    if let Some(b) = burst {
        fits(fx, s, b, spot, under, d);
    }
    // the round ball: it jumps off after the first and the second, and looks out square after the third
    for i in 0..2usize {
        if let Some(b) = struck(i) {
            let from = i as f64;
            let u = s.on(from + 0.06, from + 0.72);
            fx.pose(
                b.ball,
                Pose {
                    lift: (1.8 + 1.4 * from) * bump(u),
                    roll: 360.0 * eio(u) * d,
                    ..Pose::REST
                },
            );
        }
    }
    if let Some(b) = held {
        // it jumps out as it went in: a cube, that turns over and sits down with a bang
        let u = s.on(OUT, OUT + 0.72);
        let cube = s.b >= IN && s.b < ROUND;
        let sits = 0.5 * bump(s.on(OUT + 0.72, OUT + 0.95));
        let pose = Pose {
            lift: if s.b > OUT { 4.4 * bump(u) + sits } else { 0.0 },
            size: if cube { 1.13 + 0.05 * struggles } else { 1.0 },
            roll: if s.b > OUT { 270.0 * eo(u) * d } else { 0.0 },
            ..Pose::REST
        };
        fx.pose(b.ball, pose);
        if cube && s.b > OUT {
            squared(fx, up(b.at, MID + 0.14 + pose.lift), pose.roll.to_radians(), 1.0);
        } else if s.b >= ROUND {
            // and off comes the edge
            let u = s.on(ROUND, 4.45);
            let at = (b.at.0 + 2.2 * d * u, b.at.1 - 1.2 * bump(u));
            squared(fx, up(at, MID + 0.14 + 2.0 * bump(u)), 3.0 * u, 1.0 - ei(u));
        }
        fx.dust(b.at, 2.4, seg(s.since(OUT + 0.72), 0.0, 0.5), s.seed + 3);
    }
    // the hammer: twice on its own head, over to the enemy, and there three times, the last time it is twice as big
    let k = lerp(1.0, 1.5, eio(s.on(1.3, 1.7))) * pop(s.on(-3.75, -3.4)) * (1.0 - ei(s.on(2.75, 3.15)));
    let raised =
        |to: f64, back: f64, high: f64| high * eo(s.on(to - back, to - 0.24)) * (1.0 - ei(s.on(to - 0.24, to)));
    let own = (s.me.0, s.me.1 + 0.1);
    let press = [-3.0, -2.5, 0.0, 1.0, 2.0]
        .iter()
        .map(|&b| {
            fade(
                s.since(b).max(if b == 0.0 && s.age == 0.0 { s.now } else { -9.0 }),
                0.16,
            )
        })
        .fold(0.0, f64::max);
    if s.b < -2.3 {
        let up_ = 0.75 * (1.0 - ei(s.on(-3.3, -3.0))) + 0.6 * bump(s.on(-3.0, -2.5));
        let p = swung(own, d, up_, 0.8);
        hammer(fx, up(p, MID + 0.5), d, -up_, 0.8 * pop(s.on(-3.95, -3.6)), press);
    } else if s.b < -1.1 {
        let u = eio(s.on(-2.3, -1.1));
        let (p, q) = (swung(own, d, 0.0, 0.8), swung(meant[0], d, 0.5, 1.0));
        hammer(
            fx,
            up(along(p, q, u), MID + 0.5 + 3.6 * bump(u)),
            d,
            lerp(0.0, 2.0 * TAU - 0.5, u),
            lerp(0.8, 1.0, u),
            0.0,
        );
    } else {
        let up_ = 0.5 * (1.0 - s.on(-0.24, 0.0)) * f64::from(u8::from(s.b < 0.0))
            + raised(0.0, 0.9, 0.35)
            + if burst.is_some() {
                0.9 * eo(s.on(0.3, 0.8))
            } else {
                raised(1.0, 0.9, 0.75) + raised(2.0, 0.9, 1.05)
            };
        let over = eio(s.on(2.2, 2.8));
        let to = if s.b < 1.1 {
            along(meant[0], meant[1], one)
        } else {
            along(meant[1], meant[2], two)
        };
        let p = swung(to, d, up_, k);
        let p = (p.0 - 2.2 * d * over, p.1 - 1.2 * over);
        hammer(
            fx,
            up(p, MID + 0.6 + 1.2 * up_.min(1.0)),
            d,
            -up_ - 0.9 * over,
            k,
            press,
        );
    }
    // the baby: ow, ow; and then every blow makes it hop
    let ow = fade(s.since(-3.0), 0.2).max(fade(s.since(-2.5), 0.2));
    let glee = if s.b > 0.0 {
        bump(seg(s.b.fract(), 0.0, 0.6)) * (1.0 - s.on(3.4, 3.8))
    } else {
        0.0
    };
    let mut b = Baby::good(s);
    b.pose = Pose {
        off: (0.0, 0.24 * ow - 0.2 * glee),
        lift: 0.8 * glee,
        squash: -0.3 * ow,
        way: PI / 2.0,
        ..Pose::REST
    };
    baby(fx, s, &b);
}

/// Round it never went in. In pieces it does: a triangle, a star and a square of its glass drop into their holes, one after the
/// other, click, click, click.
fn fits(fx: &mut Fx, s: &Strike, b: &Blow, toy: P, under: f64, d: f64) {
    let from = 0.5 * b.slot as f64;
    for i in 0..3usize {
        let lands = from + 0.75 + 0.5 * i as f64;
        let u = s.on(from + 0.05, lands);
        if u <= 0.0 {
            continue;
        }
        let home = (toy.0 + d * APART * (i as f64 - under), toy.1);
        let start = off(
            b.at,
            -PI / 2.0 + 0.9 * (i as f64 - 1.0) * d,
            1.2 * eo(seg(u, 0.0, 0.3)),
            0.0,
        );
        let p = along(start, home, eio(seg(u, 0.1, 1.0)));
        let h = LOW + 0.05 + 5.0 * bump(u);
        let click = fade(s.since(lands), 0.3) * f64::from(u8::from(s.b >= lands));
        let turns = [2.0, 1.0, 1.0][i] * TAU * (1.0 - eo(u)) * d;
        let mut t = Tool::new(Place::facing(up(p, h), turns).scaled(d * (1.0 + 0.1 * click), 1.0 + 0.1 * click));
        t.slab(&hole(i, 0.95), mix(b.glass, WHITE, 0.35 + 0.6 * click));
        // a light along its edge, as on glass
        let q = hole(i, 0.62);
        let (p0, p1) = (q[0], q[if i == 1 { 2 } else { 1 }]);
        t.rod(along(p0, p1, 0.15), along(p0, p1, 0.85), 0.07, WHITE).flat();
        fx.tool(t);
        if click > 0.0 {
            glint(fx, (home.0 + 0.5, home.1 - 0.6), 0.9, s.since(lands));
        }
    }
}

/// What stays of it: the three shapes, stamped into the paper where they were tried.
fn stamped(fx: &mut Fx, s: &Strike) {
    let d = s.dir();
    let Some(c) = s.blows.first().map(|b| b.at) else { return };
    for (i, &paint) in PAINT.iter().enumerate() {
        if s.b < 3.2 {
            continue;
        }
        let mid = (c.0 + d * APART * (i as f64 - 1.0), c.1 + 1.9);
        let shape: Vec<P> = hole(i, 0.62).into_iter().map(|p| (mid.0 + p.0, mid.1 - p.1)).collect();
        fx.press(&shape, 0.8);
        let loop_: Vec<P> = shape.iter().chain(shape.first()).copied().collect();
        for w in loop_.windows(2) {
            fx.stain().line(w[0], w[1], 0.13, paint, 0.5);
        }
    }
}

// ---- QUICK CHANGE

/// Terry cloth, its shade, its hem; the powder's tin; the pin and its cap; what one had better not smell.
const CLOTH: Col = hex(0xfdfdff);
const CLOTH_LO: Col = hex(0xbccbe2);
const HEM: Col = hex(0x86c3f7);
const TIN: Col = hex(0xffa9c6);
const PIN: Col = hex(0xffc53a);
const CAP: Col = hex(0x3fa0ee);
const PONG: Col = hex(0x9ad03c);

/// When each corner of the nappy is folded over: left, right, and the one from below.
const FOLDS: [f64; 3] = [-1.5, -1.0, -0.5];
/// How far a corner of the cloth is from its middle; how big the pin is once it is in.
const CORNER: f64 = 2.7;
const PINNED: f64 = 0.58;

/// The safety pin, its middle at `c`, `k` big: `open` 0 shut, 1 wide open. Its cap is at its right end.
fn pin_in(t: &mut Tool, c: P, k: f64, open: f64, turn: f64) {
    let q = |x: f64, y: f64| off(c, turn, k * x, k * y);
    // the coil at its left end, and the two arms from it
    let arm = |y: f64, a: f64| -> Vec<P> {
        let from = (-0.98, y);
        [0.0, 0.5, 1.0]
            .into_iter()
            .map(|u| polar(from, a, 1.9 * u))
            .map(|p| q(p.0, p.1))
            .collect()
    };
    t.taper(
        &arm(-0.2, -0.62 * open),
        0.1 * k,
        if open > 0.1 { 0.05 * k } else { 0.1 * k },
        PIN,
    );
    t.taper(&arm(0.2, 0.0), 0.1 * k, 0.1 * k, PIN);
    let coil: Vec<P> = (0..=12)
        .map(|i| TAU * f64::from(i) / 12.0)
        .map(|a| q(-1.06 + 0.22 * cos(a), 0.22 * sin(a)))
        .collect();
    t.taper(&coil, 0.095 * k, 0.095 * k, PIN);
    t.slab(
        &[
            q(0.78, 0.36),
            q(1.12, 0.36),
            q(1.36, 0.18),
            q(1.36, -0.18),
            q(1.12, -0.36),
            q(0.78, -0.36),
        ],
        CAP,
    );
    t.slab(&[q(0.86, 0.24), q(1.08, 0.24), q(1.08, 0.12), q(0.86, 0.12)], WHITE)
        .flat();
}

/// A ball at `at` in its nappy, turned by `roll`, `k` big and `tall` of that high, how much of it is on (each corner), and its
/// pin, if it is in: how big it is and how far open.
fn nappy(fx: &mut Fx, at: P3, roll: f64, (k, tall): P, folds: [f64; 3], pin: Option<P>) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k * tall));
    let [left, right, below] = folds;
    for (side, u) in [(-1.0, left), (1.0, right)] {
        if u <= 0.02 {
            continue;
        }
        // a corner coming over: its tip goes from outside to the middle
        let tip = (side * lerp(CORNER, -0.3, u), lerp(-0.1, -0.24, u));
        t.slab(&[(side * 1.14, 0.3), tip, (side * 0.98, -0.52)], CLOTH);
        t.rod(
            (side * 0.92, -0.06),
            (lerp(side * 0.92, tip.0, 0.6), lerp(-0.06, tip.1, 0.6)),
            0.04,
            CLOTH_LO,
        )
        .flat();
    }
    if below > 0.02 {
        // the one from below: up between the legs, which the ball has not got, and over the other two
        let y = |v: f64| lerp(-1.25, v, below);
        let half = [
            (0.0, -1.32),
            (0.36, -1.22),
            (0.5, y(-0.86)),
            (0.78, y(-0.56)),
            (1.1, y(-0.36)),
            (1.14, y(0.1)),
            (1.1, y(0.36)),
            (0.5, y(0.2)),
            (0.0, y(0.14)),
        ];
        let mut front: Vec<P> = half.to_vec();
        front.extend(half.iter().rev().skip(1).map(|p| (-p.0, p.1)));
        t.slab(&smooth(&front, 3), CLOTH);
        for side in [-1.0, 1.0] {
            // the frill round each leg, and the folds that the pin pulls
            t.taper(
                &[
                    (side * 0.42, -1.12),
                    (side * 0.56, y(-0.76)),
                    (side * 0.84, y(-0.46)),
                    (side * 1.06, y(-0.28)),
                ],
                0.065,
                0.065,
                HEM,
            )
            .flat();
            t.rod((side * 0.86, y(0.04)), (side * 0.5, y(-0.08)), 0.045 * below, CLOTH_LO)
                .flat();
            t.rod((side * 0.34, y(-0.86)), (side * 0.16, y(-0.4)), 0.045 * below, CLOTH_LO)
                .flat();
        }
    }
    fx.tool(t);
    if let Some((size, open)) = pin {
        let mut t = Tool::new(Place::facing(up((at.0, at.1), at.2 + 0.15), roll).scaled(k, k * tall));
        pin_in(&mut t, (0.0, -0.12), size, open, -0.1);
        fx.tool(t);
    }
}

/// The powder's tin, seen from the side, its holes down where `tip` is 1.
fn tin(fx: &mut Fx, at: P3, d: f64, tip: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, d * PI * 0.86 * tip).scaled(k * d, k));
    t.slab(
        &[
            (-0.72, -1.25),
            (0.72, -1.25),
            (0.72, 0.8),
            (0.46, 1.08),
            (-0.46, 1.08),
            (-0.72, 0.8),
        ],
        TIN,
    );
    t.bar(-0.72, -0.75, 0.72, 0.28, WHITE).flat();
    // a duckling's yellow blot in place of a name
    t.oval((-0.04, -0.34), 0.34, 0.2, hex(0xffd23c)).flat();
    t.dot((0.22, -0.08), 0.19, hex(0xffd23c)).flat();
    t.slab(&[(0.38, -0.02), (0.58, -0.09), (0.38, -0.16)], hex(0xf2801e))
        .flat();
    t.bar(-0.5, 1.0, 0.5, 1.36, hex(0xffd23c));
    for x in [-0.26, 0.0, 0.26] {
        t.dot((x, 1.26), 0.075, DARK).flat();
    }
    fx.tool(t);
}

fn quick_change(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let d = s.dir();
    let hit = s.blows.iter().find(|b| !b.above).or(s.blows.first());
    let c = hit.map_or(shot.at(1.0).0, |b| b.at);
    let popped = s.blows.iter().any(|b| b.popped && b.age >= 0.0);
    let on_dome = shot.on == On::Dome;
    // the cloth comes spinning over the table and is under the enemy
    let u = s.on(-4.05, -3.2);
    let from = (s.me.0 + 1.4 * d, s.me.1);
    let at = along(from, c, eio(u));
    let folds = FOLDS.map(|b| eio(s.on(b - 0.42, b)));
    let leaves = if popped || on_dome { ei(s.on(0.5, 1.2)) } else { 0.0 };
    if s.b < 4.0 && s.age <= 0.0 || leaves > 0.0 && leaves < 1.0 {
        let [left, right, below] = folds;
        let turn = d * 3.5 * PI * (1.0 - eo(u));
        let k = pop(s.on(-4.2, -3.9)) * (1.0 - leaves);
        let flat = 1.0 - 0.45 * bump(u);
        let mut t = Tool::new(Place::facing(up(at, LOW), turn).scaled(k, k * flat));
        // what is not folded yet lies there: a square on its corner
        let corner = |a: f64, folded: f64| polar((0.0, 0.0), a, lerp(CORNER, 1.0, folded.min(1.0)));
        let ends = [
            corner(PI / 2.0, eio(s.on(-0.6, -0.1))),
            corner(PI, left),
            corner(-PI / 2.0, below),
            corner(0.0, right),
        ];
        let mut edge: Vec<P> = Vec::new();
        for i in 0..4 {
            let (p, q) = (ends[i], ends[(i + 1) % 4]);
            let mid = along(p, q, 0.5);
            edge.extend([p, along((0.0, 0.0), mid, 0.96), q]);
        }
        t.slab(&edge, CLOTH);
        let hem: Vec<P> = edge
            .iter()
            .map(|&p| (0.86 * p.0, 0.86 * p.1))
            .chain([(0.86 * edge[0].0, 0.86 * edge[0].1)])
            .collect();
        t.taper(&hem, 0.05, 0.05, HEM).flat();
        fx.tool(t);
        if u > 0.9 {
            fx.dust(c, 2.6, s.on(-3.25, -2.7), s.seed);
        }
    }
    // powder: puff, puff, puff
    let stand = (c.0 - 1.0 * d, c.1 - 3.0);
    let there = eo(s.on(-3.7, -3.1)) * (1.0 - ei(s.on(-1.9, -1.55)));
    let shake = [-3.0, -2.5, -2.0]
        .iter()
        .map(|&b| fade(s.since(b), 0.2))
        .fold(0.0, f64::max);
    if there > 0.02 && s.b < -1.5 {
        let p = along((c.0 - 7.0 * d, c.1 - 7.0), stand, there);
        tin(
            fx,
            up((p.0, p.1 + 0.55 * shake), MID + 2.2),
            d,
            eo(s.on(-3.4, -3.1)),
            1.0,
        );
    }
    for (i, b) in [-3.0, -2.5, -2.0].into_iter().enumerate() {
        let i = i as u64;
        let age = s.since(b);
        for j in 0..5u64 {
            let q = polar(
                (c.0, c.1 - 0.5),
                TAU * rnd(s.seed, 10 * i + j),
                0.35 + 0.9 * rnd(s.seed, 60 + 10 * i + j),
            );
            let u = seg(age, 0.0, 1.15 * s.beat);
            fx.puff(
                up((q.0, q.1 + 0.4 * u), MID + 0.6),
                (0.62 + 0.16 * i as f64) * (0.6 + 0.4 * eo(u)),
                WHITE,
                u,
                s.seed + 7 * i + j,
            );
        }
    }
    let wince = shake * f64::from(u8::from(s.b < -1.4));
    // the ball: it sneezes at every puff, is tucked in, jumps up when the pin goes in, and sits down again
    let up_ = s.on(0.0, 1.5);
    let sad = s.on(1.9, 2.4) * (1.0 - s.on(3.7, 4.0));
    let pose = if hit.is_some_and(|b| !b.popped && !b.shielded) || s.age < 0.0 {
        Pose {
            off: (0.0, 0.12 * wince),
            // (the cloth is whipped in under it before it knows)
            lift: if s.age > 0.0 {
                3.6 * bump(up_) + 0.5 * bump(s.on(1.5, 1.85))
            } else {
                1.5 * bump(s.on(-3.62, -3.12))
            },
            size: 1.0 - 0.06 * wince,
            roll: if s.age > 0.0 {
                14.0 * sin(26.0 * s.age) * (1.0 - up_) + 10.0 * sin(PI * s.b) * sad
            } else {
                0.0
            },
            ..Pose::REST
        }
    } else {
        Pose::REST
    };
    if let Some(b) = hit.filter(|b| !(b.popped && b.age > 0.0)) {
        fx.pose(b.ball, pose);
    }
    let worn = !popped && !on_dome;
    if s.b > FOLDS[0] - 0.45 && (s.age <= 0.0 || worn) && s.b < 4.0 {
        let h = MID + 0.12 + pose.lift;
        let shut = s.age >= 0.0;
        nappy(
            fx,
            up((c.0 + pose.off.0, c.1 + pose.off.1), h),
            pose.roll.to_radians(),
            (1.0, 1.0),
            folds,
            shut.then_some((lerp(1.25, PINNED, eo(seg(s.now, 0.05, 0.3))), 0.0)),
        );
    }
    // the pin, as long as the ball is wide, turns over once more and is in
    if s.age < 0.0 && s.b > -2.2 {
        let u = s.on(-2.0, 0.0);
        let p = along(s.me, (c.0, c.1 + 0.2), ei(u) * 0.35 + 0.65 * u * u);
        let mut t = Tool::new(Place::facing(up(p, MID + 0.5 + 4.2 * bump(u)), 0.0));
        let k = lerp(0.7, 1.0, u) * pop(s.on(-2.2, -1.9));
        let turn = -d * 3.0 * TAU * (1.0 - eo(u));
        pin_in(&mut t, (0.0, 0.0), 1.25 * k, 1.0 - 0.3 * ei(s.on(-0.2, 0.0)), turn);
        fx.tool(t);
    }
    if s.age >= 0.0 {
        poof(fx, s, c);
        glint(fx, (c.0 + 1.05, c.1 + 0.05), 0.85, s.now - 0.1);
        let ball = hit.map_or(usize::MAX, |b| b.ball);
        if worn {
            pong(fx, s, c, ball, 2.0);
        } else if popped {
            // nobody in it any more: it comes down on the bare mat by itself, and it was not empty
            let u = s.on(0.12, 1.0);
            let sway = sin(2.5 * TAU * u) * (1.0 - u);
            let k = 1.0 - ei(s.on(3.4, 3.8));
            nappy(
                fx,
                up(
                    (c.0 + 0.8 * sway, c.1 + 0.25 - 1.2 * bump(u)),
                    LOW + 4.5 * bump(0.15 + 0.85 * u),
                ),
                0.5 * sway,
                (0.95 * k, 1.0 - 0.22 * eio(seg(u, 0.7, 1.0))),
                [1.0; 3],
                Some((PINNED, 0.0)),
            );
            pong(fx, s, (c.0, c.1 + 0.5), ball, 1.05);
        }
    }
    // the baby tosses the pin over, and is delighted
    let toss = bump(s.on(-2.35, -1.75));
    let glee = if s.b > 0.3 {
        bump(s.b.fract()) * (1.0 - s.on(3.4, 3.8))
    } else {
        0.0
    };
    let mut b = Baby::good(s);
    b.pose = Pose {
        off: (0.3 * d * toss, -0.2 * glee),
        lift: 0.8 * glee,
        roll: 20.0 * d * toss,
        ..Pose::REST
    };
    baby(fx, s, &b);
}

/// All the powder it had on it goes up in one cloud.
fn poof(fx: &mut Fx, s: &Strike, c: P) {
    let u = seg(s.now, 0.0, 1.5 * s.beat);
    if u >= 1.0 {
        return;
    }
    for i in 0..11u64 {
        let a = TAU * (i as f64 + 0.6 * rnd(s.seed, i)) / 11.0;
        let far = 1.25 + (1.5 + 0.5 * rnd(s.seed, 20 + i)) * eo(u);
        fx.puff(
            up(polar(c, a, far), MID - 0.3),
            0.75 + 0.3 * rnd(s.seed, 40 + i),
            WHITE,
            u,
            s.seed + 70 + i,
        );
    }
}

/// A glint on bright metal at `at`, `r` long.
fn glint(fx: &mut Fx, at: P, r: f64, age: f64) {
    let u = seg(age, 0.0, 0.4);
    if age < 0.0 || u >= 1.0 {
        return;
    }
    let long = r * bump(u).sqrt();
    let pts: Vec<P> = (0..8)
        .map(|i| {
            polar(
                (0.0, 0.0),
                TAU * f64::from(i) / 8.0,
                if i % 2 == 0 { long } else { 0.16 * long },
            )
        })
        .collect();
    let mut t = Tool::new(Place::facing(up(at, 6.0), 0.4 * u));
    t.slab(&pts, WHITE).flat();
    fx.tool(t);
}

/// It was not empty: from the beat `from` on three green wisps go up, a fly comes, and the ball's mates move away from it.
fn pong(fx: &mut Fx, s: &Strike, c: P, ball: usize, from: f64) {
    let u = s.on(from, from + 0.5) * (1.0 - ei(s.on(3.55, 3.95)));
    if u <= 0.0 {
        return;
    }
    for i in 0..3u32 {
        let x = 0.62 * (f64::from(i) - 1.0);
        let long = u * (1.9 + if i == 1 { 0.5 } else { 0.0 });
        let line: Vec<(P, f64)> = (0..=12)
            .map(|j| f64::from(j) / 12.0)
            .map(|v| {
                let sway = 0.24 * sin(7.5 * v - 9.0 * s.t + f64::from(i));
                (
                    (c.0 + x + sway * (0.3 + v), c.1 - 1.15 - long * v),
                    0.13 * (0.3 + 0.7 * bump(0.1 + 0.8 * v)),
                )
            })
            .collect();
        fx.band(MID + 0.6, line, PONG, 0.4, true, 1.0);
    }
    // the fly
    let a = 5.2 * s.t;
    let p = (c.0 + 1.9 * cos(a), c.1 - 0.5 + 1.1 * sin(2.0 * a));
    let mut t = Tool::new(Place::facing(up(p, MID + 1.6), 0.0).scaled(u, u));
    let flap = 0.5 + 0.5 * sin(90.0 * s.t).abs();
    t.oval((-0.2, 0.2 * flap), 0.2, 0.13, hex(0xd9ecff))
        .oval((0.2, 0.2 * flap), 0.2, 0.13, hex(0xd9ecff));
    t.dot((0.0, 0.0), 0.17, hex(0x3a3450));
    fx.tool(t);
    for m in s.foes.iter().filter(|m| m.ball != ball) {
        let far = dist(c, m.at);
        let k = eio(s.on(from + 0.3, from + 0.8)) * (1.0 - eio(s.on(3.6, 4.1))) * seg(12.0 - far, 0.0, 4.0);
        let a = angle(c, m.at);
        fx.pose(
            m.ball,
            Pose {
                off: (0.95 * k * cos(a) + 0.05 * k * sin(50.0 * s.t), 0.95 * k * sin(a)),
                squash: -0.1 * k,
                way: a,
                ..Pose::REST
            },
        );
    }
}

/// It has to shoot in it. Then the pin springs open and it falls off.
fn in_nappy(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Weak || (w.ended.is_none() && w.b < 4.0) {
        return;
    }
    let ends = w.ended.unwrap_or(0.0);
    let k = 1.0 - ei(seg(ends, 0.55, 0.95));
    if k < 0.05 {
        return;
    }
    let wag = 0.07 * sin(TAU * w.t / (2.0 * w.beat));
    let falls = eio(seg(ends, 0.12, 0.6));
    let open = eo(seg(ends, 0.0, 0.1));
    let at = (w.at.0, w.at.1 + 1.6 * falls);
    nappy(
        fx,
        up(at, MID + 0.12 + 1.2 * bump(falls)),
        wag + 0.5 * falls,
        (k, 1.0),
        [1.0, 1.0, 1.0],
        Some((PINNED, open)),
    );
}

/// What stays of it: powder on the paper all round the place, the ball's own shape left out.
fn powdered(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let u = eo(s.on(0.0, 0.8));
    for i in 0..16u64 {
        let a = TAU * rnd(s.seed, 90 + i);
        let p = polar(b.at, a, 1.7 + 1.5 * rnd(s.seed, 120 + i) * u);
        fx.stain().disc(p, (0.16 + 0.3 * rnd(s.seed, 150 + i)) * u, WHITE, 0.5);
    }
}

// ---- GLASS SHATTER

/// Glass; what is in the glasses, one after the other; the cocktail stick of the little umbrella.
const ICE: Col = hex(0xc4ecff);
const ICE_HI: Col = hex(0xffffff);
const DRINKS: [Col; 4] = [hex(0xff5f8a), hex(0x2fc7b2), hex(0xffa02e), hex(0x9a78f4)];
const STICK: Col = hex(0xb98a55);

/// When the dummy falls out, and when it goes back in.
const DROPS: f64 = -2.0;
const PEACE: f64 = 2.5;
/// When it screams: its noise is at the first glass on the one.
const SCREAMS: f64 = -0.5;

/// When it has screamed enough: a little after the last glass.
fn hush(s: &Strike) -> f64 {
    let last = (s.blows.iter())
        .filter(|b| b.kind == HitKind::Own)
        .map(|b| b.slot)
        .max();
    (0.5 * last.unwrap_or(0) as f64 + 0.8).min(2.0)
}

/// Half of the glass's outline from its rim down to its stem, the ball's middle its own: x is how far from its middle.
const BOWL: [P; 8] = [
    (1.32, 1.72),
    (1.42, 1.0),
    (1.42, 0.2),
    (1.3, -0.5),
    (1.0, -1.04),
    (0.58, -1.36),
    (0.2, -1.5),
    (0.13, -1.66),
];
/// How far below the ball's middle the glass stands.
const FOOT: f64 = -2.5;

/// A glass round the ball at `at`, turned by `roll`: a drink in it as far as `full`, `crack` how far it is cracked.
fn glass(fx: &mut Fx, at: P3, (roll, slosh): (f64, f64), k: f64, drink: Col, (full, crack): (f64, f64), seed: u64) {
    if k < 0.05 {
        return;
    }
    let level = lerp(-1.2, 1.0, full);
    // half as wide as the glass is inside at the height `y`
    let inside = |y: f64| {
        let i = BOWL.iter().position(|p| p.1 <= y).unwrap_or(BOWL.len() - 1).max(1);
        let (a, b) = (BOWL[i - 1], BOWL[i]);
        lerp(a.0, b.0, seg(-y, -a.1, -b.1)) - 0.08
    };
    let place = Place::facing(at, roll).scaled(k, k);
    let mut t = Tool::new(place);
    // the foot and the stem
    t.oval((0.0, FOOT), 1.12, 0.22, ICE);
    t.taper(&[(0.0, FOOT + 0.05), (0.0, -1.5)], 0.13, 0.12, ICE);
    t.oval((0.0, FOOT + 0.05), 0.8, 0.1, ICE_HI).flat();
    // the drink, its surface never still
    let w = inside(level);
    let mut body: Vec<P> = vec![(-w, level - slosh), (w, level + slosh)];
    for i in 0..=12 {
        let y = lerp(level, -1.5, f64::from(i) / 12.0);
        body.push((inside(y), y.min(level + slosh)));
    }
    for i in (0..=12).rev() {
        let y = lerp(level, -1.5, f64::from(i) / 12.0);
        body.push((-inside(y), y.min(level - slosh)));
    }
    t.slab(&body, drink).flat().glass(0.4);
    let top: Vec<P> = (0..20)
        .map(|i| TAU * f64::from(i) / 20.0)
        .map(|a| (w * cos(a), level + 0.2 * sin(a) + slosh * cos(a)))
        .collect();
    t.slab(&top, mix(drink, WHITE, 0.45)).flat().glass(0.8);
    fx.tool(t);
    // its walls, its rim, a long light down its side
    let mut t = Tool::new(Place {
        at: up((at.0, at.1), at.2 + 0.05),
        ..place
    });
    for d in [-1.0, 1.0] {
        let wall: Vec<P> = smooth(&BOWL.map(|p| (d * p.0, p.1)), 3);
        t.taper(&wall, 0.085, 0.085, ICE);
    }
    let rim: Vec<P> = (0..=24)
        .map(|i| TAU * f64::from(i) / 24.0)
        .map(|a| (1.32 * cos(a), 1.72 + 0.24 * sin(a)))
        .collect();
    t.taper(&rim, 0.08, 0.08, ICE);
    t.taper(&[(-1.16, 1.3), (-1.2, 0.6), (-1.14, 0.0)], 0.075, 0.075, ICE_HI)
        .flat();
    t.taper(&[(1.12, -0.3), (0.95, -0.7)], 0.06, 0.06, ICE_HI).flat();
    for i in 0..5u64 {
        let long = 2.3 * (crack * 1.4 - 0.12 * i as f64).clamp(0.0, 1.0);
        if long > 0.05 {
            let a = PI / 2.0 + 1.25 * (i as f64 - 2.0) + 0.3 * rnd2(seed, i);
            let mut p = (0.7 * if i % 2 == 0 { 1.0 } else { -1.0 }, 0.35);
            let mut pts = vec![p];
            for j in 0..4u64 {
                p = polar(p, a + 0.75 * rnd2(seed, 10 * i + j), 0.25 * long);
                pts.push((p.0.clamp(-inside(p.1.min(2.0)), inside(p.1.min(2.0))), p.1.min(2.0)));
            }
            t.taper(&pts, 0.075, 0.03, ICE_HI).flat();
        }
    }
    fx.tool(t);
}

/// The little paper umbrella: the end of its stick at `at`, leaning by `roll`.
fn umbrella(fx: &mut Fx, at: P3, roll: f64, k: f64, col: Col) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.rod((0.0, 0.0), (0.0, 1.75), 0.075, STICK);
    // its panels, every other one pale
    let rim = |u: f64| (lerp(-1.25, 1.25, u), 0.95 + 0.12 * sin(PI * u));
    let rib = |u: f64| (lerp(-0.12, 0.12, u), 1.85);
    for i in 0..5u32 {
        let (a, b) = (f64::from(i) / 5.0, f64::from(i + 1) / 5.0);
        let m = 0.5 * (a + b);
        let bow = |u: f64| {
            let (p, q) = (rim(u), rib(u));
            let mid = along(p, q, 0.5);
            (mid.0 * 1.18, mid.1 + 0.2)
        };
        let scoop = rim(m);
        t.slab(
            &[
                rim(a),
                (scoop.0, scoop.1 + 0.13),
                rim(b),
                bow(b),
                rib(b),
                rib(a),
                bow(a),
            ],
            if i % 2 == 0 { col } else { hex(0xfff3d6) },
        );
    }
    t.dot((0.0, 1.9), 0.11, STICK);
    fx.tool(t);
}

/// How the paper umbrella stands in its glass: its stick's end from the ball's middle, y down, and its lean.
const STUCK: (P, f64) = ((0.62, -1.1), 0.5);

fn glass_shatter(fx: &mut Fx, s: &Strike) {
    let d = s.dir();
    let breath = eio(s.on(DROPS + 0.5, SCREAMS - 0.1));
    let hush = hush(s);
    let screams = s.on(SCREAMS - 0.05, SCREAMS + 0.05) * (1.0 - s.on(hush - 0.12, hush));
    let mut foes: Vec<(&Stand, Option<&Blow>)> = (s.foes.iter())
        .map(|f| (f, s.blows.iter().find(|b| b.ball == f.ball && b.kind == HitKind::Own)))
        .collect();
    foes.sort_by_key(|(f, b)| (b.map_or(9, |b| b.slot), f.ball));
    scream(fx, s, screams, foes.first().map_or(s.to, |(f, _)| f.at), hush);
    // (what stands lower on the page stands in front)
    let mut row: Vec<usize> = (0..foes.len()).collect();
    row.sort_by(|&i, &j| foes[i].0.at.1.total_cmp(&foes[j].0.at.1));
    for i in row {
        let (f, b) = foes[i];
        served(fx, s, i, f.at, b, breath, d);
    }
    // the baby: content; its dummy falls out; it takes a breath; it screams; there is peace
    let mut baby_ = Baby::good(s);
    let lets_go = s.on(SCREAMS, SCREAMS + 0.2);
    let swell = 1.0 + 0.8 * breath * (1.0 - lets_go) + 0.32 * screams * lets_go;
    let out = s.b > DROPS && s.b < PEACE;
    let shock = 0.5 * bump(s.on(DROPS + 0.05, DROPS + 0.5));
    let plop = fade(s.since(PEACE), 0.25);
    baby_.dummy = if out { 0.0 } else { 1.0 };
    baby_.blown = 0.9 * screams;
    baby_.pose = Pose {
        off: (0.07 * screams * sin(85.0 * s.t), 0.07 * screams * cos(97.0 * s.t)),
        size: swell * (1.0 + 0.012 * sin(60.0 * s.t) * breath * (1.0 - s.on(hush, hush + 0.2))),
        roll: 5.0 * screams * sin(71.0 * s.t) - 9.0 * d * shock,
        squash: -0.24 * plop + 0.12 * breath * (1.0 - screams) * (1.0 - s.on(SCREAMS, SCREAMS + 0.1)),
        way: PI / 2.0,
        ..Pose::REST
    };
    baby(fx, s, &baby_);
    if out {
        // it falls, plip, plip, plip, and lies there; and at last it jumps back in
        let lies = (s.me.0 + 1.7 * d, s.me.1 + 2.0);
        let from = (s.me.0, s.me.1 + 0.42);
        let u = s.on(DROPS, DROPS + 0.75);
        let hop = (3.0 * u).fract();
        let back = eio(s.on(PEACE - 0.5, PEACE));
        let p = along(along(from, lies, eo(u)), from, back);
        let high = if u < 1.0 {
            2.6 * (1.0 - 0.8 * u) * bump(hop)
        } else {
            4.0 * bump(back)
        };
        let trembles = 0.08 * screams * sin(77.0 * s.t);
        dummy(
            fx,
            up((p.0 + trembles, p.1), LOW + 0.4 + high),
            d * (0.4 + 9.0 * eo(u)) - d * 9.4 * back,
            1.0,
        );
    }
    // air goes in: everything near it is drawn to it
    if s.b > DROPS + 0.5 && s.b < SCREAMS {
        for i in 0..9u64 {
            let u = (1.6 * s.b + rnd(s.seed, i)).rem_euclid(1.0);
            let a = TAU * (i as f64 + 0.4 * rnd(s.seed, 30 + i)) / 9.0;
            let far = lerp(5.6, 1.9, ei(u) * 0.6 + 0.4 * u);
            let k = bump(u) * breath * (1.0 - s.on(SCREAMS - 0.25, SCREAMS));
            if k > 0.05 {
                let mut t = Tool::new(Place::along(up(polar(s.me, a, far), LOW), a));
                t.taper(&[(0.0, 0.0), (1.3, 0.0)], 0.13 * k, 0.03, WHITE);
                fx.tool(t);
            }
        }
        fx.ripple(s.me, 6.5 * (1.0 - s.on(-1.5, SCREAMS)), 1.6, 3.0, 0.16 * breath);
    }
}

/// The noise itself: hoops of it, out over the page, one after the other, the page shaking under them. The first of them is
/// at the first glass, at `glass`, on the one; the last leaves before the baby is quiet, at `hush`.
fn scream(fx: &mut Fx, s: &Strike, screams: f64, glass: P, hush: f64) {
    // (on the video's clock: it does not wait while the picture stands still)
    let b = s.now / s.beat;
    if b < SCREAMS {
        return;
    }
    let far = (dist(s.me, glass) - 1.5).max(5.0);
    let speed = (far - 2.0) / -SCREAMS;
    fx.ripple(s.me, 2.0 + speed * (b - SCREAMS), 2.6, 6.0, 0.34 * screams);
    if screams > 0.0 {
        let r = 3.5 + 0.35 * sin(50.0 * s.t);
        let turn = 0.4 * sin(31.0 * s.t);
        let burst = |r: f64| -> Vec<P> {
            (0..28)
                .map(|i| {
                    polar(
                        s.me,
                        turn + TAU * f64::from(i) / 28.0,
                        if i % 2 == 0 { r } else { 0.66 * r },
                    )
                })
                .collect()
        };
        let mut t = Tool::new(Place::page(LOW));
        t.slab(&burst(r), PINK)
            .slab(&burst(0.86 * r), RING)
            .flat()
            .slab(&burst(0.68 * r), WHITE)
            .flat();
        fx.tool(t);
    }
    for i in 0..9u32 {
        let left = SCREAMS + 0.25 * f64::from(i);
        if b < left || left > hush - 0.2 {
            continue;
        }
        let r = 2.0 + speed * (b - left);
        let there = 1.0 - seg(r, far + 3.0, far + 9.0);
        if there <= 0.0 {
            continue;
        }
        let w = 0.5 * (1.0 - 0.45 * seg(r, 4.0, 18.0)) * there;
        let col = [RING, PINK, WHITE][(i % 3) as usize];
        fx.ring3(up(s.me, LOW - 0.1), r, w, col, 1.0);
    }
}

/// The glass of one enemy ball, the `i`th: it is slid along the bar to it and stops, clink; it bursts with the blow `b`.
fn served(fx: &mut Fx, s: &Strike, i: usize, c: P, b: Option<&Blow>, breath: f64, d: f64) {
    let drink = DRINKS[i % DRINKS.len()];
    let seed = s.seed + 31 * i as u64;
    let clink = -3.5 + 0.5 * (i.min(2)) as f64;
    let u = s.on(clink - 0.75, clink);
    let age = b.map_or(s.since(4.0), |b| b.age);
    if u <= 0.0 {
        return;
    }
    let paper = [hex(0xff4f7d), hex(0x2f9be8), hex(0x45b34a), hex(0xffb52e)][i % 4];
    if age < 0.0 {
        let shakes = 0.055 * breath * sin(70.0 * s.t + i as f64) + 0.07 * s.on(0.0, 0.05) * sin(95.0 * s.t);
        let slides = 11.0 * d * (1.0 - eo(u));
        let rocks = 0.16 * ring(s.since(clink), 2.0, 0.6) * d - 0.1 * d * (1.0 - u) - 0.1 * d * breath;
        let at = (c.0 + slides + shakes, c.1);
        let slosh = 0.3 * ring(s.since(clink), 3.0, 0.9) + 0.06 * breath * sin(40.0 * s.t);
        let k = pop(seg(u, 0.0, 0.3));
        umbrella(
            fx,
            up((at.0 + STUCK.0.0, at.1 + STUCK.0.1 + 0.5), MID + 0.05),
            STUCK.1 + rocks,
            k,
            paper,
        );
        glass(
            fx,
            up(at, MID + 0.2),
            (rocks, slosh),
            k,
            drink,
            (1.0, 0.9 * ei(seg(s.now / s.beat, -0.3, 0.05))),
            seed,
        );
        return;
    }
    let now = b.map_or(age, |b| b.now);
    // it bursts: the drink, big splinters, the ball thrown up out of it; the foot stands a moment longer, and falls
    fx.crown(up(c, MID - 0.4), 3.3, seg(now, 0.0, 0.95), drink, seed);
    let gone = 1.0 - ei(s.on(3.5, 4.0));
    for j in 0..12u64 {
        let a = TAU * (j as f64 + 0.7 * rnd(seed, j)) / 12.0;
        let fly = seg(age, 0.0, 0.62 + 0.25 * rnd(seed, 20 + j));
        let far = 1.5 + (2.0 + 1.7 * rnd(seed, 40 + j)) * eo(fly);
        let p = polar((c.0, c.1 - 0.4), a, far);
        let turn = a + 13.0 * rnd2(seed, 60 + j) * eo(fly);
        let big = (0.62 + 0.55 * rnd(seed, 80 + j)) * gone;
        let mut t = Tool::new(
            Place::facing(
                up(p, 0.3 + (3.5 + 4.0 * rnd(seed, 100 + j)) * bump(0.12 + 0.88 * fly)),
                turn,
            )
            .scaled(big, big),
        );
        t.slab(&[(-0.42, -0.75), (0.5, -0.4), (0.16, 1.05)], ICE);
        t.slab(&[(-0.2, -0.45), (0.12, -0.32), (0.08, 0.6)], ICE_HI).flat();
        fx.tool(t);
    }
    let over = ei(seg(age, 0.9 * s.beat, 1.5 * s.beat));
    let mut t = Tool::new(Place::facing(up((c.0, c.1 - FOOT), LOW), 1.5 * d * over).scaled(gone, gone));
    t.oval((0.0, 0.0), 1.12, 0.22, ICE);
    t.taper(&[(0.0, 0.05), (0.0, 1.0)], 0.13, 0.12, ICE);
    t.slab(
        &[(-0.13, 0.9), (0.13, 0.9), (0.42, 1.5), (0.12, 1.28), (-0.1, 1.62)],
        ICE,
    );
    fx.tool(t);
    if let Some(b) = b.filter(|b| !b.popped && !b.shielded) {
        let u = seg(age, 0.03, 1.15 * s.beat);
        fx.pose(
            b.ball,
            Pose {
                lift: 3.4 * bump(u),
                roll: 360.0 * eo(u) * d,
                ..Pose::REST
            },
        );
    }
    // its little umbrella comes down as a parachute, on its head
    // (sooner on a mat that is bare: that is soon the only thing there)
    let from = s.b - age / s.beat;
    let bare = b.is_some_and(|b| b.popped);
    let lands = if bare { from + 1.5 } else { 3.0 + 0.2 * i.min(2) as f64 };
    let u = seg(s.b, from, lands);
    let swing = sin(3.0 * PI * u) * (1.0 - u);
    let start = (c.0 + STUCK.0.0, c.1 + STUCK.0.1 + 0.5);
    let head = (c.0 + 0.1 * d, c.1 - if bare { -0.7 } else { 0.92 });
    let up_ = 6.0 * eo(seg(u, 0.0, 0.3)) * (1.0 - eio(seg(u, 0.25, 1.0)));
    let p = along(start, head, u);
    umbrella(
        fx,
        up((p.0 + 1.5 * swing, p.1 - 0.35 * up_), MID + 0.4 + up_),
        lerp(STUCK.1, 0.0, seg(u, 0.0, 0.3)) + 0.5 * swing + 0.12 * ring(s.since(lands), 3.0, 0.6),
        gone,
        paper,
    );
}

/// What stays of it: a puddle at every place, and splinters that nobody has swept up.
fn swept(fx: &mut Fx, s: &Strike) {
    for (i, b) in s.blows.iter().filter(|b| b.age >= 0.0).enumerate() {
        let u = eo(seg(b.age, 0.0, 0.5));
        fx.soak(
            b.at,
            2.5 * u,
            mix(DRINKS[i % DRINKS.len()], WHITE, 0.25),
            0.5 * u,
            s.seed + i as u64,
        );
        for j in 0..7u64 {
            let p = polar(
                b.at,
                TAU * rnd(s.seed, 9 * i as u64 + j),
                1.6 + 1.5 * rnd(s.seed, 40 + 9 * i as u64 + j),
            );
            let tri = |r: f64| jagged(p, r, 3, 0.45, 0.3, TAU * rnd(s.seed, 70 + j), s.seed + j);
            fx.paper()
                .poly(&tri(0.34 * u), INK, 0.55)
                .poly(&tri(0.25 * u), ICE, 1.0);
        }
    }
}
