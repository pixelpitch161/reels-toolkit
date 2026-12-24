//! CELLO's show ([`Show`]): William Tell. A cello has a bow, so it is an archer: a green hat, a cello bow bent like an
//! archer's, one arrow, and a fruit on the enemy's head. It aims at the fruit, and it always hits the enemy; nobody ever says
//! whether it is a bad shot or a liar. The world, the hat, the bow and the fruit are its new Boxing's; the page is where they
//! are told anew.
//!
//! - Ordinary, Hold still (curve, sticky): an apple on the enemy's head, the sight on the apple, everybody holds their
//!   breath, and the arrow is in the enemy. The apple is fine. A worm looks out of it, sees the arrow, and pulls it out.
//!   The second time it is a melon that nobody could miss: the arrow goes right through it, SPLASH, and into the enemy,
//!   who wears one half for a hat; out of the other half the worm spits the pips at it. The third time it is a pineapple,
//!   and that ends as a cocktail: slices, a paper umbrella, a cherry, and the arrow is the worm's straw.
//! - LV2, LOVE AT FIRST SHOT (trap): Cupid's arrow. The enemy falls in love with the first thing it sees, and that is a
//!   cactus with its arms wide open. It shuffles nearer on every beat, and hugs it.
//! - LV3, TAKE A BOW (2 shots): the old gag with the ladder. A cello bow nearly as long as the page is high lies across its
//!   back, it bows politely, and the bow swings round: everybody in its way sees it coming, ducks flat, and comes up again,
//!   phew, one after the other; but the enemy it was meant for does not. That one has learned, and ducks as well; it comes up
//!   relieved, and the bow comes back.
//! - LOW, LAST TRY, HONEST (crash): straight up out of the picture. Everybody waits. Down comes an apple as big as a house
//!   with the arrow through it: at last it has hit one. It falls in two halves, the enemy sits in it like a pip, and the
//!   small apple comes down on its head, unhurt.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wear, Worn,
    colour, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(hold_still).hit(Hit { star: 0.6, ..Hit::FULL }),
    lv2: Act::new(love).hit(Hit::FULL.in_col(PINK)),
    lv3: Act::new(take_a_bow).hit(Hit {
        star: 0.0,
        jolt: 0.0,
        ..Hit::FULL
    }),
    low: Act::new(last_try).marks(cider).hit(Hit {
        star: 0.0,
        light: 0.35,
        jolt: 0.3,
        dust: 1.4,
        ..Hit::FULL
    }),
    wears: Some(worn),
};

/// The bow's varnish, its hair, and the black of its frog.
const WOOD: Col = hex(0xe8762c);
const HAIR: Col = hex(0xfff0d0);
const EBONY: Col = hex(0x2a2430);
const STEEL: Col = hex(0xd2dcea);
/// The arrow's shaft, and its fletching: one vane red, one cream. The feather in the hat has the same colours.
const SHAFT: Col = hex(0xf3dcae);
const RED: Col = hex(0xe2282c);
const CREAM: Col = hex(0xfff0d0);
/// The hat, and its band.
const FELT: Col = hex(0x2f9a48);
const BAND: Col = hex(0xe23a34);
const APPLE: Col = hex(0xe0202c);
const LEAF: Col = hex(0x43b244);
const BARK: Col = hex(0x7a4a26);

// ---- the hat, the bow, the arrow

/// Points of a thing's own page, moved to `o` and turned by `a` there.
fn put(o: P, a: f64, pts: &[P]) -> Vec<P> {
    let (c, s) = (cos(a), sin(a));
    pts.iter()
        .map(|p| (o.0 + p.0 * c - p.1 * s, o.1 + p.0 * s + p.1 * c))
        .collect()
}

/// The fletching at the end of a shaft that runs from `o` along `a` on the page of `t`, `k` big.
fn vanes(t: &mut Tool, o: P, a: f64, k: f64) {
    let vane = |side: f64| {
        put(
            o,
            a,
            &[(-0.3, 0.07), (-0.62, 0.5), (0.42, 0.5), (0.86, 0.07)].map(|(x, y)| (x * k, y * k * side)),
        )
    };
    t.slab(&vane(1.0), RED).slab(&vane(-1.0), CREAM);
    for (side, col) in [(1.0, mix(RED, INK, 0.4)), (-1.0, mix(CREAM, INK, 0.28))] {
        for x in [-0.12, 0.2] {
            let barb = put(
                o,
                a,
                &[(x, 0.1), (x - 0.18, 0.46), (x - 0.08, 0.46), (x + 0.1, 0.1)].map(|(x, y)| (x * k, y * k * side)),
            );
            t.slab(&barb, col).flat();
        }
    }
}

/// Its hat, the middle of its brim at `at`, looking to `dir` (1 right, -1 left), tipped by `roll`. The feather in it is the
/// fletching of a second arrow, which nobody ever mentions.
fn hat(fx: &mut Fx, at: P3, dir: f64, roll: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(1.3 * k * dir, 1.3 * k));
    // the feather, tucked under the band behind
    t.rod((-0.3, 0.3), (-0.86, 1.02), 0.05 * k, SHAFT);
    vanes(&mut t, (-0.8, 0.94), -0.92, 0.66);
    let felt = mix(FELT, INK, 0.12);
    t.slab(
        &smooth(
            &[
                (-0.62, 0.16),
                (-0.56, 0.62),
                (-0.36, 1.14),
                (-0.1, 1.3),
                (0.12, 1.08),
                (0.34, 1.0),
                (0.5, 0.6),
                (0.62, 0.14),
            ],
            3,
        ),
        FELT,
    )
    .slab(
        &smooth(
            &[
                (-0.1, 1.28),
                (0.06, 1.1),
                (0.16, 0.62),
                (0.02, 0.5),
                (-0.02, 0.9),
                (-0.1, 1.28),
            ],
            3,
        ),
        mix(FELT, INK, 0.5),
    )
    .flat()
    .slab(
        &[
            (-0.63, 0.14),
            (-0.6, 0.44),
            (-0.05, 0.36),
            (0.55, 0.42),
            (0.63, 0.12),
            (0.0, 0.04),
        ],
        BAND,
    )
    .slab(
        &smooth(
            &[
                (-1.12, 0.46),
                (-0.84, 0.16),
                (-0.1, 0.18),
                (0.58, 0.18),
                (1.24, -0.16),
                (0.5, -0.2),
                (-0.15, -0.14),
                (-0.8, -0.16),
                (-1.12, 0.46),
            ],
            3,
        ),
        felt,
    );
    fx.tool(t);
}

/// What an arrow has at its front.
#[derive(Clone, Copy, PartialEq)]
enum Head {
    /// A steel point.
    Steel,
    /// A heart, so much bigger than itself (0 as it is).
    Heart(f64),
    /// Nothing one can see: it is in something.
    Buried,
}

/// An arrow, its point (or where it goes into something) at `tip`, flying along `way`, `long` times `k` balls long.
fn arrow(fx: &mut Fx, tip: P3, way: f64, long: f64, k: f64, head: Head) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::along(tip, way).scaled(k, k));
    let from = match head {
        Head::Steel => -0.5,
        Head::Heart(_) => -1.1,
        Head::Buried => 0.0,
    };
    t.rod((-long, 0.0), (from, 0.0), 0.115 * k, SHAFT);
    vanes(&mut t, (-long + 0.35, 0.0), 0.0, 1.0);
    t.rod((-long - 0.04, 0.0), (-long + 0.1, 0.0), 0.16 * k, EBONY);
    match head {
        Head::Steel => {
            t.slab(&[(0.02, 0.0), (-0.78, 0.38), (-0.56, 0.0), (-0.78, -0.38)], STEEL)
                .metal();
        }
        Head::Heart(beat) => {
            let r = 0.82 * (1.0 + beat);
            t.slab(&heart_line((-0.92 * r, 0.0), r, PI / 2.0), PINK);
            t.oval((-1.36 * r, 0.42 * r), 0.2 * r, 0.16 * r, mix(PINK, WHITE, 0.75))
                .flat();
        }
        Head::Buried => {}
    }
    fx.tool(t);
}

/// How long its arrow is.
const LONG: f64 = 3.7;

/// Where the arrow's end lies on the hair of a bow drawn by `pull`, from the bow's grip against the arrow's way.
fn nock(pull: f64) -> f64 {
    0.62 + 2.25 * pull
}

/// Its bow, held at `grip`, shooting along `way`, drawn by `pull` (0 strung, 1 as far as it goes), `k` big: a cello bow, black
/// frog and pearl at its lower end, bent by its own hair. `hum` is how far the hair swings after a shot.
fn bow(fx: &mut Fx, grip: P3, way: f64, pull: f64, hum: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::along(grip, way).scaled(k, k));
    let (bend, reach) = (0.62 + 0.75 * pull, 2.3 - 0.32 * pull);
    let on = |v: f64| (-bend * v * v, reach * v);
    let lean = |v: f64| {
        let (x, y) = (-2.0 * bend * v, reach);
        angle((0.0, 0.0), (x, y))
    };
    // the hair, from the tip's foot by way of the arrow's end to the frog
    let (tip, frog) = (on(1.0), on(-1.0));
    let tied = [
        put(tip, lean(1.0), &[(0.12, 0.3)])[0],
        (-nock(pull) + hum, 0.0),
        put(frog, lean(-1.0), &[(0.2, 0.42)])[0],
    ];
    t.taper(&tied, 0.075 * k, 0.075 * k, HAIR);
    let stick: Vec<P> = (0..=14).map(|i| on(f64::from(i) / 7.0 - 1.0)).collect();
    t.taper(&stick, 0.2 * k, 0.15 * k, WOOD);
    // its silver winding, its pointed head, its frog with the pearl eye and the silver button
    t.taper(&[on(-0.13), on(0.0), on(0.13)], 0.235 * k, 0.235 * k, STEEL)
        .metal();
    t.slab(
        &put(
            tip,
            lean(1.0),
            &[
                (-0.2, -0.13),
                (0.42, -0.1),
                (0.36, 0.14),
                (0.16, 0.42),
                (0.0, 0.42),
                (-0.02, 0.14),
            ],
        ),
        WOOD,
    );
    t.slab(
        &put(
            frog,
            lean(-1.0),
            &[(-0.16, 0.08), (0.62, 0.08), (0.52, 0.56), (-0.02, 0.56)],
        ),
        EBONY,
    );
    t.slab(
        &put(frog, lean(-1.0), &[(0.58, 0.04), (0.8, 0.04), (0.72, 0.6), (0.5, 0.6)]),
        STEEL,
    )
    .metal();
    t.dot(put(frog, lean(-1.0), &[(0.24, 0.32)])[0], 0.12 * k, WHITE).flat();
    t.slab(
        &put(
            frog,
            lean(-1.0),
            &[(-0.42, -0.17), (-0.14, -0.2), (-0.14, 0.2), (-0.42, 0.17)],
        ),
        STEEL,
    )
    .metal();
    fx.tool(t);
}

// ---- the fruit

/// What sits on the enemy's head this time.
#[derive(Clone, Copy, PartialEq)]
enum Fruit {
    Apple,
    Pineapple,
    Melon,
}

impl Fruit {
    /// The one of this turn.
    fn of(s: &Strike) -> Fruit {
        [Fruit::Apple, Fruit::Melon, Fruit::Pineapple][s.nth % 3]
    }

    /// From its middle down to where it sits.
    fn foot(self) -> f64 {
        match self {
            Fruit::Apple => 0.88,
            Fruit::Pineapple => 1.02,
            Fruit::Melon => 1.26,
        }
    }

    /// Where its worm lives, from its middle (up is up).
    fn hole(self) -> P {
        match self {
            Fruit::Apple => (0.5, -0.2),
            Fruit::Pineapple => (0.42, -0.1),
            Fruit::Melon => (0.78, 0.1),
        }
    }
}

/// An apple's outline, a ball across: broad shoulders, a dip for its stalk.
fn apple_line(squeeze: f64) -> Vec<P> {
    (0..40)
        .map(|i| {
            let a = f64::from(i) * TAU / 40.0;
            let near = |to: f64, wide: f64| {
                let d = (a - to + PI).rem_euclid(TAU) - PI;
                (1.0 - (d / wide).abs()).max(0.0)
            };
            let r = 1.0 + 0.04 * cos(2.0 * a) - 0.24 * eio(near(PI / 2.0, 0.6)) - 0.1 * eio(near(1.5 * PI, 0.42))
                + 0.05 * sin(a);
            (r * cos(a) * squeeze, 1.04 * r * sin(a))
        })
        .collect()
}

