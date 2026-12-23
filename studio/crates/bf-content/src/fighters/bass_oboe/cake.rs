//! The birthday cake of HAPPY RETURNS: two tiers of dark sponge under midnight-blue glaze, cream shells and gold pearls
//! on a silver plate, seen layer by layer from its top ([`Cake::draw`]); its candles and its wax numerals; the cream its
//! guest sits in; and what it does to the canvas: the torn flaps it comes up through and the slick it leaves.
//!
//! Points are `[x, z, y]`: across the screen, down it toward the camera, and up. On the cake itself `x` runs the way the
//! fire will go, so that one cake serves both sides.

use std::sync::LazyLock;

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::raster::Frame;

use super::beard::table;
use super::cel::{Cel, INK, Rays, set, times};
use super::fire::bayer;
use super::kit::{P2, Sheet, mix, px};
use super::vfx::{fbm3, noise3};

/// The heights of the plate, the base tier and the top tier; how far out the tiers and the plate reach.
const TIERS: [f64; 3] = [0.05, 0.50, 0.82];
const BASE: f64 = 1.27;
const TOP: f64 = 0.93;
pub(super) const PLATE: f64 = 1.43;
/// The candles stand this far out, on the ledge of the base tier.
const LEDGE: f64 = 1.11;
/// The hole its guest leaves in the top, and how deep; the bite the fire takes out of the top tier, half as wide in
/// radians and so deep.
const CRATER: [f64; 2] = [0.60, 0.26];
const BITE: [f64; 2] = [0.50, 0.42];
/// How thick a layer is as it is searched.
const LAYER: f64 = 0.02;
/// Steps round it in its table.
const ROUND: usize = 1024;
/// How long the torn flaps of the canvas are, and how many.
const FLAP: f64 = 0.34;
const FLAPS: f64 = 11.0;

/// What it is made of: each lit from dark to bright.
const RAMPS: [[V3; 6]; 6] = [
    // glaze, chocolate, cream, sponge, gold, silver
    [
        [8.0, 8.0, 28.0],
        [18.0, 20.0, 60.0],
        [34.0, 42.0, 114.0],
        [62.0, 80.0, 176.0],
        [130.0, 154.0, 230.0],
        [232.0, 240.0, 255.0],
    ],
    [
        [22.0, 12.0, 18.0],
        [46.0, 24.0, 28.0],
        [80.0, 42.0, 38.0],
        [122.0, 68.0, 52.0],
        [176.0, 110.0, 76.0],
        [222.0, 164.0, 118.0],
    ],
    [
        [70.0, 56.0, 84.0],
        [132.0, 108.0, 122.0],
        [196.0, 166.0, 152.0],
        [240.0, 218.0, 186.0],
        [255.0, 246.0, 224.0],
        [255.0, 255.0, 246.0],
    ],
    [
        [66.0, 36.0, 30.0],
        [116.0, 68.0, 42.0],
        [170.0, 110.0, 62.0],
        [214.0, 156.0, 96.0],
        [244.0, 204.0, 144.0],
        [255.0, 232.0, 184.0],
    ],
    [
        [30.0, 18.0, 20.0],
        [92.0, 56.0, 28.0],
        [158.0, 106.0, 42.0],
        [214.0, 166.0, 72.0],
        [246.0, 214.0, 126.0],
        [255.0, 248.0, 210.0],
    ],
    [
        [14.0, 16.0, 28.0],
        [38.0, 44.0, 66.0],
        [82.0, 96.0, 130.0],
        [140.0, 158.0, 192.0],
        [206.0, 218.0, 240.0],
        [250.0, 252.0, 255.0],
    ],
];
const GLAZE: usize = 0;
const CHOC: usize = 1;
const CREAM: usize = 2;
const SPONGE: usize = 3;
const GOLD: usize = 4;
const SILVER: usize = 5;
/// The numerals, five dots by seven.
const DIGITS: [[u8; 7]; 10] = [
    [0b01110, 0b11011, 0b11011, 0b11011, 0b11011, 0b11011, 0b01110],
    [0b00110, 0b01110, 0b00110, 0b00110, 0b00110, 0b00110, 0b01111],
    [0b01110, 0b11011, 0b00011, 0b00110, 0b01100, 0b11000, 0b11111],
    [0b11110, 0b00011, 0b00011, 0b01110, 0b00011, 0b00011, 0b11110],
    [0b00110, 0b01110, 0b11010, 0b11010, 0b11111, 0b00010, 0b00010],
    [0b11111, 0b11000, 0b11110, 0b00011, 0b00011, 0b11011, 0b01110],
    [0b01110, 0b11000, 0b11110, 0b11011, 0b11011, 0b11011, 0b01110],
    [0b11111, 0b00011, 0b00110, 0b00110, 0b01100, 0b01100, 0b01100],
    [0b01110, 0b11011, 0b11011, 0b01110, 0b11011, 0b11011, 0b01110],
    [0b01110, 0b11011, 0b11011, 0b01111, 0b00011, 0b00011, 0b01110],
];

