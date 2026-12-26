//! CIMBASSO's show ([`Show`]): its four attacks as Bar Fight's page draws them. It was made for the opera's pit, so all it
//! throws is scenery: painted boards, a pane, a door, a stage; and none of it holds what it promises.
//!
//! - Ordinary, Face in the hole (homing, makes cover): a painted seaside board rolls up edge-on, loses its prop and falls
//!   flat over the enemy, whose ball is the face in its hole. Three endings: a diva who bows for roses, till one comes in
//!   its pot; a peacock the enemy hops after to be it, whose fans drop off one by one, and it was a chicken; a fine white
//!   horse, and the enemy looks out at the wrong end of it.
//! - LV2, MIND THE GLASS (giant): two notes in flat caps carry a pane past on tiptoe, a peanut stops a hair before it, they
//!   sigh with relief, and that breaks it. They pick up the nothing that is left and carry it off, very carefully.
//! - LV3, WRONG DOOR (2 shots): the enemy runs for a green door, and behind it is a wall; behind the red one is a bear in a
//!   shower cap, with a brush. Then the door falls over, and there is nothing behind it at all.
//! - LOW, FULL HOUSE (wave): the enemies' half is a pop-up theatre; they bow in the light, and somebody turns the page. When
//!   it is opened again they are paper figures on springs.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, SMOKE, Show, Strike, Tool, WHITE, hex, mix,
    up,
};

use super::parts::{CREAM, CREAM_LO, Eyes};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(face_in_the_hole).hit(FLAT).keeps(souvenirs),
    lv2: Act::new(mind_the_glass)
        .marks(swept_up)
        .hit(PANE)
        .cold()
        .keeps(souvenirs),
    lv3: Act::new(wrong_door).marks(wet_paws).cold().keeps(souvenirs),
    low: Act::new(full_house).marks(creased).hit(CLAP).keeps(souvenirs),
    wears: None,
};

/// How a window does, in its own cold light.
const PANE: Hit = Hit { dust: 0.5, ..Hit::FULL }.in_col(ICE);
/// How a page does that is clapped shut: paper on paper, no star.
const CLAP: Hit = Hit {
    star: 0.45,
    ..Hit::FULL
};
/// How a board hits: all of it at once, so no star at one side.
const FLAT: Hit = Hit { star: 0.0, ..Hit::FULL };

// ---- boards: painted wood, sawn out along its picture, with a hole for a face

/// Sawn wood and its shaded side; the wheels' rubber.
const WOOD: Col = hex(0xc98a4a);
const WOOD_LO: Col = hex(0x7a4426);
const RUBBER: Col = hex(0x2a2236);

/// How wide the hole in a board is: a ball looks through it.
const HOLE: f64 = 1.05;

/// The closed outline `pts` moved out by `d` to all sides.
fn grown(pts: &[P], d: f64) -> Vec<P> {
    let n = pts.len();
    let area: f64 = (0..n)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    let out = if area > 0.0 { 1.0 } else { -1.0 };
    let side = |p: P, q: P| {
        let l = dist(p, q).max(1e-6);
        (out * (q.1 - p.1) / l, -out * (q.0 - p.0) / l)
    };
    (0..n)
        .map(|i| {
            let (a, p, b) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (m, q) = (side(a, p), side(p, b));
            let k = d / (1.0 + m.0 * q.0 + m.1 * q.1).max(0.62);
            (p.0 + k * (m.0 + q.0), p.1 + k * (m.1 + q.1))
        })
        .collect()
}

/// The outline `pts` with a round hole in it, `r` wide round `c`: one line that runs in to the hole, round it and back.
fn holed(pts: &[P], c: P, r: f64) -> Vec<P> {
    const N: u32 = 24;
    let from = angle(c, pts[0]);
    let mut all = pts.to_vec();
    all.push(pts[0]);
    all.extend((0..=N).map(|i| polar(c, from - f64::from(i) * TAU / f64::from(N), r)));
    all
}

/// A closed outline whose right half is `half`, from its top to its foot: the left one is its mirror image.
fn both(half: &[P]) -> Vec<P> {
    let mut all = half.to_vec();
    all.extend(half.iter().rev().map(|&(x, y)| (-x, y)));
    all
}

/// The wood of a board along the outline `pts`: a line of ink, the ply's edge under it, and all round the picture a pale
/// edge where it was sawn. With `hole` it has a hole for a face round its page's middle.
fn sawn(t: &mut Tool, pts: &[P], hole: bool) {
    let cut = |pts: Vec<P>, r: f64| if hole { holed(&pts, (0.0, 0.0), r) } else { pts };
    let low: Vec<P> = grown(pts, 0.16).iter().map(|&(x, y)| (x, y - 0.17)).collect();
    t.slab(&cut(grown(pts, 0.24), HOLE), INK).flat();
    t.slab(&cut(low, HOLE + 0.05), WOOD_LO).flat();
    t.slab(&cut(grown(pts, 0.15), HOLE + 0.05), CREAM).flat();
}

/// The trolley a board stands on: a plank from `x0` to `x1` at the height `y`, two wheels under it, turned by `turn`.
fn trolley(t: &mut Tool, x0: f64, x1: f64, y: f64, turn: f64) {
    for x in [x0 + 0.5, x1 - 0.5] {
        let c = (x, y - 0.42);
        t.dot(c, 0.46, INK)
            .flat()
            .dot(c, 0.38, RUBBER)
            .dot(c, 0.17, CREAM)
            .flat();
        let spoke = polar(c, turn, 0.27);
        t.dot(spoke, 0.07, CREAM).flat();
    }
    t.bar(x0 - 0.08, y - 0.3, x1 + 0.08, y + 0.2, INK)
        .flat()
        .bar(x0, y - 0.22, x1, y + 0.12, WOOD);
}

/// The diva's hair, its light, her gown with its folds, her skin and her jewels.
const HAIR: Col = hex(0x4a1f6e);
const HAIR_HI: Col = hex(0x9a5ccc);
const GOWN: Col = hex(0xff5c9a);
const GOWN_LO: Col = hex(0xc22a6a);
const SKIN: Col = hex(0xffd3b0);
const GOLD: Col = hex(0xf2c14e);

/// The curls of the diva's hair round the hole, each with its size: those of her right side, the other half is its mirror
/// image.
const CURLS: [(P, f64); 5] = [
    ((0.62, 1.62), 0.5),
    ((1.36, 1.06), 0.52),
    ((1.66, 0.22), 0.5),
    ((1.62, -0.56), 0.44),
    ((1.34, -1.1), 0.36),
];

/// The diva: a pink gown as wide as she is tall, pearls, and a tower of curls with a small crown in it. Her face is the
/// hole. `flat` (0 to 1): a flowerpot has flattened the tower.
fn diva(t: &mut Tool, flat: f64) {
    let top = 1.0 - 0.75 * flat;
    trolley(t, -2.1, 2.1, -5.15, 0.0);
    let tower = [
        ((0.0, 1.9 + 0.95 * top), 0.62),
        ((0.42, 1.85 + 0.4 * top), 0.56),
        ((-0.42, 1.85 + 0.4 * top), 0.56),
    ];
    let curls = || {
        let sides = CURLS.into_iter().flat_map(|((x, y), r)| [((x, y), r), ((-x, y), r)]);
        sides.chain(tower)
    };
    // all of her in one outline
    let mut half = smooth(
        &[(1.3, -1.0), (1.85, -1.12), (2.22, -1.62), (1.9, -2.15), (1.16, -2.1)],
        5,
    );
    half.extend(smooth(
        &[(0.66, -2.62), (1.2, -3.1), (2.35, -3.7), (3.0, -4.35), (3.25, -5.0)],
        6,
    ));
    let pts = both(&half);
    let ring = both(&smooth(&[(0.0, 1.5), (1.05, 1.05), (1.5, 0.0), (1.3, -1.2)], 6));
    t.slab(&grown(&pts, 0.24), INK).flat();
    for (c, r) in curls() {
        t.dot(c, r + 0.24, INK).flat();
    }
    let low: Vec<P> = grown(&pts, 0.16).iter().map(|&(x, y)| (x, y - 0.17)).collect();
    t.slab(&low, WOOD_LO).flat();
    t.slab(&grown(&pts, 0.15), CREAM).flat();
    for (c, r) in curls() {
        t.dot(c, r + 0.15, CREAM).flat();
    }
    // her skirt, a bell with three dark folds and a frill at its hem
    let skirt = both(&smooth(
        &[(0.62, -2.5), (1.2, -3.1), (2.35, -3.7), (3.0, -4.35), (3.2, -4.86)],
        6,
    ));
    t.slab(&skirt, GOWN);
    for (x0, x1, w) in [(-0.38, -2.15, 0.34), (0.0, 0.0, 0.34), (0.38, 2.15, 0.34)] {
        t.slab(&[(x0, -2.7), (x1 - w, -4.8), (x1 + w, -4.8)], GOWN_LO).flat();
    }
    for i in 0..8 {
        t.oval((-2.76 + 0.79 * f64::from(i), -4.84), 0.44, 0.3, CREAM);
    }
    // her bodice, its puffed sleeves and its sash, her shoulders
    t.slab(&both(&[(1.1, -1.35), (1.05, -1.9), (0.62, -2.62)]), GOWN);
    for x in [-1.0, 1.0] {
        t.oval((1.55 * x, -1.62), 0.56, 0.5, GOWN);
        t.taper(&[(1.3 * x, -1.98), (1.78 * x, -1.98)], 0.09, 0.09, GOWN_LO)
            .flat();
    }
    t.taper(&[(-0.62, -2.56), (0.62, -2.56)], 0.15, 0.15, GOLD);
    t.slab(&both(&smooth(&[(1.35, -1.0), (0.95, -1.62), (0.0, -2.0)], 5)), SKIN);
    // her hair
    for (c, r) in curls() {
        t.dot(c, r, HAIR);
    }
    t.slab(&holed(&ring, (0.0, 0.0), HOLE + 0.04), HAIR).flat();
    for (c, r) in curls() {
        let curl = curve(
            (c.0 - 0.5 * r, c.1),
            (c.0 - 0.3 * r, c.1 + 0.8 * r),
            (c.0 + 0.4 * r, c.1 + 0.4 * r),
            5,
        );
        t.taper(&curl, 0.07, 0.05, HAIR_HI).flat();
    }
    // a small crown, and pearls
    let y = 1.36 + 0.2 * flat;
    t.slab(
        &[
            (-0.74, y),
            (-0.9, y + 0.72),
            (-0.42, y + 0.44),
            (0.0, y + 1.0),
            (0.42, y + 0.44),
            (0.9, y + 0.72),
            (0.74, y),
            (0.0, y + 0.12),
        ],
        GOLD,
    );
    t.dot((0.0, y + 0.42), 0.14, GOWN_LO).flat();
    for i in 0..7 {
        let a = PI * (1.17 + 0.66 * f64::from(i) / 6.0);
        t.dot(polar((0.0, 0.0), a, 1.42), 0.21, WHITE);
    }
}

/// The peacock's blue, its breast, the green of its fans and their eyes; the plucked bird under it.
const BLUE: Col = hex(0x1f4fd8);
const BLUE_HI: Col = hex(0x4fa4ff);
const FAN: Col = hex(0x12936a);
const FAN_HI: Col = hex(0x52d49a);
const NIGHT: Col = hex(0x141a44);
const BARE: Col = hex(0xffb49c);
const BARE_LO: Col = hex(0xe07a6a);
const CLAW: Col = hex(0xff9a2a);
const YOLK: Col = hex(0xffc62e);
const COMB: Col = hex(0xe8283c);

/// One fan of its tail, hinged at `at` of the board, pointing at `way` (0 straight up, to the right from there).
fn fan(t: &mut Tool, at: P, way: f64, k: f64) {
    let to = |x: f64, y: f64| {
        let (c, s) = (cos(way), sin(way));
        (at.0 + k * (x * c + y * s), at.1 + k * (y * c - x * s))
    };
    let half = smooth(
        &[
            (0.12, 0.0),
            (0.3, 1.2),
            (0.72, 2.6),
            (1.02, 3.5),
            (0.72, 4.2),
            (0.0, 4.45),
        ],
        5,
    );
    let pts: Vec<P> = both(&half).into_iter().map(|(x, y)| to(x, y)).collect();
    t.slab(&grown(&pts, 0.22), INK).flat();
    t.slab(&grown(&pts, 0.13), CREAM).flat();
    t.slab(&pts, FAN);
    t.taper(&[to(0.0, 0.8), to(0.0, 2.5)], 0.05, 0.08, FAN_HI).flat();
    let eye = to(0.0, 3.4);
    t.dot(eye, 0.7 * k, GOLD)
        .dot(to(0.0, 3.34), 0.46 * k, BLUE_HI)
        .flat()
        .dot(to(0.0, 3.28), 0.26 * k, NIGHT)
        .flat();
}