/// The shade on an apple's lower right: a sickle along its outline, from its point `from` (of forty) on.
fn apple_shade(from: i32) -> Vec<P> {
    let line = apple_line(1.0);
    let n = line.len() as i32;
    let at = |i: i32| line[i.rem_euclid(n) as usize];
    let edge = (from..=3).map(|i| (at(i).0 * 0.985, at(i).1 * 0.985));
    let inner = (from..=3).rev().map(|i| {
        let k = 0.985 - 0.3 * bump(f64::from(i + 13) / 16.0);
        (at(i).0 * k, at(i).1 * k)
    });
    edge.chain(inner).collect()
}

/// The fruit with its middle at `at`, turned by `roll`, `k` big, pressed flat by `flat` as it lands; its worm's hole on the
/// side `d` (1 right, -1 left).
fn fruit(fx: &mut Fx, f: Fruit, at: P3, d: f64, roll: f64, k: f64, flat: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k * (1.0 + 0.3 * flat), k * (1.0 - 0.35 * flat)));
    match f {
        Fruit::Apple => {
            t.taper(
                &smooth(&[(0.0, 0.62), (0.03, 0.95), (0.16, 1.24)], 3),
                0.075 * k,
                0.1 * k,
                BARK,
            );
            t.slab(
                &smooth(
                    &[
                        (0.08, 0.9),
                        (0.3, 1.3),
                        (0.72, 1.42),
                        (1.05, 1.3),
                        (0.8, 1.0),
                        (0.42, 0.86),
                        (0.08, 0.9),
                    ],
                    3,
                ),
                LEAF,
            );
            t.slab(&apple_line(1.0), APPLE)
                .slab(&apple_shade(-13), mix(APPLE, INK, 0.28))
                .flat()
                .oval((-0.42, 0.4), 0.19, 0.27, mix(APPLE, WHITE, 0.8))
                .flat();
        }
        Fruit::Pineapple => {
            for (a, long) in [
                (-0.95, 0.8),
                (0.95, 0.8),
                (-0.55, 1.05),
                (0.55, 1.05),
                (-0.2, 1.25),
                (0.22, 1.2),
            ] {
                let leaf = put(
                    (0.0, 0.7),
                    -a,
                    &[
                        (-0.2, 0.0),
                        (-0.16, 0.5 * long),
                        (0.0, long),
                        (0.16, 0.5 * long),
                        (0.2, 0.0),
                    ],
                );
                t.slab(&leaf, mix(LEAF, INK, if a.abs() > 0.8 { 0.25 } else { 0.05 }));
            }
            t.oval((0.0, -0.05), 0.84, 1.0, hex(0xf3a81c));
            for i in -3..=3 {
                // (lines across it at a slant, both ways, from skin to skin)
                let x = 0.34 * f64::from(i);
                for dir in [-1.0, 1.0] {
                    let on = |v: f64| (x + 0.5 * v * dir, -0.05 + v);
                    let inside = |v: f64| {
                        let p = on(v);
                        dist((0.0, 0.0), (p.0 / 0.76, v / 0.9)) < 1.0
                    };
                    let mut line = (-18..=18).map(|n| 0.05 * f64::from(n)).filter(|v| inside(*v));
                    if let Some(first) = line.next() {
                        let last = line.next_back().unwrap_or(first);
                        t.rod(on(first), on(last), 0.035 * k, hex(0xb8620c)).flat();
                    }
                }
            }
            t.oval((-0.36, 0.38), 0.12, 0.2, hex(0xffe08a)).flat();
        }
        Fruit::Melon => {
            t.taper(
                &smooth(&[(0.0, 1.1), (-0.05, 1.34), (0.14, 1.5)], 3),
                0.09 * k,
                0.07 * k,
                BARK,
            );
            t.oval((0.0, 0.0), 1.42, 1.26, hex(0x58b03c));
            for (x, w) in [(-1.05, 0.1), (-0.58, 0.15), (0.0, 0.17), (0.58, 0.15), (1.05, 0.1)] {
                let line: Vec<P> = (0..=8)
                    .map(|i| {
                        let v = f64::from(i) / 4.0 - 1.0;
                        let zig = if i % 2 == 0 { 0.07 } else { -0.07 };
                        (x * (1.0 - 0.96 * v * v).max(0.0).sqrt() + zig * (1.0 - v * v), 1.16 * v)
                    })
                    .collect();
                t.taper(&line, w * k, w * k, hex(0x1e6b2c)).flat();
            }
            t.oval((-0.66, 0.6), 0.2, 0.26, hex(0xd8f5b0)).flat();
        }
    }
    let hole = f.hole();
    t.oval((d * hole.0, hole.1), 0.2, 0.2, hex(0x3c0d14)).flat();
    fx.tool(t);
}

/// The sight on what it aims at: a hoop and four lines in, `r` round.
fn sight(fx: &mut Fx, at: P, r: f64, col: Col, a: f64) {
    let h = MID + 0.9;
    fx.ring3(up(at, h), r, 0.1, col, a);
    for i in 0..4 {
        let way = f64::from(i) * PI / 2.0;
        let line = vec![(polar(at, way, r + 0.36), 0.075), (polar(at, way, r - 0.36), 0.075)];
        fx.band(h, line, col, 0.2, true, a);
    }
}

// ---- Hold still

/// Where the grip of its bow is, from the middle of its ball.
const GRIP: f64 = 1.45;
/// When its arrows leave the bow, in beats: an ordinary one, Cupid's, and the last one (as in the table of the winds).
const LOOSE: [f64; 3] = [-1.0, -2.0, -2.0];
const WORM: Col = hex(0xd3e04e);

/// How far it has drawn its bow in the wind-up of an ordinary shot: three pulls, one on each beat.
fn drawn(s: &Strike) -> f64 {
    0.4 * eo(s.on(-3.5, -3.25)) + 0.35 * eo(s.on(-3.0, -2.75)) + 0.25 * eo(s.on(-2.5, -2.25))
}

fn hold_still(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let dir = s.dir();
    fx.no_ring();
    let steel = Archer {
        k: 1.0,
        way: s.way,
        head: Head::Steel,
    };
    archer(fx, s, s.since(LOOSE[0]), &steel);
    let what = Fruit::of(s);
    let (touch, end) = shot.at(1.0);
    let target = s.aim.unwrap_or(touch);
    // (a melon and a pineapple it goes right through, if they sit on whom it hits: from above)
    let hit = (s.blows.first())
        .filter(|b| what != Fruit::Apple && shot.on == On::Ball && !b.shielded && dist(b.at, target) < 0.6);
    // the fruit comes down on its head, and stays there whatever happens
    let foot = 0.93 + what.foot();
    if s.b < 0.0 {
        let falls = seg(s.b, -4.0, -3.5);
        let scared = s.on(-3.0, -2.6) * (1.0 - s.on(-2.1, -2.0));
        let shake = 0.055 * scared * sin(s.t * 62.0);
        let land = fade(s.since(-3.5), 0.22);
        let at = (target.0 + shake, target.1 - foot + 0.3 * land - 7.0 * (1.0 - ei(falls)));
        if falls > 0.0 {
            let roll = 0.6 * (1.0 - falls) * dir + 0.05 * shake;
            fruit(fx, what, up(at, MID + 0.3), -dir, roll, 1.0, land);
        }
        if let Some(i) = ball_at(s, target) {
            let still = Pose {
                off: (shake, 0.0),
                squash: -0.16 * land,
                way: PI / 2.0,
                ..Pose::REST
            };
            fx.pose(i, still);
        }
        // the sight: wide and unsteady, nearer on every beat, and then quite still
        let step = eo(s.on(-3.5, -3.2)) + eo(s.on(-3.0, -2.7)) + eo(s.on(-2.5, -2.2));
        let r = lerp(4.4, 1.35, step / 3.0);
        let wild = 0.55 * (1.0 - s.on(-2.6, -2.1)) * s.on(-3.6, -3.4);
        let c = (
            target.0 + wild * sin(s.t * 9.0),
            target.1 - foot + wild * cos(s.t * 7.3),
        );
        let still = s.on(-2.1, -2.0);
        sight(
            fx,
            c,
            r,
            mix(s.col, WHITE, 0.2 + 0.35 * still),
            s.on(-3.6, -3.4) * (1.0 - s.on(-0.5, -0.2)),
        );
        if s.b >= LOOSE[0] {
            let u = s.on(LOOSE[0], 0.0);
            let (tip, way) = match hit {
                Some(b) => dives(shot, b.at, dir, u),
                None => shot.at(u),
            };
            fx.streaks(up(off(tip, way, -LONG, 0.0), MID), way, 3.0, 0.7, WHITE, 0.9);
            arrow(fx, up(tip, MID + 1.2), way, LONG, 1.0, Head::Steel);
        }
        return;
    }
    if let Some(b) = hit {
        match what {
            Fruit::Melon => pips(fx, s, b),
            _ => cocktail(fx, s, b),
        }
        return;
    }
    // and the arrow is in the enemy
    let popped = s.blows.first().is_some_and(|b| b.landed() && b.popped);
    let near = shot.on == On::Ball && !popped && dist(touch, target) < 1.6;
    let u = seg(s.age, 0.02, s.beat);
    let heave = 0.5 * eo(s.on(3.0, 3.15)) - 0.2 * eio(s.on(3.26, 3.46)) + 0.7 * eo(s.on(3.5, 3.64));
    let heave = if near { heave * (1.0 - s.on(4.0, 4.06)) } else { 0.0 };
    let down = if popped { 0.9 * ei(u) } else { 0.0 };
    let at = (target.0, target.1 - foot + down - 2.2 * bump(u));
    let land = fade(s.age - s.beat, 0.2);
    let lean = -dir * 0.16 * heave;
    fruit(
        fx,
        what,
        up(at, MID + 0.3 + 1.5 * bump(u)),
        -dir,
        dir * TAU * eio(u) + lean,
        1.0,
        land + 0.2 * heave,
    );
    // it hums; a spring once it is in, a wobble at every heave
    let hum = 0.16 * ring(s.now, 8.0, 0.9);
    let back = 0.26 * heave;
    if shot.on == On::Dome {
        // it breaks its nose on a dome, and tumbles away
        let u = seg(s.now, 0.0, 0.9);
        let p = off(touch, end, -3.4 * eo(u), 0.0);
        if u < 1.0 {
            arrow(
                fx,
                up((p.0, p.1 - 2.4 * bump(u)), MID + 1.0 + 3.0 * bump(u)),
                end + dir * 9.0 * u,
                LONG,
                1.0 - ei(u),
                Head::Steel,
            );
        }
    } else if popped {
        // nobody there any more: it drops, and lies on the mat
        let u = eo(s.on(0.05, 0.6));
        let p = off(touch, end, 0.7 * u, 0.0);
        arrow(
            fx,
            up(p, lerp(MID + 0.6, LOW, u)),
            turn(end, 0.12 + if dir > 0.0 { 0.0 } else { PI }, u),
            LONG,
            1.0,
            Head::Steel,
        );
    } else if near && s.b >= 4.0 {
        let u = s.on(4.0, 4.5);
        let p = polar(touch, end, -3.0 * eo(u));
        arrow(
            fx,
            up((p.0, p.1 - 1.6 * bump(u)), MID + 1.8),
            end - dir * 5.0 * u,
            LONG,
            1.0,
            Head::Steel,
        );
        fx.splash(
            up(touch, MID + 0.8),
            Some(end + PI),
            s.since(4.0),
            0.45,
            9,
            5.5,
            mix(s.col, WHITE, 0.3),
            s.seed + 5,
        );
    } else {
        arrow(
            fx,
            up(polar(touch, end, -back), MID + 0.6),
            end + hum,
            LONG - 0.9 + 0.7 * back,
            1.0,
            Head::Buried,
        );
    }
    if near
        && heave > 0.0
        && let Some(i) = ball_at(s, target)
    {
        let tug = Pose {
            off: polar((0.0, 0.0), end, -0.7 * back),
            squash: 0.8 * back,
            way: end,
            ..Pose::REST
        };
        fx.pose(i, tug);
    }
    // and it has a worm
    let hole = what.hole();
    let hole = put(at, lean, &[(-dir * hole.0, -hole.1)])[0];
    let tale = Tale {
        hole,
        rim: polar(touch, end, -back),
        end,
        near,
        heave,
    };
    worm(fx, s, &tale);
}

// ---- Right through it: a hat of melon, and a cocktail

/// Its way as it comes down through the fruit: nearly from above. The fletching stands over the enemy's head like a feather.
fn from_above(dir: f64) -> f64 {
    PI / 2.0 - 0.3 * dir
}

/// How deep in the enemy its point is.
const DEEP: f64 = 0.72;

