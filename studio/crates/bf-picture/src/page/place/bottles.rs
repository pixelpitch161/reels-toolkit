//! The bottles behind the counter: soda in coloured glass with the shelf's light behind it, paper labels, crown caps.
//! One row stands along the counter's back, and over it a wide picture sees a second one on the wall's shelf. They
//! stand close along the whole bar, so any place the camera goes has its own; the match's seed says which stands
//! where.

use super::super::lit::World;
use super::super::lit::hash2;
use super::life::Life;
use super::turned::{self, Side, Top, Turned};
use super::{Cam, Layer, Rgb, W, by, hx, mix, times, tone};
use bf_core::dmath;

/// The glasses: brown, green, clear, red, gold, teal, violet, blue, each in five tones.
const GLASS: [[Rgb; 5]; 8] = [
    [
        hx(0x1C_0A_08),
        hx(0x4A_1C_0E),
        hx(0x8C_3C_12),
        hx(0xE0_8A_28),
        hx(0xFF_E6_A0),
    ],
    [
        hx(0x06_20_18),
        hx(0x0D_4A_34),
        hx(0x1A_8A_56),
        hx(0x4F_D9_8A),
        hx(0xC8_FF_D8),
    ],
    [
        hx(0x14_1A_34),
        hx(0x3A_4A_78),
        hx(0x7A_90_C0),
        hx(0xC0_D8_F0),
        hx(0xFF_FF_FF),
    ],
    [
        hx(0x22_06_0F),
        hx(0x5C_0C_20),
        hx(0xB0_1C_34),
        hx(0xFF_5A_50),
        hx(0xFF_D8_C0),
    ],
    [
        hx(0x24_10_06),
        hx(0x6A_34_08),
        hx(0xC8_7A_10),
        hx(0xFF_C0_30),
        hx(0xFF_F4_B0),
    ],
    [
        hx(0x04_22_2A),
        hx(0x0A_54_60),
        hx(0x14_A0_A0),
        hx(0x5C_F0_DC),
        hx(0xDC_FF_F4),
    ],
    [
        hx(0x16_0A_30),
        hx(0x3C_1C_74),
        hx(0x7A_3C_C8),
        hx(0xB8_7C_FF),
        hx(0xF0_DC_FF),
    ],
    [
        hx(0x08_10_38),
        hx(0x14_28_7C),
        hx(0x2A_58_D8),
        hx(0x5A_A8_FF),
        hx(0xD8_F4_FF),
    ],
];
/// The order they stand in along the shelf.
const ORDER: [usize; 10] = [3, 7, 4, 1, 2, 1, 6, 3, 0, 7];
/// The labels' papers; a bottle without one shows its glass.
const LABELS: [Option<Rgb>; 7] = [
    Some(hx(0xF4_E6_C0)),
    None,
    Some(hx(0xE8_D0_A0)),
    Some(hx(0xF0_EC_FF)),
    None,
    Some(hx(0xFF_D8_A0)),
    Some(hx(0xF4_E6_C0)),
];
const PAPER: [Rgb; 4] = [hx(0x5A_4A_60), hx(0x9A_8A_90), hx(0xD8_CC_C0), hx(0xFF_FF_FF)];
/// The caps: brass, red, steel, cork, brass, black.
const CAPS: [[Rgb; 4]; 6] = [
    [hx(0x3A_1A_10), hx(0x8A_4A_14), hx(0xE0_A0_30), hx(0xFF_F0_B0)],
    [hx(0x2A_06_10), hx(0x7A_14_20), hx(0xD8_34_3A), hx(0xFF_B0_9A)],
    [hx(0x1C_1A_30), hx(0x5A_58_78), hx(0xB4_B4_D0), hx(0xFF_FF_FF)],
    [hx(0x3A_20_14), hx(0x8A_5A_34), hx(0xD0_A0_68), hx(0xFF_E8_B8)],
    [hx(0x3A_1A_10), hx(0x8A_4A_14), hx(0xE0_A0_30), hx(0xFF_F0_B0)],
    [hx(0x0C_0A_18), hx(0x2A_26_40), hx(0x5C_58_78), hx(0xC8_C4_E0)],
];
/// Where a row starts, and how many bottles stand in it.
const FROM: f64 = -130.0;
const COUNT: usize = 24;
/// The wall's shelf: where its front edge is, how high over the counter its board lies, and how thick the board is.
pub(super) const BOARD: (f64, f64, f64) = (-188.0, 300.0, 24.0);
/// The rows, the near one first: where the bottles stand, how high, how much of the light they have, and how much of
/// the dark before the wall ([`AIR`]) lies over them.
const ROWS: [(f64, f64, f64, f64); 2] = [(-116.0, 0.0, 1.0, 0.0), (-222.0, BOARD.1, 0.62, 0.22)];
const AIR: Rgb = hx(0x1E_12_38);
/// How much of the shelf's light comes up through a bottle's foot.
const SHELF: f64 = 0.70;
/// A bottle's outline from its foot up: heights as shares of how tall it is, radii as shares of how round.
const SHAPE: [(f64, f64); 7] = [
    (0.0, 1.0),
    (0.55, 1.0),
    (0.70, 0.62),
    (0.78, 0.36),
    (0.96, 0.34),
    (0.965, 0.42),
    (1.0, 0.42),
];