/// The outline of the bird's coat of feathers, with the ring its face looks out of.
fn coat_outline() -> Vec<P> {
    let mut half = smooth(&[(0.0, 1.42), (0.95, 1.05), (1.4, 0.1), (1.12, -0.85)], 6);
    half.extend(smooth(
        &[(1.0, -1.25), (1.45, -2.1), (1.62, -3.0), (1.2, -3.95), (0.0, -4.35)],
        6,
    ));
    both(&half)
}

/// Its coat: blue, with a breast of scales and three feathers on the head.
fn coat(t: &mut Tool, hole: bool) {
    let pts = coat_outline();
    sawn(t, &pts, hole);
    let blue = if hole {
        holed(&pts, (0.0, 0.0), HOLE + 0.05)
    } else {
        pts
    };
    t.slab(&blue, BLUE);
    t.oval((0.0, -2.7), 0.95, 1.2, BLUE_HI);
    for (x, y) in [
        (-0.4, -2.1),
        (0.4, -2.1),
        (0.0, -2.6),
        (-0.45, -3.05),
        (0.45, -3.05),
        (0.0, -3.45),
    ] {
        t.taper(
            &curve((x - 0.24, y + 0.1), (x, y - 0.22), (x + 0.24, y + 0.1), 6),
            0.05,
            0.05,
            BLUE,
        )
        .flat();
    }
    for x in [-0.55f64, 0.0, 0.55] {
        let tip = (1.2 * x, 2.3 - 0.35 * x.abs());
        t.taper(&[(0.6 * x, 1.2), tip], 0.07, 0.07, BLUE)
            .dot(tip, 0.24, BLUE_HI);
    }
}

/// The bird as it is under its coat: a comb, a thin neck, a fat bare belly, two stubs for wings and legs like sticks. It
/// was a chicken all the time.
fn plucked(t: &mut Tool) {
    let mut half = smooth(&[(0.0, 1.4), (0.95, 1.02), (1.36, 0.1), (1.0, -0.9)], 6);
    half.extend(smooth(&[(0.5, -1.25), (0.42, -1.6), (0.75, -1.9)], 4));
    half.extend(smooth(&[(1.35, -2.25), (1.62, -2.85), (1.3, -3.5), (0.0, -3.85)], 6));
    let pts = both(&half);
    let wings = [-1.0, 1.0].map(|x| [(1.0 * x, -2.35), (1.75 * x, -2.05), (2.15 * x, -1.5)]);
    let comb = [((-0.5, 1.5), 0.36), ((0.0, 1.72), 0.42), ((0.5, 1.5), 0.36)];
    for (more, col) in [(0.24, INK), (0.15, CREAM)] {
        for w in &wings {
            t.taper(w, 0.34 + more, 0.16 + more, col).flat();
        }
        for (c, r) in comb {
            t.dot(c, r + more, col).flat();
        }
    }
    for x in [-1.0, 1.0] {
        let leg = [(0.62 * x, -3.5), (0.42 * x, -4.1), (0.62 * x, -4.55)];
        t.taper(&leg, 0.21, 0.21, INK).flat();
        t.taper(&leg, 0.13, 0.13, YOLK).flat();
        t.taper(&[(0.3 * x, -4.55), (1.0 * x, -4.55)], 0.12, 0.12, YOLK).flat();
    }
    sawn(t, &pts, true);
    for (c, r) in comb {
        t.dot(c, r, COMB);
    }
    for w in &wings {
        t.taper(w, 0.34, 0.16, BARE);
    }
    t.slab(&holed(&pts, (0.0, 0.0), HOLE + 0.05), BARE).flat();
    // the shade under its belly, its thighs, its goose flesh, and what hangs from its throat
    let belly = smooth(
        &[
            (-1.55, -2.75),
            (0.0, -3.35),
            (1.55, -2.75),
            (1.28, -3.48),
            (0.0, -3.82),
            (-1.28, -3.48),
        ],
        5,
    );
    t.slab(&belly, BARE_LO).flat();
    for (x, y) in [
        (-0.75, -2.3),
        (0.05, -2.15),
        (0.8, -2.4),
        (-0.3, -2.75),
        (0.45, -2.9),
        (-0.95, -2.85),
    ] {
        t.taper(
            &curve((x - 0.13, y - 0.06), (x, y + 0.14), (x + 0.13, y - 0.06), 4),
            0.05,
            0.05,
            BARE_LO,
        )
        .flat();
    }
    for x in [-0.22, 0.22] {
        t.oval((x, -1.42), 0.24, 0.4, COMB);
    }
}

/// The horse's white, its shade, its mane and its bridle.
const HORSE: Col = hex(0xffffff);
const HORSE_LO: Col = hex(0xb8c4e0);
const MANE: Col = hex(0x8a4a2c);
const MANE_HI: Col = hex(0xc88050);
const BRIDLE: Col = hex(0xe0283c);

/// The horse, its head to the left, high and far away. The hole is at its other end.
fn horse(t: &mut Tool, turn: f64) {
    trolley(t, -4.3, 1.3, -4.45, turn);
    let mut pts = smooth(&[(1.15, 1.2), (0.3, 1.62), (-0.8, 1.42), (-1.9, 1.2), (-2.9, 1.5)], 5);
    pts.extend(smooth(&[(-3.25, 2.2), (-3.6, 3.1), (-4.0, 3.62)], 4));
    pts.extend([(-4.02, 4.2), (-4.4, 3.72)]);
    pts.extend(smooth(
        &[
            (-4.85, 3.4),
            (-5.4, 2.7),
            (-5.85, 2.1),
            (-5.8, 1.6),
            (-5.35, 1.5),
            (-4.75, 2.05),
        ],
        5,
    ));
    pts.extend(smooth(&[(-4.4, 1.7), (-4.4, 0.6), (-4.2, -0.4), (-3.85, -1.2)], 5));
    pts.extend([(-3.8, -2.6), (-3.95, -4.3), (-3.2, -4.3), (-3.15, -2.6), (-2.75, -1.3)]);
    pts.extend(smooth(&[(-2.0, -1.55), (-1.2, -1.45), (-0.5, -1.5)], 4));
    pts.extend([(-0.15, -2.5), (0.2, -3.0), (0.05, -4.3), (0.85, -4.3), (0.95, -2.9)]);
    pts.extend(smooth(&[(1.15, -2.0), (1.6, -1.1), (1.72, 0.0), (1.55, 0.85)], 5));
    // the two legs on its far side: one steps out, one follows
    for (hip, knee, foot) in [
        ((-3.3, -1.0), (-4.75, -2.0), (-4.75, -3.1)),
        ((-0.35, -1.2), (-0.95, -2.8), (-1.45, -4.05)),
    ] {
        t.taper(&[hip, knee, foot], 0.55, 0.42, INK).flat();
        t.taper(&[hip, knee, foot], 0.45, 0.3, HORSE_LO);
        t.dot(foot, 0.3, MANE);
    }
    sawn(t, &pts, true);
    t.slab(&holed(&pts, (0.0, 0.0), HOLE + 0.05), HORSE);
    for x in [-3.98, 0.03] {
        t.bar(x, -4.32, x + 0.82, -3.95, MANE);
    }
    // its mane, its bridle, its eye shut with pride
    t.taper(
        &smooth(&[(-4.0, 3.75), (-3.4, 3.1), (-3.1, 2.3), (-2.6, 1.5)], 5),
        0.3,
        0.42,
        MANE,
    );
    t.dot((-4.25, 3.75), 0.3, MANE);
    t.taper(&[(-5.42, 2.72), (-5.0, 1.72)], 0.12, 0.12, BRIDLE).flat();
    t.taper(&[(-5.2, 2.22), (-4.1, 3.3)], 0.1, 0.1, BRIDLE).flat();
    t.taper(&curve((-5.05, 3.1), (-4.85, 2.72), (-4.62, 3.05), 6), 0.07, 0.07, INK)
        .flat();
    t.dot((-5.6, 1.98), 0.08, INK).flat();
}

/// The horse's tail from its root over the hole, swung across it by `swing` (0 to 1), or lifted by `lift`.
fn tail(t: &mut Tool, swing: f64, lift: f64) {
    let hangs = [(0.75, 1.35), (1.5, 1.85), (2.05, 1.15), (2.2, 0.0), (2.15, -1.6)];
    let swung = [(0.75, 1.35), (1.3, 1.75), (1.1, 1.0), (0.3, 0.2), (-0.9, -0.5)];
    let lifted = [(0.75, 1.35), (1.3, 1.95), (1.9, 2.5), (2.6, 2.75), (3.6, 2.4)];
    let line: Vec<P> = (0..5)
        .map(|i| along(along(hangs[i], swung[i], swing), lifted[i], lift))
        .collect();
    let line = smooth(&line, 6);
    // (thin at its root, a brush of hair at its end)
    t.taper(&line, 0.3, 0.62, INK).flat();
    t.taper(&line, 0.2, 0.52, MANE);
    let n = line.len();
    t.taper(&line[n / 3..n - 3], 0.05, 0.1, MANE_HI).flat();
}

/// Where a board stands: the page point its hole lies at when it is flat, how far down its foot is, how far it leans over
/// that foot (`roll`) and bows over it (`bow`, 0 to 1), how far it is turned to us (`open`: 0 edge-on) round the upright
/// line `hinge` balls to the right of its hole, which way it looks and how high it is.
#[derive(Clone, Copy)]
struct Board {
    hole: P,
    foot: f64,
    roll: f64,
    bow: f64,
    open: f64,
    hinge: f64,
    way: f64,
    h: f64,
}

impl Board {
    /// Flat on the page, its hole at `hole`.
    fn flat(hole: P, foot: f64, way: f64) -> Board {
        Board {
            hole,
            foot,
            roll: 0.0,
            bow: 0.0,
            open: 1.0,
            hinge: 0.0,
            way,
            h: LOW,
        }
    }

    fn place(&self) -> Place {
        let sy = 1.0 - 0.2 * self.bow;
        let up_ = self.foot * sy;
        let at = (
            self.hole.0 + up_ * sin(self.roll) + self.hinge * (1.0 - self.open),
            self.hole.1 + self.foot - up_ * cos(self.roll),
        );
        Place::facing(up(at, self.h), self.roll).scaled(self.way * self.open * (1.0 + 0.08 * self.bow), sy)
    }

    /// Puts the ball `ball` into its hole wherever that is, and `more` on top.
    fn holds(&self, fx: &mut Fx, ball: usize, more: Pose) {
        let at = self.place().at;
        fx.pose(
            ball,
            Pose {
                off: (at.0 - self.hole.0 + more.off.0, at.1 - self.hole.1 + more.off.1),
                roll: self.roll.to_degrees() + more.roll,
                ..more
            },
        );
    }
}

/// A board seen edge-on, `tall` high, standing at the page point `foot`: a plank on wheels with a prop at its back
/// (`prop`), a rim of its paint `col` in front. It leans by `lean` and looks to `way`.
#[allow(clippy::too_many_arguments)] // a board's own numbers
fn edge_on(fx: &mut Fx, foot: P, h: f64, tall: f64, col: Col, lean: f64, way: f64, prop: bool, turn: f64) {
    let mut t = Tool::new(Place::facing(up(foot, h), lean).scaled(way, 1.0));
    if prop {
        brace(&mut t, tall, turn);
    }
    let c = (0.0, 0.38);
    t.dot(c, 0.5, INK)
        .flat()
        .dot(c, 0.42, RUBBER)
        .dot(c, 0.18, CREAM)
        .flat();
    t.dot(polar(c, turn, 0.3), 0.08, CREAM).flat();
    let (y0, y1) = (0.62, tall);
    t.bar(-0.42, y0 - 0.1, 0.52, y1 + 0.1, INK).flat();
    for y in [0.3, 0.8] {
        // (the battens at its back)
        let y = lerp(y0, y1, y);
        t.bar(-0.66, y - 0.24, -0.3, y + 0.24, INK)
            .flat()
            .bar(-0.58, y - 0.16, -0.3, y + 0.16, WOOD_LO);
    }
    t.bar(-0.32, y0, 0.0, y1, WOOD);
    t.bar(0.0, y0, 0.13, y1, CREAM).flat();
    t.bar(0.13, y0, 0.42, y1, col).flat();
    fx.tool(t);
}

/// The prop at a board's back: a slanted strut on a rail with a wheel. Its own points are the board's.
fn brace(t: &mut Tool, tall: f64, turn: f64) {
    let c = (-2.0, 0.32);
    t.dot(c, 0.42, INK)
        .flat()
        .dot(c, 0.34, RUBBER)
        .dot(c, 0.15, CREAM)
        .flat();
    t.dot(polar(c, turn, 0.24), 0.07, CREAM).flat();
    let (heel, toe, head) = ((-2.0, 0.75), (-0.36, 0.75), (-0.36, 0.6 * tall));
    let bars = [(toe, head, WOOD_LO), (heel, head, CREAM_LO), (heel, toe, WOOD)];
    for (p, q, _) in bars {
        t.taper(&[p, q], 0.25, 0.25, INK).flat();
    }
    for (p, q, col) in bars {
        t.taper(&[p, q], 0.16, 0.16, col);
    }
}