/// A light on the cake and round it: where, and how strong.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lamp {
    pub at: V3,
    pub power: f64,
}

/// What has happened to the cake: how high it stands (0 its place, below that it is in the canvas), how far it has
/// slumped, and how much there is of its guest's hole and of the fire's bite, each 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Wear {
    pub up: f64,
    pub slump: f64,
    pub hole: f64,
    pub bite: f64,
}

/// What it looks like at one bearing.
#[derive(Clone, Copy, Debug, Default)]
struct Rim {
    /// How far the glaze has run down each tier.
    drip: [f64; 2],
    /// The cream shells at the foot of each tier and on the top's edge.
    shell: [f64; 3],
    /// Whether a pearl lies here.
    pearl: bool,
    /// How it slumps: down, and out.
    slump: [f64; 2],
    /// Its bearing from the way of the fire.
    turn: f64,
}

/// A birthday cake at a place on the canvas (`way` 1 when the fire will go right, -1 left).
#[derive(Clone, Debug, Default)]
pub(super) struct Cake {
    pub at: [f64; 2],
    pub way: f64,
    rim: Vec<Rim>,
}

/// The step of the table for the bearing of `x`, `z`.
fn bearing(x: f64, z: f64) -> usize {
    let p = x / (x.abs() + z.abs()).max(1e-9);
    let a = if z >= 0.0 { 1.0 - p } else { 3.0 + p };
    ((a * 0.25 * ROUND as f64) as usize).min(ROUND - 1)
}

/// The way back from the table's step to the bearing.
fn toward(i: usize) -> (f64, f64) {
    let a = 4.0 * (i as f64 + 0.5) / ROUND as f64;
    if a < 2.0 {
        (1.0 - a, 1.0 - (1.0 - a).abs())
    } else {
        (a - 3.0, (a - 3.0).abs() - 1.0)
    }
}

impl Cake {
    pub fn new(at: [f64; 2], way: f64) -> Cake {
        let rim = (0..ROUND)
            .map(|i| {
                let (x, z) = toward(i);
                let turn = dmath::atan2(z, x);
                let (c, s) = (dmath::cos(turn), dmath::sin(turn));
                let n = |k: f64, z: f64| noise3(k * c + 4.0 * k, k * s + 4.0 * k, z);
                let lobe = |n: f64, at: f64| dmath::sin(n * turn + at).abs();
                Rim {
                    drip: [
                        0.07 + 0.27 * dmath::pow(n(5.0, 1.0), 1.5),
                        0.06 + 0.24 * dmath::pow(n(7.0, 2.0), 1.4),
                    ],
                    shell: [lobe(15.0, 0.0), lobe(11.0, 0.0), lobe(12.0, 0.5)],
                    pearl: ((turn * 20.0 / PI).rem_euclid(1.0) - 0.5).abs() < 0.36,
                    slump: [0.50 + 0.34 * n(2.0, 3.0), 0.13 * (n(3.0, 8.0) - 0.3)],
                    turn,
                }
            })
            .collect();
        Cake { at, way, rim }
    }

    /// The point of the canvas at `x` the way of the fire and `z` down the screen from its middle.
    pub fn on(&self, x: f64, z: f64) -> [f64; 2] {
        [self.at[0] + self.way * x, self.at[1] + z]
    }

    /// How high what stands or lies on it is, `far` from its middle: no steps, a smooth hill.
    pub fn hill(&self, far: f64, w: &Wear) -> f64 {
        let high = table(
            &[[0.70, 0.82], [1.0, 0.74], [1.18, 0.54], [1.36, 0.22], [1.50, 0.0]],
            far,
        );
        (high * (1.0 - 0.67 * w.slump) + w.up).max(0.0)
    }

