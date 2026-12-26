//! The desk's drawing kit, shared by all four moves: paperclips drawn from their centre line, paper sheets laid on any
//! four corners, ink, dust and words. Everything here draws straight over the picture: what lies in front of what is
//! the painter's order ([`super::look`]).
//!
//! A paperclip is never a picture that is turned: at every heading it is drawn again from its wire ([`Clip`]), so its
//! light stays at the top left and its wire three pixels thick.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;
pub(super) use vfx::rnd;

/// A place on the picture, in pixels; one in the ring frame.
pub(super) type P2 = (f64, f64);
pub(super) type W2 = [f64; 2];

pub(super) const INK: V3 = [18.0, 16.0, 28.0];
pub(super) const WHITE: V3 = [255.0, 255.0, 255.0];
/// Steel, lit from the top left: light, wire, shade, dark.
pub(super) const STEEL: [V3; 4] = [
    [252.0, 253.0, 255.0],
    [214.0, 222.0, 236.0],
    [150.0, 160.0, 182.0],
    [84.0, 90.0, 116.0],
];
/// The red paperclip, the same way.
pub(super) const RED: [V3; 4] = [
    [255.0, 190.0, 180.0],
    [236.0, 60.0, 66.0],
    [180.0, 28.0, 48.0],
    [110.0, 16.0, 40.0],
];
/// Paper, its shade, and its blue rule.
pub(super) const PAPER: V3 = [214.0, 206.0, 186.0];
pub(super) const PAPER_LIGHT: V3 = [246.0, 241.0, 226.0];
pub(super) const PAPER_SHADE: V3 = [168.0, 158.0, 144.0];
pub(super) const RULE: V3 = [108.0, 140.0, 206.0];
/// Stamp ink.
pub(super) const STAMP: V3 = [214.0, 30.0, 52.0];

pub(super) fn mix(a: V3, b: V3, u: f64) -> V3 {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * u)
}

pub(super) fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

pub(super) fn lerp2(a: W2, b: W2, u: f64) -> W2 {
    [lerp(a[0], b[0], u), lerp(a[1], b[1], u)]
}

pub(super) fn lerp_p(a: P2, b: P2, u: f64) -> P2 {
    (lerp(a.0, b.0, u), lerp(a.1, b.1, u))
}

/// Smoothly from 0 at `a` to 1 at `b`.
pub(super) fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

pub(super) fn dirv(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

pub(super) fn dist(a: P2, b: P2) -> f64 {
    dmath::hypot(b.0 - a.0, b.1 - a.1)
}

/// The ring-frame point `q` at height `h` on the picture.
pub(super) fn px(cam: &Cam, q: W2, h: f64) -> P2 {
    vfx::at(cam, q[0], q[1], h).s
}

/// Pixels a unit there.
pub(super) fn ppu(cam: &Cam, q: W2, h: f64) -> f64 {
    vfx::at(cam, q[0], q[1], h).ppu
}

// ------------------------------------------------------------------ pixels

/// One pixel towards `col`.
pub(super) fn put(arr: &mut Img<f32>, x: i64, y: i64, col: V3, a: f64) {
    if a <= 0.0 || x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
        return;
    }
    let i = (y as usize * W + x as usize) * 3;
    for (d, &c) in arr.data[i..i + 3].iter_mut().zip(&col) {
        *d = (f64::from(*d) * (1.0 - a) + c * a) as f32;
    }
}

/// One pixel darker, to `k` of what it is.
fn dim(arr: &mut Img<f32>, x: i64, y: i64, k: f64) {
    if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
        return;
    }
    let i = (y as usize * W + x as usize) * 3;
    for d in &mut arr.data[i..i + 3] {
        *d = (f64::from(*d) * k) as f32;
    }
}

/// A filled oval.
pub(super) fn oval(arr: &mut Img<f32>, c: P2, rx: f64, ry: f64, col: V3, a: f64) {
    if rx <= 0.0 || ry <= 0.0 {
        return;
    }
    for y in (c.1 - ry).floor() as i64..=(c.1 + ry).ceil() as i64 {
        for x in (c.0 - rx).floor() as i64..=(c.0 + rx).ceil() as i64 {
            let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
            if dx * dx + dy * dy <= 1.0 {
                put(arr, x, y, col, a);
            }
        }
    }
}

