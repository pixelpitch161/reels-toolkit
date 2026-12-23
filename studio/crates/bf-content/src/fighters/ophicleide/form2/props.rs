//! Everything the snake plays its parts with: the tree and its garden, the apple, the fig leaf, the cloud and its bolt, the cup, and
//! the small things (a star of impact, chips of stone, tears, smoke, eyes in the dark, a fan turned to stone). Each has an origin of
//! its own, named in its first line, and is drawn round the pixel `at`.

use std::f64::consts::PI;

use bf_core::dmath as dm;

use super::body::{Node, Paint, Skin, tube};
use super::canvas::{BARK, BRASS, Canvas, K, Pt, Rgb, STONE, TEAR, TEAR_EDGE, WHITE, whole};

/// A circle of twelve points, in percent.
const RING: [Pt; 12] = [
    (100, 0),
    (87, 50),
    (50, 87),
    (0, 100),
    (-50, 87),
    (-87, 50),
    (-100, 0),
    (-87, -50),
    (-50, -87),
    (0, -100),
    (50, -87),
    (87, -50),
];

/// `n` hundredths of `v`, rounded down.
const fn per(v: i32, n: i32) -> i32 {
    (v * n).div_euclid(100)
}

/// The points `p` moved to `at`.
fn off(at: Pt, p: &[Pt]) -> Vec<Pt> {
    p.iter().map(|q| (at.0 + q.0, at.1 + q.1)).collect()
}

// ---- the tree ----------------------------------------------------------------------------------------------------------------

type Leaves = [Rgb; 6];
const GREEN: Leaves = [
    [12, 34, 18],
    [28, 70, 34],
    [48, 104, 44],
    [78, 142, 54],
    [122, 182, 72],
    [180, 216, 104],
];
const BROWN: Leaves = [
    [26, 20, 14],
    [66, 46, 24],
    [98, 66, 30],
    [132, 92, 38],
    [166, 122, 54],
    [200, 158, 80],
];
/// The balls of leaves, back to front: x, y, radius.
const CROWN: [(i32, i32, i32); 7] = [
    (-46, -108, 24),
    (52, -106, 25),
    (-22, -92, 18),
    (24, -90, 17),
    (-26, -134, 26),
    (28, -134, 27),
    (0, -114, 28),
];
const FLECK: [Pt; 9] = [
    (-9, -6),
    (4, -11),
    (9, 2),
    (-3, 5),
    (-12, 3),
    (12, -6),
    (0, -3),
    (6, 9),
    (-7, 11),
];
const FLOWERS: [Pt; 10] = [
    (-60, 18),
    (-34, 34),
    (10, 40),
    (48, 30),
    (70, 8),
    (56, -22),
    (20, 22),
    (-14, 20),
    (34, -34),
    (-78, 2),
];

/// The patch of grass round the tree, `rx` and `ry` to each side of its middle `at`; `dead` when the bolt has been. `on` says where
/// there is floor.
pub(super) fn garden(c: &mut Canvas, at: Pt, rx: i32, ry: i32, dead: bool, on: impl Fn(i32, i32) -> bool) {
    let hue: [Rgb; 4] = if dead {
        [[34, 28, 22], [84, 74, 46], [104, 92, 58], [122, 110, 70]]
    } else {
        [[30, 54, 24], [70, 124, 44], [98, 160, 56], [132, 190, 70]]
    };
    let (x, y) = at;
    let ellipse = |c: &mut Canvas, x: i32, y: i32, a: i32, b: i32, col: Rgb| {
        for j in -b..=b {
            for i in (-a..=a).filter(|i| i * i * b * b + j * j * a * a <= a * a * b * b) {
                if on(x + i, y + j) {
                    c.px(x + i, y + j, col);
                }
            }
        }
    };
    for n in 0..36 {
        // the scallops: tufts on the rim
        let t = f64::from(n) * PI / 18.0;
        let (a, b) = (
            whole(dm::cos(t) * f64::from(rx - 3)),
            whole(dm::sin(t) * f64::from(ry - 2)),
        );
        ellipse(c, x + a, y + b, 6, 4, hue[0]);
    }
    ellipse(c, x, y, rx - 1, ry - 1, hue[0]);
    ellipse(c, x, y, rx - 4, ry - 3, hue[1]);
    ellipse(c, x, y, per(rx, 72), per(ry, 72), hue[2]);
    for j in ((-ry * 7).div_euclid(10)..ry * 7 / 10).step_by(6) {
        for i in ((-rx * 6).div_euclid(10) + j.rem_euclid(4) * 2..rx * 6 / 10).step_by(11) {
            let far = i * i * 100 / (rx * rx).max(1) + j * j * 100 / (ry * ry).max(1);
            if far < 40 && on(x + i, y + j) {
                c.line((x + i, y + j), (x + i, y + j - 2), hue[3], 1);
            }
        }
    }
    for (n, (i, j)) in FLOWERS.iter().enumerate().filter(|_| !dead) {
        let (i, j) = (x + (i * rx).div_euclid(104), y + (j * ry).div_euclid(60));
        if on(i, j) {
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                c.px(i + a, j + b, [WHITE, [255, 180, 210], [255, 226, 90]][n % 3]);
            }
            c.px(i, j, [230, 140, 30]);
        }
    }
}

