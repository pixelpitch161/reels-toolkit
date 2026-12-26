//! The drawing kit of the ACOUSTIC's second form: the Vibraphone's primitives ([`draw`]), and on top of them what this one needs of its own:
//! stamps (a small picture drawn off to the side, so that outlines can be grown round it), its sprites, tags and words, and
//! the signs with which nobody has to say anything: a gleam, a start, a drop of sweat.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use bf_core::dmath::{self, PI};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;

pub(super) use super::draw::{
    P2, W2, arc, deep, dim, dirv, dist, fill, lerp, lerp_p, lerp2, line, mix, polar, pop, ppu, puff, put, px, rnd,
    round, shadow, spring, ss, star,
};

/// The outline of everything of his, nearly black brown; the cream line inside it; fresh, broken wood.
pub(super) const OUT: V3 = [34.0, 16.0, 12.0];
pub(super) const CREAM: V3 = [252.0, 240.0, 214.0];
pub(super) const FRESH: V3 = [252.0, 228.0, 180.0];
pub(super) const WHITE: V3 = [255.0, 255.0, 255.0];
pub(super) const YELLOW: [V3; 2] = [[255.0, 226.0, 110.0], [255.0, 196.0, 48.0]];
pub(super) const GREEN: [V3; 2] = [[160.0, 226.0, 130.0], [104.0, 192.0, 88.0]];
pub(super) const PAPER: [V3; 2] = [[255.0, 250.0, 236.0], [246.0, 232.0, 204.0]];
/// A health ring's width round a ball.
pub(super) const RING: f64 = 7.0;

// ------------------------------------------------------------------ stamps

/// Which pixels of a stamp.
#[derive(Clone, Debug)]
pub(super) struct Mask {
    w: usize,
    h: usize,
    on: Vec<bool>,
}

impl Mask {
    /// Grown by `n` pixels, up, down, left and right.
    pub(super) fn grow(&self, n: usize) -> Mask {
        let mut m = self.clone();
        for _ in 0..n {
            let was = m.on.clone();
            for y in 0..self.h {
                for x in 0..self.w {
                    let i = y * self.w + x;
                    if was[i] {
                        continue;
                    }
                    m.on[i] = x > 0 && was[i - 1]
                        || x + 1 < self.w && was[i + 1]
                        || y > 0 && was[i - self.w]
                        || y + 1 < self.h && was[i + self.w];
                }
            }
        }
        m
    }

    /// Shrunk by `n` pixels.
    pub(super) fn shrink(&self, n: usize) -> Mask {
        self.not().grow(n).not()
    }

    pub(super) fn not(&self) -> Mask {
        Mask {
            on: self.on.iter().map(|v| !v).collect(),
            ..*self
        }
    }

    pub(super) fn and(&self, o: &Mask) -> Mask {
        Mask {
            on: self.on.iter().zip(&o.on).map(|(a, b)| *a && *b).collect(),
            ..*self
        }
    }

    pub(super) fn or(&self, o: &Mask) -> Mask {
        Mask {
            on: self.on.iter().zip(&o.on).map(|(a, b)| *a || *b).collect(),
            ..*self
        }
    }

    /// Without `o`.
    pub(super) fn cut(&self, o: &Mask) -> Mask {
        self.and(&o.not())
    }

    /// Moved `n` pixels down (what comes in at the top is clear).
    pub(super) fn down(&self, n: usize) -> Mask {
        let k = (n * self.w).min(self.on.len());
        let mut on = vec![false; k];
        on.extend_from_slice(&self.on[..self.on.len() - k]);
        Mask { on, ..*self }
    }

    /// Moved `up` pixels up and `left` pixels left (what comes in from outside is set: whatever is cut off goes on).
    pub(super) fn up_left(&self, up: usize, left: usize) -> Mask {
        let mut on = Vec::with_capacity(self.on.len());
        for y in 0..self.h {
            for x in 0..self.w {
                let (a, b) = (y + up, x + left);
                on.push(a >= self.h || b >= self.w || self.on[a * self.w + b]);
            }
        }
        Mask { on, ..*self }
    }