/// A soft dark oval: a shadow, `k` dark at its middle.
pub(super) fn shadow(arr: &mut Img<f32>, c: P2, rx: f64, ry: f64, k: f64) {
    for y in (c.1 - ry).floor() as i64..=(c.1 + ry).ceil() as i64 {
        for x in (c.0 - rx).floor() as i64..=(c.0 + rx).ceil() as i64 {
            let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
            let d = dx * dx + dy * dy;
            if d <= 1.0 {
                // two steps, like the ring's own shadows
                dim(arr, x, y, 1.0 - if d < 0.55 { k } else { 0.6 * k });
            }
        }
    }
}

/// A line `w` pixels thick.
pub(super) fn line(arr: &mut Img<f32>, p: P2, q: P2, w: f64, col: V3, a: f64) {
    let hw = w / 2.0;
    let (x0, x1) = (p.0.min(q.0) - hw - 1.0, p.0.max(q.0) + hw + 1.0);
    let (y0, y1) = (p.1.min(q.1) - hw - 1.0, p.1.max(q.1) + hw + 1.0);
    if !(x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite()) {
        return;
    }
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let l2 = (dx * dx + dy * dy).max(1e-9);
    for y in y0.max(0.0) as i64..=(y1.min(H as f64) as i64) {
        for x in x0.max(0.0) as i64..=(x1.min(W as f64) as i64) {
            let (cx, cy) = (x as f64 + 0.5 - p.0, y as f64 + 0.5 - p.1);
            let u = ((cx * dx + cy * dy) / l2).clamp(0.0, 1.0);
            let (ex, ey) = (cx - dx * u, cy - dy * u);
            if ex * ex + ey * ey <= hw * hw {
                put(arr, x, y, col, a);
            }
        }
    }
}

/// A filled polygon.
pub(super) fn fill(arr: &mut Img<f32>, pts: &[P2], col: V3, a: f64) {
    spans(pts, |x, y| put(arr, x, y, col, a));
}

/// Every pixel inside a polygon.
pub(super) fn spans(pts: &[P2], mut each: impl FnMut(i64, i64)) {
    if pts.len() < 3 || pts.iter().any(|p| !p.0.is_finite() || !p.1.is_finite()) {
        return;
    }
    let ya = pts.iter().map(|p| p.1).fold(f64::MAX, f64::min).floor().max(0.0) as i64;
    let yb = (pts.iter().map(|p| p.1).fold(f64::MIN, f64::max).ceil() as i64).min(H as i64 - 1);
    for y in ya..=yb {
        let yc = y as f64 + 0.5;
        let mut xs: Vec<f64> = Vec::new();
        for j in 0..pts.len() {
            let (p, q) = (pts[j], pts[(j + 1) % pts.len()]);
            if (p.1 <= yc) != (q.1 <= yc) {
                xs.push(p.0 + (q.0 - p.0) * (yc - p.1) / (q.1 - p.1));
            }
        }
        xs.sort_by(f64::total_cmp);
        for w in xs.as_chunks::<2>().0 {
            let xa = (w[0] - 0.5).ceil().max(0.0) as i64;
            let xb = ((w[1] - 0.5).floor() as i64).min(W as i64 - 1);
            for x in xa..=xb {
                each(x, y);
            }
        }
    }
}

/// A closed line round a polygon.
pub(super) fn edge(arr: &mut Img<f32>, pts: &[P2], w: f64, col: V3, a: f64) {
    for j in 0..pts.len() {
        line(arr, pts[j], pts[(j + 1) % pts.len()], w, col, a);
    }
}

// ------------------------------------------------------------------ paperclips

/// A paperclip on the picture: its middle, which way it points (radians, on the picture), how long and how wide it is
/// in pixels, a red one, its other side up, and with all four runs of wire (a lone one) or three (in the chain, where
/// the holes must stay open).
#[derive(Clone, Copy, Debug)]
pub(super) struct Clip {
    pub(super) c: P2,
    pub(super) th: f64,
    pub(super) len: f64,
    pub(super) wide: f64,
    pub(super) red: bool,
    pub(super) mirror: bool,
    pub(super) four: bool,
    /// Half its wire's thickness.
    pub(super) wire: f64,
    /// How see-through it is, and how white it flashes.
    pub(super) a: f64,
    pub(super) flash: f64,
}

