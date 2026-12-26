//! Old Saturn's hands ([`draw`]): giant, bony, the colour of the night, stars in their shadows, in wide sleeves sewn
//! with stars and one gold planet. Each holds an end plate of the hourglass ([`lid`]): four fingers curled over it and
//! the thumb round its side; it can open, and raise its index finger.
//!
//! A hand is worked out pixel by pixel: every bone is a tapered rod with a height, rods that belong together flow into
//! each other, and the light falls on the heights, from where it always comes on the screen, so it travels over the
//! hand as the hand turns. Its own axes: `u` across it (the index finger on the left, before [`Hand::mirror`]), `v`
//! toward the finger tips, 0 the middle of the plate; units are the ring's times [`SIZE`].

use std::sync::LazyLock;

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::BAYER;
use bf_picture::img::Img;

use super::cel::{Cel, Plane};
use super::kit::{P2, Sheet, px};
use super::vfx::rnd;

/// How big a hand is, and a pixel in its units.
const SIZE: f64 = 1.06;
const PX: f64 = 1.0 / 36.0 / SIZE;

/// Dark to bright: the skin, the cloth, the silver of nails and hem, the gold thread.
const SKIN: [V3; 7] = [
    [9.0, 10.0, 36.0],
    [16.0, 21.0, 66.0],
    [29.0, 39.0, 106.0],
    [48.0, 67.0, 152.0],
    [88.0, 114.0, 202.0],
    [166.0, 188.0, 240.0],
    [238.0, 246.0, 255.0],
];
const CLOTH: [V3; 5] = [
    [7.0, 7.0, 28.0],
    [13.0, 15.0, 50.0],
    [22.0, 28.0, 82.0],
    [36.0, 46.0, 118.0],
    [60.0, 78.0, 160.0],
];
const SILVER: [V3; 5] = [
    [38.0, 46.0, 78.0],
    [84.0, 100.0, 142.0],
    [146.0, 164.0, 206.0],
    [206.0, 220.0, 246.0],
    [250.0, 252.0, 255.0],
];
const GOLD: [V3; 4] = [
    [74.0, 46.0, 28.0],
    [158.0, 106.0, 42.0],
    [232.0, 186.0, 86.0],
    [255.0, 240.0, 190.0],
];
const INK: V3 = [10.0, 9.0, 30.0];
/// The line along its edges toward the light and away from it; the sleeve's; the dark in the sleeve.
const RIM: [V3; 2] = [[214.0, 228.0, 252.0], [66.0, 88.0, 168.0]];
const HEM: [V3; 2] = [[150.0, 172.0, 226.0], [52.0, 68.0, 140.0]];
const INSIDE: V3 = [6.0, 6.0, 22.0];
/// The way to the light: up on the left of the screen, and out of it.
const LIGHT: V3 = [-0.46, -0.66, 0.60];
/// What its shadow leaves of what lies under it.
const SHADE: f32 = 0.52;

/// A joint: across, along, how high, how thick.
type Joint = [f64; 4];
/// The fingers' joints from the knuckle to the tip, index first: closed over the plate, and open.
const CLOSED: [[Joint; 4]; 4] = [
    [
        [-0.62, -0.46, 0.50, 0.205],
        [-0.660, 0.04, 0.66, 0.200],
        [-0.640, 0.36, 0.48, 0.176],
        [-0.60, 0.55, 0.26, 0.150],
    ],
    [
        [-0.22, -0.36, 0.56, 0.215],
        [-0.225, 0.17, 0.72, 0.208],
        [-0.220, 0.52, 0.52, 0.182],
        [-0.21, 0.73, 0.28, 0.155],
    ],
    [
        [0.19, -0.38, 0.54, 0.210],
        [0.205, 0.13, 0.70, 0.200],
        [0.20, 0.47, 0.50, 0.176],
        [0.195, 0.67, 0.27, 0.150],
    ],
    [
        [0.58, -0.52, 0.46, 0.190],
        [0.605, -0.07, 0.60, 0.178],
        [0.595, 0.21, 0.43, 0.158],
        [0.57, 0.39, 0.23, 0.134],
    ],
];
const OPEN: [[Joint; 4]; 4] = [
    [
        [-0.62, -0.42, 0.46, 0.185],
        [-0.86, 0.10, 0.56, 0.165],
        [-1.00, 0.48, 0.52, 0.142],
        [-1.09, 0.78, 0.44, 0.118],
    ],
    [
        [-0.21, -0.32, 0.52, 0.195],
        [-0.30, 0.30, 0.64, 0.172],
        [-0.36, 0.74, 0.60, 0.148],
        [-0.40, 1.08, 0.52, 0.122],
    ],
    [
        [0.19, -0.34, 0.50, 0.190],
        [0.29, 0.26, 0.62, 0.168],
        [0.38, 0.68, 0.58, 0.144],
        [0.44, 1.00, 0.50, 0.120],
    ],
    [
        [0.56, -0.48, 0.42, 0.170],
        [0.80, -0.02, 0.52, 0.148],
        [0.98, 0.28, 0.48, 0.128],
        [1.11, 0.52, 0.40, 0.106],
    ],
];
/// The thumb's, from the wrist on.
const THUMB: [[Joint; 4]; 2] = [
    [
        [-0.50, -1.12, 0.34, 0.27],
        [-1.02, -0.80, 0.40, 0.215],
        [-1.42, -0.42, 0.40, 0.178],
        [-1.70, -0.10, 0.36, 0.140],
    ],
    [
        [-0.50, -1.12, 0.34, 0.27],
        [-0.93, -0.72, 0.40, 0.215],
        [-1.13, -0.22, 0.42, 0.185],
        [-1.02, 0.17, 0.30, 0.150],
    ],
];
/// How much each bone of a finger, and of the thumb, is thinner in its middle.
const BONY: [f64; 3] = [0.026, 0.018, 0.004];
const BONY_THUMB: [f64; 3] = [0.0, 0.022, 0.010];
/// The index finger raised: straight, up and out over the thumb. A unit up shows it so far up the screen.
const RAISED: [Joint; 4] = [
    [-0.62, -0.46, 0.55, 0.215],
    [-0.93, -0.34, 1.00, 0.200],
    [-1.22, -0.25, 1.38, 0.178],
    [-1.45, -0.18, 1.70, 0.152],
];
const SHOWS: f64 = 0.60;
/// Which finger that is.
const POINTER: usize = 0;
/// The sleeve: where it is hinged at the wrist; its half width along `v`.
const WRIST: f64 = -1.30;
const SLEEVE: [[f64; 2]; 4] = [[-6.0, 1.62], [-3.2, 1.40], [-1.9, 1.10], [-1.3, 1.02]];

