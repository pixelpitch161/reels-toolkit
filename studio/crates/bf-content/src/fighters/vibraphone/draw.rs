//! The Vibraphone's drawing kit, shared by its four moves: its sprites (`sprites.txt`: the nightcap, the sheep, the wolf),
//! yarn, mallets, bars laid in the ring, z's, words, dust. Everything here draws straight over the picture: what lies in
//! front of what is the painter's order ([`super::look`]).
//!
//! The light comes from the top left. Outlines are a dark blue, one pixel; what must be seen on a dark floor too gets a
//! pale line round that ([`Put::pale`]).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use bf_core::dmath::{self, TAU};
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

pub(super) const INK: V3 = [10.0, 20.0, 38.0];
pub(super) const WHITE: V3 = [255.0, 255.0, 255.0];
pub(super) const CREAM: V3 = [255.0, 250.0, 240.0];
/// Yarn: its light, its shade, the line of its winding.
pub(super) const WOOL: V3 = [250.0, 246.0, 238.0];
pub(super) const WOOL_SHADE: V3 = [222.0, 214.0, 220.0];
pub(super) const WOOL_LINE: V3 = [176.0, 164.0, 186.0];
/// The nightcap's stripes, light and dark, and its petrol, light and dark.
pub(super) const BLUSH: V3 = [255.0, 210.0, 210.0];
pub(super) const BLUSH_SHADE: V3 = [205.0, 140.0, 150.0];
pub(super) const PETROL: V3 = [0.0, 84.0, 100.0];
/// The mallet's rattan: light, wood, shade.
pub(super) const CANE: [V3; 3] = [[238.0, 206.0, 150.0], [200.0, 152.0, 92.0], [128.0, 84.0, 50.0]];
/// The road's aluminium: the top, its bright edge, its dark front.
pub(super) const STEEL: [V3; 3] = [[176.0, 190.0, 198.0], [236.0, 242.0, 246.0], [84.0, 100.0, 116.0]];
/// The dream's rose-anodised bars, the same way. (A little deeper than they look: the ring's light lies on them, and a bar
/// that is lit has to be the bright one.)
pub(super) const ROSE: [V3; 3] = [[214.0, 152.0, 168.0], [252.0, 214.0, 220.0], [118.0, 60.0, 92.0]];
/// A bar that sounds: its top and its front.
pub(super) const LIT: [V3; 2] = [[255.0, 250.0, 240.0], [205.0, 140.0, 150.0]];

/// A health ring's width round a ball.
pub(super) const RING: f64 = 7.0;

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
    let u = u.clamp(0.0, 1.0);
    let w = u - 1.0;
    1.0 + 2.7 * w * w * w + 1.7 * w * w
}