/// The ball that sits in the hole: which, where it stands, its own colour, and whether it is there now.
#[derive(Clone, Copy)]
struct Face {
    ball: Option<usize>,
    at: P,
    glass: Col,
    /// Whether the first blow already bursts it: then nobody has ever looked out.
    never: bool,
    there: bool,
}

/// Who gets the board: the ball struck first, or the bare page where nobody is.
fn face(s: &Strike) -> Face {
    let Some(b) = s.blows.first() else {
        return Face {
            ball: None,
            at: s.to,
            glass: WHITE,
            never: true,
            there: false,
        };
    };
    let left = s.blows.iter().any(|o| o.ball == b.ball && o.popped && o.landed());
    Face {
        ball: Some(b.ball),
        at: b.at,
        glass: b.glass,
        never: b.popped,
        there: !left,
    }
}

/// How far through its life of `life` seconds a puff is that is `age` old: below 0, and so not there, before it starts.
fn lived(age: f64, life: f64) -> f64 {
    age / life
}

/// The lids of a ball of the colour `glass`.
fn lid(glass: Col) -> Col {
    mix(glass, INK, 0.2)
}

/// The eyes of a ball that is pleased with itself: two shut arcs, its instrument free under them.
fn happy(fx: &mut Fx, at: P, roll: f64) {
    let mut t = Tool::new(Place::facing(up(at, MID + 0.3), roll));
    for x in [-0.38, 0.38] {
        let arc = curve((x - 0.24, 0.2), (x, 0.66), (x + 0.24, 0.2), 8);
        t.taper(&arc, 0.13, 0.13, WHITE).flat();
        t.taper(&arc, 0.07, 0.07, INK).flat();
    }
    fx.tool(t);
}

/// When the prop is kicked away, and when the board starts to fall.
const KICK: f64 = -1.0;
const FALL: f64 = -0.36;

/// The shooter's part, the same three times: two squeaks, and it blows the board on its way at the beat `goes`, as if it
/// were a sail.
fn blows_it_off(fx: &mut Fx, s: &Strike, goes: f64) {
    let squeak = fade(s.since(-4.0), 0.25).max(fade(s.since(-3.5), 0.25));
    let breath = s.on(goes - 0.45, goes - 0.05) * (1.0 - s.on(goes, goes + 0.05));
    let puff = fade(s.since(goes), 0.4);
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.16 * breath,
            squash: 0.12 * squeak - 0.3 * puff,
            way: if s.dir() > 0.0 { 0.0 } else { PI },
            ..Pose::REST
        },
    );
    let age = s.since(goes);
    for (i, y) in [(0u64, -0.5), (1, 0.5)] {
        let at = (s.me.0 + s.dir() * (1.3 + 2.2 * eo(seg(age, 0.0, 0.45))), s.me.1 + y);
        fx.puff(up(at, 2.6), 0.8, WHITE, lived(age, 0.45), s.seed + i);
    }
}

/// Where a board rolls from the shooter to its enemy `c`: two jerks out from behind the ball, a stop, and between the
/// beats `goes` and `there` along the way its shot is recorded to take, to the place `end`.
fn rolls(s: &Strike, goes: f64, there: f64, end: P) -> P {
    let d = s.dir();
    let start = (s.me.0 + 2.4 * d, s.me.1 + 0.2);
    let jerks = 0.5 * eo(s.on(-4.0, -3.7)) + 0.5 * eo(s.on(-3.5, -3.2));
    let from = (lerp(start.0 - 3.4 * d, start.0, jerks), start.1);
    let u = eio(s.on(goes, there));
    let Some(shot) = s.shots.first() else {
        return along(from, end, u);
    };
    // the shot's own way, bent so that it starts and ends where the board does
    let (p, _) = shot.at(u);
    let ((a, _), (b, _)) = (shot.at(0.0), shot.at(1.0));
    let (da, db) = ((from.0 - a.0, from.1 - a.1), (end.0 - b.0, end.1 - b.1));
    (p.0 + lerp(da.0, db.0, u), p.1 + lerp(da.1, db.1, u))
}

/// Which board falls on you: it goes by how often it has.
fn face_in_the_hole(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    // (it is blown from the shooter, not shot)
    fx.no_launch();
    let f = face(s);
    match s.nth % 3 {
        0 => the_diva(fx, s, &f),
        1 => the_peacock(fx, s, &f),
        _ => the_wrong_end(fx, s, &f),
    }
}

/// A board's way to its enemy and its fall: edge-on behind the shooter, along the notes, and over it, at the near side; its
/// prop is kicked away to where the wall is written; and down it comes. Gives the board once it is seen from its front.
fn comes_down(fx: &mut Fx, s: &Strike, f: &Face, foot: f64, top: f64, hinge: f64, col: Col) -> Option<Board> {
    let d = s.dir();
    let tall = top + foot;
    let stands = (f.at.0 + hinge * d, f.at.1 + foot);
    let at = rolls(s, -2.5, -1.15, (stands.0, stands.1 - foot));
    let turn = 1.6 * at.0;
    let teeter = 0.07 * ring(s.since(KICK), 2.0, 0.9) - 0.05 * s.on(-0.6, FALL);
    let brake = 0.09 * ring(s.since(-1.15), 1.5, 0.3);
    // the prop, once it is kicked: to the place of the wall, and there it lies for good
    let kicked = s.since(KICK);
    if kicked >= 0.0 {
        let u = seg(s.b, KICK, KICK + 0.75);
        let lies = s.walls.first().map_or((stands.0 - 2.6 * d, stands.1 - 0.4), |w| {
            (w.at.0 + 0.4 * d, w.at.1 + 1.0)
        });
        let p = along((stands.0, stands.1), lies, eo(u));
        let mut t =
            Tool::new(Place::facing(up(p, LOW + 2.2 * bump(u)), -d * TAU * eo(u) - 0.35 * d).scaled(0.8 * d, 0.62));
        brace(&mut t, tall, turn);
        fx.tool(t);
        fx.dust(lies, 1.6, lived(s.since(KICK + 0.7), 0.4), s.seed + 9);
    }
    if s.b < FALL {
        let grow = pop(s.on(-4.2, -3.85));
        // (behind the shooter at first: under the balls)
        let h = if s.b < -2.5 { LOW } else { MID + 0.2 };
        edge_on(
            fx,
            (at.0, at.1 + foot),
            h,
            tall * grow.max(0.1),
            col,
            d * (teeter + brake),
            d,
            kicked < 0.0,
            turn,
        );
        return None;
    }
    let u = ei(s.on(FALL, 0.0));
    let mut b = Board::flat(f.at, foot, d);
    b.hinge = hinge * d;
    b.open = lerp(0.12, 1.0, u);
    if u < 1.0 {
        b.h = MID + 0.2 + 2.6 * bump(0.5 + 0.5 * u);
    }
    // it bounces once where it fell
    b.roll = 0.02 * d * ring(s.age, 2.0, 0.35);
    let age = s.now;
    fx.dust((f.at.0, f.at.1 + 0.5 * foot), 3.3, lived(age, 0.45), s.seed + 11);
    Some(b)
}

/// A rose with its stem, thrown on a stage: its head at the origin, its stem down.
fn rose(t: &mut Tool, stem: f64) {
    let line = curve((0.0, 0.0), (0.2, -0.6 * stem), (0.05, -stem), 6);
    t.taper(&line, 0.18, 0.18, INK).flat();
    t.taper(&line, 0.1, 0.1, LEAF);
    let leaf = |x: f64| {
        [
            (0.12, -0.62 * stem),
            (0.12 + 0.55 * x, -0.42 * stem),
            (0.12 + 0.3 * x, -0.72 * stem),
        ]
    };
    t.slab(&leaf(1.0), LEAF).slab(&leaf(-1.0), LEAF);
    t.dot((0.0, 0.0), 0.64, INK).flat();
    for i in 0..5 {
        t.dot(polar((0.0, 0.0), 0.3 + f64::from(i) * TAU / 5.0, 0.28), 0.32, ROSE);
    }
    t.dot((0.0, 0.02), 0.3, ROSE_LO).flat().dot((0.03, 0.06), 0.15, ROSE);
}

const ROSE: Col = hex(0xe8283c);
const ROSE_LO: Col = hex(0x8f1430);
const LEAF: Col = hex(0x2f9a4c);
const POT: Col = hex(0xd9683a);

/// The last rose, in its flowerpot: the pot's foot at the origin.
fn potted(t: &mut Tool) {
    let pot = [(-0.5, 0.0), (0.5, 0.0), (0.68, 0.85), (-0.68, 0.85)];
    t.taper(&[(0.0, 0.9), (0.1, 1.9)], 0.19, 0.19, INK).flat();
    t.taper(&[(0.0, 0.9), (0.1, 1.9)], 0.11, 0.11, LEAF);
    t.slab(&[(0.05, 1.3), (0.75, 1.75), (0.6, 1.25)], LEAF);
    t.slab(&grown(&pot, 0.12), INK)
        .flat()
        .bar(-0.92, 0.72, 0.92, 1.2, INK)
        .flat();
    t.slab(&pot, POT).bar(-0.82, 0.8, 0.82, 1.1, POT);
    let c = (0.1, 2.05);
    t.dot(c, 0.64, INK).flat();
    for i in 0..5 {
        t.dot(polar(c, 0.3 + f64::from(i) * TAU / 5.0, 0.28), 0.32, ROSE);
    }
    t.dot(c, 0.3, ROSE_LO).flat().dot((c.0 + 0.03, c.1 + 0.05), 0.15, ROSE);
}

/// Something thrown from the shooter's side that comes down at `to` on the beat `b`: where it is and how far it still turns.
fn thrown_at(s: &Strike, to: P, b: f64) -> Option<(P3, f64)> {
    let u = s.on(b - 0.62, b);
    if u <= 0.0 {
        return None;
    }
    let d = s.dir();
    let from = (to.0 - 6.0 * d, to.1 - 1.6);
    let p = (lerp(from.0, to.0, u), lerp(from.1, to.1, u) - 2.0 * bump(u));
    Some((up(p, MID + 0.6 + 1.6 * bump(u)), -d * 7.0 * (1.0 - u)))
}

/// THE DIVA: you are the head on a huge pink gown. A rose, and you bow; a rose, and you bow deeper; and the third is thrown
/// in its pot.
fn the_diva(fx: &mut Fx, s: &Strike, f: &Face) {
    blows_it_off(fx, s, -2.5);
    let Some(mut b) = comes_down(fx, s, f, 5.6, 3.0, -3.2, GOWN) else {
        return;
    };
    let d = s.dir();
    // two bows, each a beat long; and what the pot does to her
    // (where nobody looks out, the rose does, and bows)
    let bows = if f.never {
        [0.0, bump(s.on(1.65, 2.3))]
    } else {
        [bump(s.on(1.1, 1.75)), bump(s.on(2.05, 2.8))]
    };
    let clonk = s.since(3.0);
    let hit = if f.never { 0.0 } else { fade(clonk, 0.3) };
    b.bow = 0.75 * bows[0] + 1.25 * bows[1] + 0.5 * hit;
    b.roll += d * (0.1 * bows[0] - 0.16 * bows[1]) + 0.07 * d * ring(clonk, 2.0, 0.5);
    if s.b > -0.1
        && let Some(ball) = f.ball
    {
        fx.no_mat(ball);
    }
    let sat = !f.never && s.b >= 3.0;
    let mut t = Tool::new(b.place());
    diva(&mut t, if sat { 1.0 } else { 0.0 });
    fx.tool(t);
    if s.b < 0.0 {
        return;
    }
    if let Some(ball) = f.ball.filter(|_| f.there) {
        b.holds(
            fx,
            ball,
            Pose {
                squash: -0.3 * hit,
                way: PI / 2.0,
                off: (0.0, 0.25 * hit),
                ..Pose::REST
            },
        );
        let at = b.place().at;
        if (1.0..2.95).contains(&s.b) {
            happy(fx, (at.0, at.1), b.roll);
        } else if sat {
            let e = Eyes {
                wide: 1.25,
                ..Eyes::to((0.0, 0.9), lid(f.glass))
            };
            e.draw(fx, up((at.0, at.1), MID + 0.3), 1.0, b.roll);
        }
    }
    let c = f.at;
    let throw = |fx: &mut Fx, to: P, beat: f64, lie: f64, pot: bool| {
        let Some((at, spin)) = thrown_at(s, to, beat) else {
            return;
        };
        let h = if s.b >= beat { MID + 0.1 } else { at.2 };
        let mut t = Tool::new(
            Place::facing((at.0, at.1, h), lie + spin)
                .scaled(if pot { 1.2 * d } else { d }, if pot { 1.2 } else { 1.0 }),
        );
        if pot {
            potted(&mut t)
        } else {
            rose(&mut t, 1.5)
        }
        fx.tool(t);
    };
    if f.never {
        // nobody looks out: the next rose does
        throw(fx, (c.0 - 3.3 * d, c.1 + 2.7), 1.0, -1.1 * d, false);
        if s.b < 1.5 {
            throw(fx, c, 1.5, 0.12 * d, false);
        } else {
            let p = b.place().point((0.0, 0.1));
            let mut t = Tool::new(Place::facing(up(p, MID + 0.1), b.roll + 0.12 * d).scaled(1.15 * d, 1.15));
            rose(&mut t, 1.4);
            fx.tool(t);
        }
        return;
    }
    throw(fx, (c.0 - 3.5 * d, c.1 + 2.7), 1.0, -1.15 * d, false);
    throw(fx, (c.0 + 3.1 * d, c.1 + 1.6), 2.0, 0.9 * d, false);
    if s.b < 3.0 {
        throw(fx, (c.0, c.1 - 1.7), 3.0, 0.0, true);
    } else {
        // the pot sits where her tower of hair was
        let p = b.place().point((0.0, 1.9));
        let mut t = Tool::new(Place::facing(up(p, MID + 0.1), b.roll - 0.1 * d).scaled(1.2 * d, 1.2));
        potted(&mut t);
        fx.tool(t);
        fx.chips(up(p, MID + 0.4), None, clonk, 0.7, 7, 5.0, hex(0x5a3420), s.seed + 21);
    }
}