    /// What is `x`, `z` from its middle and `h` high, and how much brighter than the rest of it.
    fn solid(&self, x: f64, z: f64, h: f64, w: &Wear) -> Option<(usize, f64)> {
        let mut r = (x * x + z * z).sqrt();
        if h < 0.0 || r > 1.9 {
            return None;
        }
        let rim = &self.rim[bearing(x, z)];
        let mut h = h;
        if w.slump > 0.0 {
            h /= 1.0 - w.slump * rim.slump[0];
            r /= 1.0 + w.slump * (0.26 * (1.0 - h / TIERS[2]).clamp(0.0, 1.0) + rim.slump[1]);
        }
        let [y0, y1, y2] = TIERS;
        // a cream shell is round: how far it still bulges at `u` of its height
        let round = |u: f64| (1.0 - u * u).max(0.0).sqrt();
        if h <= y0 {
            return (r < PLATE).then_some((SILVER, if r > PLATE - 0.08 { 0.22 } else { 0.0 }));
        }
        if h <= y1 {
            if r < BASE + 0.035 && h > y1 - rim.drip[0] {
                return Some((GLAZE, 0.0));
            }
            if r < BASE {
                return Some((CHOC, 0.0));
            }
            let k = rim.shell[0];
            let bulge = 0.02 + 0.085 * k.sqrt() * round((h - y0 - 0.05) / 0.075);
            return (h < y0 + 0.12 && r < BASE + bulge).then_some((CREAM, 0.22 * k - 0.10));
        }
        if h <= y1 + 0.05 && (r - BASE + 0.04).abs() < 0.045 && rim.pearl {
            return Some((GOLD, 0.1));
        }
        if h > y2 - CRATER[1] && r < CRATER[0] * w.hole {
            return None;
        }
        let bitten = rim.turn.abs() < BITE[0] * w.bite;
        if h <= y2 {
            let out = if bitten { TOP - BITE[1] } else { TOP };
            if !bitten && r < out + 0.03 && h > y2 - rim.drip[1] {
                return Some((GLAZE, 0.0));
            }
            if r < out {
                // inside it is sponge with three lines of cream
                let cream = ((h - y1) / 0.107).rem_euclid(1.0) < 0.24;
                return Some((
                    match (bitten || r < CRATER[0] * w.hole + 0.03, cream) {
                        (false, _) => CHOC,
                        (true, true) => CREAM,
                        (true, false) => SPONGE,
                    },
                    0.0,
                ));
            }
            let k = rim.shell[1];
            return (h < y1 + 0.07 && r < out + 0.012 + 0.05 * k.sqrt()).then_some((CREAM, 0.2 * k - 0.12));
        }
        let k = rim.shell[2];
        let wide = 0.085 * round((h - y2) / 0.09) * (0.45 + 0.55 * k.sqrt());
        (!bitten && h <= y2 + 0.09 && (r - TOP + 0.07).abs() < wide).then_some((CREAM, 0.02 + 0.2 * k))
    }

