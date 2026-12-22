//! The LED wall behind the stage ([`Led`]): a small picture, one pixel to a lamp of the wall, painted with a [`Pen`] in
//! floor units (the wall's top left is `(0, 0)`) and laid on the wall's face in perspective, each lamp a lit cell with
//! a dark gap round it. At rest it shows the music as bars over its lower part ([`Led::rest`]); the specials, the
//! bumps and the K.O. paint over them. What it shows also lights the stage's back squares ([`Led::mean`]).

use bf_core::dmath;
use bf_stagedive::time::VIDEO;

use super::geo::{Geo, Wall};
use super::pen::{Pen, View, mix};
use crate::boxlook::{Frame, View as Eyes};
use crate::camera::V3;
use crate::img::{Img, Rgb8};

/// How many lamps the wall has across.
const COLS: usize = 84;
/// How much of a lamp's cell gives light, along each side; the rest is the dark gap.
const DUTY: f64 = 0.82;
/// The gap's colour.
const GAP: V3 = [9.0, 8.0, 15.0];

/// One frame of the wall.
#[derive(Clone, Debug, PartialEq)]
pub struct Led {
    wall: Wall,
    cells: Rgb8,
    /// A lamp's cell, floor units.
    pitch: f64,
}

impl Led {
    /// The wall all dark.
    pub fn dark(geo: &Geo) -> Led {
        let wall = geo.wall();
        let pitch = (wall.x1 - wall.x0) / COLS as f64;
        let rows = ((wall.h1 - wall.h0) / pitch).round() as usize;
        Led {
            wall,
            cells: Img::new(COLS, rows, 3),
            pitch,
        }
    }

    /// The wall at rest at time `t`: a slow gradient, and over its lower part the music's bars, jumping on the beat of
    /// `beat` seconds. It repeats over the whole video.
    pub fn rest(geo: &Geo, t: f64, beat: f64) -> Led {
        let mut led = Led::dark(geo);
        let turn = dmath::TAU * t / VIDEO;
        let (w, h) = (led.cells.w, led.cells.h);
        let on_beat = dmath::exp(-(t / beat - (t / beat).floor()) * 2.6);
        let bars: Vec<f64> = (0..w / 3)
            .map(|k| {
                let x = k as f64;
                let a = 0.5 + 0.5 * dmath::sin(x * 1.37 + 41.0 * turn);
                let b = 0.5 + 0.5 * dmath::sin(x * 0.61 - 67.0 * turn);
                // the middle carries the kick
                let mid = 1.0 - (x / (w as f64 / 3.0) - 0.5).abs() * 1.1;
                (3.0 + 7.0 * a * b + 7.5 * mid * on_beat * (0.55 + 0.45 * a)).round()
            })
            .collect();
        for y in 0..h {
            let up = (h - 1 - y) as f64;
            for x in 0..w {
                let wave =
                    0.5 + 0.5 * dmath::sin(x as f64 * 0.075 + 5.0 * turn + 1.4 * dmath::sin(up * 0.13 - 3.0 * turn));
                let back = mix([26.0, 14.0, 66.0], [78.0, 20.0, 92.0], wave);
                let col = match bars.get(x / 3) {
                    Some(&b) if x % 3 != 2 && up < b => {
                        let k = up / 16.0;
                        if k < 0.5 {
                            mix([24.0, 120.0, 190.0], [58.0, 226.0, 222.0], k * 2.0)
                        } else {
                            mix([58.0, 226.0, 222.0], [255.0, 128.0, 150.0], k * 2.0 - 1.0)
                        }
                    }
                    _ => back,
                };
                led.cells.px_mut(x, y).copy_from_slice(&col.map(|v| v as u8));
            }
        }
        led
    }

    /// The wall's width and height in floor units: the page [`Led::pen`] draws on.
    pub fn size(&self) -> (f64, f64) {
        (self.wall.x1 - self.wall.x0, self.wall.h1 - self.wall.h0)
    }

