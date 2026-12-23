//! The harp seal: how it is built and drawn. Its body is a row of balls along a spine, its head six more, and all of them make
//! one skin, shaded in four tones; the tail fan and the front flippers are flat paddles, and the harp-shaped mark lies on its
//! back. A pose is a set of numbers, so any two can be mixed, and what is drawn (a [`Figure`]) can be mixed too: even the seal
//! and the harp it bends into. How it moves is `acts.rs`.
//!
//! Every number is in the picture's pixels at scale 1 (a ball of 21.6 px radius without its ring). Its yaw is in radians: 0
//! looks to the right of the picture, a quarter turn away from us, minus a quarter turn at us.

use bf_core::dmath as dm;

use super::canvas::{Canvas, P2, Rgb, mix, near};

/// How far the middle of its own ball stands above the nose or the tail it rests on.
pub(super) const BALL: f64 = 31.0;
/// How big the whole seal is drawn; the face keeps nearly its size.
const SIZE: f64 = 0.86;
/// How much rounder a full seal is: times the last number of every ball of a pose's spine.
const ROUNDER: f64 = 1.75;
/// The balls along its spine, and the steps between two of a pose's.
const BALLS: usize = 5 * STEPS + 1;
const STEPS: usize = 10;

const INK: Rgb = [24, 18, 30];
const SOFT: Rgb = [118, 92, 66];
const CREAM: [Rgb; 4] = [[166, 138, 98], [212, 188, 142], [244, 228, 190], [255, 248, 228]];
const BELLY: [Rgb; 4] = [[190, 166, 126], [232, 212, 170], [252, 242, 214], [255, 252, 240]];
const MARK: Rgb = [46, 34, 44];
const MARK_STRING: Rgb = [150, 124, 88];
const LIT: Rgb = [204, 88, 10];
const LIT_STRING: Rgb = [246, 140, 16];
const EYE: Rgb = [20, 14, 26];
const EYE_LOW: Rgb = [132, 120, 150];
const SHINE: Rgb = [255, 255, 255];
const NOSE: Rgb = [38, 28, 38];
const NOSE_SHINE: Rgb = [140, 122, 134];
const MOUTH: Rgb = [110, 34, 44];
const TONGUE: Rgb = [226, 112, 112];
const WHISKER: Rgb = [84, 66, 64];
const PEG: Rgb = [255, 190, 50];
const PEG_SHINE: Rgb = [255, 246, 190];
/// The harp's ropes from the outermost in: gold, the red C, gold, the black F, gold; each with its light.
const ROPES: [(Rgb, Rgb); 5] = [
    ([232, 176, 64], [255, 228, 140]),
    ([196, 44, 44], [244, 116, 96]),
    ([232, 176, 64], [255, 228, 140]),
    ([58, 44, 66], [112, 94, 124]),
    ([232, 176, 64], [255, 228, 140]),
];
const FISH: [Rgb; 3] = [[134, 158, 186], [186, 206, 224], [240, 248, 252]];
const ICE: Rgb = [150, 192, 226];
const ICE_STRIPE: Rgb = [196, 226, 246];
const ICE_EDGE: Rgb = [240, 250, 255];
const STAR: Rgb = [255, 236, 170];
/// Where the light comes from (right, down, towards us), and where the four tones part.
const LIGHT: V3 = [-0.50, -0.64, 0.58];
const TONES: [f64; 3] = [-0.12, 0.30, 0.80];

/// A place or a way on the picture: right, down, towards us.
type V3 = [f64; 3];

fn along(a: V3, b: V3, u: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-6);
    a.map(|v| v / l)
}

/// `v` turned by `d` (clockwise on the picture).
fn turned(v: P2, d: f64) -> P2 {
    let (s, c) = (dm::sin(d), dm::cos(d));
    (v.0 * c - v.1 * s, v.0 * s + v.1 * c)
}

fn blend<const N: usize>(a: &[f64; N], b: &[f64; N], u: f64) -> [f64; N] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}

fn blend2(a: P2, b: P2, u: f64) -> P2 {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

/// How it holds itself. In its own directions: forward, to its left, up.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    /// Six balls from the tail to the neck: forward, left, up, radius, and how much rounder it gets there with fish.
    pub spine: [[f64; 5]; 6],
    /// Its head: forward, left, up; then in degrees how far the nose points up and how far the head turns away from us
    /// (less than nothing: towards us).
    pub head: [f64; 5],
    /// The tail fan: how far it lifts (radians), how wide it opens (degrees), how long it is.
    pub tail: [f64; 3],
    /// The tip of the front flipper nearer to us, from the shoulder: forward, outward, up; and its half-width.
    pub near: [f64; 4],
    /// The same of the farther one.
    pub far: [f64; 4],
    /// Where the flippers grow from: outward and up, in parts of the body's radius.
    pub root: [f64; 2],
    /// How high we look down on it from: the sine of the angle.
    pub tilt: f64,
    /// 1 when it lies on its back.
    pub belly: f64,
    /// Over a half: both flippers lie under the body.
    pub under: f64,
    /// Over a half: the nearer flipper goes in front of the face.
    pub over: f64,
}

const SHOULDER: [f64; 2] = [0.72, -0.35];
const SITTING: [[f64; 5]; 6] = [
    [-66.0, 0.0, 6.0, 3.0, 1.0],
    [-54.0, 0.0, 8.0, 7.0, 2.0],
    [-39.0, 0.0, 11.0, 11.0, 5.0],
    [-22.0, 0.0, 13.0, 13.5, 7.0],
    [-9.0, 0.0, 18.0, 13.5, 5.0],
    [-5.0, 0.0, 31.0, 11.5, 2.0],
];
const PROP: [f64; 4] = [6.0, 8.0, -13.0, 6.0];
/// Flippers out to the sides.
pub(super) const WIDE: [f64; 4] = [3.0, 20.0, -3.0, 6.0];
const CLAPPED: [f64; 4] = [19.0, -7.0, 5.0, 6.0];