    /// Every pixel of it on the picture, `st` being what it is a mask of.
    pub(super) fn each(&self, st: &Stamp, mut f: impl FnMut(i64, i64)) {
        for y in 0..self.h {
            for x in 0..self.w {
                if self.on[y * self.w + x] {
                    f(st.x0 + x as i64, st.y0 + y as i64);
                }
            }
        }
    }

    fn any(&self) -> bool {
        self.on.iter().any(|v| *v)
    }
}

/// A picture drawn off to the side: a window of the frame, some of its pixels coloured.
#[derive(Clone, Debug)]
pub(super) struct Stamp {
    x0: i64,
    y0: i64,
    w: usize,
    h: usize,
    px: Vec<Option<[f32; 3]>>,
}

impl Stamp {
    /// An empty one, `rx` and `ry` pixels to each side of `c`, cut to the frame.
    pub(super) fn new(c: P2, rx: f64, ry: f64) -> Stamp {
        let bound = |v: f64, most: usize| {
            if v.is_finite() {
                v.clamp(0.0, most as f64) as i64
            } else {
                0
            }
        };
        let (x0, x1) = (bound((c.0 - rx).floor(), W), bound((c.0 + rx).ceil(), W));
        let (y0, y1) = (bound((c.1 - ry).floor(), H), bound((c.1 + ry).ceil(), H));
        let (w, h) = ((x1 - x0).max(0) as usize, (y1 - y0).max(0) as usize);
        Stamp {
            x0,
            y0,
            w,
            h,
            px: vec![None; w * h],
        }
    }

    /// The pixels `f` says, by their middles on the picture.
    pub(super) fn mask(&self, f: impl Fn(f64, f64) -> bool) -> Mask {
        let mut on = Vec::with_capacity(self.w * self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                on.push(f((self.x0 + x as i64) as f64 + 0.5, (self.y0 + y as i64) as f64 + 0.5));
            }
        }
        Mask {
            w: self.w,
            h: self.h,
            on,
        }
    }

    pub(super) fn paint(&mut self, m: &Mask, col: V3) {
        let c = col.map(|v| v as f32);
        for (p, on) in self.px.iter_mut().zip(&m.on) {
            if *on {
                *p = Some(c);
            }
        }
    }

    /// `m` coloured pixel by pixel.
    pub(super) fn shade(&mut self, m: &Mask, f: impl Fn(f64, f64) -> V3) {
        for y in 0..self.h {
            for x in 0..self.w {
                let i = y * self.w + x;
                if m.on[i] {
                    let c = f((self.x0 + x as i64) as f64 + 0.5, (self.y0 + y as i64) as f64 + 0.5);
                    self.px[i] = Some(c.map(|v| v as f32));
                }
            }
        }
    }

    pub(super) fn clear(&mut self, m: &Mask) {
        for (p, on) in self.px.iter_mut().zip(&m.on) {
            if *on {
                *p = None;
            }
        }
    }

    /// The frame's pixels (`y * W + x`) that are coloured.
    pub(super) fn pixels(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for y in 0..self.h {
            for x in 0..self.w {
                if self.px[y * self.w + x].is_some() {
                    out.push((self.y0 as usize + y) * W + self.x0 as usize + x);
                }
            }
        }
        out
    }

    /// On the picture, `a` strong.
    pub(super) fn lay(&self, arr: &mut Img<f32>, a: f64) {
        let a = a.clamp(0.0, 1.0) as f32;
        for y in 0..self.h {
            for x in 0..self.w {
                if let Some(c) = self.px[y * self.w + x] {
                    let i = ((self.y0 as usize + y) * W + self.x0 as usize + x) * 3;
                    for (d, c) in arr.data[i..i + 3].iter_mut().zip(c) {
                        *d += (c - *d) * a;
                    }
                }
            }
        }
    }

    /// The same shape as a shadow: the floor to `k` of what it is, with a rim of `rim` round it if given.
    pub(super) fn shadow_of(m: &Mask, at: &Stamp, arr: &mut Img<f32>, k: f64, rim: Option<(V3, f64)>) {
        if !m.any() {
            return;
        }
        let edge = m.cut(&m.shrink(2));
        for y in 0..at.h {
            for x in 0..at.w {
                let i = y * at.w + x;
                let (gx, gy) = (at.x0 + x as i64, at.y0 + y as i64);
                match rim {
                    Some((col, a)) if edge.on[i] => put(arr, gx, gy, col, a),
                    _ if m.on[i] => dim(arr, gx, gy, k),
                    _ => {}
                }
            }
        }
    }
}

