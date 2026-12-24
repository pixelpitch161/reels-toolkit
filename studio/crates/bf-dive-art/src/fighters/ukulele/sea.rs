//! What the Ukulele surfs with, as it is in the Boxing ring: a turquoise wave that curls over, foam in lumps, a board of
//! orange wood with a pink nose, and two bare feet.

use crate::fighters::prelude::*;

/// Its water, from the darkest to the palest, and its foam.
const DEEP: V3 = [12.0, 58.0, 116.0];
pub const BODY: V3 = [18.0, 108.0, 164.0];
pub const SEA: V3 = [30.0, 158.0, 192.0];
pub const CREST: V3 = [118.0, 228.0, 222.0];
pub const FOAM: V3 = [250.0, 253.0, 255.0];
const FOAM_DARK: V3 = [158.0, 202.0, 228.0];
/// Its board and its skin.
const KOA: V3 = [232.0, 138.0, 54.0];
const KOA_DARK: V3 = [176.0, 88.0, 34.0];
const PALE: V3 = [255.0, 236.0, 186.0];
pub const PINK: V3 = [255.0, 104.0, 172.0];
const SKIN: V3 = [255.0, 146.0, 172.0];
const NAIL: V3 = [255.0, 226.0, 232.0];

/// How far a page that faces the camera goes over the floor and up for one step up on it.
const H: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// Where a point so far from the middle of a page that faces the camera is seen on that page.
fn seen((x, y, h): P3) -> (f64, f64) {
    (x, H * (h - y))
}

/// A wave from the side: from its foot behind over its crest to the tip of its lip ...
const OVER: [(f64, f64); 11] = [
    (-138.0, -8.0),
    (-116.0, 4.0),
    (-90.0, 20.0),
    (-66.0, 42.0),
    (-44.0, 68.0),
    (-18.0, 92.0),
    (14.0, 108.0),
    (48.0, 111.0),
    (78.0, 98.0),
    (97.0, 74.0),
    (100.0, 46.0),
];
/// ... and back again through its hollow to its foot before it.
const UNDER: [(f64, f64); 10] = [
    (88.0, 60.0),
    (70.0, 71.0),
    (50.0, 70.0),
    (33.0, 58.0),
    (24.0, 40.0),
    (25.0, 22.0),
    (36.0, 10.0),
    (56.0, 2.0),
    (80.0, -4.0),
    (92.0, -8.0),
];
/// The dark of its hollow: along the inside of the curl.
const SHADE: [(f64, f64); 8] = [
    (30.0, -8.0),
    (8.0, 2.0),
    (0.0, 22.0),
    (2.0, 46.0),
    (14.0, 68.0),
    (36.0, 86.0),
    (62.0, 90.0),
    (84.0, 78.0),
];
/// A band of light: a line, its width at both ends, how light it is.
type Light = (&'static [(f64, f64)], (f64, f64), f64);
/// The bands of light that are drawn up its back and over.
const LIGHTS: [Light; 4] = [
    (
        &[
            (-120.0, 0.0),
            (-84.0, 18.0),
            (-58.0, 42.0),
            (-34.0, 69.0),
            (-8.0, 91.0),
            (20.0, 102.0),
            (50.0, 103.0),
            (76.0, 90.0),
        ],
        (2.4, 5.6),
        0.8,
    ),
    (
        &[
            (-92.0, -4.0),
            (-60.0, 20.0),
            (-38.0, 45.0),
            (-16.0, 68.0),
            (8.0, 84.0),
            (32.0, 93.0),
        ],
        (2.0, 3.6),
        0.45,
    ),
    (
        &[(-58.0, -4.0), (-34.0, 18.0), (-20.0, 40.0), (-6.0, 58.0)],
        (3.4, 2.4),
        0.3,
    ),
    (&[(-24.0, -4.0), (-12.0, 14.0), (-7.0, 32.0)], (3.0, 2.0), 0.2),
];
/// Its foam: on its lip, thrown up before its foot, and all along its foot.
const LUMPS: [(f64, f64, f64); 26] = [
    (6.0, 112.0, 8.0),
    (24.0, 116.0, 11.0),
    (46.0, 119.0, 14.0),
    (68.0, 113.0, 16.0),
    (87.0, 99.0, 15.0),
    (101.0, 80.0, 14.0),
    (108.0, 60.0, 11.0),
    (104.0, 43.0, 8.0),
    (113.0, 34.0, 5.6),
    (90.0, 48.0, 7.0),
    (-134.0, -4.0, 7.0),
    (-119.0, -7.0, 10.0),
    (-101.0, -3.0, 8.0),
    (-85.0, -8.0, 12.0),
    (-66.0, -5.0, 8.0),
    (-52.0, -9.0, 11.0),
    (-35.0, -4.0, 9.0),
    (-18.0, -9.0, 13.0),
    (0.0, -5.0, 9.0),
    (15.0, -9.0, 12.0),
    (32.0, -4.0, 11.0),
    (50.0, -9.0, 14.0),
    (71.0, -3.0, 12.0),
    (88.0, -8.0, 13.0),
    (105.0, 0.0, 9.0),
    (116.0, -8.0, 7.0),
];

/// Lumps of foam at these spots of a page (and how big each is), one behind the other in one outline.
fn lumps(t: &mut Tool, all: &[((f64, f64), f64)]) {
    for &(p, r) in all {
        t.dot(p, r + 2.6, INK).flat();
    }
    for &(p, r) in all {
        t.dot(p, r, FOAM_DARK).flat();
    }
    for &(p, r) in all {
        t.dot((p.0 - 0.1 * r, p.1 + 0.24 * r), 0.8 * r, FOAM).flat();
    }
}

/// A big wave over floor point `at` that curls over toward `side` (1 right, -1 left), `size` of its size, standing `k` (0 to 1)
/// high.
pub fn breaker(fx: &mut Fx, at: P3, side: f64, size: f64, k: f64, b: f64) {
    if k < 0.04 || size < 0.05 {
        return;
    }
    let on = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> { pts.iter().map(|&(x, y)| (side * x, y * k)).collect() };
    let mut t = Tool::sized(Place::facing(at, 0.0), size);
    let whole: Vec<(f64, f64)> = OVER.iter().chain(&UNDER).copied().collect();
    let dark: Vec<(f64, f64)> = UNDER[..7].iter().chain(&SHADE).copied().collect();
    t.slab(&on(&whole), BODY).slab(&on(&dark), DEEP).flat();
    for (line, (r0, r1), light) in LIGHTS {
        t.taper(&on(line), r0, r1, mix(SEA, CREST, light)).flat();
    }
    // glints that run up with the water
    for i in 0..5u32 {
        let d = |n: u64| dice(41, 10 * u64::from(i) + n);
        let (line, u) = (LIGHTS[(i % 3) as usize].0, (0.8 * b + d(1)).rem_euclid(1.0));
        let pts: Vec<(f64, f64)> = [0.0, 0.05, 0.1]
            .iter()
            .map(|v| along_path(line, 0.9 * u + v).0)
            .collect();
        t.taper(&on(&pts), 1.6, 3.2, FOAM).flat();
    }
    let all: Vec<((f64, f64), f64)> = LUMPS
        .iter()
        .enumerate()
        .map(|(i, &(x, y, r))| {
            let i = i as f64;
            // (a low wave has little foam)
            let r = r * (1.0 + 0.16 * wave(1.3 * b + 0.23 * i)) * (0.4 + 0.6 * k) * eo(seg(k, 0.0, 0.5));
            let y = if y > 0.0 { y * k } else { y + 2.0 * wave(b + 0.37 * i) };
            ((side * x, y), r)
        })
        .filter(|l| l.1 > 1.6)
        .collect();
    lumps(&mut t, &all);
    fx.tool(t);
}

/// Its board, its middle at `at` and its nose toward `dir`: orange wood, a pale line all along it, a pink nose and a pink band.
pub fn board(fx: &mut Fx, at: P3, dir: P3, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::axis(at, dir), size);
    // half of its outline, from the nose to the tail
    const HALF: [(f64, f64); 9] = [
        (94.0, 0.0),
        (88.0, 8.0),
        (74.0, 15.6),
        (48.0, 21.0),
        (6.0, 23.6),
        (-40.0, 22.0),
        (-70.0, 17.0),
        (-86.0, 9.6),
        (-90.0, 0.0),
    ];
    let part = |from: usize, to: usize, k: f64| -> Vec<(f64, f64)> {
        let up = HALF[from..=to].iter().map(|&(x, y)| (x, k * y));
        up.chain(HALF[from..=to].iter().rev().map(|&(x, y)| (x, -k * y)))
            .collect()
    };
    t.slab(&part(0, 8, 1.0), KOA)
        .rod((-84.0, 0.0), (86.0, 0.0), 3.0, PALE)
        .flat()
        .slab(&part(0, 2, 1.0), PINK)
        .slab(&[(75.0, 15.0), (70.0, 16.2), (70.0, -16.2), (75.0, -15.0)], WHITE)
        .flat()
        .slab(&part(6, 7, 1.0), PINK)
        .rod((40.0, 12.0), (-36.0, 13.0), 1.8, KOA_DARK)
        .flat();
    fx.tool(t);
}