/// A hand at a moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hand {
    /// The middle of what it holds, `[x, z]` on the screen's floor, and how high.
    pub at: [f64; 2],
    pub high: f64,
    /// Where its fingers point: 0 down the screen, more of it clockwise.
    pub point: f64,
    /// 1 or -1: a hand and its mirror image.
    pub mirror: f64,
    /// How closed it is: 1 round the plate, 0 open.
    pub closed: f64,
    /// How far its index finger is raised, 0 to 1.
    pub raised: f64,
    /// How far its sleeve trails behind it, radians.
    pub lag: f64,
    /// Its brightness, and how far off its shadow falls, in pixels.
    pub dim: f64,
    pub shadow: (i64, i64),
    /// The time, for the stars.
    pub t: f64,
}

/// A bone: a rod from joint to joint, thinner in the middle.
#[derive(Clone, Copy)]
struct Bone {
    a: Joint,
    b: Joint,
    thin: f64,
    /// The way along it over its length squared, and the box in which it matters.
    way: [f64; 2],
    per: f64,
    lo: [f64; 2],
    hi: [f64; 2],
}

/// Further off a bone than this nothing of it is felt.
const FELT: f64 = 0.34;
/// How low the ground round a hand is for the light.
const LOW: f64 = -0.6;

impl Bone {
    fn new(a: Joint, b: Joint, thin: f64) -> Bone {
        let way = [b[0] - a[0], b[1] - a[1]];
        let r = a[3].max(b[3]) + FELT;
        Bone {
            a,
            b,
            thin,
            way,
            per: 1.0 / (way[0] * way[0] + way[1] * way[1] + 1e-9),
            lo: [a[0].min(b[0]) - r, a[1].min(b[1]) - r],
            hi: [a[0].max(b[0]) + r, a[1].max(b[1]) + r],
        }
    }

    /// How far outside it a point is (less than 0 inside), and how high it is there.
    fn feel(&self, u: f64, v: f64) -> Option<(f64, f64)> {
        if u < self.lo[0] || u > self.hi[0] || v < self.lo[1] || v > self.hi[1] {
            return None;
        }
        let (du, dv) = (u - self.a[0], v - self.a[1]);
        let k = ((du * self.way[0] + dv * self.way[1]) * self.per).clamp(0.0, 1.0);
        let (eu, ev) = (du - k * self.way[0], dv - k * self.way[1]);
        let d = (eu * eu + ev * ev).sqrt();
        let r = self.a[3] + (self.b[3] - self.a[3]) * k - self.thin * 4.0 * k * (1.0 - k);
        let z = self.a[2] + (self.b[2] - self.a[2]) * k;
        let far = (d / r).min(2.2);
        Some((d - r, z + r * (1.0 - far * far) * 0.92))
    }
}

/// The smaller of two, flowing into each other within `k`.
fn melt(a: f64, b: f64, k: f64) -> f64 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Bones joined into one, over `k` along and `kh` in height.
fn joined(bones: &[Bone], u: f64, v: f64, k: f64, kh: f64) -> (f64, f64) {
    let mut out = (f64::MAX, LOW);
    for (s, h) in bones.iter().filter_map(|b| b.feel(u, v)) {
        if out.0 == f64::MAX {
            out = (s, h);
        } else {
            out = (melt(out.0, s, k), -melt(-out.1, -h, kh));
        }
    }
    out
}

