//! How the things on the screen are painted (the better version's review, r10 3.0): everything there is a thing that
//! lies or hangs in this bar, made of printed paper, red stamp ink, walnut and brass, or lamplight.
//!
//! Each solid thing has a face, an ink line round it, a hard drop right and down, and a soft shadow on what lies under
//! it. They are painted on any [`Surface`]: the finished frame itself, or a [`Layer`], a picture with a hole where
//! nothing is painted, which is kept and laid on every frame that shows it. Shapes are masks of whole pixels, as all
//! of the picture is pixel art: a pixel is on or off, and only shadows and light are soft.

use bf_barfight::Side;
use bf_core::dmath;

use super::glass::{self, Drink};
use super::lit::vnoise;
use super::looks::REST;
use super::{BallSprites, BarPicture};
use crate::bold::opening;
use crate::bold::px::{self, Surface};
use crate::camera::V3;
use crate::config::{BAYER, H, W};
use crate::img::{Img, Rgb8};
use crate::np;

/// The ink of every line and letter, the cream of paper letters and of light, the red of the stamps, and the gold of
/// whoever wins (the K.O. and the winners alone).
pub(super) const INK: V3 = [22.0, 14.0, 20.0];
pub(super) const CREAM: V3 = [255.0, 243.0, 220.0];
pub(super) const RED: V3 = [206.0, 30.0, 34.0];
pub(super) const GOLD: V3 = [255.0, 204.0, 74.0];
/// The bill's paper, and a small slip's, a little lighter.
pub(super) const PAPER: V3 = [246.0, 230.0, 196.0];
pub(super) const SLIP: V3 = [252.0, 240.0, 212.0];
/// The colour of the soft shadow a thing throws on what lies under it.
const SHADE: V3 = [16.0, 8.0, 14.0];
/// How many steps finer than a pixel a turned mask is sampled, each way.
const FINE: i32 = 4;

/// How far a side of a ball's beer mat is from the ball's middle, in the radii of the ball as it is drawn: what must be
/// seen of a ball lies within.
pub(super) use super::mat::HALF as MAT;

/// `a` toward `b` by `u`.
pub(super) fn mix(a: V3, b: V3, u: f64) -> V3 {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * u)
}

/// A picture with a hole where nothing is painted: its pixels hold how much of what lies under them they cover, and
/// their light already that much. It is painted in the frame's own coordinates and laid on frames.
#[derive(Clone)]
pub(super) struct Layer {
    /// The frame's pixel its top left one lies on.
    at: (i32, i32),
    /// Red, green and blue times the cover, and the cover (0 to 1).
    px: Img<f32>,
}

impl Layer {
    /// An empty layer over the box `b` of the frame.
    pub(super) fn new([x0, y0, x1, y1]: [i32; 4]) -> Layer {
        let size = |a: i32, b: i32| (b - a).max(1) as usize;
        Layer {
            at: (x0, y0),
            px: Img::new(size(x0, x1), size(y0, y1), 4),
        }
    }

    /// The pixel under the frame's pixel (`x`, `y`), where it has one.
    fn pixel(&mut self, x: i32, y: i32) -> Option<&mut [f32]> {
        let (x, y) = (x - self.at.0, y - self.at.1);
        let on = x >= 0 && y >= 0 && (x as usize) < self.px.w && (y as usize) < self.px.h;
        on.then(|| self.px.px_mut(x as usize, y as usize))
    }

    /// What it holds at the frame's pixel (`x`, `y`): its light, already as much as it covers, and the cover; nothing
    /// off it.
    pub(super) fn read(&self, x: i32, y: i32) -> [f32; 4] {
        let (x, y) = (x - self.at.0, y - self.at.1);
        if x < 0 || y < 0 || x as usize >= self.px.w || y as usize >= self.px.h {
            return [0.0; 4];
        }
        let p = self.px.px(x as usize, y as usize);
        [p[0], p[1], p[2], p[3]]
    }

    /// Lays it on the frame `img`, moved by `by` pixels, `a` of it.
    pub(super) fn lay(&self, img: &mut Rgb8, by: (i32, i32), a: f64) {
        let (dx, dy) = (self.at.0 + by.0, self.at.1 + by.1);
        let a = a as f32;
        for y in (-dy).max(0)..(self.px.h as i32).min(img.h as i32 - dy) {
            let row = self.px.row(y as usize);
            for x in (-dx).max(0)..(self.px.w as i32).min(img.w as i32 - dx) {
                let p = &row[4 * x as usize..4 * x as usize + 4];
                if p[3] > 0.0 || p[0] > 0.0 {
                    let under = 1.0 - p[3] * a;
                    for (o, &v) in img.px_mut((x + dx) as usize, (y + dy) as usize).iter_mut().zip(p) {
                        *o = (f32::from(*o) * under + v * a + 0.5).min(255.0) as u8;
                    }
                }
            }
        }
    }

