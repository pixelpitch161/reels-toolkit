//! The drawing board of the ballerina and of everything on its stage: hard pixels, no blending. A thing is cut out as a
//! [`Cut`] (tubes, ovals, polygons in one shape), and laid on a [`Lay`] with a dark line round it, a shade along its lower
//! right side and a light edge along its upper left ([`Tone`]). The finished layer goes on the frame in one go.

use bf_core::dmath::{self, TAU};
use bf_picture::bold::px::Surface;
use bf_picture::config::{H, W};
use bf_picture::raster::Frame;

/// A place on the picture, in pixels.
pub(in super::super) type P2 = (f64, f64);
pub(in super::super) type Rgb = [u8; 3];

pub(in super::super) const INK: Rgb = [18, 14, 34];

/// How a part is coloured: itself, its shade (`n` pixels wide), its light edge, its dark outline (pixels).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Tone {
    pub col: Rgb,
    pub shade: Option<Rgb>,
    pub light: Option<Rgb>,
    pub n: i32,
    pub ink: i32,
}

impl Tone {
    /// One flat colour, with its outline.
    pub const fn flat(col: Rgb) -> Tone {
        Tone {
            col,
            shade: None,
            light: None,
            n: 2,
            ink: 1,
        }
    }

    pub const fn new(col: Rgb, shade: Rgb) -> Tone {
        Tone {
            shade: Some(shade),
            ..Tone::flat(col)
        }
    }

    pub const fn lit(self, light: Rgb) -> Tone {
        Tone {
            light: Some(light),
            ..self
        }
    }

    /// Without an outline: a pattern on something that has one.
    pub const fn bare(self) -> Tone {
        Tone { ink: 0, ..self }
    }

    pub const fn deep(self, n: i32) -> Tone {
        Tone { n, ..self }
    }
}

/// From a thing's own coordinates (x to the right, y down, in pixels) to the picture: `k` times as big, mirrored with `f` -1,
/// turned by `a` radians (clockwise on the picture), its origin at `c`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Board {
    pub c: P2,
    pub k: f64,
    pub f: f64,
    cos: f64,
    sin: f64,
}

impl Board {
    pub fn new(c: P2, k: f64, a: f64, mirrored: bool) -> Board {
        Board {
            c,
            k,
            f: if mirrored { -1.0 } else { 1.0 },
            cos: dmath::cos(a),
            sin: dmath::sin(a),
        }
    }

    pub fn at(&self, p: P2) -> P2 {
        let (x, y) = (p.0 * self.k * self.f, p.1 * self.k);
        (
            self.c.0 + x * self.cos - y * self.sin,
            self.c.1 + x * self.sin + y * self.cos,
        )
    }

    /// The point of the picture in the thing's own coordinates.
    pub fn back(&self, p: P2) -> P2 {
        let (x, y) = (p.0 - self.c.0, p.1 - self.c.1);
        let k = self.k.max(1e-6);
        (
            (x * self.cos + y * self.sin) / k * self.f,
            (-x * self.sin + y * self.cos) / k,
        )
    }

    /// The same board with its origin at its own point `p`, turned further by `a`, `k` times as big.
    pub fn onto(&self, p: P2, a: f64, k: f64) -> Board {
        let turn = dmath::atan2(self.sin, self.cos) + a * self.f;
        Board {
            f: self.f,
            ..Board::new(self.at(p), self.k * k, turn, false)
        }
    }
}

/// A shape on a window of the picture's pixels. It is built up from tubes, ovals and polygons in the coordinates of a
/// [`Board`].
#[derive(Clone, Debug)]
pub(in super::super) struct Cut {
    b: Board,
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    on: Vec<bool>,
}

/// No window is bigger than this round its middle, wherever a broken number may send a point.
const FAR: f64 = 900.0;

impl Cut {
    pub fn new(b: &Board) -> Cut {
        Cut {
            b: *b,
            x0: 0,
            y0: 0,
            w: 0,
            h: 0,
            on: Vec::new(),
        }
    }

    pub fn has(&self, x: i32, y: i32) -> bool {
        let (i, j) = (x - self.x0, y - self.y0);
        i >= 0 && j >= 0 && i < self.w && j < self.h && self.on[(j * self.w + i) as usize]
    }