/// Its flight, `u` of it done: off as every arrow of its goes, but up, and down through the fruit into the ball at `c`.
fn dives(shot: &Shot, c: P, dir: f64, u: f64) -> (P, f64) {
    let (from, to) = (shot.at(0.0).0, polar(c, from_above(dir), -DEEP));
    let over = polar(to, from_above(dir), -(0.55 * dist(from, to)).max(5.0));
    let line = curve(from, over, to, 24);
    let at = |u: f64| along(shot.at(u).0, along_path(&line, u).0, eio(seg(u, 0.0, 0.6)));
    (at(u), angle(at((u - 0.03).max(0.0)), at((u + 0.03).min(1.0))))
}

const RIND: Col = hex(0x58b03c);
const STRIPE: Col = hex(0x1e6b2c);
const PITH: Col = hex(0xeaf7c4);
const MELON: Col = hex(0xff3f4d);
const PIP: Col = hex(0x231318);

/// A place beside `c` with room for something: the freest of a few, the shooter's side first.
fn room(s: &Strike, c: P) -> P {
    let dir = s.dir();
    let mut best = ((0.0, 0.0), f64::MIN);
    for (x, y, likes) in [
        (-2.75, 0.95, 0.8),
        (-2.75, -0.6, 0.4),
        (2.75, 0.95, 0.0),
        (2.75, -0.6, 0.0),
    ] {
        let p = (c.0 + x * dir, c.1 + y);
        let near = (s.foes.iter().chain(&s.mates))
            .map(|b| dist(b.at, p))
            .fold(3.4, f64::min);
        let edge = if (1.4..s.page.0 - 1.4).contains(&p.0) && (1.4..s.page.1 - 1.4).contains(&p.1) {
            0.0
        } else {
            -4.0
        };
        if near + likes + edge > best.1 {
            best = (p, near + likes + edge);
        }
    }
    best.0
}

/// Half a melon, the middle of its cut at `at`, turned by `roll`: `cap`, its round side up, or lying open with its flesh up.
fn half_melon(fx: &mut Fx, at: P3, roll: f64, k: f64, cap: bool, flat: f64) {
    if k < 0.04 {
        return;
    }
    let up_ = if cap { 1.0 } else { -1.0 };
    let deep = if cap { 1.12 } else { 1.0 };
    let mut t = Tool::new(Place::facing(at, roll).scaled(k * (1.0 + 0.16 * flat), k * (1.0 - 0.3 * flat)));
    let shell: Vec<P> = (0..=18)
        .map(|i| {
            let a = f64::from(i) * PI / 18.0;
            (1.5 * cos(a), up_ * deep * sin(a))
        })
        .collect();
    t.slab(&shell, RIND);
    for (x, w) in [(-0.98, 0.13), (-0.42, 0.17), (0.24, 0.18), (0.86, 0.14)] {
        let line: Vec<P> = (0..=6)
            .map(|i| {
                let v = f64::from(i) / 6.0;
                let zig = if i % 2 == 0 { 0.07 } else { -0.07 };
                (
                    x * (1.0 - 0.62 * v * v) + zig,
                    up_ * v * deep * (1.0 - x * x / 2.5).max(0.0).sqrt() * 0.96,
                )
            })
            .collect();
        t.taper(&line, w * k, 0.6 * w * k, STRIPE).flat();
    }
    if cap {
        // its cut edge, and what still runs out of it
        t.rod((-1.42, 0.0), (1.42, 0.0), 0.17 * k, PITH)
            .rod((-1.3, -0.1), (1.3, -0.1), 0.1 * k, MELON)
            .flat();
        for (x, y) in [(-0.95, 0.34), (-0.3, 0.55), (0.62, 0.42)] {
            t.rod((x, -0.1), (x, -y), 0.11 * k, MELON).flat();
        }
    } else {
        t.oval((0.0, 0.0), 1.5, 0.62, PITH)
            .oval((0.0, 0.01), 1.27, 0.46, MELON)
            .flat();
        for (x, y) in [
            (-0.85, 0.05),
            (-0.45, 0.24),
            (0.52, 0.22),
            (0.9, 0.02),
            (0.42, -0.24),
            (-0.4, -0.23),
        ] {
            t.oval((x, y), 0.09, 0.065, PIP).flat();
        }
    }
    fx.tool(t);
}

/// The worm from `foot` to its head: `line` is its body, `look` where it looks (a direction), `cheeks` how full its mouth is,
/// `shut` its eyes; in dark glasses, if it wears them.
fn crawler(fx: &mut Fx, h: f64, line: &[P], look: P, cheeks: f64, shut: bool, shades: bool) {
    let (Some(&head), true) = (line.last(), line.len() > 3) else {
        return;
    };
    let mut t = Tool::new(Place::page(h));
    t.taper(line, 0.22, 0.26, WORM);
    for i in (2..line.len().saturating_sub(2)).step_by(3) {
        let a = angle(line[i - 1], line[i + 1]) + PI / 2.0;
        t.taper(
            &[polar(line[i], a, 0.19), polar(line[i], a, -0.19)],
            0.035,
            0.035,
            mix(WORM, INK, 0.38),
        )
        .flat();
    }
    let r = 0.46 + 0.2 * cheeks;
    t.dot(head, r, WORM);
    if cheeks > 0.1 {
        let side = if look.0 >= 0.0 { 1.0 } else { -1.0 };
        t.dot(
            (head.0 + 0.3 * side, head.1 + 0.16),
            0.34 * cheeks + 0.1,
            mix(WORM, hex(0xff7a4a), 0.45),
        )
        .flat();
    }
    for d in [-1.0, 1.0] {
        let e = (head.0 + 0.26 * d, head.1 - 0.28);
        if shades {
            t.oval((e.0, e.1), 0.3, 0.24, INK).flat();
        } else if shut {
            t.dot(e, 0.25, WORM);
            t.taper(
                &[
                    (e.0 + 0.14 * d, e.1 - 0.11),
                    (e.0 - 0.11 * d, e.1),
                    (e.0 + 0.14 * d, e.1 + 0.11),
                ],
                0.045,
                0.045,
                INK,
            )
            .flat();
        } else {
            t.dot(e, 0.31, INK).flat().dot(e, 0.255, WHITE).flat();
            t.dot((e.0 + 0.1 * look.0, e.1 + 0.1 * look.1), 0.125, INK).flat();
        }
    }
    if shades {
        t.rod((head.0 - 0.3, head.1 - 0.36), (head.0 + 0.3, head.1 - 0.36), 0.05, INK)
            .flat();
        for d in [-1.0, 1.0] {
            t.rod(
                (head.0 + 0.26 * d - 0.12, head.1 - 0.24),
                (head.0 + 0.26 * d + 0.02, head.1 - 0.36),
                0.04,
                WHITE,
            )
            .flat();
        }
    }
    fx.tool(t);
}

/// The melon: right through it. It bursts over the enemy; one half is its hat now, with the arrow for a feather, and out of
/// the other the worm spits the pips at it, one on each eighth.
fn pips(fx: &mut Fx, s: &Strike, b: &Blow) {
    /// The beats a pip lands on.
    const SPITS: [f64; 3] = [2.0, 2.5, 3.0];
    /// The beat the hat is down.
    const HAT: f64 = 0.7;
    let (dir, c) = (s.dir(), b.at);
    let mid = (c.0, c.1 - 0.93 - Fruit::Melon.foot());
    let there = !b.popped;
    let way = from_above(dir);
    let away = s.on(4.0, 4.5);
    // SPLASH: what was in it, all over the page
    let wet = seg(s.now, 0.0, 0.16) * (1.0 - s.on(2.9, 3.9));
    if wet > 0.0 {
        fx.soak(
            (c.0 + 0.2 * dir, c.1 + 0.35),
            2.4 * eo(seg(s.now, 0.0, 0.3)),
            MELON,
            0.7 * wet,
            s.seed + 1,
        );
    }
    fx.crown(up((c.0, c.1 - 1.15), LOW), 3.7, seg(s.now, -0.05, 0.62), MELON, s.seed);
    fx.splash(up(mid, MID + 1.0), None, s.now, 0.6, 12, 8.0, MELON, s.seed + 2);
    fx.chips(up(mid, MID + 1.0), None, s.now, 0.85, 12, 7.5, PIP, s.seed + 3);
    // the hat: up, and down on its head
    let seat = if there { (c.0, c.1 - 0.55) } else { (c.0, c.1 + 0.5) };
    let u = s.on(0.0, HAT);
    let land = fade(s.since(HAT), 0.2);
    let flinch: f64 = SPITS.iter().map(|&p| fade(s.since(p), 0.2)).sum();
    let from = room(s, c);
    let push = if from.0 < c.0 { 1.0 } else { -1.0 };
    let hum = 0.12 * ring(s.now, 8.0, 0.8) + 0.1 * ring(s.since(HAT), 5.0, 0.6) + 0.07 * push * flinch;
    let shift = (0.16 * push * flinch, 0.16 * land);
    let up_ = 5.0 * eo(away);
    let k = 1.0 - ei(away);
    let tip = polar(c, way, -DEEP);
    let tip = if there { tip } else { (tip.0, tip.1 + 0.9 * ei(u)) };
    arrow(
        fx,
        up((tip.0 + shift.0, tip.1 + shift.1 - up_), MID + 0.5),
        way + hum + 4.0 * dir * away,
        LONG - 0.6,
        k,
        Head::Buried,
    );
    let hat_at = along((mid.0, mid.1 - 0.25), seat, ei(u));
    half_melon(
        fx,
        up(
            (hat_at.0 + shift.0, hat_at.1 + shift.1 - 1.5 * bump(u) - up_),
            MID + 0.7 + 2.0 * bump(u),
        ),
        -0.5 * dir * (1.0 - u) + 0.08 * dir + 0.5 * hum + 5.0 * dir * away,
        k,
        true,
        land,
    );
    // the other half: it flies off, turns over, and rocks there
    let v = s.on(0.0, 0.95);
    let lies = along((mid.0, mid.1 + 0.3), from, v);
    let side = if from.0 < c.0 { -1.0 } else { 1.0 };
    let gone = 1.0 - ei(s.on(3.45, 3.85));
    let bowl = (lies.0, lies.1 - 2.4 * bump(v));
    half_melon(
        fx,
        up(bowl, MID + 0.2 + 2.0 * bump(v)),
        side * TAU * eo(v) + 0.3 * ring(s.since(0.95), 3.0, 0.9),
        gone,
        false,
        fade(s.since(0.95), 0.16),
    );
    if v >= 1.0 {
        fx.dust((from.0, from.1 + 0.9), 1.5, seg(s.since(0.95), 0.0, 0.5), s.seed + 7);
    }
    // the worm in it: it looks out with its cheeks full, and spits
    let out = pop(s.on(1.3, 1.55)) * (1.0 - eio(s.on(3.25, 3.45)));
    if out > 0.05 {
        let load: f64 = SPITS
            .iter()
            .map(|&p| seg(s.b, p - 0.46, p - 0.2) * f64::from(s.b < p - 0.12))
            .sum();
        let shoot: f64 = SPITS.iter().map(|&p| fade(s.since(p - 0.12), 0.16)).sum();
        let lean = -side * (0.45 * shoot - 0.25 * load);
        let root = (from.0, from.1 + 0.1);
        let head = (root.0 + (lean - 0.1 * side) * out, root.1 - 1.45 * out + 0.1 * shoot);
        let line = smooth(&[root, (root.0 + 0.2 * side, root.1 - 0.6 * out), head], 7);
        let aim = angle(head, c);
        let look = if s.b < 1.75 {
            (cos(9.0 * s.b), 0.0)
        } else {
            (cos(aim), sin(aim))
        };
        crawler(
            fx,
            MID + 0.9,
            &line,
            look,
            load.max(0.5 * f64::from(s.b < 1.9)),
            shoot > 0.4,
            false,
        );
    }
    // the pips: on their way, and on its face
    for (i, &p) in SPITS.iter().enumerate() {
        let fly = seg(s.b, p - 0.14, p);
        if fly <= 0.0 || !there {
            continue;
        }
        let i = i as f64;
        let on = (
            c.0 - push * (0.5 - 0.42 * i) + 0.12 * push * i,
            c.1 + [0.12, 0.42, 0.06][i as usize],
        );
        let mouth = (from.0 - 0.6 * side, from.1 - 1.3);
        let at = along(mouth, on, fly);
        let stays = 1.0 - s.on(3.6, 3.9);
        let mut t = Tool::new(Place::along(up(at, MID + 1.1), angle(mouth, on)).scaled(stays, stays));
        t.oval((0.0, 0.0), 0.27, 0.17, PIP).flat();
        t.oval((-0.08, 0.05), 0.08, 0.05, WHITE).flat();
        if stays > 0.05 {
            fx.tool(t);
        }
        fx.star(up(on, MID + 0.9), 0.85, WHITE, s.since(p), s.seed + 60 + i as u64);
    }
    if there {
        fx.pose(
            b.ball,
            Pose {
                off: (0.16 * push * flinch, 0.18 * land),
                squash: -0.24 * land - 0.1 * flinch,
                way: if land > 0.0 { PI / 2.0 } else { 0.0 },
                roll: 7.0 * push * flinch,
                ..Pose::REST
            },
        );
        fx.splash(
            up((c.0, c.1 - 0.7), MID + 0.8),
            Some(-PI / 2.0),
            s.since(4.0),
            0.45,
            9,
            5.5,
            MELON,
            s.seed + 5,
        );
    }
}

