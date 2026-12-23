//! The tugboat itself: a small solid round the clarinet's ball, 96 pixels from its tyre to its stern. Its ball sits in the deck
//! like a wheelhouse, a fat black tyre on the bow is all it fights with, and its funnel is the instrument: a folded silver
//! contrabass clarinet, two pipes side by side, bell up.

use std::f64::consts::FRAC_PI_4;

use bf_core::dmath::{self as dm, TAU};

use super::canvas::{Canvas, P2, Rgb};
use super::solid::{KX, KY, KZ, Solid, V3, nearness};

const TEAL: [Rgb; 5] = [[8, 40, 56], [12, 64, 80], [18, 92, 102], [28, 128, 132], [56, 164, 160]];
const CREAM: [Rgb; 4] = [[150, 132, 104], [196, 180, 146], [232, 220, 186], [252, 246, 222]];
const DECK: Rgb = [156, 96, 54];
const RED: [Rgb; 4] = [[110, 20, 30], [158, 28, 36], [206, 44, 44], [240, 84, 64]];
const RUBBER: [Rgb; 5] = [[14, 16, 26], [26, 30, 42], [44, 50, 66], [66, 74, 94], [92, 102, 124]];
const HUB: Rgb = [112, 124, 146];
const SILVER: [Rgb; 6] = [
    [62, 74, 98],
    [96, 110, 134],
    [140, 154, 174],
    [184, 196, 210],
    [222, 232, 240],
    [250, 253, 255],
];
const GOLD: [Rgb; 2] = [[176, 110, 24], [255, 206, 84]];
const MOUTH: Rgb = [8, 9, 16];

/// The parts, so that each gets its line.
const HULL: u8 = 1;
const RAIL: u8 = 2;
const PLANKS: u8 = 3;
const TYRE: u8 = 10;
const FENDER: u8 = 11;
const PIPES: u8 = 20;
const LAMP: u8 = 30;

/// The boat's size: its drawing's units to the ring's.
const SIZE: f64 = 0.72;
/// How far the ball sits before the middle of the hull, in the drawing's units.
const FORWARD: f64 = 0.10;
/// How high the ball's middle is over the floor (ring units).
const SEAT: f64 = 0.92;
/// Its half outline from the bow to the stern: along it, across it.
const RIB: [P2; 7] = [
    (1.85, 0.0),
    (1.55, 0.36),
    (1.10, 0.66),
    (0.50, 0.84),
    (-0.70, 0.84),
    (-1.30, 0.70),
    (-1.60, 0.34),
];

/// The tug at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tug {
    /// The floor under its ball, on the picture.
    pub at: P2,
    /// 1 its size in the ring.
    pub s: f64,
    /// Where its bow points: the engine's angle (`cos`, `sin` along the ring's x and z).
    pub th: f64,
    /// Its lean to its right and its bow up (radians), and how high it is off the floor (ring units).
    pub roll: f64,
    pub pitch: f64,
    pub lift: f64,
    /// How flat the tyre is (0 to 1).
    pub squash: f64,
    /// How swollen the funnel is, before a toot (0 to 1).
    pub funnel: f64,
    /// Its side lights are lit: red on its left, green on its right.
    pub lights: bool,
}

/// Where its parts are on the picture.
#[derive(Clone, Copy, Debug)]
pub(super) struct Places {
    /// The middle of its ball.
    pub ball: P2,
    /// The funnel's mouth, where the puffs come from.
    pub funnel: P2,
    /// Where the tow rope is tied.
    pub stern: P2,
    /// The front of the tyre.
    pub tyre: P2,
    /// The floor under the bow, and under the stern.
    pub bow: P2,
    pub floor: P2,
}

/// The tug, drawn.
pub(super) struct Drawn {
    /// What lies behind its ball, what lies before it, and the tyre alone (over an enemy's ball).
    pub back: Canvas,
    pub front: Canvas,
    pub tyre_canvas: Canvas,
    /// The middle of its ball, the funnel's mouth, where the tow rope is tied, the front of the tyre, the floor under the bow.
    pub ball: P2,
    pub funnel: P2,
    pub stern: P2,
    pub tyre: P2,
    pub bow: P2,
}

