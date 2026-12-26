//! What the Clarinet's moves are played with: wooden chess pieces, and a cat's paw as big as a car.

use crate::fighters::prelude::*;

/// Cream wood: light, middle and dark, and the dark wood of a mane.
const CREAM: [V3; 3] = [[255.0, 247.0, 222.0], [240.0, 216.0, 168.0], [204.0, 166.0, 112.0]];
const MANE: V3 = [138.0, 84.0, 50.0];
const EYE: V3 = [38.0, 26.0, 40.0];
/// The queen's wood is lavender.
pub const LAVENDER: V3 = [184.0, 146.0, 255.0];
const QUEEN: [V3; 3] = [[226.0, 208.0, 255.0], [180.0, 142.0, 250.0], [126.0, 90.0, 204.0]];

/// The head and neck of a chess knight on its collar at `at`, `size` of its size (100 high). It looks to the right, or with
/// `right` below 0 to the left, and leans by `roll`.
pub fn horse(at: P3, right: f64, size: f64, roll: f64) -> Tool {
    let mut t = Tool::sized(Place::facing(at, roll), size);
    let to = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> { pts.iter().map(|p| (p.0 * right, p.1)).collect() };
    // the teeth of its mane, behind everything
    for tooth in [
        [(-22.0, -2.0), (-44.0, 8.0), (-28.0, 22.0)],
        [(-28.0, 16.0), (-49.0, 28.0), (-30.0, 42.0)],
        [(-28.0, 36.0), (-47.0, 52.0), (-24.0, 60.0)],
        [(-26.0, 54.0), (-38.0, 73.0), (-12.0, 74.0)],
        [(-16.0, 70.0), (-20.0, 91.0), (2.0, 82.0)],
    ] {
        t.slab(&to(&tooth), MANE);
    }
    t.slab(
        &to(&[
            (-27.0, 0.0),
            (-33.0, 18.0),
            (-34.0, 38.0),
            (-27.0, 58.0),
            (-14.0, 74.0),
            (-4.0, 80.0),
            (1.0, 101.0),
            (11.0, 82.0),
            (22.0, 76.0),
            (38.0, 60.0),
            (54.0, 47.0),
            (61.0, 36.0),
            (57.0, 25.0),
            (46.0, 20.0),
            (36.0, 25.0),
            (24.0, 36.0),
            (11.0, 37.0),
            (7.0, 27.0),
            (13.0, 14.0),
            (27.0, 0.0),
        ]),
        CREAM[1],
    );
    // the shade under its jaw and down its chest, the light on its brow and nose
    t.slab(
        &to(&[
            (36.0, 25.0),
            (24.0, 36.0),
            (11.0, 37.0),
            (4.0, 44.0),
            (18.0, 48.0),
            (34.0, 38.0),
            (46.0, 30.0),
            (46.0, 20.0),
        ]),
        CREAM[2],
    );
    t.slab(
        &to(&[
            (11.0, 37.0),
            (7.0, 27.0),
            (13.0, 14.0),
            (27.0, 0.0),
            (10.0, 0.0),
            (-3.0, 15.0),
            (-5.0, 32.0),
            (4.0, 44.0),
        ]),
        CREAM[2],
    );
    t.slab(
        &to(&[
            (4.0, 80.0),
            (11.0, 82.0),
            (22.0, 76.0),
            (38.0, 60.0),
            (54.0, 47.0),
            (48.0, 43.0),
            (32.0, 54.0),
            (18.0, 67.0),
        ]),
        CREAM[0],
    );
    t.slab(
        &to(&[
            (-20.0, 4.0),
            (-26.0, 20.0),
            (-26.0, 38.0),
            (-19.0, 54.0),
            (-13.0, 50.0),
            (-18.0, 36.0),
            (-17.0, 20.0),
            (-11.0, 4.0),
        ]),
        CREAM[0],
    );
    t.slab(&to(&[(0.0, 82.0), (2.0, 95.0), (8.0, 82.0)]), CREAM[2]);
    t.dot((17.0 * right, 61.0), 6.8, EYE)
        .dot((19.4 * right, 63.4), 2.5, WHITE);
    t.dot((52.0 * right, 35.0), 3.2, EYE);
    t.rod((47.0 * right, 24.5), (36.0 * right, 32.0), 1.7, EYE);
    t.oval((0.0, -2.0), 36.0, 11.0, CREAM[2])
        .oval((0.0, 1.5), 32.0, 8.0, CREAM[0]);
    t
}