const PULP: Col = hex(0xffd84a);
const PARASOL: [Col; 2] = [hex(0xff4fa0), hex(0xfff3fa)];
const TEAL: Col = hex(0x23c6c0);

/// A slice of pineapple, seen flat on or, `wide` below 1, turned.
fn slice(fx: &mut Fx, at: P3, roll: f64, k: f64, wide: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k * wide.abs().max(0.12), k));
    let round = |r: f64| -> Vec<P> {
        (0..=20)
            .map(|i| polar((0.0, 0.0), f64::from(i) * TAU / 20.0, r))
            .collect()
    };
    t.taper(&round(0.78), 0.2 * k, 0.2 * k, hex(0xc97a16));
    t.taper(&round(0.58), 0.25 * k, 0.25 * k, PULP);
    for i in 0..8 {
        let a = f64::from(i) * TAU / 8.0 + 0.2;
        t.rod(
            polar((0.0, 0.0), a, 0.42),
            polar((0.0, 0.0), a, 0.74),
            0.035 * k,
            hex(0xe09a1c),
        )
        .flat();
    }
    fx.tool(t);
}

/// A paper umbrella as they stand in a cocktail: its stick goes in at `at`, and leans by `roll`; `open` from 0 to 1.
fn parasol(fx: &mut Fx, at: P3, roll: f64, k: f64, open: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let (wide, high) = (lerp(0.22, 1.55, open), lerp(1.5, 0.95, open));
    let base = 0.95;
    t.rod((0.0, -0.3), (0.0, base + 0.5 * high), 0.075 * k, hex(0xf0c98a));
    // (its hem hangs in six bows)
    for i in 0..6 {
        let (x0, x1) = (-1.0 + f64::from(i) / 3.0, -1.0 + f64::from(i + 1) / 3.0);
        let hem = |x: f64| base + 0.2 * (1.0 - x * x) * -1.0 + 0.12;
        t.slab(
            &[
                (0.0, base + high),
                (wide * x0, hem(x0)),
                (wide * 0.5 * (x0 + x1), hem(0.5 * (x0 + x1)) - 0.13),
                (wide * x1, hem(x1)),
            ],
            PARASOL[(i % 2) as usize],
        )
        .flat();
    }
    t.taper(
        &[
            (-0.62 * wide, base + 0.36 * high),
            (0.0, base + 0.3 * high),
            (0.62 * wide, base + 0.36 * high),
        ],
        0.06 * k,
        0.06 * k,
        TEAL,
    )
    .flat();
    t.dot((0.0, base + high + 0.05), 0.13 * k, TEAL);
    fx.tool(t);
}

/// The pineapple: right through it, and it falls in slices. One of them on the enemy's rim, a paper umbrella, a cherry: it is a
/// cocktail, and the arrow is a straw. The worm in its dark glasses winds itself up it and has three gulps, and at each of them
/// the enemy gets less.
fn cocktail(fx: &mut Fx, s: &Strike, b: &Blow) {
    const GULPS: [f64; 3] = [2.0, 2.5, 3.0];
    let (dir, c) = (s.dir(), b.at);
    let mid = (c.0, c.1 - 0.93 - Fruit::Pineapple.foot());
    let there = !b.popped;
    // (it sinks over to one side, as a straw does)
    let way = from_above(dir) - 0.72 * dir * (eio(s.on(0.4, 0.8)) + 0.12 * ring(s.since(0.8), 3.0, 0.5));
    let away = s.on(4.0, 4.5);
    let clears = 1.0 - ei(s.on(3.5, 3.85));
    let gulp: f64 = GULPS.iter().map(|&p| fade(s.since(p), 0.26)).sum();
    let drunk: f64 = GULPS.iter().map(|&p| seg(s.b, p, p + 0.15)).sum::<f64>() * (1.0 - pop(s.on(3.4, 3.65)));
    // its juice
    fx.crown(up((c.0, c.1 - 1.4), LOW), 2.7, seg(s.now, -0.05, 0.5), PULP, s.seed);
    fx.splash(up(mid, MID + 1.0), None, s.now, 0.55, 10, 7.0, PULP, s.seed + 2);
    // nobody there any more: the slice lies on the mat like an island, and the umbrella stands in it
    let less = 1.0 - 0.075 * drunk;
    let body = if there { less } else { 0.0 };
    let seat = |x: f64, y: f64| (c.0 + x * dir * less, c.1 + y * less);
    // the slices: up with them, out, and down on the page; one of them comes down on the rim
    for i in 0..4u64 {
        let first = i == 0;
        let lands = if first { 0.6 } else { 0.8 + 0.1 * i as f64 };
        let u = s.on(0.0, lands);
        let a = -PI / 2.0 + (i as f64 - 2.5) * 0.75 * dir;
        let to = if first {
            if there { seat(1.12, -0.3) } else { (c.0, c.1 + 0.35) }
        } else {
            let far = 2.9 + 0.5 * rnd(s.seed, i);
            (
                c.0 + far * cos(a),
                c.1 + 0.9 + 0.5 * far * sin(a) + 1.1 * rnd(s.seed, 9 + i),
            )
        };
        let from = (mid.0, mid.1 + 0.42 * (i as f64 - 2.0));
        let p = along(from, to, u);
        let over = 1.6 + 1.2 * rnd(s.seed, 20 + i);
        let k = if first {
            lerp(1.0, if there { 0.92 } else { 1.7 }, u)
        } else {
            0.8
        };
        slice(
            fx,
            up(
                (p.0, p.1 - over * bump(u)),
                if first { MID + 0.5 } else { 0.5 } + 3.0 * bump(u),
            ),
            0.3 * dir * (1.0 - u)
                + if first && u >= 1.0 {
                    0.2 * ring(s.since(lands), 4.0, 0.5)
                } else {
                    0.0
                },
            k * if first {
                clears
            } else {
                1.0 - ei(s.on(1.9 + 0.15 * i as f64, 2.4 + 0.15 * i as f64))
            },
            if u < 1.0 { cos(4.0 * PI * u) } else { 1.0 },
        );
    }
    // its tuft goes up like a rocket, and off
    let u = s.on(0.0, 1.1);
    if u < 1.0 {
        let p = (mid.0 - 3.6 * dir * u, mid.1 - 0.9 - 1.6 * bump(u) + 2.6 * u);
        let mut t =
            Tool::new(Place::facing(up(p, MID + 1.0 + 3.0 * bump(u)), -dir * 5.0 * u).scaled(1.0 - ei(u), 1.0 - ei(u)));
        for (a, long) in [(-0.95, 0.8), (0.95, 0.8), (-0.5, 1.1), (0.5, 1.1), (0.0, 1.35)] {
            let leaf = [
                (-0.22, 0.0),
                (-0.18, 0.5 * long),
                (0.0, long),
                (0.18, 0.5 * long),
                (0.22, 0.0),
            ];
            t.slab(&put((0.0, 0.0), a, &leaf), mix(LEAF, INK, 0.1));
        }
        fx.tool(t);
    }
    // the arrow stands in it like a straw
    let tip = polar(c, way, -DEEP * less);
    let long = LONG - 1.05;
    let end = polar(tip, way, -long);
    if there {
        let hum = 0.12 * ring(s.now, 8.0, 0.8);
        let up_ = 4.0 * eo(away);
        arrow(
            fx,
            up((tip.0, tip.1 - up_), MID + 0.45),
            way + hum + 5.0 * dir * away,
            long,
            1.0 - ei(away),
            Head::Buried,
        );
        // (what goes up in it)
        for &p in &GULPS {
            let u = seg(s.b, p - 0.32, p + 0.02);
            if u > 0.0 && u < 1.0 {
                let at = along(tip, end, u);
                let mut t = Tool::new(Place::along(up(at, MID + 0.6), way));
                t.oval((0.0, 0.0), 0.34, 0.27, PULP);
                fx.tool(t);
            }
        }
        fx.splash(
            up((c.0, c.1 - 0.7), MID + 0.8),
            Some(-PI / 2.0),
            s.since(4.0),
            0.45,
            9,
            5.5,
            PULP,
            s.seed + 5,
        );
    } else {
        let u = eo(s.on(0.05, 0.6));
        arrow(
            fx,
            up(along(tip, (c.0 + 1.9 * dir, c.1 + 1.7), u), lerp(MID + 0.6, LOW, u)),
            turn(way, 0.1 + if dir > 0.0 { 0.0 } else { PI }, u),
            LONG,
            clears,
            Head::Steel,
        );
    }
    // the umbrella: plop, and it opens; and a cherry
    let open = pop(s.on(1.0, 1.22));
    let foot = if there {
        seat(0.12, -0.72)
    } else {
        (c.0 - 0.3 * dir, c.1 + 0.1)
    };
    let stuck = s.on(0.72, 0.9);
    if stuck > 0.0 {
        let twirl = 0.09 * sin(TAU * 0.5 * s.b);
        parasol(
            fx,
            up((foot.0, foot.1 - 3.0 * (1.0 - ei(stuck))), MID + 0.75),
            dir * (0.26 + twirl) + 0.3 * ring(s.since(1.0), 4.0, 0.5),
            1.3 * clears,
            open,
        );
    }
    let falls = s.on(1.1, 1.32);
    if falls > 0.0 && there {
        // (in the hole of the slice)
        let p = seat(1.12, -0.3);
        let hop = 0.5 * bump(s.on(1.32, 1.6));
        let mut t = Tool::new(
            Place::facing(up((p.0, p.1 - 4.0 * (1.0 - ei(falls)) - hop), MID + 0.65), 0.2 * dir).scaled(clears, clears),
        );
        t.taper(&smooth(&[(0.0, 0.25), (0.1, 0.62), (0.34, 0.86)], 3), 0.05, 0.05, BARK)
            .dot((0.0, 0.0), 0.42 * clears, hex(0xe21b3c))
            .dot((-0.12, 0.12), 0.09 * clears, WHITE)
            .flat();
        fx.tool(t);
    }
    // the worm, in its glasses
    let climbs = s.on(1.35, 1.8);
    if climbs > 0.0 && s.b < 4.0 {
        let fat = 1.0 + 0.2 * drunk;
        let sip = 0.14 * gulp;
        if there {
            // up the straw in three turns; its mouth is at the end of it
            let n = way + PI / 2.0;
            let shaft = |d: f64| polar(tip, way, -d);
            let top = lerp(0.5, long - 0.2, eio(climbs));
            let mut t = Tool::new(Place::page(MID + 0.9));
            for i in 0..4 {
                let d = top - 0.34 - 0.44 * f64::from(i);
                if d > 0.25 {
                    let (p, q) = (
                        polar(shaft(d - 0.1), n, 0.3 * fat),
                        polar(shaft(d + 0.14), n, -0.3 * fat),
                    );
                    t.taper(&[p, q], 0.2 * fat, 0.2 * fat, WORM);
                }
            }
            fx.tool(t);
            let neck = polar(shaft(top - 0.1), n, 0.34);
            let head = polar(shaft(top + 0.12 - sip), n, 0.62);
            let line = smooth(&[neck, polar(neck, n, 0.24), head, head], 4);
            crawler(fx, MID + 1.0, &line, (dir, 0.4), 0.9 * gulp.min(1.0), false, true);
        } else {
            // in the sun, on its back
            let at = (c.0 + 0.2 * dir, c.1 + 0.2);
            let line = smooth(
                &[
                    (at.0 + 1.35 * dir, at.1 + 0.5),
                    (at.0 + 0.7 * dir, at.1 + 0.05),
                    (at.0 + 0.1 * dir, at.1 + 0.3),
                    (at.0 - 0.45 * dir, at.1 - 0.35 * climbs),
                ],
                5,
            );
            crawler(fx, MID + 1.0, &line, (0.0, -1.0), 0.0, false, true);
        }
    }
    if body > 0.0 {
        let sucked = GULPS.iter().map(|&p| bump(seg(s.b, p - 0.32, p + 0.1))).sum::<f64>();
        fx.pose(
            b.ball,
            Pose {
                size: less,
                squash: -0.2 * sucked + 0.1 * gulp - 0.12 * fade(s.since(0.6), 0.16),
                way: 0.0,
                ..Pose::REST
            },
        );
    }
}

