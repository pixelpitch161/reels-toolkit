//! What lies round the page and stands no higher than the counter: the wall behind the bottles with its shelf, the
//! boards with the lamp's sheen and the neon in their varnish, the two sheets under the page, the counter's front edge
//! with its brass lip and the tube of neon, and the floor in the dark with the stools.

use super::super::lit::World;
use super::{BACK, BAR, Cam, FRONT, INK, PAGE, Rgb, SMALL, bayer, bottles, by, front, hx, mix, times, tone, wood};
use crate::config::{H, W, ss};
use crate::page::paper::PAPER;
use bf_core::dmath;

/// The wall's own colour, and the bar's own light: at the wall's foot and along its shelf.
const WALL: Rgb = hx(0x14_0C_26);
const WALL_LIGHT: Rgb = hx(0xFF_5A_8A);
/// How strong that light is along the shelf, how far down from the board it shines and how far up behind the second
/// row.
const SHELF_LIGHT: (f64, f64, f64) = (0.24, 60.0, 130.0);
/// The shelf's board from the front: its upper edge and its face.
const BOARD: [Rgb; 2] = [hx(0xB0_58_38), hx(0x4A_1A_1C)];
/// The red lamp of the last orders over the wall.
const RED: Rgb = hx(0xFF_30_2C);
/// The floor's tiles (light, dark, the joints), how wide they are and how far below the counter.
const TILES: [Rgb; 3] = [hx(0x24_1A_44), hx(0x11_0B_22), hx(0x0A_06_18)];
const TILE: (f64, f64) = (230.0, -1500.0);
/// The stools: where they stand, how big their seats are and how far below the counter.
const STOOLS: [(f64, f64); 4] = [(270.0, 1049.0), (574.0, 1049.0), (860.0, 1049.0), (1180.0, 1049.0)];
const SEAT: (f64, f64) = (78.0, -330.0);
const LEATHER: [Rgb; 4] = [hx(0x3A_08_18), hx(0x8A_14_28), hx(0xD0_2A_34), hx(0xFF_7A_5A)];
const CHROME: [Rgb; 4] = [hx(0x1A_14_30), hx(0x5A_54_80), hx(0xB8_B4_D4), hx(0xFF_FF_FF)];
const BRASS: [Rgb; 4] = [hx(0x4A_22_10), hx(0x9A_54_18), hx(0xE8_A8_38), hx(0xFF_F0_A8)];
/// The sheets under the page: where each one's corner lies, its size, how it is turned and how light it is.
const SHEETS: [([f64; 2], [f64; 2], f64, f64); 2] = [
    ([6.0, -2.0], [PAGE.0 - 4.0, PAGE.1 - 2.0], 0.015, 0.88),
    ([-10.0, 4.0], [PAGE.0 - 6.0, PAGE.1 - 2.0], -0.020, 0.80),
];
/// How far out of the page the sheets can lie.
const SHEETS_REACH: f64 = 34.0;
/// Where along the counter each side's neon lies in the varnish, and where one half of the tube goes over into the
/// other.
const NEON_AT: [f64; 2] = [320.0, 1120.0];
const MIDDLE: (f64, f64) = (690.0, 750.0);
/// The counter's front edge in pixels from its line: the dark band it lies in, its brass lip, the tube and the tube's
/// hot core.
const EDGE: (f64, f64) = (-2.0, 9.0);
const LIP: (f64, f64) = (-1.0, 3.0);
const TUBE: (f64, f64) = (4.0, 7.0);
const CORE: (f64, f64) = (5.0, 6.0);
/// A stud holds the tube every so far, and is so many pixels wide.
const STUD: (f64, f64) = (120.0, 2.4);

/// The ground of one frame: what of it is the same along a row or a column, worked out once.
pub(in crate::page) struct Ground {
    cam: Cam,
    /// Each side's colour as its half of the tube shines now.
    neon: [Rgb; 2],
    /// The tube's colour at each column.
    tube: Vec<Rgb>,
    /// How strongly each side's neon lies in the varnish at each column.
    lies: Vec<[f64; 2]>,
    /// The lamp's sheen at each column and at each row.
    sheen: (Vec<f64>, Vec<f64>),
    /// The glow of the tube at each row.
    glow: Vec<f64>,
    /// Where the front of the wall's shelf is seen on the counter's plane: its upper edge and its lower one.
    board: (f64, f64),
}

