//! The drawing kit of the second ELECTRIC: flat shapes with hard steps and ink round them, and sprites (`sprites.txt`). No
//! glow anywhere. Everything draws straight on the picture: what lies in front of what is the painter's order ([`super`]).
//!
//! A shape is a [`Mask`], cut out of a drawing four times as fine as the picture; a [`Pen`] colours it. On a near-black floor
//! the pen puts one pale pixel outside every ink line, for ink alone would vanish there.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;

#[path = "../../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;

/// A place on the picture, in pixels; one in the ring frame.
pub(super) type P2 = (f64, f64);
pub(super) type W2 = [f64; 2];

pub(super) const INK: V3 = [14.0, 16.0, 34.0];
pub(super) const PALE: V3 = [246.0, 255.0, 222.0];
pub(super) const NEON: V3 = [100.0, 255.0, 120.0];
pub(super) const DARK: V3 = [24.0, 176.0, 96.0];
/// Outside the ink, on a near-black floor.
pub(super) const EDGE: V3 = [196.0, 255.0, 214.0];
/// The spark on the fuse, the one warm thing there is.
pub(super) const WARM: V3 = [255.0, 232.0, 96.0];
pub(super) const WHITE: V3 = [255.0; 3];
pub(super) const BONE: V3 = [244.0, 250.0, 255.0];
/// Light, middle, dark.
pub(super) const STEEL: [V3; 3] = [[236.0, 242.0, 250.0], [170.0, 182.0, 204.0], [96.0, 104.0, 134.0]];
pub(super) const ROSEWOOD: [V3; 3] = [[126.0, 82.0, 70.0], [84.0, 48.0, 48.0], [52.0, 28.0, 38.0]];

pub(super) fn mix(a: V3, b: V3, u: f64) -> V3 {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * u)
}

pub(super) fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

pub(super) fn lerp_p(a: P2, b: P2, u: f64) -> P2 {
    (lerp(a.0, b.0, u), lerp(a.1, b.1, u))
}

/// Smoothly from 0 at `a` to 1 at `b`.
pub(super) fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// From 0 to 1 and a little over, then back to 1: how a thing pops up.
pub(super) fn pop(u: f64) -> f64 {
    let w = u.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * w * w * w + 1.7 * w * w
}

/// A spring let go at 0: 1 and swinging to nothing, `hz` times a second.
pub(super) fn spring(age: f64, hz: f64, damp: f64) -> f64 {
    if age < 0.0 {
        return 0.0;
    }
    dmath::exp(-damp * age) * dmath::cos(TAU * hz * age)
}

/// `(length, angle)` from the middle, on a floor seen from above at a slant.
pub(super) fn polar(c: P2, r: f64, th: f64, flat: f64) -> P2 {
    (c.0 + r * dmath::cos(th), c.1 + r * dmath::sin(th) * flat)
}

/// The ring-frame point `q` at height `h` on the picture.
pub(super) fn px(cam: &Cam, q: W2, h: f64) -> P2 {
    vfx::at(cam, q[0], q[1], h).s
}

/// Pixels a unit there.
pub(super) fn ppu(cam: &Cam, q: W2, h: f64) -> f64 {
    vfx::at(cam, q[0], q[1], h).ppu
}

/// How deep the ring-frame point `q` at height `h` lies, as the painter sorts.
pub(super) fn deep(cam: &Cam, q: W2, h: f64) -> f64 {
    vfx::at(cam, q[0], q[1], h).z
}

/// Dice that always fall the same way.
#[derive(Clone, Debug)]
pub(super) struct Dice(u64);

impl Dice {
    pub(super) fn new(seed: u64) -> Dice {
        Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x51_7cc1_b727_2202)
    }

    /// 0 to 1.
    pub(super) fn one(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    pub(super) fn from(&mut self, a: f64, b: f64) -> f64 {
        lerp(a, b, self.one())
    }

    pub(super) fn side(&mut self) -> f64 {
        if self.one() < 0.5 { -1.0 } else { 1.0 }
    }
}

// ------------------------------------------------------------------ where a drawing goes

/// Where a figure's own little drawing (pixels, down is plus) lands on the picture: its origin, how far it is turned
/// (radians) and how big it is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fit {
    pub(super) o: P2,
    pub(super) th: f64,
    pub(super) k: f64,
}