/// What the worm in the fruit has to do with.
struct Tale {
    /// Where it lives, on the page.
    hole: P,
    /// Where the arrow is in the enemy, and its way in.
    rim: P,
    end: f64,
    /// It can reach it.
    near: bool,
    /// How hard it pulls, 0 to 1.
    heave: f64,
}

/// The worm: on the beat and a half it looks out of its hole, looks round, sees the arrow, winds itself round it twice, and
/// heaves on three and on three and a half; on the next one the arrow is out, and so is the worm.
fn worm(fx: &mut Fx, s: &Strike, w: &Tale) {
    let out = pop(s.on(1.4, 1.62));
    if out <= 0.02 {
        return;
    }
    let dir = s.dir();
    let shaft = |d: f64| polar(w.rim, w.end, -d);
    // the shaft's side the worm comes from
    let n = {
        let a = w.end + PI / 2.0;
        let to = (w.hole.0 - shaft(1.3).0, w.hole.1 - shaft(1.3).1);
        if cos(a) * to.0 + sin(a) * to.1 >= 0.0 {
            a
        } else {
            a + PI
        }
    };
    let (sees, winds) = if w.near {
        (eio(s.on(2.0, 2.35)), eo(s.on(2.4, 2.75)))
    } else {
        (0.0, 0.0)
    };
    let lets_go = s.on(4.0, 4.12);
    let (sees, winds) = (sees * (1.0 - lets_go), winds * (1.0 - s.on(4.0, 4.02)));
    // its head: over its hole, then by the shaft, then behind its own two coils, thrown back as it heaves
    let nod = 0.12 * sin(TAU * s.b) * (1.0 - sees);
    let peeks = (w.hole.0 - dir * 0.75 * out + nod, w.hole.1 - 1.0 * out - 0.3 * lets_go);
    let by = polar(shaft(1.15), n, 0.75);
    let pulls = polar(polar(shaft(2.05), n, 0.85), w.end, -0.4 * w.heave);
    let head = along(along(peeks, by, sees), pulls, winds);
    let first = polar(w.hole, if dir > 0.0 { PI + 0.25 } else { -0.25 }, 0.5 * out);
    let ink = |t: &mut Tool, line: &[P]| {
        for i in (2..line.len().saturating_sub(1)).step_by(3) {
            let a = angle(line[i - 1], line[i + 1]) + PI / 2.0;
            t.taper(
                &[polar(line[i], a, 0.17), polar(line[i], a, -0.17)],
                0.03,
                0.03,
                mix(WORM, INK, 0.38),
            )
            .flat();
        }
    };
    let mut t = Tool::new(Place::page(MID + 1.5));
    if winds < 0.05 {
        let mid = along(first, head, 0.55);
        let mid = (mid.0 - dir * 0.16 * (1.0 - sees), mid.1 + 0.22 * (1.0 - sees));
        let line = smooth(&[w.hole, first, mid, head], 5);
        t.taper(&line, 0.2, 0.24, WORM);
        ink(&mut t, &line);
    } else {
        // from its hole to the shaft, round it twice, and up again
        let start = polar(shaft(0.95), n, 0.26);
        let mid = along(first, start, 0.5);
        let slack = 0.3 * (1.0 - w.heave);
        let line = smooth(&[w.hole, first, polar(mid, n, slack), start], 5);
        t.taper(&line, 0.2, 0.2, WORM);
        ink(&mut t, &line);
        for i in 0..3 {
            let d = 0.95 + 0.42 * f64::from(i);
            let k = seg(winds, 0.25 * f64::from(i), 0.25 * f64::from(i) + 0.4);
            if k > 0.0 {
                let (p, q) = (polar(shaft(d), n, 0.27), polar(shaft(d + 0.2), n, -0.27));
                t.taper(&[p, along(p, q, k)], 0.19, 0.19, WORM);
            }
        }
        let neck = smooth(&[polar(shaft(1.95), n, 0.1), polar(shaft(2.1), n, 0.45), head], 4);
        t.taper(&neck, 0.2, 0.24, WORM);
    }
    // its head, its eyes: they look at the arrow, and are shut tight as it heaves
    let shut = seg(w.heave, 0.3, 0.6);
    t.dot(head, 0.4, WORM);
    let look = if w.near && s.b < 4.0 {
        let a = angle(head, shaft(0.6));
        let round = (cos(5.0 * s.b), 0.0);
        let to = (cos(a), sin(a));
        along(round, to, s.on(1.85, 2.0))
    } else if w.near {
        (0.0, -0.6)
    } else {
        let a = angle(head, w.rim);
        (cos(a), sin(a))
    };
    for d in [-1.0, 1.0] {
        let e = (head.0 + 0.23 * d, head.1 - 0.24);
        if shut > 0.5 {
            t.dot(e, 0.22, WORM);
            let tight = [
                (e.0 + 0.13 * d, e.1 - 0.1),
                (e.0 - 0.1 * d, e.1),
                (e.0 + 0.13 * d, e.1 + 0.1),
            ];
            t.taper(&tight, 0.04, 0.04, INK).flat();
        } else {
            t.dot(e, 0.27, INK).flat();
            t.dot(e, 0.22, WHITE).flat();
            t.dot((e.0 + 0.09 * look.0, e.1 + 0.09 * look.1), 0.11, INK).flat();
        }
    }
    fx.tool(t);
}

/// The ball that stands at `at`.
fn ball_at(s: &Strike, at: P) -> Option<usize> {
    (s.foes.iter().chain(&s.mates))
        .find(|f| dist(f.at, at) < 0.3)
        .map(|f| f.ball)
}

/// How it stands as it shoots.
struct Archer {
    /// How big its bow is.
    k: f64,
    /// Which way it aims.
    way: f64,
    /// What its arrow has for a point.
    head: Head,
}

/// The archer: hat on, bow up, three pulls, quite still, and gone is the arrow (`gone` seconds ago).
fn archer(fx: &mut Fx, s: &Strike, gone: f64, a: &Archer) {
    let dir = s.dir();
    let k = pop(s.on(-4.0, -3.6)) * (1.0 - ei(s.on(1.0, 1.5)));
    let (pull, hum) = if gone >= 0.0 {
        (0.0, 0.5 * ring(gone, 11.0, 0.5))
    } else {
        (drawn(s), 0.0)
    };
    let back = off((0.0, 0.0), a.way, -0.3 * pull - 0.35 * fade(gone, 0.3), 0.0);
    fx.pose(
        s.who,
        Pose {
            off: back,
            squash: -0.12 * pull,
            way: a.way,
            ..Pose::REST
        },
    );
    let me = (s.me.0 + back.0, s.me.1 + back.1);
    let grip = polar(s.me, a.way, GRIP * lerp(1.0, a.k, 0.35));
    bow(fx, up(grip, LOW), a.way, pull, hum, k * a.k);
    if gone < 0.0 && k > 0.5 {
        let tip = off(grip, a.way, a.k * (LONG - nock(pull)), 0.0);
        arrow(fx, up(tip, MID + 0.5), a.way, LONG, a.k, a.head);
    }
    let jump = 0.5 * bump(seg(gone, 0.0, 0.35));
    hat(
        fx,
        up((me.0 - 0.06 * dir, me.1 - 0.72 - jump), MID + 0.9),
        dir,
        0.12 * pull * dir,
        k.min(1.0),
    );
}

// ---- LOVE AT FIRST SHOT

const PINK: Col = hex(0xff5fa2);
const ROSE: Col = hex(0xd61f6a);
const CACTUS: Col = hex(0x3fa64a);
const CLAY: Col = hex(0xd2703a);

/// A heart round `c` on a thing's own page (up is up), half as wide as `r` says twice, turned by `a`.
fn heart_line(c: P, r: f64, a: f64) -> Vec<P> {
    let pts: Vec<P> = (0..28)
        .map(|i| {
            let t = f64::from(i) * TAU / 28.0;
            let s = sin(t);
            let y = 13.0 * cos(t) - 5.0 * cos(2.0 * t) - 2.0 * cos(3.0 * t) - cos(4.0 * t);
            (16.0 * s * s * s * r / 16.0, (y + 2.5) * r / 16.0)
        })
        .collect();
    put(c, a, &pts)
}

/// A solid heart at `at`, `r` its half width, rolled by `roll`.
fn heart(fx: &mut Fx, at: P3, r: f64, roll: f64, col: Col) {
    if r <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(&heart_line((0.0, 0.0), r, 0.0), col);
    if r > 0.25 {
        t.oval((-0.42 * r, 0.42 * r), 0.17 * r, 0.22 * r, mix(col, WHITE, 0.75))
            .flat();
    }
    fx.tool(t);
}

/// How hard a heart beats `since` seconds after the beat: ba-dum.
fn badum(since: f64) -> f64 {
    0.7 * bump(seg(since, 0.0, 0.13)) + bump(seg(since, 0.15, 0.33))
}

/// Cupid's flight at `u` of its way: a swoon of a way, with a loop in the middle of it; the point and the way there.
fn swoon(shot: &Shot, u: f64) -> (P, f64) {
    let at = |u: f64| {
        // it takes its time, and rushes at the end
        let v = seg(u, 0.0, 1.0);
        let along_ = if v < 0.78 {
            0.62 * v / 0.78
        } else {
            lerp(0.62, 1.0, ei(seg(v, 0.78, 1.0)).max(seg(v, 0.78, 1.0) * 0.6))
        };
        let (p, _) = shot.at(along_);
        let l = seg(v, 0.3, 0.72);
        let turn_ = TAU * eio(l);
        let r = 1.7;
        (p.0 + r * sin(turn_), p.1 - r * (1.0 - cos(turn_)))
    };
    let (p, q) = (at((u - 0.012).max(0.0)), at((u + 0.012).min(1.0)));
    (at(u), angle(p, q))
}

fn love(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let thump = badum(s.since((s.b * 2.0).floor().clamp(-7.0, -5.0) / 2.0));
    let grown = 0.3 * eo(s.on(-3.5, -3.3)) + 0.3 * eo(s.on(-3.0, -2.8)) + 0.4 * eo(s.on(-2.5, -2.3));
    let sweet = Archer {
        k: 1.0,
        way: s.way,
        head: Head::Heart(0.4 * grown - 0.35 + 0.22 * thump),
    };
    archer(fx, s, s.since(LOOSE[1]), &sweet);
    if s.b < 0.0 {
        if s.b >= LOOSE[1] {
            let gone = s.on(LOOSE[1], 0.0);
            let (tip, way) = swoon(shot, gone);
            // small hearts come out of it all the way
            for i in 0..9u64 {
                let born = i as f64 / 9.0;
                let age = (gone - born) * 2.0 * s.beat;
                if !(0.0..0.75).contains(&age) {
                    continue;
                }
                let (p, a) = swoon(shot, born);
                let p = off(p, a, -2.0, 0.35 * rnd2(s.seed, i));
                heart(
                    fx,
                    up((p.0 + 0.2 * sin(8.0 * age + i as f64), p.1 - 0.9 * age), MID + 0.2),
                    (0.3 + 0.12 * rnd(s.seed, 40 + i)) * pop(seg(age, 0.0, 0.15)) * (1.0 - ei(seg(age, 0.4, 0.75))),
                    0.3 * rnd2(s.seed, 60 + i),
                    PINK,
                );
            }
            let beats = 0.2 * badum(s.since(s.b.floor()));
            arrow(fx, up(tip, MID + 1.2), way, LONG, 1.0, Head::Heart(0.05 + beats));
        }
        return;
    }
    let (touch, end) = shot.at(1.0);
    // the heart bursts on the glass into a ring of small ones
    for i in 0..9u64 {
        let u = seg(s.age, 0.0, 0.7 + 0.2 * rnd(s.seed, i));
        if u >= 1.0 {
            continue;
        }
        let a = TAU * (i as f64 + 0.5 * rnd(s.seed, 20 + i)) / 9.0;
        let p = polar(s.blows.first().map_or(touch, |b| b.at), a, 1.0 + 3.0 * eo(u));
        heart(
            fx,
            up(p, MID + 1.0 + bump(u)),
            0.5 * (1.0 - ei(u)),
            0.5 * rnd2(s.seed, 30 + i),
            PINK,
        );
    }
    let stays = shot.on == On::Ball && s.given.iter().any(|g| g.what == Wear::Left);
    let hum = 0.16 * ring(s.now, 8.0, 0.9);
    let pulled = s.on(4.0, 4.45);
    if stays && pulled < 1.0 {
        // (it goes with the ball it is in)
        let balls: Vec<P> = s.foes.iter().chain(&s.mates).map(|f| f.at).collect();
        let at = s.blows.first().map_or(s.to, |b| b.at);
        let gone_over = beside(s.dir(), at, s.page, &balls) * shuffled(|b| s.since(b));
        let p = polar((touch.0 + gone_over, touch.1), end, -3.5 * eo(pulled));
        arrow(
            fx,
            up(p, MID + 0.6),
            end + hum + 5.0 * pulled,
            LONG - 0.9,
            1.0,
            Head::Buried,
        );
    }
}