    /// Makes room for the box from `a` to `b` (pixels), as far as it is anywhere near the picture.
    fn room(&mut self, a: P2, b: P2) {
        let lo = |v: f64| v.floor().max(-FAR) as i32 - 1;
        let hi = |v: f64, most: f64| v.ceil().min(most + FAR) as i32 + 1;
        let (mut xa, mut ya) = (lo(a.0), lo(a.1));
        let (mut xb, mut yb) = (hi(b.0, W as f64), hi(b.1, H as f64));
        if xb <= xa || yb <= ya {
            return;
        }
        if self.w > 0 {
            if xa >= self.x0 && ya >= self.y0 && xb < self.x0 + self.w && yb < self.y0 + self.h {
                return;
            }
            (xa, ya) = (xa.min(self.x0), ya.min(self.y0));
            (xb, yb) = (xb.max(self.x0 + self.w - 1), yb.max(self.y0 + self.h - 1));
        }
        let (w, h) = (xb - xa + 1, yb - ya + 1);
        let mut on = vec![false; (w * h) as usize];
        for j in 0..self.h {
            for i in 0..self.w {
                if self.on[(j * self.w + i) as usize] {
                    on[((j + self.y0 - ya) * w + i + self.x0 - xa) as usize] = true;
                }
            }
        }
        (self.x0, self.y0, self.w, self.h, self.on) = (xa, ya, w, h, on);
    }

    /// Sets every pixel of the box from `a` to `b` whose middle is `inside`.
    fn each(&mut self, a: P2, b: P2, inside: impl Fn(f64, f64) -> bool) {
        if ![a.0, a.1, b.0, b.1].iter().all(|v| v.is_finite()) {
            return;
        }
        self.room(a, b);
        let (ya, yb) = (
            (a.1.floor().max(-FAR) as i32).max(self.y0),
            (b.1.ceil() as i32).min(self.y0 + self.h - 1),
        );
        let (xa, xb) = (
            (a.0.floor().max(-FAR) as i32).max(self.x0),
            (b.0.ceil() as i32).min(self.x0 + self.w - 1),
        );
        for y in ya..=yb {
            for x in xa..=xb {
                if inside(f64::from(x) + 0.5, f64::from(y) + 0.5) {
                    self.on[((y - self.y0) * self.w + x - self.x0) as usize] = true;
                }
            }
        }
    }

    /// A rod with round ends, `wa` thick at `a` and `wb` at `b`.
    pub fn rod(&mut self, a: P2, b: P2, wa: f64, wb: f64) -> &mut Cut {
        let (a, b, k) = (self.b.at(a), self.b.at(b), self.b.k * 0.5);
        let (ra, rb) = ((wa * k).max(0.55), (wb * k).max(0.55));
        let m = ra.max(rb);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = dx * dx + dy * dy + 1e-9;
        self.each(
            (a.0.min(b.0) - m, a.1.min(b.1) - m),
            (a.0.max(b.0) + m, a.1.max(b.1) + m),
            |x, y| {
                let u = (((x - a.0) * dx + (y - a.1) * dy) / l2).clamp(0.0, 1.0);
                let (ex, ey) = (x - a.0 - u * dx, y - a.1 - u * dy);
                let r = ra + (rb - ra) * u;
                ex * ex + ey * ey <= r * r
            },
        );
        self
    }

    /// A tube through the points, with its thickness at each.
    pub fn tube(&mut self, p: &[(P2, f64)]) -> &mut Cut {
        for q in p.windows(2) {
            self.rod(q[0].0, q[1].0, q[0].1, q[1].1);
        }
        self
    }

    /// An oval with the half-axes `rx` and `ry`.
    pub fn oval(&mut self, c: P2, rx: f64, ry: f64) -> &mut Cut {
        let p: Vec<P2> = (0..36)
            .map(|i| {
                let a = f64::from(i) * TAU / 36.0;
                (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a))
            })
            .collect();
        self.poly(&p)
    }

    pub fn disc(&mut self, c: P2, r: f64) -> &mut Cut {
        self.rod(c, c, 2.0 * r, 2.0 * r)
    }

    /// A filled polygon.
    pub fn poly(&mut self, p: &[P2]) -> &mut Cut {
        if p.len() < 3 {
            return self;
        }
        let p: Vec<P2> = p.iter().map(|&q| self.b.at(q)).collect();
        let (mut a, mut b) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for q in &p {
            a = (a.0.min(q.0), a.1.min(q.1));
            b = (b.0.max(q.0), b.1.max(q.1));
        }
        self.each(a, b, |x, y| {
            let mut inside = false;
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
                    inside = !inside;
                }
            }
            inside
        });
        self
    }

    /// Keeps only what is on `other` too.
    pub fn within(&mut self, other: &Cut) -> &mut Cut {
        for j in 0..self.h {
            for i in 0..self.w {
                if !other.has(i + self.x0, j + self.y0) {
                    self.on[(j * self.w + i) as usize] = false;
                }
            }
        }
        self
    }

    fn every(&self, mut g: impl FnMut(i32, i32)) {
        for j in 0..self.h {
            for i in 0..self.w {
                if self.on[(j * self.w + i) as usize] {
                    g(i + self.x0, j + self.y0);
                }
            }
        }
    }
}

