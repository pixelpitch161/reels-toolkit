//! OBOE's show ([`Show`]): its four attacks as Bar Fight's page draws them. In Boxing it is the one everybody tunes to;
//! here it is that, and never pleased.
//!
//! - Ordinary, Tuning A (homing, plain hit): a giant tuning fork, struck on its own player's glass, comes whirling like
//!   a hatchet; and what it is by turns: a fork, that dips the enemy in a pot of cheese, stirs, and hauls it up a pull at a
//!   time, until the cheese hauls it back; a spatula, that presses it flat, tosses it, and lays it on a plate of pancakes,
//!   with butter and syrup, where it puffs up round again; a spanner, that turns it, eek, eek, eek, until a tuner's needle
//!   stands in the green, and then lets go, and it springs back. (With the ball gone: cheese and no morsel; pancakes and one
//!   too few; the needle goes into the green by itself, nobody is out of tune any more.)
//! - LV2, DOUBLE REED (2 shots): a dotted line prints itself over the page and right across the ball, and scissors made of
//!   two reeds come snipping along it; then once more crosswise; then right round, four quick ones; and the sheet
//!   unfolds, and is a snowflake of paper with the enemy in its middle.
//! - LV3, ENDLESS NOTE (beam): the staff's five lines under the enemy stand up as a treadmill, and it is on it. The oboe
//!   blows into the motor through a hose; as long as it holds its note the belt runs, faster at every lamp, until the enemy
//!   is flung off its end. Then the breath is out.
//! - LOW, ILL WIND (wave; who is hit shoots weaker): the wind of the old sea charts is ill, ice bag, thermometer and all.
//!   It sneezes, and who is hit has caught it until it has shot.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, SILVER, SILVER_HI, SILVER_LO, Show, Strike, Tool, WHITE, Wear,
    Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(tuning_a).hit(CLACK),
    lv2: Act::new(double_reed).marks(cut_open).hit(SNIPPED),
    lv3: Act::new(endless_note).marks(scuffed).hit(TRIPPED).cold(),
    low: Act::new(ill_wind).marks(sprayed).hit(SNEEZED),
    wears: Some(caught_it),
};

/// Steel on glass: the fork is round the ball, so no star lands on it.
const CLACK: Hit = Hit {
    star: 0.0,
    chips: 0.5,
    ..Hit::SOFT
};

/// Two blades shut on it: the show draws the cut itself.
const SNIPPED: Hit = Hit {
    star: 0.0,
    light: 0.35,
    dust: 0.0,
    ..Hit::FULL
};

/// He bangs down on the belt: the show has its own stars, where he is by then.
const TRIPPED: Hit = Hit {
    star: 0.0,
    light: 0.5,
    dust: 0.0,
    jolt: 0.35,
    ..Hit::FULL
};

/// What is ill about the wind: green, and it sticks.
const SNEEZED: Hit = Hit {
    star: 0.0,
    chips: 0.3,
    ..Hit::FULL.in_col(SOUR)
};

/// Sour green, the colour of a wrong note.
const SOUR: Col = hex(0xb4dc3e);
const SOUR_LO: Col = hex(0x6f9420);
const CLOUD: Col = hex(0xe9efdd);
const CLOUD_LO: Col = hex(0xb3c39c);
const ICE: Col = hex(0x8ec4f0);
const ICE_LO: Col = hex(0x4f86c0);
/// Cane, as reeds are cut from: its bark, its shade, its scraped tip; and the green thread they are bound with.
const CANE: Col = hex(0xe2c06c);
const CANE_LO: Col = hex(0xa97a34);
const TIP: Col = hex(0xfaeecb);
const THREAD: Col = hex(0x3f8f4a);
/// The dark desk under the page, where it is cut through.
const DESK: Col = hex(0x24140f);

// ---- Tuning A: a tuning fork is a fork

/// What comes of it, by turns: it is dipped in a pot of cheese; it is a pancake; it is tuned, and everybody is pleased.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ends {
    Fondue,
    Pancake,
    Tuned,
}

fn ends(s: &Strike) -> Ends {
    // (a dome cannot be dipped, nor tossed)
    if s.blows.first().is_none_or(|b| b.shielded) {
        return Ends::Tuned;
    }
    [Ends::Fondue, Ends::Pancake, Ends::Tuned][s.nth % 3]
}

/// The three turns the fork gives the ball: from which beat on, how far round it stands then (degrees), and what the tuner
/// says to it (-1 flat, 1 sharp, 0 what everybody else has to be).
const TURNS: [(f64, f64, f64); 3] = [(0.5, 65.0, -0.3), (1.0, 138.0, 0.85), (1.5, 112.0, 0.0)];
/// What the tuner says to a ball that nobody has tuned.
const FLAT: f64 = -0.92;
/// When it is pleased, and when the fork lets go, beats from the one.
const PLEASED: f64 = 1.62;
const LETS_GO: f64 = 2.5;

/// How far the ball is turned now, in degrees, and where the needle stands.
fn tuned(s: &Strike) -> (f64, f64) {
    let (mut deg, mut says) = (0.0, FLAT);
    for (at, to, needle) in TURNS {
        deg = lerp(deg, to, pop(s.on(at, at + 0.24)));
        says = lerp(says, needle, pop(s.on(at, at + 0.4)));
    }
    let loose = s.since(LETS_GO);
    if loose > 0.0 {
        // it springs back, past where it came from; the needle drops and bounces on its pin
        deg = deg * (1.0 - eio(seg(loose, 0.0, 0.2))) - 55.0 * ring(loose - 0.16, 2.3, 0.75);
        says = lerp(says, FLAT, ei(seg(loose, 0.03, 0.2))) + 0.35 * ring(loose - 0.2, 3.0, 0.5).abs();
    }
    (deg, says)
}

/// The ball is what the needle says: flat, it is flat; sharp, it is drawn out to a point. How far it is pressed (below 0)
/// or drawn (above 0) up the screen.
fn shape(s: &Strike, says: f64) -> f64 {
    let there = pop(s.on(0.03, 0.3));
    let stays = 1.0 - seg(s.since(LETS_GO), 0.0, 0.05);
    says.clamp(-1.1, 1.2) * there * stays
}

/// How a tuning fork is held: its prongs ring by `hum`, and hang apart by `sad`.
#[derive(Clone, Copy)]
struct Fork {
    k: f64,
    hum: f64,
    sad: f64,
}

impl Fork {
    /// Drawn with the place between its prongs at `at`, pointing along `way`: a ball fits in there.
    fn draw(self, fx: &mut Fx, at: P3, way: f64) {
        if self.k < 0.04 {
            return;
        }
        let mut t = Tool::new(Place::along(at, way).scaled(self.k, self.k));
        t.rod((-1.5, 0.0), (-4.0, 0.0), 0.21, SILVER).metal();
        t.oval((-4.25, 0.0), 0.42, 0.42, SILVER).metal();
        // the U in one piece: along the inside of its bend, and back along the outside
        let bend = |r: f64, i: u32| {
            let a = PI / 2.0 + PI * f64::from(i) / 10.0;
            (-0.35 + r * cos(a), r * sin(a))
        };
        let tip = |side: f64, r: f64| {
            let out = side * (r + self.hum * side + 0.75 * self.sad);
            (1.75 - 0.35 * self.sad, out)
        };
        let mut u = vec![tip(1.0, 1.08)];
        u.extend((0..=10).map(|i| bend(1.08, i)));
        u.extend([tip(-1.0, 1.08), tip(-1.0, 1.55)]);
        u.extend((0..=10).rev().map(|i| bend(1.55, i)));
        u.push(tip(1.0, 1.55));
        t.slab(&u, SILVER).metal();
        for side in [-1.0, 1.0] {
            let (a, b) = (tip(side, 1.42), (-0.3, side * 1.42));
            t.taper(&[a, b], 0.05, 0.05, SILVER_HI).flat();
        }
        t.slab(&[(-1.35, -0.42), (-1.35, 0.42), (-2.0, 0.24), (-2.0, -0.24)], SILVER_LO)
            .metal();
        fx.tool(t);
    }
}

/// The tuner, clipped on the ball: where its needle stands, and how far its lamp is lit.
#[allow(clippy::too_many_arguments)] // a dial's own numbers
fn tuner(fx: &mut Fx, c: P, clip: P, k: f64, roll: f64, says: f64, lit: f64) {
    let mut arm = Tool::new(Place::page(MID + 0.5));
    arm.taper(&[along(c, clip, 0.25), clip], 0.16 * k, 0.1 * k, SILVER_LO)
        .metal();
    fx.tool(arm);
    let mut t = Tool::new(Place::facing(up(c, MID + 0.6), roll).scaled(k, k));
    let plate = |x: f64, y: f64| {
        [
            (-x, -y + 0.25),
            (-x + 0.25, -y),
            (x - 0.25, -y),
            (x, -y + 0.25),
            (x, y - 0.25),
            (x - 0.25, y),
            (-x + 0.25, y),
            (-x, y - 0.25),
        ]
    };
    t.slab(&plate(1.95, 1.18), hex(0x33463a))
        .slab(&plate(1.7, 0.94), mix(hex(0xf4f0d8), SOUR, 0.55 * lit))
        .flat();
    let hub = (0.0, -0.82);
    let at = |a: f64, r: f64| (hub.0 + r * sin(a), hub.1 + r * cos(a));
    // red has no business here: the wrong ends are ink, the right place green
    t.slab(
        &[
            at(-0.16, 1.0),
            at(-0.16, 1.62),
            at(0.0, 1.66),
            at(0.16, 1.62),
            at(0.16, 1.0),
        ],
        mix(hex(0x8fc22a), WHITE, 0.25 * lit),
    )
    .flat();
    for i in -4..=4 {
        let a = 0.24 * f64::from(i);
        t.taper(&[at(a, 1.3), at(a, 1.58)], 0.045, 0.045, INK).flat();
    }
    let a = 0.96 * says.min(1.08);
    t.taper(&[hub, at(a, 1.5)], 0.12, 0.06, INK)
        .flat()
        .dot(hub, 0.2, INK)
        .flat();
    let lamp = (1.42, -0.62);
    t.dot(lamp, 0.24, mix(hex(0x5a6b4a), SOUR, lit));
    fx.tool(t);
    if lit > 0.0 {
        fx.glow(
            up(off(c, roll, lamp.0 * k, -lamp.1 * k), MID + 0.7),
            1.1,
            SOUR,
            0.5 * lit,
        );
    }
}

/// The point the ball at `p` is drawn out to, `k` of it there, in its own glass: up the screen, or down (`up_` -1).
fn thorn(fx: &mut Fx, p: P, up_: f64, k: f64, glass: Col) {
    if k < 0.08 {
        return;
    }
    let (w, y) = (0.74 * (1.0 - 0.2 * k), 1.0 + 0.32 * k);
    let tip = y + 1.35 * k + 1.1 * (k - 0.8).max(0.0) / 0.4;
    let mut t = Tool::new(Place::facing(up(p, LOW + 0.3), 0.0).scaled(1.0, up_));
    t.slab(
        &[
            (-w, 0.35),
            (-0.62 * w, 0.82 * y),
            (-0.2, lerp(y, tip, 0.4)),
            (0.0, tip),
            (0.2, lerp(y, tip, 0.4)),
            (0.62 * w, 0.82 * y),
            (w, 0.35),
        ],
        glass,
    );
    t.taper(&[(-0.3 * w, y), (-0.03, lerp(y, tip, 0.7))], 0.07, 0.03, WHITE)
        .flat();
    fx.tool(t);
}

/// A gleam, four points, `k` big.
fn gleam(fx: &mut Fx, p: P, k: f64, roll: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(p, MID + 1.0), roll).scaled(k, k));
    let pts: Vec<P> = (0..8)
        .map(|i| {
            polar(
                (0.0, 0.0),
                TAU * f64::from(i) / 8.0,
                if i % 2 == 0 { 1.0 } else { 0.24 },
            )
        })
        .collect();
    t.slab(&pts, WHITE).hot();
    fx.tool(t);
}