impl Pose {
    /// It sits with its ball on its nose.
    pub const REST: Pose = Pose {
        spine: SITTING,
        head: [-5.0, 0.0, 44.0, 62.0, 0.0],
        tail: [0.15, 28.0, 19.0],
        near: PROP,
        far: PROP,
        root: SHOULDER,
        tilt: 0.55,
        belly: 0.0,
        under: 0.0,
        over: 0.0,
    };
    /// The ball has just come down on it: everything gives a little.
    pub const SQUASH: Pose = Pose {
        spine: [
            [-67.0, 0.0, 6.0, 3.0, 1.0],
            [-55.0, 0.0, 8.0, 7.0, 2.0],
            [-40.0, 0.0, 11.0, 11.5, 5.0],
            [-23.0, 0.0, 12.0, 14.5, 7.0],
            [-10.0, 0.0, 15.0, 14.5, 5.0],
            [-6.0, 0.0, 25.0, 12.5, 2.0],
        ],
        head: [-5.0, 0.0, 36.0, 60.0, 0.0],
        near: [9.0, 12.0, -9.0, 6.0],
        far: [9.0, 12.0, -9.0, 6.0],
        ..Pose::REST
    };
    /// Flat on its belly, at full speed.
    pub const SLIDE: Pose = Pose {
        spine: [
            [-84.0, 0.0, 9.0, 3.0, 1.0],
            [-72.0, 0.0, 8.0, 7.0, 2.0],
            [-56.0, 0.0, 11.0, 11.0, 5.0],
            [-38.0, 0.0, 13.0, 13.5, 7.0],
            [-22.0, 0.0, 14.0, 13.5, 5.0],
            [-12.0, 0.0, 20.0, 11.5, 2.0],
        ],
        head: [-5.0, 0.0, 30.0, 40.0, 0.0],
        tail: [0.35, 30.0, 19.0],
        near: [-17.0, 9.0, -5.0, 6.0],
        far: [-17.0, 9.0, -5.0, 6.0],
        ..Pose::REST
    };
    /// The head thrown up, the flippers out: the ball has just left.
    pub const TOSS: Pose = Pose {
        spine: [
            [-60.0, 0.0, 4.0, 3.0, 1.0],
            [-49.0, 0.0, 7.0, 7.0, 2.0],
            [-35.0, 0.0, 11.0, 11.0, 5.0],
            [-20.0, 0.0, 15.0, 13.5, 7.0],
            [-9.0, 0.0, 25.0, 13.0, 5.0],
            [-5.0, 0.0, 39.0, 11.0, 2.0],
        ],
        head: [-4.0, 0.0, 53.0, 78.0, 0.0],
        tail: [-0.2, 28.0, 19.0],
        near: WIDE,
        far: WIDE,
        ..Pose::REST
    };
    /// Under the ball, waiting for it.
    pub const WAIT: Pose = Pose {
        spine: [
            [-63.0, 0.0, 5.0, 3.0, 1.0],
            [-51.5, 0.0, 7.5, 7.0, 2.0],
            [-37.0, 0.0, 11.0, 11.0, 5.0],
            [-21.0, 0.0, 14.0, 13.5, 7.0],
            [-9.0, 0.0, 21.5, 13.2, 5.0],
            [-5.0, 0.0, 35.0, 11.2, 2.0],
        ],
        head: [-4.5, 0.0, 48.0, 72.0, 0.0],
        tail: [0.1, 30.0, 19.0],
        near: WIDE,
        far: WIDE,
        ..Pose::REST
    };
    /// Whirling round, the tail stretched out behind.
    pub const WHIP: Pose = Pose {
        spine: [
            [-68.0, -17.0, 12.0, 4.0, 1.0],
            [-56.0, -15.0, 10.0, 7.5, 2.0],
            [-41.0, -9.0, 11.0, 11.0, 5.0],
            [-25.0, -2.0, 13.0, 13.5, 7.0],
            [-11.0, 1.0, 16.0, 13.0, 5.0],
            [-3.0, 0.0, 24.0, 11.5, 2.0],
        ],
        head: [2.0, -1.0, 35.0, 30.0, -34.0],
        tail: [0.0, 34.0, 27.0],
        near: WIDE,
        far: WIDE,
        ..Pose::REST
    };
    /// Upright, the flippers together, the ball on its nose.
    pub const CLAP: Pose = Pose {
        spine: [
            [-54.0, 0.0, 6.0, 3.0, 1.0],
            [-44.0, 0.0, 8.0, 7.0, 2.0],
            [-31.0, 0.0, 12.0, 11.5, 5.0],
            [-18.0, 0.0, 17.0, 14.0, 7.0],
            [-9.0, 0.0, 28.0, 13.5, 5.0],
            [-6.0, 0.0, 41.0, 11.5, 2.0],
        ],
        head: [-5.0, 0.0, 54.0, 62.0, 0.0],
        tail: [0.35, 28.0, 19.0],
        near: CLAPPED,
        far: CLAPPED,
        ..Pose::REST
    };
    /// The same without the ball: it looks at us with both eyes.
    pub const EAT: Pose = Pose {
        head: [-4.0, 0.0, 43.0, 30.0, -36.0],
        tail: [0.3, 28.0, 19.0],
        ..Pose::REST
    };
    /// Barking, without the ball, the flippers together.
    pub const ARF: Pose = Pose {
        head: [-4.0, 0.0, 43.0, 32.0, -40.0],
        tail: [0.5, 28.0, 19.0],
        near: CLAPPED,
        far: CLAPPED,
        ..Pose::REST
    };
    /// Flat on its belly, seen from above, all four flippers out.
    pub const SPLAT: Pose = Pose {
        spine: [
            [-50.0, 0.0, 3.0, 4.0, 1.0],
            [-41.0, 0.0, 5.0, 9.0, 3.0],
            [-29.0, 0.0, 7.0, 14.0, 6.0],
            [-14.0, 0.0, 8.0, 17.5, 8.0],
            [-1.0, 0.0, 8.0, 16.0, 5.0],
            [9.0, 0.0, 9.0, 13.0, 2.0],
        ],
        head: [18.0, 0.0, 11.0, 20.0, 0.0],
        tail: [0.0, 34.0, 19.0],
        near: [6.0, 24.0, -2.0, 6.0],
        far: [6.0, 24.0, -2.0, 6.0],
        tilt: 0.84,
        under: 1.0,
        ..Pose::REST
    };
    /// A bow with the ball still on its nose: the chest goes down, the tail up, one flipper behind it like a gentleman's.
    pub const DIP: Pose = Pose {
        spine: [
            [-60.0, 0.0, 26.0, 3.0, 1.0],
            [-51.0, 0.0, 20.0, 7.0, 2.0],
            [-38.0, 0.0, 16.0, 11.0, 5.0],
            [-22.0, 0.0, 13.0, 13.5, 7.0],
            [-9.0, 0.0, 12.0, 13.5, 5.0],
            [-3.0, 0.0, 17.0, 11.5, 2.0],
        ],
        head: [2.0, 0.0, 25.0, 48.0, 0.0],
        tail: [0.8, 30.0, 19.0],
        near: [-13.0, 14.0, 6.0, 6.0],
        far: [16.0, 2.0, -3.0, 6.0],
        ..Pose::REST
    };
    /// The deepest bow: the chin on the floor, the tail straight up.
    pub const BOW: Pose = Pose {
        spine: [
            [-54.0, 0.0, 42.0, 3.0, 1.0],
            [-47.0, 0.0, 33.0, 7.0, 2.0],
            [-37.0, 0.0, 23.0, 11.5, 5.0],
            [-22.0, 0.0, 16.0, 13.5, 7.0],
            [-8.0, 0.0, 13.0, 12.5, 4.0],
            [2.0, 0.0, 12.0, 11.0, 2.0],
        ],
        head: [12.0, 0.0, 15.0, -14.0, -42.0],
        tail: [1.0, 30.0, 19.0],
        near: WIDE,
        far: WIDE,
        ..Pose::REST
    };
    /// On its back, the flippers in the air.
    pub const DEAD: Pose = Pose {
        spine: [
            [-66.0, 0.0, 8.0, 3.0, 1.0],
            [-54.0, 0.0, 9.0, 7.0, 2.0],
            [-39.0, 0.0, 12.0, 11.5, 5.0],
            [-22.0, 0.0, 13.0, 14.0, 7.0],
            [-7.0, 0.0, 13.0, 13.0, 5.0],
            [5.0, 0.0, 13.0, 11.0, 2.0],
        ],
        head: [15.0, 0.0, 14.0, 30.0, -50.0],
        tail: [0.5, 26.0, 19.0],
        near: [-5.0, 9.0, 17.0, 6.0],
        far: [9.0, 3.0, 19.0, 5.5],
        root: [0.45, 0.62],
        belly: 1.0,
        ..Pose::REST
    };
    /// Still on its back, but the head has come up: is anybody looking?
    pub const PEEK: Pose = Pose {
        spine: [
            [-66.0, 0.0, 8.0, 3.0, 1.0],
            [-54.0, 0.0, 9.0, 7.0, 2.0],
            [-39.0, 0.0, 12.0, 11.5, 5.0],
            [-22.0, 0.0, 13.0, 14.0, 7.0],
            [-7.0, 0.0, 13.0, 13.0, 5.0],
            [4.0, 0.0, 17.0, 11.0, 2.0],
        ],
        head: [9.0, 0.0, 29.0, 18.0, -52.0],
        ..Pose::DEAD
    };
    /// Head down, back humped, a fish on its way out; the tail is up, with the ball on it.
    pub const COUGH: Pose = Pose {
        spine: [
            [-52.0, 0.0, 47.0, 3.0, 1.0],
            [-48.0, 0.0, 36.0, 7.0, 2.0],
            [-39.0, 0.0, 24.0, 11.0, 5.0],
            [-23.0, 0.0, 20.0, 14.0, 7.0],
            [-9.0, 0.0, 22.0, 13.0, 5.0],
            [0.0, 0.0, 25.0, 11.0, 2.0],
        ],
        head: [8.0, 0.0, 28.0, -4.0, -42.0],
        tail: [1.3, 28.0, 19.0],
        ..Pose::REST
    };
    /// The tail straight up with the ball on it, the head low, looking back at it.
    pub const TAIL: Pose = Pose {
        spine: [
            [-52.0, 0.0, 50.0, 3.0, 1.0],
            [-49.0, 0.0, 38.0, 7.0, 2.0],
            [-42.0, 0.0, 24.0, 11.0, 5.0],
            [-27.0, 0.0, 14.0, 13.5, 7.0],
            [-10.0, 0.0, 14.0, 13.0, 5.0],
            [0.0, 0.0, 22.0, 11.5, 2.0],
        ],
        head: [6.0, 0.0, 33.0, 34.0, -10.0],
        tail: [1.35, 28.0, 19.0],
        near: WIDE,
        far: WIDE,
        ..Pose::REST
    };
    /// Stretched out on its belly, the tail flat on the floor, the head up and turned to us.
    pub const SAVE: Pose = Pose {
        spine: [
            [-78.0, 0.0, 4.0, 3.5, 1.0],
            [-65.0, 0.0, 6.0, 7.0, 2.0],
            [-48.0, 0.0, 10.0, 11.0, 5.0],
            [-30.0, 0.0, 13.0, 13.5, 7.0],
            [-15.0, 0.0, 15.0, 13.5, 5.0],
            [-6.0, 0.0, 24.0, 11.5, 2.0],
        ],
        head: [0.0, 0.0, 36.0, 18.0, -42.0],
        tail: [0.0, 40.0, 24.0],
        near: WIDE,
        far: WIDE,
        ..Pose::REST
    };
    /// One flipper stretched out: that one!
    pub const POINT: Pose = Pose {
        spine: Pose::CLAP.spine,
        head: [-4.0, 0.0, 53.0, 62.0, 0.0],
        near: [30.0, 7.0, 7.0, 5.5],
        far: PROP,
        ..Pose::REST
    };
    /// The orca's pose, ball up, one flipper out.
    pub const POSE: Pose = Pose {
        spine: Pose::CLAP.spine,
        head: [-4.0, 0.0, 53.0, 66.0, 0.0],
        tail: [0.6, 32.0, 21.0],
        near: [26.0, 8.0, -1.0, 6.0],
        far: PROP,
        ..Pose::REST
    };
    /// Both flippers over its eyes.
    pub const HIDE: Pose = Pose {
        spine: Pose::SQUASH.spine,
        head: [-5.0, 0.0, 36.0, 60.0, 0.0],
        near: [10.0, 3.0, 45.0, 7.5],
        far: [19.0, 0.0, 40.0, 6.0],
        over: 1.0,
        ..Pose::REST
    };