// ------------------------------------------------------------------ sprites

/// A picture in letters from `sprites.txt`. Every one faces right.
#[derive(Clone, Debug)]
pub(super) struct Sprite {
    pub(super) w: usize,
    pub(super) h: usize,
    px: Vec<u8>,
}

struct Book {
    all: BTreeMap<String, Sprite>,
    ink: BTreeMap<u8, V3>,
}

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        let mut b = Book {
            all: BTreeMap::new(),
            ink: BTreeMap::new(),
        };
        let mut at: Option<String> = None;
        for row in include_str!("sprites.txt").lines() {
            if row.starts_with('#') {
                continue;
            }
            if let Some(rest) = row.strip_prefix(": ") {
                let mut w = rest.split_whitespace();
                let key = w.next().and_then(|k| k.bytes().next()).unwrap_or(b'?');
                let c: Vec<f64> = w.take(3).filter_map(|v| v.parse().ok()).collect();
                if let [r, g, bl] = c[..] {
                    b.ink.insert(key, [r, g, bl]);
                }
            } else if let Some(rest) = row.strip_prefix("= ") {
                let mut w = rest.split_whitespace();
                let name = w.next().unwrap_or("").to_string();
                let n = |v: Option<&str>| v.and_then(|v| v.parse().ok()).unwrap_or(0);
                let (sw, sh) = (n(w.next()), n(w.next()));
                b.all.insert(
                    name.clone(),
                    Sprite {
                        w: sw,
                        h: sh,
                        px: Vec::new(),
                    },
                );
                at = Some(name);
            } else if !row.is_empty()
                && let Some(s) = at.as_ref().and_then(|n| b.all.get_mut(n))
            {
                s.px.extend(row.bytes());
            }
        }
        b
    })
}

/// The sprite called `name`.
///
/// # Panics
/// When there is none.
pub(super) fn sprite(name: &str) -> &'static Sprite {
    book()
        .all
        .get(name)
        .unwrap_or_else(|| panic!("no sprite {name} in sprites.txt"))
}

/// How a sprite is laid on the picture.
#[derive(Clone, Copy)]
pub(super) struct Lay<'a> {
    /// Across and down.
    pub(super) k: P2,
    pub(super) left: bool,
    /// Turned (radians, clockwise on the picture).
    pub(super) th: f64,
    pub(super) a: f64,
    /// Only these of its columns, from and to.
    pub(super) cols: (usize, usize),
    /// What becomes of a letter's colour.
    pub(super) tone: Option<&'a dyn Fn(u8, V3) -> V3>,
}

impl Default for Lay<'_> {
    fn default() -> Self {
        Lay {
            k: (1.0, 1.0),
            left: false,
            th: 0.0,
            a: 1.0,
            cols: (0, usize::MAX),
            tone: None,
        }
    }
}