/// The fans of the peacock's tail: how far each is turned when the tail is open (radians, 0 straight up), and the beat on
/// which it falls off: the last one waits.
const FANS: [(f64, f64); 6] = [
    (-1.7, 1.0),
    (1.7, 1.0),
    (-1.02, 1.5),
    (1.02, 2.0),
    (-0.34, 2.5),
    (0.34, 3.0),
];

/// THE PEACOCK: a bird without a face rolls past you, and you want to be it. You are, for as long as its tail holds.
fn the_peacock(fx: &mut Fx, s: &Strike, f: &Face) {
    const FOOT: f64 = 5.2;
    blows_it_off(fx, s, -3.0);
    let d = s.dir();
    let past = (f.at.0 + 3.7 * d, f.at.1 - 0.2);
    let there = rolls(s, -3.0, -1.95, past);
    // home again, with you for a head
    let back = eio(s.on(-1.15, -0.6));
    let hole = along(there, f.at, back);
    let turn = 1.8 * hole.0;
    let mut b = Board::flat(hole, FOOT, d);
    let land = -1.2;
    let jolt = ring(s.since(land), 2.0, 0.35);
    let sprung = s.now;
    b.roll = 0.05 * d * ring(s.since(-1.95), 1.5, 0.4) - 0.04 * d * jolt + 0.05 * d * ring(sprung, 3.0, 0.7);
    // (it struts home)
    b.roll += 0.07 * sin(PI * 4.0 * back);
    let place = b.place();
    // its tail: closed behind it, and open at once
    let open = if s.b < -0.16 { 0.0 } else { pop(seg(s.now, -0.07, 0.03)) };
    let foot = (hole.0, hole.1 + FOOT);
    for (i, &(way, off_at)) in FANS.iter().enumerate().rev() {
        let shut = -2.0 - 0.05 * i as f64;
        let falls = if f.never {
            if i == 1 { 1.5 } else { 9.0 }
        } else {
            off_at
        };
        let age = s.since(falls);
        let mut t;
        if age < 0.0 {
            // (the last one trembles before it goes)
            let nerves = if falls - s.b < 0.5 && s.b > 0.6 {
                0.05 * sin(55.0 * s.t)
            } else {
                0.0
            };
            t = Tool::new(place);
            fan(
                &mut t,
                (0.0, -0.9),
                lerp(shut, way, open) + nerves,
                lerp(0.86, 1.0, open),
            );
        } else {
            // down it comes, and lies at the bird's feet
            let u = seg(age, 0.0, 0.42);
            let side = if way < 0.0 { -1.0 } else { 1.0 };
            let n = (i / 2) as f64;
            let from = place.point((0.0, -0.9));
            let to = (foot.0 + d * side * (1.7 - 0.2 * n), foot.1 - 0.5 + 0.35 * n);
            let p = (lerp(from.0, to.0, eo(u)), lerp(from.1, to.1, ei(u)));
            let lies = side * (1.62 + 0.14 * n);
            t = Tool::new(Place::facing(up(p, LOW + 0.1), 0.0).scaled(d, 1.0));
            let bounce = 0.12 * ring((age - 0.42).max(0.0), 1.5, 0.3) * if age > 0.42 { 1.0 } else { 0.0 };
            fan(
                &mut t,
                (0.0, 0.0),
                lerp(way, lies, eio(u)) - side * bounce,
                lerp(1.0, 0.8, u),
            );
        }
        fx.tool(t);
    }
    // the bird: at 3 its coat goes with the last fan
    let bare = !f.never && s.b >= 3.0;
    let mut t = Tool::new(place);
    trolley(&mut t, -1.5, 1.5, -4.75, turn);
    if bare {
        plucked(&mut t);
    } else {
        for x in [-0.6, 0.6] {
            t.taper(&[(x, -4.0), (x, -4.6)], 0.13, 0.13, CLAW);
        }
        coat(&mut t, true);
    }
    fx.tool(t);
    if bare {
        let u = seg(s.since(3.0), 0.0, 0.2);
        let at = (hole.0 - 2.4 * d * u, hole.1 + 4.6 * ei(u));
        let mut t = Tool::new(Place::facing(up(at, LOW + 0.2), -0.12 * d).scaled(1.0 + 0.2 * u, 1.0 - 0.78 * ei(u)));
        coat(&mut t, false);
        fx.tool(t);
    }
    // you: you see it go by, you hop after it, and you are in
    let Some(ball) = f.ball.filter(|_| f.there) else { return };
    let eyes = |fx: &mut Fx, at: P, h: f64, look: P, open: f64, wide: f64| {
        let e = Eyes {
            open,
            wide,
            ..Eyes::to(look, lid(f.glass))
        };
        e.draw(fx, up(at, h), 1.0, 0.0);
    };
    if s.b < land {
        let hops = [(-2.5, 0.0, 1.1), (-2.0, 1.1, 2.3), (-1.5, 2.3, 3.7)];
        let mut at = (0.0, 0.0);
        let mut lift = 0.0;
        for (from, x0, x1) in hops {
            let u = s.on(from, from + 0.3);
            if u > 0.0 {
                at = (d * lerp(x0, x1, u), -0.2 * x1 / 3.7 - 0.9 * bump(u));
                lift = 1.6 * bump(u);
            }
        }
        fx.pose(
            ball,
            Pose {
                off: at,
                lift,
                ..Pose::REST
            },
        );
        let look = if s.b < -2.6 {
            (hole.0 - f.at.0).clamp(-1.0, 1.0)
        } else {
            d
        };
        if s.b > -3.4 {
            eyes(fx, (f.at.0 + at.0, f.at.1 + at.1), MID + 1.5, (look, 0.2), 1.0, 1.15);
        }
        return;
    }
    let at = place.at;
    let off = (at.0 - f.at.0, at.1 - f.at.1);
    fx.pose(
        ball,
        Pose {
            off,
            roll: b.roll.to_degrees(),
            squash: 0.16 * jolt.max(0.0),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    if s.b < 0.0 {
        // delighted: its eyes shut, its nose in the air
        happy(fx, (at.0, at.1), b.roll);
    } else if s.b >= 0.75 {
        let look = if s.b < 3.0 { (0.0, 1.0) } else { (0.0, -1.0) };
        let look = if s.b > 3.35 { (-0.7 * d, 0.1) } else { look };
        eyes(
            fx,
            (at.0, at.1),
            MID + 0.3,
            look,
            1.0,
            if s.b < 3.0 { 1.0 } else { 1.25 },
        );
    }
}

/// THE WRONG END: a fine white horse, head high; and you look for yourself.
fn the_wrong_end(fx: &mut Fx, s: &Strike, f: &Face) {
    const FOOT: f64 = 4.9;
    blows_it_off(fx, s, -2.5);
    let Some(mut b) = comes_down(fx, s, f, FOOT, 1.9, -2.4, HORSE) else {
        return;
    };
    let d = s.dir();
    // off it trots, without you
    let trot = if f.never { 0.0 } else { s.on(3.0, 4.2) };
    let gone = 7.5 * trot * trot.min(0.6) / 0.6;
    let step = if trot > 0.0 {
        (sin(PI * 2.0 * gone / 1.6)).abs()
    } else {
        0.0
    };
    b.hole = (f.at.0 - d * gone, f.at.1 - 0.25 * step);
    b.roll += 0.05 * d * sin(PI * 2.0 * gone / 1.6);
    let place = b.place();
    let mut t = Tool::new(place);
    horse(&mut t, 1.8 * gone);
    fx.tool(t);
    if let Some(ball) = f.ball.filter(|_| f.there && trot <= 0.0 && s.b >= 0.0) {
        b.holds(fx, ball, Pose::REST);
    }
    if f.there && s.b >= 0.5 {
        // where is my head? over there. And what is this?
        let (look, wide) = match s.b {
            b if b < 1.0 => ((-d, 0.5), 1.0),
            b if b < 1.95 => ((0.75 * d, 1.0), 1.3),
            b if b < 2.7 => ((0.0, 0.0), 1.0),
            b if b < 3.2 => ((0.0, -0.2), 1.0),
            _ => ((-d, 0.0), 1.0),
        };
        let e = Eyes {
            open: if (1.98..2.68).contains(&s.b) {
                0.0
            } else if s.b < 2.7 {
                1.0
            } else {
                0.62
            },
            wide,
            ..Eyes::to(look, lid(f.glass))
        };
        e.draw(fx, up(f.at, MID + 0.3), 1.0, 0.0);
    }
    // its tail hangs over the hole: swish; or, where nobody is, it lifts, looks and drops
    let swish = if f.never {
        0.0
    } else {
        bump(s.on(1.95, 2.2)) - 0.35 * bump(s.on(2.2, 2.4)) + bump(s.on(2.4, 2.65))
    };
    let lifts = if f.never {
        eo(s.on(1.0, 1.15)) * (1.0 - ei(s.on(1.5, 1.6)))
    } else {
        0.0
    };
    let h = if s.b < 0.0 { b.h + 0.1 } else { MID + 0.6 };
    let mut t = Tool::new(Place {
        at: up((place.at.0, place.at.1), h),
        ..place
    });
    tail(&mut t, swish + 0.05 * sin(6.0 * s.t) + 0.3 * trot, lifts);
    fx.tool(t);
}

// ---- mind the glass

/// Glass, its light and its edge; the porters' black, their caps and the lids of their eyes.
const ICE: Col = hex(0x9fe0ff);
const GLASS: Col = hex(0xd8f4ff);
const PRINT: Col = hex(0x2c2644);
const PRINT_HI: Col = hex(0x5c5480);
const CAP: Col = hex(0xc8803c);
const CAP_LO: Col = hex(0x7a4426);
const SHELL: Col = hex(0xffe2a8);
const SHELL_LO: Col = hex(0xb8803c);

/// How wide and how high the pane is, half of it.
const PANE_W: f64 = 2.8;
const PANE_H: f64 = 1.85;

/// A note off the page that carries things: a flat cap, two short legs, its stem and flag on its back.
#[derive(Clone, Copy)]
struct Porter {
    /// Where its feet stand.
    at: P,
    /// Which way the pane is from it: 1 or -1.
    way: f64,
    roll: f64,
    /// How far it stands on its toes, and how far all the air is out of it.
    tip: f64,
    sag: f64,
    /// Where it looks (-1 to 1 to the right and up), how far its eyes are open and how big they are.
    look: P,
    open: f64,
    wide: f64,
}

impl Porter {
    fn draw(&self, fx: &mut Fx, h: f64) {
        let place = Place::facing(up(self.at, h), self.roll);
        let up_ = 0.28 * self.tip;
        let y = 1.02 + up_ - 0.3 * self.sag;
        let (rx, ry) = (0.88 + 0.1 * self.sag, 0.72 - 0.06 * self.sag);
        let w = self.way;
        let head: Vec<P> = (0..24)
            .map(|i| {
                let a = f64::from(i) * TAU / 24.0;
                let (p, q) = (rx * cos(a), ry * sin(a));
                // (a note's head leans)
                (0.95 * p, y + q + 0.2 * p)
            })
            .collect();
        // the stem stands at its back, whichever way it looks: a note is printed either way
        let sx = -0.76 * w;
        let stem = [(sx, y), (sx, y + 2.3)];
        let flag = curve((sx, y + 2.2), (sx - 0.75 * w, y + 1.9), (sx - 0.62 * w, y + 1.0), 7);
        let hands = [(1.05 * w, y - 0.5), (1.05 * w, y + 0.5)];
        let legs = [-0.34, 0.34].map(|x| {
            [
                (x, y - 0.5),
                (x, 0.3 + 0.3 * up_),
                (x + 0.2 * w * (1.0 - self.tip), 0.12),
            ]
        });
        let mut t = Tool::new(place);
        for (d, col) in [(0.22, INK), (0.13, CREAM), (0.0, PRINT)] {
            let r = |r: f64| r + d;
            t.taper(&stem, r(0.12), r(0.12), col).flat();
            t.taper(&flag, r(0.2), r(0.06), col).flat();
            for l in &legs {
                t.taper(l, r(0.13), r(0.15), col).flat();
            }
            for p in hands {
                t.taper(&[(0.5 * w, y), p], r(0.11), r(0.12), col).flat();
            }
            let pts = grown(&head, d);
            if d > 0.0 {
                t.slab(&pts, col).flat()
            } else {
                t.slab(&pts, col)
            };
        }
        for p in hands {
            t.dot(p, 0.17, CREAM);
        }
        // the cap, its peak to the front
        let cap = smooth(
            &[
                (-0.86 * w, y + 0.28),
                (-0.8 * w, y + 0.8),
                (-0.1 * w, y + 1.06),
                (0.62 * w, y + 0.82),
                (0.8 * w, y + 0.5),
            ],
            5,
        );
        t.slab(&grown(&cap, 0.1), INK).flat();
        t.taper(&[(0.3 * w, y + 0.5), (1.18 * w, y + 0.46)], 0.2, 0.17, INK)
            .flat();
        t.slab(&cap, CAP);
        t.taper(&[(0.3 * w, y + 0.52), (1.16 * w, y + 0.46)], 0.11, 0.09, CAP_LO);
        fx.tool(t);
        let e = Eyes {
            open: self.open,
            wide: self.wide,
            ..Eyes::to(self.look, PRINT_HI)
        };
        let eyes = place.point((0.12 * w, y - 0.02));
        e.draw(fx, up(eyes, h), 0.8, self.roll);
    }
}

/// The pane, whole, its middle at `at`.
fn pane(fx: &mut Fx, at: P, h: f64, roll: f64) {
    let (w, q) = (PANE_W, PANE_H);
    let mut t = Tool::new(Place::facing(up(at, h), roll));
    t.bar(-w, -q, w, q, GLASS).flat().glass(0.3);
    for x in [-1.5, -0.7] {
        let wide = if x < -1.0 { 0.5 } else { 0.22 };
        t.slab(
            &[
                (x, -q + 0.2),
                (x + wide, -q + 0.2),
                (x + wide + 1.6, q - 0.2),
                (x + 1.6, q - 0.2),
            ],
            WHITE,
        )
        .flat()
        .glass(0.7);
    }
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(at, h), roll));
    let frame = [(-w, -q), (w, -q), (w, q), (-w, q)];
    for (r, col) in [(0.2, INK), (0.12, WHITE)] {
        for i in 0..4 {
            t.taper(&[frame[i], frame[(i + 1) % 4]], r, r, col).flat();
        }
    }
    fx.tool(t);
}