    /// This pose, `u` of the way to `b`.
    pub fn mix(&self, b: &Pose, u: f64) -> Pose {
        let f = |x: f64, y: f64| x + (y - x) * u;
        Pose {
            spine: std::array::from_fn(|i| blend(&self.spine[i], &b.spine[i], u)),
            head: blend(&self.head, &b.head, u),
            tail: blend(&self.tail, &b.tail, u),
            near: blend(&self.near, &b.near, u),
            far: blend(&self.far, &b.far, u),
            root: blend(&self.root, &b.root, u),
            tilt: f(self.tilt, b.tilt),
            belly: f(self.belly, b.belly),
            under: f(self.under, b.under),
            over: f(self.over, b.over),
        }
    }
}

/// What its eyes do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Eyes {
    Open,
    Shut,
    /// Two crosses.
    Dead,
    /// The one nearer to us open, the other shut.
    One,
}

/// The seal as it is at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Seal {
    pub pose: Pose,
    pub yaw: f64,
    /// 0 thin, 1 full of fish.
    pub fat: f64,
    /// How many of the mark's four strings shine; from 5 on its frame too.
    pub lit: usize,
    /// A fish on its way down: 0 at the mouth, 1 at the tail.
    pub gulp: Option<f64>,
    /// How far the mouth is open: 0 shut, 1 barking, 1.35 a fish coming out.
    pub mouth: f64,
    pub tongue: bool,
    pub eyes: Eyes,
    /// Pixels its body is rounder by for a breath.
    pub breath: f64,
}

impl Seal {
    pub fn new(pose: Pose, yaw: f64, fat: f64) -> Seal {
        Seal {
            pose,
            yaw,
            fat,
            lit: 0,
            gulp: None,
            mouth: 0.0,
            tongue: false,
            eyes: Eyes::Open,
            breath: 0.0,
        }
    }