impl Ground {
    pub(in crate::page) fn new(w: &World) -> Ground {
        let cam = Cam::of(w.d.view);
        let lit = if BAR { 1.0 } else { 0.0 };
        let neon: [Rgb; 2] = std::array::from_fn(|s| {
            let col = w.d.pic.art.colors[s].map(f64::from);
            times(super::super::lit::lifted(col), w.lamp.tubes[s] * lit)
        });
        let across: Vec<f64> = (0..W).map(|sx| cam.on(sx as f64 + 0.5, 0.0).0).collect();
        let down: Vec<f64> = (0..H).map(|sy| cam.on(0.0, sy as f64 + 0.5).1).collect();
        let (kx, ky) = (w.key[0] * SMALL, w.key[1] * SMALL);
        let bell = |d: f64, wide: f64| dmath::exp(-(d / wide) * (d / wide));
        let (at, high, thick) = bottles::BOARD;
        Ground {
            neon,
            tube: across
                .iter()
                .map(|&x| mix(neon[0], neon[1], ss(MIDDLE.0, MIDDLE.1, x)))
                .collect(),
            lies: across.iter().map(|&x| NEON_AT.map(|at| bell(x - at, 300.0))).collect(),
            sheen: (
                across.iter().map(|&x| bell(x - kx, 1.9 * 230.0)).collect(),
                down.iter().map(|&y| bell(y - ky, 230.0)).collect(),
            ),
            glow: (down.iter())
                .map(|&y| {
                    let d = ((y - FRONT) * cam.z - 5.5).abs();
                    0.95 * (dmath::exp(-d / 7.0) * 0.50 + dmath::exp(-d / 26.0) * 0.22)
                })
                .collect(),
            board: (cam.lean(0.0, at, high).1, cam.lean(0.0, at, high - thick).1),
            cam,
        }
    }

    /// The tube's glow over everything at the pixel.
    pub(in crate::page) fn glow(&self, sx: usize, sy: usize) -> Rgb {
        times(self.tube[sx], self.glow[sy])
    }

    /// What lies at the pixel off the page, lit, in the shadow `shade` (0 to 1) of what stands on the counter.
    pub(in crate::page) fn at(&self, w: &World, sx: usize, sy: usize, shade: f64) -> Rgb {
        let (x, y) = self.cam.on(sx as f64 + 0.5, sy as f64 + 0.5);
        if y < BACK {
            return self.wall(w, sx, y);
        }
        // in pixels below the counter's front line
        let below = (y - FRONT) * self.cam.z;
        if below >= EDGE.1 {
            return self.floor(w, sx, sy, x, y);
        }
        if below >= EDGE.0 {
            return self.edge(w, sx, sy, x, below);
        }
        self.counter(w, sx, sy, (x, y), shade)
    }

    /// The wall behind the counter, lit from its foot by the neon and the bar's own light; in a bar with its shelf,
    /// and the light along that.
    fn wall(&self, w: &World, sx: usize, y: f64) -> Rgb {
        let up = dmath::exp(-(BACK - y) / 90.0);
        let red = w.lamp.red * 0.30 * (0.4 + 0.6 * up);
        let tube = &self.tube[sx];
        let bare = std::array::from_fn(|c| WALL[c] + tube[c] * 0.34 * up + WALL_LIGHT[c] * 0.08 * up + RED[c] * red);
        if !BAR {
            return bare;
        }
        let (top, foot) = self.board;
        if (top..foot).contains(&y) {
            let face = BOARD[usize::from((y - top) * self.cam.z >= 1.0)];
            return std::array::from_fn(|c| face[c] * w.lamp.bottles + 0.5 * RED[c] * red);
        }
        let (strong, down, behind) = SHELF_LIGHT;
        let near = if y < top {
            dmath::exp((y - top) / behind)
        } else {
            dmath::exp((foot - y) / down)
        };
        std::array::from_fn(|c| bare[c] + WALL_LIGHT[c] * strong * w.lamp.bottles * near)
    }