/// The pieces the pane breaks into round the head that goes through it: corners in its own points.
fn pieces() -> Vec<[P; 4]> {
    let (w, q) = (PANE_W, PANE_H);
    let rim = [
        (-w, -q),
        (-1.0, -q),
        (0.7, -q),
        (w, -q),
        (w, 0.2),
        (w, q),
        (0.9, q),
        (-0.6, q),
        (-w, q),
        (-w, 0.4),
    ];
    let n = rim.len();
    // (a jagged edge: near the head, and a little farther off)
    let inner = |i: usize| {
        polar(
            (0.0, 0.0),
            angle((0.0, 0.0), rim[i % n]),
            if i % 2 == 0 { 1.18 } else { 1.42 },
        )
    };
    (0..n)
        .map(|i| [inner(i), rim[i], rim[(i + 1) % n], inner(i + 1)])
        .collect()
}

/// The middle of a piece.
fn middle(pts: &[P; 4]) -> P {
    let sum = pts.iter().fold((0.0, 0.0), |m, p| (m.0 + p.0, m.1 + p.1));
    (sum.0 / 4.0, sum.1 / 4.0)
}

/// One piece of the pane, `k` of its size, turned by `turn` round its own middle, which lies at `at`.
fn piece(fx: &mut Fx, pts: &[P; 4], at: P3, turn: f64, k: f64) {
    let m = middle(pts);
    let own = pts.map(|p| (p.0 - m.0, p.1 - m.1));
    let place = Place::facing(at, turn).scaled(k, k);
    let mut t = Tool::new(place);
    t.slab(&own, GLASS).flat().glass(0.55);
    fx.tool(t);
    let mut t = Tool::new(place);
    for (r, col) in [(0.13, INK), (0.07, WHITE)] {
        for i in 0..4 {
            t.taper(&[own[i], own[(i + 1) % 4]], r, r, col).flat();
        }
    }
    fx.tool(t);
}

/// A peanut in its shell, `k` big, its waist across its way.
fn peanut(t: &mut Tool, k: f64) {
    let lobes = [((-0.42 * k, 0.0), 0.44 * k), ((0.4 * k, 0.04 * k), 0.38 * k)];
    for (c, r) in lobes {
        t.dot(c, r + 0.12, INK).flat();
    }
    t.taper(&[lobes[0].0, lobes[1].0], 0.28 * k + 0.1, 0.28 * k + 0.1, INK)
        .flat();
    for (c, r) in lobes {
        t.dot(c, r, SHELL);
    }
    t.taper(&[lobes[0].0, lobes[1].0], 0.27 * k, 0.27 * k, SHELL).flat();
    for x in [-0.5, 0.42] {
        for y in [-0.14, 0.14] {
            t.taper(
                &[((x - 0.12) * k, y * k), ((x + 0.12) * k, y * k)],
                0.045,
                0.045,
                SHELL_LO,
            )
            .flat();
        }
    }
    t.taper(&[(0.0, 0.22 * k), (0.02 * k, -0.2 * k)], 0.05, 0.05, SHELL_LO)
        .flat();
}

/// Where the peanut stops: a hair before the lower edge of the pane that stands in front of `c`.
fn a_hair_away(s: &Strike, c: P) -> P {
    (c.0 - 1.2 * s.dir(), c.1 + PANE_H + 1.16)
}

/// How far the porters have come, step by step on tiptoe: one a beat of `beats`.
fn steps(s: &Strike, beats: &[f64]) -> f64 {
    beats.iter().map(|&b| eio(s.on(b, b + 0.4))).sum()
}

/// MIND THE GLASS: a pane is carried past you on tiptoe; a peanut stops a hair before it; they sigh with relief, and that
/// breaks it.
fn mind_the_glass(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let f = face(s);
    let c = f.at;
    let d = s.dir();
    // the shooter: it holds its breath, and gives a peanut a push
    let push = fade(s.since(-2.0), 0.35);
    fx.pose(
        s.who,
        Pose {
            off: (0.35 * d * push, 0.0),
            squash: -0.2 * push,
            way: if d > 0.0 { 0.0 } else { PI },
            ..Pose::REST
        },
    );
    // where the two are, with the pane between them: here they come, and off they go
    let come = steps(s, &[-4.0, -3.5, -3.0]) / 3.0;
    // (where nobody is left to look at, they do not wait so long)
    let off_ = if f.never { 1.25 } else { 3.0 };
    let go = steps(s, &[off_, off_ + 0.42, off_ + 0.84]);
    let from = (c.0 - 7.6 * d, lerp(c.1, s.me.1, 0.5));
    let round = if c.1 < 6.0 { 1.0 } else { -1.0 };
    let mid = (
        lerp(from.0, c.0, come) + d * 1.35 * go,
        lerp(from.1, c.1, come) + round * 2.7 * eo((go / 1.6).min(1.0)),
    );
    let lifts = if f.never { 0.95 } else { 2.0 };
    let carried = if s.b < 0.0 {
        1.0 - ei(s.on(-2.62, -2.5))
    } else {
        eo(s.on(lifts, lifts + 0.2))
    };
    let bob = 0.16 * (sin(PI * 3.0 * come).abs() + sin(PI * go).abs());
    let sway = 0.03 * sin(PI * 3.0 * come) + 0.04 * sin(PI * go);
    let lift = 0.42 * carried + bob;
    let stands = c.1 + PANE_H + 0.12;
    let sigh = s.on(-0.5, -0.3) * (1.0 - s.on(0.0, 0.03));
    let shock = if s.b >= 0.0 { fade(s.now, 0.9) } else { 0.0 };
    // the peanut
    let hair = a_hair_away(s, c);
    let u = eo(s.on(-2.0, -1.06));
    let roll = curve(s.me, (lerp(s.me.0, hair.0, 0.55), hair.1 + 1.0), hair, 14);
    let (nut, _) = along_path(&roll, u);
    let spin = d * 0.9 * dist(nut, hair);
    if s.b >= -2.0 {
        let hop = 0.5 * bump(seg(s.now, 0.05, 0.3));
        let mut t = Tool::new(Place::facing(up((nut.0, nut.1 - hop), MID + 0.3), spin - 0.5 * d));
        peanut(&mut t, 1.15);
        fx.tool(t);
    }
    // the two of them, one at each side
    for side in [-1.0, 1.0] {
        let at = (mid.0 + side * (PANE_W + 1.12), mid.1 + stands - c.1 - lift * 0.5);
        let to_nut = ((nut.0 - at.0) / 4.0, (at.1 - nut.1 - 0.9) / 2.0);
        let (look, open, wide) = if s.b < -2.3 {
            ((d, 0.0), 1.0, 1.0)
        } else if s.b < -0.5 {
            (to_nut, 1.0, if s.b > -1.6 { 1.3 } else { 1.1 })
        } else if s.b < 0.0 {
            ((0.0, 0.0), 0.0, 1.0)
        } else if s.b < lifts.min(1.5) - 0.5 {
            ((-side, 0.1), 1.0, 1.35)
        } else if s.b < lifts - 0.5 {
            // (it was here just now)
            ((-side, 0.7), 1.0, 1.0)
        } else if s.b < lifts {
            ((-side, -0.8), 1.0, 1.0)
        } else {
            ((d, 0.0), 0.75, 1.0)
        };
        Porter {
            at,
            way: -side,
            roll: sway - side * 0.12 * sigh + side * 0.1 * shock,
            tip: carried.max(0.15 * shock),
            sag: sigh,
            look,
            open,
            wide,
        }
        .draw(fx, MID + 0.2);
        // the sigh that does it
        let age = s.since(-0.5);
        for i in 0..2u64 {
            let q = (0.7 + 1.5 * eo(seg(age, 0.0, 0.3)) + 0.5 * i as f64) * -side;
            let p = (at.0 + q, at.1 - 0.85 + 0.35 * i as f64);
            fx.puff(
                up(p, MID + 0.8),
                0.55,
                WHITE,
                lived(age - 0.05 * i as f64, 0.3),
                s.seed + i,
            );
        }
    }
    // you, behind the glass
    if f.there && s.b > -2.4 && !(-0.02..0.75).contains(&s.b) {
        let (look, open, wide) = if s.b < -0.5 {
            (((hair.0 - c.0) / 2.0 - 0.6 * d * (1.0 - u), -0.9), 1.0, 1.15)
        } else if s.b < 0.0 {
            ((0.0, 0.0), 0.0, 1.0)
        } else if s.b < 2.9 {
            ((0.0, -0.3), 0.66, 1.0)
        } else {
            ((d, 0.4 * -round), 0.66, 1.0)
        };
        let e = Eyes {
            open,
            wide,
            ..Eyes::to(look, lid(f.glass))
        };
        e.draw(fx, up(c, MID + 0.2), 1.0, 0.0);
    }
    if s.b < 0.0 {
        // set down: a little dust, and its light
        pane(fx, (mid.0, mid.1 - lift), MID + 0.5, sway);
        fx.dust((c.0, stands), 2.6, lived(s.since(-2.5), 0.35), s.seed + 5);
        return;
    }
    // all of it, all over you: your head goes through, and the rest flies
    for (i, pts) in pieces().iter().enumerate() {
        let m = middle(pts);
        let n = i as u64;
        let v = seg(s.age, 0.0, 0.5 + 0.12 * rnd(s.seed, 40 + n));
        let far = 0.2 + (1.5 + 0.7 * rnd(s.seed, 50 + n)) * eo(v);
        let p = polar(m, angle((0.0, 0.0), m), far);
        let h = lerp(MID + 0.6, LOW - 0.3, v) + 2.2 * bump(v);
        let turn = rnd2(s.seed, 60 + n) * (0.1 + 2.4 * eo(v));
        piece(
            fx,
            pts,
            up((c.0 + p.0, c.1 - p.1 + 0.9 * v), h),
            turn,
            lerp(0.96, 0.8, v),
        );
    }
    fx.chips(up(c, MID + 0.6), None, s.age, 0.8, 16, 7.5, WHITE, s.seed + 71);
}