fn tuning_a(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let c = polar(touch, way, 1.0);
    // it hangs over its player, where there is room
    let over = if s.me.1 > 5.0 { -1.0 } else { 1.0 };
    let knock = bump(s.on(-3.72, -3.36));
    let rest = (s.me.0 - 0.3 * s.dir(), s.me.1 + over * (3.5 - 0.72 * knock));
    let rung = s.since(-3.54);
    let hum = |k: f64| k * sin(88.0 * s.t);
    if s.b < THROWN {
        // knocked on its own player's glass, and it sings; then it is drawn back like a hatchet
        let back = eio(s.on(-2.3, THROWN - 0.05));
        let down = if over < 0.0 { PI / 2.0 } else { -PI / 2.0 };
        let a = turn(down, shot.way, 0.4 * eio(s.on(-3.3, -2.5))) - s.dir() * 1.5 * back;
        let at = off(rest, shot.way, -0.9 * back, 0.0);
        let rings = fade(rung, 1.9);
        Fork {
            k: pop(s.on(-4.05, -3.75)),
            hum: hum(0.16 * rings),
            sad: 0.0,
        }
        .draw(fx, up(at, MID + 0.5), a);
        if rung > 0.0 {
            for i in 0..4 {
                let u = seg(rung, 0.13 * f64::from(i), 0.13 * f64::from(i) + 0.75);
                fx.paper()
                    .ring(at, 1.8 + 4.2 * eo(u), 0.14, INK, 0.5 * bump(u) * (1.0 - u));
            }
            fx.pose(
                s.who,
                Pose {
                    off: (0.0, -over * 0.22 * ring(rung + 0.06, 3.4, 0.45)),
                    ..Pose::REST
                },
            );
        }
        return;
    }
    // thrown: it whirls over the page, and its prongs are in front when it is there
    let end = ends(s);
    let (there, held) = match end {
        Ends::Tuned => ((c, way), 0.0),
        Ends::Fondue => (((c.0, c.1 - PERCH), dips(s)), -DUNK),
        Ends::Pancake => ((c, lies(s)), 0.0),
    };
    if s.b < held {
        let mut pts = vec![off(rest, shot.way, -0.9, 0.0)];
        pts.extend((1..=11).map(|i| shot.at(f64::from(i) / 12.0).0));
        pts.push(there.0);
        let u = seg(s.b, THROWN, held);
        let left = 1.0 - seg(s.b, THROWN, held - 0.36);
        let at = along_path(&pts, u * (0.5 + 0.5 * u)).0;
        let a = there.1 - s.dir() * TAU * 2.25 * left;
        Fork {
            k: 1.0,
            hum: hum(0.07),
            sad: 0.0,
        }
        .draw(fx, up(at, MID + 1.0), a);
        for side in [0.0, PI] {
            let (from, to) = (a + side + s.dir() * 1.9, a + side + s.dir() * 0.25);
            fx.arc3(
                up(at, MID + 0.9),
                2.6,
                from.min(to),
                from.max(to),
                0.16,
                WHITE,
                0.55 * (1.0 - s.on(-0.8, -0.45)),
            );
        }
    }
    match end {
        Ends::Tuned if s.b >= 0.0 => tunes(fx, s, c, way),
        Ends::Fondue => fondue(fx, s, c),
        Ends::Pancake if s.b >= 0.0 => tosses(fx, s, c),
        _ => {}
    }
}

/// The third way: eek, eek, eek, until the tuner is pleased; and then it lets go, and all was for nothing.
fn tunes(fx: &mut Fx, s: &Strike, c: P, way: f64) {
    let (deg, says) = tuned(s);
    let last = TURNS[2].1;
    let (hand, desk) = handed(s, c, way, last);
    let gone = s.since(LETS_GO);
    let hum = |k: f64| k * sin(88.0 * s.t);
    // it lets go backwards, along its own handle
    let a = way + hand * if gone > 0.0 { last } else { deg } * PI / 180.0;
    let on = polar(c, a, -1.9 * eo(seg(gone, 0.0, 0.3)));
    Fork {
        k: 1.0 - ei(s.on(3.35, 3.7)),
        hum: hum(0.07 * (1.0 - s.on(0.0, 0.2)) + 0.12 * fade(s.age, 0.35) + 0.1 * fade(gone, 0.4)),
        sad: eio(seg(gone, 0.42, 0.75)),
    }
    .draw(fx, up(on, MID + 0.2), a);
    let Some(b) = s.blows.first() else { return };
    let empty = popped_since(s, b.ball);
    // eek: each turn is drawn beside the ball as a mechanic would draw it
    for (i, (from, to, _)) in TURNS.into_iter().enumerate() {
        let u = s.since(from);
        let was = if i == 0 { 0.0 } else { TURNS[i - 1].1 };
        if u > 0.0 && f64::abs(to - was) > 5.0 && empty.is_none() {
            let on = if to > was { hand } else { -hand };
            let a0 = way + 0.5;
            let far = on * 1.5 * eo(seg(u, 0.0, 0.14));
            let a = fade(u, 0.5);
            let mut pen = fx.paper();
            for side in [0.0, PI] {
                let tip = polar(c, a0 + side + far, 2.05);
                pen.arc(c, 2.05, 0.15, a0 + side, a0 + side + far, INK, 0.85 * a);
                let back = a0 + side + far - on * PI / 2.0;
                pen.line(tip, polar(tip, back + 0.6, 0.55), 0.15, INK, 0.85 * a);
                pen.line(tip, polar(tip, back - 0.6, 0.55), 0.15, INK, 0.85 * a);
            }
        }
    }
    let lets_go = 1.0 - s.on(LETS_GO + 0.1, LETS_GO + 0.2);
    let (mut needle, lit) = if let Some(age) = empty {
        // nobody there who could be out of tune: so it is pleased at last
        (
            lerp(FLAT, 0.0, pop(seg(age, 0.1, 0.45))),
            pop(seg(age, 0.45, 0.55)) * lets_go,
        )
    } else {
        (says, pop(s.on(PLEASED, PLEASED + 0.12)) * lets_go)
    };
    if empty.is_none() {
        let trembles = if gone > 0.0 {
            0.0
        } else {
            0.03 * (1.0 - s.on(PLEASED - 0.1, PLEASED))
        };
        let shake = trembles * sin(75.0 * s.t);
        let is = shape(s, says);
        let p = Pose {
            roll: hand * deg,
            off: (shake, 0.5 * shake),
            squash: if is < 0.0 { 0.5 * is } else { 0.44 * is },
            way: PI / 2.0,
            ..Pose::REST
        };
        let at = (c.0 + p.off.0, c.1 + p.off.1);
        // (its point is on the side where the tuner is not)
        let points = if desk.1 > c.1 { 1.0 } else { -1.0 };
        if is > 0.0 {
            thorn(fx, at, points, is.min(1.2), b.glass);
        }
        fx.pose(b.ball, p);
        gleam(
            fx,
            (c.0 - 0.62, c.1 - 0.62),
            1.15 * bump(s.on(PLEASED, PLEASED + 0.8)),
            0.6 * s.on(PLEASED, 2.6),
        );
    }
    let k = pop(s.on(0.06, 0.3)) * (1.0 - ei(s.on(3.7, 4.0)));
    if k > 0.05 {
        let jogs: f64 = TURNS.iter().map(|&(at, _, _)| ring(s.since(at), 4.0, 0.3)).sum();
        let hops = 0.35 * bump(s.on(PLEASED, PLEASED + 0.3));
        needle = (needle + 0.05 * sin(41.0 * s.t) * (1.0 - lit)).clamp(-1.0, 1.12);
        tuner(
            fx,
            along(c, desk, 1.0 + 0.35 * hops),
            polar(c, angle(c, desk), 0.9),
            k,
            0.12 * jogs + 0.1 * ring(gone, 3.0, 0.5),
            needle,
            lit.clamp(0.0, 1.0),
        );
    }
}

// (the first way: fondue)

const ENAMELLED: Col = hex(0xe5402e);
const ENAMELLED_LO: Col = hex(0x98222a);
const CHEESE: Col = hex(0xffd84f);
const CHEESE_HI: Col = hex(0xfff2ae);
/// How long before the one the fork has it and drives it down; how far over the pot it stood until then, balls.
const DUNK: f64 = 0.16;
const PERCH: f64 = 1.5;
/// When it is hauled up, a pull a beat's half and each higher, and when the cheese hauls it back.
const HAULS: [(f64, f64); 3] = [(1.0, 1.15), (1.5, 1.0), (2.0, 0.85)];
const BACK: f64 = 2.45;

/// The way the fork points as it dips: down, its handle up on its player's side (what the blow took stands on the other).
fn dips(s: &Strike) -> f64 {
    PI / 2.0 - 0.42 * s.dir()
}

/// The pot round the ball at `c`, `k` of its size, turned by `roll`: what is behind the ball, or before it (`front`).
fn pot(fx: &mut Fx, s: &Strike, c: P, roll: f64, k: f64, front: bool) {
    if k < 0.04 {
        return;
    }
    let h = if front { MID + 0.45 } else { LOW + 0.2 };
    let mut t = Tool::new(Place::facing(up((c.0, c.1 + 1.0), h), roll).scaled(k * s.dir(), k));
    let edge = |rx: f64, ry: f64, y: f64, a0: f64, n: i32| -> Vec<P> {
        (0..=n)
            .map(|i| {
                let a = a0 + PI * f64::from(i) / f64::from(n);
                (rx * cos(a), y + ry * sin(a))
            })
            .collect()
    };
    if !front {
        // the burner's flame and legs, the far wall, the cheese
        t.taper(&[(-1.0, -1.0), (-1.45, -1.95)], 0.13 * k, 0.13 * k, SILVER)
            .taper(&[(1.0, -1.0), (1.45, -1.95)], 0.13 * k, 0.13 * k, SILVER);
        for (x, w, tall) in [(0.0, 0.62, 1.15), (-0.62, 0.4, 0.75), (0.62, 0.4, 0.78)] {
            let f = tall * (0.85 + 0.2 * sin(23.0 * s.t + 5.0 * x));
            t.slab(
                &smooth(
                    &[
                        (x - 0.6 * w, -1.95),
                        (x - 0.5 * w, -1.95 + 0.45 * f),
                        (x + 0.1 * w, -1.95 + f),
                        (x + 0.5 * w, -1.95 + 0.45 * f),
                        (x + 0.6 * w, -1.95),
                        (x - 0.6 * w, -1.95),
                    ],
                    2,
                ),
                hex(0x3fb4ff),
            )
            .slab(
                &[
                    (x - 0.26 * w, -1.95),
                    (x + 0.04 * w, -1.95 + 0.5 * f),
                    (x + 0.26 * w, -1.95),
                ],
                hex(0xd9f6ff),
            )
            .flat();
        }
        t.oval((0.0, 0.5), 2.15, 0.66, ENAMELLED_LO)
            .taper(&edge(2.12, 0.64, 0.5, 0.0, 12), 0.13 * k, 0.13 * k, ENAMEL)
            .oval((0.0, 0.42), 1.92, 0.5, CHEESE)
            .flat()
            .oval((-0.9, 0.62), 0.6, 0.12, CHEESE_HI)
            .flat();
        // it bubbles
        for i in 0..3u64 {
            let u = (0.9 * s.t + 0.37 * i as f64).fract();
            let x = [-1.35, 1.25, 0.75][i as usize];
            t.dot((x, 0.5 + 0.1 * u), 0.24 * bump(u) * k, CHEESE_HI);
        }
        fx.tool(t);
        return;
    }
    t.taper(&[(2.0, 0.12), (3.5, 0.5)], 0.24 * k, 0.17 * k, hex(0xd9994f));
    // the cheese before the ball, and the wall before that
    let mut lap: Vec<P> = (0..=10)
        .map(|i| {
            let x = 1.86 - 0.372 * f64::from(i);
            (x, 0.44 + 0.05 * sin(4.0 * x + 6.0 * s.t))
        })
        .collect();
    lap.extend(edge(1.95, 0.6, 0.42, PI, 10));
    t.slab(&lap, CHEESE).flat();
    let mut wall = edge(2.15, 0.66, 0.5, PI, 12);
    wall.extend([
        (2.06, -0.3),
        (1.75, -0.86),
        (1.1, -1.2),
        (-1.1, -1.2),
        (-1.75, -0.86),
        (-2.06, -0.3),
    ]);
    t.slab(&wall, ENAMELLED);
    t.taper(
        &[(-1.62, -0.35), (-1.35, -0.75), (-0.9, -0.95)],
        0.1 * k,
        0.07 * k,
        hex(0xff9a80),
    )
    .flat();
    t.taper(&edge(2.12, 0.64, 0.5, PI, 12), 0.13 * k, 0.13 * k, ENAMEL);
    // it has run over
    t.slab(
        &smooth(
            &[
                (0.55, 0.0),
                (0.62, -0.6),
                (0.82, -0.78),
                (1.0, -0.56),
                (1.06, -0.24),
                (1.2, -0.46),
                (1.38, -0.34),
                (1.42, 0.12),
                (0.95, 0.06),
                (0.55, 0.0),
            ],
            2,
        ),
        CHEESE,
    );
    fx.tool(t);
}