    /// A pen on the wall's face, its page [`Led::size`] from the wall's top left.
    pub fn pen(&mut self) -> Pen<'_> {
        let (w, h) = self.size();
        let v = View {
            cx: w / 2.0,
            cy: h / 2.0,
            z: 1.0 / self.pitch,
            w: self.cells.w as f64,
            h: self.cells.h as f64,
        };
        Pen::new(&mut self.cells, v)
    }

    /// The mean colour the wall gives off, its lower half.
    pub fn mean(&self) -> V3 {
        let from = self.cells.h / 2;
        let mut sum = [0.0; 3];
        for y in from..self.cells.h {
            for p in self.cells.row(y).as_chunks::<3>().0 {
                for c in 0..3 {
                    sum[c] += f64::from(p[c]);
                }
            }
        }
        sum.map(|v| v / ((self.cells.h - from) * self.cells.w) as f64)
    }

    /// Every lamp's colour, row by row, left to right.
    #[cfg(test)]
    pub(super) fn lamps(&self) -> Vec<V3> {
        self.cells
            .data
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| [0, 1, 2].map(|c| f64::from(p[c])))
            .collect()
    }

    /// Lays the wall's face on the frame, behind what is nearer: every screen pixel takes the mean of the lamps and
    /// gaps under it.
    pub fn draw(&self, fr: &mut Frame, view: &Eyes) {
        let Some(cam) = view.cam() else { return };
        let w = &self.wall;
        let corners = [(w.x0, w.h0), (w.x1, w.h0), (w.x0, w.h1), (w.x1, w.h1)].map(|(x, h)| view.to_screen(x, w.y, h));
        let fold = |f: fn(&(f64, f64)) -> f64| {
            let lo = corners.iter().map(f).fold(f64::INFINITY, f64::min);
            (lo, corners.iter().map(f).fold(f64::NEG_INFINITY, f64::max))
        };
        let (xs, ys) = (fold(|p| p.0), fold(|p| p.1));
        let (fw, fh) = (fr.pil.w, fr.pil.h);
        let plane = view.floor().to_world(0.0, w.y, 0.0)[2];
        let s = view.floor().scale();
        for y in ys.0.floor().max(0.0) as usize..(ys.1.ceil().clamp(0.0, fh as f64) as usize) {
            // where a pixel's ray meets the wall: `t` along it is the camera depth
            let hit = |px: f64, py: f64| {
                let r = [(px - cam.cx) / cam.f, -(py - cam.cy) / cam.f, 1.0];
                let d: V3 = std::array::from_fn(|i| cam.m[0][i] * r[0] + cam.m[1][i] * r[1] + cam.m[2][i] * r[2]);
                let t = (plane - cam.pos[2]) / d[2];
                let p = view.floor().from_world(std::array::from_fn(|i| cam.pos[i] + t * d[i]));
                ((p.0 - w.x0) / self.pitch, (w.h1 - p.2) / self.pitch, t)
            };
            let py = y as f64;
            let (_, v0, _) = hit(0.0, py - 0.5);
            let (_, v1, _) = hit(0.0, py + 0.5);
            for x in xs.0.floor().max(0.0) as usize..(xs.1.ceil().clamp(0.0, fw as f64) as usize) {
                let (u, v, t) = hit(x as f64, py);
                if u < 0.0 || v < 0.0 || u >= self.cells.w as f64 || v >= self.cells.h as f64 || t <= 0.0 {
                    continue;
                }
                let i = y * fw + x;
                if t as f32 >= fr.dep.data[i] {
                    continue;
                }
                let half = 0.5 * s * t / (cam.f * self.pitch * s * s);
                let col = self.mean_of((u - half, u + half), (v0.min(v1), v0.max(v1)));
                fr.pil.data[i * 3..i * 3 + 3].copy_from_slice(&col.map(|c| c.clamp(0.0, 255.0) as u8));
                fr.dep.data[i] = t as f32;
            }
        }
    }

    /// The mean colour of the cells and gaps in a box of the wall, in cells.
    fn mean_of(&self, u: (f64, f64), v: (f64, f64)) -> V3 {
        // how much of each cell's lit part the span covers, and which cells
        let cover = |(a, b): (f64, f64), n: usize| -> Vec<(usize, f64)> {
            let gap = (1.0 - DUTY) / 2.0;
            (a.floor().max(0.0) as usize..(b.ceil().max(0.0) as usize).min(n))
                .map(|k| {
                    let (lo, hi) = (k as f64 + gap, k as f64 + 1.0 - gap);
                    (k, ((b.min(hi) - a.max(lo)) / (b - a)).max(0.0))
                })
                .collect()
        };
        let (us, vs) = (cover(u, self.cells.w), cover(v, self.cells.h));
        let (mut col, mut lit) = ([0.0; 3], 0.0);
        for &(y, ky) in &vs {
            for &(x, kx) in &us {
                let p = self.cells.px(x, y);
                let k = kx * ky;
                lit += k;
                for c in 0..3 {
                    col[c] += k * f64::from(p[c]);
                }
            }
        }
        std::array::from_fn(|c| col[c] + GAP[c] * (1.0 - lit))
    }
}