impl Fit {
    pub(super) fn at(o: P2) -> Fit {
        Fit { o, th: 0.0, k: 1.0 }
    }

    pub(super) fn turned(self, th: f64) -> Fit {
        Fit {
            th: self.th + th,
            ..self
        }
    }

    pub(super) fn scaled(self, k: f64) -> Fit {
        Fit { k: self.k * k, ..self }
    }

    pub(super) fn p(&self, q: P2) -> P2 {
        let (c, s) = (dmath::cos(self.th), dmath::sin(self.th));
        (
            self.o.0 + (q.0 * c - q.1 * s) * self.k,
            self.o.1 + (q.0 * s + q.1 * c) * self.k,
        )
    }

    pub(super) fn all(&self, pts: &[P2]) -> Vec<P2> {
        pts.iter().map(|&q| self.p(q)).collect()
    }
}

// ------------------------------------------------------------------ masks

/// How many times finer than the picture a mask is drawn.
const FINE: i64 = 4;

/// A drawing in fine pixels, before it becomes a [`Mask`].
struct Fine {
    x0: i64,
    y0: i64,
    /// In picture pixels.
    w: i64,
    h: i64,
    on: Vec<bool>,
}

impl Fine {
    /// Room for the box, kept near the picture.
    fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Option<Fine> {
        if !(x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite()) {
            return None;
        }
        let (x0, y0) = (x0.max(-12.0).floor() as i64 - 1, y0.max(-12.0).floor() as i64 - 1);
        let x1 = x1.min(W as f64 + 12.0).ceil() as i64 + 1;
        let y1 = y1.min(H as f64 + 12.0).ceil() as i64 + 1;
        (x1 > x0 && y1 > y0).then(|| Fine {
            x0,
            y0,
            w: x1 - x0,
            h: y1 - y0,
            on: vec![false; ((x1 - x0) * (y1 - y0) * FINE * FINE) as usize],
        })
    }

    fn poly(&mut self, pts: &[P2]) {
        let (w, h) = (self.w * FINE, self.h * FINE);
        let f = FINE as f64;
        let q: Vec<P2> = pts
            .iter()
            .map(|p| ((p.0 - self.x0 as f64) * f, (p.1 - self.y0 as f64) * f))
            .collect();
        let (lo, hi) = q.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        let mut xs: Vec<f64> = Vec::new();
        for y in (lo.floor().max(0.0) as i64)..(hi.ceil().min(h as f64) as i64) {
            let c = y as f64 + 0.5;
            xs.clear();
            for i in 0..q.len() {
                let (a, b) = (q[i], q[(i + 1) % q.len()]);
                if (a.1 <= c) != (b.1 <= c) {
                    xs.push(a.0 + (b.0 - a.0) * (c - a.1) / (b.1 - a.1));
                }
            }
            xs.sort_by(f64::total_cmp);
            for ab in xs.chunks_exact(2) {
                let (a, b) = (
                    (ab[0] - 0.5).ceil().max(0.0) as i64,
                    (ab[1] - 0.5).ceil().min(w as f64) as i64,
                );
                for x in a..b {
                    self.on[(y * w + x) as usize] = true;
                }
            }
        }
    }

    fn done(self, share: f64) -> Mask {
        let need = ((FINE * FINE) as f64 * share).ceil() as usize;
        let row = self.w * FINE;
        let mut on = Vec::with_capacity((self.w * self.h) as usize);
        for y in 0..self.h {
            for x in 0..self.w {
                let n = (0..FINE)
                    .map(|j| {
                        let i = ((y * FINE + j) * row + x * FINE) as usize;
                        self.on[i..i + FINE as usize].iter().filter(|&&v| v).count()
                    })
                    .sum::<usize>();
                on.push(n >= need.max(1));
            }
        }
        Mask {
            x0: self.x0,
            y0: self.y0,
            w: self.w,
            h: self.h,
            on,
        }
    }
}

/// Some of the picture's pixels, in their box.
#[derive(Clone, Debug, Default)]
pub(super) struct Mask {
    pub(super) x0: i64,
    pub(super) y0: i64,
    pub(super) w: i64,
    pub(super) h: i64,
    on: Vec<bool>,
}