/// A lone paperclip's length and width in pixels, and the chain's.
pub(super) const CLIP_LEN: f64 = 40.0;
pub(super) const CLIP_WIDE: f64 = 19.0;

impl Clip {
    pub(super) fn new(c: P2, th: f64, red: bool) -> Clip {
        Clip {
            c,
            th,
            len: CLIP_LEN,
            wide: CLIP_WIDE,
            red,
            mirror: false,
            four: true,
            wire: 1.5,
            a: 1.0,
            flash: 0.0,
        }
    }

    /// Its wire's centre line, in its own frame (along x, its bite at the left).
    fn wire_line(&self) -> Vec<P2> {
        let x = self.len / 2.0 - self.wire;
        let a = self.wide / 2.0 - self.wire;
        let mut pts: Vec<P2> = Vec::with_capacity(40);
        let mut arc = |c: P2, r: f64, from: f64, to: f64| {
            for i in 0..=9 {
                let g = from + (to - from) * f64::from(i) / 9.0;
                pts.push((c.0 + r * dmath::cos(g), c.1 + r * dmath::sin(g)));
            }
        };
        let h = PI / 2.0;
        // the big bend at the bite's end: from the outer run's end, round, to the other side
        let b = if self.four { a * 0.52 } else { a * 0.05 };
        let r2 = (a + b) / 2.0;
        arc((0.42 * x, a), 0.01, 0.0, 0.0);
        arc((-x + a, 0.0), a, h, 3.0 * h);
        // the bend at the far end, back inside
        arc((x - r2, (b - a) / 2.0), r2, -h, h);
        if self.four {
            // the small bend inside, and the last run
            let c = a * 0.42;
            let r3 = (b + c) / 2.0;
            arc((-x + 3.2 * self.wire + r3, (b - c) / 2.0), r3, h, 3.0 * h);
            pts.push((x - r2 - 0.5, -c));
        } else {
            pts.push((-0.5 * x, b));
        }
        if self.mirror {
            for p in &mut pts {
                p.1 = -p.1;
            }
        }
        pts
    }

    /// Draws `each` pixel near its wire: how far from the wire's middle, and which way from it on the picture.
    fn near(&self, reach: f64, mut each: impl FnMut(i64, i64, f64, P2)) {
        let th = (self.th / TAU * 64.0).round() * TAU / 64.0;
        let (co, si) = (dmath::cos(th), dmath::sin(th));
        let c = (self.c.0.round(), self.c.1.round());
        let pts = self.wire_line();
        let r = 0.5 * dmath::hypot(self.len, self.wide) + reach + 1.0;
        for y in (c.1 - r).floor() as i64..=(c.1 + r).ceil() as i64 {
            for x in (c.0 - r).floor() as i64..=(c.0 + r).ceil() as i64 {
                let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                let q = (dx * co + dy * si, -dx * si + dy * co);
                if q.0.abs() > self.len / 2.0 + reach || q.1.abs() > self.wide / 2.0 + reach {
                    continue;
                }
                let mut best = (f64::MAX, (0.0, 0.0));
                for w in pts.windows(2) {
                    let (ux, uy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
                    let l2 = ux * ux + uy * uy;
                    if l2 < 1e-9 {
                        continue;
                    }
                    let u = (((q.0 - w[0].0) * ux + (q.1 - w[0].1) * uy) / l2).clamp(0.0, 1.0);
                    let e = (q.0 - w[0].0 - ux * u, q.1 - w[0].1 - uy * u);
                    let d = e.0 * e.0 + e.1 * e.1;
                    if d < best.0 {
                        best = (d, e);
                    }
                }
                let d = best.0.sqrt();
                if d <= reach {
                    let e = best.1;
                    each(x, y, d, (e.0 * co - e.1 * si, e.0 * si + e.1 * co));
                }
            }
        }
    }

    /// Its shadow on what lies `drop` pixels under it.
    pub(super) fn shadow(&self, arr: &mut Img<f32>, drop: f64) {
        let mut s = *self;
        s.c = (self.c.0 + 1.0 + 0.4 * (drop - 3.0).max(0.0), self.c.1 + drop);
        let k = 1.0 - 0.45 * self.a;
        s.near(self.wire + 0.3, |x, y, _, _| dim(arr, x, y, k));
    }

    /// The clip.
    pub(super) fn draw(&self, arr: &mut Img<f32>) {
        let tones = if self.red { RED } else { STEEL };
        let (w, a, flash) = (self.wire, self.a, self.flash);
        self.near(w + 1.05, |x, y, d, e| {
            if d > w {
                put(arr, x, y, mix(INK, WHITE, 0.6 * flash), a);
                return;
            }
            let s = -(0.5 * e.0 + 0.866 * e.1) / w;
            let tone = if s > 0.3 {
                tones[0]
            } else if s > -0.3 {
                tones[1]
            } else if s > -0.75 {
                tones[2]
            } else {
                tones[3]
            };
            put(arr, x, y, mix(tone, WHITE, flash), a);
        });
    }
}

// ------------------------------------------------------------------ sheets: pictures laid on four corners

/// A small picture with see-through pixels, to be laid on any four corners.
#[derive(Clone, Debug)]
pub(super) struct Sheet {
    w: usize,
    h: usize,
    px: Vec<(V3, f64)>,
}

impl Sheet {
    pub(super) fn new(w: usize, h: usize, col: V3, a: f64) -> Sheet {
        Sheet {
            w,
            h,
            px: vec![(col, a); w * h],
        }
    }