/// A layer as big as the picture, each pixel empty or a colour.
#[derive(Clone, Debug)]
pub(in super::super) struct Lay {
    px: Vec<Option<Rgb>>,
    /// The rows that hold anything.
    y0: i32,
    y1: i32,
}

impl Default for Lay {
    fn default() -> Lay {
        Lay::new()
    }
}

impl Lay {
    pub fn new() -> Lay {
        Lay {
            px: vec![None; W * H],
            y0: H as i32,
            y1: -1,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.y1 < self.y0
    }

    pub fn put(&mut self, x: i32, y: i32, col: Rgb) {
        if x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
            self.px[y as usize * W + x as usize] = Some(col);
            (self.y0, self.y1) = (self.y0.min(y), self.y1.max(y));
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        if x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
            self.px[y as usize * W + x as usize]
        } else {
            None
        }
    }

    /// Lays a cut shape on it: its outline, its colour, its shade, its light edge.
    pub fn part(&mut self, c: &Cut, t: Tone) {
        if t.ink > 0 {
            let n = t.ink;
            c.every(|x, y| {
                for (i, j) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (i, j))) {
                    if (i != 0 || j != 0) && !c.has(x + i, y + j) {
                        self.put(x + i, y + j, INK);
                    }
                }
            });
        }
        c.every(|x, y| {
            let col = match t {
                Tone { light: Some(l), .. } if !c.has(x - 1, y - 2) => l,
                Tone { shade: Some(s), n, .. } if !c.has(x + n, y + n) => s,
                _ => t.col,
            };
            self.put(x, y, col);
        });
    }

    /// Cuts a shape round the board `b` and lays it on.
    pub fn cut(&mut self, b: &Board, t: Tone, shape: impl FnOnce(&mut Cut)) -> Cut {
        let mut c = Cut::new(b);
        shape(&mut c);
        self.part(&c, t);
        c
    }

    /// The same, but only where `on` is: a pattern on a part.
    pub fn cut_on(&mut self, b: &Board, on: &Cut, t: Tone, shape: impl FnOnce(&mut Cut)) {
        let mut c = Cut::new(b);
        shape(&mut c);
        c.within(on);
        self.part(&c, t.bare());
    }

    /// Lays `over` on this one.
    pub fn lay(&mut self, over: &Lay) {
        over.each(|x, y, c| self.put(x, y, c));
    }

    /// Takes out every pixel that is not to `stay`.
    pub fn keep(&mut self, stay: impl Fn(i32, i32) -> bool) {
        for y in self.y0..=self.y1 {
            for x in 0..W as i32 {
                if !stay(x, y) {
                    self.px[y as usize * W + x as usize] = None;
                }
            }
        }
    }

    pub fn each(&self, mut g: impl FnMut(i32, i32, Rgb)) {
        for y in self.y0..=self.y1 {
            for x in 0..W as i32 {
                if let Some(c) = self.px[y as usize * W + x as usize] {
                    g(x, y, c);
                }
            }
        }
    }

    /// Lays it on the frame at camera depth `z`.
    pub fn on_frame(&self, fr: &mut Frame, z: f64) {
        self.each(|x, y, c| {
            fr.pil.px_mut(x as usize, y as usize)[..3].copy_from_slice(&c);
            fr.dep.px_mut(x as usize, y as usize)[0] = z as f32;
        });
    }

    /// Lays it on any picture, `a` of it (1 all).
    pub fn on<S: Surface + ?Sized>(&self, s: &mut S, a: f64) {
        self.each(|x, y, c| s.mix(x, y, c.map(f64::from), a));
    }
}

/// A soft bow from `a` to `b` by way of `m`, as `n` + 1 points.
pub(in super::super) fn bow(a: P2, m: P2, b: P2, n: usize) -> Vec<P2> {
    (0..=n)
        .map(|i| {
            let t = i as f64 / n.max(1) as f64;
            let (p, q, r) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            (p * a.0 + q * m.0 + r * b.0, p * a.1 + q * m.1 + r * b.1)
        })
        .collect()
}