    /// Leaves `a` of it.
    pub(super) fn fade(&mut self, a: f64) {
        self.px.data.iter_mut().for_each(|v| *v *= a as f32);
    }

    /// Lays it on anything where it was painted.
    pub(super) fn put<S: Surface + ?Sized>(&self, s: &mut S) {
        for (i, p) in self.px.data.chunks(4).enumerate().filter(|(_, p)| p[3] > 0.0) {
            let (x, y) = ((i % self.px.w) as i32 + self.at.0, (i / self.px.w) as i32 + self.at.1);
            let col = [p[0], p[1], p[2]].map(|v| f64::from(v / p[3]));
            s.mix(x, y, col, f64::from(p[3]));
        }
    }

    /// Lays it on the frame `img` turned `turn` radians with the clock about the point `about`, `k` times as big from
    /// there, and moved by `by`.
    pub(super) fn lay_turned(&self, img: &mut Rgb8, about: (f64, f64), by: (f64, f64), turn: f64, k: f64) {
        let (c, s) = (dmath::cos(turn) / k, dmath::sin(turn) / k);
        // the part of the frame it can reach: its corners as they come to lie
        let (x0, y0) = (f64::from(self.at.0) - about.0, f64::from(self.at.1) - about.1);
        let (x1, y1) = (x0 + self.px.w as f64, y0 + self.px.h as f64);
        let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| {
            let (x, y) = (x * k * k, y * k * k);
            (x * c - y * s + about.0 + by.0, x * s + y * c + about.1 + by.1)
        });
        let span = |of: &dyn Fn(&(f64, f64)) -> f64, size: usize| {
            let low = corners.iter().map(of).fold(f64::INFINITY, f64::min).floor();
            let high = corners.iter().map(of).fold(f64::NEG_INFINITY, f64::max).ceil();
            (low.clamp(0.0, size as f64) as i32)..(high.clamp(0.0, size as f64) as i32)
        };
        let (across, down) = (span(&|p| p.0, img.w), span(&|p| p.1, img.h));
        for y in down {
            for x in across.clone() {
                // back along its turn to the pixel of it that lies here now
                let (px, py) = (f64::from(x) - about.0 - by.0, f64::from(y) - about.1 - by.1);
                let (u, v) = (px * c + py * s + about.0, -px * s + py * c + about.1);
                let p = self.read(u.round() as i32, v.round() as i32);
                if p[3] > 0.0 {
                    let under = 1.0 - p[3];
                    for (o, v) in img.px_mut(x as usize, y as usize).iter_mut().zip(p) {
                        *o = (f32::from(*o) * under + v + 0.5).min(255.0) as u8;
                    }
                }
            }
        }
    }

    /// Gives its light the picture's tooth: whole steps of 5, dithered, as the lit page has them.
    pub(super) fn tooth(&mut self) {
        let (w, (ox, oy)) = (self.px.w, self.at);
        for (i, p) in self.px.data.chunks_mut(4).enumerate() {
            let (x, y) = ((i % w) as i32 + ox, (i / w) as i32 + oy);
            if p[3] > 0.99 {
                for v in &mut p[..3] {
                    *v = dither(f64::from(*v), x, y) as f32;
                }
            }
        }
    }
}

/// `v` in whole steps of 5, dithered at the frame's pixel (`x`, `y`) as the lit page is.
pub(super) fn dither(v: f64, x: i32, y: i32) -> f64 {
    let bayer = BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize];
    np::floor_dither_step(v, 5.0, bayer).clamp(0.0, 255.0)
}

impl Surface for Layer {
    fn size(&self) -> (usize, usize) {
        (W, H)
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if let Some(p) = self.pixel(x, y) {
            let a = a as f32;
            for (o, c) in p.iter_mut().zip([col[0], col[1], col[2], 1.0]) {
                *o = *o * (1.0 - a) + c as f32 * a;
            }
        }
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if let Some(p) = self.pixel(x, y) {
            for (o, c) in p.iter_mut().zip(col) {
                *o = (*o + (c * a) as f32).min(255.0);
            }
        }
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        if let Some(p) = self.pixel(x, y) {
            let k = k as f32;
            for o in &mut p[..3] {
                *o *= k;
            }
            p[3] = 1.0 - (1.0 - p[3]) * k;
        }
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        if let Some(p) = self.pixel(x, y) {
            let k = k as f32;
            let g = 0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2];
            for o in &mut p[..3] {
                *o = *o * (1.0 - k) + g * k;
            }
        }
    }
}