/// A little pawn that stands on `at`, 60 high, leaning by `roll`, `k` (1: as it is) high and the wider the lower it is. It has a
/// spear on its `right` (1 or -1) shoulder, or thrusts it that way on the page (an angle, and how far out, 0 to 1).
pub fn pawn(at: P3, k: f64, roll: f64, right: f64, thrust: Option<(f64, f64)>) -> Tool {
    let mut t = Tool::new(Place::facing(at, roll));
    let w = 2.0 - k.clamp(0.4, 1.4);
    let p = |x: f64, y: f64| (x * w, y * k);
    let body = [
        (-20.0, 5.0),
        (-12.0, 14.0),
        (-7.0, 32.0),
        (-10.0, 36.0),
        (10.0, 36.0),
        (7.0, 32.0),
        (12.0, 14.0),
        (20.0, 5.0),
    ];
    t.oval(p(0.0, 5.0), 22.0 * w, 8.0 * k, CREAM[2]);
    t.slab(&body.map(|q| p(q.0, q.1)), CREAM[1]);
    t.slab(
        &[
            p(4.0, 34.0),
            p(10.0, 36.0),
            p(7.0, 32.0),
            p(12.0, 14.0),
            p(20.0, 5.0),
            p(8.0, 5.0),
            p(5.0, 14.0),
            p(2.0, 32.0),
        ],
        CREAM[2],
    );
    t.slab(
        &[
            p(-15.0, 6.0),
            p(-9.0, 15.0),
            p(-5.0, 31.0),
            p(-2.0, 31.0),
            p(-4.0, 15.0),
            p(-8.0, 6.0),
        ],
        CREAM[0],
    );
    t.oval(p(0.0, 37.0), 13.0 * w, 5.0 * k, CREAM[2])
        .oval(p(0.0, 38.5), 11.0 * w, 3.6 * k, CREAM[0]);
    t.oval(p(0.0, 50.0), 13.0 * w, 13.0 * k, CREAM[1]);
    t.oval(p(-4.0, 54.0), 6.0 * w, 5.0 * k, CREAM[0]);
    let (hand, way, out) = match thrust {
        Some((way, out)) => ((4.0 * right, 22.0 * k), way, 26.0 + 34.0 * out),
        None => ((17.0 * right * w, 26.0 * k), dmath::PI / 2.0 - 0.12 * right, 34.0),
    };
    let to = |r: f64, side: f64| {
        let (c, s) = (dmath::cos(way), dmath::sin(way));
        (hand.0 + r * c - side * s, hand.1 + r * s + side * c)
    };
    t.rod(to(-22.0, 0.0), to(out, 0.0), 2.8, MANE);
    t.slab(
        &[to(out - 2.0, 7.5), to(out + 18.0, 0.0), to(out - 2.0, -7.5)],
        [214.0, 224.0, 240.0],
    );
    t
}

/// The queen on `at`, `k` of her 136 high, leaning by `roll`.
pub fn queen(at: P3, k: f64, roll: f64) -> Tool {
    let mut t = Tool::sized(Place::facing(at, roll), 1.0);
    let w = lerp(1.35, 1.0, k.min(1.0));
    let p = |x: f64, y: f64| (x * w, y * k);
    t.oval(p(0.0, 7.0), 36.0 * w, 12.0 * k, QUEEN[2])
        .oval(p(0.0, 11.0), 32.0 * w, 9.0 * k, QUEEN[1]);
    let left = [
        (-29.0, 11.0),
        (-20.0, 25.0),
        (-13.0, 50.0),
        (-11.0, 78.0),
        (-18.0, 90.0),
    ];
    let right = left.map(|q| p(-q.0, q.1));
    let all: Vec<(f64, f64)> = left
        .iter()
        .map(|q| p(q.0, q.1))
        .chain(right.into_iter().rev())
        .collect();
    t.slab(&all, QUEEN[1]);
    t.slab(
        &[
            p(29.0, 11.0),
            p(20.0, 25.0),
            p(13.0, 50.0),
            p(11.0, 78.0),
            p(18.0, 90.0),
            p(5.0, 90.0),
            p(3.0, 78.0),
            p(4.0, 50.0),
            p(9.0, 25.0),
            p(13.0, 11.0),
        ],
        QUEEN[2],
    );
    t.slab(
        &[
            p(-22.0, 13.0),
            p(-14.0, 27.0),
            p(-8.0, 52.0),
            p(-7.0, 78.0),
            p(-3.0, 78.0),
            p(-3.0, 52.0),
            p(-7.0, 27.0),
            p(-13.0, 13.0),
        ],
        QUEEN[0],
    );
    t.oval(p(0.0, 90.0), 23.0 * w, 7.0 * k, QUEEN[2])
        .oval(p(0.0, 92.5), 20.0 * w, 5.0 * k, QUEEN[0]);
    let gold = mix(GOLD, FIRE, 0.35);
    let crown = [
        (-15.0, 95.0),
        (-26.0, 124.0),
        (-13.0, 113.0),
        (-9.0, 131.0),
        (0.0, 115.0),
        (9.0, 131.0),
        (13.0, 113.0),
        (26.0, 124.0),
        (15.0, 95.0),
    ];
    t.slab(&crown.map(|q| p(q.0, q.1)), GOLD).slab(
        &[
            p(15.0, 95.0),
            p(26.0, 124.0),
            p(13.0, 113.0),
            p(9.0, 124.0),
            p(5.0, 96.0),
        ],
        gold,
    );
    for (x, y) in [(-26.0, 125.0), (-9.0, 133.0), (9.0, 133.0), (26.0, 125.0)] {
        let (x, y) = p(x, y);
        t.dot((x, y), 4.8, [255.0, 240.0, 170.0]);
    }
    t
}