/// Where the cactus of a ball in love at `at` stands: beside it, on the side it does not come from (`dir` is the way it
/// came), where there is room on the page and between the other `balls`.
fn beside(dir: f64, at: P, page: P, balls: &[P]) -> f64 {
    let room = |d: f64| {
        let p = (at.0 + 3.0 * d, at.1);
        let on_page = p.0 > 1.6 && p.0 < page.0 - 1.6;
        on_page && balls.iter().all(|b| dist(*b, at) < 0.3 || dist(*b, p) > 2.6)
    };
    if room(dir) || !room(-dir) { dir } else { -dir }
}

/// How far toward its cactus a ball in love has shuffled, balls: a step on every half beat from the second one on (`since`
/// tells how many seconds ago a beat was).
fn shuffled(since: impl Fn(f64) -> f64) -> f64 {
    let step = |b: f64| eo(seg(since(b), 0.0, 0.16));
    1.035 * (0.09 * step(1.5) + 0.12 * (step(2.0) + step(2.5) + step(3.0) + step(3.5)))
}

/// How far from the ball's place the cactus stands.
const APART: f64 = 3.15;

/// The cactus in its pot, the pot's foot at `at`; it leans by `lean`, is `k` big and pressed by `flat`; its arm on the side
/// `side` is `hug` of the way round whoever stands there, and drawn apart from it, over the ball.
fn cactus(fx: &mut Fx, at: P3, side: f64, lean: f64, k: f64, flat: f64, hug: f64) {
    if k <= 0.03 {
        return;
    }
    let place = |h: f64| {
        Place::facing(up((at.0, at.1), h), lean).scaled(side * k * (1.0 + 0.2 * flat), k * (1.0 - 0.25 * flat))
    };
    let mut t = Tool::new(place(at.2));
    // its far arm, its body, its flower, its pot
    let green = CACTUS;
    let far = smooth(&[(-0.4, 1.75), (-1.0, 1.78), (-1.18, 2.1), (-1.16, 2.75)], 4);
    t.taper(&far, 0.3 * k, 0.28 * k, green);
    t.taper(&[(0.0, 0.9), (0.0, 2.0), (0.0, 3.15)], 0.66 * k, 0.6 * k, green);
    for x in [-0.24, 0.26] {
        t.taper(
            &[(x, 1.0), (0.96 * x, 2.4), (0.7 * x, 3.5)],
            0.035 * k,
            0.03 * k,
            mix(green, INK, 0.42),
        )
        .flat();
    }
    // its needles, in pairs, a V each
    for (x, y) in [
        (-0.46, 1.5),
        (0.02, 1.75),
        (0.5, 1.5),
        (-0.44, 2.3),
        (0.02, 2.55),
        (0.46, 2.3),
        (0.0, 3.2),
        (-1.17, 2.35),
    ] {
        for d in [-0.11, 0.11] {
            t.taper(&[(x, y - 0.08), (x + d, y + 0.1)], 0.03 * k, 0.02 * k, hex(0xfdf6c4))
                .flat();
        }
    }
    for i in 0..5 {
        let a = TAU * f64::from(i) / 5.0 + 0.3;
        t.oval(put((0.0, 3.86), a, &[(0.3, 0.0)])[0], 0.24, 0.24, PINK);
    }
    t.oval((0.0, 3.86), 0.17, 0.17, hex(0xffd84a));
    t.slab(&[(-0.86, 0.95), (0.86, 0.95), (0.66, -0.15), (-0.66, -0.15)], CLAY);
    t.bar(-1.0, 0.78, 1.0, 1.2, mix(CLAY, WHITE, 0.12));
    fx.tool(t);
    // the arm on the ball's side
    let mut t = Tool::new(place(at.2 + if hug > 0.02 { 1.6 } else { 0.0 }));
    let up_ = [(0.4, 1.45), (1.0, 1.48), (1.2, 1.85), (1.18, 2.55)];
    let round = [(0.4, 1.9), (1.3, 2.25), (2.3, 2.0), (2.9, 1.2)];
    let arm: Vec<P> = (0..4).map(|i| along(up_[i], round[i], hug)).collect();
    t.taper(&smooth(&arm, 4), 0.3 * k, 0.28 * k, green);
    for i in [1usize, 2, 3] {
        let p = arm[i];
        t.taper(
            &[(p.0 - 0.1, p.1 - 0.08), (p.0 + 0.1, p.1 + 0.1)],
            0.03 * k,
            0.03 * k,
            hex(0xf8f3c8),
        )
        .flat();
    }
    fx.tool(t);
}

/// What it leaves on a ball.
fn worn(fx: &mut Fx, w: &Worn) {
    if w.what == Wear::Left && w.level == Some(Level::Lv2) {
        in_love(fx, w);
    }
}

/// In love: hearts for glasses, a cactus comes down beside it with its arms wide open, it shuffles nearer on every beat, and
/// as the trap goes off it hugs it.
fn in_love(fx: &mut Fx, w: &Worn) {
    let side = beside(if w.side == 0 { 1.0 } else { -1.0 }, w.at, w.page, &w.balls);
    let gone = w.ended;
    let foot = (w.at.0 + APART * side, w.at.1 + 1.55);
    let since = |b: f64| w.age - b * w.beat;
    let near = 1.15;
    let hugs = gone.map_or(0.0, |g| 1.0 - eo(seg(g, 0.28, 0.5)));
    let off_ = match gone {
        None => shuffled(since),
        Some(g) => lerp(near * 0.52, near, eo(seg(g, 0.0, 0.05))) * hugs - 0.5 * bump(seg(g, 0.3, 0.6)),
    };
    let hop = [1.5, 2.0, 2.5, 3.0, 3.5]
        .map(|b| bump(seg(since(b), 0.0, 0.2)))
        .into_iter()
        .sum::<f64>();
    let gasp = bump(seg(since(1.25), 0.0, 0.25));
    let left = gone.map_or(1.0, |g| 1.0 - ei(seg(g, 0.95, 1.2)));
    let shake = gone.map_or(0.0, |g| 0.09 * fade(g, 0.8) * sin(w.t * 75.0));
    fx.pose(
        w.ball,
        Pose {
            off: (
                off_ * side + shake,
                -0.22 * hop - 0.5 * gasp * f64::from(u8::from(gone.is_none())),
            ),
            roll: 10.0 * side * hop,
            squash: 0.1 * gasp - gone.map_or(0.0, |g| 0.22 * fade(g, 0.25)),
            way: if gone.is_some() { 0.0 } else { PI / 2.0 },
            ..Pose::REST
        },
    );
    let me = (w.at.0 + off_ * side + shake, w.at.1 - 0.22 * hop);
    // the cactus: down it comes, pot and all
    let fall = seg(since(1.0), -0.22, 0.0);
    if fall > 0.0 {
        let land = fade(since(1.0), 0.25);
        let h = LOW + 0.4;
        let y = foot.1 - 9.0 * (1.0 - ei(fall));
        let hug = gone.map_or(0.0, |g| eo(seg(g, 0.0, 0.08)) * (1.0 - eio(seg(g, 0.35, 0.6))));
        let sway = 0.05 * sin(PI * w.age / w.beat) + 0.1 * ring(since(1.0), 5.0, 0.6) - 0.1 * hug;
        cactus(fx, up((foot.0, y), h), -side, sway * side, 0.86 * left, land, hug);
        if since(1.0) >= 0.0 {
            fx.dust((foot.0, foot.1), 1.7, seg(since(1.0), 0.0, 0.5), w.seed);
        }
    }
    // its eyes: two hearts
    let specs = pop(seg(since(0.45), 0.0, 0.2)) * gone.map_or(1.0, |g| 1.0 - seg(g, 0.3, 0.45));
    let big = 1.0 + 0.35 * gasp + 0.12 * badum((w.age / w.beat).fract() * w.beat);
    for x in [-0.4, 0.4] {
        heart(
            fx,
            up((me.0 + x + 0.1 * side, me.1 - 0.3 - 0.5 * gasp), MID + 0.8),
            0.4 * specs * big,
            0.0,
            PINK,
        );
    }
    // hearts rise from it on the beats
    if gone.is_none() {
        for i in 0..6u64 {
            let age = since(0.75 + 0.5 * i as f64);
            let u = seg(age, 0.0, 0.9);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let p = (
                me.0 + 0.5 * rnd2(w.seed, i) + 0.25 * sin(7.0 * age + i as f64),
                me.1 - 1.1 - 1.9 * u,
            );
            heart(
                fx,
                up(p, MID + 0.7),
                0.34 * pop(seg(u, 0.0, 0.2)) * (1.0 - ei(seg(u, 0.6, 1.0))),
                0.2 * sin(6.0 * age),
                PINK,
            );
        }
    }
    if let Some(g) = gone {
        // ouch: its needles are all over it
        let out = eo(seg(g, 0.3, 0.42));
        if out > 0.0 && left > 0.0 {
            for i in 0..11u64 {
                let a = TAU * i as f64 / 11.0 + 0.3 * rnd2(w.seed, 90 + i);
                let long = (0.55 + 0.35 * rnd(w.seed, 70 + i)) * left;
                let from = polar(me, a, 0.86);
                let line = vec![(from, 0.05), (polar(from, a, long), 0.02)];
                fx.band(MID + 0.9, line, hex(0xfdf6c4), 0.0, true, 1.0);
            }
        }
        // a broken heart
        let u = seg(g, 0.3, 1.1);
        if u > 0.0 && u < 1.0 {
            for d in [-1.0, 1.0] {
                let p = (me.0 + d * (0.12 + 0.8 * u), me.1 - 2.2 + 3.0 * u * u - 1.0 * bump(u));
                let mut t = Tool::new(Place::facing(up(p, MID + 1.3), d * 0.7 * u));
                // half its outline, and the jagged line it broke along
                const R: f64 = 0.95;
                let whole = heart_line((0.0, 0.0), R, 0.0);
                let mut line: Vec<P> = if d > 0.0 {
                    whole[..=14].to_vec()
                } else {
                    whole[14..].to_vec()
                };
                let mut break_ = vec![(0.2, -0.5), (-0.2, -0.2), (0.2, 0.1)];
                if d < 0.0 {
                    break_.reverse();
                    line.push(whole[0]);
                }
                line.extend(break_);
                t.slab(&line, mix(PINK, ROSE, 0.5));
                t.shrink(1.0 - ei(seg(u, 0.6, 1.0)));
                fx.tool(t);
            }
        }
    }
}

// ---- TAKE A BOW

/// How far the great bow reaches past the ball it is meant for, balls.
const PAST: f64 = 1.5;
/// How far beside the way to a ball the great bow's stick runs as it strikes that ball's rim, balls.
const GRAZE: f64 = 1.5;
/// How high it goes over everybody.
const OVER: f64 = MID + 1.4;
/// How much of it sticks out behind: so short that the picture has all of it, from its tip to its frog, before it swings.
const BEHIND: f64 = 0.6;
/// When it starts to come round, in beats.
const SWINGS: f64 = -1.25;

