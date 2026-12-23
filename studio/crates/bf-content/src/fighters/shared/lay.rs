//! A layer to draw a fighter's things on: hard pixels, no blending. A thing is drawn on one first (legs, a boot, a goal, a card),
//! gets its dark edge and the thin light rim round that ([`Lay::ink`]), and is then laid on the frame in one go. The two edges are what
//! makes it stand on every arena's floor, white ice and black glass alike. (Made for the BASS DRUM's second form, shared with DRUMS'.)

use bf_core::dmath;
use bf_picture::bold::px::Surface;
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::raster::Frame;

/// A point on the screen, in pixels, and a colour, 0 to 255.
pub(crate) type P2 = (f64, f64);
pub(crate) type Rgb = [u8; 3];

pub(crate) const INK: Rgb = [22, 14, 30];
pub(crate) const WHITE: Rgb = [255, 253, 248];

/// A window of pixels, each empty or a colour; `x0`, `y0` is the frame pixel of its top left one.
#[derive(Clone, Debug)]
pub(crate) struct Lay {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    px: Vec<Option<Rgb>>,
}

/// The turned, scaled and mirrored drawing board of a thing: from its own coordinates (x ahead, y down, in pixels) to the screen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Board {
    c: P2,
    cos: f64,
    sin: f64,
    k: f64,
    /// 1, or -1 for a thing that faces left.
    f: f64,
}

impl Board {
    /// Round the screen point `c`, `k` times as big, turned by `deg` (clockwise on the screen), facing left with `flip`. (A flipped thing is turned the
    /// other way too: its picture in a mirror.)
    pub fn new(c: P2, k: f64, deg: f64, flip: bool) -> Board {
        let a = deg.to_radians();
        Board {
            c,
            cos: dmath::cos(a),
            sin: dmath::sin(a),
            k,
            f: if flip { -1.0 } else { 1.0 },
        }
    }

    pub fn at(&self, x: f64, y: f64) -> P2 {
        let (x, y) = (x * self.k, y * self.k);
        let (x, y) = (x * self.cos - y * self.sin, x * self.sin + y * self.cos);
        (self.c.0 + x * self.f, self.c.1 + y)
    }

    pub fn all(&self, p: &[P2]) -> Vec<P2> {
        p.iter().map(|q| self.at(q.0, q.1)).collect()
    }

    /// The way of a thing's own axis on the screen, in radians.
    pub fn turn(&self) -> f64 {
        dmath::atan2(self.sin, self.cos * self.f)
    }
}

impl Lay {
    /// An empty layer of half-width `rx` and half-height `ry` round `c`.
    pub fn round(c: P2, rx: f64, ry: f64) -> Lay {
        let safe = |v: f64| {
            if v.is_finite() {
                v.clamp(-4000.0, 4000.0)
            } else {
                -4000.0
            }
        };
        let (x0, y0) = ((safe(c.0) - rx).floor() as i32, (safe(c.1) - ry).floor() as i32);
        let (w, h) = ((2.0 * rx) as i32 + 2, (2.0 * ry) as i32 + 2);
        Lay {
            x0,
            y0,
            w,
            h,
            px: vec![None; (w * h) as usize],
        }
    }

    /// An empty layer as big as the frame.
    pub fn frame() -> Lay {
        Lay {
            x0: 0,
            y0: 0,
            w: W as i32,
            h: H as i32,
            px: vec![None; W * H],
        }
    }

    pub fn put(&mut self, x: i32, y: i32, col: Rgb) {
        let (i, j) = (x - self.x0, y - self.y0);
        if i >= 0 && j >= 0 && i < self.w && j < self.h {
            self.px[(j * self.w + i) as usize] = Some(col);
        }
    }