    /// What there is to draw, from the point on the floor under its nose.
    pub fn figure(&self) -> Figure {
        let (p, fat) = (&self.pose, self.fat);
        let (sy, cy) = (dm::sin(self.yaw), dm::cos(self.yaw));
        let (se, ce) = (p.tilt, (1.0 - p.tilt * p.tilt).max(0.0).sqrt());
        let pic = |x: f64, y: f64, z: f64| [x, -(se * y + ce * z), se * z - ce * y];
        let own = |a: f64, s: f64, z: f64| pic(a * cy - s * sy, a * sy + s * cy, z);
        let long = 1.0 + 0.16 * fat;
        let ctrl: [[f64; 4]; 6] = std::array::from_fn(|i| {
            let [a, s, z, r, more] = p.spine[i];
            let more = more * ROUNDER * fat;
            let puff = ((r - 5.0) / 2.0).clamp(0.0, 1.0) * (0.8 + self.breath);
            let q = own(a * long * SIZE, s * long * SIZE, (z + 0.8 * more) * SIZE);
            [q[0], q[1], q[2], (r + puff + more) * SIZE]
        });
        let balls = smooth(&ctrl);
        // the floor under each ball, for the shadow: where it would lie with no height
        let flat: [[f64; 4]; 6] = std::array::from_fn(|i| {
            let [a, s, ..] = p.spine[i];
            let q = own(a * long * SIZE, s * long * SIZE, 0.0);
            [q[0], q[1], 0.0, ctrl[i][3]]
        });
        let floor = smooth(&flat).map(|q| [q[0] + 2.0, q[1] + 2.0, q[3] + 2.0, 0.5 * (q[3] + 2.0)]);
        // the head; with the ball on its nose it looks up more, and a little aside, the more it looks at us
        let [ha, hs, hz, pitch, turn] = p.head;
        let at_us = (-sy).max(0.0) * ((pitch - 25.0) / 12.0).clamp(0.0, 1.0);
        let pitch = (pitch + 12.0 * at_us).to_radians();
        let head_yaw = self.yaw + ((turn + 26.0 * at_us) * (cy / 0.3).clamp(-1.0, 1.0)).to_radians();
        let (sp, cp) = (dm::sin(pitch), dm::cos(pitch));
        let (sh, ch) = (dm::sin(head_yaw), dm::cos(head_yaw));
        let head = own(ha * long * SIZE, hs * SIZE, (hz + 2.0 * fat + 7.0 * at_us) * SIZE);
        let near_side = if cy > 0.0 { -1.0 } else { 1.0 };
        // the tail fan goes on along the picture's line of the last two balls
        let (t0, t1) = (balls[0], balls[STEPS]);
        let (dx, dy) = (t0[0] - t1[0], t0[1] - t1[1]);
        let l = (dx * dx + dy * dy).sqrt();
        let way = if l < 0.5 {
            (0.0, if sy > 0.0 { 1.0 } else { -1.0 })
        } else {
            let side = (-dx / l / 0.35).clamp(-1.0, 1.0);
            turned((dx / l, dy / l), side * p.tail[0] * 0.5)
        };
        // a flipper: from the shoulder out
        let shoulder = {
            let [a, s, z, _] = smooth_at(
                &p.spine
                    .map(|q| [q[0] * long, q[1] * long, q[2] + 0.8 * q[4] * ROUNDER * fat, 0.0]),
                37,
            );
            [a * SIZE, s * SIZE, z * SIZE, balls[37][3]]
        };
        let paw = |q: f64, tip: &[f64; 4], tone: usize| {
            let r = shoulder[3];
            let base = [
                shoulder[0],
                shoulder[1] + q * r * p.root[0],
                shoulder[2] + r * p.root[1],
            ];
            let b = own(base[0], base[1], base[2]);
            let e = own(
                base[0] + tip[0] * SIZE,
                base[1] + q * tip[1] * SIZE,
                base[2] + tip[2] * SIZE,
            );
            Paw {
                base: (b[0], b[1]),
                tip: (e[0], e[1]),
                w: tip[3],
                tone,
            }
        };
        // the mark, upright on the picture, sheared with the back; when it rolls over it goes down behind it
        let (m0, m1) = (balls[22], balls[28]);
        let (tx, ty) = (m1[0] - m0[0], m1[1] - m0[1]);
        let shear = if tx.abs() > 1.0 {
            (ty / tx).clamp(-0.5, 0.5)
        } else {
            0.0
        };
        let g = (1.0 + 0.25 * fat) * 0.5 * (1.0 + SIZE);
        let narrow = (0.72 + 0.28 * cy.abs()) * (0.3 + cy.abs() / 0.15).min(1.0);
        let fig = Figure {
            balls,
            floor,
            head,
            r: (14.0 + fat) * 0.5 * (1.0 + SIZE),
            f: pic(ch * cp, sh * cp, sp),
            u: pic(-ch * sp, -sh * sp, cp),
            s: pic(-sh, ch, 0.0),
            tail: (t0[0], t0[1]),
            way,
            fan: [(p.tail[2] + 3.0 * fat) * SIZE, p.tail[1].to_radians()],
            paws: [paw(-near_side, &p.far, 1), paw(near_side, &p.near, 2)],
            mark: [m0[0], m0[1] - 0.2 * m0[3] + 2.4 * m0[3] * p.belly],
            mark_size: [if cy >= 0.0 { g * narrow } else { -g * narrow }, g, shear],
            belly: p.belly,
            away: sy > 0.3,
            under: p.under > 0.5,
            over: p.over > 0.5,
            near_side,
            eyes: self.eyes,
            mouth: self.mouth,
            tongue: self.tongue,
            lit: self.lit,
            ropes: Vec::new(),
        };
        match self.gulp {
            Some(g) => fig.swallowing(g),
            None => fig,
        }
    }
}

/// The spine's balls between its six: each step is a point of the smooth curve through them.
fn smooth(p: &[[f64; 4]; 6]) -> [[f64; 4]; BALLS] {
    std::array::from_fn(|k| smooth_at(p, k))
}

fn smooth_at(p: &[[f64; 4]], k: usize) -> [f64; 4] {
    let last = p.len() - 1;
    let span = (k as f64 / (BALLS - 1) as f64) * last as f64;
    let i = (span.floor() as usize).min(last - 1);
    let t = span - i as f64;
    let (a, b, c, d) = (p[i.saturating_sub(1)], p[i], p[i + 1], p[(i + 2).min(last)]);
    std::array::from_fn(|j| {
        let (a, b, c, d) = (a[j], b[j], c[j], d[j]);
        0.5 * (2.0 * b
            + (c - a) * t
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
            + (3.0 * b - a - 3.0 * c + d) * t * t * t)
    })
}

/// Places on the picture.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Points {
    pub nose: P2,
    pub mouth: P2,
    /// The tip of the tail fan.
    pub tail: P2,
    /// Which way the nose points on the picture (as long as it is seen from the side, 1).
    pub way: P2,
    /// The middle of its body.
    pub mid: P2,
}

#[derive(Clone, Copy, Debug)]
struct Paw {
    base: P2,
    tip: P2,
    /// Its half-width; under 1 it is not there.
    w: f64,
    tone: usize,
}

/// One of the harp's ropes: from peg to peg over two corners.
#[derive(Clone, Copy, Debug)]
struct Rope {
    p: [P2; 4],
    hue: usize,
    /// How much of it is there, from the tail's peg on.
    part: f64,
}

/// Everything that is drawn of the seal, in pixels from its place at scale 1. Two of them can be mixed.
#[derive(Clone, Debug)]
pub(super) struct Figure {
    balls: [[f64; 4]; BALLS],
    /// The shadow: round spots on the floor (middle, half-width, half-height).
    floor: [[f64; 4]; BALLS],
    head: V3,
    r: f64,
    f: V3,
    u: V3,
    s: V3,
    tail: P2,
    way: P2,
    /// The fan's length and half its opening.
    fan: [f64; 2],
    paws: [Paw; 2],
    mark: [f64; 2],
    mark_size: [f64; 3],
    belly: f64,
    away: bool,
    under: bool,
    over: bool,
    near_side: f64,
    pub eyes: Eyes,
    pub mouth: f64,
    pub tongue: bool,
    pub lit: usize,
    ropes: Vec<Rope>,
}

impl Figure {
    /// This one, `u` of the way to `b`.
    pub fn mix(&self, b: &Figure, u: f64) -> Figure {
        if u <= 0.0 {
            return self.clone();
        }
        if u >= 1.0 {
            return b.clone();
        }
        let f = unit(along(self.f, b.f, u));
        let up = along(self.u, b.u, u);
        let k = dot(up, f);
        let up = unit(std::array::from_fn(|i| up[i] - k * f[i]));
        let side = along(self.s, b.s, u);
        let (k, l) = (dot(side, f), dot(side, up));
        let side = unit(std::array::from_fn(|i| side[i] - k * f[i] - l * up[i]));
        let way = blend2(self.way, b.way, u);
        let l = (way.0 * way.0 + way.1 * way.1).sqrt().max(1e-3);
        let late = if u < 0.5 { self } else { b };
        Figure {
            balls: std::array::from_fn(|i| blend(&self.balls[i], &b.balls[i], u)),
            floor: std::array::from_fn(|i| blend(&self.floor[i], &b.floor[i], u)),
            head: along(self.head, b.head, u),
            r: self.r + (b.r - self.r) * u,
            f,
            u: up,
            s: side,
            tail: blend2(self.tail, b.tail, u),
            way: (way.0 / l, way.1 / l),
            fan: blend(&self.fan, &b.fan, u),
            paws: std::array::from_fn(|i| {
                let (p, q) = (self.paws[i], b.paws[i]);
                Paw {
                    base: blend2(p.base, q.base, u),
                    tip: blend2(p.tip, q.tip, u),
                    w: p.w + (q.w - p.w) * u,
                    tone: p.tone,
                }
            }),
            mark: blend(&self.mark, &b.mark, u),
            mark_size: blend(&self.mark_size, &b.mark_size, u),
            belly: self.belly + (b.belly - self.belly) * u,
            mouth: self.mouth + (b.mouth - self.mouth) * u,
            ropes: Vec::new(),
            ..late.clone()
        }
    }

    /// With a fish on its way down: a bump, `g` from 0 at the mouth to 1 at the tail.
    pub fn swallowing(mut self, g: f64) -> Figure {
        for (i, b) in self.balls.iter_mut().enumerate() {
            let far = (1.0 - i as f64 / (BALLS - 1) as f64 - g) / 0.13;
            b[3] += 4.5 * SIZE * (1.0 - far * far).max(0.0);
        }
        self
    }