/// One ball of leaves of radius `r` round `at`; its outline is drawn before it, by [`crown`].
fn blob(c: &mut Canvas, at: Pt, r: i32, p: &Leaves) {
    let (x, y) = at;
    for (lev, (q, ox, oy)) in [(100, 0, 0), (84, -6, -8), (60, -16, -20), (34, -26, -34)]
        .into_iter()
        .enumerate()
    {
        let (x, y) = (x + per(r, ox), y + per(r, oy));
        c.puff(x, y, r * q * 86 / 10_000, p[1 + lev]);
        for (a, b) in RING {
            let at = |v: i32, flat: i32| (v * r * q * flat).div_euclid(1_000_000);
            c.puff(
                x + at(a, 80),
                y + at(b, 70),
                per(r, if lev == 0 { 22 } else { 17 }),
                p[1 + lev],
            );
        }
    }
    for (a, b) in FLECK {
        let (x, y) = (x + (a * r).div_euclid(24), y + (b * r).div_euclid(24));
        if let Some(n) = c.get(x, y).and_then(|k| p.iter().position(|v| *v == k)) {
            c.line((x, y), (x + 2, y - 1), p[(n + 1).min(5)], 1);
            c.px(x + 1, y + 1, p[n.saturating_sub(1)]);
        }
    }
}

/// The leaves, seen from the foot of the trunk `at`. `dead`: brown.
pub(super) fn crown(c: &mut Canvas, at: Pt, dead: bool) {
    let p = if dead { &BROWN } else { &GREEN };
    for (x, y, r) in CROWN {
        for (a, b) in RING {
            let at = (
                at.0 + x + (a * r * 86).div_euclid(10_000),
                at.1 + y + (b * r * 74).div_euclid(10_000),
            );
            c.puff(at.0, at.1, per(r, 32) + 2, p[0]);
        }
    }
    for (x, y, r) in CROWN {
        blob(c, (at.0 + x, at.1 + y), r, p);
    }
}

fn wood(c: &mut Canvas, at: Pt, p: &[(i32, i32, i32)]) {
    let node = |&(a, b, r): &(i32, i32, i32)| Node::new(f64::from(at.0 + a), f64::from(at.1 + b), 0.0, f64::from(r));
    let how = Paint {
        skin: Skin::Bark,
        ..Paint::default()
    };
    tube(c, &p.iter().map(node).collect::<Vec<_>>(), &how);
}

/// The trunk with its roots, from its foot `at`. Draw it, then [`branches`], then [`crown`]; the snake's loops behind it before,
/// those in front of it after.
pub(super) fn trunk(c: &mut Canvas, at: Pt) {
    wood(c, at, &[(20, 9, 3), (9, 3, 7), (3, -12, 9)]);
    wood(c, at, &[(2, 13, 3), (1, 2, 8), (0, -14, 9)]);
    wood(
        c,
        at,
        &[
            (-14, 8, 5),
            (-6, 2, 9),
            (0, -20, 13),
            (1, -50, 11),
            (-2, -80, 11),
            (4, -110, 9),
        ],
    );
    for (a, b, d) in [(-3, -22, 9), (3, -34, 10), (-2, -48, 8), (2, -14, 7), (4, -60, 7)] {
        c.line((at.0 + a, at.1 + b), (at.0 + a + 1, at.1 + b - d), BARK[2], 1); // cracks in the bark
    }
}