    /// The boards at the point `at`: lit, darker close round the page, the lamp's sheen in long broken streaks and each
    /// side's neon lying in the varnish; and the sheets under the page.
    fn counter(&self, w: &World, sx: usize, sy: usize, at: (f64, f64), shade: f64) -> Rgb {
        let (x, y) = at;
        let q = [x / SMALL, y / SMALL, 0.0];
        let up = [0.0, 0.0, 1.0];
        // how far outside the page the point lies
        let (ox, oy) = ((-x).max(x - PAGE.0).max(0.0), (-y).max(y - PAGE.1).max(0.0));
        let off = ox.max(oy);
        // the page's own shadow on what lies under it
        let under = 1.0 - 0.75 * (1.0 - ss(0.0, 18.0, off));
        if off < SHEETS_REACH {
            for ([x0, y0], [wide, tall], turn, light) in SHEETS {
                let (dx, dy) = (x - x0, y - y0);
                let (u, v) = (dx + dy * turn, dy - dx * turn);
                let inside = u.min(wide - u).min(v.min(tall - v));
                if inside >= 0.0 {
                    let (lit, _, _, _) = w.light(q, up, shade * 0.9, 0.0);
                    let k = light * if inside < 1.1 / self.cam.z { 1.12 } else { 0.92 } * under;
                    return std::array::from_fn(|c| f64::from(PAPER[c]) * k * lit[c]);
                }
            }
        }
        let g = wood::at(x, y, 1.0 / self.cam.z);
        let oy = (oy - 6.0 * f64::from(u8::from(y > 0.0))).max(0.0);
        let close = 0.85 * (1.0 - ss(0.0, 24.0, (ox * ox + oy * oy).sqrt()));
        let sh = close.max(shade).max(w.shaded(q[0], q[1]));
        let (lit, heads, _, _) = w.light(q, up, sh, sh * 0.55);
        let mut col: Rgb = std::array::from_fn(|c| g.alb[c] * (lit[c] + heads[c]));
        let spec = self.sheen.0[sx] * self.sheen.1[sy] * 0.10 * (0.35 + 1.1 * g.sheen) * (1.0 - sh);
        let edge = if y < 0.0 { (y - BACK) / 70.0 } else { (y - FRONT) / 62.0 };
        let wet = (g.streak * 0.42 + 0.10) * (0.35 + 0.9 * dmath::exp(-edge * edge)) * (1.0 - 0.8 * sh);
        let through = if BAR && y > PAGE.1 {
            front::through(w.d.m().seed, x, y)
        } else {
            [0.0; 3]
        };
        for (c, v) in col.iter_mut().enumerate() {
            *v += 255.0 * w.mood.key[c] * spec + through[c] * (0.7 + 0.6 * g.sheen);
            for (rgb, lies) in self.neon.iter().zip(self.lies[sx]) {
                *v += rgb[c] * lies * wet;
            }
            *v *= under;
        }
        col
    }

    /// The counter's front edge `below` pixels under its line: the brass lip and, in a dark band, the tube on its
    /// studs, with the light that runs along it while a side aims.
    fn edge(&self, w: &World, sx: usize, sy: usize, x: f64, below: f64) -> Rgb {
        let within = |(a, b): (f64, f64)| below >= a && below < b;
        if within(LIP) {
            let along = (x * 0.13) - (x * 0.13).floor();
            let v = 0.42 + 0.32 * dmath::sin(x * 0.021 + 1.0) + if along < 0.12 { 0.22 } else { 0.0 };
            let far = (x - self.cam.x) / 420.0;
            let c = times(tone(&BRASS, v, bayer(sx, sy)), 0.35 + 0.65 * dmath::exp(-far * far));
            return if below < 0.0 { c.map(|v| v * 1.5 + 30.0) } else { c };
        }
        let stud = x - (x / STUD.0).floor() * STUD.0 < STUD.1 / self.cam.z;
        if !BAR || !within(TUBE) || stud {
            return INK;
        }
        let k = ss(MIDDLE.0, MIDDLE.1, x);
        let on = w.lamp.tubes[0] * (1.0 - k) + w.lamp.tubes[1] * k;
        let mut c = if within(CORE) {
            self.tube[sx].map(|v| (v * 0.35 + 200.0 * on.min(1.0)).min(255.0))
        } else {
            self.tube[sx].map(|v| (v * 1.05 + 20.0).min(255.0))
        };
        if let Some((side, u)) = w.lamp.run {
            // from the side's end of the tube toward its middle
            let along = if side == 0 {
                (x - 100.0) / 620.0
            } else {
                (1340.0 - x) / 620.0
            };
            if (0.0..u).contains(&along) {
                c = if along > u - 0.09 {
                    [255.0, 250.0, 235.0]
                } else {
                    c.map(|v| (v * 1.15 + 30.0).min(255.0))
                };
            }
        }
        c
    }