    /// Moved on the picture, its shadow with it.
    pub fn moved(mut self, d: P2) -> Figure {
        for q in &mut self.floor {
            q[0] += d.0;
            q[1] += d.1;
        }
        self.off_floor(d)
    }

    /// Lifted by `h` pixels: the shadow stays and gets smaller.
    pub fn lifted(mut self, h: f64) -> Figure {
        let k = 1.0 - 0.4 * (h / 90.0).clamp(0.0, 1.0);
        for q in &mut self.floor {
            q[2] *= k;
            q[3] *= k;
        }
        self.off_floor((0.0, -h))
    }

    fn off_floor(mut self, d: P2) -> Figure {
        let go = |p: P2| (p.0 + d.0, p.1 + d.1);
        for q in &mut self.balls {
            q[0] += d.0;
            q[1] += d.1;
        }
        self.head[0] += d.0;
        self.head[1] += d.1;
        self.tail = go(self.tail);
        self.mark = [self.mark[0] + d.0, self.mark[1] + d.1];
        for p in &mut self.paws {
            p.base = go(p.base);
            p.tip = go(p.tip);
        }
        for r in &mut self.ropes {
            r.p = r.p.map(go);
        }
        self
    }

    /// The other way round, left for right.
    fn mirrored(mut self) -> Figure {
        let go = |p: P2| (-p.0, p.1);
        for q in self.balls.iter_mut().chain(&mut self.floor) {
            q[0] = -q[0];
        }
        for v in [&mut self.head, &mut self.f, &mut self.u, &mut self.s] {
            v[0] = -v[0];
        }
        self.tail = go(self.tail);
        self.way = go(self.way);
        self.mark[0] = -self.mark[0];
        self.mark_size[0] = -self.mark_size[0];
        self.mark_size[2] = -self.mark_size[2];
        for p in &mut self.paws {
            p.base = go(p.base);
            p.tip = go(p.tip);
        }
        for r in &mut self.ropes {
            r.p = r.p.map(go);
        }
        self
    }

    /// A place on or round its head: along the nose, the crown and the side, in parts of the head's radius.
    fn on_head(&self, f: f64, u: f64, s: f64) -> V3 {
        std::array::from_fn(|i| self.head[i] + self.r * (f * self.f[i] + u * self.u[i] + s * self.s[i]))
    }

    /// Where its nose, mouth, tail and flipper are.
    pub fn points(&self, at: P2, s: f64) -> Points {
        let at = (at.0.round(), at.1.round());
        let go = |p: P2| (at.0 + s * p.0, at.1 + s * p.1);
        let flat = |p: V3| go((p[0], p[1]));
        let mid = self.balls[BALLS / 2];
        Points {
            nose: flat(self.on_head(1.15, -0.12, 0.0)),
            mouth: flat(self.on_head(0.98, -0.55, 0.0)),
            tail: go((
                self.tail.0 + self.way.0 * self.fan[0],
                self.tail.1 + self.way.1 * self.fan[0],
            )),
            way: (self.f[0], self.f[1]),
            mid: go((mid[0], mid[1])),
        }
    }

    /// Its shadow in black; lay it on the picture with 0.4.
    pub fn shadow(&self, c: &mut Canvas, at: P2, s: f64) {
        let at = (at.0.round(), at.1.round());
        for q in &self.floor {
            c.ellipse(
                (at.0 + s * q[0] + 0.5, at.1 + s * q[1] + 0.5),
                s * q[2],
                s * q[3],
                [0, 0, 0],
            );
        }
    }

    /// Draws it.
    pub fn draw(&self, c: &mut Canvas, at: P2, s: f64) -> Points {
        // on a canvas of its own first, so that what lies behind does not change its outline
        let at = (at.0.round(), at.1.round());
        let go = |p: P2| (at.0 + s * p.0, at.1 + s * p.1);
        let mut round: Vec<P2> = self.balls.iter().map(|q| go((q[0], q[1]))).collect();
        round.extend([go((self.head[0], self.head[1])), go(self.tail), go(self.paws[0].tip)]);
        round.push(go(self.paws[1].tip));
        let (xa, xb, ya, yb) = c.span(&round, 46.0 * s);
        let mut own = Canvas::new(xa, ya, (xb - xa + 1).max(0), (yb - ya + 1).max(0));
        self.paint(&mut own, &go, s);
        c.stamp(&own);
        self.points(at, s)
    }

    fn paint(&self, c: &mut Canvas, go: &impl Fn(P2) -> P2, s: f64) {
        let [far, close] = &self.paws;
        if !self.away {
            self.fan_out(c, go, s);
        }
        paddle(c, far, go, s);
        if self.under {
            paddle(c, close, go, s);
        }
        let mut balls: Vec<[f64; 4]> = self.balls.to_vec();
        for (f, u, side, r) in [
            (0.0, 0.0, 0.0, 1.0),
            (0.40, -0.14, -0.24, 0.62),
            (0.40, -0.14, 0.24, 0.62),
            (0.70, -0.22, -0.25, 0.43),
            (0.70, -0.22, 0.25, 0.43),
            (-0.35, -0.25, 0.0, 0.92),
        ] {
            let p = self.on_head(f, u, side);
            balls.push([p[0], p[1], p[2], self.r * r]);
        }
        for b in &mut balls {
            let p = go((b[0], b[1]));
            *b = [p.0, p.1, s * b[2], s * b[3]];
        }
        let ramp: [Rgb; 4] = std::array::from_fn(|i| mix(CREAM[i], BELLY[i], self.belly));
        let skin = Skin::of(c, &balls);
        skin.lay(c, &ramp);
        if self.away {
            self.fan_out(c, go, s);
        }
        self.marked(c, &skin, go, s);
        if !self.under && !self.over {
            paddle(c, close, go, s);
        }
        self.strung(c, go, s);
        self.face(c, go, s);
        if !self.under && self.over {
            paddle(c, close, go, s);
        }
    }

    /// The two hind flippers, three toes each: flat on the picture, so that they always read.
    fn fan_out(&self, c: &mut Canvas, go: &impl Fn(P2) -> P2, s: f64) {
        let ([l, open], w, root) = (self.fan, self.way, go(self.tail));
        let side = if w.0 < 0.0 { 1.0 } else { -1.0 };
        for q in [-1.0, 1.0] {
            let out = |d: f64, r: f64| {
                let v = turned(w, q * d);
                (root.0 + s * r * v.0, root.1 + s * r * v.1)
            };
            let back = (root.0 - s * 5.0 * w.0, root.1 - s * 5.0 * w.1);
            let hip = turned(w, q * 1.57);
            let p = [
                (back.0 + s * 3.0 * hip.0, back.1 + s * 3.0 * hip.1),
                out(1.25 * open, 0.62 * l),
                out(1.2 * open, l),
                out(0.86 * open, 0.88 * l),
                out(0.66 * open, 1.04 * l),
                out(0.42 * open, 0.86 * l),
                out(0.16 * open, 0.92 * l),
                back,
            ];
            flat(c, &p, if q * side > 0.0 { 2 } else { 1 });
        }
    }