fn between(a: Joint, b: Joint, k: f64) -> Joint {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

/// What a pixel is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Is {
    #[default]
    Nothing,
    Skin,
    /// The dark between two fingers.
    Gap,
    Sleeve,
    /// Into the sleeve.
    Inside,
}

/// What there is to see on the skin or sewn on the cloth. A star's number is where in its twinkle it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Shows {
    #[default]
    Plain,
    Wrinkle,
    Nail,
    /// It shows where the skin is darkest.
    Star(u8),
    /// The sleeve's silver hem and the line along it, its gold line, the planet by its tone, the stars.
    Hem,
    Seam,
    Braid,
    Planet(u8),
    Big(u8),
    Gold(u8),
    Pale(u8),
}

/// A pixel of a hand before the light: how steep it is there across and along, in [`STEEP`]ths.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Dot {
    is: Is,
    shows: Shows,
    slope: [i16; 2],
}
const STEEP: f64 = 512.0;

/// Where in its twinkle a star is, from a random number.
fn twinkles(r: f64) -> u8 {
    ((40.0 * r / (2.0 * PI)).rem_euclid(1.0) * 256.0) as u8
}

/// How bright a star is at `t`: `least` at least, 1 at most; it twinkles `fast`.
fn twinkle(at: u8, t: f64, fast: f64, least: f64) -> f64 {
    let half = 0.5 * (1.0 - least);
    least + half + half * dmath::sin(t * fast + f64::from(at) * PI / 128.0)
}

/// The bones of a hand, and its lines.
struct Bones {
    palm: [Bone; 7],
    tendons: [Bone; 4],
    fingers: [[Joint; 4]; 4],
    fingers_b: [[Bone; 3]; 4],
    /// The finger's edge shows all round it from here on along the hand.
    edge: [f64; 4],
    /// The box they are all in.
    all: [[f64; 2]; 2],
    thumb: [Joint; 4],
    thumb_b: [Bone; 3],
}

