//! CIMBASSO's show ([`Show`]): its four attacks as Bar Fight's page draws them. It was made for the opera's pit, so all it
//! throws is scenery: painted boards, a pane, a door, a stage; and none of it holds what it promises.
//!
//! - Ordinary, Face in the hole (homing, makes cover): a painted seaside board rolls up, loses its prop and falls flat over
//!   the enemy, whose ball is the face in its hole. Three endings: a diva who bows for roses, till one comes in its pot; a
//!   peacock the enemy hops after to be it, whose fans drop off, and it was a chicken; a big swaddled baby, blissful with its
//!   dummy, until somebody pulls it out.
//! - LV2, MIND THE GLASS (giant): two notes in flat caps carry a pane past on tiptoe. One of them sees the enemy and politely
//!   lifts his cap: with the hand that held the pane. He puts it on again, with the hand that holds the frame. They tiptoe off.
//! - LV3, WRONG DOOR (2 shots): the enemy runs for a green door, and behind it is a wall; behind the red one is a bear in a
//!   shower cap, with a brush. Then the door falls over, and there is nothing behind it at all.
//! - LOW, FULL HOUSE (wave): a pop-up book opens under the enemies, a theatre stands up in it, they bow in the light, and
//!   somebody shuts the book. When it is opened again they are paper figures on springs; and the arch comes down on them.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, SMOKE, Show, Strike, Tool, WHITE, Wants,
    hex, mix, up,
};