    /// Draws it, `z` deep, in a room `room` bright and lit by `lamps`; `tint` is the arena's own light.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, cam: &Cam, w: &Wear, room: f64, lamps: &[Lamp], tint: V3, fr: &mut Frame, z: f64) {
        let top = 0.92 + w.up.max(0.0);
        if top + w.up.min(0.0) <= 0.0 {
            return;
        }
        let far = PLATE + 0.12 + 0.35 * w.slump;
        let c = self.at;
        let at = |x: f64, d: f64, h: f64| px(cam, c[0] + x, c[1] + d, h).0;
        let box_ = [
            at(-far, 0.0, 0.0),
            at(far, 0.0, 0.0),
            at(0.0, far, 0.0),
            at(0.0, -far, top),
        ];
        let mut cel = Cel::round(box_, 3.0);
        let rays = Rays::new(cam, &cel);
        // nothing of it is higher than this, so far out (squared); slumped it is lower by half at least
        let (wide, low) = (1.0 + 0.32 * w.slump, 1.0 - 0.5 * w.slump);
        let steps = [(1.0, 1.0), (1.36, 0.57), (PLATE + 0.01, 0.18)]
            .map(|(r, h): (f64, f64)| ((r * wide) * (r * wide), h * low));
        let over = |r2: f64, h: f64| steps.iter().all(|s| r2 > s.0 || h > s.1);
        for (x, y) in cel.cells() {
            let (a, b) = (rays.hit(x, y, 0.0), rays.hit(x, y, 1.0));
            let mut h = top;
            while h > -1e-6 {
                let q = [a[0] + (b[0] - a[0]) * h, a[1] + (b[1] - a[1]) * h];
                let d = [self.way * (q[0] - c[0]), q[1] - c[1]];
                let up = h - w.up;
                if over(d[0] * d[0] + d[1] * d[1], up) {
                    h -= LAYER;
                    continue;
                }
                if let Some((what, more)) = self.solid(d[0], d[1], up, w) {
                    let face = self.solid(d[0], d[1], up + LAYER, w).is_none();
                    let col = self.shade([q[0], q[1], h], up, (what, more, face), (room, lamps), w, (x, y));
                    cel.put(x, y, times(col, tint));
                    break;
                }
                h -= LAYER;
            }
        }
        cel.ink(INK);
        cel.lay(fr, z);
    }

    /// The colour of a piece of it at `p`, `up` over its own foot: what it is, how much brighter, and whether it looks
    /// up.
    fn shade(
        &self,
        p: V3,
        up: f64,
        (what, more, face): (usize, f64, bool),
        (room, lamps): (f64, &[Lamp]),
        w: &Wear,
        (x, y): (i64, i64),
    ) -> V3 {
        let d = [p[0] - self.at[0], p[1] - self.at[1]];
        let r = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        let n: V3 = if face {
            [0.0, 0.0, 1.0]
        } else {
            [d[0] / r, d[1] / r, 0.25]
        };
        let mut lit = room * (0.37 + 0.37 * (0.8 * n[2] - 0.45 * n[0] - 0.10 * n[1]).clamp(0.0, 1.0));
        let mut warm = 0.0;
        for l in lamps {
            let v = [l.at[0] - p[0], l.at[1] - p[1], l.at[2] - p[2]];
            let r2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
            let to = ((v[0] * n[0] + v[1] * n[1] + v[2] * n[2]) / (r2 + 1e-4).sqrt()).clamp(0.0, 1.0);
            warm += l.power * (0.25 + 0.75 * to) * 0.30 / (0.10 + r2);
        }
        lit += warm;
        let mut more = more;
        if w.hole > 0.0 && what == SPONGE {
            // torn crumb
            more += 1.3 * (fbm3(9.0 * p[0] + 3.0, 9.0 * p[1] + 5.0, 9.0 * up) - 0.5);
        }
        lit += more * (1.6 * lit).clamp(0.1, 1.0);
        // a broken line of light on the wet glaze, toward the upper left
        if what == GLAZE && face && (r - 0.80 * TOP).abs() < 0.03 && -(0.67 * d[0] + 0.74 * d[1]) / r > 0.55 {
            lit += 0.42 * (room + 0.35).min(1.0);
        }
        let i = (lit.clamp(0.0, 0.999) * 5.0 + 0.45 * bayer(x, y) + 0.5)
            .floor()
            .clamp(0.0, 5.0);
        let c = RAMPS[what][i as usize];
        mix(c, times(c, [1.10, 0.90, 0.66]), (warm / (lit + 1e-3)).clamp(0.0, 1.0))
    }

    /// Where `n` candles stand on it, `[x, z]` from its middle. Seen from the back they go round to the front on both
    /// sides; the numerals have the gap at the back, the bell the one on our side.
    pub fn candles(n: usize) -> Vec<[f64; 2]> {
        let corner: &[f64] = if n < 7 { &[303.0] } else { &[288.0, 316.0] };
        let fan = n - corner.len();
        (0..fan)
            .map(|i| 46.0 + 198.0 * i as f64 / (fan - 1) as f64)
            .chain(corner.iter().copied())
            .map(|a| {
                let a = a * PI / 180.0;
                [LEDGE * dmath::sin(a), -LEDGE * dmath::cos(a)]
            })
            .collect()
    }

    /// How high the ledge the candles stand on is.
    fn ledge(w: &Wear) -> f64 {
        TIERS[1] * (1.0 - 0.67 * w.slump) + w.up
    }

    /// The foot and the top of candle `i` at `spot` on the screen, `out` of the cake 0 to 1.
    fn stick(&self, cam: &Cam, spot: [f64; 2], i: usize, w: &Wear, out: f64) -> [P2; 2] {
        let q = self.on(spot[0] * (1.0 + 0.08 * w.slump), spot[1] * (1.0 + 0.08 * w.slump));
        let foot = Self::ledge(w) - 0.5 * (1.0 - out);
        let lean = 0.16 * w.slump * dmath::sin(2.3 * i as f64);
        let top = foot + 0.56 * (1.0 - 0.55 * w.slump);
        [px(cam, q[0], q[1], foot).0, px(cam, q[0] + lean, q[1], top).0]
    }

    /// Where its wick burns.
    pub fn wick(&self, cam: &Cam, spot: [f64; 2], i: usize, w: &Wear, out: f64) -> P2 {
        let [_, top] = self.stick(cam, spot, i, w, out);
        (top.0, top.1 - 2.4)
    }

    /// Draws candle `i` at `spot`: a striped stick on a gold foot.
    #[allow(clippy::too_many_arguments)]
    pub fn candle(&self, cam: &Cam, spot: [f64; 2], i: usize, w: &Wear, look: &Wax, fr: &mut Frame, z: f64) {
        let q = self.on(spot[0], spot[1]);
        let [a, b] = self.stick(cam, spot, i, w, look.out);
        let ledge = Self::ledge(w);
        if ledge < 0.03 {
            return;
        }
        let hidden = |y: f64| y > px(cam, q[0], q[1], ledge).0.1 + 1.0;
        for y in b.1 as i64 - 2..=a.1 as i64 + 2 {
            let yy = y as f64 + 0.5;
            if hidden(yy) {
                break;
            }
            let k = ((yy - b.1) / (a.1 - b.1).max(1.0)).clamp(0.0, 1.0);
            let mid = b.0 + (a.0 - b.0) * k;
            for x in mid as i64 - 4..=mid as i64 + 4 {
                let dx = x as f64 + 0.5 - mid;
                let c = if dx.abs() < 2.6 && yy >= b.1 && yy <= a.1 + 0.8 {
                    let stripe = (((yy - a.1) * 0.5 + 0.5 * dx + i as f64).floor()).rem_euclid(4.0) < 1.4;
                    let wax = if stripe {
                        [222.0, 164.0, 62.0]
                    } else {
                        [252.0, 240.0, 214.0]
                    };
                    let side = if dx > 1.0 { 0.66 } else { 1.0 };
                    let c = wax.map(|v| v * (look.light * side).min(1.0));
                    // the flame shines down through its top
                    let through = if look.lit {
                        (1.0 - (yy - b.1) / 6.0).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    mix(c, [255.0, 214.0, 128.0], 0.6 * through)
                } else if dx.abs() < 3.7 {
                    INK
                } else {
                    continue;
                };
                set(fr, x, y, c, z);
            }
        }
        if !hidden(a.1) {
            for x in a.0 as i64 - 3..=a.0 as i64 + 3 {
                for y in a.1 as i64 - 1..=a.1 as i64 {
                    set(fr, x, y, [214.0, 166.0, 72.0].map(|v| v * look.light.min(1.0)), z);
                }
            }
        }
        string(b, look, fr, z);
    }
    /// The upper left corners of the two numerals behind its guest's head on the screen, and where the cake begins
    /// under them.
    fn sign(&self, cam: &Cam, w: &Wear, out: f64) -> ([(i64, i64); 2], i64) {
        let q = self.on(0.0, 0.06 * w.slump - 1.16);
        let c = px(
            cam,
            q[0],
            q[1],
            0.80 + 1.6 * w.up.min(0.0) - 0.5 * (1.0 - out) - 0.62 * w.slump,
        )
        .0;
        let base = px(cam, q[0], q[1], Self::ledge(w)).0.1 as i64;
        let (x, y) = (c.0.round() as i64, c.1.round() as i64 - 14);
        ([(x - 12, y), (x + 1, y)], base)
    }

    /// Where the numerals' wicks burn.
    pub fn sign_wicks(&self, cam: &Cam, w: &Wear, out: f64) -> [P2; 2] {
        self.sign(cam, w, out).0.map(|(x, y)| (x as f64 + 5.0, y as f64 - 2.4))
    }

    /// Draws the two wax numerals of `age` on their gold picks.
    pub fn numerals(&self, cam: &Cam, age: i64, w: &Wear, look: &Wax, fr: &mut Frame, z: f64) {
        let age = age.clamp(0, 99) as usize;
        let (corners, base) = self.sign(cam, w, look.out);
        if Self::ledge(w) < 0.03 {
            return;
        }
        for ((x0, y0), n) in corners.into_iter().zip([age / 10, age % 10]) {
            let dots = DIGITS[n];
            let on = |x: i64, y: i64| {
                (0..10).contains(&x) && (0..14).contains(&y) && dots[(y / 2) as usize] >> (4 - x / 2) & 1 == 1
            };
            for y in 13..22 {
                if y0 + y < base {
                    set(
                        fr,
                        x0 + 4,
                        y0 + y,
                        [190.0, 140.0, 60.0].map(|v| v * look.light.min(1.0)),
                        z,
                    );
                    set(fr, x0 + 5, y0 + y, INK, z);
                }
            }
            for y in -2..16 {
                for x in -2..12 {
                    if y0 + y >= base {
                        continue;
                    }
                    let c = if on(x, y) {
                        let c = mix([255.0, 226.0, 150.0], [232.0, 150.0, 64.0], y as f64 / 14.0);
                        let c = if !on(x - 1, y) || !on(x, y - 1) {
                            [255.0, 250.0, 226.0]
                        } else if !on(x + 1, y) {
                            c.map(|v| 0.7 * v)
                        } else {
                            c
                        };
                        c.map(|v| v * look.light.min(1.0))
                    } else if (-1..=1).any(|a| (-1..=1).any(|b| on(x + a, y + b))) {
                        INK
                    } else {
                        continue;
                    };
                    set(fr, x0 + x, y0 + y, c, z);
                }
            }
            string((x0 as f64 + 5.0, y0 as f64), look, fr, z);
        }
    }

    /// The cream round the foot of the ball that sits in it (its middle `s`, `r` pixels big), `tau` quarters after it
    /// landed; `gap` pixels on each side of its middle are left open for its beard.
    pub fn collar(&self, (s, r): (P2, f64), tau: f64, gap: f64, light: f64, fr: &mut Frame, z: f64) {
        let mut cel = Cel::round([(s.0 - r, s.1), (s.0 + r, s.1 + r)], 9.0);
        let jump = 5.0 * dmath::exp(-1.1 * tau);
        for (x, y) in cel.cells() {
            let (dx, yy) = (x as f64 + 0.5 - s.0, y as f64 + 0.5);
            let u = (dx / (r + 6.0)).abs();
            if u > 1.0 || dx.abs() < gap {
                continue;
            }
            let lumps = dmath::sin(0.42 * x as f64 + 1.0).abs();
            let top =
                s.1 + 0.80 * r - 11.0 * dmath::pow(u, 2.2) - jump * dmath::sin(0.7 * x as f64).abs() - 2.0 * lumps;
            let foot = s.1 + (r + 7.5) * (1.0 - 0.80 * u * u).sqrt() + 1.5 * lumps - 5.0 * u;
            if yy > top && yy < foot {
                let v = 0.30 + 0.55 * (foot - yy) / (foot - top).max(1.0) + 0.12 * lumps;
                let i = (v * light * 5.0 + 0.5 * bayer(x, y) + 0.5).floor().clamp(0.0, 5.0);
                cel.put(x, y, RAMPS[CREAM][i as usize]);
            }
        }
        cel.ink([40.0, 26.0, 46.0]);
        cel.lay(fr, z);
    }
}