/// Lays the colour `col` through the mask `m`, its top left at `at`, at strength `a`.
pub(super) fn over<S: Surface + ?Sized>(s: &mut S, m: &Img<u8>, at: (i32, i32), col: V3, a: f64) {
    face(s, m, at, (col, col), a);
}

/// Lays a face through the mask `m`, its top left at `at`, at strength `a`: the colour `col.0` along its top running
/// evenly into `col.1` along its foot.
pub(super) fn face<S: Surface + ?Sized>(s: &mut S, m: &Img<u8>, at: (i32, i32), col: (V3, V3), a: f64) {
    for y in 0..m.h {
        let c = mix(col.0, col.1, y as f64 / (m.h.max(2) - 1) as f64);
        for (x, _) in m.row(y).iter().enumerate().filter(|&(_, &on)| on != 0) {
            s.mix(at.0 + x as i32, at.1 + y as i32, c, a);
        }
    }
}

/// The mask `m` fatter by `r` pixels all round, its corners clipped, on a canvas `r` wider each way.
pub(super) fn fat(m: &Img<u8>, r: i32) -> Img<u8> {
    let mut out: Img<u8> = Img::new(m.w + 2 * r as usize, m.h + 2 * r as usize, 1);
    let reach = r + r / 2 + i32::from(r == 1);
    for y in 0..m.h {
        for (x, _) in m.row(y).iter().enumerate().filter(|&(_, &on)| on != 0) {
            for dy in -r..=r {
                let wide = (reach - dy.abs()).min(r);
                let row = out.row_mut((y as i32 + r + dy) as usize);
                let mid = x as i32 + r;
                row[(mid - wide) as usize..=(mid + wide) as usize].fill(1);
            }
        }
    }
    out
}

/// The mask `m` made `k` times as big.
pub(super) fn grown(m: &Img<u8>, k: f64) -> Img<u8> {
    let size = |n: usize| ((n as f64 * k).round() as usize).max(1);
    let mut out: Img<u8> = Img::new(size(m.w), size(m.h), 1);
    let from = |i: usize, n: usize| (((i as f64 + 0.5) / k) as usize).min(n - 1);
    for y in 0..out.h {
        let row = m.row(from(y, m.h)).to_vec();
        for (x, o) in out.row_mut(y).iter_mut().enumerate() {
            *o = row[from(x, m.w)];
        }
    }
    out
}

/// The mask `m` turned by `deg` degrees against the clock, its edges still hard: a pixel is on where most of it is.
pub(super) fn turned(m: &Img<u8>, deg: f64) -> Img<u8> {
    if deg == 0.0 {
        return m.clone();
    }
    let (c, s) = (dmath::cos(deg.to_radians()), dmath::sin(deg.to_radians()));
    let (w, h) = (m.w as f64, m.h as f64);
    let size = |a: f64, b: f64| (a * c.abs() + b * s.abs()).ceil() as usize + 2;
    let mut out: Img<u8> = Img::new(size(w, h), size(h, w), 1);
    let (ow, oh) = (out.w as f64, out.h as f64);
    let on = |x: f64, y: f64| {
        let inside = x >= 0.0 && y >= 0.0 && x < w && y < h;
        inside && m.row(y as usize)[x as usize] != 0
    };
    for y in 0..out.h {
        for x in 0..out.w {
            let hits = (0..FINE * FINE)
                .filter(|q| {
                    let fine = |q: i32| (f64::from(q) + 0.5) / f64::from(FINE);
                    let (dx, dy) = (
                        x as f64 + fine(q % FINE) - ow / 2.0,
                        y as f64 + fine(q / FINE) - oh / 2.0,
                    );
                    on(dx * c - dy * s + w / 2.0, dx * s + dy * c + h / 2.0)
                })
                .count();
            out.row_mut(y)[x] = u8::from(2 * hits >= (FINE * FINE) as usize);
        }
    }
    out
}