/// The great bow on its back: it turns round `mid`, its pointed end at the angle `ang` and `long` balls away, the frog
/// [`BEHIND`] of that on the other side. The stick lies ahead as it swings to `lead` (1 clockwise, -1 against it).
fn great_bow(fx: &mut Fx, mid: P3, ang: f64, long: f64, lead: f64, k: f64) {
    // (as big at every height)
    let f = Place::page(mid.2).x.0 / Place::page(OVER).x.0;
    if k <= 0.02 {
        return;
    }
    // (its own page is laid by hand: no mirroring as it turns)
    let (c, s) = (cos(ang), sin(ang));
    let place = Place {
        at: mid,
        x: (c * f, s * f),
        y: (-s * lead * f, c * lead * f),
    };
    let mut t = Tool::new(place);
    let (hair, stick) = (-0.78, 0.42);
    let from = -BEHIND * long;
    // (a broad white ribbon of it, with a stretch of the page between it and the stick: that is what a bow looks like)
    t.bar(from + 1.9, hair - 0.32, long - 0.4, hair + 0.3, mix(HAIR, WHITE, 0.6))
        .flat();
    for y in [-0.14, 0.1] {
        t.bar(
            from + 1.9,
            hair + y - 0.03,
            long - 0.4,
            hair + y + 0.03,
            mix(HAIR, INK, 0.28),
        )
        .flat();
    }
    t.taper(
        &[(from, stick), (0.0, stick - 0.1), (long - 0.9, stick)],
        0.36 * f,
        0.3 * f,
        WOOD,
    );
    // the pointed end: the stick bends down to the hair, an ivory plate under its nose
    t.slab(
        &smooth(
            &[
                (long - 1.6, stick + 0.33),
                (long - 0.6, stick + 0.4),
                (long + 0.16, stick + 0.24),
                (long + 0.62, -0.1),
                (long + 0.6, -0.66),
                (long + 0.56, -1.12),
                (long - 0.4, -1.12),
                (long - 0.46, -0.5),
                (long - 0.9, stick - 0.28),
                (long - 1.6, stick - 0.3),
            ],
            2,
        ),
        WOOD,
    );
    t.bar(long - 0.52, -1.42, long + 0.66, -1.08, CREAM);
    // the frog: ebony, a pearl eye, silver at both ends
    t.slab(
        &[
            (from + 0.5, stick - 0.3),
            (from + 2.6, stick - 0.3),
            (from + 2.35, -1.42),
            (from + 0.75, -1.42),
        ],
        EBONY,
    );
    t.dot((from + 1.5, -0.62), 0.33 * f, WHITE).flat();
    t.dot((from + 1.44, -0.56), 0.2 * f, hex(0xffd3e4)).flat();
    t.bar(from + 2.35, -1.2, from + 2.85, stick - 0.25, STEEL).metal();
    t.bar(from - 0.45, stick - 0.45, from + 0.4, stick + 0.45, STEEL)
        .metal();
    // the silver winding of the stick
    for i in 0..5 {
        let x = from + 3.3 + 0.32 * f64::from(i);
        t.bar(x, stick - 0.4, x + 0.2, stick + 0.4, STEEL).metal();
    }
    t.shrink(k);
    fx.tool(t);
}

fn take_a_bow(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    // (what it strikes is what stands in the way of its shots)
    let target = s.blows.first().map(|b| b.at).or(s.aim).unwrap_or(s.to);
    let far = dist(s.me, target);
    let long = far + PAST;
    let to = angle(s.me, target);
    // it stands on end on its back, its tip where the page has more room: there one sees the whole of it. Angles are counted
    // from the way to the enemy, the way it swings first: `turns` is clockwise
    let graze = (GRAZE / far).min(0.3);
    let tip = if s.me.1 < 0.46 * s.page.1 { 1.0 } else { -1.0 };
    let turns = -tip * dir;
    let rest = ((tip * PI / 2.0 - to + PI).rem_euclid(TAU) - PI) * turns;
    let hit = -graze;
    let nod = |b: f64| bump(s.on(b, b + 0.75));
    let swing_at = |b: f64| {
        let nod = |from: f64| bump(seg(b, from, from + 0.75));
        if b < SWINGS {
            // upright on its back; it tips with every polite bow, and leans back for the great one
            rest + 0.2 * nod(-3.0) - 0.16 * nod(-2.0) - 0.3 * eio(seg(b, -1.75, SWINGS)) + 0.02 * sin(TAU * 0.5 * b)
        } else if b < 0.0 {
            // round it comes, over one after the other
            let u = seg(b, SWINGS, 0.0);
            lerp(rest - 0.3, hit, 0.35 * u + 0.65 * u * u * u)
        } else if b < 0.75 {
            hit + 0.62 * eo(seg(b, 0.0, 0.6))
        } else if b < 1.5 {
            // it does not come back over it, where the enemy waits for it: it gathers way below
            lerp(hit + 0.62, graze + 0.95, eio(seg(b, 0.75, 1.5)))
        } else if b < 2.0 {
            let u = seg(b, 1.55, 2.0);
            lerp(graze + 0.95, graze, u * u)
        } else {
            lerp(graze - 0.8 * eo(seg(b, 2.0, 2.6)), rest, eio(seg(b, 2.75, 3.6)))
        }
    };
    let swing = swing_at(s.b);
    let ang = to + turns * swing;
    // it is slid onto its back from below the page, and off again
    let on = eo(s.on(-4.0, -3.5));
    let gone = ei(s.on(3.6, 4.2));
    let slid = 30.0 * (1.0 - on) - 34.0 * gone;
    let bows = [nod(-3.0), nod(-2.0), bump(s.on(-0.7, 0.6)), bump(s.on(1.6, 2.6))];
    let deep = bows.into_iter().fold(0.0, f64::max);
    let mid = polar(s.me, ang, -slid);
    fx.pose(
        s.who,
        Pose {
            off: (0.4 * deep * dir, 0.3 * deep),
            squash: -0.16 * deep,
            way: PI / 2.0,
            roll: 26.0 * deep * dir,
            ..Pose::REST
        },
    );
    if gone < 1.0 {
        // (what it has struck flies up, and it goes on under it)
        let under = (s.b > 0.0 && s.age > 0.0 && s.b < 0.75) || (s.b > 2.03 && s.b < 2.75);
        great_bow(fx, up(mid, if under { LOW } else { OVER }), ang, long, turns, 1.0);
    }
    // the hat comes off with every bow
    let k = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(3.8, 4.1)));
    let doffs = nod(-3.0).max(nod(-2.0));
    hat(
        fx,
        up(
            (
                s.me.0 + (0.4 * deep + 1.1 * doffs) * dir,
                s.me.1 - 0.72 + 0.3 * deep - 0.55 * doffs,
            ),
            MID + 2.0,
        ),
        dir,
        (0.35 * deep + 0.45 * doffs) * dir,
        k,
    );
    // the blade the swing leaves in the air
    let sweep = |b0: f64, b1: f64, from: f64, till: f64| {
        let u = s.on(b0, b1);
        (u > 0.0 && u < 1.0).then_some((from, till, 1.0 - u))
    };
    for (from, till, a) in [
        sweep(-0.7, 0.45, rest - 0.3, hit),
        sweep(1.62, 2.45, graze + 0.9, graze),
    ]
    .into_iter()
    .flatten()
    {
        let now = if from < till {
            swing.min(till + 0.6)
        } else {
            swing.max(till - 0.6)
        };
        let (a0, a1) = (to + turns * lerp(from, now, 0.45), to + turns * now);
        for (r, w) in [(long - 0.4, 0.5), (long - 2.6, 0.34), (long - 5.0, 0.22)] {
            fx.blade(up(s.me, MID + 1.0), r, a0, a1, w, WHITE, 0.75 * a);
        }
    }
    // everybody else sees it coming, and bows in time, one after the other; it goes over them; and up again: phew
    for b in s
        .foes
        .iter()
        .chain(&s.mates)
        .filter(|b| b.ball != s.who && dist(b.at, target) > 0.3 && dist(s.me, b.at) < long + 1.0)
    {
        // (the frog goes round behind it, over its own ones)
        let past = |t: f64| {
            let d = angle(s.me, b.at) - (to + turns * swing_at(t));
            // (the frog's end is shorter)
            let half = if dist(s.me, b.at) < BEHIND * long + 1.0 {
                PI
            } else {
                TAU
            };
            (d + 0.5 * half).rem_euclid(half) - 0.5 * half
        };
        let (mut low, mut glad, mut breath) = (0.0_f64, 0.0_f64, -1.0_f64);
        let mut was = past(SWINGS);
        for i in 1..=100 {
            let t = SWINGS + 0.05 * f64::from(i);
            let now = past(t);
            if was * now <= 0.0 && (was - now).abs() < 1.0 {
                low = low.max(eo(s.on(t - 0.55, t - 0.3)) * (1.0 - s.on(t + 0.16, t + 0.28)));
                glad = glad.max(bump(s.on(t + 0.26, t + 0.8)));
                breath = breath.max(s.since(t + 0.4));
            }
            was = now;
        }
        // (not while the next blow is on it, and not where a ball has gone)
        let hit_ = (s.blows.iter()).any(|o| o.ball == b.ball && o.now > -0.05 && (o.popped || o.now < 0.7));
        if hit_ {
            continue;
        }
        fx.pose(
            b.ball,
            Pose {
                off: (0.0, 0.5 * low - 0.55 * glad),
                lift: 0.9 * glad,
                squash: -0.52 * low + 0.14 * glad,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        if (0.0..0.5).contains(&breath) {
            let at = (b.at.0 - dir * (1.0 + 1.6 * breath), b.at.1 - 0.7 - 0.8 * breath);
            fx.puff(
                up(at, MID + 0.6),
                0.5,
                WHITE,
                0.1 + 1.7 * breath,
                s.seed + b.ball as u64,
            );
        }
    }
    for b in s.blows.iter().filter(|b| b.landed() && b.kind == HitKind::Own) {
        struck(fx, s, b, turns, to);
    }
    // between the blows: it has learned, and ducks; then it comes up again, relieved
    let Some(b) = s.blows.first().filter(|b| b.landed() && !b.popped) else {
        return;
    };
    let duck = eo(s.on(0.72, 0.88)) * (1.0 - eo(s.on(1.35, 1.5)));
    let proud = pop(s.on(1.4, 1.62)) * (1.0 - s.on(1.98, 2.0));
    fx.pose(
        b.ball,
        Pose {
            off: (0.0, 0.42 * duck - 0.25 * proud),
            squash: -0.46 * duck + 0.16 * proud,
            way: PI / 2.0,
            roll: 14.0 * sin(TAU * 2.0 * s.on(1.5, 1.95)) * proud,
            ..Pose::REST
        },
    );
}

/// A ball the great bow strikes: flat under it first, then flung on the way the bow swings, and it rolls home.
fn struck(fx: &mut Fx, s: &Strike, b: &Blow, dir: f64, to: f64) {
    // (the first with its wood, from above; the second with its hair, from below, and that is a sling)
    let second = b.i > 0;
    let down = to + if second { -dir } else { dir } * PI / 2.0;
    let rim = polar(b.at, down, -0.95);
    let col = colour(s, b, None);
    fx.star(up(rim, LOW), 2.4, col, b.now, s.seed + b.i as u64);
    if b.popped || b.shielded {
        return;
    }
    let free = (b.now - b.held).max(0.0);
    let u = seg(free, 0.0, 0.85 * s.beat);
    let out = if free > 0.0 {
        eo(seg(u, 0.0, 0.4)) * (1.0 - eio(seg(u, 0.45, 1.0)))
    } else {
        0.0
    };
    let (high, far) = if second { (3.4, 4.6) } else { (1.0, 1.5) };
    fx.pose(
        b.ball,
        Pose {
            off: polar((0.0, 0.0), down, 0.16 + far * out - 0.16 * u),
            lift: high * bump(u),
            squash: -0.36 * fade(free, 0.18),
            way: down,
            roll: dir * 360.0 * f64::from(b.i as u32 + 1) * eo(u),
            white: 0.9 * (1.0 - seg(b.now, 0.0, 0.1)),
            ..Pose::REST
        },
    );
    fx.dust(b.at, 1.8, seg(free, 0.36, 0.9), s.seed + 3 + b.i as u64);
}

// ---- LAST TRY, HONEST

/// How big the apple is that it hits at last: its half width, balls.
const HOUSE: f64 = 3.7;
const FLESH: Col = hex(0xf6e6b4);

/// One half of the great apple, its middle at `at`, lying on the side `d` (-1 left, 1 right), its cut face turned to the eye
/// by `open` (0 edge-on, 1 wide open), its back turned from the light by `dusk`; `hole` where the worm lives.
fn half(fx: &mut Fx, at: P3, d: f64, hole: bool, open: f64, dusk: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.3 * d * open).scaled(d * k, k));
    let line = apple_line(1.0);
    let face = 0.004 + 0.82 * open;
    // the skin's round back outside, the cut turned to the eye
    let skin: Vec<P> = line
        .iter()
        .map(|p| (if p.0 > 0.0 { p.0 } else { p.0 * face }, p.1))
        .collect();
    if d > 0.0 {
        t.taper(&[(0.0, 0.7), (0.02, 1.2)], 0.06 * k, 0.09 * k, BARK);
        let leaf = [
            (0.04, 0.94),
            (0.24, 1.26),
            (0.56, 1.34),
            (0.86, 1.22),
            (0.6, 1.0),
            (0.3, 0.88),
            (0.04, 0.94),
        ];
        t.slab(&smooth(&leaf, 3), LEAF);
    }
    let back = mix(APPLE, INK, 0.16 * dusk);
    t.slab(&skin, back);
    if d < 0.0 {
        let shine = mix(APPLE, WHITE, 0.8 - 0.5 * dusk);
        t.oval((0.42 + 0.3 * open, 0.4), 0.19 * (1.0 - 0.6 * open), 0.27, shine)
            .flat();
    } else {
        t.slab(&apple_shade(-9), mix(back, INK, 0.22)).flat();
    }
    if hole {
        t.oval((0.5 + 0.35 * open, -0.2), 0.2 * (1.0 - 0.6 * open), 0.2, hex(0x3c0d14))
            .flat();
    }
    if open > 0.012 {
        let cut: Vec<P> = line.iter().map(|p| (p.0 * face * 0.93, p.1 * 0.94)).collect();
        t.slab(&cut, FLESH).flat();
        // its core, drawn as thin as a pencil's line, and two pips in it
        let core = |r: f64| -> Vec<P> {
            let half = [
                (0.0, 0.42),
                (0.2, 0.2),
                (0.24, -0.08),
                (0.0, -0.42),
                (-0.24, -0.08),
                (-0.2, 0.2),
                (0.0, 0.42),
            ];
            smooth(&half, 3)
                .iter()
                .map(|p| (p.0 * face * r, p.1 * r + 0.02))
                .collect()
        };
        t.slab(&core(1.0), mix(FLESH, hex(0xb98a3a), 0.6)).flat();
        t.slab(&core(0.84), mix(FLESH, WHITE, 0.3)).flat();
        for x in [-0.1, 0.1] {
            let pip = [(x, 0.17), (x + 0.07, 0.0), (x, -0.12), (x - 0.07, 0.0), (x, 0.17)];
            let pip: Vec<P> = smooth(&pip, 3).iter().map(|p| (p.0 * face, p.1)).collect();
            t.slab(&pip, hex(0x54240f)).flat();
        }
    }
    fx.tool(t);
}