    /// The harp on its back: the column in front, the bent neck on top, the soundboard behind; four strings.
    fn marked(&self, c: &mut Canvas, skin: &Skin, go: &impl Fn(P2) -> P2, s: f64) {
        let [gx, gy, shear] = self.mark_size;
        if gx.abs() < 0.2 {
            return;
        }
        let q = |p: P2| go((self.mark[0] + p.0 * gx, self.mark[1] + p.1 * gy + p.0 * gx * shear));
        let strings = [
            ((5.5, -8.0), (5.5, 7.0)),
            ((2.0, -7.0), (2.0, 4.0)),
            ((-1.5, -6.0), (-1.5, 1.0)),
            ((-5.0, -7.0), (-5.0, -1.0)),
        ];
        for (i, (a, b)) in strings.into_iter().enumerate() {
            let on = self.lit > i;
            let (w, col) = if on { (2.0, LIT_STRING) } else { (1.0, MARK_STRING) };
            stroke(c, q(a), q(b), w * s, col, |x, y| skin.back(x, y));
        }
        let col = if self.lit > 4 { LIT } else { MARK };
        let frame = [
            (9.0, 11.0),
            (-8.0, -2.0),
            (-9.0, -6.0),
            (-6.0, -9.0),
            (-1.0, -7.0),
            (4.0, -9.0),
            (8.5, -13.0),
            (9.0, 11.0),
        ];
        for w in frame.windows(2) {
            stroke(c, q(w[0]), q(w[1]), 2.8 * s, col, |x, y| skin.back(x, y));
        }
        stroke(c, q((6.0, 11.0)), q((12.0, 11.0)), 2.0 * s, col, |x, y| skin.back(x, y));
    }

    fn face(&self, c: &mut Canvas, go: &impl Fn(P2) -> P2, s: f64) {
        let see = |f: f64, u: f64, q: f64| f * self.f[2] + u * self.u[2] + q * self.s[2];
        let spot = |f: f64, u: f64, q: f64| {
            let p = self.on_head(f, u, q);
            go((p[0], p[1]))
        };
        for q in [-1.0, 1.0] {
            let v = see(0.56, 0.30, 0.6 * q);
            if v < 0.05 {
                continue;
            }
            let p = spot(0.56, 0.30, 0.6 * q);
            let (x, y) = (p.0.round() as i32, p.1.round() as i32);
            let shut = self.eyes == Eyes::Shut || (self.eyes == Eyes::One && q != self.near_side);
            if self.eyes == Eyes::Dead {
                for i in -2..=2 {
                    for (dx, dy) in [(i, i), (i, -i), (i + 1, i), (i + 1, -i)] {
                        c.put(x + dx, y + dy, EYE);
                    }
                }
            } else if shut {
                for (dx, dy) in [
                    (-3, -1),
                    (-3, 0),
                    (-2, 1),
                    (-1, 2),
                    (0, 2),
                    (1, 2),
                    (2, 1),
                    (3, 0),
                    (3, -1),
                ] {
                    c.put(x + dx, y + dy, EYE);
                }
            } else {
                spotted(
                    c,
                    (f64::from(x), f64::from(y)),
                    (2.3 + 1.3 * (1.5 * v).min(1.0)) * s,
                    4.2 * s,
                    EYE,
                );
                for (dx, dy) in [(-1, -2), (0, -2), (-1, -1), (0, -1)] {
                    c.put(x + dx, y + dy, SHINE);
                }
                c.put(x + 1, y + 2, EYE_LOW);
            }
        }
        if see(1.0, -0.1, 0.0) < -0.55 {
            return;
        }
        let m = spot(0.98, -0.55, 0.0);
        let k = self.mouth;
        if k > 0.15 {
            spotted(
                c,
                (m.0, m.1 + 1.0),
                (5.2 * k.min(1.0) + 4.0 * (k - 1.0).max(0.0)) * s,
                5.0 * k * s,
                INK,
            );
            spotted(
                c,
                (m.0, m.1 + 1.0),
                (4.2 * k.min(1.0) + 4.0 * (k - 1.0).max(0.0)) * s,
                4.0 * k * s,
                MOUTH,
            );
            if k > 0.5 {
                spotted(c, (m.0, m.1 + 1.0 + 2.2 * k * s), 2.6 * k * s, 1.6 * k * s, TONGUE);
            }
        } else if self.tongue {
            spotted(c, (m.0, m.1 + 4.0 * s), 2.8 * s, 4.0 * s, INK);
            spotted(c, (m.0, m.1 + 4.0 * s), 1.9 * s, 3.0 * s, TONGUE);
        }
        let n = spot(1.15, -0.12, 0.0);
        let n = (n.0.round(), n.1.round());
        spotted(c, n, 3.4 * s, 2.5 * s, NOSE);
        c.put(n.0 as i32 - 1, n.1 as i32 - 1, NOSE_SHINE);
        for q in [-1.0, 1.0] {
            if see(0.7, -0.3, q) < -0.1 {
                continue;
            }
            for (u0, u1) in [(-0.30, -0.62), (-0.52, -1.10)] {
                stroke(
                    c,
                    spot(0.86, u0, 0.42 * q),
                    spot(0.88, u1, 1.18 * q),
                    1.0,
                    WHISKER,
                    |_, _| true,
                );
            }
        }
    }

    /// The harp's ropes and their gold pegs.
    fn strung(&self, c: &mut Canvas, go: &impl Fn(P2) -> P2, s: f64) {
        for r in &self.ropes {
            let p = r.p.map(go);
            let long: [f64; 3] = std::array::from_fn(|i| {
                let (x, y) = (p[i + 1].0 - p[i].0, p[i + 1].1 - p[i].1);
                (x * x + y * y).sqrt()
            });
            let all = r.part.clamp(0.0, 1.0) * (long[0] + long[1] + long[2]);
            let (col, light) = ROPES[r.hue];
            for (w, col, dy) in [(5.0, INK, 0.0), (3.0, col, 0.0), (1.0, light, -1.0)] {
                let mut left = all;
                for i in 0..3 {
                    if left <= 0.0 {
                        break;
                    }
                    let e = blend2(p[i], p[i + 1], (left / long[i].max(1e-6)).min(1.0));
                    stroke(c, (p[i].0, p[i].1 + dy), (e.0, e.1 + dy), w * s, col, |_, _| true);
                    left -= long[i];
                }
            }
        }
        for r in &self.ropes {
            let p = r.p.map(go);
            // the far one is there when the rope is
            let there = if r.part < 1.0 { 1 } else { 2 };
            for q in [p[0], p[3]].into_iter().take(there) {
                spotted(c, q, 3.4 * s, 3.4 * s, INK);
                spotted(c, q, 2.3 * s, 2.3 * s, PEG);
                c.put(q.0.round() as i32 - 1, q.1.round() as i32 - 1, PEG_SHINE);
            }
        }
    }
}

/// The seal bent into a harp, flat on the floor: a C whose strings look to the side, the tail on top, curling up under its ball,
/// the head below. Its place is the seal's: the floor under its nose before it bent.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bent {
    /// The side its strings look to: 1 the right of the picture, -1 the left.
    pub side: f64,
    pub fat: f64,
    /// How many of the five strings are in; a broken number: the next one is on its way.
    pub strings: f64,
    /// How far the enemy's ball has pushed them in, 0 to 30 px (0: it only touches, or is not there).
    pub pull: f64,
    /// Each string's shake, in pixels.
    pub shake: [f64; 5],
    /// The flipper that plucks: which string, and how far over it has come, 0 to 1.
    pub pluck: (usize, f64),
    pub eyes: Eyes,
    /// How far the whole C is turned, in radians (its recoil).
    pub sway: f64,
}

impl Bent {
    pub fn new(side: f64, fat: f64) -> Bent {
        Bent {
            side,
            fat,
            strings: 0.0,
            pull: 0.0,
            shake: [0.0; 5],
            pluck: (0, 0.0),
            eyes: Eyes::Open,
            sway: 0.0,
        }
    }

    /// The middle of the C, from the seal's place.
    pub const MIDDLE: P2 = (-12.0, -14.0);
    /// Where the middle of an enemy's ball is that lies in the strings but does not push them, from the middle of the C.
    const TOUCH: f64 = 40.0;
    const RADIUS: f64 = 47.0;