/// The two branches that carry the crown, from the foot of the trunk `at`.
pub(super) fn branches(c: &mut Canvas, at: Pt) {
    wood(c, at, &[(0, -66, 8), (22, -86, 6), (50, -96, 4)]);
    wood(c, at, &[(0, -72, 7), (-24, -90, 5), (-46, -98, 4)]);
}

// ---- the apple ---------------------------------------------------------------------------------------------------------------

/// How much of the apple there is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Bite {
    Whole,
    /// A white corner.
    Bitten,
    Core,
}

const APPLE_EDGE: Rgb = [48, 6, 12];
const FLESH: Rgb = [250, 236, 190];
const TWIG: Rgb = [60, 36, 16];

/// The apple, its middle at `at`, 20 x 24 px with its stalk (whose tip is at (1, -11)) and leaf.
pub(super) fn apple(c: &mut Canvas, at: Pt, left: Bite) {
    let ((x, y), o) = (at, APPLE_EDGE);
    if left == Bite::Core {
        c.mass(
            &off(at, &[(-4, -6), (4, -6), (1, 0), (4, 6), (-4, 6), (-1, 0)]),
            FLESH,
            o,
        );
        c.line((x - 4, y - 6), (x + 4, y - 6), [214, 28, 40], 2);
        c.line((x - 4, y + 7), (x + 4, y + 7), [200, 22, 38], 2);
        c.px(x, y, [90, 50, 20]);
        c.line((x, y - 7), (x + 1, y - 11), TWIG, 2);
        return;
    }
    for (a, b, r) in [(-3, 0, 7), (3, 0, 7), (0, 3, 6)] {
        c.disc(x + a, y + b, r, o);
    }
    c.disc(x - 3, y, 6, [214, 28, 40]);
    c.disc(x + 3, y, 6, [190, 18, 36]);
    c.disc(x, y + 3, 5, [200, 22, 38]);
    c.disc(x - 3, y - 1, 3, [238, 60, 58]);
    c.rect(x - 6, y - 4, x - 5, y - 3, [255, 240, 235]);
    c.line((x, y - 6), (x + 1, y - 11), TWIG, 2);
    c.mass(
        &off(at, &[(2, -9), (7, -13), (9, -9), (5, -7)]),
        [96, 190, 64],
        [20, 52, 20],
    );
    if left == Bite::Bitten {
        c.disc(x + 8, y - 1, 5, o);
        c.disc(x + 9, y - 1, 4, FLESH);
        for (a, b) in [(7, -3), (6, 0), (7, 3)] {
            c.px(x + a, y + b, o);
        }
    }
}

/// The piece that is missing from the apple, 11 x 10 px, its middle at `at`: it lies in the enemy's glass.
pub(super) fn crumb(c: &mut Canvas, at: Pt) {
    c.mass(
        &off(at, &[(-4, -2), (0, -4), (4, -1), (3, 3), (-2, 4), (-4, 1)]),
        FLESH,
        APPLE_EDGE,
    );
    c.path(&off(at, &[(4, -1), (3, 3), (-2, 4)]), [214, 28, 40], 2);
    c.rect(at.0 - 2, at.1 - 2, at.0 - 1, at.1 - 1, WHITE);
}

/// The stalk and leaf that make a ball a fruit, from the top of its ring `at` (28 px over its middle).
pub(super) fn stalk(c: &mut Canvas, at: Pt) {
    let (x, y) = at;
    c.line(at, (x + 2, y - 10), [20, 12, 6], 4);
    c.line(at, (x + 2, y - 10), [130, 84, 40], 2);
    c.mass(
        &off(at, &[(3, -7), (8, -13), (15, -15), (21, -11), (16, -5), (9, -3)]),
        [96, 196, 72],
        [16, 50, 20],
    );
    c.poly(&off(at, &[(4, -7), (9, -12), (15, -14), (19, -11)]), [142, 226, 100]);
    c.line((x + 5, y - 7), (x + 18, y - 11), [208, 244, 160], 1);
}