impl Bones {
    fn new(h: &Hand) -> Bones {
        let up = [dmath::sin(h.point) * h.mirror, dmath::cos(h.point)];
        let fingers: [[Joint; 4]; 4] = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let mut q = between(OPEN[i][j], CLOSED[i][j], h.closed);
                if i == POINTER && h.raised > 0.0 {
                    let low = q[2];
                    q = between(q, RAISED[j], h.raised);
                    let by = SHOWS * (q[2] - low);
                    q[0] -= by * up[0];
                    q[1] -= by * up[1];
                }
                q
            })
        });
        let thumb = std::array::from_fn(|j| between(THUMB[0][j], THUMB[1][j], h.closed));
        let bones = |q: &[Joint; 4], thin: [f64; 3]| std::array::from_fn(|j| Bone::new(q[j], q[j + 1], thin[j]));
        let root = |i: usize| {
            let k = fingers[i][0];
            Bone::new(
                [k[0] * 0.35, -1.35, 0.42, 0.16],
                [k[0], k[1] - 0.02, k[2] + 0.02, 0.155],
                0.0,
            )
        };
        let palm = [
            Bone::new([0.0, -1.75, 0.30, 0.36], [0.0, -1.30, 0.34, 0.38], 0.0),
            Bone::new([0.0, -1.25, 0.34, 0.46], [-0.02, -0.88, 0.36, 0.66], 0.0),
            Bone::new([-0.50, -0.62, 0.38, 0.33], [0.46, -0.66, 0.36, 0.32], 0.0),
            root(0),
            root(1),
            root(2),
            root(3),
        ];
        let rods = palm.iter().flat_map(|b| [b.a, b.b]);
        let joints = rods.chain(fingers.iter().chain([&thumb]).flatten().copied());
        let far = f64::INFINITY;
        let all = joints.fold([[far; 2], [-far; 2]], |[lo, hi], q| {
            let r = q[3] + 0.05;
            [
                [lo[0].min(q[0] - r), lo[1].min(q[1] - r)],
                [hi[0].max(q[0] + r), hi[1].max(q[1] + r)],
            ]
        });
        Bones {
            palm,
            tendons: std::array::from_fn(|i| {
                let k = fingers[i][0];
                Bone::new(
                    [k[0] * 0.42, -1.25, 0.0, 0.03],
                    [k[0] * 0.98, k[1] - 0.10, 0.0, 0.05],
                    0.0,
                )
            }),
            fingers_b: std::array::from_fn(|i| bones(&fingers[i], BONY)),
            thumb_b: bones(&thumb, BONY_THUMB),
            edge: std::array::from_fn(|i| {
                if i == POINTER && h.raised > 0.0 {
                    -1.6
                } else {
                    fingers[i][0][1]
                }
            }),
            fingers,
            thumb,
            all,
        }
    }

    /// The hand at a point: what it is there, and how high.
    fn dot(&self, u: f64, v: f64) -> (Dot, f64) {
        let mut d = Dot::default();
        let [lo, hi] = self.all;
        if u < lo[0] || u > hi[0] || v < lo[1] || v > hi[1] {
            return (d, LOW);
        }
        // the back of the hand: one smooth lump with tendons over it
        let (s, mut high) = joined(&self.palm, u, v, 0.22, 0.16);
        if s < 0.0 {
            for (s, _) in self.tendons.iter().filter_map(|b| b.feel(u, v)) {
                let k = 1.0 - ((s + 0.03).max(0.0) / 0.115).min(1.0);
                high += 0.085 * k * k;
            }
        }
        let mut part = usize::from(s < 0.0);
        let mut gap = false;
        // the thumb, then the fingers from the outside in: each flows into the hand behind its knuckle and has its own
        // edge in front of it
        for i in [4, 3, 0, 2, 1] {
            let (bones, knuckle) = if i == 4 {
                (&self.thumb_b, 9.0)
            } else {
                (&self.fingers_b[i], self.edge[i])
            };
            let (k, kh) = if i == 4 { (0.08, 0.08) } else { (0.05, 0.05) };
            let (s, h) = joined(bones, u, v, k, kh);
            if s < 0.0 {
                if h > high - 0.05 || part == 0 {
                    high = -melt(-h, -high, 0.10);
                    (part, gap) = (i + 2, false);
                }
            } else if s < 1.25 * PX && part > 0 && (part >= 2 || v > knuckle - 0.02) {
                gap = true;
            }
        }
        if part > 0 {
            d.is = if gap { Is::Gap } else { Is::Skin };
            let line = (part >= 2).then(|| self.line(part - 2, u, v)).flatten();
            d.shows = line.or_else(|| star(u, v)).unwrap_or_default();
        }
        (d, high.max(LOW))
    }

    /// Wrinkles over the joints and the nail of finger `i` (4 the thumb).
    fn line(&self, i: usize, u: f64, v: f64) -> Option<Shows> {
        let q = if i == 4 { &self.thumb } else { &self.fingers[i] };
        let to = |a: usize, b: usize| {
            let w = [q[b][0] - q[a][0], q[b][1] - q[a][1]];
            let l = (w[0] * w[0] + w[1] * w[1]).sqrt();
            [w[0] / l, w[1] / l]
        };
        let on = |j: usize, w: [f64; 2]| {
            let e = [u - q[j][0], v - q[j][1]];
            (e[0] * w[0] + e[1] * w[1], (e[1] * w[0] - e[0] * w[1]).abs())
        };
        let (along, across) = on(3, to(2, 3));
        let (long, wide) = if i == 4 { (0.095, 0.085) } else { (0.085, 0.075) };
        let e = [(along - 0.012) / long, across / wide];
        if e[0] * e[0] + e[1] * e[1] < 1.0 {
            return Some(Shows::Nail);
        }
        if i < 4 {
            for (j, wide, off) in [(1, 0.52, 0.045), (2, 0.40, 0.0)] {
                let (along, across) = on(j, to(j - 1, j + 1));
                let thick = 0.55 * PX * if j == 1 { 1.1 } else { 1.0 };
                let line = ((along - 0.10 * across).abs() - off).abs() < thick;
                if line && across < q[j][3] * wide {
                    return Some(Shows::Wrinkle);
                }
            }
        }
        None
    }
}

/// The tiny star of the night on the skin at a point.
fn star(u: f64, v: f64) -> Option<Shows> {
    let (gu, gv) = ((u / 0.17).floor(), (v / 0.17).floor());
    let cell = (gu as i64 as u64).wrapping_mul(7919) ^ gv as i64 as u64;
    let on = |x: f64, g: f64| ((x / 0.17 - g - 0.5) * 0.17).abs() < 0.55 * PX;
    (on(u, gu) && on(v, gv) && rnd(191, cell) < 0.34).then(|| Shows::Star(twinkles(rnd(192, cell))))
}

/// How steep `high` is at a point, over a pixel to each side.
fn slope([u, v]: [f64; 2], high: impl Fn(f64, f64) -> f64) -> [i16; 2] {
    let d = |a: f64, b: f64| ((b - a) / (2.0 * PX) * STEEP) as i16;
    [d(high(u - PX, v), high(u + PX, v)), d(high(u, v - PX), high(u, v + PX))]
}

/// The closed hand. (It is closed as long as it holds the glass.)
static FIST: LazyLock<Sheet<Dot>> = LazyLock::new(|| {
    let bones = Bones::new(&Hand {
        at: [0.0; 2],
        high: 0.0,
        point: 0.0,
        mirror: 1.0,
        closed: 1.0,
        raised: 0.0,
        lag: 0.0,
        dim: 1.0,
        shadow: (0, 0),
        t: 0.0,
    });
    let [lo, hi] = bones.all;
    Sheet::new(lo, hi, PX / 3.0, |[u, v]| {
        let (d, _) = bones.dot(u, v);
        let steep = d.is == Is::Skin;
        Dot {
            slope: if steep {
                slope([u, v], |u, v| bones.dot(u, v).1)
            } else {
                [0; 2]
            },
            ..d
        }
    })
});