impl Default for Tug {
    fn default() -> Tug {
        Tug {
            at: (180.0, 290.0),
            s: 1.0,
            th: 0.0,
            roll: 0.0,
            pitch: 0.0,
            lift: 0.0,
            squash: 0.0,
            funnel: 0.0,
            lights: false,
        }
    }
}

/// How high the rail runs, `a` along the boat.
fn sheer(a: f64) -> f64 {
    let bow = (a / 1.85).max(0.0);
    0.80 + 0.42 * bow * bow.sqrt() + 0.10 * (-a / 1.6).max(0.0)
}

impl Tug {
    /// Its heading on the picture: right and toward us.
    fn way(&self) -> (f64, f64) {
        let a = self.th + FRAC_PI_4;
        (dm::cos(a), dm::sin(a))
    }

    /// A point of the boat (`a` along it, `b` to its right, `z` up, in the drawing's units) as the solid wants it: leaned,
    /// pitched and turned to its heading.
    fn put(&self, p: V3) -> V3 {
        let (a, b, z) = ((p[0] - FORWARD) * SIZE, p[1] * SIZE, p[2] * SIZE);
        let (sr, cr) = (dm::sin(self.roll), dm::cos(self.roll));
        let (b, z) = (b * cr + z * sr, z * cr - b * sr);
        // it pitches round a point near its stern
        const HINGE: f64 = -0.7;
        let (sp, cp) = (dm::sin(self.pitch), dm::cos(self.pitch));
        let (a, z) = (HINGE + (a - HINGE) * cp - z * sp, z * cp + (a - HINGE) * sp);
        let (c, n) = self.way();
        [a * c - b * n, a * n + b * c, z + self.lift]
    }

    fn hull(&self, d: &mut Solid) {
        let mut rim: Vec<P2> = RIB.to_vec();
        rim.extend(RIB[1..].iter().rev().map(|p| (p.0, -p.1)));
        // rings of the hull from its foot to the inside of its rail: how wide, how high
        let ring = |k: P2, z: &dyn Fn(f64) -> f64| -> Vec<V3> {
            rim.iter().map(|p| self.put([p.0 * k.0, p.1 * k.1, z(p.0)])).collect()
        };
        let foot = ring((0.98, 1.0), &|_| 0.0);
        let water = ring((0.99, 1.0), &|_| 0.24);
        let side = ring((1.0, 1.0), &sheer);
        let low = ring((1.03, 1.05), &sheer);
        let high = ring((1.03, 1.05), &|a| sheer(a) + 0.16);
        let inner = ring((0.93, 0.89), &|a| sheer(a) + 0.16);
        let deck = ring((0.93, 0.89), &|a| sheer(a) - 0.10);
        let mid = self.put([0.0, 0.0, 0.68]);
        for i in 0..rim.len() {
            let j = (i + 1) % rim.len();
            d.lit(&[foot[i], foot[j], water[j], water[i]], &RED, HULL);
            d.lit(&[water[i], water[j], side[j], side[i]], &TEAL, HULL);
            d.lit(&[side[i], side[j], low[j], low[i]], &CREAM, RAIL);
            d.lit(&[low[i], low[j], high[j], high[i]], &CREAM, RAIL);
            d.face(&[high[i], high[j], inner[j], inner[i]], CREAM[3], RAIL);
            d.lit(&[inner[i], inner[j], deck[j], deck[i]], &CREAM, RAIL);
            d.face(&[mid, deck[i], deck[j]], DECK, PLANKS);
        }
    }