    fn wipe(&mut self, x: i32, y: i32) {
        let (i, j) = (x - self.x0, y - self.y0);
        if i >= 0 && j >= 0 && i < self.w && j < self.h {
            self.px[(j * self.w + i) as usize] = None;
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        let (i, j) = (x - self.x0, y - self.y0);
        if i >= 0 && j >= 0 && i < self.w && j < self.h {
            self.px[(j * self.w + i) as usize]
        } else {
            None
        }
    }

    /// The pixels (inclusive) of the box round `p`, grown by `m`, inside the layer.
    fn span(&self, p: &[P2], m: f64) -> (i32, i32, i32, i32) {
        let (mut a, mut b) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
        for q in p {
            a = (a.0.min(q.0), a.1.min(q.1));
            b = (b.0.max(q.0), b.1.max(q.1));
        }
        let lo = |v: f64, e: i32| ((v - m).floor().clamp(-1e6, 1e6) as i32).max(e);
        let hi = |v: f64, e: i32| ((v + m).ceil().clamp(-1e6, 1e6) as i32).min(e);
        (
            lo(a.0, self.x0),
            hi(b.0, self.x0 + self.w - 1),
            lo(a.1, self.y0),
            hi(b.1, self.y0 + self.h - 1),
        )
    }

    fn each_in(&mut self, p: &[P2], m: f64, col: Rgb, inside: impl Fn(f64, f64) -> bool) {
        let (xa, xb, ya, yb) = self.span(p, m);
        for y in ya..=yb {
            for x in xa..=xb {
                if inside(f64::from(x) + 0.5, f64::from(y) + 0.5) {
                    self.put(x, y, col);
                }
            }
        }
    }

    /// Fills the polygon `p`.
    pub fn poly(&mut self, p: &[P2], col: Rgb) {
        if p.len() < 3 {
            return;
        }
        self.each_in(p, 1.0, col, |x, y| in_poly(p, x, y));
    }

    /// An oval with half-axes `rx` and `ry`, turned by `a` radians.
    pub fn oval(&mut self, c: P2, rx: f64, ry: f64, a: f64, col: Rgb) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let (cs, sn) = (dmath::cos(a), dmath::sin(a));
        self.each_in(&[c], rx.max(ry) + 1.0, col, |x, y| {
            let (dx, dy) = (x - c.0, y - c.1);
            let (u, v) = ((dx * cs + dy * sn) / rx, (dy * cs - dx * sn) / ry);
            u * u + v * v <= 1.0
        });
    }

    pub fn disc(&mut self, c: P2, r: f64, col: Rgb) {
        self.oval(c, r, r, 0.0, col);
    }