/// How a candle or a numeral looks: how far it is out of the cake, how much light is on it, whether it burns, and how
/// much its wick still glows.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wax {
    pub out: f64,
    pub light: f64,
    pub lit: bool,
    pub glow: f64,
}

/// The wick on top of `b`, glowing after its flame is out.
fn string(b: P2, look: &Wax, fr: &mut Frame, z: f64) {
    let (x, y) = (b.0 as i64, b.1 as i64);
    for j in 1..=3 {
        set(fr, x, y - j, [30.0, 18.0, 24.0], z);
    }
    if look.glow > 0.0 {
        let c = mix([110.0, 20.0, 16.0], [255.0, 140.0, 50.0], look.glow);
        for (dx, dy) in [(0, 2), (0, 3), (1, 3), (1, 2)] {
            set(fr, x + dx, y - dy, c, z);
        }
    }
}

/// What the canvas at `x`, `z` from the cake's middle looks like where it has torn it, `open` 0 to 1: `col` is its own
/// colour and `light` how much light is on it. In the hole nothing is seen but the dark, or the cake.
pub(super) fn torn(x: f64, z: f64, open: f64, col: V3, light: f64) -> V3 {
    let r = (x * x + z * z).sqrt();
    if open <= 0.02 || r > PLATE + FLAP + 0.12 {
        return col;
    }
    if r <= PLATE * open {
        return [14.0, 8.0, 20.0];
    }
    let saw = (dmath::atan2(z, x) * FLAPS / (2.0 * PI)).rem_euclid(1.0);
    let end = PLATE * open + FLAP * open * (1.0 - 2.0 * (saw - 0.5).abs());
    if r < end {
        // the canvas's pale underside, folded in the middle
        let c = mix(col, [236.0, 222.0, 196.0].map(|v| v * light), 0.55);
        return if saw > 0.5 { c } else { c.map(|v| 0.78 * v) };
    }
    if r < end + 0.032 {
        return [24.0, 16.0, 34.0];
    }
    if r < end + 0.10 { col.map(|v| 0.62 * v) } else { col }
}