impl Sprite {
    /// The sprite with its middle at `c`.
    pub(super) fn draw(&self, arr: &mut Img<f32>, c: P2, o: &Lay<'_>) {
        let ink = &book().ink;
        let (sw, sh) = (self.w as f64 * o.k.0, self.h as f64 * o.k.1);
        if sw < 0.5 || sh < 0.5 || o.a <= 0.0 {
            return;
        }
        let turned = o.th.abs() > 1e-6;
        // (whole pixels, so that nothing crawls when it only slides)
        let c = if turned {
            c
        } else {
            ((c.0 - sw / 2.0).round() + sw / 2.0, (c.1 - sh / 2.0).round() + sh / 2.0)
        };
        let (co, si) = (dmath::cos(o.th), dmath::sin(o.th));
        let r = 0.5 * dmath::hypot(sw, sh);
        let (hx, hy) = if turned { (r, r) } else { (sw / 2.0, sh / 2.0) };
        for y in (c.1 - hy - 1.0).floor() as i64..=(c.1 + hy + 1.0).ceil() as i64 {
            for x in (c.0 - hx - 1.0).floor() as i64..=(c.0 + hx + 1.0).ceil() as i64 {
                let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                let (u, v) = (dx * co + dy * si, -dx * si + dy * co);
                let u = if o.left { -u } else { u };
                let (i, j) = (
                    ((u + sw / 2.0) / o.k.0).floor() as i64,
                    ((v + sh / 2.0) / o.k.1).floor() as i64,
                );
                if i < 0 || j < 0 || i >= self.w as i64 || j >= self.h as i64 {
                    continue;
                }
                if !(o.cols.0..o.cols.1).contains(&(i as usize)) {
                    continue;
                }
                let l = self.px[j as usize * self.w + i as usize];
                if l == b'.' {
                    continue;
                }
                let col = ink.get(&l).copied().unwrap_or(OUT);
                put(arr, x, y, o.tone.map_or(col, |f| f(l, col)), o.a);
            }
        }
    }
}

// ------------------------------------------------------------------ words

/// The font's letter, and the dollar sign it has not got.
fn letter(ch: char) -> Option<[[bool; 5]; 7]> {
    let own = |rows: [&str; 7]| {
        let mut g = [[false; 5]; 7];
        for (r, s) in g.iter_mut().zip(rows) {
            for (c, b) in r.iter_mut().zip(s.bytes()) {
                *c = b == b'#';
            }
        }
        g
    };
    match ch {
        '$' => Some(own(["..#..", ".####", "#.#..", ".###.", "..#.#", "####.", "..#.."])),
        'D' => Some(own(["####.", ".#..#", ".#..#", ".#..#", ".#..#", ".#..#", "####."])),
        _ => font::glyph(ch),
    }
}

/// How wide a text is, a font pixel across being `sx`.
pub(super) fn text_w(s: &str, sx: f64) -> f64 {
    sx * (6.0 * s.chars().count() as f64 - 1.0)
}

/// Every pixel of a text whose upper left corner is `at`, a font pixel being `sx` by `sy`: with the font's row.
fn text(s: &str, at: P2, sx: f64, sy: f64, mut each: impl FnMut(i64, i64, usize)) {
    for (i, ch) in s.chars().enumerate() {
        let Some(g) = letter(ch) else { continue };
        for (gy, row) in g.iter().enumerate() {
            for (gx, &on) in row.iter().enumerate() {
                if !on {
                    continue;
                }
                let x = at.0 + (i as f64 * 6.0 + gx as f64) * sx;
                let y = at.1 + gy as f64 * sy;
                for yy in y.round() as i64..(y + sy).round() as i64 {
                    for xx in x.round() as i64..(x + sx).round() as i64 {
                        each(xx, yy, gy);
                    }
                }
            }
        }
    }
}

/// A plain line of text with its upper left corner at `at`.
pub(super) fn print(arr: &mut Img<f32>, s: &str, at: P2, sc: f64, col: V3, a: f64) {
    text(s, at, sc, sc, |x, y, _| put(arr, x, y, col, a));
}

/// Where a thing `half` its size may lie so that it is whole on the picture, clear of the HUD's rows.
pub(super) fn keep(c: P2, half: P2) -> P2 {
    let fit = |v: f64, half: f64, lo: f64, hi: f64| {
        v.clamp((lo + half).min((lo + hi) / 2.0), (hi - half).max((lo + hi) / 2.0))
    };
    (fit(c.0, half.0, 4.0, W as f64 - 4.0), fit(c.1, half.1, 100.0, 520.0))
}