    /// What there is to draw, from the seal's place.
    pub fn figure(&self) -> Figure {
        let (pi, r) = (std::f64::consts::PI, Bent::RADIUS);
        let angle = |t: f64| self.sway - pi - (t - 0.5) * 236.0_f64.to_radians();
        let on = |t: f64, r: f64| (dm::cos(angle(t)) * r, dm::sin(angle(t)) * r);
        // the tail leaves the bend outwards and up
        let (q0, q1) = (on(0.10, r), on(0.0, r));
        let (tx, ty) = (q1.0 - q0.0, q1.1 - q0.1);
        let tl = (tx * tx + ty * ty).sqrt();
        let (dx, dy) = (0.45 * tx / tl + 0.7 * q0.0 / r, 0.45 * ty / tl + 0.7 * q0.1 / r - 0.75);
        let dl = (dx * dx + dy * dy).sqrt();
        let way = (dx / dl, dy / dl);
        let tip = (q0.0 + 5.0 * tx / tl + 13.0 * way.0, q0.1 + 5.0 * ty / tl + 13.0 * way.1);
        let thick = [7.5, 7.0, 10.5, 13.5, 15.0, 14.5, 13.0, 12.0, 11.5];
        let mut ctrl = vec![[tip.0, tip.1, 0.0, 3.5]];
        for (i, t) in thick.iter().enumerate() {
            let k = i as f64 / 8.0;
            let p = on(0.10 + 0.83 * k, r);
            ctrl.push([p.0, p.1, 0.0, t + 8.0 * self.fat * dm::sin(pi * k)]);
        }
        let balls: [[f64; 4]; BALLS] = std::array::from_fn(|k| smooth_at(&ctrl, k));
        // the head goes on along the bend, chin down, and looks at us a little
        let head = on(1.0, r);
        let g = angle(1.0) - 0.5 * pi;
        let (gx, gy) = (dm::cos(g), dm::sin(g));
        let (ox, oy) = (-head.0 / r, -head.1 / r);
        let paw = {
            let (which, u) = self.pluck;
            let base = on(0.70, r - 6.0);
            let (a, b) = self.pegs(which.min(4), &on);
            let to = (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1) + 6.0);
            Paw {
                base,
                tip: blend2(base, to, u),
                w: 6.0 * (3.0 * u).min(1.0),
                tone: 2,
            }
        };
        let mut fig = Figure {
            balls,
            floor: balls.map(|b| [b[0] + 4.0, b[1] + 8.0, b[3] + 1.0, b[3] + 1.0]),
            head: [head.0, head.1, 0.0],
            r: 14.0,
            f: [0.90 * gx, 0.90 * gy, 0.436],
            u: [ox, oy, 0.0],
            s: [-0.436 * gx, -0.436 * gy, 0.90],
            tail: tip,
            way,
            fan: [19.0, 0.52],
            paws: [
                Paw {
                    base: on(0.7, r),
                    tip: on(0.7, r),
                    w: 0.0,
                    tone: 1,
                },
                paw,
            ],
            mark: [balls[22][0], balls[22][1]],
            mark_size: [0.0, 0.0, 0.0],
            belly: 0.0,
            away: false,
            under: false,
            over: true,
            near_side: 1.0,
            eyes: self.eyes,
            mouth: 0.0,
            tongue: false,
            lit: 0,
            ropes: self.ropes(&on),
        };
        fig = fig.moved(Bent::MIDDLE);
        if self.side < 0.0 { fig.mirrored() } else { fig }
    }

    /// The two ends of a string on the body.
    fn pegs(&self, i: usize, on: &impl Fn(f64, f64) -> P2) -> (P2, P2) {
        let t = 0.10 + 0.062 * i as f64;
        (on(t, Bent::RADIUS - 3.0), on(1.0 - 0.86 * t, Bent::RADIUS - 3.0))
    }

    fn ropes(&self, on: &impl Fn(f64, f64) -> P2) -> Vec<Rope> {
        let mut out = Vec::new();
        for i in 0..5 {
            let part = self.strings - i as f64;
            if part <= 0.0 {
                break;
            }
            let (a, b) = self.pegs(i, on);
            let m = (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1));
            // it lies round the back of the enemy's ball: two straight ends and a flat middle
            let back = Bent::TOUCH - self.pull - BALL - 3.0 * i as f64;
            let push = if self.pull > 0.0 { (m.0 - back).max(0.0) } else { 0.0 };
            let x = push - self.shake[i];
            let flat = 0.13 * (push / 6.0).min(1.0) + 0.02;
            let (wx, wy) = (b.0 - a.0, b.1 - a.1);
            out.push(Rope {
                p: [
                    a,
                    (m.0 - x - flat * wx, m.1 - flat * wy),
                    (m.0 - x + flat * wx, m.1 + flat * wy),
                    b,
                ],
                hue: i,
                part: part.min(1.0),
            });
        }
        out
    }

    /// Where the middle of the enemy's ball is in the strings, from the seal's place at scale 1.
    pub fn mid(&self) -> P2 {
        (self.side * (Bent::MIDDLE.0 + Bent::TOUCH - self.pull), Bent::MIDDLE.1)
    }
}

/// The skin of all its balls: for every pixel its tone and which ball it is on.
struct Skin {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    /// Tone and ball, or 255.
    px: Vec<(u8, u8)>,
}

impl Skin {
    fn of(c: &Canvas, balls: &[[f64; 4]]) -> Skin {
        let (x0, y0, w, h) = (c.x0, c.y0, c.w, c.h);
        let size = (w * h) as usize;
        let mut depth = vec![f64::NEG_INFINITY; size];
        let mut px = vec![(255u8, 255u8); size];
        for (no, &[bx, by, bz, r]) in balls.iter().enumerate() {
            let xa = ((bx - r).ceil() as i32).max(x0);
            let xb = ((bx + r).floor() as i32).min(x0 + w - 1);
            let ya = ((by - r).ceil() as i32).max(y0);
            let yb = ((by + r).floor() as i32).min(y0 + h - 1);
            for y in ya..=yb {
                let dy = f64::from(y) - by;
                for x in xa..=xb {
                    let dx = f64::from(x) - bx;
                    let q = r * r - dx * dx - dy * dy;
                    if q < 0.0 {
                        continue;
                    }
                    let z = q.sqrt();
                    let i = ((y - y0) * w + x - x0) as usize;
                    if bz + z > depth[i] {
                        depth[i] = bz + z;
                        let lit = (dx * LIGHT[0] + dy * LIGHT[1] + z * LIGHT[2]) / r;
                        px[i] = (TONES.iter().filter(|t| lit > **t).count() as u8, no as u8);
                    }
                }
            }
        }
        Skin { x0, y0, w, h, px }
    }

    fn get(&self, x: i32, y: i32) -> (u8, u8) {
        let (i, j) = (x - self.x0, y - self.y0);
        if i < 0 || j < 0 || i >= self.w || j >= self.h {
            return (255, 255);
        }
        self.px[(j * self.w + i) as usize]
    }

    /// Whether a pixel shows its back: not the head, not the tail's root.
    fn back(&self, x: i32, y: i32) -> bool {
        (6..=41).contains(&self.get(x, y).1)
    }

    fn lay(&self, c: &mut Canvas, ramp: &[Rgb; 4]) {
        lay_part(
            c,
            (self.x0, self.x0 + self.w - 1, self.y0, self.y0 + self.h - 1),
            ramp,
            |x, y| {
                let t = self.get(x, y).0;
                (t < 4).then_some(usize::from(t))
            },
        );
    }
}

/// Lays a part of the body: its tones, and round it one pixel of outline, black against nothing, soft against the rest of it.
fn lay_part(
    c: &mut Canvas,
    (xa, xb, ya, yb): (i32, i32, i32, i32),
    ramp: &[Rgb; 4],
    tone: impl Fn(i32, i32) -> Option<usize>,
) {
    for y in ya..=yb {
        for x in xa..=xb {
            if let Some(t) = tone(x, y) {
                c.put(x, y, ramp[t]);
            } else if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(i, j)| tone(x + i, y + j).is_some())
            {
                let col = if c.get(x, y).is_some() { SOFT } else { INK };
                c.put(x, y, col);
            }
        }
    }
}