    pub(super) fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }

    pub(super) fn set(&mut self, x: i64, y: i64, col: V3, a: f64) {
        if x >= 0 && y >= 0 && x < self.w as i64 && y < self.h as i64 {
            self.px[y as usize * self.w + x as usize] = (col, a);
        }
    }

    pub(super) fn get(&self, x: i64, y: i64) -> (V3, f64) {
        if x >= 0 && y >= 0 && x < self.w as i64 && y < self.h as i64 {
            self.px[y as usize * self.w + x as usize]
        } else {
            (INK, 0.0)
        }
    }

    pub(super) fn rect(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, col: V3, a: f64) {
        for y in y0..y1 {
            for x in x0..x1 {
                self.set(x, y, col, a);
            }
        }
    }

    /// The outline of a box, `t` thick.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn frame(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, t: i64, col: V3, a: f64) {
        self.rect(x0, y0, x1, y0 + t, col, a);
        self.rect(x0, y1 - t, x1, y1, col, a);
        self.rect(x0, y0, x0 + t, y1, col, a);
        self.rect(x1 - t, y0, x1, y1, col, a);
    }

    /// Text with its top left corner at `x`, `y`, `sc` pixels a font pixel; how wide it came out.
    pub(super) fn text(&mut self, s: &str, x: i64, y: i64, sc: i64, col: V3, a: f64) -> i64 {
        for (i, ch) in s.chars().enumerate() {
            let Some(g) = letter(ch, sc > 1) else { continue };
            for (gy, row) in g.iter().enumerate() {
                for (gx, &on) in row.iter().enumerate() {
                    if on {
                        let (qx, qy) = (x + (i as i64 * 6 + gx as i64) * sc, y + gy as i64 * sc);
                        self.rect(qx, qy, qx + sc, qy + sc, col, a);
                    }
                }
            }
        }
        text_w(s, sc)
    }

    /// The same, in the middle of the sheet's width.
    pub(super) fn text_mid(&mut self, s: &str, y: i64, sc: i64, col: V3, a: f64) {
        self.text(s, (self.w as i64 - text_w(s, sc)) / 2, y, sc, col, a);
    }

    /// Worn, like a print from a stamp: some of its pixels stay dry. `k`: how many.
    pub(super) fn wear(&mut self, seed: u64, k: f64) {
        for (i, p) in self.px.iter_mut().enumerate() {
            // blotches of a few pixels, not single ones
            let (x, y) = ((i % self.w) as u64 / 2, (i / self.w) as u64 / 2);
            if rnd(seed * 977 + x * 31 + y * 1013, 5) < k {
                p.1 *= 0.35;
            }
        }
    }

    /// The sheet on the four corners (top left, top right, bottom right, bottom left), `a` see-through.
    pub(super) fn lay(&self, arr: &mut Img<f32>, q: [P2; 4], a: f64) {
        let (w, h) = (self.w as f64, self.h as f64);
        spans(&q, |x, y| {
            let (u, v) = inverse(q, (x as f64 + 0.5, y as f64 + 0.5));
            let (sx, sy) = (
                (u * w).clamp(0.0, w - 1.0) as usize,
                (v * h).clamp(0.0, h - 1.0) as usize,
            );
            let (col, pa) = self.px[sy * self.w + sx];
            put(arr, x, y, col, pa * a);
        });
    }

    /// The sheet as it is, its middle at `c`, `k` times its size, turned by `th`.
    pub(super) fn draw(&self, arr: &mut Img<f32>, c: P2, k: P2, th: f64, a: f64) {
        self.lay(arr, corners(c, self.w as f64 * k.0, self.h as f64 * k.1, th), a);
    }
}

