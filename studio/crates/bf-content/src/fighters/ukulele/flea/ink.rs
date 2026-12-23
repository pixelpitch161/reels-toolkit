//! The flea's drawing kit: shapes as masks that are outlined and shaded the same way everywhere, limbs, sprites
//! (`sprites.txt`), words. Everything draws straight on the picture: what lies in front of what is the painter's order
//! ([`super`]).
//!
//! The light comes from the top left: a shape's shade is a hard step on its lower right. Outlines are a dark plum.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use bf_core::dmath::{self, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;

#[path = "../../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;
pub(in crate::fighters::ukulele) use vfx::rnd;

/// A place on the picture, in pixels; one in the ring frame.
pub(super) type P2 = (f64, f64);
pub(super) type W2 = [f64; 2];

pub(super) const INK: V3 = [34.0, 16.0, 30.0];
pub(super) const WHITE: V3 = [255.0, 255.0, 250.0];
/// Ukulele pink: its light, itself, its shade. Everything that hurts is in it.
pub(super) const ROSE: V3 = [255.0, 204.0, 222.0];
pub(super) const PINK: V3 = [255.0, 138.0, 178.0];
pub(super) const PLUM: V3 = [198.0, 76.0, 124.0];
/// Cream and its shade: frets, shoes, fur.
pub(super) const CREAM: V3 = [252.0, 238.0, 208.0];
pub(super) const CREAM_D: V3 = [212.0, 186.0, 146.0];
/// Koa: its light, itself, its shade.
pub(super) const KOA_L: V3 = [226.0, 162.0, 92.0];
pub(super) const KOA: V3 = [186.0, 112.0, 56.0];
pub(super) const KOA_D: V3 = [126.0, 68.0, 34.0];
pub(super) const GOLD: V3 = [255.0, 206.0, 72.0];
pub(super) const GOLD_D: V3 = [180.0, 122.0, 36.0];
pub(super) const RED: V3 = [220.0, 46.0, 52.0];
pub(super) const RED_D: V3 = [144.0, 26.0, 40.0];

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

/// How deep the ring-frame point `q` at height `h` lies, as the painter sorts.
pub(super) fn deep(cam: &Cam, q: W2, h: f64) -> f64 {
    vfx::at(cam, q[0], q[1], h).z
}

// ------------------------------------------------------------------ where a shape is drawn

/// Where a figure's own little drawing (pixels, down is plus) lands on the picture: its origin, how big it is across and
/// down (a negative `kx` mirrors it), how far it is turned (radians), and by how much everything above its origin is
/// foreshortened.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fit {
    pub(super) o: P2,
    pub(super) kx: f64,
    pub(super) ky: f64,
    pub(super) th: f64,
    pub(super) up: f64,
}

impl Fit {
    pub(super) fn at(o: P2) -> Fit {
        Fit {
            o,
            kx: 1.0,
            ky: 1.0,
            th: 0.0,
            up: 1.0,
        }
    }

    pub(super) fn scaled(self, k: f64) -> Fit {
        Fit {
            kx: self.kx * k,
            ky: self.ky * k,
            ..self
        }
    }

    pub(super) fn mirrored(self, left: bool) -> Fit {
        Fit {
            kx: if left { -self.kx } else { self.kx },
            ..self
        }
    }

    pub(super) fn turned(self, th: f64) -> Fit {
        Fit {
            th: self.th + th,
            ..self
        }
    }

    pub(super) fn p(&self, q: P2) -> P2 {
        let (x, y) = (q.0 * self.kx, q.1 * self.ky * if q.1 < 0.0 { self.up } else { 1.0 });
        if self.th == 0.0 {
            return (self.o.0 + x, self.o.1 + y);
        }
        let (c, s) = (dmath::cos(self.th), dmath::sin(self.th));
        (self.o.0 + x * c - y * s, self.o.1 + x * s + y * c)
    }

    /// An oval, turned by `rot`.
    pub(super) fn ell(&self, c: P2, rx: f64, ry: f64, rot: f64) -> Mask {
        let rot = if self.kx < 0.0 { -rot } else { rot } + self.th;
        Mask::ell(self.p(c), rx * self.kx.abs(), ry * self.ky, rot)
    }

    pub(super) fn poly(&self, pts: &[P2]) -> Mask {
        Mask::poly(&pts.iter().map(|&q| self.p(q)).collect::<Vec<_>>())
    }