/// Two bare feet that stand on `soles`, under the ball whose middle is at `ball`: their toes toward `side` (1 right, -1 left,
/// 0 one each way), each lifted by `lift`.
pub fn feet(fx: &mut Fx, soles: P3, ball: P3, side: f64, size: f64, lift: (f64, f64)) {
    if size < 0.05 {
        return;
    }
    let hip = seen((ball.0 - soles.0, ball.1 - soles.1, ball.2 - soles.2));
    let hip = (hip.0 / size, (hip.1 - 0.84 * MID) / size);
    let mut t = Tool::sized(Place::facing(soles, 0.0), size);
    for (left, lift) in [(true, lift.0), (false, lift.1)] {
        let to = match side {
            0.0 if left => -1.0,
            0.0 => 1.0,
            _ => side,
        };
        let x = if left { -30.0 } else { 30.0 };
        let p = |a: f64, y: f64| (x + to * a, y + lift);
        // its leg, and its heel and instep
        t.rod(
            p(-11.0, 14.0),
            (hip.0 + 0.62 * x - to * 5.0, hip.1.max(20.0 + lift)),
            7.4,
            SKIN,
        );
        t.slab(
            &[
                p(-26.0, 2.0),
                p(-27.0, 13.0),
                p(-20.0, 24.0),
                p(-5.0, 27.0),
                p(8.0, 21.0),
                p(22.0, 17.0),
                p(28.0, 8.0),
                p(22.0, 0.0),
                p(-18.0, -2.0),
            ],
            SKIN,
        );
        for (a, y, rx, ry) in [
            (-14.0, 0.0, 6.4, 6.0),
            (-2.0, -1.4, 6.6, 6.4),
            (10.0, -1.4, 7.0, 7.0),
            (25.0, 5.0, 11.4, 10.0),
        ] {
            // (every toe with a rim of its own, and a nail)
            let c = p(a, y);
            t.oval(c, rx + 2.4, ry + 2.4, INK).flat().oval(c, rx, ry, SKIN).flat();
            t.oval((c.0 + 0.2 * to * rx, c.1 + 0.1 * ry), 0.52 * rx, 0.46 * ry, NAIL)
                .flat();
        }
    }
    fx.tool(t);
}