impl Sheet {
    /// The sheet as it is, its middle at `c`, leaning by `slope` pixels down a pixel across: its columns slide, so small
    /// letters stay whole.
    pub(super) fn lean(&self, arr: &mut Img<f32>, c: P2, slope: f64, a: f64) {
        let (x0, y0) = (
            c.0.round() as i64 - self.w as i64 / 2,
            c.1.round() as i64 - self.h as i64 / 2,
        );
        for y in 0..self.h {
            for x in 0..self.w {
                let (col, pa) = self.px[y * self.w + x];
                let d = (slope * (x as f64 - self.w as f64 / 2.0)).round() as i64;
                put(arr, x0 + x as i64, y0 + y as i64 + d, col, pa * a);
            }
        }
    }
}

/// How wide a text is.
pub(super) fn text_w(s: &str, sc: i64) -> i64 {
    6 * sc * s.chars().count() as i64 - sc
}

/// The corners of a box `w` by `h` round `c`, turned by `th`.
pub(super) fn corners(c: P2, w: f64, h: f64, th: f64) -> [P2; 4] {
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(a, b)| {
        let (x, y) = (a * w, b * h);
        (c.0 + x * co - y * si, c.1 + x * si + y * co)
    })
}

/// Where `p` is on the sheet laid on `q`: across and down, 0 to 1 (the bilinear map turned round by a few steps).
fn inverse(q: [P2; 4], p: P2) -> P2 {
    let (mut u, mut v) = (0.5, 0.5);
    for _ in 0..4 {
        let top = lerp_p(q[0], q[1], u);
        let bot = lerp_p(q[3], q[2], u);
        let at = lerp_p(top, bot, v);
        let du = (
            lerp(q[1].0 - q[0].0, q[2].0 - q[3].0, v),
            lerp(q[1].1 - q[0].1, q[2].1 - q[3].1, v),
        );
        let dv = (bot.0 - top.0, bot.1 - top.1);
        let det = du.0 * dv.1 - du.1 * dv.0;
        if det.abs() < 1e-9 {
            break;
        }
        let e = (p.0 - at.0, p.1 - at.1);
        u += (e.0 * dv.1 - e.1 * dv.0) / det;
        v += (du.0 * e.1 - du.1 * e.0) / det;
    }
    (u.clamp(0.0, 0.9999), v.clamp(0.0, 0.9999))
}

// ------------------------------------------------------------------ words, sparks, dust

/// The font's letter, but a D with feet (the font's own reads as an O once it is drawn big with an edge round it), and
/// the small o of No., which it has not got.
fn letter(ch: char, big: bool) -> Option<[[bool; 5]; 7]> {
    if ch == 'o' {
        let bar = [false, true, true, true, false];
        let side = [true, false, false, false, true];
        return Some([[false; 5], [false; 5], bar, side, side, side, bar]);
    }
    if ch == 'D' && big {
        let bar = [true, true, true, true, false];
        let side = [false, true, false, false, true];
        return Some([bar, side, side, side, side, side, bar]);
    }
    font::glyph(ch)
}