    /// A tyre whose hole looks along the boat's own direction `turn` (0 ahead, a quarter to its right).
    fn wheel(&self, d: &mut Solid, c: V3, r: f64, thick: f64, turn: f64, part: u8) {
        const N: usize = 14;
        let (ax, ay) = (dm::cos(turn), dm::sin(turn));
        let ring = |r: f64, off: f64| -> Vec<V3> {
            (0..N)
                .map(|i| {
                    let t = TAU * (i as f64 + 0.5) / N as f64;
                    let (u, z) = (r * dm::cos(t), r * dm::sin(t));
                    self.put([c[0] + ax * off - ay * u, c[1] + ay * off + ax * u, c[2] + z])
                })
                .collect()
        };
        let h = 0.5 * thick;
        // the shoulders are rounder than the tread
        let (far, tread0, tread1, near) = (
            ring(0.84 * r, -h),
            ring(r, -0.55 * h),
            ring(r, 0.55 * h),
            ring(0.84 * r, h),
        );
        let hole = ring(0.44 * r, 0.8 * h);
        let hub = ring(0.44 * r, 0.3 * h);
        for i in 0..N {
            let j = (i + 1) % N;
            for (p, q) in [(&far, &tread0), (&tread0, &tread1), (&tread1, &near), (&near, &hole)] {
                d.lit(&[p[i], p[j], q[j], q[i]], &RUBBER, part);
            }
            d.face(&[hole[i], hole[j], hub[j], hub[i]], RUBBER[0], part);
        }
        d.face(&hub, HUB, part);
    }

    /// The tyre on the bow, as flat as it is pressed.
    fn nose(&self, d: &mut Solid) {
        let u = self.squash.clamp(0.0, 1.0);
        let thick = 0.34 - 0.20 * u;
        self.wheel(d, [1.80 + 0.5 * thick, 0.0, 0.70], 0.46 + 0.07 * u, thick, 0.0, TYRE);
    }

    /// The folded clarinet: the foot, the direction it stands in and its length, in the solid's units.
    fn stack(&self) -> (V3, V3, f64) {
        let foot = self.put([-1.24, 0.0, 0.66]);
        let (c, n) = self.way();
        // raked back, more the more its stern looks at us: so it never stands before the ball's number
        let u = 0.5 * (1.0 - n);
        let rake = 0.20 + 0.36 * u * u * (3.0 - 2.0 * u) - self.pitch;
        let (sr, cr) = (dm::sin(rake), dm::cos(rake));
        let lean = dm::sin(self.roll);
        let way = [-c * sr - n * lean, -n * sr + c * lean, cr * dm::cos(self.roll)];
        (foot, way, 1.42 - 0.16 * self.funnel)
    }

    fn pipes(&self, d: &mut Solid) {
        let (foot, way, long) = self.stack();
        let on = |x: f64, u: f64| -> V3 {
            let l = u * long;
            [foot[0] + x + way[0] * l, foot[1] + way[1] * l, foot[2] + way[2] * l]
        };
        let fat = 1.0 + 0.30 * self.funnel;
        let (r, gap) = (0.105 * fat, 0.122 * fat);
        // the bow at the bottom that joins the two pipes, the short pipe with its bend on top, the long one with the bell
        d.tube(on(-gap, -0.06), on(-gap, 0.76), [r; 2], &SILVER, Some(SILVER[4]), PIPES);
        d.tube(on(gap, -0.06), on(gap, 0.80), [r; 2], &SILVER, None, PIPES + 1);
        d.tube(on(gap, 0.80), on(gap, 1.0), [r, 0.200 * fat], &SILVER, None, PIPES + 1);
        // the bell's rim and its black mouth
        d.tube(
            on(gap, 1.0),
            on(gap, 1.03),
            [0.215 * fat; 2],
            &SILVER,
            Some(SILVER[5]),
            PIPES + 1,
        );
        d.tube(
            on(gap, 1.031),
            on(gap, 1.035),
            [0.150 * fat; 2],
            &SILVER,
            Some(MOUTH),
            PIPES + 1,
        );
        // one red band round both
        for (x, part) in [(-gap, PIPES), (gap, PIPES + 1)] {
            d.tube(on(x, 0.50), on(x, 0.64), [r + 0.012; 2], &RED, None, part);
        }
        // gold pads on the side we see
        for (x, u, part) in [(-gap, 0.16, PIPES), (gap, 0.30, PIPES + 1), (-gap, 0.40, PIPES)] {
            let p = on(x, u);
            d.spot(p, 2.1 * self.s, GOLD[0], part, 0.30);
            let c = [p[0] - 0.012, p[1] - 0.012, p[2]];
            d.spot(c, 1.4 * self.s, GOLD[1], part, 0.31);
        }
    }