use super::parts::{CREAM, CREAM_LO, Eyes};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(face_in_the_hole).hit(FLAT).keeps(souvenirs),
    lv2: Act::new(mind_the_glass)
        .marks(swept_up)
        .hit(PANE)
        .camera(Wants::Foes(3.2), -2.5, -0.5)
        .cold()
        .keeps(souvenirs),
    lv3: Act::new(wrong_door).marks(wet_paws).cold().keeps(souvenirs),
    low: Act::new(full_house)
        .marks(creased)
        .hit(CLAP)
        .camera(Wants::Foes(4.3), -2.75, -0.5)
        .keeps(souvenirs),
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
        t.oval(c, r + 0.24, r + 0.24, INK).flat();
    }
    let low: Vec<P> = grown(&pts, 0.16).iter().map(|&(x, y)| (x, y - 0.17)).collect();
    t.slab(&low, WOOD_LO).flat();
    t.slab(&grown(&pts, 0.15), CREAM).flat();
    for (c, r) in curls() {
        t.oval(c, r + 0.15, r + 0.15, CREAM).flat();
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
        t.oval(c, r, r, HAIR);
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
    t.oval((0.0, y + 0.42), 0.14, 0.14, GOWN_LO).flat();
    for i in 0..7 {
        let a = PI * (1.17 + 0.66 * f64::from(i) / 6.0);
        t.oval(polar((0.0, 0.0), a, 1.42), 0.21, 0.21, WHITE);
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

/// The baby's linen and its shade, its ribbon, its bonnet, its curl; the dummy, and what is behind its shield; its gums.
const LINEN: Col = hex(0xffffff);
const LINEN_LO: Col = hex(0xc4d2ee);
const RIBBON: Col = hex(0x2a78f0);
const SKY: Col = hex(0x74c6ff);
const SKY_LO: Col = hex(0x3a86d8);
const CURL: Col = hex(0xffc62e);
const DUMMY: Col = hex(0xf02a3c);
const TEAT: Col = hex(0xf0b070);
const MAW: Col = hex(0x5a1230);
const GUMS: Col = hex(0xff7a90);
const TEARS: Col = hex(0x3fb4ff);

/// How far the baby's foot is below the hole.
const EGG: f64 = 4.05;

/// The baby, a fat white egg tied up in ribbon, with a frilly bonnet round the hole. It has no arms: they are in there.
fn baby(t: &mut Tool) {
    let egg = both(&smooth(
        &[
            (0.0, -0.6),
            (1.45, -0.85),
            (2.4, -1.75),
            (2.62, -2.7),
            (1.95, -3.6),
            (0.0, -4.0),
        ],
        6,
    ));
    let (cap, big) = ((0.0, 0.3), 1.95);
    let round = |t: &mut Tool, c: P, r: f64, col: Col| {
        // (a slab, not a ball: it is a board, and must turn as one)
        t.slab(&oval_at(c, r, r), col);
    };
    let frill = || (0..12).map(|i| polar((0.0, 0.0), f64::from(i) * TAU / 12.0, 1.46));
    // all of it in one outline
    t.slab(&grown(&egg, 0.24), INK).flat();
    round(t, cap, big + 0.24, INK);
    t.flat();
    let low: Vec<P> = grown(&egg, 0.16).iter().map(|&(x, y)| (x, y - 0.17)).collect();
    t.slab(&low, WOOD_LO).flat();
    t.slab(&grown(&egg, 0.15), CREAM).flat();
    round(t, cap, big + 0.15, CREAM);
    t.flat();
    t.slab(&egg, LINEN);
    // the shade at its foot; the ribbon, from its shoulders to its hips, and a bow in the middle
    let mut shade = smooth(
        &[(-2.56, -2.62), (-1.95, -3.6), (0.0, -4.0), (1.95, -3.6), (2.56, -2.62)],
        6,
    );
    shade.extend(smooth(
        &[(2.56, -2.62), (1.7, -3.25), (0.0, -3.5), (-1.7, -3.25), (-2.56, -2.62)],
        6,
    ));
    t.slab(&shade, LINEN_LO).flat();
    for x in [-1.0, 1.0] {
        let band = curve((-2.0 * x, -1.25), (0.1 * x, -2.55), (2.3 * x, -3.28), 9);
        t.taper(&band, 0.3, 0.3, INK)
            .flat()
            .taper(&band, 0.2, 0.2, RIBBON)
            .flat();
    }
    // the bonnet: a dome behind, and its frill all round the face
    round(t, cap, big, SKY);
    for (more, col) in [(0.12, SKY_LO), (0.0, LINEN)] {
        for p in frill() {
            round(t, p, 0.42 + more, col);
            t.flat();
        }
    }
    t.slab(&holed(&oval_at((0.0, 0.0), 1.3, 1.3), (0.0, 0.0), HOLE + 0.04), LINEN)
        .flat();
    for i in 0..12 {
        let a = (f64::from(i) + 0.5) * TAU / 12.0;
        t.taper(
            &[polar((0.0, 0.0), a, 1.2), polar((0.0, 0.0), a, 1.5)],
            0.05,
            0.05,
            SKY_LO,
        )
        .flat();
    }
    let knot = (0.0, -2.36);
    for x in [-1.0, 1.0] {
        let tail = [knot, (0.42 * x, -2.9), (0.55 * x, -3.45)];
        t.taper(&tail, 0.24, 0.32, INK)
            .flat()
            .taper(&tail, 0.14, 0.22, RIBBON)
            .flat();
        let bow = [knot, (1.05 * x, -1.76), (1.3 * x, -2.36), (1.05 * x, -2.92)];
        t.slab(&grown(&bow, 0.12), INK).flat().slab(&bow, RIBBON);
    }
    round(t, knot, 0.4, INK);
    t.flat();
    round(t, knot, 0.29, RIBBON);
}

/// The one curl it has, over its forehead: fat below, its tip rolled over.
fn curl(t: &mut Tool) {
    let line = smooth(
        &[
            (-0.1, 1.02),
            (-0.3, 1.3),
            (-0.08, 1.66),
            (0.34, 1.72),
            (0.5, 1.42),
            (0.3, 1.26),
        ],
        6,
    );
    t.taper(&line, 0.42, 0.15, INK).flat();
    t.taper(&line, 0.31, 0.06, CURL);
}

/// The dummy from its front, its shield round the origin and its ring hanging from it: `out` (0 to 1) of the mouth, and
/// then one sees its teat.
fn dummy(t: &mut Tool, turned: f64) {
    let (rx, ry) = (0.74 * (1.0 - 0.45 * turned), 0.46);
    if turned > 0.02 {
        let teat = [(0.0, 0.0), (0.95 * turned, 0.0)];
        t.taper(&teat, 0.3, 0.42, INK).flat().taper(&teat, 0.2, 0.32, TEAT);
    }
    let c = (-0.5 * turned, -0.46);
    let hoop: Vec<P> = (0..=18).map(|i| polar(c, f64::from(i) * TAU / 18.0, 0.46)).collect();
    t.oval((0.0, 0.0), rx + 0.13, ry + 0.13, INK).flat();
    t.oval((0.0, 0.0), rx, ry, DUMMY);
    t.taper(&hoop, 0.2, 0.2, INK)
        .flat()
        .taper(&hoop, 0.11, 0.11, YOLK)
        .flat();
    t.dot((-0.3 * turned, 0.0), 0.3, INK)
        .flat()
        .dot((-0.3 * turned, 0.0), 0.21, DUMMY);
    t.oval((-0.38 * (1.0 - turned), 0.2), 0.15, 0.09, WHITE).flat();
}

/// A mouth as wide as the face, and bawling: one tooth, a tongue that shakes.
fn bawls(t: &mut Tool, wide: f64, shake: f64) {
    let lip = |k: f64| -> Vec<P> {
        smooth(
            &[
                (-0.72, -0.1),
                (0.0, -0.02),
                (0.72, -0.1),
                (0.78, -0.45),
                (0.42, -0.86),
                (0.0, -0.94),
                (-0.42, -0.86),
                (-0.78, -0.45),
                (-0.72, -0.1),
            ],
            5,
        )
        .into_iter()
        .map(|(x, y)| (x * k * wide, -0.48 + (y + 0.48) * k * wide))
        .collect()
    };
    t.slab(&lip(1.12), INK).flat().slab(&lip(1.0), MAW).flat();
    t.oval((0.05 * shake, -0.68 * wide), 0.42 * wide, 0.2 * wide, GUMS)
        .flat();
    t.bar(-0.14, -0.26 * wide, 0.14, -0.06, WHITE).flat();
}

/// One jet of tears out of the eye at `eye` to the side `x`, `far` to its end: as a lawn sprinkler does it, whole at first and
/// then in drops.
fn weeps(fx: &mut Fx, s: &Strike, eye: P, x: f64, far: f64, u: f64, seed: u64) {
    let at = |v: f64| (eye.0 + x * far * v, eye.1 - 7.4 * v * (1.0 - v) + 2.3 * v * v);
    let whole = 0.56 * u;
    let line: Vec<P> = (0..=12).map(|i| at(whole * f64::from(i) / 12.0)).collect();
    let mut t = Tool::new(Place::page(MID + 0.5));
    t.taper(&line, 0.24, 0.42, INK).flat();
    t.taper(&line, 0.14, 0.32, TEARS).flat();
    t.taper(&line, 0.05, 0.13, WHITE).flat();
    for i in 0..5 {
        let v = whole + (1.0 - whole) * (f64::from(i) / 5.0 + 1.9 * s.t).fract();
        if v < u {
            let (p, r) = (at(v), 0.36 - 0.16 * v);
            t.dot(p, r + 0.09, INK)
                .flat()
                .dot(p, r, TEARS)
                .flat()
                .dot((p.0 - 0.05, p.1 - 0.06), 0.4 * r, WHITE)
                .flat();
        }
    }
    fx.tool(t);
    if u >= 1.0 {
        fx.soak(at(1.0), 0.9, TEARS, 0.5, seed);
    }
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
/// How far a board is turned to us as it stands beside you.
const SLIVER: f64 = 0.34;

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

/// The mat of the ball `ball` is not there in this frame: something lies over it. (One that is knocked away takes it along.)
fn no_mat(fx: &mut Fx, s: &Strike, ball: usize) {
    if !s.blows.iter().any(|b| b.ball == ball && b.knocked && b.landed()) {
        fx.no_mat(ball);
    }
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
        _ => the_big_baby(fx, s, &f),
    }
}

/// A board's way to its enemy and its fall: edge-on behind the shooter, along the notes, and over it, at the near side; its
/// prop is kicked away to where the wall is written; and down it comes. Half way it turns a little, so that one sees what is
/// painted on it: from then on it gives the board.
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
    let front = SLIVER * eo(s.on(-2.3, -1.95));
    let half = hinge.abs();
    let plank = |fx: &mut Fx, x: f64| {
        let grow = pop(s.on(-4.2, -3.85));
        // (behind the shooter at first: under the balls)
        let h = if s.b < -2.5 { LOW } else { MID + 0.2 };
        edge_on(
            fx,
            (at.0 + x, at.1 + foot),
            h,
            tall * grow.max(0.1),
            col,
            d * (teeter + brake),
            d,
            kicked < 0.0,
            turn,
        );
    };
    if s.b < FALL {
        plank(fx, -0.1 * d);
        if front <= 0.0 {
            return None;
        }
    }
    let u = ei(s.on(FALL, 0.0));
    let mut b = Board::flat((at.0 + half * d, at.1), foot, d);
    b.hinge = -half * d;
    b.open = lerp(front, 1.0, u);
    if u < 1.0 {
        b.h = MID + 0.2 + 2.6 * bump(0.5 + 0.5 * u);
    }
    // it bounces once where it fell
    b.roll = 0.02 * d * ring(s.age, 2.0, 0.35) + d * (teeter + brake) * (1.0 - u);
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

/// How big that pot is, and how far over the hole it comes to sit.
const POT_K: f64 = 0.96;
const POT_Y: f64 = 1.08;

/// The last rose, in its flowerpot: the pot's foot at the origin.
fn potted(t: &mut Tool) {
    let pot = [(-0.5, 0.0), (0.5, 0.0), (0.68, 0.85), (-0.68, 0.85)];
    t.taper(&[(0.0, 0.9), (0.1, 1.7)], 0.19, 0.19, INK).flat();
    t.taper(&[(0.0, 0.9), (0.1, 1.7)], 0.11, 0.11, LEAF);
    t.slab(&[(0.05, 1.2), (0.95, 1.7), (0.8, 1.15)], LEAF);
    t.slab(&grown(&pot, 0.12), INK)
        .flat()
        .bar(-0.92, 0.72, 0.92, 1.2, INK)
        .flat();
    t.slab(&pot, POT).bar(-0.82, 0.8, 0.82, 1.1, POT);
    let c = (0.1, 1.82);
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
        no_mat(fx, s, ball);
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
                .scaled(if pot { POT_K * d } else { d }, if pot { POT_K } else { 1.0 }),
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
        throw(fx, (c.0, c.1 - POT_Y), 3.0, 0.0, true);
    } else {
        // the pot sits where her tower of hair was
        let p = b.place().point((0.0, POT_Y));
        let mut t = Tool::new(Place::facing(up(p, MID + 0.1), b.roll - 0.1 * d).scaled(POT_K * d, POT_K));
        potted(&mut t);
        fx.tool(t);
        fx.chips(up(p, MID + 0.4), None, clonk, 0.7, 7, 5.0, hex(0x5a3420), s.seed + 21);
    }
}

/// One loose feather, `k` big, its bare quill at `at` of its page and the feather up from there, turned by `way`: a shaft, a
/// vane that is torn at its sides, an eye on its end.
fn feather(t: &mut Tool, at: P, way: f64, k: f64) {
    let to = |x: f64, y: f64| {
        let (c, s) = (cos(way), sin(way));
        (at.0 + k * (x * c + y * s), at.1 + k * (y * c - x * s))
    };
    let half = [
        (0.1, 1.0),
        (0.42, 1.25),
        (0.3, 1.5),
        (0.66, 1.8),
        (0.5, 2.05),
        (0.86, 2.4),
        (0.98, 3.0),
        (0.74, 3.6),
        (0.0, 3.95),
    ];
    let pts: Vec<P> = both(&half).into_iter().map(|(x, y)| to(x, y)).collect();
    let quill = curve(to(0.28, -0.1), to(0.0, 0.7), to(0.0, 1.6), 6);
    t.taper(&quill, 0.2 * k + 0.1, 0.2 * k + 0.1, INK).flat();
    t.slab(&grown(&pts, 0.22), INK).flat();
    t.slab(&grown(&pts, 0.12), CREAM).flat();
    t.slab(&pts, FAN);
    t.taper(&quill, 0.1 * k, 0.12 * k, CREAM).flat();
    t.taper(&[to(0.0, 1.5), to(0.0, 2.6)], 0.09 * k, 0.05 * k, CREAM).flat();
    let eye = to(0.0, 2.9);
    t.dot(eye, 0.68 * k, GOLD)
        .dot(eye, 0.45 * k, BLUE_HI)
        .flat()
        .dot(eye, 0.25 * k, NIGHT)
        .flat();
}

/// The fans of the peacock's tail: how far each is turned when the tail is open (radians, 0 straight up); and where it lies
/// when it has fallen, from the bird's foot, and how it is turned there.
const FANS: [(f64, P, f64); 6] = [
    (-1.7, (-2.0, -0.2), -2.35),
    (1.7, (2.0, -0.2), 2.35),
    (-1.02, (-1.7, -2.5), -1.95),
    (1.02, (1.7, -2.5), 1.95),
    (-0.34, (-2.4, -4.5), -1.15),
    (0.34, (2.4, -4.5), 1.15),
];
/// When they drop off, two at a time, and when its coat goes after them.
const DROP: [f64; 3] = [1.0, 1.5, 2.0];
const BARE_AT: f64 = 2.15;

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
    // without its coat it is cold
    let bare_at = if f.never { 1.22 } else { BARE_AT };
    let bare = s.b >= bare_at;
    b.roll += 0.025 * sin(50.0 * s.t) * bump(s.on(bare_at + 0.2, bare_at + 0.65));
    if s.b >= 0.0
        && let Some(ball) = f.ball
    {
        no_mat(fx, s, ball);
    }
    let place = b.place();
    // its tail: closed behind it, and open at once
    let open = if s.b < -0.16 { 0.0 } else { pop(seg(s.now, -0.07, 0.03)) };
    let foot = (hole.0, hole.1 + FOOT);
    // (where nobody is left, they do not wait so long)
    let drop = |i: usize| if f.never { 0.6 + 0.25 * i as f64 } else { DROP[i] };
    for (i, &(way, lies, turned)) in FANS.iter().enumerate().rev() {
        let shut = -2.0 - 0.05 * i as f64;
        let age = s.since(drop(i / 2));
        if age < 0.0 {
            // (the next ones tremble before they go)
            let nerves = if age > -0.4 * s.beat {
                0.05 * sin(55.0 * s.t)
            } else {
                0.0
            };
            let mut t = Tool::new(place);
            fan(
                &mut t,
                (0.0, -0.9),
                lerp(shut, way, open) + nerves,
                lerp(0.86, 1.0, open),
            );
            fx.tool(t);
        } else {
            // down it comes, swinging as a feather does, and lies there
            let u = seg(age / s.beat, 0.0, 0.75);
            let from = place.point(polar((0.0, -0.9), PI / 2.0 - way, 1.2));
            let to = (foot.0 + d * lies.0, foot.1 + lies.1);
            let swing = sin(PI * 2.0 * u) * (1.0 - u);
            let p = (lerp(from.0, to.0, eo(u)) + 0.5 * d * swing, lerp(from.1, to.1, eio(u)));
            let mut t = Tool::new(Place::facing(up(p, LOW + 0.1), 0.0).scaled(d, 1.0));
            feather(
                &mut t,
                (0.0, 0.0),
                lerp(way, turned, eio(u)) + 0.5 * swing,
                lerp(1.0, 0.62, eo(u)),
            );
            fx.tool(t);
        }
    }
    // the bird; and its coat goes after them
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
    // its coat, sliding down it; and the last one, from high up: past your eyes, to and fro; and it comes to lie where a
    // chicken without a coat needs it
    let slides = |fx: &mut Fx| {
        let u = seg(s.since(bare_at) / s.beat, 0.0, 0.3);
        if bare && u < 1.0 {
            let at = (hole.0, hole.1 + 4.4 * ei(u));
            let mut t = Tool::new(Place::facing(up(at, MID + 0.5), 0.0).scaled(1.0 + 0.2 * u, 1.0 - 0.9 * ei(u)));
            coat(&mut t, false);
            fx.tool(t);
        }
    };
    let v = seg(s.b, 2.6, 3.8);
    let side = 1.4 * sin(TAU * 1.3 * (v - 0.41)) * (1.0 - v);
    let last = (hole.0 + d * side, hole.1 + lerp(-4.2, 3.1, 0.5 * (v + eo(v))));
    // you: you see it go by, you hop after it, and you are in
    let Some(ball) = f.ball.filter(|_| f.there) else {
        slides(fx);
        return;
    };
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
        // where are they all going? down at yourself; at us; and there comes one more
        let to_last = ((last.0 - at.0) / 1.2, (at.1 - last.1) / 1.2);
        let (look, wide) = match s.b {
            b if b < 1.0 => ((0.0, 0.0), 1.0),
            b if b < 1.5 => ((-0.8 * d, 0.3), 1.0),
            b if b < 2.0 => ((0.8 * d, 0.3), 1.1),
            b if b < 2.3 => ((0.0, 0.9), 1.1),
            b if b < 2.55 => ((0.0, -1.0), 1.25),
            b if b < 2.8 => ((0.0, 0.0), 1.25),
            _ => (to_last, 1.1),
        };
        eyes(fx, (at.0, at.1), MID + 0.3, look, 1.0, wide);
        slides(fx);
        if v > 0.0 {
            let mut t = Tool::new(Place::facing(up(last, MID + 0.9), PI - 0.8 * d * side).scaled(d, 1.0));
            feather(&mut t, (0.0, -1.05), 0.0, 0.5);
            fx.tool(t);
        }
    }
}

/// The beats on which it sucks.
const SUCKS: [f64; 4] = [1.5, 1.75, 2.0, 2.25];