/// One falling leaf, about 11 x 9 px, its middle at `at`. It has four turns; `brown` when the bolt has been.
pub(super) fn leaf(c: &mut Canvas, at: Pt, turn: usize, brown: bool) {
    const SHAPES: [[Pt; 6]; 4] = [
        [(-5, 1), (-2, -3), (3, -3), (5, -1), (2, 2), (-2, 3)],
        [(-2, -5), (2, -3), (3, 2), (0, 5), (-3, 2), (-3, -2)],
        [(5, 2), (1, -2), (-3, -3), (-5, -1), (-2, 2), (2, 3)],
        [(-5, 0), (-1, -1), (4, -1), (5, 0), (2, 1), (-3, 1)],
    ];
    const VEINS: [[Pt; 2]; 4] = [
        [(-4, 1), (4, -1)],
        [(-2, -4), (0, 4)],
        [(4, 2), (-4, -1)],
        [(-4, 0), (4, 0)],
    ];
    let [edge, face, vein] = if brown {
        [BROWN[0], BROWN[3], BROWN[5]]
    } else {
        [GREEN[0], [96, 190, 64], [190, 236, 130]]
    };
    c.mass(&off(at, &SHAPES[turn % 4]), face, edge);
    c.path(&off(at, &VEINS[turn % 4]), vein, 1);
}

/// The fig leaf's round lobes: x, y, radius.
const FIG: [(i32, i32, i32); 11] = [
    (0, 1, 8),
    (0, 9, 7),
    (0, 14, 6),
    (-10, 5, 6),
    (-14, 7, 5),
    (10, 5, 6),
    (14, 7, 5),
    (-9, -5, 6),
    (-12, -7, 4),
    (9, -5, 6),
    (12, -7, 4),
];

/// The fig leaf, 41 x 39 px, its middle at `at`. Hang it 36 px under a ball's middle: the stalk hides under the number.
pub(super) fn fig_leaf(c: &mut Canvas, at: Pt) {
    const O: Rgb = [10, 40, 18];
    const VEIN: Rgb = [206, 240, 150];
    let (x, y) = at;
    c.line((x, y - 8), (x, y - 15), O, 4);
    c.line((x, y - 8), (x, y - 15), [96, 140, 60], 2);
    for (d, less, col) in [(0, -1, O), (0, 0, [52, 132, 48]), (1, 1, [78, 172, 62])] {
        for (a, b, r) in FIG {
            c.puff(x + a - d, y + b - d, r - less, col);
        }
    }
    for (a, b, r) in FIG.into_iter().filter(|f| f.0 <= 0) {
        c.puff(x + a - 2, y + b - 2, r - 3, [124, 212, 88]);
    }
    for (a, b) in [(0, 17), (-15, 8), (15, 8), (-12, -8), (12, -8)] {
        c.line((x, y - 3), (x + a, y + b), VEIN, 1);
    }
    for (a, b) in [(-3, 9), (3, 9)] {
        c.line((x, y + 5), (x + a, y + b), VEIN, 1);
    }
}

// ---- the weather -------------------------------------------------------------------------------------------------------------

const PUFFS: [(i32, i32, i32); 8] = [
    (-60, 8, 20),
    (-34, -6, 26),
    (0, -12, 30),
    (36, -4, 25),
    (62, 10, 18),
    (0, 12, 22),
    (-28, 16, 18),
    (30, 16, 18),
];