/// How far out the slick's ragged edge is at each bearing.
static EDGES: LazyLock<Vec<f64>> = LazyLock::new(|| {
    (0..ROUND)
        .map(|i| {
            let (x, z) = toward(i);
            let r = (x * x + z * z).sqrt();
            let ragged = noise3(2.2 * x / r + 4.0, 2.2 * z / r + 4.0, 5.0) - 0.5;
            1.02 + 0.42 * ragged + 0.16 * dmath::sin(7.0 * dmath::atan2(z, x) + 1.0)
        })
        .collect()
});

/// The slick's two noises: which icing, and how light it is.
static ICING: LazyLock<Sheet<[f32; 2]>> = LazyLock::new(|| {
    Sheet::new([-1.5; 2], [1.5; 2], 1.0 / 72.0, |[x, z]| {
        let icing = fbm3(2.1 * x + 0.5 * dmath::sin(3.0 * z) + 8.0, 2.1 * z + 8.0, 2.0);
        let lit = 0.62 + 0.5 * (fbm3(5.0 * x + 1.0, 5.0 * z + 1.0, 7.0) - 0.5);
        [icing as f32, lit as f32]
    })
});

/// Builds what is looked up, so that no frame has to.
pub(super) fn ready() {
    LazyLock::force(&EDGES);
    LazyLock::force(&ICING);
}

