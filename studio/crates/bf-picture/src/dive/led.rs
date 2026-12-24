//! The LED wall behind the stage ([`Led`]): a small picture, one pixel to a lamp of the wall, painted with a [`Pen`] in
//! floor units (the wall's top left is `(0, 0)`) and laid on the wall's face in perspective, each lamp a lit cell with
//! a dark gap round it. At rest it shows the music as bars over its lower part ([`Led::rest`]); a special's colours and
//! the K.O.'s gold go over them, and words stand on it in lit cells ([`Led::speak`]). What it shows also lights the
//! stage's back squares ([`Led::mean`]).

use bf_core::dmath;
use bf_dive::clock::VIDEO;

use super::geo::{Geo, Wall};
use super::neon::{Sign, deep};
use super::pen::{Pen, Rgba, View, mix};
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
    /// The lines of words on it, as the screen shows them: where each one's picture's top left is, and the picture (RGBA).
    words: Vec<((i32, i32), Img<u8>)>,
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
            words: Vec::new(),
        }
    }

    /// The wall at rest at time `t`: the two sides' colours (`sides`, left and right) washing over all of it, dim, with
    /// slow bands of light crossing, and over its lower part the music's bars, jumping on the beat of `beat` seconds.
    /// It repeats over the whole video.
    pub fn rest(geo: &Geo, t: f64, beat: f64, sides: [V3; 2]) -> Led {
        let mut led = Led::dark(geo);
        let turn = dmath::TAU * t / VIDEO;
        let (w, h) = (led.cells.w, led.cells.h);
        let on_beat = dmath::exp(-(t / beat - (t / beat).floor()) * 2.6);
        // each side's colour at full strength, so a pale or a dark one still colours its half
        let sides = sides.map(|c| {
            let top = c[0].max(c[1]).max(c[2]).max(1.0);
            c.map(|v| v * 235.0 / top)
        });
        for x in 0..w {
            let u = x as f64 / w as f64;
            let across = 0.5 + 0.5 * dmath::sin((u - 0.5 + 0.10 * dmath::sin(4.0 * turn)).clamp(-0.5, 0.5) * dmath::PI);
            // (where the two meet, without the grey that two far colours mix to)
            let own = mix(sides[0], sides[1], across);
            let grey = own[0].min(own[1]).min(own[2]) * 2.8 * across * (1.0 - across);
            let own = own.map(|c| (c - grey) * 235.0 / (own[0].max(own[1]).max(own[2]) - grey));
            let k = (x / 3) as f64;
            let a = 0.5 + 0.5 * dmath::sin(k * 1.37 + 41.0 * turn);
            let b = 0.5 + 0.5 * dmath::sin(k * 0.61 - 67.0 * turn);
            // the middle carries the kick
            let mid = 1.0 - (k / (w as f64 / 3.0) - 0.5).abs() * 1.1;
            let bar = (3.0 + 7.0 * a * b + 7.5 * mid * on_beat * (0.55 + 0.45 * a)).round();
            for y in 0..h {
                let up = (h - 1 - y) as f64;
                let col = if x % 3 != 2 && up < bar {
                    if up >= bar - 1.0 {
                        mix(own, [255.0; 3], 0.72)
                    } else {
                        mix(own.map(|c| c * 0.8), mix(own, [255.0; 3], 0.4), up / bar.max(8.0))
                    }
                } else {
                    let wave = 0.5
                        + 0.5 * dmath::sin(x as f64 * 0.075 + 5.0 * turn + 1.4 * dmath::sin(up * 0.13 - 3.0 * turn));
                    // two bands of light leaning over the wall, drifting across it
                    let lean = 0.5 + 0.5 * dmath::sin((x as f64 + 0.8 * up) * 0.095 - 13.0 * turn);
                    let band = lean * lean * lean * lean;
                    // brighter toward its top, which the frame's edge darkens
                    let k = (0.30 + 0.20 * wave + 0.34 * band + 0.06 * on_beat) * (0.8 + 0.7 * up / h as f64);
                    let own = deep(own, k);
                    std::array::from_fn(|c| [10.0, 6.0, 22.0][c] + own[c])
                };
                led.cells.px_mut(x, y).copy_from_slice(&col.map(|v| v.min(255.0) as u8));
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

    /// The mean colour the wall gives off, its lower half: its lamps' light and the dark gaps between them.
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
        sum.map(|v| DUTY * DUTY * v / ((self.cells.h - from) * self.cells.w) as f64)
    }

    /// Puts `text` on the wall where the screen shows it at `at`, `cell` screen pixels to a pixel of the font, in lit
    /// cells of `sign`'s colours on a dark edge, in `a`. What stands before the wall hides it.
    pub(super) fn speak(&mut self, sign: &Sign, text: &str, at: (f64, f64), cell: f64, a: f64) {
        const PAD: i32 = 6;
        let cell = cell as i32;
        let (w, h) = (text.chars().count() as i32 * 6 * cell + 2 * PAD, 7 * cell + 2 * PAD);
        let mut page: Img<u8> = Img::new(w as usize, h as usize, 4);
        sign.write(&mut Rgba(&mut page), text, (PAD, PAD), cell, a);
        self.words.push(((at.0 as i32 - PAD, at.1 as i32 - PAD), page));
    }

    /// Lays a picture (RGBA) on the wall as the screen shows it, its top left at that pixel, under every word.
    pub(super) fn show(&mut self, page: ((i32, i32), Img<u8>)) {
        self.words.push(page);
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
    /// gaps under it, and the words over that.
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
        // where a pixel's ray meets the wall, in lamps from its top left; `t` along the ray is the camera depth
        let hit = |px: f64, py: f64| {
            let r = [(px - cam.cx) / cam.f, -(py - cam.cy) / cam.f, 1.0];
            let d: V3 = std::array::from_fn(|i| cam.m[0][i] * r[0] + cam.m[1][i] * r[1] + cam.m[2][i] * r[2]);
            let t = (plane - cam.pos[2]) / d[2];
            let p = view.floor().from_world(std::array::from_fn(|i| cam.pos[i] + t * d[i]));
            ((p.0 - w.x0) / self.pitch, (w.h1 - p.2) / self.pitch, t)
        };
        let across = xs.0.floor().max(0.0) as usize..(xs.1.ceil().clamp(0.0, fw as f64) as usize);
        // the row's lamps, each the mean of the lamps and gaps over the rows of the wall under it, and how much of it
        // is lit; the camera looks straight at the wall, so a row of the screen is a row of the wall
        let mut row: Vec<(V3, f64)> = vec![([0.0; 3], 0.0); self.cells.w];
        for y in ys.0.floor().max(0.0) as usize..(ys.1.ceil().clamp(0.0, fh as f64) as usize) {
            let py = y as f64;
            let ((_, v0, _), (_, v1, _)) = (hit(0.0, py - 0.5), hit(0.0, py + 0.5));
            let (u, v, t) = hit(0.0, py);
            if v < 0.0 || v >= self.cells.h as f64 || t <= 0.0 {
                continue;
            }
            row.fill(([0.0; 3], 0.0));
            covered(v0.min(v1), v0.max(v1), self.cells.h, |k, share| {
                for (at, p) in row.iter_mut().zip(self.cells.row(k).as_chunks::<3>().0) {
                    at.1 += share;
                    for (sum, &v) in at.0.iter_mut().zip(p) {
                        *sum += share * f64::from(v);
                    }
                }
            });
            let step = hit(1.0, py).0 - u;
            for x in across.clone() {
                let u = u + step * x as f64;
                if u < 0.0 || u >= self.cells.w as f64 {
                    continue;
                }
                let i = y * fw + x;
                if t as f32 >= fr.dep.data[i] {
                    continue;
                }
                let (mut col, mut lit) = ([0.0; 3], 0.0);
                covered(u - 0.5 * step, u + 0.5 * step, self.cells.w, |k, share| {
                    let (c, l) = &row[k];
                    lit += share * l;
                    for i in 0..3 {
                        col[i] += share * c[i];
                    }
                });
                let mut col: V3 = std::array::from_fn(|c| col[c] + GAP[c] * (1.0 - lit));
                if let Some(p) = self.word_at(x, y) {
                    let k = f64::from(p[3]) / 255.0;
                    col = std::array::from_fn(|c| col[c] + (f64::from(p[c]) - col[c]) * k);
                }
                fr.pil.data[i * 3..i * 3 + 3].copy_from_slice(&col.map(|c| c.clamp(0.0, 255.0) as u8));
                fr.dep.data[i] = t as f32;
            }
        }
    }

    /// The words' own pixel on the screen's pixel `(x, y)`, if they are there.
    fn word_at(&self, x: usize, y: usize) -> Option<&[u8]> {
        self.words.iter().find_map(|((x0, y0), page)| {
            let (px, py) = (x as i32 - x0, y as i32 - y0);
            let on = px >= 0 && py >= 0 && (px as usize) < page.w && (py as usize) < page.h;
            // (the lines' pictures overlap by their empty margins)
            on.then(|| page.px(px as usize, py as usize)).filter(|p| p[3] > 0)
        })
    }
}

/// Calls `take(k, share)` for every cell `k` of `n` whose lit part the span from `a` to `b` (in cells) covers, with how
/// much of the span that is.
fn covered(a: f64, b: f64, n: usize, mut take: impl FnMut(usize, f64)) {
    let gap = (1.0 - DUTY) / 2.0;
    for k in a.floor().max(0.0) as usize..(b.ceil().max(0.0) as usize).min(n) {
        let (lo, hi) = (k as f64 + gap, k as f64 + 1.0 - gap);
        let share = (b.min(hi) - a.max(lo)) / (b - a);
        if share > 0.0 {
            take(k, share);
        }
    }
}