/// The sleeve, and the dark in its mouth ([`cuff`]).
static CLOTHES: LazyLock<Sheet<Dot>> = LazyLock::new(|| Sheet::new([-1.7, -8.6], [1.7, -0.9], PX / 2.0, cuff));

/// Builds what is looked up, so that no frame has to.
pub(super) fn ready() {
    LazyLock::force(&FIST);
    LazyLock::force(&CLOTHES);
}

/// `table` (rows of `[x, y]`, `x` rising) at `x`.
fn table(table: &[[f64; 2]], x: f64) -> f64 {
    super::beard::table(table, x)
}

impl Hand {
    /// The tip of its index finger on the screen, as it lies on the plate.
    pub fn tip(&self, cam: &Cam) -> P2 {
        let [u, v, ..] = CLOSED[0][3];
        let (u, v) = (u * SIZE * self.mirror, v * SIZE);
        let (s, c) = (dmath::sin(self.point), dmath::cos(self.point));
        px(cam, self.at[0] + u * c - v * s, self.at[1] + u * s + v * c, self.high).0
    }
}

/// Where a point is on the sleeve: across it and along it, with the sleeve trailing by `lag`.
fn on_sleeve(u: f64, v: f64, lag: (f64, f64)) -> [f64; 2] {
    [u * lag.1 + (v - WRIST) * lag.0, WRIST + (v - WRIST) * lag.1 - u * lag.0]
}

/// How far under its hem a place on the sleeve is, `us` across it and `vs` along it (over it, less than 0), and how
/// high the cloth is there; nothing beside it.
fn cloth(us: f64, vs: f64) -> Option<(f64, f64)> {
    let m = us / table(&SLEEVE, vs);
    if m.abs() >= 1.0 {
        return None;
    }
    let wave = dmath::sin;
    let hem = -1.42 - 0.20 * (1.0 - m * m) + 0.035 * wave(us * 10.5 + 0.5 * PI);
    let deep = hem - vs;
    let fold = 0.60 * (1.0 - m * m).sqrt()
        + 0.050 * wave(us * 8.2 + 1.1 * wave(vs * 1.7 + 0.6)) * (deep / 0.5).min(1.0)
        + 0.035 * wave(us * 15.0 + vs * 3.1) * ((deep - 0.4) / 0.9).clamp(0.0, 1.0);
    Some((deep, fold))
}

/// What the sleeve is at `us` across it and `vs` along it. Where it is not cloth: whether the dark in its mouth is
/// there, and whether its line of ink on a hand ([`Shows::Seam`]).
fn cuff([us, vs]: [f64; 2]) -> Dot {
    let e = [us / 0.98, (vs + 1.50) / 0.24];
    let mut out = Dot::default();
    if e[0] * e[0] + e[1] * e[1] < 1.0 {
        out.is = Is::Inside;
    }
    let Some((deep, high)) = cloth(us, vs) else {
        return out;
    };
    if deep > 0.0 {
        // (beside the cloth it is as high as at its edge)
        let near = |u: f64, v: f64| cloth(u, v).filter(|c| c.0 > 0.0).map_or(high, |c| c.1);
        return Dot {
            is: Is::Sleeve,
            shows: sewn(us, vs, deep),
            slope: slope([us, vs], near),
        };
    }
    if deep > -1.3 * PX {
        out.shows = Shows::Seam;
    }
    out
}

/// What is sewn on the sleeve: a silver hem, a gold line, stars, and one planet in gold.
fn sewn(us: f64, vs: f64, deep: f64) -> Shows {
    if deep < 0.150 {
        return Shows::Hem;
    }
    if deep < 0.150 + 1.1 * PX {
        return Shows::Seam;
    }
    if (deep - 0.235).abs() < 0.030 {
        return Shows::Braid;
    }
    // the planet and its ring, in pixels
    let (pu, pv) = ((us - 0.02) / PX, (vs + 2.16) / PX);
    let (ru, rv) = (0.913 * pu + 0.408 * pv, -0.408 * pu + 0.913 * pv);
    let ring = (ru / 12.5) * (ru / 12.5) + (rv / 3.9) * (rv / 3.9);
    let ring = ring < 1.0 && ring > 0.52;
    let disc = pu * pu + pv * pv < 6.3 * 6.3;
    if disc && !(ring && rv > 0.0) {
        return Shows::Planet(if pu + pv < -2.0 {
            3
        } else if pu + pv < 4.0 {
            2
        } else {
            1
        });
    }
    if ring {
        return Shows::Planet(2);
    }
    // the stars, one in every other patch
    let (gu, gv) = ((us / 0.20).floor(), (vs / 0.20).floor());
    let cell = (gu as i64 as u64).wrapping_mul(7919) ^ gv as i64 as u64;
    let r = |j: u64| rnd(193 + j, cell);
    if deep > 0.36 && r(2) < 0.52 {
        let du = (us / 0.20 - gu - 0.2 - 0.6 * r(0)).abs() * 0.20 / PX;
        let dv = (vs / 0.20 - gv - 0.2 - 0.6 * r(1)).abs() * 0.20 / PX;
        let when = twinkles(r(3));
        if r(2) < 0.10 && ((du < 0.6 && dv < 2.6) || (dv < 0.6 && du < 2.6)) {
            return Shows::Big(when);
        }
        if du < 0.62 && dv < 0.62 {
            return if r(3) > 0.7 {
                Shows::Gold(when)
            } else {
                Shows::Pale(when)
            };
        }
    }
    Shows::Plain
}