/// What the sweeping up left on the page for good: four splinters, and the peanut.
fn swept_up(fx: &mut Fx, s: &Strike) {
    let c = s.spot();
    let c = s.blows.first().map_or(c, |b| b.at);
    if s.b < 3.9 {
        return;
    }
    let mut pen = fx.paper();
    for i in 0..4u64 {
        let a = 0.6 + i as f64 * TAU / 4.0 + 0.5 * rnd2(s.seed, 80 + i);
        let at = polar(c, a, 2.35 + 0.5 * rnd(s.seed, 84 + i));
        let tri = |k: f64| -> Vec<P> {
            (0..3u64)
                .map(|j| {
                    polar(
                        at,
                        a * 3.0 + j as f64 * TAU / 3.0,
                        k * (0.5 + 0.35 * rnd(s.seed, 90 + 3 * i + j)),
                    )
                })
                .collect()
        };
        pen.poly(&tri(1.35), INK, 0.8).poly(&tri(1.0), GLASS, 0.95);
    }
    let nut = a_hair_away(s, c);
    for (r, col) in [(0.12, INK), (0.0, SHELL)] {
        pen.disc((nut.0 - 0.42, nut.1 + 0.14), 0.5 + r, col, 1.0)
            .disc((nut.0 + 0.42, nut.1 - 0.14), 0.44 + r, col, 1.0)
            .line(
                (nut.0 - 0.42, nut.1 + 0.14),
                (nut.0 + 0.42, nut.1 - 0.14),
                0.62 + 2.0 * r,
                col,
                1.0,
            );
    }
}

// ---- wrong door

/// The two sides of the door, its frame, the wall and the bathroom behind it, the bear and its cap.
const GREEN: Col = hex(0x1fa05c);
const RED: Col = hex(0xe0283c);
const BRICK: Col = hex(0xc4502e);
const TILE: Col = hex(0x7fd4e4);
const STEAM: Col = hex(0xe8f4ff);
const FUR: Col = hex(0x7a4526);
const FUR_LO: Col = hex(0x4c2a18);
const SNOUT: Col = hex(0xe2ae74);
const BRUSH: Col = hex(0x2f6cf0);

/// Half as wide as the doorway is, and how high it is.
const DOOR_W: f64 = 1.6;
const DOOR_H: f64 = 4.4;

/// What stands behind the door.
#[derive(Clone, Copy, PartialEq)]
enum Behind {
    Wall,
    Bath,
}

/// The door in its frame, on wheels: its own page has the middle of the sill at the origin. `open` (0 to 1) swings the leaf
/// toward us; behind it is what `behind` says.
fn doorway(t: &mut Tool, behind: Behind) {
    let (w, h) = (DOOR_W, DOOR_H);
    if behind == Behind::Wall {
        t.bar(-w, 0.0, w, h, hex(0xf0d8b8)).flat();
        for row in 0..5 {
            let y = 0.05 + 0.88 * f64::from(row);
            let shift = if row % 2 == 0 { 0.0 } else { -0.62 };
            for i in 0..4 {
                let x = -w + 0.06 + shift + 1.24 * f64::from(i);
                let (x0, x1) = (x.max(-w), (x + 1.14).min(w));
                if x1 - x0 > 0.1 {
                    t.bar(x0, y, x1, y + 0.78, BRICK);
                }
            }
        }
    } else {
        t.bar(-w, 0.0, w, h, TILE).flat();
        for i in 1..5 {
            let y = 0.88 * f64::from(i);
            t.bar(-w, y - 0.04, w, y + 0.04, WHITE).flat();
        }
        for x in [-0.8, 0.0, 0.8] {
            t.bar(x - 0.04, 0.0, x + 0.04, h, WHITE).flat();
        }
    }
}

/// The frame round the doorway and the trolley under it.
fn door_frame(t: &mut Tool, turn: f64) {
    let (w, h) = (DOOR_W, DOOR_H);
    trolley(t, -2.35, 2.35, -0.14, turn);
    let line = [(-w - 0.2, 0.0), (-w - 0.2, h + 0.2), (w + 0.2, h + 0.2), (w + 0.2, 0.0)];
    for i in 0..3 {
        t.taper(&line[i..=i + 1], 0.36, 0.36, INK).flat();
    }
    t.bar(-w - 0.44, 0.0, -w, h, CREAM).bar(w, 0.0, w + 0.44, h, CREAM);
    t.bar(-w - 0.52, h, w + 0.52, h + 0.46, CREAM);
}

/// The leaf of the door, of the colour `col`, `open` from shut (0) to all the way round (1).
fn leaf(t: &mut Tool, open: f64, col: Col) {
    let (w, h) = (DOOR_W, DOOR_H);
    let a = 2.15 * open;
    let (x, e) = (2.0 * w * cos(a), 0.42 * sin(a));
    // a point of the leaf: `u` from its hinge to its lock, `v` up it
    let at = |u: f64, v: f64| (-w + x * u, lerp(-0.7 * e * u, h + e * u, v));
    let plate = |u0: f64, v0: f64, u1: f64, v1: f64| [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)];
    let col = if a > PI / 2.0 { mix(col, INK, 0.25) } else { col };
    let edge = |i: usize, p: &[P; 4]| [p[i], p[(i + 1) % 4]];
    let all = plate(0.0, 0.0, 1.0, 1.0);
    for i in 0..4 {
        t.taper(&edge(i, &all), 0.11, 0.11, INK).flat();
    }
    t.slab(&all, col);
    if x.abs() > 0.7 {
        for (u0, v0, u1, v1) in [
            (0.12, 0.07, 0.45, 0.42),
            (0.55, 0.07, 0.88, 0.42),
            (0.12, 0.54, 0.45, 0.93),
            (0.55, 0.54, 0.88, 0.93),
        ] {
            t.slab(&plate(u0, v0, u1, v1), mix(col, INK, 0.28)).flat();
            t.slab(
                &plate(u0 + 0.05, v0 + 0.035, u1 - 0.02, v1 - 0.01),
                mix(col, WHITE, 0.12),
            );
        }
    }
    let knob = at(0.93, 0.48);
    t.dot(knob, 0.27, INK).flat().dot(knob, 0.2, GOLD).metal();
}

/// A red flower of the bear's cap round `c`, `k` big.
fn flower(t: &mut Tool, c: P, k: f64) {
    for i in 0..5 {
        t.dot(polar(c, 0.3 + f64::from(i) * TAU / 5.0, 0.15 * k), 0.13 * k, RED)
            .flat();
    }
    t.dot(c, 0.1 * k, YOLK).flat();
}

/// What a ball keeps: of the bear's visit a flower off its cap, behind the ear.
fn souvenirs(fx: &mut Fx, w: &Kept) {
    let whacked = w.had.iter().find(|h| h.0 == Some(Level::Lv3)).map(|h| h.1 / w.beat);
    let Some(b) = whacked.filter(|&b| b > 2.05 && w.gone.is_none()) else {
        return;
    };
    let at = polar(w.at, w.roll - 0.77 * PI, 1.12 * w.size);
    let k = w.size * pop(seg(b, 2.05, 2.4));
    let mut t = Tool::new(Place::facing(up(at, MID + 0.35), w.roll).scaled(k, k));
    flower(&mut t, (0.0, 0.0), 1.6);
    fx.tool(t);
}

/// The bear that was in the bath: a flowered cap over its ears. Its feet are on the sill, `lean` tips its head.
fn bear(t: &mut Tool, x: f64, lean: f64) {
    t.oval((x, 1.05), 1.3, 1.35, FUR);
    t.oval((x, 0.9), 0.78, 0.92, SNOUT);
    let c = (x + 0.4 * lean, 2.8);
    t.dot(c, 1.18, FUR);
    t.oval((c.0, c.1 - 0.42), 0.58, 0.42, SNOUT);
    t.oval((c.0, c.1 - 0.24), 0.24, 0.16, INK).flat();
    t.taper(
        &curve((c.0 - 0.25, c.1 - 0.62), (c.0, c.1 - 0.48), (c.0 + 0.25, c.1 - 0.62), 5),
        0.05,
        0.05,
        INK,
    )
    .flat();
    // the cap: two bumps where its ears are, a frill, four flowers
    for dx in [-0.72, 0.72] {
        t.dot((c.0 + dx, c.1 + 1.02), 0.4, WHITE);
    }
    let dome = smooth(&[(-1.2, 0.42), (-1.0, 1.05), (0.0, 1.45), (1.0, 1.05), (1.2, 0.42)], 6);
    t.slab(&dome.iter().map(|p| (c.0 + p.0, c.1 + p.1)).collect::<Vec<_>>(), WHITE);
    for i in 0..6 {
        t.dot((c.0 - 1.1 + 0.44 * f64::from(i), c.1 + 0.46), 0.25, STEAM);
    }
    for (dx, dy) in [(-0.72, 0.95), (0.0, 1.12), (0.72, 0.95)] {
        flower(t, (c.0 + dx, c.1 + dy), 1.0);
    }
}

/// The bath brush in the bear's paw: the paw at the origin, the brush up from there.
fn bath_brush(t: &mut Tool) {
    t.taper(&[(0.0, -0.3), (0.0, 1.7)], 0.24, 0.24, INK).flat();
    t.bar(-0.55, 1.45, 0.85, 3.05, INK).flat();
    t.taper(&[(0.0, -0.3), (0.0, 1.7)], 0.15, 0.15, BRUSH);
    for i in 0..5 {
        let y = 1.68 + 0.29 * f64::from(i);
        t.taper(&[(-0.44, y), (0.0, y)], 0.12, 0.12, CREAM);
    }
    t.bar(-0.06, 1.55, 0.74, 2.95, BRUSH);
    t.dot((0.0, 0.0), 0.42, FUR);
}