/// The soft shadow of the mask `m`, whose top left is at `at`, thrown `off` pixels right and down and blurred over
/// about `r` pixels, `a` dark under the thing's middle.
pub(super) fn shadow<S: Surface + ?Sized>(s: &mut S, m: &Img<u8>, at: (i32, i32), off: (i32, i32), r: usize, a: f64) {
    let pad = 2 * r + 1;
    let (w, h) = (m.w + 2 * pad, m.h + 2 * pad);
    let mut soft = vec![0.0_f32; w * h];
    for y in 0..m.h {
        for (x, &on) in m.row(y).iter().enumerate() {
            soft[(y + pad) * w + x + pad] = f32::from(on.min(1));
        }
    }
    // two box blurs each way: all but a bell curve
    for _ in 0..2 {
        soft = boxed(&soft, w, h, r);
    }
    for y in 0..h {
        for x in 0..w {
            let k = soft[y * w + x];
            if k > 0.004 {
                let to = |v: usize, at: i32, off: i32| at + off + v as i32 - pad as i32;
                s.mix(to(x, at.0, off.0), to(y, at.1, off.1), SHADE, a * f64::from(k));
            }
        }
    }
}

/// The picture `v`, `w` x `h`, each value the mean of those up to `r` away across, then down.
fn boxed(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let run = |out: &mut [f32], v: &dyn Fn(usize) -> f32, n: usize, step: &dyn Fn(usize) -> usize| {
        let mut sum: f32 = (0..r.min(n)).map(v).sum();
        for i in 0..n {
            if i + r < n {
                sum += v(i + r);
            }
            if i > r {
                sum -= v(i - r - 1);
            }
            out[step(i)] = sum / (2 * r + 1) as f32;
        }
    };
    let (mut across, mut down) = (vec![0.0; w * h], vec![0.0; w * h]);
    for y in 0..h {
        run(&mut across, &|x| v[y * w + x], w, &|x| y * w + x);
    }
    for x in 0..w {
        run(&mut down, &|y| across[y * w + x], h, &|y| y * w + x);
    }
    down
}

/// Where a text stands on its point: its top left on it, the middle of its top, its top right, or its own middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stand {
    Left,
    Top,
    Right,
    Middle,
}

/// How letters of the app's own font are painted.
#[derive(Clone, Copy, Debug)]
pub(super) struct Letters {
    /// How many pixels a pixel of the font is: its capitals are 7 times as high.
    pub(super) size: u32,
    /// Whether they are twice as high as that and no wider: a long name in a narrow place.
    pub(super) tall: bool,
    /// The colours along their top and along their foot.
    pub(super) face: (V3, V3),
    /// How wide the ink round them is.
    pub(super) ink: i32,
    /// The hard drop they throw: how far right and down, and its colour.
    pub(super) drop: Option<((i32, i32), V3)>,
    /// How far they are turned against the clock, in degrees, and how much bigger than their size they are.
    pub(super) turn: f64,
    pub(super) grow: f64,
}

impl Letters {
    /// Plain letters of the size `size` in the colour `col`, with no ink round them: what is printed on paper.
    pub(super) const fn plain(size: u32, col: V3) -> Letters {
        Letters {
            size,
            tall: false,
            face: (col, col),
            ink: 0,
            drop: None,
            turn: 0.0,
            grow: 1.0,
        }
    }

    /// Letters of the size `size` with the faces `face`, in 2 pixels of ink, dropped 1 right and 1 down.
    pub(super) const fn inked(size: u32, face: (V3, V3)) -> Letters {
        Letters {
            size,
            tall: false,
            face,
            ink: 2,
            drop: Some(((1, 1), INK)),
            turn: 0.0,
            grow: 1.0,
        }
    }

    /// The letters of `words` as a mask.
    fn mask(&self, words: &str) -> Img<u8> {
        let mut m = opening::mask(words, self.size);
        if self.tall {
            let mut tall: Img<u8> = Img::new(m.w, 2 * m.h, 1);
            for y in 0..tall.h {
                tall.row_mut(y).copy_from_slice(m.row(y / 2));
            }
            m = tall;
        }
        if self.grow != 1.0 {
            m = grown(&m, self.grow);
        }
        turned(&m, self.turn)
    }