/// The part of the way `from`..`to` on which `a` + `b` times it is within `r` of 0.
fn meets((a, b): (f64, f64), r: f64, (from, to): (f64, f64)) -> (f64, f64) {
    if b.abs() < 1e-9 {
        return if a.abs() <= r { (from, to) } else { (from, from) };
    }
    let (p, q) = ((-r - a) / b, (r - a) / b);
    let from = p.min(q).ceil().clamp(from, to);
    (from, p.max(q).ceil().clamp(from, to))
}

/// Draws hand `h`: its shadow on what is there, itself, the ink round it.
pub(super) fn draw(arr: &mut Img<f32>, cam: &Cam, h: &Hand) {
    let (s, c) = (dmath::sin(h.point), dmath::cos(h.point));
    let back = |u: f64, v: f64| {
        let (u, v) = (u * SIZE * h.mirror, v * SIZE);
        px(cam, h.at[0] + u * c - v * s, h.at[1] + u * s + v * c, h.high).0
    };
    // the box of it: the hand, and the sleeve as far as it runs
    let corners: [P2; 8] = [
        back(-1.95, 1.4),
        back(1.4, 1.4),
        back(-1.95, -1.6),
        back(1.4, -1.6),
        back(-2.2, -8.5),
        back(2.2, -8.5),
        back(-1.3, 0.9),
        back(1.3, 0.9),
    ];
    let win = Cel::round(corners, 3.0 + h.shadow.1 as f64);
    if win.w == 0 || win.h == 0 {
        return;
    }
    let plane = Plane::new(cam, h.high);
    let on = |q: [f64; 2]| {
        let (dx, dz) = (q[0] - h.at[0], q[1] - h.at[1]);
        ((dx * c + dz * s) / SIZE * h.mirror, (dz * c - dx * s) / SIZE)
    };
    // (closed and with no finger up it is always the same one)
    let bones = (h.closed != 1.0 || h.raised > 0.0).then(|| Bones::new(h));
    let lag = (dmath::sin(h.lag * h.mirror), dmath::cos(h.lag));
    let (w, high) = (win.w as usize, win.h as usize);
    let mut dots = vec![Dot::default(); w * high];
    let mut highs = vec![LOW as f32; if bones.is_some() { w * high } else { 0 }];
    // from where to where it is on every row
    let mut rows = Vec::with_capacity(high);
    for y in 0..win.h {
        let (mut from, mut to) = (win.w, 0);
        // along a row the hand goes by evenly
        let [(ua, va), (ub, vb)] = [0, win.w].map(|x| on(plane.hit(win.x0 + x, win.y0 + y)));
        let (du, dv) = ((ub - ua) / win.w as f64, (vb - va) / win.w as f64);
        let (first, last) = meets((ua, du), 2.0, meets((va + 3.6, dv), 5.1, (0.0, win.w as f64)));
        for x in first as i64..last as i64 {
            let (u, v) = (ua + du * x as f64, va + dv * x as f64);
            let i = y as usize * w + x as usize;
            let mut d = match &bones {
                Some(b) => {
                    let (d, high) = b.dot(u, v);
                    highs[i] = high as f32;
                    d
                }
                None => FIST.at([u, v]).unwrap_or_default(),
            };
            if v < -1.0 && v > -8.4 {
                match (CLOTHES.at(on_sleeve(u, v, lag)).unwrap_or_default(), d.is) {
                    (q, _) if q.is == Is::Sleeve => d = q,
                    (q, Is::Skin) if q.shows == Shows::Seam => d.is = Is::Gap,
                    (q, Is::Nothing) => d.is = q.is,
                    _ => {}
                }
            }
            if d.is != Is::Nothing {
                (from, to) = (from.min(x), x + 1);
                dots[i] = d;
            }
        }
        rows.push((from, to));
    }
    // how much steeper a unit across and along it, on the hand and on the sleeve, makes the picture across and down
    let mid = px(cam, h.at[0], h.at[1], h.high).0;
    let by = [(0, 0), (1, 0), (0, 1)].map(|d| on(plane.hit(mid.0 as i64 + d.0, mid.1 as i64 + d.1)));
    let ways = |q: [[f64; 2]; 3]| [1, 2].map(|i| [0, 1].map(|j| (q[i][j] - q[0][j]) / PX));
    let ways = [ways(by.map(|q| [q.0, q.1])), ways(by.map(|q| on_sleeve(q.0, q.1, lag)))];
    let light = |i: usize, d: &Dot| {
        let g = d.slope.map(|v| f64::from(v) / STEEP);
        let on = ways[usize::from(d.is == Is::Sleeve)].map(|w| w[0] * g[0] + w[1] * g[1]);
        lit(if d.is == Is::Skin && bones.is_some() {
            let up = |j: usize| if dots[j].is == Is::Sleeve { highs[i] } else { highs[j] };
            steep(i, (w, high), up)
        } else {
            on
        })
    };
    // what each pixel is, with a border of nothing: a row of it is `wide`
    let wide = w + 2;
    let mut is = vec![Is::Nothing; wide * (high + 2)];
    for (y, &(from, to)) in rows.iter().enumerate() {
        for x in from as usize..to.max(from) as usize {
            is[(y + 1) * wide + x + 1] = dots[y * w + x].is;
        }
    }
    let on = |x: i64, y: i64| is[(y + 1) as usize * wide + (x + 1) as usize];
    // what it throws on what lies under it
    if h.shadow != (0, 0) {
        for (y, &(from, to)) in (h.shadow.1..win.h).zip(&rows) {
            for x in from..to.min(win.w - h.shadow.0) {
                let (to, under) = (x + h.shadow.0, on(x, y - h.shadow.1));
                if under != Is::Nothing && on(to, y) == Is::Nothing {
                    arr.px_mut((to + win.x0) as usize, (y + win.y0) as usize)
                        .iter_mut()
                        .for_each(|v| *v *= SHADE);
                }
            }
        }
    }
    for j in 0..high {
        // (a pixel more on every side, for the ink)
        let near = rows[j.saturating_sub(1)..(j + 2).min(high)].iter();
        let (from, to) = near.fold((win.w, 0), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        for x in (from - 1).max(0)..(to + 1).min(win.w) {
            let (i, k) = (j * w + x as usize, (j + 1) * wide + x as usize + 1);
            let (d, me) = (&dots[i], is[k]);
            // left, above, right, below
            let next = [is[k - 1], is[k - wide], is[k + 1], is[k + wide]];
            if me == Is::Nothing {
                if next.iter().any(|q| *q != Is::Nothing) {
                    put(arr, x + win.x0, j as i64 + win.y0, INK);
                }
                continue;
            }
            let (x, y) = (x + win.x0, j as i64 + win.y0);
            let by = BAYER[(y % 4) as usize][(x % 4) as usize] - 0.5;
            // on its edge: 0 on the side of the light, 1 on the other
            let edge = |out: fn(Is) -> bool| {
                let any = next.iter().any(|q| *q != me && out(*q));
                any.then(|| usize::from(!(out(next[0]) || out(next[1]))))
            };
            let col = match me {
                Is::Nothing | Is::Gap => {
                    put(arr, x, y, INK);
                    continue;
                }
                Is::Inside => INSIDE,
                Is::Skin => match edge(|q| matches!(q, Is::Nothing | Is::Inside)) {
                    Some(side) => RIM[side],
                    None => skin(d.shows, light(i, d), by, h.t),
                },
                Is::Sleeve => {
                    let hem = matches!(d.shows, Shows::Hem | Shows::Seam);
                    match edge(|q| q != Is::Sleeve).filter(|_| !hem) {
                        Some(side) => HEM[side],
                        None => sleeve(d.shows, light(i, d), by, h.t),
                    }
                }
            };
            put(arr, x, y, col.map(|c| c * h.dim));
        }
    }
}

/// How steep the picture is across and down at pixel `i` of a window so wide and high, by how `high` its neighbours are.
fn steep(i: usize, (w, h): (usize, usize), high: impl Fn(usize) -> f32) -> [f64; 2] {
    let (x, y) = (i % w, i / w);
    let d = |a: usize, b: usize, n: usize| f64::from(high(b) - high(a)) / PX / n.max(1) as f64;
    let (xa, xb) = (x.saturating_sub(1), (x + 1).min(w - 1));
    let (ya, yb) = (y.saturating_sub(1), (y + 1).min(h - 1));
    [d(y * w + xa, y * w + xb, xb - xa), d(ya * w + x, yb * w + x, yb - ya)]
}

/// The light on what is so steep.
fn lit([x, y]: [f64; 2]) -> f64 {
    (-x * LIGHT[0] - y * LIGHT[1] + LIGHT[2]) / (x * x + y * y + 1.0).sqrt()
}

fn put(arr: &mut Img<f32>, x: i64, y: i64, c: V3) {
    arr.px_mut(x as usize, y as usize)
        .copy_from_slice(&c.map(|v| v.clamp(0.0, 255.0) as f32));
}

/// The skin's colour in the light `l`.
fn skin(shows: Shows, l: f64, by: f64, t: f64) -> V3 {
    let v = (l * 0.93 + 0.10) * 5.2 - 0.45;
    let q = (v + by * 0.35).clamp(0.0, 5.0) as usize;
    match shows {
        Shows::Nail => {
            let q = ((l * 0.9 + 0.25) * 3.6).clamp(1.0, 4.0) as usize;
            [SILVER[q][0] * 0.86, SILVER[q][1] * 0.92, SILVER[q][2]]
        }
        Shows::Wrinkle => SKIN[q.saturating_sub(2)],
        Shows::Star(at) if q <= 1 => {
            let k = twinkle(at, t, 6.0, 0.2);
            [150.0 * k, 176.0 * k, 240.0 * k]
        }
        _ => SKIN[q],
    }
}

/// The sleeve's colour in the light `l`.
fn sleeve(shows: Shows, l: f64, by: f64, t: f64) -> V3 {
    let q = ((l * 0.95 + 0.12) * 4.2 + by * 0.4).clamp(0.0, 4.0) as usize;
    let star = |at: u8, c: V3| {
        let k = twinkle(at, t, 7.0, 0.44);
        c.map(|v| v * k)
    };
    match shows {
        Shows::Hem => SILVER[q],
        Shows::Seam => CLOTH[0],
        Shows::Braid => GOLD[q.min(3)],
        Shows::Planet(tone) => GOLD[usize::from(tone)],
        Shows::Big(at) => star(at, [255.0, 250.0, 232.0]),
        Shows::Gold(at) => star(at, GOLD[2]),
        Shows::Pale(at) => star(at, [214.0, 226.0, 255.0]),
        _ => CLOTH[(((l * 0.9 + 0.12) * 4.0 - 0.35) + by * 0.45).clamp(0.0, 4.0) as usize],
    }
}

// ------------------------------------------------------------------ what they hold

/// An end plate of the hourglass: half as wide and half as deep as this, between these heights.
pub(super) const LID: [f64; 2] = [1.02, 0.15];
pub(super) const LID_Y: [f64; 2] = [0.42, 0.80];
/// Its wood on top, on its side, at the foot of that, polished; the bead round it.
const WOOD: [V3; 4] = [
    [122.0, 76.0, 58.0],
    [58.0, 34.0, 40.0],
    [36.0, 22.0, 34.0],
    [158.0, 104.0, 72.0],
];
const WOOD_EDGE: V3 = [214.0, 170.0, 130.0];
const BEAD: V3 = [236.0, 190.0, 92.0];

/// An end plate with its middle at `at`, turned like a hand that points `point`, `lift` over its place, `dim` bright.
pub(super) fn lid(arr: &mut Img<f32>, cam: &Cam, at: [f64; 2], point: f64, lift: f64, dim: f64) {
    let (s, c) = (dmath::sin(point), dmath::cos(point));
    let y = LID_Y.map(|v| v + lift);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| {
        let (u, v) = (a * LID[0], b * LID[1]);
        [at[0] + u * c - v * s, at[1] + u * s + v * c]
    });
    let win = Cel::round(corners.iter().flat_map(|q| y.map(|h| px(cam, q[0], q[1], h).0)), 3.0);
    if win.w == 0 || win.h == 0 {
        return;
    }
    let planes = y.map(|y| Plane::new(cam, y));
    let local = |x: i64, y: i64, h: usize| {
        let q = planes[h].hit(x, y);
        let (dx, dz) = (q[0] - at[0], q[1] - at[1]);
        [dx * c + dz * s, dz * c - dx * s]
    };
    // on its top (2), its side (1), not on it (0): whether the ray passes through it between its two heights
    let on = |x: i64, z: i64| {
        let (a, b) = (local(x, z, 1), local(x, z, 0));
        if a[0].abs() < LID[0] && a[1].abs() < LID[1] {
            return 2;
        }
        let (mut from, mut to) = (0.0f64, 1.0f64);
        for i in 0..2 {
            let d = b[i] - a[i];
            let (p, q) = ((-LID[i] - a[i]) / d, (LID[i] - a[i]) / d);
            if d.abs() < 1e-9 {
                if a[i].abs() >= LID[i] {
                    return 0;
                }
                continue;
            }
            (from, to) = (from.max(p.min(q)), to.min(p.max(q)));
        }
        i32::from(from < to)
    };
    for (x, z) in win.cells() {
        let col = match on(x, z) {
            0 => {
                if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|d| on(x + d.0, z + d.1) > 0)
                {
                    put(arr, x, z, INK);
                }
                continue;
            }
            1 => WOOD[if on(x, z + 2) == 0 { 2 } else { 1 }],
            _ => {
                let v = local(x, z, 1)[1];
                if on(x, z - 1) < 2 || on(x - 1, z) < 2 {
                    WOOD_EDGE
                } else if (v.abs() - LID[1] * 0.55).abs() < 0.018 {
                    BEAD
                } else if v.abs() < LID[1] * 0.35 {
                    WOOD[3]
                } else {
                    WOOD[0]
                }
            }
        };
        put(arr, x, z, col.map(|v| v * dim));
    }
}