    /// The floor far below the counter: tiles in the dark with the tube's light on them, and the stools.
    fn floor(&self, w: &World, sx: usize, sy: usize, x: f64, y: f64) -> Rgb {
        if BAR && let Some(seat) = self.seat(sx, sy, x, y) {
            return seat;
        }
        let (wide, h) = TILE;
        let k = 1.0 + h / (self.cam.h - h);
        let (u, v) = (
            (self.cam.x + (x - self.cam.x) / k) / wide,
            (self.cam.y + (y - self.cam.y) / k) / wide,
        );
        let (iu, iv) = (u.floor(), v.floor());
        let (fu, fv) = (u - iu, v - iv);
        let light = (iu + iv).rem_euclid(2.0) > 0.5;
        let joint = fu.min(1.0 - fu).min(fv.min(1.0 - fv)) * wide < 5.0;
        let tile = if joint {
            TILES[2]
        } else if light {
            TILES[0]
        } else {
            TILES[1]
        };
        let near = dmath::exp(-(y - FRONT) / 70.0) * 0.26 * if light { 1.0 } else { 0.45 };
        let lies: [f64; 2] = std::array::from_fn(|s| {
            let d = (x - NEON_AT[s]) / 360.0;
            near * dmath::exp(-d * d)
        });
        let night = w.lamp.mood.amb;
        std::array::from_fn(|c| {
            tile[c] * (0.55 + 1.5 * night[c]) + self.neon[0][c] * lies[0] + self.neon[1][c] * lies[1]
        })
    }

    /// The stool under the pixel, if there is one: red leather in eight pleats with a chrome rim.
    fn seat(&self, sx: usize, sy: usize, x: f64, y: f64) -> Option<Rgb> {
        STOOLS.iter().find_map(|&(at, down)| {
            let (r, h) = SEAT;
            let (cx, cy, k) = self.cam.lean(at, down, h);
            let r = r * k;
            let (dx, dy) = (x - cx, y - cy);
            let d = (dx * dx + dy * dy).sqrt();
            // the stool's dark outline, a pixel wide
            if d >= r + 1.2 / self.cam.z {
                return None;
            }
            if d >= r {
                return Some(INK);
            }
            let (nx, ny, q) = (dx / r, dy / r, d / r);
            let bayer = bayer(sx, sy);
            // the eighth pleat: cos 8a from cos a by doubling
            let (ca, sa) = (dx / d.max(1e-6), dy / d.max(1e-6));
            let double = |c: f64| 2.0 * c * c - 1.0;
            let pleat = double(double(double(ca)));
            let c = if q > 0.84 {
                let three = 4.0 * ca * ca * ca - 3.0 * ca;
                tone(
                    &CHROME,
                    0.45 - 0.6 * ny + 0.25 * (three * 0.54 - (3.0 * sa - 4.0 * sa * sa * sa) * 0.84),
                    bayer,
                )
            } else if q > 0.80 {
                hx(0x1A_0A_18)
            } else if d < 7.0 {
                hx(0xFF_B0_80)
            } else {
                let v =
                    0.40 - 0.30 * ny - 0.16 * nx - 0.25 * ss(0.5, 0.8, q) + if q < 0.72 { 0.10 * pleat } else { 0.0 };
                tone(&LEATHER, v * 0.95, bayer)
            };
            Some(by(c, [0.50; 3]))
        })
    }
}