/// The cheese on the ball at `p`: up to its middle from below, in drops; and what fell on its head, `k` of it.
fn coat(fx: &mut Fx, p: P, h: f64, low: f64, top: f64, wide: f64) {
    if low > 0.05 {
        let mut t = Tool::new(Place::facing(up(p, h), 0.0).scaled(wide, 1.0));
        let y = lerp(-1.0, 0.02, low);
        let mut pts: Vec<P> = (0..=8)
            .map(|i| {
                let x = 0.98 - 0.245 * f64::from(i);
                (x, y + 0.12 * sin(5.0 * x + 1.0))
            })
            .collect();
        for (x, long) in [(-0.86_f64, 0.0), (-0.52, 0.5), (0.0, 0.32), (0.5, 0.55), (0.86, 0.0)] {
            let foot = -(1.0 - (0.9 * x) * (0.9 * x)).max(0.0).sqrt();
            pts.extend([(x - 0.13, foot), (x, foot - long * low), (x + 0.13, foot)]);
        }
        t.slab(&smooth(&pts, 2), CHEESE);
        t.taper(&[(-0.62, y - 0.3), (-0.3, y - 0.55)], 0.08, 0.05, CHEESE_HI)
            .flat();
        fx.tool(t);
    }
    if top > 0.05 {
        let mut t = Tool::new(Place::facing(up(p, h + 0.02), 0.0).scaled(wide, 1.0));
        let mut pts: Vec<P> = (0..=8)
            .map(|i| {
                let a = 0.35 + (PI - 0.7) * f64::from(i) / 8.0;
                (1.08 * cos(a), 1.08 * sin(a))
            })
            .collect();
        for (x, long) in [(-0.72, 0.5), (-0.34, 0.2), (0.05, 0.62), (0.42, 0.24), (0.76, 0.42)] {
            pts.extend([(x - 0.14, 0.5), (x, 0.5 - long * top), (x + 0.14, 0.5)]);
        }
        t.slab(&smooth(&pts, 2), CHEESE);
        t.taper(&[(-0.5, 0.78), (-0.1, 0.92)], 0.08, 0.05, CHEESE_HI).flat();
        fx.tool(t);
    }
}