/// A word in solid letters: `col` with a dark edge and a pale one round that, its middle at `c`, `sc` pixels a font
/// pixel, turned by `th`, `k` times its size, all of it kept on the picture.
#[allow(clippy::too_many_arguments)]
pub(super) fn word(arr: &mut Img<f32>, s: &str, c: P2, sc: i64, th: f64, k: f64, col: [V3; 2], a: f64) {
    if a <= 0.01 {
        return;
    }
    let e = 2 + sc / 2;
    let (w, h) = (text_w(s, sc) + 2 * e, 7 * sc + 2 * e);
    let mut sh = Sheet::new(w as usize, h as usize, INK, 0.0);
    let cells: Vec<(i64, i64, usize)> = s
        .chars()
        .enumerate()
        .flat_map(|(i, ch)| {
            let g = letter(ch, true);
            (0..7usize).flat_map(move |gy| {
                (0..5usize).filter_map(move |gx| {
                    g.filter(|g| g[gy][gx])
                        .map(|_| (e + (i as i64 * 6 + gx as i64) * sc, e + gy as i64 * sc, gy))
                })
            })
        })
        .collect();
    for &(x, y, _) in &cells {
        sh.rect(x - e, y - e, x + sc + e, y + sc + e, PAPER_LIGHT, 1.0);
    }
    for &(x, y, _) in &cells {
        sh.rect(x - e + 1, y - e + 1, x + sc + e - 1, y + sc + e - 1, INK, 1.0);
    }
    for &(x, y, row) in &cells {
        sh.rect(x, y, x + sc, y + sc, if row < 3 { col[0] } else { col[1] }, 1.0);
    }
    let (hw, hh) = (0.5 * k * w as f64 + 3.0, 0.5 * k * h as f64 + 3.0);
    let c = (
        c.0.clamp(hw.min(W as f64 / 2.0), (W as f64 - hw).max(W as f64 / 2.0)),
        c.1.clamp(hh, H as f64 - hh),
    );
    sh.draw(arr, c, (k, k), th, a);
}

/// The first of the places for a word (`half` its width and height, halved) that is on the picture and clear of the
/// `balls` (their middles, now and later); else the one they cover least.
pub(super) fn clear_spot(spots: &[P2], half: P2, balls: &[P2]) -> P2 {
    let on = |q: &P2| q.0 - half.0 >= 0.0 && q.0 + half.0 <= W as f64;
    let room = |q: &P2| {
        balls
            .iter()
            .map(|b| ((q.0 - b.0).abs() - half.0).max((q.1 - b.1).abs() - half.1))
            .fold(f64::MAX, f64::min)
    };
    let mut best = spots[0];
    for q in spots.iter().filter(|q| on(q)) {
        if room(q) > 28.0 {
            return *q;
        }
        if !on(&best) || room(q) > room(&best) {
            best = *q;
        }
    }
    best
}

/// Lays the pixels of `was` back inside the four corners `q`: what covers the floor there covers what was drawn on it.
pub(super) fn lay_back(arr: &mut Img<f32>, was: &Img<f32>, q: &[P2; 4]) {
    let lo = |v: f64| v.floor().max(0.0) as usize;
    let (x0, x1) = q.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
    let (y0, y1) = q.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
    for y in lo(y0)..(lo(y1) + 1).min(arr.h) {
        for x in lo(x0)..(lo(x1) + 1).min(arr.w) {
            let p = (x as f64 + 0.5, y as f64 + 0.5);
            let side = |i: usize| {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
            };
            let s: [f64; 4] = std::array::from_fn(side);
            if s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0) {
                let c = was.px(x, y);
                arr.px_mut(x, y).copy_from_slice(c);
            }
        }
    }
}

/// A clip that something spits out at `c`: it pings up in a high arc, turning over, `a` seconds after. `seed`: its way.
pub(super) fn spat(arr: &mut Img<f32>, c: P2, a: f64, seed: u64, red: bool) {
    const LIFE: f64 = 0.75;
    if !(0.0..LIFE).contains(&a) {
        return;
    }
    if a < 0.14 {
        star(arr, c, 5.0, 20.0, 6, a / 0.14, seed, [255.0, 240.0, 170.0]);
    }
    let (vx, vy) = (-40.0 - 130.0 * rnd(seed, 1), -300.0 - 110.0 * rnd(seed, 2));
    let at = |a: f64| (c.0 + vx * a, c.1 + vy * a + 390.0 * a * a);
    let q = at(a);
    line(arr, at((a - 0.06).max(0.0)), q, 1.8, WHITE, 0.6 * (1.0 - a / LIFE));
    let mut clip = Clip::new(q, 14.0 * a + rnd(seed, 3) * TAU, red);
    clip.a = 1.0 - ss(LIFE - 0.18, LIFE, a);
    clip.draw(arr);
}