    /// A closed smooth line through the points.
    pub(super) fn blob(&self, pts: &[P2]) -> Mask {
        let (mut out, n) = (Vec::with_capacity(8 * pts.len()), pts.len());
        for i in 0..n {
            let q: [P2; 4] = std::array::from_fn(|j| pts[(i + j + n - 1) % n]);
            for s in 0..8 {
                let t = f64::from(s) / 8.0;
                let f = |a: f64, b: f64, c: f64, d: f64| {
                    0.5 * (2.0 * b
                        + (c - a) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                        + (3.0 * b - a - 3.0 * c + d) * t * t * t)
                };
                out.push((f(q[0].0, q[1].0, q[2].0, q[3].0), f(q[0].1, q[1].1, q[2].1, q[3].1)));
            }
        }
        self.poly(&out)
    }

    /// A line through the points, `w` pixels thick, its ends and bends round.
    pub(super) fn line(&self, pts: &[P2], w: f64) -> Mask {
        let k = (self.kx.abs() * self.ky.abs()).sqrt();
        Mask::line(&pts.iter().map(|&q| self.p(q)).collect::<Vec<_>>(), (w * k).max(1.0))
    }
}

// ------------------------------------------------------------------ masks

/// Some of the picture's pixels, in their box.
#[derive(Clone, Debug, Default)]
pub(super) struct Mask {
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
    on: Vec<bool>,
}

impl Mask {
    /// The pixels of the box (kept near the picture) for which `f` holds.
    fn of(x0: f64, y0: f64, x1: f64, y1: f64, mut f: impl FnMut(f64, f64) -> bool) -> Mask {
        if !(x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite()) {
            return Mask::default();
        }
        let (ax, ay) = (x0.max(-8.0).floor() as i64, y0.max(-8.0).floor() as i64);
        let (bx, by) = (
            x1.min(W as f64 + 8.0).ceil() as i64,
            y1.min(H as f64 + 8.0).ceil() as i64,
        );
        if bx <= ax || by <= ay {
            return Mask::default();
        }
        let (w, h) = (bx - ax, by - ay);
        let mut on = Vec::with_capacity((w * h) as usize);
        for y in ay..by {
            for x in ax..bx {
                on.push(f(x as f64 + 0.5, y as f64 + 0.5));
            }
        }
        Mask {
            x0: ax,
            y0: ay,
            w,
            h,
            on,
        }
    }

    pub(super) fn ell(c: P2, rx: f64, ry: f64, rot: f64) -> Mask {
        if rx <= 0.0 || ry <= 0.0 {
            return Mask::default();
        }
        let (co, si) = (dmath::cos(rot), dmath::sin(rot));
        let hx = ((rx * co) * (rx * co) + (ry * si) * (ry * si)).sqrt() + 1.0;
        let hy = ((rx * si) * (rx * si) + (ry * co) * (ry * co)).sqrt() + 1.0;
        Mask::of(c.0 - hx, c.1 - hy, c.0 + hx, c.1 + hy, |x, y| {
            let (u, v) = (x - c.0, y - c.1);
            let (u, v) = ((u * co + v * si) / rx, (-u * si + v * co) / ry);
            u * u + v * v <= 1.0
        })
    }

    pub(super) fn poly(pts: &[P2]) -> Mask {
        let ext = |f: fn(f64, f64) -> f64, s: f64, g: fn(&P2) -> f64| pts.iter().map(g).fold(s, f);
        let (x0, x1) = (ext(f64::min, f64::MAX, |p| p.0), ext(f64::max, f64::MIN, |p| p.0));
        let (y0, y1) = (ext(f64::min, f64::MAX, |p| p.1), ext(f64::max, f64::MIN, |p| p.1));
        if pts.len() < 3 {
            return Mask::default();
        }
        let mut row = (f64::NAN, Vec::<f64>::new());
        Mask::of(x0, y0, x1, y1, |x, y| {
            if row.0 != y {
                row.0 = y;
                row.1.clear();
                for j in 0..pts.len() {
                    let (p, q) = (pts[j], pts[(j + 1) % pts.len()]);
                    if (p.1 <= y) != (q.1 <= y) {
                        row.1.push(p.0 + (q.0 - p.0) * (y - p.1) / (q.1 - p.1));
                    }
                }
            }
            row.1.iter().filter(|&&v| v > x).count() % 2 == 1
        })
    }