    /// Draws it.
    pub fn draw(&self) -> Drawn {
        let r = |v: f64| (v * self.s.max(0.2)).ceil() as i32 + 2;
        let up = r(96.0) + (self.lift * KZ * self.s).ceil().max(0.0) as i32;
        let make = || Solid::new(self.at, self.s, r(72.0), up, r(56.0));
        let mut d = make();
        self.hull(&mut d);
        self.nose(&mut d);
        for a in [-0.55, 0.30] {
            for side in [-1.0, 1.0] {
                self.wheel(&mut d, [a, 0.93 * side, 0.50], 0.27, 0.14, 0.25 * TAU * side, FENDER);
            }
        }
        if self.lights {
            for (side, col) in [(-1.0, [255, 72, 60]), (1.0, [90, 255, 150])] {
                d.spot(self.put([0.98, 0.70 * side, 1.12]), 1.9, col, LAMP, 0.10);
            }
        }
        self.pipes(&mut d);
        let seat = self.seat();
        // its ball is a disc that looks at us; the funnel stands all before it or all behind it
        let plane = nearness(seat) + 0.17;
        let stern_first = self.way().1 < 0.0;
        let (back, front) = d.finish(|near, part| {
            if (PIPES..PIPES + 2).contains(&part) {
                stern_first
            } else {
                near > plane
            }
        });
        let mut only = make();
        self.nose(&mut only);
        let p = self.places();
        Drawn {
            ball: p.ball,
            funnel: p.funnel,
            stern: p.stern,
            tyre: p.tyre,
            bow: p.bow,
            back,
            front,
            tyre_canvas: only.finish(|_, _| true).1,
        }
    }

    /// Where its parts are, without drawing it.
    pub fn places(&self) -> Places {
        let on = |p: V3| {
            (
                self.at.0 + self.s * KX * p[0],
                self.at.1 + self.s * (KY * p[1] - KZ * p[2]),
            )
        };
        let (foot, way, long) = self.stack();
        let mouth = [
            foot[0] + 0.13 + way[0] * long,
            foot[1] + way[1] * long,
            foot[2] + way[2] * long,
        ];
        Places {
            ball: on(self.seat()),
            funnel: on(mouth),
            stern: on(self.put([-1.52, 0.0, 1.02])),
            tyre: on(self.put([2.14 - 0.2 * self.squash, 0.0, 0.70])),
            bow: on(self.put([1.85, 0.0, 0.0])),
            floor: on(self.put([-1.60, 0.0, 0.0])),
        }
    }

    /// The ball's middle, in the solid's units: it goes with the boat's lean.
    fn seat(&self) -> V3 {
        self.put([FORWARD, 0.0, SEAT / SIZE])
    }

    /// The floor the hull covers, on the picture: its shadow.
    pub fn foot(&self) -> Vec<P2> {
        let flat = Tug {
            lift: 0.0,
            pitch: 0.0,
            roll: 0.0,
            ..*self
        };
        let mut rim: Vec<P2> = RIB.to_vec();
        rim.extend(RIB[1..].iter().rev().map(|p| (p.0, -p.1)));
        rim.iter()
            .map(|p| {
                let q = flat.put([1.10 * p.0, 1.12 * p.1, 0.0]);
                (
                    self.at.0 + self.s * KX * (q[0] + 0.05),
                    self.at.1 + self.s * KY * (q[1] + 0.10),
                )
            })
            .collect()
    }
}