/// A bottle: where it stands and how high over the counter, how round and how tall it is, which of all it is (its
/// glass, its label, its cap), how strong its light is and how much of the dark lies over it.
struct Bottle {
    at: (f64, f64),
    lift: f64,
    r: f64,
    tall: f64,
    kind: usize,
    power: f64,
    air: f64,
}

/// Draws the bottles the camera sees, the near row first and the last of a row first: each stands before the one on its
/// left. They rock as `life` has them.
pub(super) fn draw(layer: &mut Layer, cam: &Cam, w: &World, life: &Life) {
    let (power, seed) = (w.lamp.bottles, w.d.m().seed);
    for (n, (y, lift, light, air)) in ROWS.into_iter().enumerate() {
        let mut row = Vec::with_capacity(COUNT);
        let mut x = FROM;
        for i in n * COUNT..(n + 1) * COUNT {
            let dice = |n: i64| hash2(i as i64, n, 0xB07 ^ seed);
            let r = 28.0 + 8.0 * dice(1);
            row.push(Bottle {
                at: (x + life.clink(i), y - 16.0 * (i % 2) as f64 + 8.0 * dice(3)),
                lift,
                r,
                tall: 400.0 + 140.0 * dice(2),
                kind: i + (seed % 1000) as usize,
                power: power * light,
                air,
            });
            x += 2.0 * r + 3.0 + 9.0 * dice(4);
        }
        for bottle in row.iter().rev().filter(|b| b.seen(cam)) {
            bottle.draw(layer, cam);
        }
    }
}

impl Bottle {
    /// Whether some of it can be in the frame: it is not all to one side of it, nor over it.
    fn seen(&self, cam: &Cam) -> bool {
        let (x, y) = self.at;
        let (fx, fy, _) = cam.lean(x, y + self.r, self.lift);
        let (cx, cy, k) = cam.lean(x, y, self.lift + self.tall);
        let ((foot, foot_y), (cap, cap_y)) = (cam.at(fx, fy), cam.at(cx, cy));
        let half = self.r * k * cam.z + 2.0;
        foot.max(cap) + half >= 0.0 && foot.min(cap) - half <= W as f64 && foot_y.max(cap_y) + half >= 0.0
    }

    /// Draws it as the next thing of `layer`.
    fn draw(&self, layer: &mut Layer, cam: &Cam) {
        let glass = &GLASS[ORDER[(self.kind * 7 + 3) % ORDER.len()]];
        let label = LABELS[self.kind % LABELS.len()];
        let cap = &CAPS[(self.kind * 5 + 1) % CAPS.len()];
        let lit = |c: Rgb, k: f64| mix(times(c, k * self.power), AIR, self.air);
        let outline = SHAPE.map(|(h, r)| (self.lift + h * self.tall, r * self.r));
        let side = |s: &Side, bayer: f64| {
            let h = s.h - self.lift;
            let (t, u) = (s.across, h / self.tall);
            if u > 0.94 {
                let v = 0.35 - 0.275 * s.faces.1 + if (t + 0.3).abs() < 0.2 { 0.35 } else { 0.0 };
                return lit(tone(cap, v, bayer), 1.0);
            }
            if let Some(paper) = label.filter(|_| u > 0.17 && u < 0.47) {
                if u > 0.285 && u < 0.36 && t.abs() < 0.5 {
                    return lit(glass[2], 0.95);
                }
                let round = t * t * (0.8 + 0.2 * t.abs());
                let v = (0.92 - 0.5 * round) * if t < -0.55 { 0.72 } else { 1.0 };
                let edge = if u < 0.20 || u > 0.44 { 0.62 } else { 1.0 };
                return lit(times(by(paper, tone(&PAPER, v, bayer)), 1.0 / 255.0), edge);
            }
            // the shelf's light through the glass: a broad band, dark edges, a sharp streak
            let band = (t - 0.30) / 0.30;
            let up = 1.0 - u;
            let v = if (t + 0.46).abs() < 0.10 {
                1.0
            } else if t.abs() > 0.80 {
                0.05
            } else {
                0.30 + 0.42 * dmath::exp(-band * band) + 0.10 * dmath::sin(h * 0.05)
            };
            lit(tone(glass, v + SHELF * 0.38 * up * up.sqrt(), bayer), 1.0)
        };
        let top = |s: &Top, bayer: f64| {
            let c = tone(cap, 0.75 - 0.5 * (s.dx + s.dy) / (2.0 * s.r), bayer);
            lit(c, if s.q > 0.72 { 0.72 } else { 1.0 })
        };
        turned::draw(
            layer,
            cam,
            &Turned {
                at: self.at,
                outline: &outline,
            },
            side,
            top,
        );
    }
}