/// How far inside the slick the cake leaves `x`, `z` from its middle is (outside it less than 0): it is `spread` 0 to 1
/// and `dry` 0 to 1 gone, from its edge in.
pub(super) fn inside(x: f64, z: f64, [spread, dry]: [f64; 2]) -> f64 {
    let r = (x * x + z * z).sqrt();
    if spread <= 0.0 || r > 1.5 * spread {
        return -1.0;
    }
    let edge = EDGES[bearing(x, z)];
    let blobs = [
        [1.32, 0.35, 0.11],
        [-1.18, -0.62, 0.09],
        [0.42, 1.22, 0.08],
        [-0.75, 1.02, 0.12],
        [1.05, -0.82, 0.07],
    ];
    let blob = blobs
        .iter()
        .map(|b| b[2] - ((x / spread - b[0]) * (x / spread - b[0]) + (z / spread - b[1]) * (z / spread - b[1])).sqrt());
    spread * blob.fold(edge - r / spread, f64::max) - 0.9 * dry
}

/// The slick at `x`, `z` from its middle, so far [`inside`] it, at the pixel `at`: a trodden smear of cream and blue
/// icing, still wet.
pub(super) fn slick([x, z]: [f64; 2], inside: f64, light: f64, at: (i64, i64)) -> V3 {
    if inside < 0.0 {
        return [44.0, 30.0, 58.0];
    }
    let [icing, lit] = ICING.at([x, z]).unwrap_or([0.5, 0.6]).map(f64::from);
    if (icing - 0.47).abs() < 0.012 && lit > 0.60 {
        return [255.0, 255.0, 250.0].map(|v| v * light.min(1.0));
    }
    let i = ((lit * light).clamp(0.0, 0.99) * 5.0 + 0.4 * bayer(at.0, at.1) + 0.5).floor();
    let c = RAMPS[if icing > 0.56 { GLAZE } else { CREAM }][i.clamp(0.0, 5.0) as usize];
    if inside < 0.05 { c.map(|v| 0.8 * v) } else { c }
}