/// A comic word, its middle at `c`, a font pixel being `sx` by `sy`: `col` (its upper and its lower half) with a dark edge
/// and a pale one round that.
#[allow(clippy::too_many_arguments)]
pub(super) fn word(arr: &mut Img<f32>, s: &str, c: P2, sx: f64, sy: f64, col: [V3; 2], a: f64) {
    if a <= 0.01 || sx < 0.3 || sy < 0.3 {
        return;
    }
    let (w, h) = (text_w(s, sx), 7.0 * sy);
    let c = keep(c, (w / 2.0 + 4.0, h / 2.0 + 4.0));
    let at = ((c.0 - w / 2.0).round(), (c.1 - h / 2.0).round());
    let mut st = Stamp::new(c, w / 2.0 + 6.0, h / 2.0 + 6.0);
    let mut cells: Vec<(i64, i64, usize)> = Vec::new();
    text(s, at, sx, sy, |x, y, row| cells.push((x, y, row)));
    let mut m = st.mask(|_, _| false);
    for &(x, y, _) in &cells {
        let (i, j) = (x - st.x0, y - st.y0);
        if i >= 0 && j >= 0 && (i as usize) < st.w && (j as usize) < st.h {
            m.on[j as usize * st.w + i as usize] = true;
        }
    }
    let dark = m.grow(2);
    let pale = dark.grow(1);
    st.paint(&pale, CREAM);
    st.paint(&dark, OUT);
    let mid = at.1 + 3.0 * sy;
    st.shade(&m, |_, y| if y < mid { col[0] } else { col[1] });
    st.lay(arr, a);
}

/// A gleam at `c`: four points that shoot out and are gone (`u` from 0 to 1), `r` pixels long at most.
pub(super) fn gleam(arr: &mut Img<f32>, c: P2, r: f64, u: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let far = r * dmath::sin(PI * u);
    let th = 0.5 * u - 0.25;
    for (edge, col) in [(2.6, OUT), (0.0, WHITE)] {
        for i in 0..4 {
            let a = th + f64::from(i) * PI / 2.0;
            // (up and down it is longer)
            let far = far * if i % 2 == 1 { 1.0 } else { 0.7 };
            for (from, to, w) in [(0.0, 0.45, 4.0), (0.3, 1.0, 1.7)] {
                line(arr, polar(c, a, from * far), polar(c, a, to * far), w + edge, col, 1.0);
            }
        }
    }
}

/// Somebody has seen something: five strokes fly off the head of the ball at `c`, `r` its radius with the ring; `u` from 0 to 1.
pub(super) fn startle(arr: &mut Img<f32>, c: P2, r: f64, u: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let still = 1.0 - (u / 0.3).min(1.0);
    let out = 1.0 - still * still;
    let left = 1.0 - ss(0.7, 1.0, u);
    for (edge, col) in [(3.2, OUT), (0.0, YELLOW[0])] {
        for i in -2..=2 {
            let a = -PI / 2.0 + 0.42 * f64::from(i);
            let long = (if i % 2 == 0 { 20.0 } else { 14.0 }) * left;
            let from = r + 9.0 + 7.0 * out;
            line(
                arr,
                polar(c, a, from),
                polar(c, a, from + long * out.max(0.2)),
                3.4 + edge,
                col,
                if left > 0.05 { 1.0 } else { 0.0 },
            );
        }
    }
}

/// A string gets up at `from` and bends over to point at `to` from the `side` (+1: from the right), its end an arrow's head; `u`: how far it has
/// got up, `jab`: how near it pokes, both 0 to 1.
pub(super) fn pointer(arr: &mut Img<f32>, from: P2, to: P2, side: f64, u: f64, jab: f64) {
    if u < 0.05 {
        return;
    }
    // it comes down on it slantwise
    let way = (-side * 0.78, 0.62);
    let gap = 15.0 + 15.0 * (1.0 - jab) + 40.0 * (1.0 - u);
    let tip = (to.0 - way.0 * gap, to.1 - way.1 * gap);
    let over = dist(from, tip).max(30.0);
    let (a, b) = (
        (from.0, from.1 - 0.75 * over * u),
        (tip.0 - way.0 * 0.5 * over, tip.1 - way.1 * 0.5 * over),
    );
    let at = |v: f64| {
        let w = 1.0 - v;
        let k = [w * w * w, 3.0 * w * w * v, 3.0 * w * v * v, v * v * v];
        let p = |f: fn(P2) -> f64| k[0] * f(from) + k[1] * f(a) + k[2] * f(b) + k[3] * f(tip);
        (p(|q| q.0), p(|q| q.1))
    };
    let ang = dmath::atan2(way.1, way.0);
    for (edge, col) in [(3.0, OUT), (0.0, CREAM)] {
        let n = 18;
        for i in 0..n {
            let v = |i: i32| u * f64::from(i) / f64::from(n);
            line(arr, at(v(i)), at(v(i + 1)), 2.6 + edge, col, 1.0);
        }
        if u > 0.9 {
            for bend in [2.45, -2.45] {
                line(arr, tip, polar(tip, ang + bend, 12.0), 3.2 + edge, col, 1.0);
            }
        }
    }
}