/// The first way: a tuning fork is a fork. It dips the enemy in a pot of cheese, stirs, and hauls it up; the cheese
/// comes too, a pull, another pull; and has the last word.
fn fondue(fx: &mut Fx, s: &Strike, c: P) {
    let dir = s.dir();
    // which way it is hauled: up, and away from the number
    let pull: P = (-0.8 * dir, -0.8);
    let ball = s.blows.first().map(|b| (b.ball, b.glass));
    let empty = ball.and_then(|b| popped_since(s, b.0));
    // the pot slides in under it, and it hops up
    let comes = eo(s.on(-1.45, -0.85));
    let goes = ei(s.on(3.05, 3.5));
    let slop = ring(s.since(-0.85), 3.0, 0.5) * f64::from(s.b > -0.85) + 0.8 * ring(s.since(BACK), 3.0, 0.6);
    let k = pop(s.on(-1.45, -1.1)) * (1.0 - goes);
    let here = along((c.0 - 5.0 * dir, c.1 + 2.6), c, comes);
    pot(fx, s, here, 0.05 * dir * slop, k, false);
    pot(fx, s, here, 0.05 * dir * slop, k, true);
    // how high it hangs: on its hop, driven down, stirred, hauled up, hauled back
    let hop = eo(s.on(-1.25, -0.95)) * (1.0 - ei(s.on(-DUNK, 0.0)));
    let stirs = seg(s.b, 0.4, 0.95);
    let round = (0.62 * sin(TAU * stirs), 0.14 * (1.0 - cos(TAU * stirs)));
    let hauled: f64 = HAULS
        .iter()
        .map(|&(at, far)| far * pop(s.on(at, at + 0.26)) - 0.3 * far * eio(s.on(at + 0.26, at + 0.5)))
        .sum();
    let back = ei(s.on(BACK - 0.12, BACK));
    let high = hauled * (1.0 - back);
    let there = (c.0 + round.0 + pull.0 * high, c.1 + round.1 + pull.1 * high);
    let strains = 0.05 * seg(high, 1.4, 2.4) * sin(90.0 * s.t);
    let left = s.since(BACK - 0.12);
    // the fork: with it until then
    if s.b >= -DUNK {
        let a = dips(s) + 0.16 * dir * sin(TAU * stirs);
        let at = if s.b < BACK - 0.12 {
            (there.0 + strains, there.1 - PERCH * hop)
        } else {
            // it still has nothing in its prongs, and looks at that
            let top = (c.0 + pull.0 * hauled, c.1 + pull.1 * hauled);
            let u = ei(s.on(2.95, 3.45)) * 6.0 + 0.8 * eo(seg(left, 0.0, 0.12));
            (top.0 + pull.0 * u, top.1 + pull.1 * u)
        };
        Fork {
            k: 1.0,
            hum: 0.14 * fade(left, 0.7) * sin(88.0 * s.t),
            sad: 0.9 * eio(seg(left, 0.35, 0.6)),
        }
        .draw(fx, up(at, MID + 0.15 + if high > 0.3 { 0.5 } else { 0.0 }), a);
    }
    // the strings between it and the pot: the side ones break
    if high > 0.12 {
        let top = there.1 + 0.7;
        for (i, x) in [-0.52, 0.5, 0.0].into_iter().enumerate() {
            let breaks = [1.62, 1.55, 9.0][i];
            let (p, q) = ((there.0 + strains + x, top), (c.0 + 1.35 * x, c.1 + 0.62));
            let w = if i == 2 { 0.3 } else { 0.17 };
            let thin = (1.0 / (1.0 + 0.75 * high)).max(0.34);
            let pts: Vec<(P, f64)> = (0..=10)
                .map(|j| {
                    let v = f64::from(j) / 10.0;
                    (along(p, q, v), w * lerp(1.25, thin, bump(v)))
                })
                .collect();
            if s.b < breaks {
                fx.pipe(MID + 0.3, &pts, CHEESE, 0.35);
            } else {
                // what is left of it hangs down, and gets shorter
                let left = 1.0 - s.on(breaks, breaks + 0.5);
                let n = (4.0 * left) as usize;
                if n > 1 {
                    fx.pipe(MID + 0.3, &pts[..n], CHEESE, 0.35);
                }
            }
        }
    }
    // splotch, twice
    for (at, r) in [(0.0, 3.4), (BACK, 3.9)] {
        let u = seg(if at > 0.0 { s.since(at) } else { s.age }, 0.0, 0.42);
        if s.b >= at && u < 1.0 {
            // (behind the ball: it is what one is to see)
            fx.crown(up((c.0, c.1 + 0.1), LOW + 0.3), r, 0.12 + 0.88 * u, CHEESE, s.seed + 1);
            fx.splash(
                up((c.0, c.1 + 0.3), MID + 0.7),
                Some(-PI / 2.0),
                if at > 0.0 { s.since(at) } else { s.now },
                0.8,
                12,
                8.0,
                CHEESE,
                s.seed + 2,
            );
        }
    }
    // drops off it as it hangs there
    for i in 0..4u64 {
        let u = seg(s.since(1.2 + 0.32 * i as f64), 0.0, 0.32);
        if u > 0.0 && u < 1.0 && s.b < BACK + 0.2 {
            let x = there.0 + [0.55, -0.5, 0.35, -0.3][i as usize];
            let y = lerp(there.1 + 1.0, c.1 + 0.7, ei(u));
            fx.band(
                MID + 0.35,
                vec![((x, y - 0.3), 0.04), ((x, y), 0.15), ((x, y + 0.1), 0.05)],
                CHEESE,
                0.0,
                true,
                1.0,
            );
        }
    }
    let Some((ball, _)) = ball.filter(|_| empty.is_none()) else {
        return;
    };
    let fear = 0.06 * s.on(-1.0, -0.7) * f64::from(s.b < -DUNK) * sin(80.0 * s.t);
    let off_ = (
        round.0 + strains + fear + pull.0 * high,
        round.1 + pull.1 * high - PERCH * hop,
    );
    // it is drawn out as it is hauled, and pressed as it goes in again
    let long = 0.1 * seg(high, 0.4, 2.0) + 0.16 * bump(s.on(BACK - 0.14, BACK)) - 0.24 * fade(s.since(BACK), 0.2);
    fx.pose(
        ball,
        Pose {
            off: off_,
            lift: 0.9 * hop,
            roll: 26.0 * dir * sin(TAU * stirs),
            squash: long,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let wipes = 1.0 - eio(s.on(3.2, 3.6));
    let low = seg(s.b, 0.0, 0.1) * wipes * f64::from(s.b > 0.0);
    let hat = pop(s.on(BACK + 0.1, BACK + 0.32)) * wipes;
    coat(
        fx,
        (c.0 + off_.0, c.1 + off_.1),
        MID + 0.25,
        low * if high > 0.1 || s.b > BACK { 1.0 } else { 0.55 },
        hat,
        1.0 - 0.5 * long,
    );
}

// (the second way: pancakes)

const BATTER: Col = hex(0xffe2a2);
const BROWNED: Col = hex(0xe39a45);
const SYRUP: Col = hex(0x9c4a12);
/// When it is tossed and when it is down again; and when it has got its breath back.
const TOSS: (f64, f64) = (0.3, 1.12);
const PUFFS: f64 = 2.45;

/// The way the fork lies as it holds a pancake: level, its handle over at its player's side.
fn lies(s: &Strike) -> f64 {
    if s.dir() > 0.0 { -0.3 } else { PI + 0.3 }
}

/// A plate of three pancakes, the top one's top 1.0 under `c`, `k` of its size, pressed by `flat`; `runs` how far the
/// syrup has run down them.
fn stack(fx: &mut Fx, c: P, k: f64, flat: f64, runs: f64) {
    if k < 0.04 {
        return;
    }
    let mut t = Tool::new(Place::facing(up((c.0, c.1 + 1.3), LOW + 0.4), 0.0).scaled(k, k));
    t.oval((0.0, -1.02), 2.9, 0.56, WHITE)
        .oval((0.0, -0.96), 2.25, 0.38, hex(0xcfd9e6))
        .flat();
    for (i, x) in [0.1, -0.12, 0.05].into_iter().enumerate() {
        let y = -0.72 + 0.44 * i as f64 * (1.0 - flat);
        let fat = 1.0 + 0.1 * flat;
        t.oval((x, y - 0.1), 1.95 * fat, 0.46, BATTER)
            .oval((x, y + 0.1), 1.9 * fat, 0.42, BROWNED)
            .flat();
    }
    let y = -0.72 + 0.88 * (1.0 - flat) + 0.1;
    if runs > 0.02 {
        // the syrup: a pool on top, and fat drops down their front
        let mut pool: Vec<P> = (0..=10)
            .map(|i| {
                let a = PI * f64::from(i) / 10.0;
                (1.62 * cos(a), y + 0.24 * sin(a))
            })
            .collect();
        for (x, long) in [(-1.25_f64, 0.9), (-0.7, 0.5), (-0.1, 1.25), (0.5, 0.62), (1.05, 1.05)] {
            let foot = y - 0.3 * (1.0 - (x / 1.7) * (x / 1.7)).max(0.0).sqrt();
            pool.extend([
                (x - 0.2, foot),
                (x - 0.17, foot - 0.7 * long * runs),
                (x, foot - long * runs),
                (x + 0.17, foot - 0.7 * long * runs),
                (x + 0.2, foot),
            ]);
        }
        t.slab(&smooth(&pool, 2), SYRUP);
        t.taper(&[(-1.1, y + 0.06), (-0.5, y + 0.14)], 0.06 * k, 0.05 * k, hex(0xf2b066))
            .flat();
    }
    fx.tool(t);
}

/// A pat of butter, its middle at `p`.
fn butter(fx: &mut Fx, p: P3, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(p, roll).scaled(1.3 * k, 1.3 * k));
    t.slab(&[(-0.5, 0.1), (0.0, -0.14), (0.5, 0.1), (0.0, 0.34)], hex(0xfffbd0))
        .slab(&[(-0.5, 0.1), (0.0, -0.14), (0.0, -0.46), (-0.5, -0.22)], hex(0xffe45e))
        .flat()
        .slab(&[(0.5, 0.1), (0.0, -0.14), (0.0, -0.46), (0.5, -0.22)], hex(0xf5c33a))
        .flat();
    fx.tool(t);
}

/// The second way: flat it is, quite flat; tossed, over in the air, and down on a plate of others like it, with butter and
/// syrup. The fork is hungry; and then the pancake gets its breath back.
fn tosses(fx: &mut Fx, s: &Strike, c: P) {
    let dir = s.dir();
    let ball = s.blows.first().map(|b| b.ball);
    let empty = ball.is_none_or(|b| popped_since(s, b).is_some());
    let flies = s.on(TOSS.0, TOSS.1);
    let flop = s.since(TOSS.1);
    let puffs = s.since(PUFFS);
    // the plate comes from below on the side of the player, and is there in time
    let comes = eo(s.on(0.45, 0.95));
    let goes = ei(s.on(3.1, 3.5));
    let k = pop(s.on(0.45, 0.75)) * (1.0 - goes);
    let plate = along((c.0 - 4.5 * dir, c.1 + 3.0), c, comes);
    let flat = 0.3 * fade(flop, 0.22) + 0.1 * bump(seg(puffs, 0.0, 0.2));
    let runs = eo(s.on(1.72, 2.5));
    stack(fx, plate, k, flat, runs);
    if flop > 0.0 {
        fx.dust((c.0, c.1 + 1.0), 2.6, seg(flop, 0.0, 0.5), s.seed + 4);
    }
    // the fork: a flick of the wrist; it waits; it bites; and there is nothing in its prongs
    let level = lies(s);
    let wrist = 0.9 * bump(s.on(TOSS.0 - 0.18, TOSS.0 + 0.04)) - 1.3 * bump(s.on(TOSS.0, TOSS.0 + 0.36));
    let waits = eio(s.on(0.62, 0.95));
    let lunges = ei(s.on(PUFFS - 0.2, PUFFS));
    let licks = 0.16 * sin(TAU * 2.0 * s.b) * f64::from(s.b > 1.3 && s.b < PUFFS - 0.3);
    let thrown = eo(seg(puffs, 0.0, 0.25));
    let away = polar(c, level, -4.4 - licks);
    let at = along(c, (away.0, away.1 - 0.9), waits * (1.0 - 0.64 * lunges));
    let u = ei(s.on(3.0, 3.5));
    Fork {
        k: 1.0 - 0.3 * u,
        hum: (0.1 * fade(s.age, 0.35) + 0.2 * fade(puffs, 0.6)) * sin(88.0 * s.t),
        sad: eio(seg(puffs, 0.3, 0.6)),
    }
    .draw(
        fx,
        up(
            (at.0 - dir * (1.6 * thrown + 7.0 * u), at.1 + wrist - 0.4 * thrown),
            MID + if s.b < TOSS.0 { 0.1 } else { 0.9 },
        ),
        level - dir * (0.5 * bump(s.on(TOSS.0 - 0.05, TOSS.0 + 0.4)) - 0.5 * waits),
    );
    let sits = 0.42 * seg(flies, 0.4, 1.0) * (1.0 - eio(s.on(3.1, 3.5)));
    if !empty && s.b > 1.72 && s.b < PUFFS {
        // the syrup on it: a cap that runs down
        let w = 0.95 * eo(s.on(1.72, 2.1));
        let mut t = Tool::new(Place::facing(up((c.0, c.1 + sits), MID + 0.4), 0.0));
        let mut cap: Vec<P> = (0..=8)
            .map(|i| {
                let a = PI * f64::from(i) / 8.0;
                (w * cos(a), 0.16 + 0.3 * sin(a))
            })
            .collect();
        for (x, long) in [(-0.7, 0.34), (-0.3, 0.16), (0.12, 0.46), (0.6, 0.26)] {
            cap.extend([(w * x - 0.13, 0.1), (w * x, 0.1 - long * runs), (w * x + 0.13, 0.1)]);
        }
        t.slab(&smooth(&cap, 2), SYRUP);
        fx.tool(t);
    }
    // butter
    let falls = ei(s.on(1.2, 1.5));
    let rests = c.1 + if empty { 0.85 } else { 0.3 };
    if s.b > 1.2 {
        let v = s.on(PUFFS, PUFFS + 0.85);
        let p = (
            c.0 - dir * 4.4 * v,
            lerp(c.1 - 7.0, rests, falls) - 3.2 * bump(v) + 2.6 * v * v - 0.12 * bump(s.on(1.5, 1.66)),
        );
        butter(
            fx,
            up(p, MID + 1.4 + bump(v)),
            -dir * 5.0 * v + 0.12 * ring(s.since(1.5), 3.0, 0.4),
            1.0 - ei(s.on(3.1, 3.4)),
        );
    }
    let Some(ball) = ball.filter(|_| !empty) else { return };
    if flies > 0.0 && flies < 1.0 {
        for x in [-0.8, 0.8] {
            fx.streaks(
                up((c.0 + x - 1.7 * dir * bump(flies), c.1 - 0.2 - 2.6 * bump(flies)), MID),
                if flies < 0.5 { -PI / 2.0 } else { PI / 2.0 },
                1.8 * (1.0 - bump(flies)),
                0.4,
                WHITE,
                0.7,
            );
        }
    }
    // (from the edge it is as thin as a coin; from its face it is round)
    let face = sin(TAU * 1.25 * flies).abs();
    let was = pop(seg(s.age, 0.0, 0.12)) * f64::from(s.b >= 0.0);
    let lying = -0.46 * was * (1.0 - pop(seg(puffs, 0.0, 0.14)));
    let squash = if flies > 0.0 && flies < 1.0 {
        lerp(lying, 0.12, face)
    } else {
        lying - 0.08 * fade(flop, 0.16)
    };
    fx.pose(
        ball,
        Pose {
            off: (
                -1.7 * dir * bump(flies),
                sits - 3.1 * bump(flies) - 0.7 * bump(seg(puffs, 0.0, 0.3)),
            ),
            lift: 3.0 * bump(flies) + 0.7 * bump(seg(puffs, 0.0, 0.3)),
            roll: dir * 540.0 * eio(flies),
            squash: squash + 0.14 * ring(puffs - 0.1, 3.5, 0.5),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    fx.star(up((c.0, c.1 + 0.3), MID + 0.2), 1.9, hex(0xffd84a), puffs, s.seed + 6);
    fx.splash(up((c.0, c.1), MID + 0.6), None, puffs, 0.7, 9, 7.0, SYRUP, s.seed + 7);
}

/// How long ago a blow of this turn popped the ball `ball`, seconds: what is drawn on it goes with it.
fn popped_since(s: &Strike, ball: usize) -> Option<f64> {
    (s.blows.iter())
        .find(|b| b.ball == ball && b.popped && b.landed())
        .map(|b| b.age)
}

/// When the fork is thrown, beats from the one.
const THROWN: f64 = -1.6;

/// Which way round the fork turns the ball at `c` (1 clockwise), and where the tuner sits: the handle swings to one side
/// of the ball, the tuner has the other, and neither lies on somebody else if there is a way round it.
fn handed(s: &Strike, c: P, way: f64, ends_at: f64) -> (f64, P) {
    let room = |p: P, r: f64| {
        (s.foes.iter().filter(|f| dist(f.at, c) > 1.0))
            .map(|f| dist(f.at, p) - r)
            .fold(2.0, f64::min)
    };
    let mut best = (f64::MIN, 1.0, c);
    for (hand, over) in [(-s.dir(), -PI / 2.0), (s.dir(), PI / 2.0)] {
        let handle = room(polar(c, way + hand * ends_at * PI / 180.0, -4.2), 1.4);
        for lean in [0.0, 0.5, -0.5] {
            let at = polar(c, over + lean, 2.85);
            let on_page = (1.4..s.page.1 - 1.4).contains(&at.1);
            let fits = room(at, 2.7).min(handle) - lean.abs() * 0.1 - if on_page { 0.0 } else { 9.0 };
            if fits > best.0 {
                best = (fits, hand, at);
            }
        }
    }
    (best.1, best.2)
}

// ---- DOUBLE REED

/// When the blades shut on the way over the page, beats from the one: the last time on the ball. Then once crosswise.
const SNIPS: [f64; 4] = [-1.5, -1.0, -0.5, 0.0];
const CROSS: f64 = 1.0;
/// And what all that was for: four quick ones, right round, and the sheet unfolds.
const FRILLS: [f64; 4] = [1.5, 1.67, 1.83, 2.0];
/// How far before the ball's middle their pivot stops.
const PIVOT: f64 = 2.35;
/// How far open they lie on the ball's rim there, and how far they squeeze it, radians.
const RIM: f64 = 0.46;
const SQUEEZE: f64 = 0.33;

/// Two reeds bound with thread and crossed over a screw: scissors, their pivot at `p`, each blade `open` from `way`.
fn scissors(fx: &mut Fx, p: P, h: f64, way: f64, k: f64, open: f64) {
    if k < 0.04 {
        return;
    }
    let mut t = Tool::new(Place::along(up(p, h), way).scaled(k, k));
    for side in [-1.0, 1.0] {
        let (c, n) = (cos(open), side * sin(open));
        let q = |x: f64, y: f64| (x * c - side * y * n, x * n + side * y * c);
        // the handle: a staple of silver that ends in an open ring key
        let ring: Vec<P> = (0..=12)
            .map(|i| {
                let a = TAU * f64::from(i) / 12.0;
                q(-2.45 + 0.68 * cos(a), 0.12 + 0.58 * sin(a))
            })
            .collect();
        t.taper(&[q(0.0, 0.0), q(-1.8, 0.1)], 0.2, 0.17, SILVER).metal();
        t.taper(&ring, 0.17, 0.17, SILVER).metal();
        // the blade: narrow at the thread, wide at its scraped tip, its cutting edge straight
        t.slab(
            &[
                q(0.1, 0.0),
                q(3.3, 0.0),
                q(3.36, 0.42),
                q(2.7, 0.62),
                q(1.2, 0.46),
                q(0.1, 0.3),
            ],
            CANE,
        );
        t.slab(
            &[q(1.75, 0.03), q(3.27, 0.03), q(3.32, 0.41), q(2.7, 0.58), q(1.95, 0.5)],
            TIP,
        )
        .flat();
        t.taper(&[q(0.7, 0.24), q(2.75, 0.3)], 0.07, 0.03, CANE_LO).flat();
        for i in 0..4 {
            let x = 0.08 + 0.2 * f64::from(i);
            t.taper(
                &[q(x, -0.06), q(x, 0.4)],
                0.09,
                0.09,
                if i % 2 == 0 { THREAD } else { mix(THREAD, INK, 0.3) },
            )
            .flat();
        }
    }
    t.dot((0.0, 0.0), 0.24, SILVER_HI).metal();
    fx.tool(t);
}

/// Where the first ball tries to be, and where the dotted line has it, balls to the side of its place: it hops out of the
/// way, twice, and the line comes after it, twice. Then it gives up.
fn dodges(b: f64) -> f64 {
    1.25 * (pop(seg(b, -3.0, -2.75)) - 2.0 * pop(seg(b, -2.5, -2.22)) + eio(seg(b, -2.0, -1.72)))
}

/// The way the first cut takes: over the page, through the ball and out behind it.
fn dotted(s: &Strike, b: f64) -> Option<(Vec<P>, P, f64)> {
    let shot = s.shots.first()?;
    let (touch, way) = shot.at(1.0);
    let c = polar(touch, way, 1.0);
    let to = if s.blows.is_empty() { 0.0 } else { dodges(b) };
    let side = if s.dir() > 0.0 { -1.0 } else { 1.0 };
    let mut pts: Vec<P> = (0..=16)
        .map(|i| {
            let u = f64::from(i) / 16.0;
            off(shot.at(u).0, way, 0.0, side * to * eio(u))
        })
        .collect();
    pts.push(off(c, way, 0.0, side * to));
    pts.push(off(c, way, 2.3, side * to));
    Some((pts, c, way))
}

/// How far along that way the blades have cut, balls, `long` being where the ball is.
fn cut_to(b: f64, long: f64) -> f64 {
    let step = (long - 1.0) / SNIPS.len() as f64;
    let done: f64 = SNIPS.iter().map(|&at| eo(seg(b, at - 0.14, at))).sum();
    1.0 + step * done + if b >= -0.02 { 2.2 * eo(seg(b, -0.02, 0.08)) } else { 0.0 }
}

/// What the blades do to the page: the slit along the dotted line, and once they have cut crosswise the four corners that
/// fold back from under the ball.
fn slits(fx: &mut Fx, s: &Strike) {
    let Some((pts, c, way)) = dotted(s, 0.0) else { return };
    let long: f64 = pts.windows(2).map(|p| dist(p[0], p[1])).sum();
    let cut = cut_to(s.b, long - 2.3).min(long);
    if s.b > SNIPS[0] - 0.14 {
        let n = (cut / 0.6).ceil().max(1.0) as u32;
        let line: Vec<P> = (0..=n)
            .map(|i| along_path(&pts, lerp(0.9, cut, f64::from(i) / f64::from(n)) / long).0)
            .collect();
        let raised: Vec<P> = line.iter().map(|&p| (p.0, p.1 - 0.17)).collect();
        fx.paper()
            .stroke(&raised, 0.24, 0.05, hex(0xfff8e6), 1.0)
            .stroke(&line, 0.24, 0.08, DESK, 1.0);
    }
    let Some((c2, a2)) = second(s, c, way) else { return };
    let u = s.on(CROSS - 0.03, CROSS + 0.5);
    if u <= 0.0 {
        return;
    }
    // two cuts that cross: four corners curl back, each over its own foot, and stand up a little
    let r = 2.05;
    let turns = 0.86 * PI * eio(u);
    let square = [way, a2, way + PI, a2 + PI].map(|a| polar(c2, a, r));
    fx.hole(&square, s.seed);
    let mut pen = fx.paper();
    for i in 0..4 {
        let (p, q) = (square[i], square[(i + 1) % 4]);
        let foot = along(p, q, 0.5);
        let out = angle(c2, foot);
        let tip = polar(foot, out + 0.12 * rnd2(s.seed, i as u64), -dist(c2, foot) * cos(turns));
        let over = turns > PI / 2.0;
        // its back is paler than the page, and the lamp up on the left lights each corner its own way
        let lamp = 0.5 - 0.5 * cos(out - PI / 4.0);
        let col = if over {
            mix(hex(0xd9bf90), hex(0xfffaf0), lamp)
        } else {
            hex(0xe6d3a4)
        };
        if over {
            pen.poly(&[p, q, polar(tip, 0.9, 0.42)], hex(0x5a4030), 0.4);
        }
        pen.poly(&[p, q, tip], col, 1.0)
            .line(p, tip, 0.08, hex(0x7a5a3c), 0.9)
            .line(q, tip, 0.08, hex(0x7a5a3c), 0.9)
            .line(p, q, 0.09, hex(0xa98a5c), 0.8);
    }
}

/// What stays of it.
fn cut_open(fx: &mut Fx, s: &Strike) {
    slits(fx, s);
}

/// What the blades made of a folded sheet: a snowflake of paper round `c`, `open` how far it has unfolded (0 to 1), turned
/// by `roll`, `k` of its size.
fn snowflake(fx: &mut Fx, c: P, open: f64, roll: f64, k: f64) {
    if open <= 0.0 || k < 0.05 {
        return;
    }
    const SHEET: Col = hex(0xfffaf0);
    // (it was folded twice: once across, once down)
    let across = lerp(0.1, 1.0, pop(seg(open, 0.0, 0.5)));
    let down = lerp(0.1, 1.0, pop(seg(open, 0.45, 1.0)));
    let mut t = Tool::new(Place::facing(up(c, LOW + 0.1), roll).scaled(k * across, k * down));
    let at = |i: f64, r: f64| polar((0.0, 0.0), TAU * i / 6.0 + PI / 6.0, r);
    // (twice over: the second time without the ink, so that it is one piece)
    for inked in [true, false] {
        for i in 0..6 {
            let i = f64::from(i);
            let cuts = [
                vec![at(i, 0.5), at(i, 3.75)],
                vec![at(i - 0.2, 3.55), at(i, 2.85), at(i + 0.2, 3.55)],
                vec![at(i - 0.3, 2.75), at(i, 2.0), at(i + 0.3, 2.75)],
                vec![at(i, 1.5), at(i + 0.5, 1.85), at(i + 1.0, 1.5)],
                vec![at(i + 0.5, 1.85), at(i + 0.5, 2.35)],
            ];
            for cut in &cuts {
                t.taper(cut, 0.2 * k, 0.2 * k, SHEET);
                if !inked {
                    t.flat();
                }
            }
            t.dot(at(i + 0.5, 2.5), 0.3 * k, SHEET);
            if !inked {
                t.flat();
            }
        }
    }
    fx.tool(t);
}

/// Where the second shot goes, and from where the blades take it: a quarter round, or on to who stands there now.
fn second(s: &Strike, c: P, way: f64) -> Option<(P, f64)> {
    let (touch, on) = s.shots.get(1)?.at(1.0);
    let c2 = polar(touch, on, 1.0);
    if dist(c, c2) > 1.2 {
        return Some((c2, angle(c, c2)));
    }
    // (their handles need the room of the page's far half)
    let quarter = way + PI / 2.0;
    let down = (c.1 < 0.5 * s.page.1) == (sin(quarter) < 0.0);
    Some((c, if down { quarter } else { way - PI / 2.0 }))
}

fn double_reed(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let Some((pts, c, way)) = dotted(s, s.b + if s.b < -1.6 { -0.3 } else { 0.0 }) else {
        return;
    };
    let long: f64 = pts.windows(2).map(|p| dist(p[0], p[1])).sum();
    let prints = eo(s.on(-4.05, -3.15)) * long;
    let cut = cut_to(s.b, long - 2.3);
    let hit = s.blows.first().filter(|b| !b.popped || !b.landed());
    if s.b < 0.0 {
        slits(fx, s);
    }
    // CUT HERE: a dotted line, over whoever stands there too
    let step = 0.78;
    let n = (long / step) as u32;
    let mut on_glass = Tool::new(Place::page(MID + 0.05));
    for i in 2..=n {
        let d = step * f64::from(i);
        if d > prints || d < cut + if s.b > SNIPS[0] - 0.14 { 0.0 } else { -9.0 } {
            continue;
        }
        let (p, a) = along_path(&pts, d / long);
        let k = 0.44 * pop(seg(prints - d, 0.0, 1.2));
        let near = (long - 2.3 - d).abs();
        if hit.is_some() && near < 1.0 {
            on_glass.taper(
                &[off(p, a, -0.38 * k, 0.0), off(p, a, 0.38 * k, 0.0)],
                0.08,
                0.08,
                WHITE,
            );
        } else {
            fx.paper()
                .line(off(p, a, -0.5 * k, 0.0), off(p, a, 0.5 * k, 0.0), 0.17, INK, 0.95);
        }
    }
    if s.age < 0.0 {
        fx.tool(on_glass);
    }
    // the coupon's own tiny scissors
    let icon = pop(s.on(-3.9, -3.6)) * (1.0 - s.on(-1.95, -1.75));
    if icon > 0.05 {
        let (p, a) = along_path(&pts, 1.75 / long);
        let bites = 0.32 + 0.22 * sin(9.0 * s.t);
        let mut pen = fx.paper();
        for side in [-1.0, 1.0] {
            let q = |x: f64, y: f64| off(p, a + side * bites, icon * x, icon * side * y);
            pen.line(q(-0.5, 0.0), q(0.85, 0.0), 0.13, INK, 0.95)
                .ring(q(-0.72, 0.12), 0.24 * icon, 0.12, INK, 0.95);
        }
    }
    // the ball sees it coming
    if let Some(b) = hit.filter(|b| !b.landed()) {
        let side = if s.dir() > 0.0 { -1.0 } else { 1.0 };
        let hop = |b0: f64, b1: f64| bump(s.on(b0, b1));
        let fear = 0.05 * s.on(-1.9, -1.0) * sin(83.0 * s.t);
        fx.pose(
            b.ball,
            Pose {
                off: off((fear, 0.0), way, 0.0, side * dodges(s.b)),
                lift: 0.55 * (hop(-3.0, -2.75) + hop(-2.5, -2.22) + 0.5 * hop(-2.0, -1.72)),
                ..Pose::REST
            },
        );
    }
    // the blades: snip by snip along it, on the ball, a quarter round it, and once more
    let next = second(s, c, way);
    let shut = |at: f64| ei(seg(s.b, at - 0.17, at)) * (1.0 - eo(seg(s.b, at + 0.07, at + 0.27)));
    let on_ball = |at: f64| lerp(RIM, SQUEEZE, bump(seg(s.since(at), 0.0, 0.16)));
    let wide = 0.62;
    let mut open = wide;
    for at in &SNIPS[..3] {
        open = lerp(open, 0.04, shut(*at));
    }
    let step = (long - 3.3) / SNIPS.len() as f64;
    let run: f64 = SNIPS.iter().map(|&at| eio(seg(s.b, at - 0.42, at - 0.12))).sum();
    let mut far = lerp(-0.6, 0.0, pop(s.on(-1.95, -1.7))) + step * run;
    far = lerp(far, long - 2.3 - PIVOT, seg(run, 3.0, 4.0));
    let (mut p, mut a) = along_path(&pts, (far.max(0.0) / long).clamp(0.0, 1.0));
    a = turn(a, way, seg(run, 2.6, 3.6));
    let grips = |at: f64| s.on(at - 0.17, at) * (1.0 - s.on(at + 0.16, at + 0.34));
    open = lerp(open, on_ball(0.0), grips(0.0));
    if let Some((c2, a2)) = next {
        let goes = eio(s.on(0.3, 0.8));
        // (round it once more, for the frills)
        let frills = s.on(CROSS + 0.35, FRILLS[3]);
        let round = turn(way, a2, goes) + s.dir() * TAU * eio(frills);
        let mid = along(c, c2, goes);
        if s.b > 0.0 {
            p = polar(mid, round, -PIVOT - 0.7 * bump(frills));
            a = round;
        }
        open = lerp(open, on_ball(CROSS), grips(CROSS));
        for (i, at) in FRILLS.into_iter().enumerate() {
            open = lerp(
                open,
                0.06,
                ei(seg(s.b, at - 0.08, at)) * (1.0 - eo(seg(s.b, at + 0.01, at + 0.09))),
            );
            let from = polar(c2, a2 + s.dir() * TAU * 0.25 * i as f64, -1.6);
            fx.scraps(
                up(from, MID + 0.2),
                s.since(at),
                0.7,
                5,
                6.5,
                hex(0xfffaf0),
                s.seed + 20 + i as u64,
            );
        }
        let falls = ei(s.on(3.05, 3.5));
        snowflake(
            fx,
            (c2.0, c2.1 + 6.0 * falls),
            s.on(FRILLS[3] + 0.02, FRILLS[3] + 0.42),
            0.12 * ring(s.since(FRILLS[3] + 0.42), 1.5, 0.6) + 0.9 * falls,
            1.0 - 0.5 * falls,
        );
    }
    // pleased with itself: it steps back and snaps at the air, twice
    let done = if next.is_some() { FRILLS[3] } else { 0.4 };
    let back = eio(s.on(done, done + 0.4));
    p = polar(p, a, -2.4 * back);
    for at in [done + 0.62, done + 0.87] {
        open = lerp(open, 0.04, shut(at));
    }
    let k = 0.92 * pop(s.on(-1.95, -1.68)) * (1.0 - ei(s.on(done + 1.1, done + 1.4)));
    scissors(fx, p, if s.b > -0.4 { MID + 0.5 } else { LOW + 0.5 }, a, k, open);
    // the cuts through the glass
    for (i, b) in s.blows.iter().enumerate().take(2) {
        let edge = if i == 0 { way } else { next.map_or(way, |n| n.1) };
        let u = eo(seg(b.now, 0.0, 0.08));
        if b.age < 0.0 || popped_since(s, b.ball).is_some() {
            continue;
        }
        let pts = [-1.0, -0.4, 0.4, 1.0].map(|x| (off(b.at, edge, 1.5 * x * u, 0.0), 0.09 - 0.05 * f64::abs(x)));
        fx.band(MID + 0.4, pts.to_vec(), WHITE, 1.0, false, 1.0 - s.on(2.6, 3.2));
        fx.pose(
            b.ball,
            Pose {
                squash: 0.3 * bump(seg(b.age, -0.02, 0.18)),
                way: edge + PI / 2.0,
                off: polar((0.0, 0.0), edge + PI / 2.0, 0.12 * ring(b.age - 0.14, 5.0, 0.5)),
                roll: 7.0 * ring(b.age - 0.1, 3.0, 0.6),
                ..Pose::REST
            },
        );
    }
}

// ---- ENDLESS NOTE: as long as it holds its note the belt runs, and somebody is standing on it

/// Each of its four lamps: when it comes on, beats from the one, and how fast the belt runs from then on, balls a beat.
/// Before the first it jogs; at the end the breath is out, and the belt stops with a jerk.
const LAMPS: [(f64, f64); 4] = [(0.0, 3.4), (1.0, 5.6), (2.0, 9.0), (3.0, 12.0)];
const JOGS: (f64, f64) = (-2.5, 1.7);
const WHEEZE: f64 = 3.5;
/// The belt's rollers, balls to each side of whoever runs on it, and how far under his middle the belt's own middle is.
const ROLLER: f64 = 2.9;
const UNDER: f64 = 1.38;
/// Its frame and the stripe on it, its rail, the rubber.
const ENAMEL: Col = hex(0xfff6df);
const OLIVE: Col = hex(0x9ab82f);
const RUBBER: Col = hex(0x2c2638);
const SWEAT: Col = hex(0xa9def5);

/// How far the belt has run by the beat `b`, balls.
fn belt_ran(b: f64) -> f64 {
    let mut ran = JOGS.1 * (b.min(LAMPS[0].0) - JOGS.0).max(0.0);
    for (i, &(from, speed)) in LAMPS.iter().enumerate() {
        let to = LAMPS.get(i + 1).map_or(WHEEZE, |l| l.0);
        ran += speed * (b.min(to) - from).max(0.0);
    }
    ran
}

/// How fast it runs at the beat `b`.
fn belt_speed(b: f64) -> f64 {
    if b < JOGS.0 || b >= WHEEZE {
        return 0.0;
    }
    (LAMPS.iter().rev()).find(|l| b >= l.0).map_or(JOGS.1, |l| l.1)
}

/// The treadmill, seen from the side: whoever is on it runs toward its console, and so toward its player.
struct Mill {
    /// The middle of the belt on the page, which way its far end is (1: right), and how it is tilted.
    at: P,
    d: f64,
    tilt: f64,
    /// How far it has risen out of the page, 0 to 1.
    risen: f64,
    /// The beat, for the belt and the lamps.
    b: f64,
}

impl Mill {
    fn place(&self, h: f64) -> Place {
        Place::facing(up(self.at, h), self.tilt * self.d).scaled(self.d, self.risen)
    }

    fn draw(&self, fx: &mut Fx) {
        if self.risen < 0.04 {
            return;
        }
        let mut t = Tool::new(self.place(LOW + 0.35));
        // the post and the rail behind the belt
        t.taper(&[(-2.55, -0.2), (-3.0, 3.0)], 0.22, 0.18, ENAMEL);
        t.taper(
            &[(-2.92, 2.35), (-1.75, 2.2), (-1.42, 1.95), (-1.4, 1.35)],
            0.17,
            0.17,
            hex(0xb5d53c),
        );
        t.dot((-1.4, 1.3), 0.21, OLIVE);
        // the belt round its two rollers
        let mut belt: Vec<P> = (0..=8)
            .map(|i| polar((ROLLER, 0.0), -PI / 2.0 + PI * f64::from(i) / 8.0, 0.4))
            .collect();
        belt.extend((0..=8).map(|i| polar((-ROLLER, 0.0), PI / 2.0 + PI * f64::from(i) / 8.0, 0.4)));
        t.slab(&belt, RUBBER);
        // its white chevrons; the faster it runs the longer they get
        let speed = belt_speed(self.b);
        let long = 0.24 + 0.075 * speed;
        let step = 1.16;
        let ran = belt_ran(self.b).rem_euclid(step);
        for i in -3..=3 {
            let x = f64::from(i) * step + ran - 0.4;
            let (x0, x1) = ((x - long).max(-ROLLER), (x + 0.1).min(ROLLER));
            if x1 - x0 > 0.12 {
                t.slab(
                    &[
                        (x0, 0.05),
                        (x1 - 0.05, 0.05),
                        (x1 + 0.1, 0.2),
                        (x1 - 0.05, 0.33),
                        (x0, 0.33),
                        (x0 + 0.13, 0.2),
                    ],
                    mix(WHITE, RUBBER, (0.035 * speed).min(0.4)),
                )
                .flat();
            }
        }
        // the frame before it, its stripe, its feet
        for x in [-2.35, 2.35] {
            t.bar(x - 0.32, -1.0, x + 0.32, -0.6, RUBBER);
        }
        t.slab(&[(-2.95, -0.78), (2.95, -0.78), (2.85, -0.1), (-2.85, -0.1)], ENAMEL);
        t.bar(-2.8, -0.52, 2.8, -0.34, OLIVE).flat();
        let turns = belt_ran(self.b) / 0.4;
        for x in [-ROLLER, ROLLER] {
            t.dot((x, 0.0), 0.33, ENAMEL);
            for a in [0.0, TAU / 3.0, 2.0 * TAU / 3.0] {
                t.taper(&[(x, 0.0), polar((x, 0.0), a - turns, 0.24)], 0.05, 0.05, RUBBER)
                    .flat();
            }
        }
        // the console, tipped toward him, and its four lamps
        let c = (-3.02, 3.5);
        let q = |x: f64, y: f64| off(c, 0.16, x, -y);
        let round = |rx: f64, ry: f64| -> Vec<P> {
            (0..24)
                .map(|i| {
                    let a = TAU * f64::from(i) / 24.0;
                    let k = |v: f64| if v < 0.0 { -v.abs().sqrt() } else { v.sqrt() };
                    q(rx * k(cos(a)), ry * k(sin(a)))
                })
                .collect()
        };
        t.slab(&round(1.38, 0.62), ENAMEL);
        t.slab(&round(1.14, 0.4), RUBBER).flat();
        for (i, &(at, _)) in LAMPS.iter().enumerate() {
            let p = q(-0.78 + 0.52 * i as f64, 0.0);
            let lit = self.b >= at && self.b < WHEEZE + 0.2;
            let col = [hex(0xc6f04a), hex(0xffe14a), hex(0xffb02e), hex(0xff7a1e)][i];
            if lit {
                t.dot(p, 0.24, col).hot();
            } else {
                t.dot(p, 0.17, hex(0x5b536b)).flat();
            }
        }
        fx.tool(t);
        for (i, &(at, _)) in LAMPS.iter().enumerate() {
            if self.b >= at && self.b < WHEEZE + 0.2 {
                let p = self.place(MID).point(q(-0.78 + 0.52 * i as f64, 0.0));
                fx.glow(up(p, MID + 0.6), 0.8, hex(0xffe14a), 0.45);
            }
        }
    }
}

/// How whoever is on the belt fares: where he is from his place (along the belt, and up), how he is pressed and turned.
struct Runner {
    x: f64,
    y: f64,
    squash: f64,
    roll: f64,
}

/// `ends`: when a blow bursts him, if one does.
fn runner(s: &Strike, ends: Option<f64>) -> Runner {
    let b = s.b;
    // he runs: a hop at every step, and he turns as a wheel does on it
    let runs = eio(s.on(JOGS.0, JOGS.0 + 0.3)) * (1.0 - s.on(3.0, 3.02));
    let paces = if b < 0.0 { 1.0 } else { 2.0 };
    let step = bump((paces * (b - JOGS.0) * 2.0).rem_euclid(1.0));
    let mut y = 0.26 * runs * step * (1.0 - 0.5 * s.on(1.9, 2.3));
    // he trips at every lamp, is carried off, and catches up; the last time he does not
    let trips = |at: f64, far: f64, back: f64| far * (eo(s.on(at, at + 0.2)) - eio(s.on(at + 0.3, at + 0.85)) * back);
    let mut x = trips(0.0, 0.75, 1.0) + trips(1.0, 1.05, 0.75) + 1.55 * eio(s.on(2.0, 2.95));
    if let Some(at) = ends {
        x *= 1.0 - eio(s.on(at - 0.4, at));
    }
    y += 0.85 * bump(s.on(0.1, 0.5)) + 0.5 * bump(s.on(1.08, 1.4));
    x += 0.07 * sin(61.0 * s.t) * s.on(2.0, 2.4) * (1.0 - s.on(3.0, 3.02));
    let slams = |at: f64| bump(s.on(at - 0.02, at + 0.3));
    let mut squash = -0.3 * slams(0.0) - 0.22 * slams(1.0) - 0.18 * slams(2.0) + 0.1 * runs * (step - 0.5);
    let mut roll = -belt_ran(b.min(3.0)) * 180.0 / PI;
    if b > 3.0 {
        // off the end: twice over in the air, and flat on his face; and home, while nobody looks
        let u = s.on(3.0, 3.42);
        let home = eio(s.on(3.66, 4.02));
        x = lerp(x, 4.5, u) * (1.0 - home);
        y = 2.3 * bump(u) - 0.75 * u * (1.0 - home) + 0.3 * bump(home);
        squash = -0.42 * s.on(3.4, 3.44) * (1.0 - s.on(3.64, 3.72)) + 0.12 * ring(s.since(3.72), 5.0, 0.3);
        roll = lerp(roll, (roll / 360.0).round() * 360.0 + 720.0, eo(u)) - 360.0 * home;
    }
    Runner { x, y, squash, roll }
}

fn endless_note(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let c = s.blows.first().map_or(s.to, |b| b.at);
    let him = s.blows.first();
    let d = s.dir();
    let ends = (s.blows.iter())
        .find(|b| him.is_some_and(|h| h.ball == b.ball) && b.popped)
        .map(|b| 0.5 * b.slot as f64);
    // the staff's lines under him thicken, close up, and stand up as a belt; and lie down again
    let at = (c.0, c.1 + UNDER);
    let (rises, sinks) = (s.on(-3.62, -3.2), s.on(3.62, 3.92));
    let gathers = eio(s.on(-4.0, -3.55)) * (1.0 - eio(s.on(3.8, 4.15)));
    if gathers > 0.0 && (rises <= 0.0 || sinks > 0.3) {
        for i in -2..=2 {
            let y = at.1 + f64::from(i) * 0.41 * (1.0 - gathers);
            let half = (ROLLER + 0.4) * eo(gathers);
            fx.paper().line(
                (at.0 - half, y),
                (at.0 + half, y),
                0.07 + 0.28 * gathers,
                RUBBER,
                0.95 * gathers.sqrt(),
            );
        }
    }
    let jerks: f64 = LAMPS.iter().map(|l| ring(s.since(l.0), 6.0, 0.28)).sum::<f64>() + ring(s.since(WHEEZE), 5.0, 0.3);
    let hums = 0.004 * belt_speed(s.b);
    let mill = Mill {
        at: (at.0, at.1 + hums * sin(90.0 * s.t) * 2.0),
        d,
        tilt: 0.035 * jerks,
        risen: pop(rises) * (1.0 - ei(sinks)),
        b: s.b,
    };
    hose(fx, s, &mill);
    mill.draw(fx);
    breath(fx, s);
    let Some(b) = him else { return };
    let pops = ends.map(|t| s.since(t)).filter(|&a| a >= 0.0);
    if let Some(age) = pops {
        splinters(fx, s, &mill, b.glass, age, ends.unwrap_or(0.0));
    }
    let r = runner(s, ends);
    let p = (c.0 + d * r.x, c.1 - r.y);
    fx.pose(
        b.ball,
        Pose {
            off: (p.0 - c.0, p.1 - c.1),
            roll: d * r.roll,
            squash: r.squash,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    if pops.is_some() {
        return;
    }
    // too fast to see what is in it; and the sweat flies off him
    let blur = s.on(1.9, 2.3) * (1.0 - s.on(2.98, 3.05));
    for i in 0..3 {
        let a = -d * 23.0 * s.t + TAU * f64::from(i) / 3.0;
        fx.arc3(up(p, MID + 0.1), 0.62, a, a + 1.2, 0.13, WHITE, 0.75 * blur);
        fx.arc3(up(p, MID + 0.1), 0.3, a + 1.0, a + 2.4, 0.1, WHITE, 0.6 * blur);
    }
    for i in 0..9u64 {
        let from = 1.0 + 0.25 * i as f64;
        let was = 0.35 + 0.13 * i as f64;
        fx.splash(
            up((c.0 + d * (was + 0.5), c.1 - 0.75), MID + 0.5),
            Some(if d > 0.0 { -0.5 } else { PI + 0.5 }),
            s.since(from),
            0.45,
            3,
            7.5,
            SWEAT,
            s.seed + i,
        );
    }
    // the slap on the belt at every lamp
    for (i, blow) in s.blows.iter().enumerate().filter(|(_, q)| q.ball == b.ball && !q.above) {
        let x = if i == 0 { -0.35 } else { 0.1 };
        let on = (p.0 + d * x, c.1 + 0.95);
        if blow.now < 0.35 {
            fx.star(up(on, MID - 0.2), 1.6, s.col, blow.now, s.seed + i as u64);
        }
    }
    let lands = s.since(3.42);
    fx.dust((c.0 + 4.5 * d, c.1 + 0.9), 2.4, seg(lands, 0.0, 0.45), s.seed);
    if s.b > 3.02 && s.b < 3.4 {
        fx.streaks(up(p, MID), if d > 0.0 { 0.0 } else { PI }, 2.4, 0.9, WHITE, 0.8);
    }
}

/// Its breath goes to the belt's motor through a hose, in gulps, as long as there is any.
fn hose(fx: &mut Fx, s: &Strike, mill: &Mill) {
    let out = eo(s.on(-3.0, -2.5)) * (1.0 - ei(s.on(3.65, 4.0)));
    if out < 0.04 {
        return;
    }
    let to = mill.place(LOW).point((-ROLLER, 0.0));
    let from = polar(s.me, angle(s.me, to), 0.9);
    let far = dist(from, to);
    let mid = off(along(from, to, 0.5), angle(from, to), 0.0, 0.16 * far * s.dir());
    let pts = curve(from, mid, to, 40);
    let limp = s.on(WHEEZE, WHEEZE + 0.2);
    let blows = s.on(-2.6, -2.4) * (1.0 - limp);
    let line: Vec<(P, f64)> = pts
        .iter()
        .enumerate()
        .filter(|&(i, _)| i as f64 / 40.0 <= out)
        .map(|(i, &p)| {
            let u = i as f64 / 40.0;
            let gulp = |j: f64| fade(far * ((2.0 * s.b / 4.0 + j / 3.0).rem_euclid(1.0) - u).abs(), 0.95);
            (
                p,
                0.17 - 0.07 * limp + 0.24 * blows * (gulp(0.0) + gulp(1.0) + gulp(2.0)).min(1.0),
            )
        })
        .collect();
    if line.len() > 1 {
        fx.pipe(LOW + 0.15, &line, hex(0x5fae5a), 0.25);
    }
}

/// What it costs its player: three deep gulps of air, and then it gets smaller, and redder, and smaller.
fn breath(fx: &mut Fx, s: &Strike) {
    let gulps: f64 = [-4.0, -3.5, -3.0].iter().map(|&b| pop(s.on(b, b + 0.35))).sum();
    let left = 1.0 - s.on(JOGS.0, WHEEZE);
    let back = eio(s.on(WHEEZE + 0.15, 4.2));
    let full = 1.0 + 0.13 * gulps * left.sqrt() - 0.24 * (1.0 - left) * (1.0 - back);
    let strain = (1.0 - left) * (1.0 - back);
    let shake = 0.06 * strain * sin(90.0 * s.t);
    fx.pose(
        s.who,
        Pose {
            size: full,
            off: (shake, 0.5 * shake),
            ..Pose::REST
        },
    );
    if strain > 0.05 {
        let mut t = Tool::new(Place::facing(up((s.me.0 + shake, s.me.1), MID + 0.1), 0.0));
        t.oval((0.0, 0.0), full, full, hex(0x8e1f3a)).flat().glass(0.6 * strain);
        fx.tool(t);
    }
    let out = s.since(WHEEZE);
    for i in 0..3u64 {
        let u = seg(out, 0.06 * i as f64, 0.06 * i as f64 + 0.4);
        let p = polar(s.me, s.way + 0.4 * rnd2(s.seed, i), 1.0 + 1.6 * eo(u));
        fx.puff(up(p, MID), 0.4, mix(SOUR, WHITE, 0.55), u, s.seed + i);
    }
}

/// He is gone, and the belt runs on: it carries what is left of him off its end, one after the other.
fn splinters(fx: &mut Fx, s: &Strike, mill: &Mill, glass: Col, age: f64, from: f64) {
    let rides = belt_ran(s.b) - belt_ran(from + 0.35);
    for i in 0..7u64 {
        let n = i as f64;
        let x0 = -1.9 + 0.52 * n + 0.15 * rnd2(s.seed, i);
        let lands = seg(age, 0.0, 0.35 * s.beat);
        let x = lerp(0.4 * (x0 + 0.4), x0, lands) + rides.max(0.0);
        let over = (x - ROLLER).max(0.0);
        let y = 0.62 + 1.5 * bump(lands) - 0.55 * over * over;
        if over > 3.4 {
            continue;
        }
        let k = (0.34 + 0.12 * rnd(s.seed, i + 9)) * mill.risen;
        let p = mill.place(MID).point((x, y));
        let mut t = Tool::new(Place::facing(up(p, MID + 0.2), mill.d * (2.0 * n + 5.0 * over)));
        t.slab(
            &[(-k, -0.8 * k), (1.1 * k, -0.5 * k), (0.1 * k, 1.2 * k)],
            mix(glass, WHITE, 0.3),
        );
        t.taper(&[(-0.5 * k, -0.4 * k), (0.05 * k, 0.7 * k)], 0.05, 0.04, WHITE)
            .flat();
        fx.tool(t);
    }
}

/// What stays of it: where its feet stood, the black its belt left, and the dent he made.
fn scuffed(fx: &mut Fx, s: &Strike) {
    let c = s.blows.first().map_or(s.to, |b| b.at);
    let d = s.dir();
    let a = s.on(3.7, 4.0);
    if a <= 0.0 {
        return;
    }
    let y = c.1 + UNDER + 0.85;
    for x in [-2.35, 2.35] {
        fx.paper()
            .line((c.0 + x - 0.4, y), (c.0 + x + 0.4, y), 0.2, RUBBER, 0.45 * a);
    }
    if s.blows.iter().any(|b| b.popped) || s.blows.is_empty() {
        return;
    }
    let at = (c.0 + 4.5 * d, c.1 + 0.75);
    let dent: Vec<P> = (0..24)
        .map(|i| {
            let an = TAU * f64::from(i) / 24.0;
            (at.0 + 1.25 * cos(an), at.1 + 0.6 * sin(an))
        })
        .collect();
    fx.press(&dent, 0.7 * a);
    for i in 0..3 {
        let y = at.1 - 0.3 + 0.3 * f64::from(i);
        fx.paper().line(
            (at.0 - d * (1.5 + 0.2 * f64::from(i % 2)), y),
            (at.0 - d * (2.6 + 0.3 * f64::from(i % 2)), y),
            0.12,
            RUBBER,
            0.4 * a,
        );
    }
}

// ---- ILL WIND

/// Where the wind floats: in front of its shooter, in the page's middle rows.
fn cloud_at(s: &Strike) -> P {
    (s.me.0 + 5.0 * s.dir(), lerp(s.me.1, 0.5 * s.page.1, 0.75))
}

/// How the ill wind looks now.
struct Face {
    /// Its middle, and how it is squeezed along and across.
    at: P3,
    wide: f64,
    high: f64,
    /// Which way it looks along the page, 1 or -1, and how far its head is tilted back.
    dir: f64,
    tilt: f64,
    /// How far its eyes are open, 0 to 1; below 0 they are squeezed shut.
    eyes: f64,
    /// Where its pupils go, -1 to 1.
    looks: f64,
    /// How far its mouth is open, 0 to 1.
    mouth: f64,
    /// How green it has turned.
    green: f64,
    /// How much of the thermometer is still in its mouth.
    glass: f64,
}

impl Face {
    fn draw(&self, fx: &mut Fx) {
        let mut t = Tool::new(Place::facing(self.at, self.tilt * self.dir).scaled(self.wide * self.dir, self.high));
        let skin = mix(CLOUD, SOUR, 0.62 * self.green);
        let shade = mix(CLOUD_LO, SOUR_LO, 0.62 * self.green);
        // it is all puffs, and one plain middle to put a face on
        for i in 0..11 {
            let an = f64::from(i) * TAU / 11.0 + 0.2;
            let r = 1.05 + 0.22 * sin(4.7 * f64::from(i));
            t.oval((2.45 * cos(an), 2.05 * sin(an)), r, r, skin);
        }
        t.oval((0.1, -0.5), 2.75, 2.1, shade)
            .flat()
            .oval((0.0, 0.1), 2.75, 2.15, skin)
            .flat();
        // the cheeks
        for x in [-1.0, 2.15] {
            t.oval((x, -0.75), 0.62, 0.45, mix(skin, hex(0xf0a86c), 0.55)).flat();
        }
        for x in [-0.25, 1.45] {
            self.eye(&mut t, x, skin, shade);
        }
        self.mouth(&mut t);
        // a nose that has been blown too often
        t.oval((0.68, -0.28), 0.52, 0.42, hex(0xe89a64))
            .oval((0.54, -0.14), 0.16, 0.11, WHITE)
            .flat();
        // the bag of ice on its head
        t.oval((0.15, 2.45), 1.5, 0.72, ICE)
            .oval((-0.3, 2.62), 0.6, 0.22, hex(0xd8eeff))
            .flat()
            .slab(&[(-1.1, 2.15), (-0.2, 1.9), (1.3, 2.1), (0.3, 2.25)], ICE_LO)
            .flat()
            .oval((0.15, 3.1), 0.5, 0.3, SILVER_HI);
        fx.tool(t);
    }

    fn eye(&self, t: &mut Tool, x: f64, skin: Col, shade: Col) {
        // worried brows, higher the more it has to sneeze
        let lift = 0.3 * self.mouth;
        let inner = if x < 0.6 { 0.55 } else { -0.55 };
        t.taper(
            &[(x - inner, 1.12 + lift), (x + 0.8 * inner, 1.42 + lift)],
            0.1,
            0.12,
            INK,
        )
        .flat();
        if self.eyes < 0.0 {
            // squeezed shut
            let (tip, end) = if x < 0.6 {
                (x + 0.4, x - 0.4)
            } else {
                (x - 0.4, x + 0.4)
            };
            t.taper(&[(end, 0.95), (tip, 0.6), (end, 0.28)], 0.11, 0.11, INK).flat();
            return;
        }
        t.oval((x, 0.55), 0.55, 0.62, WHITE);
        t.oval((x + 0.25 * self.looks, 0.5), 0.2, 0.24, INK).flat();
        // the lid, heavy, and a bag under the eye
        let lid = lerp(0.5, 1.25, self.eyes);
        t.slab(
            &[(x - 0.62, lid), (x + 0.62, lid), (x + 0.5, 1.25), (x - 0.5, 1.25)],
            skin,
        )
        .flat();
        t.taper(&[(x - 0.58, lid), (x + 0.58, lid)], 0.06, 0.06, INK).flat();
        t.taper(&[(x - 0.45, -0.18), (x, -0.3), (x + 0.45, -0.18)], 0.05, 0.05, shade)
            .flat();
    }

    fn mouth(&self, t: &mut Tool) {
        if self.mouth > 0.06 {
            let (rx, ry) = (0.32 + 0.5 * self.mouth, 0.1 + 0.72 * self.mouth);
            let c = (0.85, -1.25 - 0.1 * self.mouth);
            t.oval(c, rx + 0.09, ry + 0.09, INK)
                .flat()
                .oval(c, rx, ry, hex(0x4a1c2c))
                .flat()
                .oval((c.0, c.1 - 0.45 * ry), 0.7 * rx, 0.45 * ry, hex(0xd9687c))
                .flat();
        } else {
            t.taper(
                &[(0.3, -1.32), (0.6, -1.18), (0.95, -1.34), (1.35, -1.2)],
                0.07,
                0.07,
                INK,
            )
            .flat();
        }
        if self.glass > 0.05 {
            let (p, q) = ((1.05, -1.25), (1.05 + 1.7 * self.glass, -1.25 - 0.75 * self.glass));
            thermometer(t, p, q, 0.9);
        }
    }
}

/// A thermometer from the lips at `p` to its bulb end at `q`, `full` how far it has risen.
fn thermometer(t: &mut Tool, p: P, q: P, full: f64) {
    t.rod(p, q, 0.17, WHITE);
    t.taper(&[p, along(p, q, full)], 0.07, 0.07, SOUR_LO).flat();
    for i in 1..4 {
        let (c, a) = (along(p, q, f64::from(i) / 4.0), angle(p, q));
        t.taper(&[off(c, a, 0.0, 0.02), off(c, a, 0.0, 0.15)], 0.025, 0.025, INK)
            .flat();
    }
}

/// When it sneezes: all of it runs up to this, beats from the one.
const TCHOO: f64 = -0.55;

fn ill_wind(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let d = s.dir();
    let c = cloud_at(s);
    // it comes in shivering. aah: it breathes in; false alarm, it looks round, relieved; AAAH
    // (so big and pale a face takes its time to grow, or the whole picture would jump)
    let comes = pop(s.on(-4.0, -3.2)) * (1.0 - ei(s.on(2.7, 3.3)));
    let first = eio(s.on(-3.1, -2.45)) * (1.0 - eo(s.on(-2.35, -2.1)));
    let second = eio(s.on(-1.5, TCHOO - 0.12)) * (1.0 - s.on(TCHOO, TCHOO + 0.06));
    let out = eo(s.on(TCHOO - 0.06, TCHOO + 0.08)) * (1.0 - eio(s.on(0.6, 1.1)));
    let breath = first * 0.75 + second;
    // and after it, twice: sniff
    let sniffs = bump(s.on(1.45, 1.75)) + bump(s.on(1.95, 2.25));
    let shiver = 0.05 * sin(70.0 * s.t) * (1.0 - breath) * (1.0 - out);
    let shakes = 0.1 * breath * breath * sin(95.0 * s.t);
    if comes > 0.04 {
        let at = (
            c.0 + d * (1.7 * out - 0.75 * breath) + shiver + shakes,
            c.1 - 0.35 * breath + 0.12 * sin(2.4 * s.t),
            LOW + 0.4,
        );
        Face {
            at,
            wide: comes * (1.0 + 0.16 * breath + 0.14 * out),
            high: comes * (1.0 + 0.2 * breath - 0.16 * out + 0.05 * sniffs),
            dir: d,
            tilt: 0.3 * breath - 0.22 * out,
            eyes: if s.b > TCHOO - 0.35 && s.b < 0.75 {
                -1.0
            } else {
                0.35 + 0.3 * first + 0.5 * bump(s.on(-2.2, -1.5))
            },
            looks: if s.b < -2.1 || s.b > 0.5 {
                0.6
            } else {
                sin(PI * 2.6 * (s.b + 2.0))
            },
            mouth: (0.75 * first + second.max(0.95 * out)).min(1.0),
            green: 0.25 + 0.75 * eio(s.on(-1.5, TCHOO)) * (1.0 - s.on(0.4, 1.4)),
            glass: 1.0 - s.on(-1.35, -1.25),
        }
        .draw(fx);
        // the thermometer falls out of its open mouth
        let falls = s.since(-1.3);
        if (0.0..1.6).contains(&falls) {
            let u = seg(falls, 0.0, 0.35);
            let p = (c.0 + d * (2.0 + 1.0 * u), c.1 + 1.6 + 1.1 * u);
            let mut t = Tool::new(Place::page(LOW - 0.2 + 1.6 * (1.0 - u) * u * 2.0));
            let a = 0.4 + 5.0 * eo(u);
            let k = 1.0 - ei(seg(falls, 1.3, 1.6));
            thermometer(&mut t, off(p, a, -0.9 * k, 0.0), off(p, a, 0.9 * k, 0.0), 0.95);
            fx.tool(t);
        }
        // what it breathes in
        for i in 0..9u64 {
            let own = (1.5 * s.now + i as f64 / 9.0).fract();
            let an = (if d > 0.0 { 0.0 } else { PI }) + 1.1 * rnd2(s.seed, 60 + i);
            let mouth = (c.0 + 0.9 * d, c.1 + 1.2);
            let r0 = 5.0 * (1.0 - own);
            fx.trail(
                MID + 0.4,
                &[polar(mouth, an, r0 + 1.3), polar(mouth, an, r0)],
                0.22,
                WHITE,
                0.85 * bump(own) * breath,
            );
        }
    }
    // TCHOO: a ribbon of sour wind to every ball, that curls once round it, and a spray over everything
    let m = (c.0 + d * 3.4, c.1 + 1.0);
    let age = s.since(TCHOO);
    let way = if d > 0.0 { 0.0 } else { PI };
    for i in 0..3u64 {
        let w = way + 0.55 * (i as f64 - 1.0);
        fx.splash(
            up(m, LOW + 0.3),
            Some(w),
            age - 0.02 * i as f64,
            1.0,
            12,
            17.0,
            SOUR,
            s.seed + i,
        );
    }
    fx.blast(up(m, MID), way, 6.0, 1.0, SOUR, age / 0.5, 5);
    for b in &s.blows {
        let one = b.i as f64;
        let lands = 0.5 * b.slot as f64;
        let far = dist(m, b.at);
        let bend = if b.i % 2 == 0 { 0.2 } else { -0.2 };
        let mid = off(along(m, b.at, 0.5), angle(m, b.at), 0.0, bend * far);
        let mut pts = curve(m, mid, b.at, 14);
        let last = pts[pts.len() - 2];
        let from = angle(b.at, last);
        pts.retain(|p| dist(*p, b.at) > 1.5);
        let side = if bend > 0.0 { 1.0 } else { -1.0 };
        pts.extend((0..=16).map(|j| {
            let u = f64::from(j) / 16.0;
            polar(b.at, from + side * 6.9 * u, 1.45 + 0.75 * u)
        }));
        let long: f64 = pts.windows(2).map(|p| dist(p[0], p[1])).sum();
        let straight = long - 12.5;
        // its head is at the ball on the ball's own eighth
        let head = if s.b < lands {
            straight * seg(s.b, TCHOO, lands)
        } else {
            straight + 12.5 * eo(seg(s.b, lands, lands + 0.8))
        };
        let tail = (head - 8.0).max(0.0) + 8.0 * ei(seg(s.b, lands + 0.6, lands + 1.5));
        if s.b > TCHOO && head > tail + 0.3 {
            for (k, wide, col) in [(0.0, 0.42, SOUR), (0.5, 0.2, mix(SOUR, WHITE, 0.55))] {
                let line: Vec<(P, f64)> = (0..=26)
                    .map(|j| {
                        let u = f64::from(j) / 26.0;
                        let on = lerp(tail, head - k, u);
                        let (p, a) = along_path(&pts, (on / long).clamp(0.0, 1.0));
                        let wave = 0.16 * sin(2.2 * on - 16.0 * s.t + one);
                        (off(p, a, 0.0, wave + 0.35 * k), wide * bump(0.12 + 0.86 * u))
                    })
                    .collect();
                fx.pipe(LOW + 0.5 + 0.1 * k, &line, col, 0.0);
            }
        }
        for i in 0..3u64 {
            let u = seg(b.age, 0.05 * i as f64, 0.7);
            if u > 0.0 {
                fx.puff(
                    up(polar(b.at, 2.2 * i as f64 + one, 1.2 + 0.9 * eo(u)), MID),
                    0.6,
                    mix(SOUR, WHITE, 0.3),
                    u,
                    s.seed + i,
                );
            }
        }
    }
}

/// Who has caught it, until it has shot: the bag of ice, the thermometer, the shivers, green round the gills; and on
/// every other beat it sneezes itself, very small.
fn caught_it(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Weak {
        return;
    }
    let ends = w.ended.unwrap_or(0.0);
    let k = pop(seg(w.age, 0.25, 0.5)) * (1.0 - ei(seg(ends, 0.0, 0.3)));
    if k < 0.04 {
        return;
    }
    let beats = w.t / w.beat;
    let tick = (0.5 * beats + 0.31 * w.ball as f64).fract();
    let gasp = eio(seg(tick, 0.6, 0.86)) * (1.0 - seg(tick, 0.88, 0.9));
    let tchi = bump(seg(tick, 0.88, 1.0));
    let shiver = 0.045 * sin(80.0 * w.t + w.ball as f64);
    let d = if w.at.0 > 12.0 { -1.0 } else { 1.0 };
    let by = (shiver + d * 0.2 * tchi - d * 0.1 * gasp, 0.0);
    fx.pose(
        w.ball,
        Pose {
            off: by,
            size: 1.0 + 0.07 * gasp - 0.05 * tchi,
            ..Pose::REST
        },
    );
    let c = (w.at.0 + by.0, w.at.1 + by.1);
    let mut t = Tool::new(Place::facing(up(c, MID + 0.2), 0.0).scaled(d, 1.0));
    t.oval((0.0, 0.0), 0.97, 0.97, SOUR).glass(0.26 * k);
    t.oval((-0.1, 0.98 + 0.08 * gasp), 0.74 * k, 0.4 * k, ICE)
        .oval((-0.3, 1.08), 0.28 * k, 0.12 * k, hex(0xd8eeff))
        .flat()
        .oval((-0.1, 1.38), 0.25 * k, 0.17 * k, SILVER_HI);
    thermometer(&mut t, (0.45, -0.45), (0.45 + 1.05 * k, -0.45 - 0.5 * k), 0.9);
    fx.tool(t);
    let puffs = seg(tick, 0.88, 1.0);
    if puffs > 0.0 && w.ended.is_none() {
        for i in 0..2u64 {
            fx.puff(
                up(
                    (
                        c.0 + d * (1.2 + (0.9 + 0.4 * i as f64) * eo(puffs)),
                        c.1 + 0.3 - 0.4 * i as f64,
                    ),
                    MID,
                ),
                0.34,
                SOUR,
                puffs,
                w.seed + i,
            );
        }
    }
}

/// What stays of it: it did not cover its mouth.
fn sprayed(fx: &mut Fx, s: &Strike) {
    let d = s.dir();
    let c = cloud_at(s);
    let runs = 17.0 * s.since(TCHOO);
    let mut pen = fx.paper();
    for i in 0..34u64 {
        let far = 3.5 + 11.0 * rnd(s.seed, i);
        if far > runs {
            continue;
        }
        let p = polar(
            (c.0 + d * 1.5, c.1 + 0.8),
            (if d > 0.0 { 0.0 } else { PI }) + 0.85 * rnd2(s.seed, 50 + i),
            far,
        );
        let r = 0.1 + 0.2 * rnd(s.seed, 100 + i);
        pen.oval(p, 1.5 * r, r, angle(c, p), SOUR_LO, 0.7)
            .oval(p, 1.1 * r, 0.7 * r, angle(c, p), SOUR, 0.85);
    }
}