/// THE BIG BABY: that is you. A dummy, and you cannot help it; and when it is gone, you bawl.
fn the_big_baby(fx: &mut Fx, s: &Strike, f: &Face) {
    blows_it_off(fx, s, -2.5);
    let Some(mut b) = comes_down(fx, s, f, EGG, 2.3, -2.9, LINEN) else {
        return;
    };
    let d = s.dir();
    // (whoever is not there can't be made to cry: then the dummy is all of the joke, and stays)
    let alone = f.never || !f.there;
    let pulled = if alone { -1.0 } else { s.since(2.5) };
    let bawl = !alone && s.b >= 2.95;
    // out on the beat, and in again; by itself it takes its time
    let sucks = if alone && s.b >= 1.3 {
        bump((s.b - 1.3).rem_euclid(0.5) / 0.4)
    } else {
        SUCKS.iter().map(|&b| bump(s.on(b - 0.12, b + 0.12))).sum()
    };
    let sucks = if pulled >= 0.0 { 0.0 } else { sucks };
    let shake = sin(62.0 * s.t);
    b.roll += if bawl {
        0.025 * shake
    } else {
        0.05 * d * sin(PI * s.on(1.5, 2.5) * 2.0)
    };
    if s.b > -0.1
        && let Some(ball) = f.ball
    {
        no_mat(fx, s, ball);
    }
    let mut t = Tool::new(b.place());
    baby(&mut t);
    fx.tool(t);
    let place = b.place();
    let on = |h: f64| Place {
        at: (place.at.0, place.at.1, h),
        ..place
    };
    if s.b < 0.0 {
        let mut t = Tool::new(on(b.h));
        curl(&mut t);
        fx.tool(t);
        return;
    }
    let plop = fade(s.since(1.0), 0.25);
    if let Some(ball) = f.ball.filter(|_| f.there) {
        b.holds(
            fx,
            ball,
            Pose {
                squash: 0.16 * plop - 0.1 * sucks - 0.12 * fade(pulled.max(0.0), 0.2) * f64::from(pulled >= 0.0),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    let mut t = Tool::new(on(MID + 0.35));
    curl(&mut t);
    fx.tool(t);
    if f.there && s.b >= 0.5 {
        let face = on(MID + 0.3);
        let eyes = |fx: &mut Fx, look: P, open: f64, wide: f64| {
            let e = Eyes {
                open,
                wide,
                ..Eyes::to(look, lid(f.glass))
            };
            let p = face.point((0.0, 0.3));
            e.draw(fx, up(p, MID + 0.3), 1.0, b.roll);
        };
        if bawl {
            let mut t = Tool::new(face);
            for (r, col) in [(0.13, WHITE), (0.08, INK)] {
                for x in [-1.0, 1.0] {
                    // squeezed shut
                    let shut = [(0.64 * x, 0.76), (0.2 * x, 0.54), (0.64 * x, 0.32)];
                    t.taper(&shut, r, r, col).flat();
                }
            }
            bawls(&mut t, pop(s.on(2.92, 3.04)), shake);
            fx.tool(t);
            let u = seg(s.b, 2.92, 3.12) * (1.0 - seg(s.b, 3.9, 4.2));
            for (i, x) in [(0u64, -1.0), (1, 1.0)] {
                let far = 3.3 + 0.45 * sin(9.0 * s.t);
                weeps(fx, s, face.point((0.9 * x * d, 0.42)), x, far, u, s.seed + 60 + i);
            }
        } else {
            let doze = s.on(1.25, 2.2);
            match s.b {
                b if b < 1.0 => eyes(fx, (0.0, -0.4), 1.0, 1.05),
                b if b < 2.2 => eyes(fx, (0.0, -0.6 * (1.0 - doze)), lerp(1.0, 0.3, doze), 1.05),
                b if b < 2.5 => happy(fx, face.point((0.0, 0.14)), 0.0),
                _ => {
                    eyes(fx, (-0.6 * d, 0.2), 1.0, 1.3);
                    // its lip starts to shake
                    let y = -0.52 + 0.03 * shake;
                    let mut t = Tool::new(face);
                    let lip = curve((-0.34, y - 0.12), (0.0, y + 0.3), (0.34, y - 0.12), 7);
                    t.taper(&lip, 0.14, 0.14, WHITE)
                        .flat()
                        .taper(&lip, 0.08, 0.08, INK)
                        .flat();
                    fx.tool(t);
                }
            }
        }
    }
    // the dummy: here it comes, teat first; plop; and off it goes on a string
    let mouth = place.point(if alone { (0.0, 0.0) } else { (0.0, -0.5) });
    let k = if alone { 1.5 } else { 1.0 };
    let show = |fx: &mut Fx, at: P3, roll: f64, k: f64, turned: f64, way: f64| {
        let mut t = Tool::new(Place::facing(at, roll).scaled(way * k, k));
        dummy(&mut t, turned);
        fx.tool(t);
    };
    if s.b < 1.0 {
        if let Some((at, spin)) = thrown_at(s, mouth, 1.0) {
            show(fx, at, 0.4 * spin, k, 1.0, d);
        }
    } else if pulled < 0.0 {
        let far = if alone { 0.3 } else { 0.2 };
        let grow = 1.0 + 0.22 * plop + far * sucks;
        show(
            fx,
            up((mouth.0, mouth.1 + far * k * sucks), MID + 0.5),
            b.roll,
            k * grow,
            0.0,
            d,
        );
    } else {
        let u = ei(seg(pulled / s.beat, 0.0, 0.35));
        let p = along(mouth, (mouth.0 - 7.5 * d, mouth.1 - 4.9), u);
        if u < 1.0 {
            show(fx, up(p, MID + 0.8), 0.5 * d * u, k, eo(seg(u, 0.0, 0.1)), d);
        }
    }
    if !alone && s.b >= 2.25 {
        // (the string is there a moment before: tight)
        let u = ei(seg(pulled / s.beat, 0.0, 0.35));
        let far = (mouth.0 - 7.5 * d, mouth.1 - 4.9);
        let from = along(far, along(mouth, far, lerp(0.05, 1.0, u)), eo(s.on(2.25, 2.42)));
        if u < 1.0 {
            let mut t = Tool::new(Place::page(MID + 0.7));
            t.taper(&[far, from], 0.13, 0.13, INK)
                .flat()
                .taper(&[far, from], 0.06, 0.06, CREAM)
                .flat();
            fx.tool(t);
        }
    }
}

// ---- mind the glass

/// Glass, its light and its edge; the porters' black, their caps and the lids of their eyes.
const ICE: Col = hex(0x9fe0ff);
const GLASS: Col = hex(0xd8f4ff);
const PRINT: Col = hex(0x2c2644);
const PRINT_HI: Col = hex(0x5c5480);
const CAP: Col = hex(0xc8803c);
const CAP_LO: Col = hex(0x7a4426);

/// How wide and how high the pane is, half of it; how far to each side of its middle a porter stands, and how far under it.
const PANE_W: f64 = 2.05;
const PANE_H: f64 = 1.45;
const APART: f64 = PANE_W + 0.88;
const UNDER: f64 = PANE_H + 0.35;
/// How big the porters are.
const PORTER: f64 = 0.88;

/// Where a porter's cap is: on its head, in its hand over it (0 to 1: how high), or somewhere else.
#[derive(Clone, Copy, PartialEq)]
enum Cap {
    On,
    Lifted(f64),
    Off,
}

/// How a porter looks at things: where to (-1 to 1 to the right and up), how far its eyes are open and how big they are.
#[derive(Clone, Copy)]
struct Look(P, f64, f64);

/// A note off the page that carries things: a flat cap, two short legs, its stem and flag on its back.
#[derive(Clone, Copy)]
struct Porter {
    /// Where its feet stand.
    at: P,
    /// Which way the pane is from it: 1 or -1.
    way: f64,
    roll: f64,
    /// How far it stands on its toes, and how far it bends its knees.
    tip: f64,
    sag: f64,
    /// How far its hands are up over its head.
    reach: f64,
    cap: Cap,
    look: Look,
    k: f64,
}

/// A flat cap, its peak to `w`, tipped back by `tilt`: the middle of the head it sits on is at `c`.
fn cap(t: &mut Tool, c: P, w: f64, tilt: f64, k: f64) {
    let to = |x: f64, y: f64| {
        let (co, si) = (cos(tilt), sin(tilt));
        let v = y - 0.6;
        (c.0 + w * (x * co - v * si), c.1 + 0.6 + v * co + x * si)
    };
    let top = smooth(
        &[
            to(-0.86, 0.28),
            to(-0.8, 0.8),
            to(-0.1, 1.06),
            to(0.62, 0.82),
            to(0.8, 0.5),
        ],
        5,
    );
    t.slab(&grown(&top, 0.12), INK).flat();
    t.taper(&[to(0.3, 0.5), to(1.18, 0.46)], 0.22 * k, 0.19 * k, INK).flat();
    t.slab(&top, CAP);
    t.taper(&[to(0.3, 0.52), to(1.16, 0.46)], 0.12 * k, 0.1 * k, CAP_LO);
}

impl Porter {
    fn draw(&self, fx: &mut Fx, h: f64) {
        let k = self.k;
        let place = Place::facing(up(self.at, h), self.roll).scaled(k, k);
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
        let stem = [(sx, y), (sx, y + 1.95)];
        let flag = curve((sx, y + 1.85), (sx - 0.6 * w, y + 1.6), (sx - 0.5 * w, y + 0.8), 7);
        // both stubs on the pane; or one at its cap
        let lifted = if let Cap::Lifted(u) = self.cap { u } else { 0.0 };
        let hands = [
            (1.05 * w, y - 0.5 + 1.5 * self.reach),
            along((1.05 * w, y + 0.5 + 1.0 * self.reach), (1.12 * w, y + 1.8), lifted),
        ];
        let legs = [-0.34, 0.34].map(|x| {
            [
                (x, y - 0.5),
                (x, 0.3 + 0.3 * up_),
                (x + 0.2 * w * (1.0 - self.tip), 0.12),
            ]
        });
        let mut t = Tool::new(place);
        for (d, col) in [(0.22, INK), (0.13, CREAM), (0.0, PRINT)] {
            let r = |r: f64| (r + d) * k;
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
        if self.cap != Cap::On {
            // (its bare head shines)
            t.oval((-0.16 * w, y + 0.5), 0.3, 0.11, CREAM).flat();
        }
        for p in hands {
            t.dot(p, 0.17 * k, CREAM);
        }
        if self.cap != Cap::Off {
            cap(&mut t, (0.35 * w * lifted, y + 1.35 * lifted), w, 0.35 * lifted, k);
        }
        fx.tool(t);
        let Look(look, open, wide) = self.look;
        let e = Eyes {
            open,
            wide,
            ..Eyes::to(look, PRINT_HI)
        };
        let eyes = place.point((0.12 * w, y - 0.02));
        e.draw(fx, up(eyes, h), 0.82 * k, self.roll);
    }
}

/// The pane, whole, its middle at `at`, `k` of its size.
fn pane(fx: &mut Fx, at: P, h: f64, roll: f64, k: f64) {
    let (w, q) = (PANE_W, PANE_H);
    let place = Place::facing(up(at, h), roll).scaled(k, k);
    let mut t = Tool::new(place);
    t.bar(-w, -q, w, q, GLASS).flat().glass(0.3);
    // (its shine at both sides: whoever is behind it is seen)
    for (x, wide) in [(-1.95, 0.42), (0.6, 0.2)] {
        t.slab(
            &[
                (x, -q + 0.2),
                (x + wide, -q + 0.2),
                (x + wide + 1.1, q - 0.2),
                (x + 1.1, q - 0.2),
            ],
            WHITE,
        )
        .flat()
        .glass(0.8);
    }
    fx.tool(t);
    frame(fx, up(at, h), roll, (k * w, k * q), &[0, 1, 2, 3]);
}

/// The pane's frame, half as wide and as high as `half`: those of its bars that `bars` names, from its foot round to the left
/// (0: the foot, 1: the right one, 2: the head, 3: the left one).
fn frame(fx: &mut Fx, at: P3, roll: f64, (w, q): P, bars: &[usize]) {
    let mut t = Tool::new(Place::facing(at, roll));
    let corner = [(-w, -q), (w, -q), (w, q), (-w, q)];
    for (r, col) in [(0.2, INK), (0.12, WHITE)] {
        for &i in bars {
            t.taper(&[corner[i], corner[(i + 1) % 4]], r, r, col).flat();
        }
    }
    fx.tool(t);
}

/// The pieces the pane breaks into round the head that goes through it: corners in its own points.
fn pieces() -> Vec<[P; 4]> {
    let (w, q) = (PANE_W, 1.1 * PANE_H);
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
            if i.is_multiple_of(2) { 1.18 } else { 1.42 },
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

/// How far the porters have come, step by step on tiptoe: one from each beat of `beats`.
fn steps(s: &Strike, beats: &[f64]) -> f64 {
    beats.iter().map(|&b| eio(s.on(b, b + 0.4))).sum()
}

/// How far under your middle their feet are as they stand before you.
const STANDS: f64 = 1.1;
/// When the pane is off its porters' hands, and how it lies as it comes down (radians, to the side of the cap).
const TIPS: f64 = -0.5;
const LIES: f64 = 0.16;

/// When the empty frame is on your neck, and how it lies there; how far over you they hold it up till then.
const COLLAR: f64 = 2.0;
const ASKEW: f64 = 0.27;
const HELD: f64 = 2.1;

/// The empty frame, once the glass is out of it: back up in their hands, over you; and as the cap goes on again, with the hand
/// that held it, it comes down crooked round your neck. `front` is its part before you, and the other one goes behind your head.
fn empty_frame(fx: &mut Fx, s: &Strike, c: P, sway: f64, front: bool) {
    let d = s.dir();
    let held = eo(s.on(0.08, 0.5));
    let falls = ei(s.on(COLLAR - 0.16, COLLAR));
    let on = falls >= 1.0;
    let wobble = if on { ring(s.since(COLLAR), 2.5, 0.8) } else { 0.0 };
    let slips = eio(s.on(1.62, COLLAR - 0.16));
    let y = lerp(lerp(0.1, HELD, held), -0.62, falls);
    let roll = lerp(-d * LIES * (1.0 - held) + sway - 0.12 * d * slips, d * ASKEW, falls) + 0.16 * wobble;
    let half = (lerp(PANE_W, 1.72, falls), lerp(PANE_H, 0.86, falls));
    let at = (c.0 - 0.08 * d * falls, c.1 - y);
    // (it is round your head from the moment it is half way down)
    let round = falls > 0.45;
    if front {
        frame(
            fx,
            up(at, MID + 0.45),
            roll,
            half,
            if round { &[0] } else { &[0, 1, 2, 3] },
        );
    } else if round {
        frame(fx, up(at, LOW), roll, half, &[1, 2, 3]);
    }
}

/// MIND THE GLASS: a pane is carried past you on tiptoe. One of the two sees you and lifts his cap to you, as one does; and
/// that was the hand that held the pane. Its frame is all they have left, till he puts his cap on again.
fn mind_the_glass(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let f = face(s);
    let c = f.at;
    let d = s.dir();
    // the shooter: it goes on tiptoe with them, step by step, and then it can't look
    let mut tiptoe = 0.0;
    for b in [-3.0, -2.5, -2.0, -1.5] {
        tiptoe += bump(s.on(b, b + 0.4));
    }
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -0.22 * tiptoe),
            squash: 0.1 * tiptoe - 0.2 * fade(s.since(0.0).max(0.0), 0.5) * f64::from(s.b >= 0.0),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    // where the two are, with the pane between them, right before you: here they come, and off they go
    let come = steps(s, &[-3.0, -2.5, -2.0, -1.5]) / 4.0;
    let (lifts, off_) = if f.never { (2.0, 2.4) } else { (2.7, 3.0) };
    let go = steps(s, &[off_, off_ + 0.42, off_ + 0.84]);
    let there = (c.0, c.1 + STANDS);
    let from = (c.0 - 7.4 * d, lerp(there.1, s.me.1 + 1.0, 0.5));
    // (round you, not through you)
    let round = |g: f64| {
        if f.never {
            (lerp(0.3 * g, 1.3 * g - 1.3, seg(g, 1.0, 2.0)), 1.9 * eo(g / 2.0))
        } else {
            (1.5 * g, 1.9 * eo(g.min(1.0)))
        }
    };
    let feet = (
        lerp(from.0, there.0, come) + d * round(go).0,
        lerp(from.1, there.1, come) + round(go).1,
    );
    let k = pop(s.on(-4.0, -3.7)).max(0.02);
    // (where nobody was hit they take hold of what is left of it, both together; and up with it)
    let up_at = lerp(lifts, off_, 0.5);
    let carried = if s.b < 0.0 { 1.0 } else { eo(s.on(up_at, up_at + 0.25)) };
    let walks = sin(PI * 4.0 * come).abs() + sin(PI * go).abs();
    let sway = 0.03 * sin(PI * 4.0 * come) + 0.04 * sin(PI * go);
    let shock = if s.b >= 0.0 { fade(s.now, 0.9) } else { 0.0 };
    // the cap: up at the sight of you; and on again when nobody can say it did not happen
    let greets = eo(s.on(-1.2, -1.0)) * (1.0 - eio(s.on(1.55, 1.8)));
    // the pane: its one end first, and then all of it, down on you
    let tips = ei(s.on(TIPS, -0.02));
    let middle_ = (feet.0, feet.1 - k * UNDER - 0.24 * carried - 0.1 * walks);
    let glass = |fx: &mut Fx| {
        let nods = 0.05 * greets * sin(PI * 2.0 * s.on(-0.9, -0.5));
        let at = (
            lerp(middle_.0, c.0, tips),
            lerp(middle_.1, c.1 - 0.1, tips) - 0.25 * bump(s.on(TIPS, -0.25)),
        );
        let roll = sway - d * (nods + 0.42 * eo(s.on(TIPS, -0.2)) - (0.42 - LIES) * s.on(-0.2, -0.02));
        pane(fx, at, MID + 0.5, roll, k);
    };
    // the two of them, one at each side: `late`, the one behind, has the manners
    let fetches = if f.never {
        eio(s.on(0.95, 1.25)) - eio(s.on(1.75, 2.0))
    } else {
        0.0
    };
    let porter = |fx: &mut Fx, side: f64| {
        let late = side == -d;
        let mut at = (feet.0 + side * (k * APART + 0.25 * shock), feet.1 - 0.1 * walks);
        if late {
            at = (at.0 + 1.0 * d * fetches, at.1 + 0.35 * fetches);
        }
        let over = (-side, 0.1);
        let peep = f64::from((1.0..1.5).contains(&s.b));
        let look = match s.b {
            b if b < -1.35 => Look((d, 0.0), 0.72, 1.0),
            b if b < -1.1 => Look(if late { over } else { (d, 0.0) }, if late { 1.0 } else { 0.72 }, 1.0),
            b if b < TIPS => Look(over, if late { 0.0 } else { 0.72 }, 1.0),
            b if b < 0.0 => Look((-side, 1.0 - 1.6 * s.on(TIPS, 0.0)), 1.0, 1.3),
            b if b < 1.0 => Look((-side, -0.3), 1.0, 1.35),
            // (over your head)
            b if b < 1.5 => Look(if f.never && late { (-side, -0.8) } else { (-side, 0.5) }, 1.0, 1.1),
            b if b < 1.82 => Look((0.0, 0.0), 1.0, 1.0),
            b if b < 1.9 => Look((0.0, 0.0), 0.0, 1.0),
            b if !f.never && b < 2.4 => Look((-side, -0.1), 1.0, 1.25),
            b if b < lifts => Look((0.0, 0.0), 1.0, 1.0),
            b if b < off_ => Look((-side, 0.1), 0.8, 1.0),
            _ => Look((d, 0.0), 0.72, 1.0),
        };
        let has = if f.never && late && s.b >= 0.0 {
            // (it flew out of his hand)
            if s.b < 1.68 { Cap::Off } else { Cap::On }
        } else if late && greets > 0.0 {
            Cap::Lifted(greets)
        } else {
            Cap::On
        };
        let bows = if late { greets * (1.0 - s.on(TIPS, -0.3)) } else { 0.0 };
        Porter {
            at,
            way: -side,
            roll: sway - side * 0.12 * bows + side * 0.1 * shock - side * 0.2 * fetches * f64::from(late),
            tip: if s.b < 0.0 {
                1.0 - bows
            } else {
                carried.max(0.15 * shock).max(peep)
            },
            sag: 0.9 * eo(s.on(lifts, lifts + 0.15)) * (1.0 - s.on(up_at, up_at + 0.15)) * f64::from(f.never),
            reach: if f.never || s.b < 0.0 {
                0.0
            } else {
                eo(s.on(0.1, 0.45)) * (1.0 - eo(s.on(COLLAR - 0.18, COLLAR - 0.05)))
            },
            cap: has,
            look,
            k: PORTER * k,
        }
        .draw(fx, MID + 0.6);
    };
    if s.b >= 0.0 {
        // all of it, all over you: your head goes through, and the rest flies
        // (behind the two, and nothing of it lies on them)
        for (i, pts) in pieces().iter().enumerate().filter(|(i, _)| i % 2 == 0 || s.b < 1.1) {
            let m = middle(pts);
            let n = i as u64;
            let v = seg(s.age, 0.0, 0.5 + 0.12 * rnd(s.seed, 40 + n));
            let far = 0.2 + (1.3 + 0.6 * rnd(s.seed, 50 + n)) * eo(v);
            let p = polar(m, angle((0.0, 0.0), m), far);
            let p = (lerp(p.0, 0.62 * p.0, v), p.1 + 1.3 * eo(v) * p.1.signum());
            let h = lerp(MID + 0.6, LOW - 0.3, v) + 2.2 * bump(v);
            let turn = -d * LIES + rnd2(s.seed, 60 + n) * (0.1 + 2.4 * eo(v));
            piece(
                fx,
                pts,
                up((c.0 + p.0, c.1 - p.1 + 0.9 * v), h),
                turn,
                // (every other one is only splinters by the time it lies)
                lerp(0.96, 0.58, v) * if i % 2 == 0 { 1.0 } else { 1.0 - ei(seg(s.b, 0.5, 1.1)) },
            );
        }
        if !f.never {
            empty_frame(fx, s, c, sway, false);
        }
    }
    porter(fx, d);
    if let Some(ball) = f.ball.filter(|_| f.there && s.b > 1.9) {
        fx.pose(
            ball,
            Pose {
                squash: -0.2 * fade(s.since(COLLAR).max(0.0), 0.3) * f64::from(s.b >= COLLAR),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    // you, under it
    if f.there && s.b > -2.1 && !(-0.02..0.75).contains(&s.b) {
        if (-1.0..TIPS).contains(&s.b) {
            // (somebody greets you: how nice)
            happy(fx, c, -0.08 * d);
        }
        let at_him = (-0.9 * d, 0.0);
        let look = match s.b {
            b if b < -1.0 => Look((((feet.0 - c.0) / 3.0).clamp(-1.0, 1.0), 0.1), 1.0, 1.0),
            b if b < 0.0 => Look((-0.4 * d, 1.0), 1.0, 1.3),
            b if b < 1.0 => Look((0.0, 0.0), 0.66, 1.0),
            b if b < 1.5 => Look(at_him, 0.66, 1.0),
            b if b < 1.75 => Look((0.0, 0.0), 0.66, 1.0),
            // (it slips)
            b if b < COLLAR => Look((0.0, 1.0), 1.0, 1.2),
            b if b < COLLAR + 0.1 => Look((0.0, 0.0), 0.0, 1.0),
            b if b < 2.5 => Look((0.0, 0.0), 0.6, 1.0),
            b if b < 3.0 => Look(at_him, 0.66, 1.0),
            b if b < 3.6 => Look((0.9 * d, -0.6), 0.66, 1.0),
            _ => Look((0.0, 0.0), 0.66, 1.0),
        };
        let e = Eyes {
            open: look.1,
            wide: look.2,
            ..Eyes::to(look.0, lid(f.glass))
        };
        if !(-1.0..TIPS).contains(&s.b) {
            e.draw(fx, up(c, MID + 0.2), 1.0, 0.0);
        }
    }
    if s.b < 0.0 {
        // (the one who greets you is on this side of it, with his cap)
        glass(fx);
        porter(fx, -d);
        return;
    }
    if !f.never {
        empty_frame(fx, s, c, sway, true);
    }
    porter(fx, -d);
    if f.never && s.b < 1.68 {
        // the cap is all there is on the mat; and its owner fetches it
        let falls = seg(s.age / s.beat, 0.0, 0.6);
        let hand = (there.0 - d * (APART - 0.4), there.1 - 2.3);
        let p = along(hand, (c.0, c.1 + 0.5), eo(falls));
        let p = (p.0, p.1 - 0.7 * bump(falls));
        let takes = eio(s.on(1.5, 1.68));
        let head = (feet.0 - d * (APART - 0.85), feet.1 - 1.0);
        let p = along(p, head, takes);
        let lift = 1.6 * bump(falls) + 1.2 * takes;
        let mut t = Tool::new(
            Place::facing(
                up(p, MID - 0.1 + lift),
                d * (5.6 * (1.0 - eo(falls)) + 0.1 * (1.0 - takes)),
            )
            .scaled(PORTER, PORTER),
        );
        cap(&mut t, (0.0, -0.4), d, 0.0, PORTER);
        fx.tool(t);
    }
    fx.chips(up(c, MID + 0.6), None, s.age, 0.8, 16, 7.5, WHITE, s.seed + 71);
}

/// What the sweeping up left on the page for good: four splinters, and the prints of somebody's toes.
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
    for i in 0..5 {
        let p = (
            c.0 + s.dir() * (1.9 + 0.62 * f64::from(i)),
            c.1 + 2.9 + if i % 2 == 0 { 0.0 } else { 0.34 },
        );
        pen.oval(p, 0.2, 0.13, 0.0, INK, 0.7);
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

/// How high over the sill the middle of the bear's head is.
const BEAR: f64 = 2.3;

/// The bear that was in the bath: a flowered cap over its ears. Its feet are on the sill, `lean` tips its head, `shrug` (0 to
/// 1) lifts its shoulders.
fn bear(t: &mut Tool, x: f64, lean: f64, shrug: f64) {
    t.oval((x, 0.9 + 0.2 * shrug), 1.3 + 0.1 * shrug, 1.2, FUR);
    t.oval((x, 0.78), 0.78, 0.82, SNOUT);
    let c = (x + 0.4 * lean, BEAR - 0.3 * shrug);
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
    if shrug > 0.02 {
        // both paws up and open: who knows
        for side in [-1.0, 1.0] {
            let paw = (x + 1.18 * side, lerp(0.1, 1.3, shrug));
            let arm = [(x + 0.75 * side, 1.15), (x + 1.2 * side, lerp(0.2, 0.42, shrug)), paw];
            t.taper(&arm, 0.42, 0.38, INK).flat().dot(paw, 0.5, INK).flat();
            t.taper(&arm, 0.32, 0.28, FUR)
                .dot(paw, 0.4, FUR)
                .oval((paw.0, paw.1 + 0.05), 0.22, 0.18, SNOUT)
                .flat();
        }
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
    let shuts = if f.never { 0.25 } else { 0.45 };
    let wall = pop(s.on(-0.3, -0.1)).min(1.1) * (1.0 - ei(s.on(0.5, 0.68)));
    let shut = if soft {
        eio(s.on(slams, slams + shuts))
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
    // (or, where nobody is: it looks down at the mat, at us, and shrugs)
    let shrug = if f.never {
        pop(s.on(1.2, 1.32)) * (1.0 - eio(s.on(1.44, 1.52)))
    } else {
        0.0
    };
    let raise = if f.never { 0.0 } else { eo(s.on(1.6, 1.82)) };
    let hit = ei(s.on(1.86, 2.0)) - 0.85 * eio(s.on(2.3, 2.45));
    stands(fx, &|t| {
        doorway(t, behind);
        if seen {
            bear(t, 0.0, 0.0, shrug.max(0.0));
        }
    });
    if seen {
        let head = place(LOW).point((0.0, BEAR + 0.18 - 0.3 * shrug));
        let (look, wide) = if f.never {
            (if s.b < 1.2 { (0.0, -1.0) } else { (0.0, 0.0) }, 1.0)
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
    runs(fx, s, &f);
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
            // (its head comes down over your eyes)
            let paw = (lerp(paw.0, 1.5, hit), lerp(paw.1, 2.3, hit));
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
}

/// You, before the door: you see it, you go back a few steps, and you run; and then you stand where you are.
fn runs(fx: &mut Fx, s: &Strike, f: &Face) {
    let c = f.at;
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
        b if b < 2.5 => ((0.0, 0.0), 0.0, 1.0),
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
/// The book's cover, its light and its back; the edges of its pages, and the pages themselves.
const COVER: Col = hex(0x8a1430);
const COVER_HI: Col = hex(0xb8284a);
const COVER_LO: Col = hex(0x520a20);
const LEAVES: Col = hex(0xd9c49a);
const SHEET: Col = hex(0xf4e8cc);

/// The most that they may stand apart on the stage, so that the book is one that can be seen whole.
const ROOM: P = (5.0, 4.4);

/// Where each of the other side stands on the stage, as `s.foes` has them: where it stood; but those that were far apart have
/// come together.
fn seats(s: &Strike) -> Vec<P> {
    let mut all: Vec<P> = s.foes.iter().map(|f| f.at).collect();
    let Some(&one) = all.first() else { return all };
    let far = |f: fn(f64, f64) -> f64, by: fn(&P) -> f64| all.iter().map(by).fold(by(&one), f);
    let (x0, x1) = (far(f64::min, |p| p.0), far(f64::max, |p| p.0));
    let (y0, y1) = (far(f64::min, |p| p.1), far(f64::max, |p| p.1));
    let k = (
        (ROOM.0 / (x1 - x0).max(0.1)).min(1.0),
        (ROOM.1 / (y1 - y0).max(0.1)).min(1.0),
    );
    if k.0 >= 1.0 && k.1 >= 1.0 {
        return all;
    }
    let m = (0.5 * (x0 + x1), 0.5 * (y0 + y1));
    for p in &mut all {
        *p = (m.0 + k.0 * (p.0 - m.0), m.1 + k.1 * (p.1 - m.1));
    }
    // (elbow to elbow, but nobody on anybody's toes)
    for _ in 0..12 {
        for i in 0..all.len() {
            for j in 0..i {
                let (p, q) = (all[i], all[j]);
                let more = 0.5 * (2.8 - dist(p, q)).max(0.0);
                let way = if dist(p, q) < 0.05 { 0.4 } else { angle(q, p) };
                all[i] = polar(p, way, more);
                all[j] = polar(q, way + PI, more);
            }
        }
        for p in &mut all {
            let (x, y) = (0.5 * ROOM.0, 0.5 * ROOM.1);
            *p = (p.0.clamp(m.0 - x, m.0 + x), p.1.clamp(m.1 - y, m.1 + y));
        }
    }
    all
}

/// Whether the blow `b` is the book's own, and not what a blow of it leads to later.
fn struck(b: &Blow) -> bool {
    b.kind == HitKind::Own
}

/// How much wider than its opening the arch is at each side, and how much higher; how far the pages look out beside it.
const WING: f64 = 1.0;
const CROWN: f64 = 1.05;
const MARGIN: f64 = 0.95;

/// The pop-up book under everybody it is for, lying open: where its fold meets the arch's foot, half as wide as the arch's
/// opening is, how high that is; the head and the foot of its pages.
#[derive(Clone, Copy)]
struct Book {
    foot: P,
    w: f64,
    h: f64,
    top: f64,
    low: f64,
}

impl Book {
    /// Under all of them that stand on the other side, or on the bare page the wave goes to.
    fn under(s: &Strike) -> Book {
        let all = seats(s);
        let all = if all.is_empty() { vec![s.to] } else { all };
        let far = |f: fn(f64, f64) -> f64, by: fn(&P) -> f64| all.iter().map(by).fold(by(&all[0]), f);
        let (x0, x1) = (far(f64::min, |p| p.0), far(f64::max, |p| p.0));
        let (y0, y1) = (far(f64::min, |p| p.1), far(f64::max, |p| p.1));
        let w = 0.5 * (x1 - x0) + 1.85;
        // (all of it on the page, where there is room for it)
        let half = w + WING + MARGIN + 0.4;
        let mid = 0.5 * (x0 + x1);
        let x = if 2.0 * half < s.page.0 {
            mid.clamp(half, s.page.0 - half)
        } else {
            mid
        };
        let foot = (x, y1 + 1.8);
        Book {
            foot,
            w: w + (x - mid).abs(),
            h: y1 - y0 + 4.2,
            top: y0 - 2.45,
            low: foot.1 + 1.15,
        }
    }

    /// How wide one of its pages is.
    fn half(&self) -> f64 {
        self.w + WING + MARGIN
    }

    /// The outline of the page on the side `side` (1: right), `k` as wide as it is when it lies flat, its free edge `lift`
    /// nearer to us: from the fold, along its head, and back along its foot. A page of an open book bulges beside the fold.
    fn page(&self, side: f64, k: f64, lift: f64, d: P) -> Vec<P> {
        const N: i32 = 10;
        let at = |i: i32, y: f64, way: f64| {
            let u = f64::from(i) / f64::from(N);
            (
                self.foot.0 + side * k * (self.half() + d.0) * u,
                y - 0.42 * bump(u.sqrt()) + d.1 + way * lift * u,
            )
        };
        (0..=N)
            .map(|i| at(i, self.top, -1.0))
            .chain((0..=N).rev().map(|i| at(i, self.low, 1.0)))
            .collect()
    }

    /// Where somebody who stands at `at` lies as a bump in the shut book, whose side is `side`.
    fn bump_of(&self, side: f64, at: P) -> P {
        let far = (at.0 - self.foot.0).abs().clamp(1.55, self.half() - 1.45);
        (
            self.foot.0 + side * far,
            at.1.clamp(self.top + 1.3, self.low - 1.6) - THICK,
        )
    }
}

/// How thick the shut book is.
const THICK: f64 = 0.5;

/// One half of the open book, lying on the page and bright whatever the lamp does: the cover's edge, the block of its leaves, the page on top with the shade
/// in its fold and a few lines of print under the stage.
fn half_open(fx: &mut Fx, b: &Book, side: f64, k: f64, lift: f64) {
    if k < 0.02 {
        return;
    }
    let (x, wide) = (b.foot.0, side * k * (b.half() + 0.3));
    let board = |d: f64| {
        let (y0, y1) = (b.top - 0.12 - d, b.low + 0.42 + d);
        let e = lift;
        let out = wide + side * d;
        vec![(x, y0), (x + out, y0 - e), (x + out, y1 + e), (x, y1)]
    };
    let mut pen = fx.light();
    pen.poly(&board(0.14), INK, 1.0).poly(&board(0.0), COVER, 1.0);
    let edge = [
        (x, b.low + 0.36),
        (x + wide, b.low + 0.36 + lift),
        (x + wide, b.top - 0.06 - lift),
    ];
    pen.stroke(&edge, 0.09, 0.09, GOLD, 1.0);
    let block = |d: P| b.page(side, k, lift, d);
    pen.poly(&block((0.18, 0.24)), INK, 1.0)
        .poly(&block((0.1, 0.17)), LEAVES, 1.0)
        .poly(&block((0.05, 0.07)), INK, 1.0)
        .poly(&block((0.0, 0.0)), SHEET, 1.0);
    // the shade in the fold
    let n = b.page(side, k, lift, (0.0, 0.0));
    let strip = |i: usize| {
        let mut all = n[..=i].to_vec();
        all.extend_from_slice(&n[n.len() - 1 - i..]);
        all
    };
    pen.poly(&strip(1), CREAM_LO, 1.0);
    pen.line(n[0], n[n.len() - 1], 0.14, mix(CREAM_LO, INK, 0.55), 1.0);
    for (row, long) in [(0.42, 0.88), (0.74, 0.62)] {
        let line: Vec<P> = (2..=9)
            .map(|i| f64::from(i) / 10.0)
            .filter(|&u| u <= long)
            .map(|u| {
                (
                    x + side * k * b.half() * u,
                    b.foot.1 + row - 0.42 * bump(u.sqrt()) + 0.2,
                )
            })
            .collect();
        pen.stroke(&line, 0.07, 0.07, PRINT_HI, 0.75);
    }
}

/// The boards of the stage and the dark over them, printed on the two pages: `fold` is how wide each of these still is (the
/// left one, the right one), `h` how high the opening before them.
fn boards(fx: &mut Fx, b: &Book, h: f64, fold: [f64; 2]) {
    if h < 0.1 {
        return;
    }
    let (x, y) = b.foot;
    let w = b.w + 0.5;
    let to = |a: f64| x + a * if a < 0.0 { fold[0] } else { fold[1] };
    let mut pen = fx.light();
    let bar = |y0: f64, y1: f64| [(to(-w), y - y0), (to(w), y - y0), (to(w), y - y1), (to(-w), y - y1)];
    let back = 0.55 * h;
    pen.poly(&bar(-0.15, h + 0.4), DARK, 1.0)
        .poly(&bar(-0.15, back), BOARDS, 1.0);
    // (they run away from us, closer together at the back)
    let n = (1.8 * w) as i32;
    for i in 0..=n {
        let k = 2.0 * f64::from(i) / f64::from(n) - 1.0;
        pen.line(
            (to(k * w), y + 0.15),
            (to(0.75 * k * w), y - back),
            0.11,
            BOARDS_LO,
            1.0,
        );
    }
    pen.line((to(-w), y - back), (to(w), y - back), 0.16, INK, 1.0);
    pen.line((x, y + 0.1), (x, y - h), 0.1, INK, 0.55);
}

/// The arch: two curtains, a valance with a gold hem, a gold top; its foot line at the origin of its page. `h` is how high its
/// opening is, `fold` how wide each half of it still is (it is cut out of one card, and folds in the middle with the book).
fn arch(t: &mut Tool, b: &Book, h: f64, fold: [f64; 2]) {
    let w = b.w;
    let full = h + CROWN;
    let all = |pts: &[P]| -> Vec<P> {
        pts.iter()
            .map(|p| (p.0 * if p.0 < 0.0 { fold[0] } else { fold[1] }, p.1))
            .collect()
    };
    let out = w + WING;
    // the whole of it in one line: a gate of white card
    let gate = [
        (-out, -0.25),
        (-out, full),
        (0.0, full),
        (out, full),
        (out, -0.25),
        (w, -0.25),
        (w, h),
        (0.0, h),
        (-w, h),
        (-w, -0.25),
    ];
    t.slab(&all(&grown(&gate, 0.3)), INK).flat();
    t.slab(&all(&grown(&gate, 0.18)), WHITE).flat();
    for (x, k) in [(-1.0, fold[0]), (1.0, fold[1])] {
        if k < 0.05 {
            continue;
        }
        // a curtain, drawn aside and tied
        let tie = 0.36 * h;
        let inner = smooth(
            &[
                (w - 0.95, h),
                (w - 0.65, 0.72 * h),
                (w + 0.3, tie),
                (w + 0.05, 0.16 * h),
                (w - 0.2, 0.0),
            ],
            5,
        );
        let mut pts: Vec<P> = inner.iter().map(|p| (x * p.0, p.1)).collect();
        pts.extend([(x * (out - 0.05), 0.0), (x * (out - 0.05), h)]);
        t.slab(&all(&grown(&pts, 0.12)), INK).flat();
        t.slab(&all(&pts), PLUSH);
        for (top, mid, foot) in [(-0.4, 0.5, 0.15), (0.3, 0.72, 0.55)] {
            let fold = [(x * (w + top), 0.96 * h), (x * (w + mid), tie), (x * (w + foot), 0.05)];
            t.taper(&all(&smooth(&fold, 6)), 0.12, 0.12, PLUSH_LO).flat();
        }
        let cord = all(&[(x * (w + 0.2), tie), (x * (out - 0.05), tie + 0.15)]);
        t.taper(&cord, 0.21, 0.21, INK).flat().taper(&cord, 0.13, 0.13, GOLD);
    }
    // the valance: swags along the top, as many on each half, each with its hem
    let n = 2 * (out / 1.5).round().max(2.0) as i32;
    let wide = 2.0 * out / f64::from(n);
    for (r, col) in [(0.13f64, INK), (0.0, GOLD), (-0.2, PLUSH)] {
        for i in 0..n {
            let x = -out + wide * (f64::from(i) + 0.5);
            let pts: Vec<P> = (0..=10)
                .map(|k| PI * (1.0 + f64::from(k) / 10.0))
                .map(|a| (x + 0.5 * wide * cos(a), h + 0.3 + (0.8 + r) * sin(a)))
                .collect();
            let t = t.slab(&all(&pts), col);
            if col != PLUSH {
                t.flat();
            }
        }
    }
    let beam = |d: f64| {
        let (x, y0, y1) = (out + 0.15 + d, h + 0.3 - d, full + 0.05 + d);
        [(-x, y0), (0.0, y0), (x, y0), (x, y1), (0.0, y1), (-x, y1)]
    };
    t.slab(&all(&beam(0.1)), INK).flat().slab(&all(&beam(0.0)), GOLD);
    let c = (0.0, full + 0.05);
    for (r, col) in [(0.86, INK), (0.74, GOLD), (0.36, PLUSH)] {
        let boss: Vec<P> = (0..24).map(|i| polar(c, f64::from(i) * TAU / 24.0, r)).collect();
        t.slab(&all(&boss), col);
    }
}

/// The half of the book that comes over, seen from its back: a plain cover with a gold edge, hinged on the fold, on the side
/// `side`, `k` as wide as it is when it lies flat, its free edge `lift` nearer to us. Whoever lies `under` it is a bump.
fn cover(fx: &mut Fx, b: &Book, side: f64, k: f64, lift: f64, under: &[(P, f64)]) {
    let wide = b.half() + 0.3;
    // (shut, it lies on the block of the leaves, and that much nearer to us)
    let (top, low) = (b.top - 0.12 - THICK * k, b.low + 0.42 - THICK * k);
    let at = |u: f64, v: f64| (b.foot.0 + side * k * wide * u, lerp(top - lift * u, low + lift * u, v));
    let plate = |d: f64| {
        let (du, dv) = (d / wide, d / (low - top));
        let c = 0.09;
        [
            at(0.0, dv),
            at(1.0 - du - c, dv),
            at(1.0 - du, dv + c * 0.7),
            at(1.0 - du, 1.0 - dv - c * 0.7),
            at(1.0 - du - c, 1.0 - dv),
            at(0.0, 1.0 - dv),
        ]
    };
    let mut t = Tool::new(Place::page(MID + 1.0 + 1.4 * lift));
    if k > 0.9 {
        // the block of the leaves under it, and the cover's other half under that
        let below = |x: f64, y: f64| plate(0.12).map(|p| (p.0 + side * x, p.1 + y));
        t.slab(&plate(-0.14).map(|p| (p.0, p.1 + THICK)), INK).flat();
        t.slab(&plate(0.0).map(|p| (p.0, p.1 + THICK)), COVER).flat();
        t.slab(&below(0.02, THICK - 0.05), LEAVES).flat();
        t.slab(&below(0.02, THICK - 0.17), PRINT_HI).flat();
        t.slab(&below(0.02, THICK - 0.23), CREAM).flat();
    }
    t.slab(&plate(-0.14), INK).flat();
    t.slab(&plate(0.0), COVER).flat();
    // its gold edge: a line all round, a little way in
    t.slab(&plate(0.3), GOLD).flat().slab(&plate(0.46), COVER).flat();
    // the back, with its ribs
    let back = [
        at(-0.05 * k, -0.01),
        at(0.09, -0.01),
        at(0.09, 1.01),
        at(-0.05 * k, 1.01),
    ];
    t.slab(&grown(&back, 0.1), INK).flat().slab(&back, COVER_LO).flat();
    for v in [0.14, 0.34, 0.66, 0.86] {
        t.taper(&[at(-0.04 * k, v), at(0.085, v)], 0.09, 0.09, GOLD).flat();
    }
    for &(p, r) in under {
        let dome = |c: P, r: f64| oval_at(c, r, r);
        // (cloth over something round: dark under it, light on its shoulder)
        t.slab(&dome((p.0 + 0.12, p.1 + 0.2), 1.2 * r), COVER_LO).flat();
        t.slab(&dome((p.0 - 0.06, p.1 - 0.08), 1.14 * r), COVER_HI).flat();
        t.slab(&dome((p.0 + 0.09, p.1 + 0.12), 0.99 * r), COVER).flat();
    }
    // (it turns out of the light as it stands up)
    t.tint(INK, 0.22 * lift);
    fx.tool(t);
}

/// An oval's points round `c`.
fn oval_at(c: P, rx: f64, ry: f64) -> Vec<P> {
    (0..20)
        .map(|i| f64::from(i) * TAU / 20.0)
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
            let side = if i % 2 == 0 { -0.6 } else { 0.6 };
            off(foot, way, long * f64::from(i) / f64::from(FOLDS), side)
        })
        .collect();
    let mut t = Tool::new(Place::page(LOW + 0.1));
    t.taper(&pts, 0.2, 0.2, INK).flat();
    for (i, q) in pts.windows(2).enumerate() {
        t.taper(q, 0.12, 0.12, if i % 2 == 0 { WHITE } else { CREAM_LO }).flat();
    }
    fx.tool(t);
}

/// How long the book takes to open, and when they are themselves again.
const OPENING: f64 = 0.5;
const ROUND: f64 = 3.72;
/// When the arch comes down, and how long that takes; how high its opening is then.
const DOWN: f64 = 3.0;
const DROPS: f64 = 0.26;
const SQUAT: f64 = 2.55;

/// When the book opens again: as soon as the last of them has had its blow, but not before one has seen it shut.
fn opens_at(s: &Strike) -> f64 {
    let last = s.blows.iter().filter(|b| struck(b)).map(|b| b.slot).max().unwrap_or(0);
    (0.5 * last as f64 + 0.2).max(0.7)
}

/// How far the book's second half has turned: 0 where it lies open, `PI` where it lies on the first one.
fn turned(s: &Strike) -> f64 {
    let opens = opens_at(s);
    if s.b < 0.0 {
        let itches = 0.24 * eo(s.on(-1.0, -0.75));
        return lerp(itches, PI, ei(s.on(-0.66, -0.01)));
    }
    if s.b < opens {
        // (it jumps at every blow it gets)
        let ages = s.blows.iter().filter(|b| b.landed()).map(|b| b.now);
        let jump = ages.reduce(f64::min).map_or(0.0, |age| bump(seg(age, 0.03, 0.2)));
        return PI - 0.16 * jump;
    }
    PI * (1.0 - eio(s.on(opens, opens + OPENING)))
}

/// Where each of them is as the arch has come down: side by side in its opening, and how big, so that there is room.
fn in_a_row(b: &Book, who: &[P]) -> (Vec<P>, f64) {
    let n = who.len();
    let k = ((2.0 * b.w - 0.3) / (2.7 * n.max(1) as f64)).min(0.95);
    let (wide, most) = (2.7 * k, b.w - 1.35 * k);
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| who[i].0.total_cmp(&who[j].0));
    let mut x: Vec<f64> = order
        .iter()
        .map(|&i| (who[i].0 - b.foot.0).clamp(-most, most))
        .collect();
    for i in 1..n {
        x[i] = x[i].max(x[i - 1] + wide);
    }
    for i in (0..n).rev() {
        let room = if i + 1 < n { x[i + 1] - wide } else { most };
        x[i] = x[i].min(room);
    }
    let mut all = vec![b.foot; n];
    for (&i, x) in order.iter().zip(x) {
        all[i] = (b.foot.0 + x, b.foot.1 - 0.98 * k);
    }
    (all, k)
}

/// FULL HOUSE: the enemies' half is a pop-up book, and they are on its stage. They bow; and somebody shuts the book.
fn full_house(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let d = s.dir();
    let lies = Book::under(s);
    // the shooter plays for it: a jolt on each beat, and a deep breath before the book is shut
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
    // the book opens under them; and the arch lifts its head, and stands up
    let spread = eio(s.on(-4.0, -3.4)) * (1.0 - ei(s.on(4.0, 4.4)));
    let rise = 0.3 * pop(s.on(-3.6, -3.3)) + 0.7 * pop(s.on(-3.0, -2.65));
    let a = turned(s);
    let k = cos(a);
    let lift = 0.9 * sin(a);
    // (it sinks as the book is shut, or its top would look out)
    let rise = rise * (1.0 - 0.42 * eio(a / PI));
    // (as it is shut it is pulled to the middle of where it lay)
    let pull = d * 0.4 * lies.half() * eio(a / PI);
    let b = Book {
        foot: (lies.foot.0 + pull, lies.foot.1),
        ..lies
    };
    half_open(fx, &b, -d, spread, 0.0);
    half_open(fx, &b, d, spread * k.max(0.0), lift);
    // (whatever is printed or stands on the second half folds in with it)
    let near = spread;
    let far = spread * k.max(0.0);
    let fold = if d > 0.0 { [near, far] } else { [far, near] };
    // the arch comes down on them in the end: its card gives way, and it is a low one, a little askew
    let creak = s.on(2.7, DOWN);
    let falls = s.on(DOWN, DOWN + DROPS);
    let slam = ring(s.since(DOWN + DROPS), 2.0, 0.3);
    let down = ei(falls);
    let h = lerp(b.h, SQUAT, down) - 0.12 * bump(creak) + 0.12 * slam * f64::from(falls >= 1.0);
    // (the hall behind it sinks after it)
    let hall = lerp(b.h, SQUAT, s.on(DOWN + 0.05, DOWN + 0.55)) * rise.clamp(0.0, 1.0);
    boards(fx, &b, hall * (1.0 - s.on(4.0, 4.2)), fold);
    let askew = d * (0.05 * creak * (1.0 - down) + 0.055 * down + 0.02 * slam);
    let stands = |fx: &mut Fx| {
        let place = Place::facing(up(b.foot, LOW - 0.05), askew).scaled(1.0, rise.max(0.02));
        let mut t = Tool::new(place);
        arch(&mut t, &b, h, fold);
        fx.tool(t);
    };
    if falls <= 0.0 {
        stands(fx);
    }
    // you all
    let alone = s.foes.len() == 1;
    let own = |ball: usize| s.blows.iter().find(|o| o.ball == ball && struck(o));
    let seats = seats(s);
    let stays: Vec<P> = (s.foes.iter().zip(&seats))
        .filter(|(f, _)| !s.blows.iter().any(|o| o.ball == f.ball && o.popped && o.landed()))
        .map(|(_, &at)| at)
        .collect();
    let (row, size) = in_a_row(&b, &stays);
    let mut seat = 0;
    for (foe, &at) in s.foes.iter().zip(&seats) {
        let gone = s.blows.iter().any(|o| o.ball == foe.ball && o.popped && o.landed());
        let there = if gone { None } else { row.get(seat).map(|&p| (p, size)) };
        on_stage(fx, s, (&b, pull), foe.ball, (foe.at, at), spread);
        if let Some(hit) = own(foe.ball) {
            // (one alone comes out of the very fold)
            let near = alone && (at.0 - lies.foot.0).abs() < 2.6;
            let foot = (if near { b.foot.0 } else { at.0 + pull }, at.1 + 1.72);
            figure(fx, s, foe.ball, hit, foot, (seat, down, there));
        }
        seat += usize::from(!gone);
    }
    if falls > 0.0 {
        stands(fx);
    }
    for (i, x) in [-1.0, 1.0].into_iter().enumerate() {
        let p = (b.foot.0 + x * (b.w + WING + 0.3), b.foot.1);
        fx.dust(p, 1.7, lived(s.since(DOWN + DROPS), 0.42), s.seed + i as u64);
    }
    // the half that comes over, from its back: it stands up, falls on the other one, and claps shut
    if k < 0.0 {
        let shut = s.b >= 0.0 && a > 0.9 * PI;
        let mut under: Vec<(P, f64)> = Vec::new();
        for (foe, at) in s.foes.iter().zip(&seats).filter(|_| shut) {
            let at = (at.0 + pull, at.1);
            let p = b.bump_of(-d, at);
            let mine = s.blows.iter().filter(|o| o.ball == foe.ball && o.landed());
            let jumps = mine.map(|o| o.now).reduce(f64::min).map_or(0.0, |age| fade(age, 0.22));
            let gone = s.blows.iter().any(|o| o.ball == foe.ball && o.popped && o.landed());
            if !gone {
                squeezed(fx, s, &b, at, own(foe.ball).map(|o| o.glass));
            }
            // (of one that has burst there is only a flat place left)
            under.push((p, (if gone { 0.72 } else { 1.0 }) * (1.0 + 0.3 * jumps)));
        }
        cover(fx, &b, -d, -k, lift, &under);
    }
    for (i, y) in [b.top, b.low].into_iter().enumerate() {
        let p = (b.foot.0 - d * b.half(), y);
        fx.dust(p, 1.9, lived(s.now, 0.45), s.seed + 40 + i as u64);
    }
}

/// Somebody who is shut in the book looks out of its open side, very flat.
fn squeezed(fx: &mut Fx, s: &Strike, b: &Book, at: P, glass: Option<Col>) {
    let Some(glass) = glass else { return };
    let d = s.dir();
    let c = (b.foot.0 - d * (b.half() + 0.6), b.bump_of(-d, at).1 + 0.25);
    let mut t = Tool::new(Place::page(MID + 0.8));
    t.slab(&oval_at(c, 0.95, 0.78), INK).flat();
    t.slab(&oval_at(c, 0.82, 0.65), glass);
    fx.tool(t);
    let e = Eyes {
        wide: 1.3,
        ..Eyes::to((-0.4 * d, 0.0), lid(glass))
    };
    e.draw(fx, up((c.0 - 0.32 * d, c.1), MID + 0.9), 0.66, 0.0);
}

/// The mat of a ball, out of the game's hands: a card in its colour, `k` as wide as it is.
fn card(fx: &mut Fx, at: P, k: f64, col: Col) {
    let sq = |r: f64| {
        let c = 0.22;
        [
            (-r, c - r),
            (c - r, -r),
            (r - c, -r),
            (r, c - r),
            (r, r - c),
            (r - c, r),
            (c - r, r),
            (-r, r - c),
        ]
    };
    let mut t = Tool::new(Place::facing(up(at, LOW - 0.2), 0.0).scaled(k.max(0.05), 1.0));
    t.slab(&sq(1.52), INK)
        .flat()
        .slab(&sq(1.42), mix(col, BOARDS_LO, 0.35))
        .flat()
        .slab(&sq(1.2), CREAM_LO)
        .flat();
    fx.tool(t);
}

/// One of them on the stage: found by the lamp, it bows; and then it sees the other half of the book coming, and is shut in.
///
/// It comes from its place to its seat, `(from, at)`. `pull` is how far the book `b` has been pulled from where it lay, `spread`
/// how far it is open.
fn on_stage(fx: &mut Fx, s: &Strike, (b, pull): (&Book, f64), ball: usize, (from, at): (P, P), spread: f64) {
    let d = s.dir();
    let goes = (at.0 - from.0, at.1 - from.1);
    // the lamp comes in from the side and finds it
    let found = eo(s.on(-2.5, -2.0));
    let side = if at.0 + pull < b.foot.0 { -1.0 } else { 1.0 };
    let lamp = (at.0 + (1.0 - found) * 3.0 * side, at.1 + 0.35);
    let on = s.on(-2.5, -2.3) * (1.0 - s.on(-0.6, -0.4));
    fx.light().oval(lamp, 1.9, 1.7, 0.0, hex(0xffe9b0), 0.5 * on);
    fx.pool(lamp, 2.4, hex(0xffe9b0), 0.4 * on);
    let hit = s.blows.iter().find(|o| o.ball == ball && struck(o));
    let glass = hit.map_or(s.col, |o| o.glass);
    let opens = opens_at(s);
    if s.b < 0.0 {
        let bow = bump(s.on(-1.0, -0.5));
        let hop = 0.35 * bump(s.on(-2.0, -1.7));
        // it goes along with the page it stands on; one near the fold is swept in
        let a = turned(s);
        let come = eio(s.on(-3.0, -2.55)) - 1.0;
        let (sx, sy) = (goes.0 * come, goes.1 * come);
        let x = at.0 + pull - b.foot.0;
        let on_far = x * d > 0.8;
        let in_ = ei(seg(a, 0.4, 2.6));
        let (dx, flat) = if on_far {
            (pull + x * (cos(a).max(0.0) - 1.0), 1.0 - cos(a).max(0.0))
        } else {
            let there = b.bump_of(-d, (at.0 + pull, at.1)).0 - (at.0 + pull);
            (pull + in_ * there, 0.0)
        };
        let moves = s.b > -0.66;
        let away = on_far && a > 1.45;
        fx.pose(
            ball,
            Pose {
                off: if away {
                    (0.0, -60.0)
                } else {
                    (goes.0 + sx + dx, goes.1 + sy + 0.45 * bow - hop)
                },
                size: if away { 0.0 } else { 1.0 },
                roll: -22.0 * d * bow,
                squash: if moves { -0.8 * flat } else { -0.14 * bow },
                way: if moves { 0.0 } else { PI / 2.0 },
                ..Pose::REST
            },
        );
        // (its mat lies under the book: it has another on the stage)
        let on_it = |p: P| spread * b.half() > (p.0 - b.foot.0).abs() && p.1 > b.top && p.1 < b.low;
        if s.b > -3.0 || on_it(from) {
            no_mat(fx, s, ball);
            if !away {
                card(fx, (at.0 + sx + dx, at.1 + sy), 1.0 - flat, glass);
            }
        }
        if s.b > -2.0 && s.b < -0.6 {
            happy(fx, (at.0, at.1 + 0.45 * bow - hop), -0.38 * d * bow);
        } else if s.b >= -0.6 && !away && flat < 0.5 {
            // (oh)
            let e = Eyes {
                wide: 1.3,
                ..Eyes::to((d, 0.3), lid(glass))
            };
            e.draw(fx, up((at.0 + dx, at.1), MID + 0.3), 1.0 - flat, 0.0);
        }
        return;
    }
    // shut in: whom the dome kept is there again as the book opens, and the others are paper by then
    let kept = hit.is_none_or(|o| o.shielded);
    let until = if kept { opens + 0.3 } else { ROUND + 0.13 };
    if s.b < until {
        no_mat(fx, s, ball);
        fx.pose(
            ball,
            Pose {
                size: 0.0,
                // (even the smallest ball has a rim: off the page with it)
                off: (0.0, -60.0),
                ..Pose::REST
            },
        );
    } else if s.b < until + 0.15 {
        fx.pose(
            ball,
            Pose {
                size: 0.3 + 0.7 * pop(s.on(until, until + 0.15)),
                off: along(goes, (0.0, 0.0), eo(s.on(until, until + 0.15))),
                ..Pose::REST
            },
        );
    }
}

/// How high the paper figures are over the page: so low that what is printed on them has next to no shadow.
const FLAT_H: f64 = 0.0;

/// What has become of one of them as the book is opened again: a paper figure on a paper spring that stands up from `foot`, every
/// second one of a company upside down. As the arch comes down (`down`, 0 to 1) it is pressed into its place in the opening,
/// `there`, and so big. Of one that is gone there is a torn half.
fn figure(fx: &mut Fx, s: &Strike, ball: usize, b: &Blow, foot: P, (i, down, there): (usize, f64, Option<(P, f64)>)) {
    let opens = opens_at(s);
    if b.shielded || s.b < opens {
        return;
    }
    let burst = s.blows.iter().find(|o| o.ball == ball && o.popped && o.landed());
    if let Some(burst) = burst {
        // (one that bursts later than the book opens is torn where it stands)
        let from = (0.5 * burst.slot as f64 - 0.3).max(opens + 0.3);
        torn(fx, s, foot, b.glass, from);
        return;
    }
    // up it springs as the page lets go of it, and bobs
    let from = opens + 0.5;
    let up_ = pop(s.on(from, from + 0.3));
    let back = ei(s.on(ROUND, ROUND + 0.13));
    if up_ <= 0.0 || back >= 1.0 {
        return;
    }
    let calm = 1.0 - down;
    let bob = 0.45 * ring(s.since(from + 0.3), 3.2, 1.4) + 0.1 * sin(6.0 * s.t + 2.0 * i as f64);
    let high = (1.6 + bob * calm) * up_;
    let swing = calm * (0.13 * sin(4.5 * s.t + 1.9 * i as f64) + 0.2 * ring(s.since(from + 0.2), 2.0, 1.4));
    let head = (foot.0 + 1.3 * sin(swing), foot.1 - high - 1.0);
    let (there, k) = there.unwrap_or((head, 1.0));
    let (head, k) = (along(head, there, down), lerp(1.0, k, down) * (1.0 - back));
    let foot = along(foot, (head.0, head.1 + 1.6), down);
    if down < 0.8 {
        paper_spring(fx, foot, (head.0, head.1 + 1.1));
    }
    let over = if i % 2 == 1 { PI * calm } else { 0.0 };
    let roll = swing + over;
    // (flat as it is, it spins on its spring at first, and one sees its bare back)
    let spin = cos(PI * 4.0 * eo(s.on(from, from + 0.4)));
    let front = spin > 0.0;
    let place = Place::facing(up(head, FLAT_H), roll).scaled(k * spin.abs().max(0.12), k);
    let mut t = Tool::new(place);
    let disc = |r: f64| oval_at((0.0, 0.0), r, r);
    t.slab(&disc(1.54), INK).flat().slab(&disc(1.42), WHITE).flat();
    if front {
        // (its glass is printed too, and what shines on it)
        let shine: Vec<P> = (0..=8)
            .map(|k| polar((0.0, 0.0), PI * (0.62 + 0.03 * f64::from(k)), 0.98))
            .collect();
        t.slab(&disc(1.22), b.glass)
            .flat()
            .taper(&shine, 0.09, 0.09, mix(b.glass, WHITE, 0.7))
            .flat();
    }
    fx.tool(t);
    if spin < 0.94 {
        return;
    }
    let of = |y: f64| up(place.point((0.0, y)), FLAT_H);
    fx.instrument(1 - s.side, of(-0.6), 0.9 * k, roll);
    // (a blink now and then: it is still somebody)
    let blink = (s.b - 1.8 - 0.14 * i as f64).rem_euclid(1.0) < 0.09;
    let e = Eyes {
        open: if blink { 0.0 } else { 1.0 },
        wide: 1.15,
        ..Eyes::to(
            match s.b {
                b if b < 2.7 => (0.0, 0.0),
                b if b < 3.45 => (0.0, 0.9),
                _ => (0.0, 0.0),
            },
            lid(b.glass),
        )
    };
    e.draw(fx, of(0.2), 1.3 * k, roll);
}

/// What is left of one that is gone, on its spring: a torn half disc of paper with one eye. It looks round for the other half
/// from the beat `from` on, and folds itself away.
fn torn(fx: &mut Fx, s: &Strike, foot: P, glass: Col, from: f64) {
    let up_ = pop(s.on(from, from + 0.22));
    let away = ei(s.on(from + 0.62, from + 0.86));
    if up_ <= 0.0 || away >= 1.0 {
        return;
    }
    let swing = 0.22 * ring(s.since(from + 0.15), 2.0, 0.8);
    // (low, and to the shooter's side: its instrument flies off over it)
    let foot = (foot.0 - 0.75 * s.dir(), foot.1);
    let high = 1.1 * up_ * (1.0 - away) + 0.2 * ring(s.since(from + 0.22), 3.0, 0.6);
    let head = (foot.0 + 1.2 * sin(swing), foot.1 - high - 1.0 + 0.9 * away);
    paper_spring(fx, foot, (head.0, head.1 + 1.0));
    // (it folds in the middle, once it has seen enough)
    let place = Place::facing(up(head, FLAT_H), swing).scaled(1.0, (1.0 - away).max(0.06));
    let half = |r: f64, tear: f64| -> Vec<P> {
        let mut all: Vec<P> = (0..=20)
            .map(|k| PI * (0.96 + 1.18 * f64::from(k) / 20.0))
            .map(|a| (r * cos(a), r * sin(a)))
            .collect();
        all.extend(
            [0.62, 0.2, 0.42, 0.0, 0.26, -0.04, 0.2]
                .into_iter()
                .enumerate()
                .map(|(k, y)| {
                    let u = (k as f64 + 0.5) / 7.0;
                    (r * lerp(0.86, -0.92, u), tear + y)
                }),
        );
        all
    };
    let mut t = Tool::new(place);
    t.slab(&grown(&half(1.42, 0.2), 0.13), INK)
        .flat()
        .slab(&half(1.42, 0.2), WHITE)
        .flat()
        .slab(&half(1.2, 0.0), glass)
        .flat();
    // the one eye: to the one side, to the other, and at us
    let look = match s.b - from {
        b if b < 0.24 => (0.0, 0.0),
        b if b < 0.4 => (-0.2, 0.05),
        b if b < 0.56 => (0.2, 0.05),
        _ => (0.0, -0.1),
    };
    let c = (0.0, -0.42);
    t.dot(c, 0.56, INK).flat().dot(c, 0.48, WHITE).flat();
    t.dot((c.0 + look.0, c.1 + look.1), 0.2, INK).flat();
    fx.tool(t);
}

/// What the book leaves: the crease of its fold, and the slits its figures stood in.
fn creased(fx: &mut Fx, s: &Strike) {
    let b = Book::under(s);
    let x = b.foot.0;
    let a = seg(s.b, 3.9, 4.3);
    if a <= 0.0 {
        return;
    }
    let mut pen = fx.paper();
    pen.line((x, b.top), (x, b.low), 0.16, CREAM, 0.7 * a);
    pen.line((x + 0.14, b.top), (x + 0.14, b.low), 0.1, INK, 0.5 * a);
    for (x, y) in seats(s) {
        let y = y + 1.72;
        pen.line((x - 1.3, y), (x + 1.3, y), 0.2, INK, 0.7 * a);
        pen.line((x - 1.3, y + 0.14), (x + 1.3, y + 0.14), 0.1, CREAM, 0.8 * a);
    }
}