/// A four-pointed glint, `r` pixels from its middle to a long point.
pub(super) fn glint(arr: &mut Img<f32>, c: P2, r: f64, a: f64) {
    let c = (c.0.round(), c.1.round());
    for i in -(r.ceil() as i64)..=r.ceil() as i64 {
        let u = 1.0 - (i.abs() as f64) / (r + 1.0);
        put(arr, c.0 as i64 + i, c.1 as i64, WHITE, a * u);
        put(arr, c.0 as i64, c.1 as i64 + i, WHITE, a * u);
        if i.abs() as f64 <= 0.45 * r {
            put(arr, c.0 as i64 + i, c.1 as i64 + 1, WHITE, 0.7 * a * u);
            put(arr, c.0 as i64 + i, c.1 as i64 - 1, WHITE, 0.7 * a * u);
            put(arr, c.0 as i64 + 1, c.1 as i64 + i, WHITE, 0.7 * a * u);
            put(arr, c.0 as i64 - 1, c.1 as i64 + i, WHITE, 0.7 * a * u);
        }
    }
}

/// An impact's star: `n` wedges round `c`, from `r0` to `r1` pixels, in `col` with a dark edge, thinner as `u` goes from
/// 0 to 1.
#[allow(clippy::too_many_arguments)]
pub(super) fn star(arr: &mut Img<f32>, c: P2, r0: f64, r1: f64, n: usize, u: f64, seed: u64, col: V3) {
    let out = lerp(r0, r1, 1.0 - (1.0 - u) * (1.0 - u));
    let inn = lerp(r0 * 0.6, r1 * 0.9, u * u);
    let half = 0.16 * (1.0 - u) + 0.02;
    for i in 0..n {
        let g = (i as f64 + 0.6 * rnd(seed + i as u64, 2)) / n as f64 * TAU;
        let far = out * (0.72 + 0.5 * rnd(seed + i as u64, 3));
        let p = |r: f64, a: f64| (c.0 + r * dmath::cos(a), c.1 + 0.8 * r * dmath::sin(a));
        let tri = [p(inn, g - half), p(far, g), p(inn, g + half)];
        edge(arr, &tri, 2.0, INK, 0.75);
        fill(arr, &tri, col, 1.0);
    }
}

/// A puff of dust: a pale disc with a darker foot, `r` pixels, paler as it goes.
pub(super) fn puff(arr: &mut Img<f32>, c: P2, r: f64, a: f64) {
    if r < 0.8 || a <= 0.02 {
        return;
    }
    oval(arr, c, r + 1.0, r + 1.0, [96.0, 88.0, 112.0], 0.45 * a);
    oval(arr, c, r, r, [196.0, 188.0, 204.0], 0.9 * a);
    oval(
        arr,
        (c.0 - 0.25 * r, c.1 - 0.3 * r),
        0.62 * r,
        0.6 * r,
        [240.0, 235.0, 242.0],
        0.9 * a,
    );
}

/// A ring of dust thrown out from `at` on the floor, `age` seconds ago: `n` puffs, `reach` units far, for `life`
/// seconds.
#[allow(clippy::too_many_arguments)]
pub(super) fn dust_ring(arr: &mut Img<f32>, cam: &Cam, at: W2, age: f64, life: f64, n: usize, reach: f64, seed: u64) {
    if !(0.0..life).contains(&age) {
        return;
    }
    let u = age / life;
    let go = 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u);
    let mut puffs: Vec<(P2, f64)> = (0..n)
        .map(|i| {
            let s = seed + 7 * i as u64;
            let g = (i as f64 + 0.7 * rnd(s, 1)) / n as f64 * TAU;
            let far = (0.35 + 0.65 * go) * reach * (0.7 + 0.5 * rnd(s, 2));
            let d = dirv(g);
            let h = 0.12 + 0.5 * go * rnd(s, 3);
            let c = px(cam, [at[0] + d[0] * far, at[1] + d[1] * far], h);
            (c, (3.5 + 3.5 * rnd(s, 4)) * (1.0 - u * u))
        })
        .collect();
    puffs.sort_by(|a, b| a.0.1.total_cmp(&b.0.1));
    for (c, r) in puffs {
        puff(arr, c, r, 1.0 - u * u * u);
    }
}