    /// The band of an oval ring between the angles `a0` and `a1` (radians, clockwise from the right), `w` wide.
    #[allow(clippy::too_many_arguments)]
    pub fn arc(&mut self, c: P2, rx: f64, ry: f64, a0: f64, a1: f64, w: f64, col: Rgb) {
        let n = (((a1 - a0).abs() * rx.max(ry)) / 3.0).ceil().clamp(3.0, 60.0) as usize;
        let p: Vec<P2> = (0..=n)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f64 / n as f64;
                (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a))
            })
            .collect();
        self.line(&p, w, col);
    }

    /// A line through `p`, `w` wide, with round ends.
    pub fn line(&mut self, p: &[P2], w: f64, col: Rgb) {
        for q in p.windows(2) {
            self.rod(q[0], q[1], 0.5 * w, 0.5 * w, col);
        }
    }

    /// A rod from `a` to `b` with the radii `ra` and `rb` at its ends.
    pub fn rod(&mut self, a: P2, b: P2, ra: f64, rb: f64, col: Rgb) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = dx * dx + dy * dy + 1e-9;
        self.each_in(&[a, b], ra.max(rb) + 1.0, col, |x, y| {
            let u = (((x - a.0) * dx + (y - a.1) * dy) / l2).clamp(0.0, 1.0);
            let (ex, ey) = (x - a.0 - u * dx, y - a.1 - u * dy);
            let r = (ra + (rb - ra) * u).max(0.5);
            ex * ex + ey * ey <= r * r
        });
    }

    /// Keeps only what is inside the oval round `c`.
    pub fn only_in(&mut self, c: P2, rx: f64, ry: f64) {
        for y in self.y0..self.y0 + self.h {
            for x in self.x0..self.x0 + self.w {
                let (u, v) = ((f64::from(x) + 0.5 - c.0) / rx, (f64::from(y) + 0.5 - c.1) / ry);
                if u * u + v * v > 1.0 {
                    self.wipe(x, y);
                }
            }
        }
    }

    /// Keeps only the frame's pixels of which `keep` says so (x, y, its colour).
    pub fn only_where(&mut self, keep: impl Fn(usize, usize, Rgb) -> bool) {
        for j in 0..self.h {
            for i in 0..self.w {
                let (x, y) = (self.x0 + i, self.y0 + j);
                let q = &mut self.px[(j * self.w + i) as usize];
                let on = x >= 0 && y >= 0 && x < W as i32 && y < H as i32;
                if q.is_some_and(|c| !on || !keep(x as usize, y as usize, c)) {
                    *q = None;
                }
            }
        }
    }

    /// Takes out everything below the row `y`.
    pub fn above(&mut self, y: f64) {
        let y = y.round() as i32;
        for j in (y - self.y0).max(0)..self.h {
            for i in 0..self.w {
                self.px[(j * self.w + i) as usize] = None;
            }
        }
    }

    /// Takes out what is inside the polygon.
    pub fn hole(&mut self, p: &[P2]) {
        let (xa, xb, ya, yb) = self.span(p, 1.0);
        for y in ya..=yb {
            for x in xa..=xb {
                if in_poly(p, f64::from(x) + 0.5, f64::from(y) + 0.5) {
                    self.wipe(x, y);
                }
            }
        }
    }

    /// Words in the kit's pixel font, `k` screen pixels to a font pixel, their middle at `c`, letters `gap` font pixels apart.
    pub fn words(&mut self, s: &str, c: P2, k: i32, col: Rgb) {
        let n = s.chars().count() as i32;
        let w = (n * 6 - 1) * k;
        let (x0, y0) = (c.0.round() as i32 - w / 2, c.1.round() as i32 - 7 * k / 2);
        for (i, ch) in s.chars().enumerate() {
            self.glyph(ch, (x0 + i as i32 * 6 * k, y0), k, col);
        }
    }

    /// One letter with its top left corner at `at`.
    pub fn glyph(&mut self, ch: char, at: (i32, i32), k: i32, col: Rgb) {
        let Some(rows) = font::glyph(ch) else { return };
        for (j, row) in rows.iter().enumerate() {
            for (i, &on) in row.iter().enumerate() {
                if on {
                    for y in 0..k {
                        for x in 0..k {
                            self.put(at.0 + i as i32 * k + x, at.1 + j as i32 * k + y, col);
                        }
                    }
                }
            }
        }
    }

    /// The box (inclusive, from its own top left corner) of what is drawn, if anything is.
    fn drawn(&self) -> Option<(i32, i32, i32, i32)> {
        let mut b: Option<(i32, i32, i32, i32)> = None;
        for (j, row) in (0..).zip(self.px.chunks(self.w.max(1) as usize)) {
            let Some(a) = row.iter().position(Option::is_some) else {
                continue;
            };
            let z = row.iter().rposition(Option::is_some).unwrap_or(a);
            let (a, z) = (a as i32, z as i32);
            b = Some(b.map_or((a, z, j, j), |b| (b.0.min(a), b.1.max(z), b.2, j)));
        }
        b
    }

    /// Grows an edge `n` pixels wide of the colour `col` round everything drawn.
    pub fn edge(&mut self, n: i32, col: Rgb) {
        for _ in 0..n {
            let Some((xa, xb, ya, yb)) = self.drawn() else { return };
            let has = |i: i32, j: i32| {
                i >= 0 && j >= 0 && i < self.w && j < self.h && self.px[(j * self.w + i) as usize].is_some()
            };
            let mut new = Vec::new();
            for j in (ya - 1).max(0)..=(yb + 1).min(self.h - 1) {
                for i in (xa - 1).max(0)..=(xb + 1).min(self.w - 1) {
                    if !has(i, j) && (has(i - 1, j) || has(i + 1, j) || has(i, j - 1) || has(i, j + 1)) {
                        new.push((j * self.w + i) as usize);
                    }
                }
            }
            for i in new {
                self.px[i] = Some(col);
            }
        }
    }

    /// Draws one part of a figure: on its own first, so that it gets a dark edge of a pixel all round, over what is there.
    pub fn part(&mut self, draw: impl FnOnce(&mut Lay)) {
        let mut l = Lay {
            px: vec![None; self.px.len()],
            ..*self
        };
        draw(&mut l);
        l.edge(1, INK);
        self.lay(&l);
    }

    /// The two edges everything has: dark, `n` pixels, and one of white round that.
    pub fn ink(mut self, n: i32) -> Lay {
        self.edge(n, INK);
        self.edge(1, WHITE);
        self
    }

    /// Lays `over` on this one.
    pub fn lay(&mut self, over: &Lay) {
        over.each(|x, y, c| self.put(x, y, c));
    }

    /// Lays `over` on this one, but only where something is.
    pub fn lay_on(&mut self, over: &Lay) {
        over.each(|x, y, c| {
            if self.get(x, y).is_some() {
                self.put(x, y, c);
            }
        });
    }

    /// Lays `under` beneath what is on this one.
    pub fn lay_under(&mut self, under: &Lay) {
        under.each(|x, y, c| {
            if self.get(x, y).is_none() {
                self.put(x, y, c);
            }
        });
    }

    fn each(&self, mut g: impl FnMut(i32, i32, Rgb)) {
        for j in 0..self.h {
            for i in 0..self.w {
                if let Some(c) = self.px[(j * self.w + i) as usize] {
                    g(self.x0 + i, self.y0 + j, c);
                }
            }
        }
    }

    /// Lays it on the frame at camera depth `z`.
    pub fn on_frame(&self, fr: &mut Frame, z: f64) {
        self.each(|x, y, c| {
            if x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
                fr.pil.px_mut(x as usize, y as usize)[..3].copy_from_slice(&c);
                fr.dep.px_mut(x as usize, y as usize)[0] = z as f32;
            }
        });
    }

    /// Lays it on any picture, `a` of it (1 all).
    pub fn on<S: Surface + ?Sized>(&self, s: &mut S, a: f64) {
        self.each(|x, y, c| s.mix(x, y, c.map(f64::from), a));
    }

    /// The frame's pixels (`y * W + x`) it covers.
    pub fn covers(&self) -> Vec<usize> {
        let mut out = Vec::new();
        self.each(|x, y, _| {
            if x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
                out.push(y as usize * W + x as usize);
            }
        });
        out
    }
}

fn in_poly(p: &[P2], x: f64, y: f64) -> bool {
    let mut inside = false;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
    }
    inside
}

/// The corners of a star with `n` points round `c`, turned by `rot` radians.
pub(crate) fn star(c: P2, out: f64, inn: f64, n: usize, rot: f64) -> Vec<P2> {
    (0..2 * n)
        .map(|i| {
            let a = rot + std::f64::consts::PI * i as f64 / n as f64;
            let r = if i % 2 == 0 { out } else { inn };
            (c.0 + r * dmath::sin(a), c.1 - r * dmath::cos(a))
        })
        .collect()
}

pub(crate) fn mix(a: Rgb, b: Rgb, u: f64) -> Rgb {
    let u = u.clamp(0.0, 1.0);
    std::array::from_fn(|i| (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * u).round() as u8)
}