/// The thundercloud, its middle at `at`: 165 x 81 px at `k` = 100 percent (40 to 100 while it slides in).
pub(super) fn cloud(c: &mut Canvas, at: Pt, k: i32) {
    let (x, y) = at;
    let s = |v: i32| per(v, k);
    for (a, b, r) in PUFFS {
        c.puff(x + s(a), y + s(b), s(r) + 2, [16, 14, 30]);
    }
    for (a, b, r) in PUFFS {
        c.puff(x + s(a), y + s(b), s(r), [62, 60, 88]);
    }
    for (a, b, r) in &PUFFS[..5] {
        c.puff(
            x + s(*a) - s(*r) / 6,
            y + s(*b) - s(*r) / 4,
            s(*r) * 2 / 3,
            [96, 96, 128],
        );
    }
    for (a, b, r) in &PUFFS[1..4] {
        c.puff(
            x + s(*a) - s(*r) / 4,
            y + s(*b) - s(*r) / 2,
            s(*r) * 2 / 5,
            [142, 144, 174],
        );
    }
}

/// The bolt, from `from` under the cloud to its tip `to` on the floor.
pub(super) fn bolt(c: &mut Canvas, from: Pt, to: Pt) {
    // pixels sideways, percent of the way
    const OUT: [Pt; 11] = [
        (-10, 0),
        (-24, 32),
        (-6, 34),
        (-20, 66),
        (-2, 68),
        (0, 100),
        (12, 58),
        (-4, 56),
        (14, 24),
        (-2, 22),
        (12, 0),
    ];
    const IN: [Pt; 11] = [
        (-5, 0),
        (-17, 29),
        (-1, 31),
        (-13, 62),
        (1, 66),
        (0, 94),
        (6, 60),
        (-8, 58),
        (7, 27),
        (-7, 25),
        (6, 0),
    ];
    let way = |p: [Pt; 11]| p.map(|(a, q)| (from.0 + per(to.0 - from.0, q) + a, from.1 + per(to.1 - from.1, q)));
    c.mass(&way(OUT), [255, 226, 90], [20, 16, 40]);
    c.poly(&way(IN), [255, 254, 230]);
}

/// The burnt star where the bolt hit, its middle at `at`.
pub(super) fn scorch(c: &mut Canvas, at: Pt) {
    for (r, col) in [
        (34, [20, 12, 16]),
        (24, [48, 26, 24]),
        (12, [255, 170, 60]),
        (7, [255, 244, 190]),
    ] {
        let mut p = RING;
        for (i, q) in p.iter_mut().enumerate() {
            let far = if i % 2 == 1 { 125 } else { 80 };
            *q = (
                at.0 + (q.0 * r * far).div_euclid(10_000),
                at.1 + (q.1 * r * 62 * far).div_euclid(1_000_000),
            );
        }
        c.poly(&p, col);
    }
}

/// Smoke over the place `at` the bolt hit: `k` from 0 (it bursts out) to 100 (gone). One cloud: it swells, lifts off the floor, rises
/// 40 px and thins out.
pub(super) fn smoke(c: &mut Canvas, at: Pt, k: i32) {
    // sideways, up, radius
    const WISPS: [(i32, i32, i32); 12] = [
        (-30, 0, 9),
        (29, -1, 10),
        (-18, 3, 11),
        (17, 3, 11),
        (0, 4, 12),
        (-23, -9, 10),
        (23, -10, 11),
        (-10, -9, 14),
        (10, -11, 13),
        (-14, -21, 10),
        (13, -23, 9),
        (0, -26, 12),
    ];
    let k = k.clamp(0, 100);
    // out fast, then slower and slower
    let out = 100 - per(100 - k, per(100 - k, 100 - k));
    let puffs = WISPS.map(|(a, b, r)| {
        // the lowest leave the floor last and are the first to be used up
        let low = (b + 26).max(0);
        let size = 45 + per(out, 65) - per((k - 35).max(0), low * 9);
        (
            at.0 + per(a, 35 + out * 7 / 10),
            at.1 + per(b, 35 + out * 7 / 10) - per(40, per(k, k)),
            per(r, size),
        )
    });
    let mut own = Canvas::new(at.0 - 70, at.1 - 100, 141, 130);
    own.billow(&puffs, [[74, 68, 82], [116, 110, 124], [156, 150, 162]]);
    own.fade((100 - (k - 25).max(0) * 4 / 3) as u32, 100);
    c.stamp(&own);
}

// ---- the prize ---------------------------------------------------------------------------------------------------------------

const SILVER: [Rgb; 6] = [
    [24, 28, 40],
    [70, 78, 98],
    [120, 130, 150],
    [176, 186, 204],
    [222, 230, 240],
    [255, 255, 255],
];