fn last_try(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    let target = s.aim.unwrap_or(s.to);
    fx.no_ring();
    let small = 0.4;
    let head = (target.0, target.1 - 0.95 - 0.88 * small);
    // its aim: at the apple first, and then up, and up
    let first = angle(s.me, head);
    let up_ = -PI / 2.0;
    let way = turn(first, up_, eio(s.on(-3.3, -2.35)));
    let gone = s.since(LOOSE[2]);
    let great = Archer {
        k: 1.55,
        way,
        head: Head::Steel,
    };
    archer(fx, s, gone, &great);
    // the small apple: plip; and off it jumps before the great one comes
    let fall = seg(s.b, -3.8, -3.5);
    let leaps = seg(s.b, -0.45, 0.0);
    let back = seg(s.b, 1.75, 2.25);
    if s.b < 0.0 {
        let tremble = 0.05 * sin(s.t * 60.0) * s.on(-1.2, -0.6);
        let y = head.1 - 6.0 * (1.0 - ei(fall)) - 9.0 * leaps * leaps;
        if fall > 0.0 {
            // (behind the great one, not before it)
            let h = if leaps > 0.2 { LOW - 0.2 } else { MID + 0.4 };
            fruit(
                fx,
                Fruit::Apple,
                up((head.0 + tremble, y), h),
                -dir,
                0.3 * dir * leaps,
                small,
                fade(s.since(-3.5), 0.18),
            );
        }
        // the sight finds it, holds it, and is taken away from it upward
        let away = ei(s.on(-3.0, -2.3));
        let c = (
            head.0 + 0.4 * sin(s.t * 8.0) * (1.0 - s.on(-3.4, -3.1)),
            head.1 - 16.0 * away,
        );
        let r = lerp(3.4, 0.95, eo(s.on(-3.7, -3.2)));
        if away < 1.0 {
            sight(fx, c, r, mix(s.col, WHITE, 0.4), s.on(-3.7, -3.5));
        }
        // straight up out of the picture
        if gone >= 0.0 {
            let y = s.me.1 - GRIP * 1.55 - 3.0 - 34.0 * seg(s.b, -2.0, -1.45);
            if y > s.me.1 - 30.0 {
                fx.streaks(up((s.me.0, y + 5.5), MID), up_, 6.0, 1.0, WHITE, 0.9);
                arrow(fx, up((s.me.0, y), MID + 1.2), up_, LONG, 1.55, Head::Steel);
            }
        }
        // everybody looks up; a single leaf comes down first
        let look = eio(s.on(-1.9, -1.6)) * (1.0 - s.on(-0.3, 0.0));
        if let Some(i) = ball_at(s, target) {
            fx.pose(
                i,
                Pose {
                    off: (tremble, -0.1 * look),
                    roll: -28.0 * dir * look,
                    ..Pose::REST
                },
            );
        }
        let l = s.on(-1.75, -0.5);
        if l > 0.0 && l < 1.0 {
            let p = (
                target.0 + 1.6 * dir + 1.1 * sin(2.6 * TAU * l),
                lerp(target.1 - 9.0, target.1 - 1.2, l),
            );
            let mut t = Tool::new(Place::facing(up(p, MID + 1.0), 0.9 * cos(2.6 * TAU * l)));
            t.slab(
                &smooth(
                    &[
                        (-0.6, 0.0),
                        (-0.2, 0.32),
                        (0.35, 0.28),
                        (0.75, 0.05),
                        (0.3, -0.2),
                        (-0.2, -0.22),
                        (-0.6, 0.0),
                    ],
                    3,
                ),
                LEAF,
            );
            t.taper(&[(-0.55, 0.0), (0.4, 0.05)], 0.035, 0.02, mix(LEAF, INK, 0.4))
                .flat();
            fx.tool(t);
        }
        // its shadow grows
        let dark = ei(s.on(-1.5, 0.0));
        if dark > 0.0 {
            fx.paper().oval(
                (target.0, target.1 + 0.3),
                3.4 * (0.25 + 0.75 * dark),
                2.6 * (0.25 + 0.75 * dark),
                0.0,
                INK,
                0.55 * dark.sqrt(),
            );
        }
    }
    let base = (target.0, target.1 + 0.05);
    let spot = |y: f64| (base.0, base.1 - 0.86 * HOUSE + y);
    let falls = s.on(-0.42, 0.0);
    let skewer = |fx: &mut Fx, at: P, a: f64| {
        // the arrow through it: its feathers on one side, its point on the other
        let tip = polar(at, a, 1.36 * HOUSE);
        arrow_big(fx, up(tip, LOW - 0.1), a, 2.75 * HOUSE);
    };
    if s.b < 0.0 {
        if falls > 0.0 {
            let y = -19.0 * (1.0 - falls * falls);
            let at = spot(y);
            skewer(fx, at, 0.22 * dir + if dir > 0.0 { PI } else { 0.0 });
            fruit(fx, Fruit::Apple, up(at, LOW), -dir, 0.0, HOUSE, -0.12 * falls);
            fx.streaks(up((at.0, at.1 - HOUSE), LOW), PI / 2.0, 7.0, 2.4 * HOUSE, WHITE, 0.8);
        }
        return;
    }
    // down
    fx.cracks(base, 5.5, 9, eo(seg(s.now, 0.0, 0.2)), 1.0 - s.on(3.4, 4.2), s.seed);
    let hit = s.blows.first().filter(|b| b.landed());
    let split = s.since(0.95);
    let quake = 0.1 * ring(s.age, 7.0, 0.5);
    let shut = 1.0 - ei(s.on(3.9, 4.4));
    if split < 0.0 {
        let flat = 0.2 * fade(s.age, 0.22);
        let at = spot(0.3 * flat * HOUSE);
        skewer(fx, at, 0.22 * dir + if dir > 0.0 { PI } else { 0.0 });
        fruit(fx, Fruit::Apple, up(at, LOW), -dir, quake * 0.3, HOUSE, flat);
        // a crack runs down it
        let run = s.on(0.45, 0.85);
        if run > 0.0 {
            let mut line = Vec::new();
            for i in 0..=9 {
                let v = f64::from(i) / 9.0;
                if v > run {
                    break;
                }
                let x = if i % 2 == 0 { 0.14 } else { -0.14 } * HOUSE * if i == 0 { 0.0 } else { 1.0 };
                line.push(((at.0 + x, at.1 - 0.72 * HOUSE + 1.6 * HOUSE * v), 0.1));
            }
            if line.len() > 1 {
                fx.band(MID - 0.2, line, INK, 0.0, false, 1.0);
            }
        }
    } else if shut > 0.0 {
        let u = seg(split, 0.0, 0.42);
        let open = ei(u) + 0.06 * bump(seg(split, 0.42, 0.62));
        // the arrow is left lying across the mat, under them
        let a = 0.22 * dir * (1.0 - open) + if dir > 0.0 { PI } else { 0.0 };
        let lies = (base.0, lerp(base.1 - 0.86 * HOUSE, base.1 + 0.2, open));
        let tip = polar(lies, a, 1.36 * HOUSE);
        if shut > 0.9 {
            arrow_big(fx, up(tip, LOW - 0.1), a, 2.75 * HOUSE);
        }
        for d in [-1.0, 1.0] {
            let at = (base.0 + d * lerp(0.05, 2.75, open), base.1 - 0.86 * HOUSE + 2.6 * open);
            half(
                fx,
                up(at, LOW),
                d,
                d == -dir,
                open,
                s.on(1.0, 1.14),
                HOUSE * lerp(1.0, 0.74, open) * shut,
            );
        }
        if split > 0.42 {
            for d in [-1.0, 1.0] {
                fx.dust(
                    (base.0 + 3.6 * d, base.1 + 1.6),
                    2.4,
                    seg(split, 0.42, 1.1),
                    s.seed + 11,
                );
            }
        }
    }
    if let Some(b) = hit.filter(|b| !b.popped && !b.shielded) {
        // flat as a pancake under it, till it falls apart
        let flat = if split < 0.0 {
            1.0
        } else {
            1.0 - eo(seg(split, 0.1, 0.3))
        };
        let spring = ring(split - 0.12, 4.5, 0.7);
        fx.pose(
            b.ball,
            Pose {
                off: (0.0, 0.52 * flat - 0.3 * spring.max(0.0)),
                squash: -0.5 * flat + 0.22 * spring,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    // and here is the small one again: plip, on its head, and nothing has happened to it
    if back > 0.0 && shut > 0.0 {
        let popped = hit.is_some_and(|b| b.popped);
        let seat = if popped {
            (target.0, target.1 - 0.88 * small + 0.5)
        } else {
            head
        };
        let land = fade(s.since(2.25), 0.2);
        let hop = 0.5 * bump(s.on(2.25, 2.6));
        fruit(
            fx,
            Fruit::Apple,
            up((seat.0, seat.1 - 11.0 * (1.0 - ei(back)) - hop), MID + 0.5),
            -dir,
            dir * TAU * (1.0 - back),
            small * shut,
            land,
        );
    }
}

/// The great arrow, through the great apple: its point at `tip`, `long` balls long.
fn arrow_big(fx: &mut Fx, tip: P3, way: f64, long: f64) {
    const K: f64 = 2.1;
    let mut t = Tool::new(Place::along(tip, way));
    t.rod((-long, 0.0), (-1.0, 0.0), 0.26, SHAFT);
    vanes(&mut t, (-long + 0.8, 0.0), 0.0, K);
    t.rod((-long - 0.1, 0.0), (-long + 0.2, 0.0), 0.34, EBONY);
    t.slab(&[(0.0, 0.0), (-1.6, 0.82), (-1.15, 0.0), (-1.6, -0.82)], STEEL)
        .metal();
    fx.tool(t);
}

/// What LAST TRY, HONEST leaves: an apple's print in the paper, wet with its juice, and its two pips.
fn cider(fx: &mut Fx, s: &Strike) {
    let c = s.spot();
    let a = seg(s.age, 0.0, 0.3);
    if a <= 0.0 || !fx.seen(c, 6.0) {
        return;
    }
    let at = |p: &P| (c.0 + p.0 * 3.0, c.1 - 0.4 - p.1 * 3.0);
    let line: Vec<P> = apple_line(1.0).iter().map(at).collect();
    fx.stain().poly(&line, hex(0xe8b04a), 0.4 * a);
    fx.press(&line, 0.5 * a);
    for d in [-1.0, 1.0] {
        fx.paper()
            .oval((c.0 + 3.6 * d, c.1 + 1.1), 0.2, 0.32, 0.4 * d, hex(0x4a2410), 0.9 * a);
    }
}