/// A drop of sweat at `c`, `k` times its size.
pub(super) fn sweat(arr: &mut Img<f32>, c: P2, k: f64) {
    for (more, col) in [(1.6, OUT), (0.0, [120.0, 200.0, 250.0])] {
        let r = 4.6 * k;
        for y in (c.1 - 3.0 * r).floor() as i64..=(c.1 + 2.0 * r).ceil() as i64 {
            for x in (c.0 - 2.0 * r).floor() as i64..=(c.0 + 2.0 * r).ceil() as i64 {
                let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                // round below, a point above
                let w = if dy > 0.0 {
                    (r * r - dy * dy).max(0.0).sqrt()
                } else {
                    r * (1.0 + dy / (2.3 * r)).max(0.0)
                };
                let within = |m: f64| dx.abs() < w + m && dy < r + m && dy > -2.3 * r - m;
                if w + more > 0.0 && within(more) {
                    let shine = more == 0.0 && dx < -0.2 * r && dy > -0.2 * r;
                    put(arr, x, y, if shine { WHITE } else { col }, 1.0);
                }
            }
        }
    }
}

/// How a head turns that says no, `u` from 0 to 1: -1 to 1, twice there and back.
pub(super) fn no(u: f64) -> f64 {
    if (0.0..1.0).contains(&u) {
        dmath::sin(2.0 * dmath::TAU * u) * (1.0 - 0.45 * u)
    } else {
        0.0
    }
}

/// A price tag on a string: it hangs from `from`, swung by `th` (radians, 0 straight down), its text `sc` big.
pub(super) fn tag(arr: &mut Img<f32>, s: &str, from: P2, th: f64, sc: f64) {
    let (w, h) = (text_w(s, sc) + 5.0 * sc, 7.0 * sc + 4.0 * sc);
    let hang = 5.0 + 4.0 * sc;
    let eye = (from.0 + hang * dmath::sin(th), from.1 + hang * dmath::cos(th));
    line(arr, from, eye, 1.0, CREAM, 0.9);
    let c = keep(
        (eye.0 + 0.5 * dmath::sin(th) * h, eye.1 + h / 2.0 - 1.0),
        (w / 2.0 + 2.0, h / 2.0 + 2.0),
    );
    let c = (c.0.round(), c.1.round());
    let mut st = Stamp::new(c, w / 2.0 + 3.0, h / 2.0 + 3.0);
    let body = st.mask(|x, y| {
        let (dx, dy) = ((x - c.0).abs(), y - c.1);
        // two corners cut at the top, where the string goes through
        dx < w / 2.0 && dy.abs() < h / 2.0 && !(dy < 0.0 && dx - dy > w / 2.0 + h / 2.0 - 2.0 * sc)
    });
    st.paint(&body.grow(1), OUT);
    st.paint(&body, PAPER[0]);
    st.lay(arr, 1.0);
    let at = ((c.0 - text_w(s, sc) / 2.0).round(), (c.1 - 3.5 * sc).round() + 0.5 * sc);
    print(arr, s, at, sc, OUT, 1.0);
}

// ------------------------------------------------------------------ health