pub(super) fn dirv(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

pub(super) fn dist(a: P2, b: P2) -> f64 {
    dmath::hypot(b.0 - a.0, b.1 - a.1)
}

/// `p` and a step of `r` pixels along `th` (radians on the picture, 0 to the right, down is plus).
pub(super) fn polar(p: P2, th: f64, r: f64) -> P2 {
    (p.0 + r * dmath::cos(th), p.1 + r * dmath::sin(th))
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

/// A throw from `a` to `b`, `lift` pixels over the straight way at its middle.
pub(super) fn arc(a: P2, b: P2, lift: f64, u: f64) -> P2 {
    let p = lerp_p(a, b, u);
    (p.0, p.1 - 4.0 * lift * u * (1.0 - u))
}

/// A spring let go at 0: 1 and swinging to nothing, `hz` times a second.
pub(super) fn spring(age: f64, hz: f64, damp: f64) -> f64 {
    if age < 0.0 {
        return 0.0;
    }
    dmath::exp(-damp * age) * dmath::cos(TAU * hz * age)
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

/// One pixel darker or lighter, to `k` of what it is.
pub(super) fn dim(arr: &mut Img<f32>, x: i64, y: i64, k: f64) {
    if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
        return;
    }
    let i = (y as usize * W + x as usize) * 3;
    for d in &mut arr.data[i..i + 3] {
        *d = (f64::from(*d) * k) as f32;
    }
}

/// Every pixel of an oval, with how far from its middle it is (0 to 1, squared).
pub(super) fn round(c: P2, rx: f64, ry: f64, mut each: impl FnMut(i64, i64, f64)) {
    if rx <= 0.0 || ry <= 0.0 || !(c.0.is_finite() && c.1.is_finite()) {
        return;
    }
    let (y0, y1) = ((c.1 - ry).floor().max(0.0), (c.1 + ry).ceil().min(H as f64));
    let (x0, x1) = ((c.0 - rx).floor().max(0.0), (c.0 + rx).ceil().min(W as f64));
    for y in y0 as i64..=y1 as i64 {
        for x in x0 as i64..=x1 as i64 {
            let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
            let d = dx * dx + dy * dy;
            if d <= 1.0 {
                each(x, y, d);
            }
        }
    }
}

/// A filled oval.
pub(super) fn oval(arr: &mut Img<f32>, c: P2, rx: f64, ry: f64, col: V3, a: f64) {
    round(c, rx, ry, |x, y, _| put(arr, x, y, col, a));
}

/// A soft dark oval: a shadow, `k` dark at its middle.
pub(super) fn shadow(arr: &mut Img<f32>, c: P2, rx: f64, ry: f64, k: f64) {
    // two steps, like the ring's own shadows
    round(c, rx, ry, |x, y, d| {
        dim(arr, x, y, 1.0 - if d < 0.55 { k } else { 0.6 * k })
    });
}

/// A line `w` pixels thick.
pub(super) fn line(arr: &mut Img<f32>, p: P2, q: P2, w: f64, col: V3, a: f64) {
    along(p, q, w, |x, y, _, _| put(arr, x, y, col, a));
}

/// Every pixel of a line `w` pixels thick: how far along it lies (0 to 1), and how far to its left (-1 to 1).
pub(super) fn along(p: P2, q: P2, w: f64, mut each: impl FnMut(i64, i64, f64, f64)) {
    let hw = w / 2.0;
    let (x0, x1) = (p.0.min(q.0) - hw - 1.0, p.0.max(q.0) + hw + 1.0);
    let (y0, y1) = (p.1.min(q.1) - hw - 1.0, p.1.max(q.1) + hw + 1.0);
    if !(x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite()) {
        return;
    }
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let l2 = (dx * dx + dy * dy).max(1e-9);
    let l = l2.sqrt();
    for y in y0.max(0.0) as i64..=(y1.min(H as f64) as i64) {
        for x in x0.max(0.0) as i64..=(x1.min(W as f64) as i64) {
            let (cx, cy) = (x as f64 + 0.5 - p.0, y as f64 + 0.5 - p.1);
            let u = ((cx * dx + cy * dy) / l2).clamp(0.0, 1.0);
            let (ex, ey) = (cx - dx * u, cy - dy * u);
            if ex * ex + ey * ey <= hw * hw {
                each(x, y, u, (cx * dy - cy * dx) / l / hw.max(1e-9));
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

// ------------------------------------------------------------------ sprites

/// A picture in letters from `sprites.txt`, each letter a colour of its palette. Every one faces right.
#[derive(Clone, Debug)]
pub(super) struct Sprite {
    pub(super) w: usize,
    pub(super) h: usize,
    px: Vec<u8>,
}

/// The sprites by name, and the palette.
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
            if let Some(rest) = row.strip_prefix("; ") {
                // "; A = 255,210,210"
                if let Some((key, col)) = rest.split_once(" = ")
                    && key.len() == 1
                {
                    let c: Vec<f64> = col.split(',').filter_map(|v| v.trim().parse().ok()).collect();
                    if let [r, g, b_] = c[..] {
                        b.ink.insert(key.as_bytes()[0], [r, g, b_]);
                    }
                }
            } else if let Some(rest) = row.strip_prefix("# ") {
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

/// How a sprite is laid on the picture: its scale across and down, mirrored to face left, turned (radians), how
/// see-through, with a pale line round its outline, and what becomes of its colours.
#[derive(Clone, Copy)]
pub(super) struct Put<'a> {
    pub(super) k: P2,
    pub(super) left: bool,
    pub(super) th: f64,
    pub(super) a: f64,
    pub(super) pale: bool,
    /// Its letter and that letter's colour, to the colour drawn (`None`: not drawn).
    pub(super) tone: Option<&'a dyn Fn(u8, V3) -> Option<V3>>,
}

impl Default for Put<'_> {
    fn default() -> Self {
        Put {
            k: (1.0, 1.0),
            left: false,
            th: 0.0,
            a: 1.0,
            pale: false,
            tone: None,
        }
    }
}

impl Sprite {
    fn letter(&self, x: i64, y: i64) -> u8 {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return b'.';
        }
        self.px[y as usize * self.w + x as usize]
    }

    /// The sprite with its middle at `c`.
    pub(super) fn draw(&self, arr: &mut Img<f32>, c: P2, o: &Put<'_>) {
        let ink = &book().ink;
        let (sw, sh) = (self.w as f64 * o.k.0, self.h as f64 * o.k.1);
        if sw < 0.5 || sh < 0.5 || o.a <= 0.0 {
            return;
        }
        // (whole pixels, so that nothing crawls when it only slides)
        let turned = o.th.abs() > 1e-6;
        let c = if turned {
            c
        } else {
            ((c.0 - sw / 2.0).round() + sw / 2.0, (c.1 - sh / 2.0).round() + sh / 2.0)
        };
        let (co, si) = (dmath::cos(o.th), dmath::sin(o.th));
        let r = if turned { 0.5 * dmath::hypot(sw, sh) } else { 0.0 };
        let (hx, hy) = if turned { (r, r) } else { (sw / 2.0, sh / 2.0) };
        let at = |x: i64, y: i64| -> u8 {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            let (u, v) = (dx * co + dy * si, -dx * si + dy * co);
            let u = if o.left { -u } else { u };
            self.letter(
                ((u + sw / 2.0) / o.k.0).floor() as i64,
                ((v + sh / 2.0) / o.k.1).floor() as i64,
            )
        };
        for y in (c.1 - hy - 1.0).floor() as i64..=(c.1 + hy + 1.0).ceil() as i64 {
            for x in (c.0 - hx - 1.0).floor() as i64..=(c.0 + hx + 1.0).ceil() as i64 {
                let l = at(x, y);
                if l == b'.' {
                    if o.pale
                        && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .iter()
                            .any(|&(i, j)| at(x + i, y + j) == b'O')
                    {
                        put(arr, x, y, WOOL_LINE, 0.9 * o.a);
                    }
                    continue;
                }
                let col = ink.get(&l).copied().unwrap_or(INK);
                if let Some(col) = o.tone.map_or(Some(col), |f| f(l, col)) {
                    put(arr, x, y, col, o.a);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ yarn, mallets, the cap

/// A yarn head or a ball of yarn: `r` pixels, wound in slanted lines that turn with `roll` (radians), squashed across and
/// down by `k`.
pub(super) fn yarn(arr: &mut Img<f32>, c: P2, r: f64, roll: f64, k: P2, a: f64) {
    if r < 1.0 {
        return;
    }
    let c = (c.0.round(), c.1.round());
    let (rx, ry) = (r * k.0, r * k.1);
    round(c, rx + 1.0, ry + 1.0, |x, y, _| put(arr, x, y, INK, a));
    // the windings: a line every five pixels or so, and across them a second lay that shows at one side
    let gap = (r / 3.2).clamp(3.0, 7.0);
    let (co, si) = (dmath::cos(roll + 0.95), dmath::sin(roll + 0.95));
    round(c, rx, ry, |x, y, d| {
        let (dx, dy) = ((x as f64 + 0.5 - c.0) / k.0, (y as f64 + 0.5 - c.1) / k.1);
        let (u, v) = (dx * co + dy * si, -dx * si + dy * co);
        // the lay bends with the ball
        let bend = u + 0.18 * v * v / r;
        let second = v > 0.45 * r;
        let w = if second { (v + 0.2 * u) / gap } else { bend / gap };
        let on = w.rem_euclid(1.0) < 1.0 / gap.max(1.0) + 0.06;
        let low = (dx * 0.5 + dy * 0.86) / r;
        let base = if low > 0.42 || d > 0.86 && low > -0.1 {
            WOOL_SHADE
        } else {
            WOOL
        };
        let col = if on {
            mix(WOOL_LINE, base, if low < -0.5 { 0.35 } else { 0.0 })
        } else {
            base
        };
        put(arr, x, y, col, a);
    });
}

/// A stick of rattan from `p` to `q`, `w` pixels thick, outlined and lit.
pub(super) fn cane(arr: &mut Img<f32>, p: P2, q: P2, w: f64, a: f64) {
    line(arr, p, q, w + 2.0, INK, a);
    // the lit side is the one that looks up or left
    let up = if (q.0 - p.0).abs() > (q.1 - p.1).abs() {
        if q.0 > p.0 { 1.0 } else { -1.0 }
    } else if q.1 > p.1 {
        -1.0
    } else {
        1.0
    };
    along(p, q, w, |x, y, _, s| {
        let s = s * up;
        let col = if s > 0.35 {
            CANE[0]
        } else if s > -0.35 {
            CANE[1]
        } else {
            CANE[2]
        };
        put(arr, x, y, col, a);
    });
}

/// A mallet: its stick from the grip to the middle of its yarn head of `r` pixels.
pub(super) fn mallet(arr: &mut Img<f32>, grip: P2, head: P2, w: f64, r: f64, roll: f64) {
    cane(arr, grip, head, w, 1.0);
    yarn(arr, head, r, roll, (1.0, 1.0), 1.0);
}

/// The nightcap, its brim's middle at `c`, `k` times its size (28 px wide), its tip to the right or the left, turned by
/// `th`, squashed down by `sq` (1: not at all).
pub(super) fn cap(arr: &mut Img<f32>, c: P2, k: f64, left: bool, th: f64, sq: f64) {
    let s = sprite("NIGHTCAP_28");
    // its brim is the sprite's rows 16 to 22, and its band's middle a little left of the sprite's
    let (bx, by) = (if left { 3.5 } else { -3.5 } * k, 8.0 * k * sq);
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    let mid = (c.0 - (bx * co - by * si), c.1 - (bx * si + by * co));
    s.draw(
        arr,
        mid,
        &Put {
            k: (k, k * sq),
            left,
            th,
            pale: true,
            ..Put::default()
        },
    );
}

/// One z, `s` pixels high, its middle at `c`: cream with a dark edge.
pub(super) fn zed(arr: &mut Img<f32>, c: P2, s: f64, a: f64) {
    let (h, w) = (s / 2.0, 0.44 * s);
    let t = (s / 4.5).max(1.6);
    let pts = [
        (c.0 - w, c.1 - h),
        (c.0 + w, c.1 - h),
        (c.0 - w, c.1 + h),
        (c.0 + w, c.1 + h),
    ];
    for (e, col) in [(2.4, INK), (0.0, CREAM)] {
        for (i, j) in [(0, 1), (1, 2), (2, 3)] {
            line(arr, pts[i], pts[j], t + e, col, a);
        }
    }
}

// ------------------------------------------------------------------ bars laid in the ring

/// A metal bar in the ring: its middle, the way across it (the road's way), how long and how wide it is and how high its
/// underside lies (ring units), its colours (top, bright edge, front), and how it moves.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bar {
    pub(super) c: W2,
    pub(super) u: W2,
    pub(super) len: f64,
    pub(super) wide: f64,
    pub(super) h: f64,
    pub(super) col: [V3; 3],
    /// How far it has flipped over its far edge (radians, 0 flat), lit up (0 to 1), and bent down in its middle (units).
    pub(super) flip: f64,
    pub(super) lit: f64,
    pub(super) bend: f64,
    pub(super) a: f64,
}

/// How thick a bar is.
pub(super) const THICK: f64 = 0.1;

impl Bar {
    /// A flat steel bar on the floor.
    pub(super) fn road(c: W2, u: W2, len: f64, wide: f64) -> Bar {
        Bar {
            c,
            u,
            len,
            wide,
            h: 0.03,
            col: STEEL,
            flip: 0.0,
            lit: 0.0,
            bend: 0.0,
            a: 1.0,
        }
    }

    /// The point `along` its length (-1 to 1) and `across` it (-1 to 1), at its top (`up` 1) or its underside (0).
    pub(super) fn at(&self, cam: &Cam, along: f64, across: f64, up: f64) -> P2 {
        let side = [-self.u[1], self.u[0]];
        let half = self.wide / 2.0;
        // it turns over its far edge
        let (co, si) = (dmath::cos(self.flip), dmath::sin(self.flip));
        let d = (1.0 - across) * half;
        let (d, h) = (d * co + up * THICK * si, d * si + up * THICK * co);
        let go = half - d;
        let sag = self.bend * (1.0 - along * along);
        let l = along * self.len / 2.0;
        px(
            cam,
            [
                self.c[0] + self.u[0] * go + side[0] * l,
                self.c[1] + self.u[1] * go + side[1] * l,
            ],
            (self.h + h - sag).max(0.0),
        )
    }

    /// Its shadow on the floor.
    pub(super) fn shadow(&self, arr: &mut Img<f32>, cam: &Cam) {
        let mut flat = *self;
        flat.h = 0.0;
        flat.flip = 0.0;
        flat.bend = 0.0;
        let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(l, w)| {
            let p = flat.at(cam, l, w * dmath::cos(self.flip).abs().max(0.25), 0.0);
            (p.0 + 1.0 + 6.0 * self.h, p.1 + 2.0 + 4.0 * self.h)
        });
        let k = 1.0 - 0.4 * self.a;
        spans(&q, |x, y| dim(arr, x, y, k));
    }

    /// The bar.
    pub(super) fn draw(&self, arr: &mut Img<f32>, cam: &Cam) {
        const N: usize = 6;
        let parts = if self.bend.abs() > 1e-6 { N } else { 1 };
        let xs: Vec<f64> = (0..=parts).map(|i| -1.0 + 2.0 * i as f64 / parts as f64).collect();
        let run = |across: f64, up: f64| -> Vec<P2> { xs.iter().map(|&l| self.at(cam, l, across, up)).collect() };
        let (near, far) = (run(-1.0, 1.0), run(1.0, 1.0));
        let ring = |a: &[P2], b: &[P2]| -> Vec<P2> { a.iter().copied().chain(b.iter().rev().copied()).collect() };
        let top = ring(&near, &far);
        // whichever sides look at the camera: its two long ones and its two ends
        let (near0, far0) = (run(-1.0, 0.0), run(1.0, 0.0));
        let ends = |i: usize| vec![near[i], far[i], far0[i], near0[i]];
        let sides = [ring(&near, &near0), ring(&far, &far0), ends(0), ends(parts)];
        let hue = |c: V3, lit: V3| mix(c, lit, self.lit);
        for s in &sides {
            edge(arr, s, 2.0, INK, self.a);
        }
        edge(arr, &top, 2.4, INK, self.a);
        for s in &sides {
            fill(arr, s, hue(self.col[2], LIT[1]), self.a);
        }
        // (seen from below while it turns over)
        let area: f64 = (0..top.len())
            .map(|i| {
                let (p, q) = (top[i], top[(i + 1) % top.len()]);
                p.0 * q.1 - q.0 * p.1
            })
            .sum();
        let flat: f64 = {
            let mut b = *self;
            b.flip = 0.0;
            let q = [
                b.at(cam, -1.0, -1.0, 1.0),
                b.at(cam, 1.0, -1.0, 1.0),
                b.at(cam, 1.0, 1.0, 1.0),
            ];
            (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[2].0 - q[0].0) * (q[1].1 - q[0].1)
        };
        let under = area * flat < 0.0;
        let face = if under {
            mix(self.col[2], self.col[0], 0.35)
        } else {
            self.col[0]
        };
        fill(arr, &top, hue(face, LIT[0]), self.a);
        if under {
            return;
        }
        // a sheen: a band of light across its length, and the bright edge at the side the light comes from
        let sheen = [-0.34, -0.12].map(|l| (self.at(cam, l - 0.05, -1.0, 1.0), self.at(cam, l + 0.05, 1.0, 1.0)));
        fill(
            arr,
            &[sheen[0].0, sheen[1].0, sheen[1].1, sheen[0].1],
            hue(mix(self.col[0], self.col[1], 0.55), LIT[0]),
            self.a,
        );
        let mid = |v: &[P2]| lerp_p(v[0], v[v.len() - 1], 0.5);
        let (mn, mf) = (mid(&near), mid(&far));
        let lit_side = if mn.0 + mn.1 < mf.0 + mf.1 { &near } else { &far };
        let inset = |p: P2, to: P2| {
            let d = dist(p, to).max(1e-6);
            lerp_p(p, to, (1.2 / d).min(0.5))
        };
        let other = if std::ptr::eq(lit_side, &raw const near) {
            &far
        } else {
            &near
        };
        for i in 0..parts {
            line(
                arr,
                inset(lit_side[i], other[i]),
                inset(lit_side[i + 1], other[i + 1]),
                1.8,
                hue(self.col[1], WHITE),
                self.a,
            );
        }
        // the cord's holes
        for l in [-0.56, 0.56] {
            let p = self.at(cam, l, 0.0, 1.0);
            oval(arr, (p.0, p.1 + 0.6), 2.4, 1.7, hue(self.col[1], WHITE), 0.8 * self.a);
            oval(arr, p, 2.0, 1.5, INK, self.a);
        }
    }
}

// ------------------------------------------------------------------ words, sparks, dust

/// How wide a text is.
pub(super) fn text_w(s: &str, sc: i64) -> i64 {
    6 * sc * s.chars().count() as i64 - sc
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
/// `c`, `sc` pixels a font pixel, `k` times that size, kept on the picture.
pub(super) fn word(arr: &mut Img<f32>, s: &str, c: P2, sc: i64, k: f64, col: [V3; 2], a: f64) {
    if a <= 0.01 || k <= 0.05 {
        return;
    }
    let e = 1.0 + (sc as f64 * k / 2.0).max(1.0);
    let cell = sc as f64 * k;
    let (w, h) = (text_w(s, sc) as f64 * k, 7.0 * cell);
    let keep = |v: f64, half: f64, most: f64| v.clamp(half.min(most / 2.0), (most - half).max(most / 2.0));
    let c = (
        keep(c.0, w / 2.0 + e + 1.0, W as f64),
        keep(c.1, h / 2.0 + e + 1.0, H as f64),
    );
    let (x0, y0) = (c.0 - w / 2.0, c.1 - h / 2.0);
    let mut cells: Vec<(f64, f64, usize)> = Vec::new();
    for (i, ch) in s.chars().enumerate() {
        let Some(g) = letter(ch) else { continue };
        for (gy, row) in g.iter().enumerate() {
            for (gx, &on) in row.iter().enumerate() {
                if on {
                    cells.push((x0 + (i as f64 * 6.0 + gx as f64) * cell, y0 + gy as f64 * cell, gy));
                }
            }
        }
    }
    let mut rect = |x: f64, y: f64, g: f64, col: V3, a: f64| {
        for yy in (y - g).round() as i64..(y + cell + g).round() as i64 {
            for xx in (x - g).round() as i64..(x + cell + g).round() as i64 {
                put(arr, xx, yy, col, a);
            }
        }
    };
    if a > 0.99 {
        for &(x, y, _) in &cells {
            rect(x, y, e + 1.0, CREAM, 1.0);
        }
        for &(x, y, _) in &cells {
            rect(x, y, e, INK, 1.0);
        }
    }
    for &(x, y, row) in &cells {
        rect(x, y, 0.0, if row < 3 { col[0] } else { col[1] }, a);
    }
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

/// A four-pointed glint, `r` pixels from its middle to a long point.
pub(super) fn glint(arr: &mut Img<f32>, c: P2, r: f64, a: f64) {
    let (x, y) = (c.0.round() as i64, c.1.round() as i64);
    for i in -(r.ceil() as i64)..=r.ceil() as i64 {
        let u = a * (1.0 - (i.abs() as f64) / (r + 1.0));
        put(arr, x + i, y, WHITE, u);
        put(arr, x, y + i, WHITE, u);
        if i.abs() as f64 <= 0.45 * r {
            for s in [-1, 1] {
                put(arr, x + i, y + s, WHITE, 0.7 * u);
                put(arr, x + s, y + i, WHITE, 0.7 * u);
            }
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

/// A puff of dust or fluff: a disc with a darker foot, `r` pixels, paler as it goes. `col`: its middle tone.
pub(super) fn puff(arr: &mut Img<f32>, c: P2, r: f64, col: V3, a: f64) {
    if r < 0.8 || a <= 0.02 {
        return;
    }
    oval(arr, c, r + 1.0, r + 1.0, mix(col, INK, 0.5), 0.45 * a);
    oval(arr, c, r, r, col, 0.9 * a);
    oval(
        arr,
        (c.0 - 0.25 * r, c.1 - 0.3 * r),
        0.62 * r,
        0.6 * r,
        mix(col, WHITE, 0.6),
        0.9 * a,
    );
}

/// Dust.
pub(super) const DUST: V3 = [196.0, 188.0, 204.0];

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
        puff(arr, c, r, DUST, 1.0 - u * u * u);
    }
}

/// Tufts of wool thrown up from `c` on the picture, `age` seconds ago: `n` of them, drifting down.
pub(super) fn tufts(arr: &mut Img<f32>, c: P2, age: f64, n: usize, seed: u64) {
    const LIFE: f64 = 0.9;
    if !(0.0..LIFE).contains(&age) {
        return;
    }
    let u = age / LIFE;
    for i in 0..n {
        let s = seed + 11 * i as u64;
        let g = (i as f64 + rnd(s, 1)) / n as f64 * TAU;
        let v = 60.0 + 90.0 * rnd(s, 2);
        // quick out, then it hangs and sinks, swaying
        let go = 1.0 - dmath::exp(-5.0 * age);
        let sway = 4.0 * dmath::sin(7.0 * age + 6.0 * rnd(s, 3));
        let p = (
            c.0 + v * 0.36 * go * dmath::cos(g) + sway * u,
            c.1 + v * 0.26 * go * dmath::sin(g) - 14.0 * go + 40.0 * age * age,
        );
        puff(
            arr,
            p,
            (2.2 + 2.6 * rnd(s, 4)) * (1.0 - 0.5 * u),
            WOOL,
            1.0 - ss(0.6, 1.0, u),
        );
    }
}