/// How far down the screen a candle stands in front of the cake's guest.
pub(super) fn in_front(spot: [f64; 2]) -> bool {
    spot[1] >= 0.15
}

/// How the lights of `lamps` add up on the canvas at `x`, `z`.
pub(super) fn glow(lamps: &[Lamp], x: f64, z: f64) -> f64 {
    lamps
        .iter()
        .map(|l| {
            let d = [x - l.at[0], z - l.at[1]];
            let q = (d[0] * d[0] + d[1] * d[1] + 0.4 * l.at[2] * l.at[2]) / 0.49;
            if q > 40.0 {
                0.0
            } else {
                // about (1 + q)^-1.35
                let n = 1.0 / (1.0 + q);
                l.power * n * (0.35 * n.sqrt() + 0.65 * n.sqrt().sqrt())
            }
        })
        .sum()
}

/// [`glow`] all over the canvas: worked out at every seventh of a unit, and between those in a straight line.
pub(super) struct Glows(Vec<f64>);
const EVERY: f64 = 7.0;
const GLOWS: usize = 73;

impl Glows {
    pub fn new(lamps: &[Lamp]) -> Glows {
        let at = |v: usize| (v as f64 - (GLOWS / 2) as f64) / EVERY;
        Glows(
            (0..GLOWS * GLOWS)
                .map(|n| glow(lamps, at(n % GLOWS), at(n / GLOWS)))
                .collect(),
        )
    }

    pub fn at(&self, q: [f64; 2]) -> f64 {
        let [x, z] = q.map(|v| (v * EVERY + (GLOWS / 2) as f64).clamp(0.0, GLOWS as f64 - 1.001));
        let (i, j) = (x as usize, z as usize);
        let (u, v) = (x - i as f64, z - j as f64);
        let row = |n: usize| self.0[n] * (1.0 - u) + self.0[n + 1] * u;
        row(j * GLOWS + i) * (1.0 - v) + row((j + 1) * GLOWS + i) * v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_a_cake() {
        let cake = Cake::new([0.0; 2], 1.0);
        let whole = Wear::default();
        let what = |x, z, h, w: &Wear| cake.solid(x, z, h, w).map(|q| q.0);
        assert_eq!(what(0.3, 0.0, 0.81, &whole), Some(GLAZE));
        assert_eq!(what(0.0, 1.2, 0.20, &whole), Some(CHOC));
        assert_eq!(what(0.0, 1.41, 0.02, &whole), Some(SILVER));
        assert_eq!(what(0.0, 1.0, 0.70, &whole), None);
        // the hole and the bite show sponge, on the side of the fire
        let burst = Wear {
            hole: 1.0,
            bite: 1.0,
            ..whole
        };
        assert_eq!(what(0.0, 0.0, 0.75, &burst), None);
        assert!(matches!(what(0.40, 0.1, 0.54, &burst), Some(SPONGE | CREAM)));
        assert!(what(0.8, 0.0, 0.7, &burst).is_none() && what(-0.8, 0.0, 0.7, &burst).is_some());
        // it slumps
        let old = Wear { slump: 0.72, ..burst };
        assert!(what(-0.8, 0.0, 0.7, &old).is_none() && what(1.3, 0.0, 0.1, &old).is_some());
        assert!(cake.hill(0.5, &old) < 0.6 * cake.hill(0.5, &whole));
    }

    #[test]
    fn the_table_goes_round() {
        let cake = Cake::new([0.0; 2], 1.0);
        for i in 0..64 {
            let a = f64::from(i) * PI / 32.0 - PI + 0.01;
            let turn = cake.rim[bearing(dmath::cos(a), dmath::sin(a))].turn;
            assert!((turn - a).abs() < 0.01, "{turn} {a}");
        }
    }

    #[test]
    fn the_candles_leave_two_gaps() {
        for n in 4..=9 {
            let spots = Cake::candles(n);
            assert_eq!(spots.len(), n);
            // our bell on one side, the numerals at the back
            assert!(spots.iter().all(|s| dmath::hypot(s[0] + LEDGE, s[1]) > 0.33));
            assert!(spots.iter().all(|s| dmath::hypot(s[0], s[1] + 1.16) > 0.6));
        }
    }
}