/// The winner's cup, 43 x 43 px with its two handles, from the middle of its foot on the floor `at`.
pub(super) fn cup(c: &mut Canvas, at: Pt) {
    let ((x, y), k) = (at, SILVER);
    for s in [-1, 1] {
        let ear = [(11, -34), (17, -35), (19, -31), (18, -25), (12, -20)].map(|(a, b)| (x + s * a, y + b));
        c.path(&ear, k[0], 5);
        c.path(&ear, if s < 0 { k[3] } else { k[2] }, 3);
        c.path(&ear[..3], k[4], 1);
    }
    let bowl = [
        (-12, -38),
        (12, -38),
        (11, -26),
        (7, -18),
        (3, -14),
        (-3, -14),
        (-7, -18),
        (-11, -26),
    ];
    c.mass(&off(at, &bowl), k[3], k[0]);
    c.poly(
        &off(at, &[(4, -37), (12, -37), (10, -26), (6, -18), (3, -15), (4, -26)]),
        k[2],
    );
    c.poly(&off(at, &[(-10, -36), (-6, -36), (-5, -22), (-8, -25)]), k[5]);
    c.mass(&off(at, &[(-13, -40), (13, -40), (13, -37), (-13, -37)]), k[4], k[0]);
    c.mass(&off(at, &[(-2, -13), (2, -13), (3, -6), (-3, -6)]), k[3], k[0]);
    c.mass(&off(at, &[(-10, -5), (10, -5), (12, 0), (-12, 0)]), k[2], k[0]);
    c.line((x - 9, y - 4), (x + 4, y - 4), k[4], 1);
}

// ---- hits and small things ---------------------------------------------------------------------------------------------------

/// A star of impact of radius `r` with `n` points, turned by `turn`, its middle at `at`.
pub(super) fn star(c: &mut Canvas, at: Pt, r: i32, turn: f64, n: i32) {
    for (r, col) in [(r + 2, [30, 16, 8]), (r, [255, 200, 60]), (r * 2 / 3, [255, 250, 220])] {
        let tip = |i: i32| {
            let q = f64::from(if i % 2 == 0 { r } else { per(r, 60) });
            let a = turn + f64::from(i) * PI / f64::from(n);
            (
                whole(f64::from(at.0) + dm::cos(a) * q),
                whole(f64::from(at.1) + dm::sin(a) * q * 0.92),
            )
        };
        c.poly(&(0..2 * n).map(tip).collect::<Vec<_>>(), col);
    }
}

/// Fourteen chips of stone that fly from the statue bursting at `at`; `k`: how far, in percent.
pub(super) fn chips(c: &mut Canvas, at: Pt, k: i32) {
    const FLY: [(i32, i32, i32); 14] = [
        (-42, -20, 7),
        (-30, -38, 5),
        (-8, -46, 8),
        (18, -42, 5),
        (40, -26, 6),
        (46, 2, 5),
        (36, 26, 7),
        (10, 38, 5),
        (-16, 36, 7),
        (-40, 16, 6),
        (-54, -2, 4),
        (28, -54, 4),
        (-24, -58, 4),
        (58, -14, 3),
    ];
    for (i, (a, b, r)) in FLY.into_iter().enumerate() {
        let (x, y, h, third) = (
            at.0 + per(a, k),
            at.1 + per(b, k),
            (-r).div_euclid(2),
            (-r).div_euclid(3),
        );
        let p: Vec<Pt> = match i % 3 {
            0 => vec![(-r, 1), (third, -r), (r, h), (r / 2, r)],
            1 => vec![(-r, h), (r / 2, -r), (r, r / 2), (third, r)],
            _ => vec![(-r, 0), (0, -r), (r, 0), (r / 3, r), (h, r / 2)],
        };
        let p = off((x, y), &p);
        c.mass(&p, STONE[5], STONE[0]);
        c.line(p[0], p[1], STONE[7], 1);
    }
}