/// WRONG DOOR: you run for a green door, and behind it is a wall; it turns round, and behind the red one somebody is in the
/// bath. And behind both is nothing.
fn wrong_door(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let f = face(s);
    let c = f.at;
    let d = s.dir();
    blows_it_off(fx, s, -3.0);
    // (a ball that goes at the second blow: the bear has struck it)
    let late = s
        .blows
        .iter()
        .find(|b| Some(b.ball) == f.ball && b.slot == 4 && b.popped && !f.never);
    let end = (c.0, c.1 + 0.5);
    let at = rolls(s, -3.0, -1.7, (end.0, end.1 - 2.0));
    let sill = (at.0, at.1 + 2.0);
    let turn = 1.8 * at.0;
    // its leaf: open on the wall, shut; round it goes; open on the bear, slam
    let slams = if f.never {
        1.5
    } else if late.is_some() {
        3.0
    } else {
        2.4
    };
    let soft = f.never || late.is_some();
    let wall = pop(s.on(-0.3, -0.1)).min(1.1) * (1.0 - ei(s.on(0.5, 0.68)));
    let shut = if soft {
        eio(s.on(slams, slams + 0.45))
    } else {
        ei(s.on(slams, slams + 0.1))
    };
    let bath = pop(s.on(0.98, 1.16)) * (1.0 - shut);
    let spin = eio(s.on(0.68, 0.98));
    let wide = cos(PI * spin);
    let red = spin > 0.5;
    let fall = ei(s.on(3.0, 3.22));
    let slam = if soft { 0.0 } else { ring(s.since(2.5), 3.0, 0.3) };
    let shake = 0.05 * ring(s.age, 3.0, 0.35) + 0.04 * slam + 0.06 * ring(s.since(-1.7), 1.5, 0.35);
    let falls = !soft;
    let sy = if falls {
        lerp(1.0, 0.46, fall) + 0.08 * bump(s.on(3.22, 3.4))
    } else {
        1.0
    };
    let place =
        |h: f64| Place::facing(up(sill, h), d * shake).scaled(if wide.abs() < 0.07 { 0.07 } else { wide.abs() }, sy);
    let behind = if red { Behind::Bath } else { Behind::Wall };
    let grow = pop(s.on(-4.1, -3.8)).max(0.05);
    let stands = |fx: &mut Fx, build: &dyn Fn(&mut Tool)| {
        let mut t = Tool::new(place(LOW).scaled(grow, grow));
        build(&mut t);
        fx.tool(t);
    };
    let seen = red && bath > 0.02;
    // the bear leans out, looks, lifts its brush, and brings it down
    let looks = if f.never { eo(s.on(1.1, 1.3)) } else { 0.0 };
    let raise = if f.never { 0.0 } else { eo(s.on(1.6, 1.82)) };
    let hit = ei(s.on(1.86, 2.0)) - 0.85 * eio(s.on(2.1, 2.3));
    stands(fx, &|t| {
        doorway(t, behind);
        if seen {
            bear(t, 0.0, 0.25 * looks * sin(PI * 2.0 * s.on(1.1, 1.5)));
        }
    });
    if seen {
        let head = place(LOW).point((0.0, 2.98));
        let (look, wide) = if f.never {
            ((sin(PI * 2.0 * s.on(1.1, 1.5)), -0.8), 1.0)
        } else if late.is_some() && s.b > 2.3 {
            ((1.0, 0.5), 1.1)
        } else {
            ((0.0, -1.0), 1.15)
        };
        let e = Eyes {
            wide,
            open: if s.b > 1.6 && s.b < 2.3 { 0.65 } else { 1.0 },
            ..Eyes::to(look, FUR_LO)
        };
        e.draw(fx, up(head, LOW), 0.95, 0.0);
    }
    let col = if red { RED } else { GREEN };
    stands(fx, &|t| {
        door_frame(t, turn);
        leaf(t, if red { bath } else { wall }, col);
    });
    if seen {
        // steam rolls out at both sides
        for i in 0..6u64 {
            let u = (0.75 * s.t + i as f64 / 6.0).fract();
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let from = if s.b < 1.3 { 0.6 * bath } else { bath };
            let p = place(LOW).point((side * (1.35 + 0.7 * u), 0.5 + 0.7 * i as f64 + 1.1 * u));
            fx.puff(up(p, LOW + 0.2), 0.85 * from, STEAM, 0.15 + 0.85 * u, s.seed + 30 + i);
        }
        if !f.never {
            // up at its side; and down on your head
            let out = eo(s.on(1.12, 1.35)) * (1.0 - shut);
            let rest = 0.3 - 0.55 * raise;
            let looks_at = if late.is_some() { eo(s.on(2.25, 2.5)) } else { 0.0 };
            let a = lerp(lerp(rest, -2.42, hit), -0.05, looks_at);
            let paw = (lerp(lerp(0.7, 1.7, out), 2.05, raise), lerp(1.25, 2.6, raise));
            let paw = (lerp(paw.0, 1.75, looks_at), lerp(paw.1, 1.4, looks_at));
            let p = place(LOW).point(paw);
            let sleeve = [place(LOW).point((0.95, 1.7)), p];
            fx.pipe(MID + 0.5, &sleeve.map(|q| (q, 0.36 * out)), FUR, 0.0);
            let mut t = Tool::new(Place::facing(up(p, MID + 0.6), a).scaled(out, out));
            bath_brush(&mut t);
            fx.tool(t);
        }
    }
    if falls {
        // (where its head comes down, off to both sides)
        for x in [-2.3, 2.3] {
            let p = (sill.0 + x, sill.1 - 1.6);
            fx.dust(p, 1.1, lived(s.since(3.2), 0.4), s.seed + 13);
        }
    }
    // you: you see it, you go back a few steps, and you run
    let Some(ball) = f.ball.filter(|_| f.there) else { return };
    let back = 2.3 * (eo(s.on(-1.0, -0.72)) - ei(s.on(-0.42, -0.02)));
    let run = s.on(-0.42, -0.02);
    fx.pose(
        ball,
        Pose {
            off: (0.0, back + 0.12 * eo(s.on(0.5, 0.8))),
            squash: if run > 0.0 && s.b < 0.0 { 0.2 * run } else { 0.0 },
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    for i in 0..3u64 {
        let age = s.since(-0.42 + 0.1 * i as f64);
        let p = (c.0 + 0.7 * (i as f64 - 1.0), c.1 + 3.3 - 0.6 * i as f64);
        fx.puff(up(p, 0.6), 0.6, SMOKE, lived(age, 0.4), s.seed + 50 + i);
    }
    let (look, open, wide) = match s.b {
        b if b < -1.9 => return,
        b if b < -0.02 => ((0.0, 0.9), 1.0, 1.1),
        b if b < 0.6 => return,
        b if b < 1.05 => ((0.0, -0.2), 0.6, 1.0),
        b if b < 2.0 => ((0.0, 1.0), 1.0, 1.25),
        b if b < 2.55 => return,
        b if b < 3.05 => ((0.0, 0.0), 0.6, 1.0),
        b if b < 3.3 => ((0.0, 1.0), 1.0, 1.0),
        b if b < 3.45 => ((-1.0, 0.8), 1.0, 1.1),
        b if b < 3.6 => ((1.0, 0.8), 1.0, 1.1),
        _ => ((0.0, 0.0), 1.0, 1.25),
    };
    let e = Eyes {
        open,
        wide,
        ..Eyes::to(look, lid(f.glass))
    };
    e.draw(fx, up((c.0, c.1 + back), MID + 0.2), 1.0, 0.0);
}

/// Wet paw prints that lead away from where the door stood.
fn wet_paws(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let a = seg(s.b, 3.05, 3.3);
    if a <= 0.0 {
        return;
    }
    let d = s.dir();
    let mut pen = fx.paper();
    for i in 0..4 {
        let u = f64::from(i);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let p = (b.at.0 + d * (1.9 + 0.95 * u), b.at.1 - 1.6 - 0.35 * u + 0.45 * side);
        pen.oval(p, 0.42, 0.34, 0.0, TILE, 0.55 * a);
        for k in 0..4 {
            let q = polar(p, d.min(0.0) * PI + (f64::from(k) - 1.5) * 0.55 - 0.3 * d, 0.6);
            pen.disc(q, 0.13, TILE, 0.55 * a);
        }
    }
}

// ---- full house

/// The curtain and its folds, the hall behind it, the boards of the stage.
const PLUSH: Col = hex(0xd8203c);
const PLUSH_LO: Col = hex(0x8c0f2c);
const DARK: Col = hex(0x35122a);
const BOARDS: Col = hex(0x9a5a30);
const BOARDS_LO: Col = hex(0x54301c);
/// The giant page, a shade warmer than cream: it is very big.
const LEAF_HI: Col = hex(0xf2e2bf);
const LEAF_LO: Col = hex(0xcdb692);

/// Whether the blow `b` is the page's own, and not what a blow of it leads to later.
fn struck(b: &Blow) -> bool {
    b.kind == HitKind::Own
}

/// The theatre round everybody it is for: the middle of its opening's foot, half as wide as the opening is, how high it is.
#[derive(Clone, Copy)]
struct Stage {
    foot: P,
    w: f64,
    h: f64,
}

/// How much wider than its opening the arch is at each side, and how much higher.
const WING: f64 = 1.5;
const CROWN: f64 = 1.5;

impl Stage {
    /// Round all of them that stand on the other side, or round the bare page the wave goes to.
    fn round(s: &Strike) -> Stage {
        let all: Vec<P> = (s.blows.iter().filter(|b| struck(b)).map(|b| b.at))
            .chain(s.foes.iter().map(|f| f.at))
            .collect();
        let all = if all.is_empty() { vec![s.to] } else { all };
        let far = |f: fn(f64, f64) -> f64, by: fn(&P) -> f64| all.iter().map(by).fold(by(&all[0]), f);
        let (x0, x1) = (far(f64::min, |p| p.0), far(f64::max, |p| p.0));
        let (y0, y1) = (far(f64::min, |p| p.1), far(f64::max, |p| p.1));
        Stage {
            foot: ((x0 + x1) / 2.0, y1 + 2.3),
            w: (0.5 * (x1 - x0) + 2.1).clamp(2.9, 6.5),
            h: y1 - y0 + 5.2,
        }
    }

    /// The line the giant page is hinged on: the arch's edge on the shooter's side.
    fn spine(&self, d: f64) -> f64 {
        self.foot.0 - d * (self.w + WING)
    }
}

/// The arch: two curtains, a valance with a gold hem, a gold top; its foot line at the origin of its page. `lean` (0 to 1)
/// tips its head toward us.
fn arch(t: &mut Tool, st: &Stage, lean: f64) {
    let (w, h) = (st.w, st.h);
    let full = h + CROWN;
    let to = |x: f64, y: f64| {
        let k = 1.0 + 0.42 * lean * y / full;
        (x * k, y * (1.0 + 0.14 * lean))
    };
    let all = |pts: &[P]| -> Vec<P> { pts.iter().map(|p| to(p.0, p.1)).collect() };
    let out = w + WING;
    // the whole of it in one line: a gate of card
    let gate = [
        (-out, -0.3),
        (-out, full),
        (out, full),
        (out, -0.3),
        (w, -0.3),
        (w, h),
        (-w, h),
        (-w, -0.3),
    ];
    t.slab(&all(&grown(&gate, 0.26)), INK).flat();
    t.slab(&all(&grown(&gate, 0.16)), CREAM).flat();
    for x in [-1.0, 1.0] {
        // a curtain, drawn aside and tied
        let tie = 0.36 * h;
        let inner = smooth(
            &[
                (w - 1.35, h),
                (w - 0.95, 0.72 * h),
                (w + 0.35, tie),
                (w + 0.05, 0.16 * h),
                (w - 0.25, 0.0),
            ],
            5,
        );
        let mut pts: Vec<P> = inner.iter().map(|p| (x * p.0, p.1)).collect();
        pts.extend([(x * (out - 0.1), 0.0), (x * (out - 0.1), h)]);
        t.slab(&all(&grown(&pts, 0.12)), INK).flat();
        t.slab(&all(&pts), PLUSH);
        for (top, mid, foot) in [(-0.7, 0.62, 0.2), (0.0, 0.85, 0.65), (0.75, 1.08, 1.1)] {
            let fold = [(x * (w + top), 0.96 * h), (x * (w + mid), tie), (x * (w + foot), 0.05)];
            t.taper(&all(&smooth(&fold, 6)), 0.13, 0.13, PLUSH_LO).flat();
        }
        t.taper(
            &all(&[(x * (w + 0.25), tie), (x * (out - 0.1), tie + 0.2)]),
            0.22,
            0.22,
            INK,
        )
        .flat();
        t.taper(
            &all(&[(x * (w + 0.25), tie), (x * (out - 0.1), tie + 0.2)]),
            0.14,
            0.14,
            GOLD,
        );
    }
    // the valance: swags along the top, each with its hem
    let n = (2.0 * out / 1.7).round().max(3.0) as i32;
    let wide = 2.0 * out / f64::from(n);
    for (r, col) in [(0.14f64, INK), (0.0, GOLD), (-0.22, PLUSH)] {
        for i in 0..n {
            let x = -out + wide * (f64::from(i) + 0.5);
            let pts: Vec<P> = (0..=10)
                .map(|k| PI * (1.0 + f64::from(k) / 10.0))
                .map(|a| {
                    (
                        x + (0.5 * wide + 0.04 + r.min(0.05)) * cos(a),
                        h + 0.35 + (0.95 + r) * sin(a),
                    )
                })
                .collect();
            let t = t.slab(&all(&pts), col);
            if col != PLUSH {
                t.flat();
            }
        }
    }
    t.slab(
        &all(&[
            (-out - 0.2, h + 0.3),
            (out + 0.2, h + 0.3),
            (out + 0.2, full + 0.2),
            (-out - 0.2, full + 0.2),
        ]),
        INK,
    )
    .flat();
    t.slab(
        &all(&[
            (-out - 0.1, h + 0.4),
            (out + 0.1, h + 0.4),
            (out + 0.1, full + 0.1),
            (-out - 0.1, full + 0.1),
        ]),
        GOLD,
    );
    let c = to(0.0, full + 0.1);
    t.dot(c, 0.95, INK).flat().dot(c, 0.83, GOLD).dot(c, 0.42, PLUSH);
}

/// The boards of the stage and the dark over them, painted on the page: they come out from the arch's foot up by `u`.
fn boards(fx: &mut Fx, st: &Stage, u: f64) {
    if u <= 0.0 {
        return;
    }
    let (x, y) = st.foot;
    let (w, h) = (st.w + 0.7, st.h * u);
    let mut pen = fx.paper();
    let bar = |a: f64, b: f64, c: f64, d: f64| [(x + a, y - b), (x + c, y - b), (x + c, y - d), (x + a, y - d)];
    pen.poly(&bar(-w, -0.2, w, h), BOARDS, 1.0);
    pen.poly(&bar(-w, 0.62 * h, w, h), DARK, 1.0);
    // (they run away from us, closer together at the back)
    let n = (1.6 * w) as i32;
    for i in 0..=n {
        let k = 2.0 * f64::from(i) / f64::from(n) - 1.0;
        pen.line(
            (x + 1.15 * k * w, y + 0.2),
            (x + 0.8 * k * w, y - 0.62 * h),
            0.13,
            BOARDS_LO,
            1.0,
        );
    }
    pen.line((x - w, y - 0.62 * h), (x + w, y - 0.62 * h), 0.2, INK, 1.0);
}

/// The giant page, hinged on the upright line `x0`, its free edge over `x1`, from `y0` down to `y1`; `lift` is how high
/// that edge is off the page (0 to 1). Whoever lies `under` it shows through as a bump.
fn giant_page(fx: &mut Fx, x0: f64, x1: f64, y0: f64, y1: f64, lift: f64, under: &[(P, f64)]) {
    let e = 0.9 * lift;
    let at = |u: f64, v: f64| {
        let (top, foot) = (y0 - e * u, y1 + e * u);
        (lerp(x0, x1, u), lerp(top, foot, v))
    };
    let plate = |u0: f64, v0: f64, u1: f64, v1: f64| [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)];
    let mut t = Tool::new(Place::page(MID + 1.0 + 1.6 * lift));
    let all = plate(0.0, 0.0, 1.0, 1.0);
    for i in 0..4 {
        t.taper(&[all[i], all[(i + 1) % 4]], 0.16, 0.16, INK).flat();
    }
    t.slab(&all, LEAF_HI).flat();
    // the shade in its fold, and where it bends over
    t.slab(&plate(0.0, 0.0, 0.08, 1.0), mix(LEAF_LO, INK, 0.45)).flat();
    t.slab(&plate(0.08, 0.0, 0.2, 1.0), LEAF_LO).flat();
    t.slab(&plate(0.94, 0.0, 1.0, 1.0), WHITE).flat();
    // its staves, and a few notes on them
    let rows = ((y1 - y0) / 3.6).round().max(2.0);
    for r in 0..rows as i32 {
        let v0 = (f64::from(r) + 0.28) / rows;
        let step = 0.11 / rows;
        for l in 0..5 {
            let v = v0 + step * f64::from(l);
            t.taper(&[at(0.06, v), at(0.96, v)], 0.045, 0.045, PRINT_HI).flat();
        }
        if (x1 - x0).abs() > 2.2 {
            for (i, u) in [0.3, 0.5, 0.68, 0.86].into_iter().enumerate() {
                let v = v0 + step * (1.0 + f64::from((r + 2 * i as i32) % 4));
                let c = at(u, v);
                t.taper(&[(c.0 + 0.3, c.1), (c.0 + 0.3, c.1 - 1.3)], 0.07, 0.07, PRINT)
                    .flat();
                t.slab(&oval_at(c, 0.4, 0.29), PRINT).flat();
            }
        }
    }
    for &(p, k) in under {
        t.dot(p, 1.22 * k, INK).flat().dot(p, 1.12 * k, LEAF_LO).flat();
        t.dot((p.0 - 0.1, p.1 - 0.12), 0.98 * k, LEAF_HI).flat();
        t.slab(&oval_at((p.0 - 0.4, p.1 - 0.45), 0.3 * k, 0.2 * k), WHITE)
            .flat();
    }
    // (it turns out of the light as it stands up)
    t.tint(INK, 0.06 + 0.24 * lift);
    fx.tool(t);
}

/// An oval's points round `c`.
fn oval_at(c: P, rx: f64, ry: f64) -> Vec<P> {
    (0..16)
        .map(|i| f64::from(i) * TAU / 16.0)
        .map(|a| (c.0 + rx * cos(a), c.1 + ry * sin(a)))
        .collect()
}

/// A paper spring from `foot` up to `head`: a strip folded to and fro.
fn paper_spring(fx: &mut Fx, foot: P, head: P) {
    const FOLDS: i32 = 6;
    let way = angle(foot, head);
    let long = dist(foot, head);
    let pts: Vec<P> = (0..=FOLDS)
        .map(|i| {
            let side = if i % 2 == 0 { -0.42 } else { 0.42 };
            off(foot, way, long * f64::from(i) / f64::from(FOLDS), side)
        })
        .collect();
    let mut t = Tool::new(Place::page(LOW + 0.1));
    t.taper(&pts, 0.24, 0.24, INK).flat();
    for (i, q) in pts.windows(2).enumerate() {
        t.taper(q, 0.15, 0.15, if i % 2 == 0 { CREAM } else { CREAM_LO }).flat();
    }
    fx.tool(t);
}

/// When the page is open again, and when they are themselves again.
const OPENS: f64 = 1.5;
const ROUND: f64 = 3.72;

/// FULL HOUSE: the enemies' half is a pop-up book, and they are on its stage. They bow; and somebody turns the page.
fn full_house(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let d = s.dir();
    let st = Stage::round(s);
    // the shooter plays for it: a jolt on each beat, and a deep breath before the page
    let beat = fade(s.since(s.b.floor()), 0.3) * if s.b < -0.5 { 1.0 } else { 0.0 };
    let breath = s.on(-1.0, -0.6) * (1.0 - s.on(-0.5, -0.4));
    fx.pose(
        s.who,
        Pose {
            squash: 0.16 * beat - 0.2 * fade(s.since(-0.5), 0.4),
            way: if s.b < -0.5 { PI / 2.0 } else { 0.0 },
            size: 1.0 + 0.14 * breath,
            ..Pose::REST
        },
    );
    fx.dim(0.35 * s.on(-3.0, -2.0) * (1.0 - s.on(1.0, 2.5)));
    // the book opens: the arch stands up, the stage comes out of its foot
    let rise = pop(s.on(-4.0, -3.55));
    boards(fx, &st, eo(s.on(-3.0, -2.6)));
    let creak = s.on(2.7, 3.0);
    let fall = s.on(3.0, 3.25);
    let lean = 0.1 * creak * (1.0 - fall) + bump(fall);
    let slam = ring(s.since(3.25), 2.0, 0.3);
    // (it never stands quite straight again)
    let askew = 0.035 * d * seg(s.b, 3.15, 3.25) + 0.012 * slam;
    let place = Place::facing(up(st.foot, LOW - 0.05), askew).scaled(1.0, rise.max(0.02));
    let mut t = Tool::new(place);
    arch(&mut t, &st, lean);
    fx.tool(t);
    for (i, (x, y)) in [(-1.0, 0.1), (1.0, 0.1), (-1.0, 0.95), (1.0, 0.95)]
        .into_iter()
        .enumerate()
    {
        let p = (st.foot.0 + x * (st.w + WING), st.foot.1 - y * (st.h + CROWN));
        fx.dust(p, 2.0, lived(s.since(3.22), 0.42), s.seed + i as u64);
    }
    // you all
    for (i, foe) in s.foes.iter().enumerate() {
        let hit = s.blows.iter().find(|b| b.ball == foe.ball && struck(b));
        actor(fx, s, foe.ball, foe.at, hit, i);
    }
    // the giant page: it rises on the shooter's side, comes over at the time of the blows, and opens again
    let x0 = st.spine(d);
    let wide = 2.0 * (st.w + WING) + 0.3;
    let (y0, y1) = (st.foot.1 - st.h - CROWN - 0.3, st.foot.1 + 0.6);
    let mut keys = vec![(-0.45, -1.7)];
    for b in s.blows.iter().filter(|b| struck(b)) {
        let at = ((b.at.0 - x0) * d - 0.75).max(keys[keys.len() - 1].1 + 0.1);
        keys.push((0.5 * b.slot as f64, at));
    }
    let shut = keys[keys.len() - 1].0.max(0.0) + 0.42;
    keys.push((shut, wide));
    let reach = |b: f64| {
        let k = keys.partition_point(|key| key.0 <= b);
        match (k.checked_sub(1).map(|i| keys[i]), keys.get(k)) {
            (Some(p), Some(q)) => lerp(p.1, q.1, seg(b, p.0, q.0)),
            (Some(p), None) => p.1,
            (None, _) => keys[0].1,
        }
    };
    let grows = eo(s.on(-1.0, -0.6));
    let opens = 0.35 * eio(s.on(OPENS, 2.12)) + 0.65 * s.on(OPENS, 2.12);
    let sinks = ei(s.on(2.12, 2.45));
    if grows > 0.0 && sinks < 1.0 {
        let x = lerp(reach(s.b), -1.7, opens);
        let tall = grows * (1.0 - sinks);
        let lift = 1.0 - (x / wide).max(0.0) * (x / wide).max(0.0);
        // (whoever lies under it already shows through, and jumps at every blow it gets there)
        let mut under: Vec<(P, f64)> = Vec::new();
        for foe in s.foes.iter().filter(|f| opens < 0.02 && (f.at.0 - x0) * d + 0.5 < x) {
            let ages = s
                .blows
                .iter()
                .filter(|b| b.ball == foe.ball && b.landed() && !b.shielded);
            if let Some(age) = ages.map(|b| b.now).reduce(f64::min) {
                under.push((foe.at, 1.0 + 0.4 * fade(age, 0.25)));
            }
        }
        giant_page(fx, x0, x0 + d * x, lerp(y1, y0, tall), y1, lift, &under);
    }
    fx.dust(
        (x0 + d * wide, 0.5 * (y0 + y1)),
        3.0,
        lived(s.since(shut), 0.45),
        s.seed + 40,
    );
}

/// One of them on the stage: found by the lamp, it bows; and when the book is opened again it is a paper figure on a paper
/// spring, the second one upside down.
fn actor(fx: &mut Fx, s: &Strike, ball: usize, at: P, hit: Option<&Blow>, i: usize) {
    let d = s.dir();
    // the lamp comes in from the side and finds it
    let found = eo(s.on(-2.5, -2.0));
    let lamp = (
        at.0 + (1.0 - found) * 4.0 * if i % 2 == 0 { -1.0 } else { 1.0 },
        at.1 + 0.35,
    );
    let on = s.on(-2.5, -2.3) * (1.0 - s.on(-0.3, 0.0));
    fx.light().oval(lamp, 2.0, 1.75, 0.0, hex(0xffe9b0), 0.5 * on);
    fx.pool(lamp, 2.6, hex(0xffe9b0), 0.5 * on);
    if s.b < 0.0 {
        let bow = bump(s.on(-1.0, -0.12));
        let hop = 0.35 * bump(s.on(-2.0, -1.7));
        fx.pose(
            ball,
            Pose {
                off: (0.0, 0.45 * bow - hop),
                roll: -22.0 * d * bow,
                squash: -0.14 * bow,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        if s.b > -2.0 {
            happy(fx, (at.0, at.1 + 0.45 * bow - hop), -0.38 * d * bow);
        }
        return;
    }
    let Some(b) = hit else { return };
    if b.shielded || s.b < OPENS {
        return;
    }
    // up it springs as the page lets go of it, and bobs
    let from = 2.1;
    let up_ = pop(s.on(from, from + 0.3));
    let back = ei(s.on(ROUND, 3.98));
    let bob = 0.4 * ring(s.since(from + 0.3), 3.2, 1.6) + 0.1 * sin(7.0 * s.t + 2.0 * i as f64);
    let high = (1.45 + bob) * up_ * (1.0 - back);
    let swing = (0.16 * sin(5.0 * s.t + 1.9 * i as f64) + 0.2 * ring(s.since(from + 0.2), 2.0, 1.4)) * (1.0 - back);
    let over = if i % 3 == 1 || s.foes.len() == 1 { PI } else { 0.0 };
    let foot = (at.0, at.1 + 1.25);
    let head = (at.0 + 1.3 * sin(swing), at.1 - high + 0.35);
    if up_ > 0.0 && back < 1.0 {
        paper_spring(fx, foot, (head.0, head.1 + 1.1));
    }
    let gone = s.blows.iter().any(|o| o.ball == ball && o.popped && o.landed());
    let roll = swing + over * (1.0 - back);
    // (flat as it is, it spins on its spring at first, and one sees its bare back)
    let spin = cos(PI * 4.0 * eo(s.on(from, from + 0.55)));
    let front = spin > 0.0;
    let place = Place::facing(up(head, MID + 0.1), roll).scaled(spin.abs().max(0.12), 1.0);
    let mut t = Tool::new(place);
    let card = |r: f64| oval_at((0.0, 0.0), r, r);
    if gone {
        // a hole where it was
        let cut = |r: f64, hole: f64| holed(&card(r), (0.0, 0.0), hole);
        t.slab(&cut(1.52, 0.96), INK)
            .flat()
            .slab(&cut(1.42, 1.04), CREAM)
            .flat();
        fx.tool(t);
        return;
    }
    // the ball is away while its figure is here
    let round = s.on(ROUND, 3.98);
    fx.pose(
        ball,
        Pose {
            size: if back > 0.5 { 0.3 + 0.7 * pop(round) } else { 0.02 },
            ..Pose::REST
        },
    );
    if back > 0.5 {
        return;
    }
    t.slab(&card(1.48), INK).flat().slab(&card(1.38), CREAM).flat();
    if front {
        t.slab(&card(1.1), mix(b.glass, INK, 0.3))
            .flat()
            .slab(&card(1.0), b.glass)
            .flat();
    }
    fx.tool(t);
    if spin < 0.94 {
        return;
    }
    let of = |y: f64| up(place.point((0.0, y)), MID + 0.1);
    fx.instrument(1 - s.side, of(-0.3), 0.95, roll);
    let e = Eyes::to((0.0, if s.b < 3.0 { 0.0 } else { 0.9 }), lid(b.glass));
    e.draw(fx, of(0.42), 0.72, roll);
}

/// What the book leaves: the crease its page was folded on, and the slits its figures stood in.
fn creased(fx: &mut Fx, s: &Strike) {
    let st = Stage::round(s);
    let x = st.spine(s.dir());
    let a = seg(s.b, 2.4, 3.0);
    let mut pen = fx.paper();
    pen.line(
        (x, st.foot.1 - st.h - CROWN),
        (x, st.foot.1 + 0.6),
        0.16,
        CREAM,
        0.7 * a,
    );
    pen.line(
        (x + 0.14, st.foot.1 - st.h - CROWN),
        (x + 0.14, st.foot.1 + 0.6),
        0.1,
        INK,
        0.5 * a,
    );
    for b in s.blows.iter().filter(|b| struck(b)) {
        pen.line(
            (b.at.0 - 1.3, b.at.1 + 2.0),
            (b.at.0 + 1.3, b.at.1 + 2.0),
            0.2,
            INK,
            0.7 * a,
        );
        pen.line(
            (b.at.0 - 1.3, b.at.1 + 2.14),
            (b.at.0 + 1.3, b.at.1 + 2.14),
            0.1,
            CREAM,
            0.8 * a,
        );
    }
}