/// A health ring round a ball that is not round: from the glass's edge `r` (across, down) outwards, `w` wide, `hp` (0 to 1) of it full,
/// clockwise from the top.
pub(super) fn hp_ring(arr: &mut Img<f32>, c: P2, r: P2, w: f64, col: V3, hp: f64) {
    let far = r.0.max(r.1) + w + 3.0;
    let gone = mix(col.map(|v| v * 0.42), [120.0, 116.0, 130.0], 0.2);
    let pale = mix(col, WHITE, 0.6);
    let within = |dx: f64, dy: f64, more: f64| {
        let (a, b) = (dx / (r.0 + more).max(0.5), dy / (r.1 + more).max(0.5));
        a * a + b * b < 1.0
    };
    for y in (c.1 - far).floor() as i64..=(c.1 + far).ceil() as i64 {
        for x in (c.0 - far).floor() as i64..=(c.0 + far).ceil() as i64 {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            if within(dx, dy, -0.5) || !within(dx, dy, w + 2.0) {
                continue;
            }
            if within(dx, dy, 0.5) || !within(dx, dy, w + 1.0) {
                put(arr, x, y, OUT, 1.0);
                continue;
            }
            let a = dmath::atan2(dx / r.0.max(1.0), -dy / r.1.max(1.0)).rem_euclid(dmath::TAU) / dmath::TAU;
            let on = a <= hp;
            let rim = !within(dx, dy, w) && !on;
            put(
                arr,
                x,
                y,
                if on {
                    col
                } else if rim {
                    pale
                } else {
                    gone
                },
                1.0,
            );
        }
    }
}

/// Its number, as the picture writes it in a ball, its middle at `c`.
pub(super) fn hp_number(arr: &mut Img<f32>, p: &PictureCtx, k: usize, t: f64, c: P2) {
    let s = format!("{}", (p.hp_at(k, t) * p.hp_x - 1e-6).ceil().max(0.0) as i64);
    let w = text_w(&s, 1.0);
    let at = ((c.0 - w / 2.0).round(), (c.1 - 3.5).round());
    for y in at.1 as i64 - 1..at.1 as i64 + 8 {
        for x in at.0 as i64 - 2..(at.0 + w) as i64 + 2 {
            put(arr, x, y, OUT, 0.8);
        }
    }
    print(arr, &s, at, 1.0, CREAM, 1.0);
}

// ------------------------------------------------------------------ picks

/// The colours of all the picks that are not the one. No red, no orange, no pink.
pub(super) const PICKS: [V3; 8] = [
    [44.0, 200.0, 184.0],
    [252.0, 206.0, 72.0],
    [74.0, 130.0, 230.0],
    [104.0, 192.0, 88.0],
    [244.0, 240.0, 228.0],
    [66.0, 68.0, 90.0],
    [152.0, 96.0, 48.0],
    [166.0, 104.0, 226.0],
];

/// Every pixel of a pick `s` long with its middle at `c`, its point towards `ang` on the picture; `tip`: its point is cream.
pub(super) fn pick_px(c: P2, ang: f64, s: f64, col: V3, tip: bool, mut each: impl FnMut(i64, i64, V3)) {
    let (co, si) = (dmath::cos(ang), dmath::sin(ang));
    // (how far outside it a point is, in lengths: not more than 0 within)
    let wide = |t: f64| {
        let t = t.clamp(0.0, 1.0);
        if t < 0.2 {
            0.42 * (0.72 + 0.28 * dmath::sin(t / 0.2 * 1.57))
        } else {
            let v = (t - 0.2) / 0.8;
            0.42 * (1.0 - v * v * 0.94).max(0.0).sqrt() * (1.0 - 0.12 * v)
        }
    };
    let r = 0.5 * s + 2.0;
    let edge = 1.0 / s;
    for y in (c.1 - r).floor() as i64..=(c.1 + r).ceil() as i64 {
        for x in (c.0 - r).floor() as i64..=(c.0 + r).ceil() as i64 {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            let (u, v) = ((dx * co + dy * si) / s + 0.5, (-dx * si + dy * co) / s);
            let within = (0.0..=1.0).contains(&u) && v.abs() < wide(u);
            if within {
                let d = 0.55 * dx + 0.8 * dy;
                let col = if tip && u > 0.76 {
                    [255.0, 250.0, 232.0]
                } else if d > 0.14 * s {
                    col.map(|v| v * 0.68)
                } else if d < -0.26 * s {
                    col.map(|v| (v * 1.1 + 40.0).min(255.0))
                } else {
                    col
                };
                each(x, y, col);
            } else if u > -edge && u < 1.0 + edge && v.abs() < wide(u) + edge {
                each(x, y, OUT);
            }
        }
    }
}