    /// Paints `words` at `at` by `stand`, at strength `a`, and says which box of the frame they take with their ink.
    pub(super) fn write<S: Surface + ?Sized>(
        &self,
        s: &mut S,
        words: &str,
        at: (f64, f64),
        stand: Stand,
        a: f64,
    ) -> [i32; 4] {
        let m = self.mask(words);
        let (w, h) = (m.w as f64, m.h as f64);
        let (x, y) = match stand {
            Stand::Left => at,
            Stand::Top => (at.0 - w / 2.0, at.1),
            Stand::Right => (at.0 - w, at.1),
            Stand::Middle => (at.0 - w / 2.0, at.1 - h / 2.0),
        };
        let (x, y) = (x.round() as i32, y.round() as i32);
        let edge = fat(&m, self.ink);
        let on = (x - self.ink, y - self.ink);
        if let Some(((dx, dy), col)) = self.drop {
            if col != INK {
                // a coloured one has its own line of ink
                over(s, &fat(&edge, 1), (on.0 + dx - 1, on.1 + dy - 1), INK, a);
            }
            // the drop is the letters' own foot: it fills the way down to itself
            for k in (1..=dx.max(dy)).rev() {
                let part = |d: i32| (f64::from(d) * f64::from(k) / f64::from(dx.max(dy))).round() as i32;
                over(s, &edge, (on.0 + part(dx), on.1 + part(dy)), col, a);
            }
        }
        if self.ink > 0 {
            over(s, &edge, on, INK, a);
        }
        face(s, &m, (x, y), self.face, a);
        [
            x - self.ink,
            y - self.ink,
            x + m.w as i32 + self.ink,
            y + m.h as i32 + self.ink,
        ]
    }
}

/// A disc of the radius `r` as a mask, its middle on the middle pixel, and how many pixels its middle is from its
/// corner.
pub(super) fn disc(r: f64) -> (Img<u8>, i32) {
    ring(-1.0, r)
}

/// A ring from the radius `r0` to `r1` as a mask, as [`disc`] gives one.
pub(super) fn ring(r0: f64, r1: f64) -> (Img<u8>, i32) {
    let n = r1.max(0.0).ceil() as i32 + 1;
    let side = (2 * n + 1) as usize;
    let mut m: Img<u8> = Img::new(side, side, 1);
    for (i, o) in m.data.iter_mut().enumerate() {
        let (x, y) = ((i % side) as f64 - f64::from(n), (i / side) as f64 - f64::from(n));
        let d = dmath::hypot(x, y);
        *o = u8::from(d <= r1 && d > r0);
    }
    (m, n)
}

/// A note head as a mask, `rx` and `ry` its half axes, turned `deg` degrees with the clock; and how far its middle is
/// from its corner.
pub(super) fn head(rx: f64, ry: f64, deg: f64) -> (Img<u8>, i32) {
    let n = rx.max(ry).ceil() as i32 + 1;
    let side = (2 * n + 1) as usize;
    let (c, s) = (dmath::cos(deg.to_radians()), dmath::sin(deg.to_radians()));
    let mut m: Img<u8> = Img::new(side, side, 1);
    for (i, o) in m.data.iter_mut().enumerate() {
        let (x, y) = ((i % side) as f64 - f64::from(n), (i / side) as f64 - f64::from(n));
        let (u, v) = ((x * c + y * s) / rx, (-x * s + y * c) / ry);
        *o = u8::from(u * u + v * v <= 1.0);
    }
    (m, n)
}