/// The rattle: two arcs on either side of the ball whose middle is `at`.
pub(super) fn shake(c: &mut Canvas, at: Pt) {
    for s in [-1, 1] {
        for (col, w, less) in [(K, 4, 0), (BRASS[7], 2, 1)] {
            for (r, h) in [(33, 9 - less), (39, 13 - less)] {
                let arc = (-h..=h).map(|t| (at.0 + s * (r - t * t * 3 / 100), at.1 + t));
                c.path(&arc.collect::<Vec<_>>(), col, w);
            }
        }
    }
}

/// A tear, 7 x 11 px, its round bottom at `at`.
pub(super) fn drop(c: &mut Canvas, at: Pt) {
    let (x, y) = at;
    c.disc(x, y, 3, TEAR_EDGE);
    c.line((x, y - 2), (x, y - 6), TEAR_EDGE, 3);
    c.disc(x, y, 2, TEAR);
    c.line((x, y - 2), (x, y - 5), TEAR, 1);
    c.px(x - 1, y - 1, WHITE);
}

/// A tear that has only just begun, 4 x 5 px, its bottom at `at`: it stands in the corner of an eye.
pub(super) fn small_tear(c: &mut Canvas, at: Pt) {
    let (x, y) = at;
    c.rect(x - 1, y - 3, x + 2, y + 1, TEAR_EDGE);
    c.rect(x, y - 2, x + 1, y, TEAR);
    c.px(x, y - 2, WHITE);
}

/// Two yellow eyes in the dark, 25 x 9 px, the middle between them at `at`. `open`: 0 shut (nothing), 1 a slit, 2 open.
pub(super) fn night_eyes(c: &mut Canvas, at: Pt, open: u8) {
    const YELLOW: Rgb = [255, 206, 40];
    let (x, y) = at;
    for s in [-1, 1] {
        let x = x + s * 7;
        match open {
            0 => {}
            1 => c.path(&[(x - 4 * s, y + 1), (x + 4 * s, y - 1)], [196, 150, 30], 1),
            _ => {
                let eye =
                    [(-4, 1), (-1, -1), (3, -3), (4, -1), (3, 2), (0, 3), (-3, 3)].map(|(a, b)| (x + a * s, y + b));
                c.poly(&eye, YELLOW);
                c.rect(x + s.min(0), y - 1, x + s.max(0), y + 2, [16, 10, 4]);
                c.px(x - 2, y, [255, 246, 170]);
            }
        }
    }
}

/// A spectator turned to stone with the arms up, about 19 x 24 px, from the middle of its hem `at`. Three `kind`s.
pub(super) fn stone_fan(c: &mut Canvas, at: Pt, kind: usize) {
    let (x, y) = at;
    // the elbow and the hand of the left and the right arm; how the head sits
    let (left, right, lean): ([Pt; 2], [Pt; 2], i32) = [
        ([(-9, -12), (-8, -21)], ([(9, -12), (8, -21)]), 0),
        ([(-9, -13), (-7, -23)], ([(10, -10), (11, -17)]), 1),
        ([(-10, -10), (-12, -16)], ([(9, -13), (6, -23)]), -1),
    ][kind % 3];
    let arms = [(left, (-5, -7)), (right, (5, -7))].map(|([elbow, hand], shoulder)| off(at, &[shoulder, elbow, hand]));
    for a in &arms {
        c.path(a, STONE[0], 4);
    }
    c.mass(
        &off(
            at,
            &[(-7, 0), (-7, -5), (-5, -8), (-2, -9), (2, -9), (5, -8), (7, -5), (7, 0)],
        ),
        STONE[3],
        STONE[0],
    );
    c.poly(&off(at, &[(-6, 0), (-6, -5), (-4, -7), (-2, -7), (-3, 0)]), STONE[5]);
    for a in &arms {
        c.path(a, STONE[4], 2);
        c.rect(a[2].0 - 1, a[2].1 - 1, a[2].0, a[2].1, STONE[7]);
    }
    c.puff(x + lean, y - 14, 5, STONE[0]);
    c.puff(x + lean, y - 14, 4, STONE[4]);
    c.puff(x + lean - 1, y - 15, 2, STONE[6]);
    c.rect(x + lean, y - 13, x + lean + 1, y - 12, STONE[0]); // the mouth, still cheering
}