/// A flat part: light along its upper edge, dark along its lower one.
fn flat(c: &mut Canvas, p: &[P2], tone: usize) {
    let (xa, xb, ya, yb) = c.span(p, 2.0);
    let w = xb - xa + 1;
    if w <= 0 || yb < ya {
        return;
    }
    let on: Vec<bool> = (ya..=yb)
        .flat_map(|y| (xa..=xb).map(move |x| (x, y)))
        .map(|(x, y)| near(p, f64::from(x), f64::from(y), 0.35))
        .collect();
    let is = |x: i32, y: i32| x >= xa && x <= xb && y >= ya && y <= yb && on[((y - ya) * w + x - xa) as usize];
    lay_part(c, (xa, xb, ya, yb), &CREAM, |x, y| {
        is(x, y).then(|| {
            if !is(x, y - 1) {
                (tone + 1).min(3)
            } else if !is(x, y + 1) {
                tone.saturating_sub(1)
            } else {
                tone
            }
        })
    });
}

/// A front flipper: a paddle from the shoulder to its tip.
fn paddle(c: &mut Canvas, p: &Paw, go: &impl Fn(P2) -> P2, s: f64) {
    let w = s * p.w;
    if w < 1.0 {
        return;
    }
    let (b, e) = (go(p.base), go(p.tip));
    let (x, y) = (e.0 - b.0, e.1 - b.1);
    let l = (x * x + y * y).sqrt().max(1e-3);
    let (ux, uy) = (x / l, y / l);
    let q = |o: P2, along: f64, out: f64| (o.0 + ux * along - uy * out, o.1 + uy * along + ux * out);
    flat(
        c,
        &[
            q(b, 0.0, 0.7 * w),
            q(b, 0.55 * l, w),
            q(e, 0.0, 0.55 * w),
            q(e, 2.0 * s, -0.5 * w),
            q(b, 0.5 * l, -0.9 * w),
            q(b, 0.0, -0.7 * w),
        ],
        p.tone,
    );
}

/// An ellipse round the pixel at `p`.
fn spotted(c: &mut Canvas, p: P2, rx: f64, ry: f64, col: Rgb) {
    c.ellipse((p.0 + 0.5, p.1 + 0.5), rx, ry, col);
}

/// A line `w` pixels thick over the pixels `on` allows.
fn stroke(c: &mut Canvas, a: P2, b: P2, w: f64, col: Rgb, on: impl Fn(i32, i32) -> bool) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy + 1e-9;
    let r = (0.5 * w).max(0.56);
    let (xa, xb, ya, yb) = c.span(&[a, b], r + 1.0);
    for y in ya..=yb {
        for x in xa..=xb {
            let (px, py) = (f64::from(x) - a.0, f64::from(y) - a.1);
            let t = ((px * dx + py * dy) / l2).clamp(0.0, 1.0);
            let (ex, ey) = (px - t * dx, py - t * dy);
            if ex * ex + ey * ey <= r * r && on(x, y) {
                c.put(x, y, col);
            }
        }
    }
}

/// A fish `long` pixels long round `at`, its nose towards `way` (radians, clockwise on the picture). Whatever lies more than
/// `cut` pixels from its middle towards the nose is not there: it is in somebody's mouth.
pub(super) fn fish(c: &mut Canvas, at: P2, way: f64, long: f64, cut: f64) {
    let (sn, cs) = (dm::sin(way), dm::cos(way));
    let h = 0.5 * long;
    let up = if cs < 0.0 { -1.0 } else { 1.0 };
    let part = |x: i32, y: i32| {
        let (dx, dy) = (f64::from(x) - at.0, f64::from(y) - at.1);
        let (u, v) = (dx * cs + dy * sn, up * (dy * cs - dx * sn));
        if u > cut {
            return None;
        }
        let (a, b) = (u / h, v / (0.25 * long));
        if a * a + b * b <= 1.0 {
            return Some(if v < -0.07 * long {
                0
            } else if v > 0.10 * long {
                2
            } else {
                1
            });
        }
        (u < -0.7 * h && u > -1.45 * h && v.abs() < (-u - 0.55 * h) * 0.62).then_some(0)
    };
    let (xa, xb, ya, yb) = c.span(&[at], 0.8 * long + 2.0);
    for y in ya..=yb {
        for x in xa..=xb {
            if let Some(t) = part(x, y) {
                c.put(x, y, FISH[t]);
            } else if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(i, j)| part(x + i, y + j).is_some())
            {
                c.put(x, y, INK);
            }
        }
    }
    if 0.55 * h < cut {
        let v = -up;
        c.put(
            (at.0 + cs * 0.55 * h - sn * v).round() as i32,
            (at.1 + sn * 0.55 * h + cs * v).round() as i32,
            INK,
        );
    }
}

/// The strip of ice its belly leaves: places on the picture with their age in beats, the oldest first. It narrows away from
/// the sixth beat on and is gone after the eighth.
pub(super) fn strip(c: &mut Canvas, path: &[(P2, f64)], s: f64) {
    let wide = |age: f64| 9.4 * s * (1.0 - (age - 6.0) / 2.0).clamp(0.0, 1.0);
    let mut own = Canvas::new(c.x0, c.y0, c.w, c.h);
    for w in path.windows(2) {
        let ((a, old), (b, new)) = (w[0], w[1]);
        let (ra, rb) = (wide(old), wide(new));
        if ra.max(rb) > 0.8 {
            own.rod(a, b, ra, rb, ICE);
        }
    }
    own.recolour(|x, y, col| {
        if (x + 2 * y).rem_euclid(23) < 5 {
            ICE_STRIPE
        } else {
            col
        }
    });
    own.outline(ICE_EDGE);
    c.stamp(&own);
}

/// The slap's three arcs, thick to thin, behind the tail: `at` the seal's place, `yaw` the way its nose points now, `round` the
/// way it whirls (1 against the clock seen from above, -1 with it), `long` how far back they reach in radians.
pub(super) fn arcs(c: &mut Canvas, at: P2, yaw: f64, round: f64, long: f64, s: f64) {
    if long < 0.05 {
        return;
    }
    for (k, wide) in [(1.0, 6.0), (0.86, 4.0), (0.72, 2.0)] {
        let on = |i: f64| {
            let a = yaw + std::f64::consts::PI - round * long * (1.0 - i / 24.0);
            (
                at.0 + 88.0 * k * s * dm::cos(a),
                at.1 - 8.0 * s - 50.0 * k * s * dm::sin(a),
            )
        };
        for i in 1..=24 {
            let i = f64::from(i);
            c.line(on(i - 1.0), on(i), (wide * i / 24.0 * s).max(1.0), SHINE);
        }
    }
}

/// The star where the slap lands, `u` from 0 (it has just hit) to 1 (it is gone).
pub(super) fn star(c: &mut Canvas, at: P2, u: f64, s: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let big = (0.55 + 1.8 * u).min(1.0) * (1.0 - ((u - 0.55) / 0.45).max(0.0)) * s;
    if big < 0.15 {
        return;
    }
    for (more, col) in [(1.5, INK), (0.0, STAR)] {
        let p: Vec<P2> = (0..18)
            .map(|i| {
                let a = f64::from(i) * std::f64::consts::PI / 9.0 + 0.2;
                let r = if i % 2 == 0 {
                    21.0 * big + 2.0 * more
                } else {
                    10.0 * big + more
                };
                (at.0 + r * dm::cos(a), at.1 + r * dm::sin(a))
            })
            .collect();
        c.poly(&p, col);
    }
}