/// Soft blue fur, light, middle and dark, and pink pads.
const FUR: [V3; 3] = [[150.0, 196.0, 255.0], [92.0, 146.0, 240.0], [56.0, 98.0, 194.0]];
const PAD: [V3; 2] = [[255.0, 186.0, 206.0], [244.0, 132.0, 168.0]];

/// A giant cat's paw with its middle at `at` and its arm coming in from `from`: with `flat` 0 it is raised and shows its pads, with
/// 1 it lies on what it has swatted, toes to the viewer.
pub fn paw(fx: &mut Fx, at: P3, from: P3, flat: f64, roll: f64) {
    // the arm: thick and soft, with darker stripes
    let wrist = moved(at, (0.0, -6.0, lerp(-34.0, 16.0, flat)));
    let bend = moved(between(from, wrist, 0.55), (0.0, 0.0, lerp(-30.0, 60.0, flat)));
    let arm = |u: f64| {
        let (p, q) = (between(from, bend, u), between(bend, wrist, u));
        (between(p, q, u), lerp(46.0, 38.0, u))
    };
    const PARTS: u32 = 12;
    let pts: Vec<(P3, f64)> = (0..=PARTS).map(|i| arm(f64::from(i) / f64::from(PARTS))).collect();
    fx.pipe(&pts, FUR[1], 0.0);
    for u in [0.42, 0.58, 0.74] {
        let stripe: Vec<(P3, f64)> = [u, u + 0.055].map(|u| (arm(u).0, arm(u).1 + 1.5)).to_vec();
        fx.pipe(&stripe, FUR[2], 0.0);
    }
    let mut t = Tool::new(Place::facing(behind(at, -30.0), roll));
    if flat < 0.5 {
        // from below: it comes down flatter and flatter
        let k = 1.0 - 1.1 * flat;
        let toes = [(-47.0, 38.0), (-17.0, 60.0), (17.0, 60.0), (47.0, 38.0)];
        for (x, y) in toes {
            t.oval((x, y * k), 25.0, 29.0 * k, FUR[1]);
        }
        t.oval((0.0, -4.0 * k), 62.0, 52.0 * k, FUR[1]);
        t.oval((0.0, -26.0 * k), 48.0, 24.0 * k, FUR[2]);
        t.oval((0.0, -12.0 * k), 46.0, 32.0 * k, FUR[1]);
        for (x, y) in toes {
            t.oval((x - 4.0, (y + 9.0) * k), 14.0, 13.0 * k, FUR[0]);
            t.oval((x, (y - 1.0) * k), 13.0, 16.0 * k, PAD[1])
                .oval((x - 2.0, (y + 2.0) * k), 9.0, 10.0 * k, PAD[0]);
        }
        t.oval((-19.0, -20.0 * k), 17.0, 15.0 * k, PAD[1])
            .oval((19.0, -20.0 * k), 17.0, 15.0 * k, PAD[1]);
        t.oval((0.0, -4.0 * k), 29.0, 23.0 * k, PAD[1])
            .oval((-4.0, 1.0 * k), 19.0, 13.0 * k, PAD[0]);
    } else {
        // from above: the back of it, its toes before it
        let toes = [(-52.0, -14.0), (-19.0, -27.0), (19.0, -27.0), (52.0, -14.0)];
        t.oval((0.0, 9.0), 68.0, 38.0, FUR[1]);
        for (x, y) in toes {
            t.oval((x, y), 25.0, 21.0, FUR[1]);
            t.oval((x - 3.0, y + 5.0), 15.0, 9.0, FUR[0]);
        }
        t.oval((-10.0, 20.0), 42.0, 18.0, FUR[0]);
        for x in [-36.0, 0.0, 36.0] {
            t.rod((x, -30.0 + 0.2 * f64::abs(x)), (x * 0.85, -12.0), 2.4, FUR[2]);
        }
    }
    fx.tool(t);
}