    pub(super) fn line(pts: &[P2], w: f64) -> Mask {
        let hw = w / 2.0;
        let mut out = Mask::default();
        for ab in pts.windows(2) {
            let (a, b) = (ab[0], ab[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l2 = (dx * dx + dy * dy).max(1e-9);
            let m = Mask::of(
                a.0.min(b.0) - hw - 1.0,
                a.1.min(b.1) - hw - 1.0,
                a.0.max(b.0) + hw + 1.0,
                a.1.max(b.1) + hw + 1.0,
                |x, y| {
                    let (cx, cy) = (x - a.0, y - a.1);
                    let u = ((cx * dx + cy * dy) / l2).clamp(0.0, 1.0);
                    let (ex, ey) = (cx - dx * u, cy - dy * u);
                    ex * ex + ey * ey <= hw * hw + 0.05
                },
            );
            out = if out.on.is_empty() { m } else { out.or(&m) };
        }
        out
    }

    fn get(&self, x: i64, y: i64) -> bool {
        let (u, v) = (x - self.x0, y - self.y0);
        u >= 0 && v >= 0 && u < self.w && v < self.h && self.on[(v * self.w + u) as usize]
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

    /// One pixel larger all round, `n` times.
    pub(super) fn grow(&self, n: usize) -> Mask {
        let mut m = self.clone();
        for _ in 0..n {
            if m.on.is_empty() {
                return m;
            }
            m = Mask::boxed(m.x0 - 1, m.y0 - 1, m.x0 + m.w + 1, m.y0 + m.h + 1, |x, y| {
                m.get(x, y) || m.get(x - 1, y) || m.get(x + 1, y) || m.get(x, y - 1) || m.get(x, y + 1)
            });
        }
        m
    }

    fn each(&self, mut f: impl FnMut(i64, i64)) {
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
    /// How much of a colour is left in the dark, and the dark.
    pub(super) light: f64,
    pub(super) dark: V3,
    pub(super) a: f64,
    clip: Option<Box<dyn Fn(i64, i64) -> bool + 'a>>,
}

impl<'a> Pen<'a> {
    pub(super) fn on(arr: &'a mut Img<f32>) -> Pen<'a> {
        Pen {
            arr: Some(arr),
            seen: None,
            light: 1.0,
            dark: INK,
            a: 1.0,
            clip: None,
        }
    }

    /// A pen that leaves the picture alone and notes the pixels (`y * W + x`).
    pub(super) fn noting(seen: &'a mut Vec<usize>) -> Pen<'a> {
        Pen {
            arr: None,
            seen: Some(seen),
            light: 1.0,
            dark: INK,
            a: 1.0,
            clip: None,
        }
    }

    pub(super) fn clipped(mut self, f: impl Fn(i64, i64) -> bool + 'a) -> Pen<'a> {
        self.clip = Some(Box::new(f));
        self
    }

    /// One pixel towards `col`.
    pub(super) fn dot(&mut self, x: i64, y: i64, col: V3, a: f64) {
        let a = a * self.a;
        if a <= 0.0 || x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
            return;
        }
        if self.clip.as_ref().is_some_and(|f| !f(x, y)) {
            return;
        }
        let i = y as usize * W + x as usize;
        if let Some(seen) = &mut self.seen {
            seen.push(i);
        }
        if let Some(arr) = &mut self.arr {
            let col = if self.light < 1.0 {
                mix(self.dark, col, self.light)
            } else {
                col
            };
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

    /// A shape: its outline (`ow` pixels, outside it), its colour, its shade on the side away from `sh`.
    pub(super) fn obj(&mut self, m: &Mask, col: V3, shade: Option<V3>, sh: (i64, i64), ow: usize) {
        if m.on.is_empty() {
            return;
        }
        if ow > 0 {
            self.put(&m.grow(ow).minus(m), INK);
        }
        self.put(m, col);
        if let Some(s) = shade {
            self.put(&m.rim(sh.0, sh.1), s);
        }
    }

    /// A soft dark oval on the floor.
    pub(super) fn shadow(&mut self, c: P2, rx: f64, ry: f64, k: f64) {
        Mask::ell(c, rx, ry, 0.0).each(|x, y| {
            let (u, v) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
            let k = if u * u + v * v < 0.55 { k } else { 0.6 * k };
            self.dot(x, y, [0.0; 3], k);
        });
    }
}

// ------------------------------------------------------------------ sprites

/// A picture in letters from `sprites.txt`. Every one faces right.
#[derive(Clone, Debug, Default)]
pub(super) struct Sprite {
    pub(super) w: usize,
    pub(super) h: usize,
    px: Vec<u8>,
}

fn book() -> &'static BTreeMap<&'static str, Sprite> {
    static BOOK: OnceLock<BTreeMap<&'static str, Sprite>> = OnceLock::new();
    BOOK.get_or_init(|| {
        let mut all = BTreeMap::new();
        let mut at: Option<(&str, Sprite)> = None;
        for row in include_str!("sprites.txt").lines() {
            if let Some(name) = row.strip_prefix('@') {
                if let Some((n, s)) = at.replace((name.trim(), Sprite::default())) {
                    all.insert(n, s);
                }
            } else if !row.is_empty()
                && !row.starts_with('#')
                && let Some((_, s)) = at.as_mut()
            {
                s.w = row.len();
                s.h += 1;
                s.px.extend(row.bytes());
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

/// A sprite letter's colour (the enemy's own tones are not among them: no sprite here wears its fur).
fn ink_of(l: u8) -> V3 {
    match l {
        b'K' => KOA,
        b'k' => KOA_D,
        b'L' => KOA_L,
        b'C' => CREAM,
        b'c' => CREAM_D,
        b'P' => PINK,
        b'p' => PLUM,
        b'q' => ROSE,
        b'R' => RED,
        b'r' => RED_D,
        b'Y' => GOLD,
        b'y' => GOLD_D,
        b'S' => [244.0, 186.0, 146.0],
        b's' => [206.0, 136.0, 104.0],
        b'T' => [246.0, 190.0, 84.0],
        b't' => [104.0, 54.0, 26.0],
        b'M' => [58.0, 30.0, 30.0],
        b'W' => WHITE,
        b'w' => [206.0, 210.0, 224.0],
        b'G' => [166.0, 214.0, 96.0],
        b'g' => [120.0, 170.0, 70.0],
        b'B' => [70.0, 58.0, 72.0],
        b'b' => [44.0, 34.0, 48.0],
        _ => INK,
    }
}

impl Sprite {
    fn letter(&self, x: i64, y: i64) -> u8 {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return b'.';
        }
        self.px[y as usize * self.w + x as usize]
    }

    /// The sprite with its middle at the fit's origin.
    pub(super) fn draw(&self, pen: &mut Pen<'_>, f: &Fit) {
        let (sw, sh) = (self.w as f64 * f.kx.abs(), self.h as f64 * f.ky);
        if sw < 0.5 || sh < 0.5 {
            return;
        }
        // (whole pixels, so that nothing crawls when it only slides)
        let turned = f.th.abs() > 1e-6;
        let c = if turned {
            f.o
        } else {
            (
                (f.o.0 - sw / 2.0).round() + sw / 2.0,
                (f.o.1 - sh / 2.0).round() + sh / 2.0,
            )
        };
        let (co, si) = (dmath::cos(f.th), dmath::sin(f.th));
        let r = 0.5 * dmath::hypot(sw, sh);
        let (hx, hy) = if turned { (r, r) } else { (sw / 2.0, sh / 2.0) };
        for y in (c.1 - hy).floor() as i64..=(c.1 + hy).ceil() as i64 {
            for x in (c.0 - hx).floor() as i64..=(c.0 + hx).ceil() as i64 {
                let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                let (u, v) = (dx * co + dy * si, -dx * si + dy * co);
                let u = if f.kx < 0.0 { -u } else { u };
                let l = self.letter(
                    ((u + sw / 2.0) / f.kx.abs()).floor() as i64,
                    ((v + sh / 2.0) / f.ky).floor() as i64,
                );
                if l != b'.' {
                    pen.dot(x, y, ink_of(l), 1.0);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ words, sparks, dust

/// How wide a text is.
pub(super) fn text_w(s: &str, sc: f64) -> f64 {
    (6 * s.chars().count()) as f64 * sc - sc
}

/// The font's letter, but a D with feet: the font's own reads as an O once it is drawn big with an edge round it.
fn letter(ch: char) -> Option<[[bool; 5]; 7]> {
    if ch == 'D' {
        let bar = [true, true, true, true, false];
        let side = [false, true, false, false, true];
        return Some([bar, side, side, side, side, side, bar]);
    }
    font::glyph(ch)
}

/// A word in solid letters: `col` (its upper and its lower half) with a dark edge and a pale one round that, its middle at
/// `c`, `cell` pixels a font pixel, each letter off its place by what `lift` says (pixels), kept on the picture.
pub(super) fn word(pen: &mut Pen<'_>, s: &str, c: P2, cell: f64, col: [V3; 2], lift: impl Fn(usize) -> P2) {
    if cell <= 0.05 {
        return;
    }
    let e = (cell / 2.0).max(1.0) + 1.0;
    let (w, h) = (text_w(s, cell), 7.0 * cell);
    let keep = |v: f64, half: f64, most: f64| v.clamp(half.min(most / 2.0), (most - half).max(most / 2.0));
    let c = (
        keep(c.0, w / 2.0 + e + 1.0, W as f64),
        keep(c.1, h / 2.0 + e + 1.0, H as f64),
    );
    let (x0, y0) = ((c.0 - w / 2.0).round(), (c.1 - h / 2.0).round());
    let mut cells: Vec<(f64, f64, usize)> = Vec::new();
    for (i, ch) in s.chars().enumerate() {
        let Some(g) = letter(ch) else { continue };
        let by = lift(i);
        for (gy, row) in g.iter().enumerate() {
            for (gx, &on) in row.iter().enumerate() {
                if on {
                    let x = x0 + (i as f64 * 6.0 + gx as f64) * cell + by.0;
                    cells.push((x, y0 + gy as f64 * cell + by.1, gy));
                }
            }
        }
    }
    for (g, over) in [(e + 1.0, Some(CREAM)), (e, Some(INK)), (0.0, None)] {
        for &(x, y, row) in &cells {
            let col = over.unwrap_or(if row < 3 { col[0] } else { col[1] });
            for yy in (y - g).round() as i64..(y + cell + g).round() as i64 {
                for xx in (x - g).round() as i64..(x + cell + g).round() as i64 {
                    pen.dot(xx, yy, col, 1.0);
                }
            }
        }
    }
}

/// Letters that hang still.
pub(super) fn still(_: usize) -> P2 {
    (0.0, 0.0)
}

/// An impact's star: `n` points round `c`, `r0` to `r1` pixels, turned by `th`, its heart white.
#[allow(clippy::too_many_arguments)]
pub(super) fn star(pen: &mut Pen<'_>, c: P2, r0: f64, r1: f64, n: usize, th: f64, col: V3, heart: f64) {
    if r1 < 1.0 {
        return;
    }
    let ring = |k: f64| -> Vec<P2> {
        (0..2 * n)
            .map(|i| {
                let r = if i % 2 == 0 { r1 } else { r0 } * k;
                let g = th + i as f64 * dmath::PI / n as f64;
                (c.0 + r * dmath::cos(g), c.1 + r * dmath::sin(g))
            })
            .collect()
    };
    pen.obj(&Mask::poly(&ring(1.0)), col, None, (0, 0), 2);
    if heart > 0.0 {
        pen.put(&Mask::poly(&ring(heart)), WHITE);
    }
}

/// A puff of dust or fur: a disc with a darker foot, `r` pixels.
pub(super) fn puff(pen: &mut Pen<'_>, c: P2, r: f64, col: V3, a: f64) {
    if r < 0.8 || a <= 0.02 {
        return;
    }
    let was = pen.a;
    pen.a = was * a;
    pen.glaze(&Mask::ell(c, r + 1.0, r + 1.0, 0.0), mix(col, INK, 0.5), 0.5);
    pen.glaze(&Mask::ell(c, r, r, 0.0), col, 0.95);
    pen.glaze(
        &Mask::ell((c.0 - 0.25 * r, c.1 - 0.3 * r), 0.62 * r, 0.6 * r, 0.0),
        mix(col, WHITE, 0.55),
        0.9,
    );
    pen.a = was;
}

/// Dust.
pub(super) const DUST: V3 = [206.0, 194.0, 206.0];

/// A ring of dust thrown out from `at` on the floor, `age` seconds ago: `n` puffs, `reach` units far, for `life` seconds.
#[allow(clippy::too_many_arguments)]
pub(super) fn dust_ring(pen: &mut Pen<'_>, cam: &Cam, at: W2, age: f64, life: f64, n: usize, reach: f64, seed: u64) {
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
            let h = 0.12 + 0.5 * go * rnd(s, 3);
            let c = px(cam, [at[0] + dmath::cos(g) * far, at[1] + dmath::sin(g) * far], h);
            (c, (3.0 + 3.5 * rnd(s, 4)) * (1.0 - u * u))
        })
        .collect();
    puffs.sort_by(|a, b| a.0.1.total_cmp(&b.0.1));
    for (c, r) in puffs {
        puff(pen, c, r, DUST, 1.0 - u * u * u);
    }
}