/// A quarter rest `h` pixels high as a mask: the sign of whoever is out of the match.
pub(super) fn rest(h: f64) -> Img<u8> {
    // the page's own rest, two units high ([`REST`]), drawn with a pen a quarter of a unit wide
    let k = h / 2.0;
    let pen = (0.13 * k).max(0.7);
    let (w, high) = ((0.8 * k).ceil() as usize + 2, h.ceil() as usize + 2);
    let mut m: Img<u8> = Img::new(w, high, 1);
    let at = |[x, y]: [f64; 2]| (w as f64 / 2.0 + x * k, high as f64 / 2.0 + y * k);
    for (i, o) in m.data.iter_mut().enumerate() {
        let (x, y) = ((i % w) as f64 + 0.5, (i / w) as f64 + 0.5);
        let near = (REST.windows(2))
            .map(|two| {
                let (p, q) = (at(two[0]), at(two[1]));
                let (dx, dy) = (q.0 - p.0, q.1 - p.1);
                let u = (((x - p.0) * dx + (y - p.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                dmath::hypot(x - p.0 - u * dx, y - p.1 - u * dy)
            })
            .fold(f64::INFINITY, f64::min);
        *o = u8::from(near <= pen);
    }
    m
}

/// Lacquered wood of the colour `base` at (`x`, `y`): its grain runs across, `dice` its own.
pub(super) fn wood(base: V3, x: f64, y: f64, dice: u64) -> V3 {
    let streak = vnoise(x / 50.0, y / 3.0, dice);
    let fine = vnoise(x / 2.0, y / 6.0, dice + 1) - 0.5;
    base.map(|v| v * (0.55 + 0.75 * streak + 0.18 * fine))
}

/// A box of `w` x `h` as a mask, its corners rounded over the first rows by `corner` pixels each.
pub(super) fn slab(w: usize, h: usize, corner: &[usize]) -> Img<u8> {
    let mut m: Img<u8> = Img::filled(w, h, &[1]);
    for (i, &c) in corner.iter().enumerate() {
        for y in [i, h - 1 - i] {
            let row = m.row_mut(y);
            row[..c].fill(0);
            row[w - c..].fill(0);
        }
    }
    m
}

/// Moves the finished frame by (`dx`, `dy`) pixels, its edge pixels filling what comes free: a shake.
pub(super) fn jolt(img: &mut Rgb8, (dx, dy): (i32, i32)) {
    if dx == 0 && dy == 0 {
        return;
    }
    let from = img.clone();
    let (w, h) = (img.w as i32, img.h as i32);
    for y in 0..h {
        let row = from.row((y - dy).clamp(0, h - 1) as usize);
        for x in 0..w {
            let at = 3 * (x - dx).clamp(0, w - 1) as usize;
            img.px_mut(x as usize, y as usize).copy_from_slice(&row[at..at + 3]);
        }
    }
}

/// How far a shake that starts `u` seconds ago at `amp` pixels moves the picture: gone within a fifth of a second,
/// `dice` its own way of shaking. None before it starts.
pub(super) fn shake(u: f64, amp: f64, dice: u64) -> (f64, f64) {
    if !(0.0..0.2).contains(&u) {
        return (0.0, 0.0);
    }
    let k = amp * dmath::exp(-u / 0.06);
    let way = dice as f64 * 1.7;
    (k * dmath::cos(u * 95.0 + way), k * dmath::sin(u * 83.0 + 0.9 + way))
}

/// A side's colours as the screen's things use them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ink {
    /// Its colour, as light as L* [`LIGHT_ENOUGH`] at the least, and the light tone of it.
    pub(super) col: V3,
    pub(super) light: V3,
    /// Whether it wears a slanted hatch: the other side's colour is all but the same.
    pub(super) hatch: bool,
}

/// The least lightness (L*) of a side's colour as ink, string or lamp: a darker one is lifted to it.
const LIGHT_ENOUGH: f64 = 50.0;
/// Two sides' colours nearer than this (CIE76) look like one.
const ALIKE: f64 = 25.0;
/// The hatch: a stripe every so many pixels, how many of them it is wide, and how much of the light it keeps.
const HATCH: (i32, i32, f64) = (9, 3, 0.75);

impl Ink {
    /// The two sides' colours: side B's hatched where they are alike.
    pub(super) fn of(colors: [[u8; 3]; 2]) -> [Ink; 2] {
        let [a, b] = colors.map(|c| bright_enough(c.map(f64::from)));
        let far = {
            let (p, q) = (lab(a), lab(b));
            (0..3).map(|k| (p[k] - q[k]) * (p[k] - q[k])).sum::<f64>().sqrt()
        };
        let ink = |col: V3, hatch: bool| Ink {
            col,
            light: mix(col, [255.0; 3], 0.5),
            hatch,
        };
        [ink(a, false), ink(b, far < ALIKE)]
    }

    /// How much of its light the ink keeps at the frame's pixel (`x`, `y`): less in a stripe of its hatch.
    pub(super) fn stripe(&self, x: i32, y: i32) -> f64 {
        let (every, wide, k) = HATCH;
        if self.hatch && (x + y).rem_euclid(every) < wide {
            k
        } else {
            1.0
        }
    }
}

/// The colour `c` in CIE L*a*b* (D65).
fn lab(c: V3) -> V3 {
    let lin = c.map(|v| {
        let v = v / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            dmath::pow((v + 0.055) / 1.055, 2.4)
        }
    });
    let row = |k: V3| k[0] * lin[0] + k[1] * lin[1] + k[2] * lin[2];
    let f = |v: f64| {
        if v > 0.008_856 {
            dmath::pow(v, 1.0 / 3.0)
        } else {
            7.787 * v + 16.0 / 116.0
        }
    };
    let [x, y, z] = [
        f(row([0.4124, 0.3576, 0.1805]) / 0.950_47),
        f(row([0.2126, 0.7152, 0.0722])),
        f(row([0.0193, 0.1192, 0.9505]) / 1.088_83),
    ];
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// Whether light letters stand out from the colour `c`, not dark ones.
pub(super) fn dark(c: V3) -> bool {
    lab(c)[0] < 62.0
}

/// The colour `c`, mixed toward white until it is as light as [`LIGHT_ENOUGH`]; one that light already as it is.
fn bright_enough(c: V3) -> V3 {
    (0..=50)
        .map(|k| mix(c, [255.0; 3], f64::from(k) / 50.0))
        .find(|&c| lab(c)[0] >= LIGHT_ENOUGH)
        .unwrap_or(c)
}

/// A ball as the screen's paper things show it: the clear glass with its instrument and no drink in it, in a ring of its
/// side's colour between two lines of ink.
pub(super) struct Glass<'a> {
    pub(super) sprites: &'a BallSprites,
    pub(super) ink: Ink,
    /// The glass's radius and the ring's width, in pixels.
    pub(super) r: f64,
    pub(super) ring: f64,
    /// How bright the glass is.
    pub(super) bright: f64,
    /// Whether it is out of the match: grey, its ring gone out.
    pub(super) out: bool,
}

impl Glass<'_> {
    /// How wide each of the two lines of ink is.
    fn line(&self) -> f64 {
        if self.r > 24.0 { 2.0 } else { 1.0 }
    }

    /// How far it reaches from its middle, its ring and its ink with it.
    pub(super) fn reach(&self) -> f64 {
        self.r + 2.0 * self.line() + self.ring
    }

    /// Paints it with its middle on the pixel nearest `c`, its shadow thrown `off` pixels right and down, `dark` dark.
    pub(super) fn draw<S: Surface + ?Sized>(&self, s: &mut S, c: (f64, f64), off: (f64, f64), dark: f64) {
        let (cx, cy) = (c.0.round() as i32, c.1.round() as i32);
        let far = self.reach();
        if dark > 0.0 {
            soft_disc(
                s,
                (f64::from(cx) + off.0, f64::from(cy) + off.1),
                far,
                if self.r > 24.0 { 7.0 } else { 4.0 },
                dark,
            );
        }
        // the sprite wears a rim of its own: its glass is this much smaller than it
        const RIM: f64 = 3.0;
        let want = self.r + RIM;
        let sprite = self.sprites.at(want.round().max(0.0) as u32);
        let mid = (sprite.w / 2) as i32;
        let k = (f64::from(mid) - RIM) / want.max(1.0);
        let k = if (k - 1.0).abs() < 0.5 / want.max(1.0) { 1.0 } else { k };
        let (line, n) = (self.line(), far.ceil() as i32 + 1);
        let at = |v: i32| (mid + (f64::from(v) * k).round() as i32).clamp(0, 2 * mid) as usize;
        let seen = |x: i32, y: i32| {
            let p = sprite.px(at(x), at(y));
            [p[0], p[1], p[2]].map(f64::from)
        };
        let clear = clear_glass(&seen, self.r);
        for y in -n..=n {
            for x in -n..=n {
                let d = dmath::hypot(f64::from(x), f64::from(y));
                if d > far {
                    continue;
                }
                let (px, py) = (cx + x, cy + y);
                let into = (d - self.r - line) / self.ring;
                let col = if d <= self.r + 0.3 {
                    let c = seen(x, y);
                    let beside = |(dx, dy): (i32, i32)| !clear(seen(x + dx, y + dy));
                    let edge =
                        clear(c) && d < self.r - 2.0 && [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().any(beside);
                    let c = if edge { mix(c, INK, OUTLINED) } else { c };
                    if self.out {
                        [(c[0] + c[1] + c[2]) / 3.0 * 0.62 + 20.0; 3]
                    } else {
                        c.map(|v| (v * self.bright).min(255.0))
                    }
                } else if into <= 0.0 || into > 1.0 {
                    INK
                } else if self.out {
                    [70.0, 66.0, 70.0]
                } else if into > 0.38 && into <= 0.66 {
                    self.ink.light
                } else {
                    self.ink.col.map(|v| v * self.ink.stripe(px, py))
                };
                s.mix(px, py, col, 1.0);
            }
        }
    }
}

/// How strong the line of ink is that a ball's instrument is drawn round with, so it is named at a glance: brass on
/// pale glass is gone at the size of a phone's thumbnail.
const OUTLINED: f64 = 0.6;

/// Tells the clear glass of a ball `r` pixels round, whose pixels `seen` gives from its middle, from the instrument in
/// it: all of the glass has one hue, the one found most round its rim, however light or dark it is.
fn clear_glass(seen: &dyn Fn(i32, i32) -> V3, r: f64) -> impl Fn(V3) -> bool {
    let share = |c: V3| c.map(|v| v / (c[0] + c[1] + c[2]).max(1.0));
    let round: Vec<V3> = (0..48)
        .map(|k| f64::from(k) / 48.0 * 2.0 * dmath::PI)
        .map(|w| {
            seen(
                (0.86 * r * dmath::cos(w)).round() as i32,
                (0.86 * r * dmath::sin(w)).round() as i32,
            )
        })
        .collect();
    let middle = |of: &dyn Fn(&V3) -> f64| {
        let mut all: Vec<f64> = round.iter().map(of).collect();
        all.sort_by(f64::total_cmp);
        all[all.len() / 2]
    };
    let hue = [0, 1, 2].map(|k| middle(&|c| share(*c)[k]));
    let bright = middle(&|c| c[0] + c[1] + c[2]);
    move |c: V3| {
        let off = share(c).iter().zip(hue).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        // (the glint on the glass is white)
        c.iter().all(|&v| v > 235.0) || (off <= 0.03 && c[0] + c[1] + c[2] > 0.5 * bright)
    }
}

/// A ball of the side `side` over a finished picture as the page draws its balls ([`glass::paint`]): its middle and its
/// radius `on`, `drink` in it, at the time `t`.
pub(super) fn page_glass<S: Surface + ?Sized>(
    s: &mut S,
    pic: &BarPicture,
    side: Side,
    on: ((f64, f64), f64),
    drink: Drink,
    t: f64,
) {
    // painted on nothing, so that what it covers can be told from what it does not
    const NOTHING: f32 = -1.0;
    let (at, r) = on;
    let n = (2.0 * r).ceil() as usize + 8;
    let corner = [at.0, at.1].map(|v| (v - n as f64 / 2.0).floor());
    let mut on = Img::<f32>::new(n, n, 3);
    on.data.fill(NOTHING);
    glass::paint(
        &mut on,
        &glass::Glass {
            at: (at.0 - corner[0], at.1 - corner[1]),
            r,
            col: glass::worn_colour(pic.art.colors[side.index()].map(f64::from)),
            instrument: &pic.scene.instruments[side.index()],
            drink,
            way: 0.0,
            along: 1.0,
            across: 1.0,
            turn: 0.0,
            size: 1.0,
            white: 0.0,
            cracks: &[],
            faded: 0.0,
            frozen: 0.0,
            gold: 0.0,
            room: 1.0,
            t,
        },
    );
    let (pixels, _) = on.data.as_chunks::<3>();
    for (i, px) in pixels.iter().enumerate().filter(|(_, px)| px[0] != NOTHING) {
        let (x, y) = (corner[0] as i32 + (i % n) as i32, corner[1] as i32 + (i / n) as i32);
        s.mix(x, y, px.map(f64::from), 1.0);
    }
}

/// A round shadow of the radius `r` at `c`, its edge `soft` pixels wide, `a` dark.
pub(super) fn soft_disc<S: Surface + ?Sized>(s: &mut S, c: (f64, f64), r: f64, soft: f64, a: f64) {
    let n = r + soft;
    for y in (c.1 - n).floor() as i32..=(c.1 + n).ceil() as i32 {
        for x in (c.0 - n).floor() as i32..=(c.0 + n).ceil() as i32 {
            let d = dmath::hypot(f64::from(x) - c.0, f64::from(y) - c.1);
            let u = ((n - d) / (2.0 * soft)).clamp(0.0, 1.0);
            let k = u * u * (3.0 - 2.0 * u);
            if k > 0.0 {
                s.mix(x, y, SHADE, a * k);
            }
        }
    }
}

/// Drops of the colour `col` in their own ink flung round `c`, `n` of them, most about `r` pixels off it and up to
/// `big` pixels round, `dice` their own places.
pub(super) fn drops<S: Surface + ?Sized>(s: &mut S, c: (f64, f64), col: V3, (r, big): (f64, f64), n: u64, dice: u64) {
    for i in 0..n {
        let roll = |k: u64| px::rnd(dice, 3 * i + k);
        let (way, off, size) = (roll(0) * 2.0 * dmath::PI, roll(1), roll(2));
        let (q, size) = (r * (0.75 + 0.7 * off), 1.2 + size * size * big);
        let at = (c.0 + q * dmath::cos(way), c.1 + q * dmath::sin(way));
        for (r, col) in [(size + 1.0, INK), (size, col)] {
            let (m, n) = disc(r);
            over(s, &m, (at.0.round() as i32 - n, at.1.round() as i32 - n), col, 1.0);
        }
    }
}