impl Mask {
    /// The union of the polygons: a pixel belongs to it if they cover this share of it.
    pub(super) fn polys(all: &[Vec<P2>], share: f64) -> Mask {
        let b = all.iter().flatten().fold(
            (f64::MAX, f64::MAX, f64::MIN, f64::MIN),
            |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)),
        );
        let Some(mut fine) = Fine::new(b.0, b.1, b.2, b.3).filter(|_| b.0 < b.2) else {
            return Mask::default();
        };
        for p in all {
            fine.poly(p);
        }
        fine.done(share)
    }

    pub(super) fn poly(pts: &[P2]) -> Mask {
        Mask::polys(std::slice::from_ref(&pts.to_vec()), 0.45)
    }

    pub(super) fn ell(c: P2, rx: f64, ry: f64) -> Mask {
        if rx <= 0.0 || ry <= 0.0 {
            return Mask::default();
        }
        Mask::of(c.0 - rx, c.1 - ry, c.0 + rx, c.1 + ry, |x, y| {
            let (u, v) = ((x - c.0) / rx, (y - c.1) / ry);
            u * u + v * v <= 1.0
        })
    }

    /// A line through the points, `w` pixels thick, its ends and bends round.
    pub(super) fn line(pts: &[P2], w: f64) -> Mask {
        let r = w / 2.0;
        let mut all: Vec<Vec<P2>> = Vec::new();
        for ab in pts.windows(2) {
            let (a, b) = (ab[0], ab[1]);
            let l = dmath::hypot(b.0 - a.0, b.1 - a.1).max(1e-9);
            let n = (-(b.1 - a.1) / l * r, (b.0 - a.0) / l * r);
            all.push(vec![
                (a.0 + n.0, a.1 + n.1),
                (b.0 + n.0, b.1 + n.1),
                (b.0 - n.0, b.1 - n.1),
                (a.0 - n.0, a.1 - n.1),
            ]);
        }
        if w > 2.0 {
            for &c in pts {
                all.push((0..12).map(|i| polar(c, r, TAU * f64::from(i) / 12.0, 1.0)).collect());
            }
        }
        Mask::polys(&all, 0.42)
    }

    /// Small print, its middle at `c`.
    pub(super) fn text(t: &str, c: P2) -> Mask {
        let m = bf_picture::font::text_mask(t, 1);
        let (w, h) = (m.w as i64, m.h as i64);
        let (x0, y0) = (c.0.round() as i64 - w / 2, c.1.round() as i64 - h / 2);
        Mask::boxed(x0, y0, x0 + w, y0 + h, |x, y| m.px((x - x0) as usize, (y - y0) as usize)[0] > 0)
    }

    /// The whole box round it, and so many pixels more across and down.
    pub(super) fn boxed_in(&self, across: i64, down: i64) -> Mask {
        Mask::boxed(
            self.x0 - across,
            self.y0 - down,
            self.x0 + self.w + across,
            self.y0 + self.h + down,
            |_, _| true,
        )
    }

    /// The pixels of the box (kept near the picture) for whose middle `f` holds.
    pub(super) fn of(x0: f64, y0: f64, x1: f64, y1: f64, f: impl Fn(f64, f64) -> bool) -> Mask {
        if !(x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite()) {
            return Mask::default();
        }
        let (ax, ay) = (x0.max(-12.0).floor() as i64, y0.max(-12.0).floor() as i64);
        let (bx, by) = (x1.min(W as f64 + 12.0).ceil() as i64, y1.min(H as f64 + 12.0).ceil() as i64);
        Mask::boxed(ax, ay, bx, by, |x, y| f(x as f64 + 0.5, y as f64 + 0.5))
    }

    /// The pixels of the box `[x0, x1) x [y0, y1)` for which `f` holds.
    fn boxed(x0: i64, y0: i64, x1: i64, y1: i64, f: impl Fn(i64, i64) -> bool) -> Mask {
        let (w, h) = ((x1 - x0).max(0), (y1 - y0).max(0));
        let mut on = Vec::with_capacity((w * h) as usize);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                on.push(f(x, y));
            }
        }
        Mask { x0, y0, w, h, on }
    }

    pub(super) fn get(&self, x: i64, y: i64) -> bool {
        let (u, v) = (x - self.x0, y - self.y0);
        u >= 0 && v >= 0 && u < self.w && v < self.h && self.on[(v * self.w + u) as usize]
    }

    pub(super) fn or(&self, o: &Mask) -> Mask {
        if self.on.is_empty() {
            return o.clone();
        }
        if o.on.is_empty() {
            return self.clone();
        }
        Mask::boxed(
            self.x0.min(o.x0),
            self.y0.min(o.y0),
            (self.x0 + self.w).max(o.x0 + o.w),
            (self.y0 + self.h).max(o.y0 + o.h),
            |x, y| self.get(x, y) || o.get(x, y),
        )
    }

    /// Those of its pixels for which `f` holds.
    pub(super) fn only(&self, f: impl Fn(i64, i64) -> bool) -> Mask {
        Mask::boxed(self.x0, self.y0, self.x0 + self.w, self.y0 + self.h, |x, y| {
            self.get(x, y) && f(x, y)
        })
    }

    pub(super) fn and(&self, o: &Mask) -> Mask {
        self.only(|x, y| o.get(x, y))
    }

    pub(super) fn minus(&self, o: &Mask) -> Mask {
        self.only(|x, y| !o.get(x, y))
    }

    /// Those of its pixels that it no longer covers once it is moved by `(dx, dy)`: the shade on the other side.
    pub(super) fn rim(&self, dx: i64, dy: i64) -> Mask {
        self.only(|x, y| !self.get(x - dx, y - dy))
    }

    /// `n` pixels larger all round.
    pub(super) fn grow(&self, n: i64) -> Mask {
        if self.on.is_empty() || n <= 0 {
            return self.clone();
        }
        // (a disc, a little flattened at the corners: ink two pixels wide has no steps)
        let r2 = n * n + if n > 1 { 1 } else { 0 };
        let mut m = Mask {
            x0: self.x0 - n,
            y0: self.y0 - n,
            w: self.w + 2 * n,
            h: self.h + 2 * n,
            on: vec![false; ((self.w + 2 * n) * (self.h + 2 * n)) as usize],
        };
        let near: Vec<(i64, i64)> = (-n..=n)
            .flat_map(|y| (-n..=n).map(move |x| (x, y)))
            .filter(|(x, y)| x * x + y * y <= r2)
            .collect();
        for v in 0..self.h {
            for u in 0..self.w {
                if !self.on[(v * self.w + u) as usize] {
                    continue;
                }
                // (a pixel with all its neighbours on adds nothing)
                let inner = u > 0
                    && v > 0
                    && u + 1 < self.w
                    && v + 1 < self.h
                    && [v * self.w + u - 1, v * self.w + u + 1, (v - 1) * self.w + u, (v + 1) * self.w + u]
                        .iter()
                        .all(|&i| self.on[i as usize]);
                if inner {
                    m.on[((v + n) * m.w + u + n) as usize] = true;
                    continue;
                }
                for (x, y) in &near {
                    m.on[((v + n + y) * m.w + u + n + x) as usize] = true;
                }
            }
        }
        m
    }

    /// `n` pixels smaller all round.
    pub(super) fn shrink(&self, n: i64) -> Mask {
        let mut m = self.clone();
        for _ in 0..n {
            m = m.only(|x, y| m.get(x - 1, y) && m.get(x + 1, y) && m.get(x, y - 1) && m.get(x, y + 1));
        }
        m
    }

    pub(super) fn each(&self, mut f: impl FnMut(i64, i64)) {
        for v in 0..self.h {
            for u in 0..self.w {
                if self.on[(v * self.w + u) as usize] {
                    f(self.x0 + u, self.y0 + v);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ the pen

/// What it draws with: on the picture, or only noting which pixels it would.
pub(super) struct Pen<'a> {
    arr: Option<&'a mut Img<f32>>,
    seen: Option<&'a mut Vec<usize>>,
    /// The floor is nearly black: one pale pixel outside the ink.
    pub(super) edge: bool,
    /// That line in another colour than [`EDGE`].
    pub(super) rim: Option<V3>,
    pub(super) a: f64,
    /// Where it may draw.
    pub(super) clip: Option<Box<dyn Fn(i64, i64) -> bool + 'a>>,
}

impl<'a> Pen<'a> {
    pub(super) fn on(arr: &'a mut Img<f32>, edge: bool) -> Pen<'a> {
        Pen {
            arr: Some(arr),
            seen: None,
            edge,
            rim: None,
            a: 1.0,
            clip: None,
        }
    }

    /// A pen that leaves the picture alone and notes the pixels (`y * W + x`).
    pub(super) fn noting(seen: &'a mut Vec<usize>, edge: bool) -> Pen<'a> {
        Pen {
            arr: None,
            seen: Some(seen),
            edge,
            rim: None,
            a: 1.0,
            clip: None,
        }
    }

    fn size(&self) -> (i64, i64) {
        self.arr
            .as_ref()
            .map_or((W as i64, H as i64), |a| (a.w as i64, a.h as i64))
    }

    /// The place of a pixel it may draw.
    fn place(&self, x: i64, y: i64) -> Option<usize> {
        let (w, h) = self.size();
        let free = x >= 0 && y >= 0 && x < w && y < h && self.clip.as_ref().is_none_or(|f| f(x, y));
        free.then_some((y * w + x) as usize)
    }

    /// One pixel towards `col`.
    pub(super) fn dot(&mut self, x: i64, y: i64, col: V3, a: f64) {
        let a = a * self.a;
        if a <= 0.0 {
            return;
        }
        let Some(i) = self.place(x, y) else { return };
        if let Some(seen) = &mut self.seen {
            seen.push(i);
        }
        if let Some(arr) = &mut self.arr {
            for (d, &c) in arr.data[3 * i..3 * i + 3].iter_mut().zip(&col) {
                *d = (f64::from(*d) * (1.0 - a) + c * a) as f32;
            }
        }
    }

    pub(super) fn put(&mut self, m: &Mask, col: V3) {
        m.each(|x, y| self.dot(x, y, col, 1.0));
    }

    pub(super) fn glaze(&mut self, m: &Mask, col: V3, a: f64) {
        m.each(|x, y| self.dot(x, y, col, a));
    }

    /// What is there already, brighter or darker.
    pub(super) fn mul(&mut self, m: &Mask, k: V3) {
        let a = self.a;
        m.each(|x, y| {
            let Some(i) = self.place(x, y) else { return };
            if let Some(arr) = &mut self.arr {
                for (d, &k) in arr.data[3 * i..3 * i + 3].iter_mut().zip(&k) {
                    *d = (f64::from(*d) * (1.0 + (k - 1.0) * a)).clamp(0.0, 255.0) as f32;
                }
            }
        });
    }

    /// Ink round a shape, `n` pixels, and on a near-black floor a pale line outside it. The shape itself is ink too.
    pub(super) fn ink(&mut self, m: &Mask, n: i64) {
        let o = m.grow(n);
        if self.edge {
            self.put(&o.grow(1), self.rim.unwrap_or(EDGE));
        }
        self.put(&o, INK);
    }

    /// A shape with ink round it: its light, itself, its shade (on the lower right).
    pub(super) fn solid(&mut self, m: &Mask, cols: [V3; 3], n: i64) {
        self.ink(m, n);
        self.put(m, cols[1]);
        self.put(&m.rim(1, 1), cols[0]);
        self.put(&m.rim(-1, -1), cols[2]);
    }

    /// A hard shadow on the floor.
    pub(super) fn shadow(&mut self, c: P2, rx: f64, ry: f64, k: f64) {
        self.mul(&Mask::ell(c, rx, ry), [k, k * 0.94, (k * 1.08).min(1.0)]);
    }
}

// ------------------------------------------------------------------ sprites

/// A picture in letters from `sprites.txt`.
#[derive(Clone, Debug, Default)]
pub(super) struct Sprite {
    pub(super) w: usize,
    pub(super) h: usize,
    px: Vec<Option<V3>>,
}

fn book() -> &'static BTreeMap<&'static str, Sprite> {
    static BOOK: OnceLock<BTreeMap<&'static str, Sprite>> = OnceLock::new();
    BOOK.get_or_init(|| {
        let mut all = BTreeMap::new();
        let mut inks: BTreeMap<u8, V3> = BTreeMap::new();
        let mut at: Option<(&str, Sprite)> = None;
        for row in include_str!("sprites.txt").lines() {
            if let Some(l) = row.strip_prefix("# ") {
                let mut it = l.split_whitespace();
                let key = it.next().map_or(b'.', |k| k.as_bytes()[0]);
                let c: Vec<f64> = it.filter_map(|v| v.parse().ok()).collect();
                inks.insert(key, [c[0], c[1], c[2]]);
            } else if let Some(name) = row.strip_prefix("= ") {
                if let Some((n, s)) = at.replace((name.trim(), Sprite::default())) {
                    all.insert(n, s);
                }
            } else if !row.is_empty()
                && !row.starts_with("//")
                && let Some((_, s)) = at.as_mut()
            {
                s.w = row.len();
                s.h += 1;
                s.px.extend(row.bytes().map(|l| inks.get(&l).copied()));
            }
        }
        all.extend(at);
        all
    })
}

/// The sprite called `name`.
///
/// # Panics
/// When there is none.
pub(super) fn sprite(name: &str) -> &'static Sprite {
    book()
        .get(name)
        .unwrap_or_else(|| panic!("no sprite {name} in sprites.txt"))
}

impl Sprite {
    /// `k` times as wide.
    pub(super) fn squeeze(&mut self, k: f64) {
        let w = ((self.w as f64 * k).round() as usize).max(1);
        let from = |x: usize| (((x as f64 + 0.5) / k) as usize).min(self.w - 1);
        self.px = (0..self.h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .map(|(x, y)| self.px[y * self.w + from(x)])
            .collect();
        self.w = w;
    }

    pub(super) fn at(&self, x: i64, y: i64) -> Option<V3> {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return None;
        }
        self.px[y as usize * self.w + x as usize]
    }

    /// The sprite with its own pixel `foot` at the fit's origin; `tint` is told each pixel's place in the sprite and its
    /// colour, and gives the one to draw.
    pub(super) fn draw_with(&self, pen: &mut Pen<'_>, f: &Fit, foot: P2, mut tint: impl FnMut(i64, i64, V3) -> Option<V3>) {
        if f.k < 0.05 {
            return;
        }
        let (co, si) = (dmath::cos(f.th), dmath::sin(f.th));
        // (whole pixels, so that nothing crawls when it only slides)
        let o = if f.th.abs() > 1e-6 || (f.k - 1.0).abs() > 1e-6 {
            f.o
        } else {
            (f.o.0.round(), f.o.1.round())
        };
        let far = [(0.0, 0.0), (self.w as f64, 0.0), (0.0, self.h as f64), (self.w as f64, self.h as f64)]
            .iter()
            .map(|q| dmath::hypot(q.0 - foot.0, q.1 - foot.1))
            .fold(0.0, f64::max)
            * f.k
            + 1.0;
        let mut shape: Vec<(i64, i64, V3)> = Vec::new();
        for y in (o.1 - far).floor() as i64..=(o.1 + far).ceil() as i64 {
            for x in (o.0 - far).floor() as i64..=(o.0 + far).ceil() as i64 {
                let (dx, dy) = ((x as f64 + 0.5 - o.0) / f.k, (y as f64 + 0.5 - o.1) / f.k);
                let u = (dx * co + dy * si + foot.0).floor() as i64;
                let v = (-dx * si + dy * co + foot.1).floor() as i64;
                if let Some(c) = self.at(u, v).and_then(|c| tint(u, v, c)) {
                    shape.push((x, y, c));
                }
            }
        }
        if pen.edge {
            let rim = pen.rim.unwrap_or(EDGE);
            for &(x, y, c) in &shape {
                if c == INK {
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        pen.dot(x + dx, y + dy, rim, 1.0);
                    }
                }
            }
        }
        for (x, y, c) in shape {
            pen.dot(x, y, c, 1.0);
        }
    }

    /// The sprite as it is, its middle at the fit's origin.
    pub(super) fn draw(&self, pen: &mut Pen<'_>, f: &Fit) {
        self.draw_with(pen, f, (self.w as f64 / 2.0, self.h as f64 / 2.0), |_, _, c| Some(c));
    }
}

/// A closed curve through the points.
pub(super) fn smooth(pts: &[P2], n: usize) -> Vec<P2> {
    let m = pts.len();
    let mut out = Vec::with_capacity(m * n);
    for i in 0..m {
        let g = |k: usize| pts[(i + k + m - 1) % m];
        let (a, b, c, d) = (g(0), g(1), g(2), g(3));
        for j in 0..n {
            let t = j as f64 / n as f64;
            let f = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    out
}

/// The shorter way from angle `a` to angle `b`.
pub(super) fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}
