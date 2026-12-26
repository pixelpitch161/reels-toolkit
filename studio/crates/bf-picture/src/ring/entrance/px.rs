//! The entrance's drawing tools: hard pixels, a handful of tones to a material, ordered dither between neighbours.
//!
//! A picture is an [`Img<u8>`] of three channels (a frame) or four (a sprite or a still layer, whose opacity is
//! nearly always 0 or 255). Every tool clips to the picture it draws on. Shades are worked out per pixel by small
//! closures over a box, so what stands still is painted once and what moves touches only its own box.

use bf_core::dmath;

use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::pil;

/// A colour, 0 to 255.
pub(in crate::ring) type Px = [u8; 3];
/// The tones of one material, dark to light.
pub(in crate::ring) type Ramp = [Px];

/// The frame's size as the coordinates have it.
pub(in crate::ring) const WI: i32 = W as i32;
pub(in crate::ring) const HI: i32 = H as i32;

const fn bayer_table() -> [[f64; 8]; 8] {
    // the 2 x 2 pattern [[0, 2], [3, 1]] grown three times
    const ADD: [[u32; 2]; 2] = [[0, 2], [3, 1]];
    let mut out = [[0.0; 8]; 8];
    let mut y = 0;
    while y < 8 {
        let mut x = 0;
        while x < 8 {
            let v = 16 * ADD[y & 1][x & 1] + 4 * ADD[(y >> 1) & 1][(x >> 1) & 1] + ADD[y >> 2][x >> 2];
            out[y][x] = (v as f64 + 0.5) / 64.0;
            x += 1;
        }
        y += 1;
    }
    out
}

static BAYER8: [[f64; 8]; 8] = bayer_table();

/// The 8 x 8 ordered-dither threshold of a pixel, above 0 and below 1.
pub(in crate::ring) fn bayer(x: i32, y: i32) -> f64 {
    BAYER8[(y & 7) as usize][(x & 7) as usize]
}

/// A brightness of 0 to 1 as one of a material's tones, dithered between neighbours by `d` (0: hard steps).
pub(in crate::ring) fn tone(v: f64, ramp: &Ramp, d: f64, x: i32, y: i32) -> Px {
    let n = ramp.len();
    let i = (v * n as f64 + (bayer(x, y) - 0.5) * d).floor();
    ramp[(i.max(0.0) as usize).min(n - 1)]
}

/// A smooth brightness in `n` dithered steps.
pub(in crate::ring) fn steps(g: f64, n: f64, x: i32, y: i32) -> f64 {
    (g * n + bayer(x, y) * 0.96).floor() / n
}

/// A colour with fractions, cut to steps of `step` with ordered dither: the look of the whole series.
pub(in crate::ring) fn dither(c: [f64; 3], step: f64, x: i32, y: i32) -> Px {
    c.map(|v| ((v / step + bayer(x, y)).floor() * step).clamp(0.0, 255.0) as u8)
}

pub(in crate::ring) fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

pub(in crate::ring) fn lerp(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}

pub(in crate::ring) fn f3(c: Px) -> [f64; 3] {
    c.map(f64::from)
}

pub(in crate::ring) fn u3(c: [f64; 3]) -> Px {
    c.map(|v| v.clamp(0.0, 255.0) as u8)
}

/// Two colours mixed.
pub(in crate::ring) fn mixc(a: Px, b: Px, k: f64) -> Px {
    std::array::from_fn(|c| lerp(f64::from(a[c]), f64::from(b[c]), k).round().clamp(0.0, 255.0) as u8)
}

/// A colour made darker or lighter.
pub(in crate::ring) fn mul(c: Px, k: f64) -> Px {
    c.map(|v| (f64::from(v) * k).clamp(0.0, 255.0) as u8)
}

/// `1 - (1 - u)^3` on 0..1.
pub(in crate::ring) fn ease_out(u: f64) -> f64 {
    let v = 1.0 - clamp01(u);
    1.0 - v * v * v
}

/// Runs past its end and comes back to it; `s` is by how much.
pub(in crate::ring) fn back_out(u: f64, s: f64) -> f64 {
    let v = clamp01(u) - 1.0;
    v * v * ((s + 1.0) * v + s) + 1.0
}

/// A number from 0 to 1 that belongs to these keys.
pub(in crate::ring) fn rnd(keys: [i64; 3]) -> f64 {
    let mut x = 0x9E37_79B9_7F4A_7C15_u64;
    for k in keys {
        x = (x ^ (k as u64).wrapping_mul(1000)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 29;
    }
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// The colour through `stops` at `v`.
pub(in crate::ring) fn ramp_at(v: f64, stops: &[(f64, Px)]) -> Px {
    let Some(i) = stops.iter().position(|s| v < s.0) else {
        return stops[stops.len() - 1].1;
    };
    if i == 0 {
        return stops[0].1;
    }
    let (a, b) = (stops[i - 1], stops[i]);
    mixc(a.1, b.1, (v - a.0) / (b.0 - a.0))
}

// ---------------------------------------------------------------- a fighter's colour as the hall uses it

fn rgb_to_hsv([r, g, b]: [f64; 3]) -> [f64; 3] {
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = hi - lo;
    if d <= 0.0 {
        return [0.0, 0.0, hi];
    }
    let h = if hi == r {
        (g - b) / d
    } else if hi == g {
        2.0 + (b - r) / d
    } else {
        4.0 + (r - g) / d
    };
    let h = h / 6.0;
    [h - h.floor(), d / hi, hi]
}

fn hsv_to_rgb([h, s, v]: [f64; 3]) -> [f64; 3] {
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i as i64 % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

/// A fighter's colour, never grey: a white one turns to ice or to cream, whichever it leans to.
pub(in crate::ring) fn tinted(c: Px) -> Px {
    let [h, s, _] = rgb_to_hsv(c.map(|v| f64::from(v) / 255.0));
    hsv_to_rgb([h, s.max(0.36), 0.98]).map(|v| (v * 255.0) as u8)
}

/// A fighter's colour as light: bright and clean, and never too dark to read on a black board (a deep blue or a
/// dark green gets paler until it carries).
pub(in crate::ring) fn light_of(c: Px) -> Px {
    let at = |k: f64| mixc(tinted(c), [255, 246, 226], k);
    let lum = |c: Px| f64::from(c[0]) * 0.3 + f64::from(c[1]) * 0.59 + f64::from(c[2]) * 0.11;
    let mut k = 0.28;
    while k < 0.8 && lum(at(k)) < 158.0 {
        k += 0.06;
    }
    at(k)
}

/// Seven tones of one colour, dark to light.
pub(in crate::ring) fn ramp_of(c: Px) -> [Px; 7] {
    let m = f64::from(c.iter().copied().max().unwrap_or(1).max(1));
    let c = c.map(|v| (f64::from(v) * 240.0 / m) as u8);
    let stops = [
        (0.0, mul(c, 0.10)),
        (0.25, mul(c, 0.30)),
        (0.5, mul(c, 0.58)),
        (0.72, mul(c, 0.92)),
        (0.88, mixc(c, [255, 246, 226], 0.45)),
        (1.0, mixc(c, [255, 252, 240], 0.85)),
    ];
    std::array::from_fn(|i| ramp_at(i as f64 / 6.0, &stops))
}

/// Too much light keeps its colour: orange stays orange, and only its heart goes pale.
pub(in crate::ring) fn hold(c: [f64; 3]) -> Px {
    let m = c[0].max(c[1]).max(c[2]);
    if m <= 200.0 {
        return u3(c);
    }
    let k = (200.0 + 55.0 * (1.0 - dmath::exp(-(m - 200.0) / 90.0))) / m;
    let white = (m - 300.0).clamp(0.0, 200.0) * 0.22;
    u3(c.map(|v| v * k + white))
}

// ---------------------------------------------------------------- pixels

/// A new, clear sprite.
pub(in crate::ring) fn sprite(w: usize, h: usize) -> Img<u8> {
    Img::new(w, h, 4)
}

/// One pixel, solid.
pub(in crate::ring) fn put(img: &mut Img<u8>, x: i32, y: i32, c: Px) {
    if x < 0 || y < 0 || x >= img.w as i32 || y >= img.h as i32 {
        return;
    }
    let p = img.px_mut(x as usize, y as usize);
    p[..3].copy_from_slice(&c);
    if let Some(a) = p.get_mut(3) {
        *a = 255;
    }
}

/// A point of light or a snip of paper: one pixel, or 2 x 2.
pub(in crate::ring) fn dot(img: &mut Img<u8>, x: f64, y: f64, c: Px, big: bool) {
    let (x, y) = (x.trunc() as i32, y.trunc() as i32);
    put(img, x, y, c);
    if big {
        put(img, x + 1, y, c);
        put(img, x, y + 1, c);
        put(img, x + 1, y + 1, c);
    }
}

/// A box of pixels, ends exclusive, cut to a picture of `w` by `h`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ring) struct Area {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Area {
    pub(in crate::ring) const FRAME: Area = Area {
        x0: 0,
        y0: 0,
        x1: WI,
        y1: HI,
    };

    pub(in crate::ring) fn new(x0: i32, y0: i32, x1: i32, y1: i32) -> Area {
        Area { x0, y0, x1, y1 }
    }

    /// The box round `(x, y)` that holds everything up to `rx` and `ry` away.
    pub(in crate::ring) fn round(x: f64, y: f64, rx: f64, ry: f64) -> Area {
        Area::new(
            (x - rx).floor() as i32,
            (y - ry).floor() as i32,
            (x + rx).ceil() as i32 + 1,
            (y + ry).ceil() as i32 + 1,
        )
    }

    fn cut(self, w: usize, h: usize) -> Area {
        Area::new(
            self.x0.max(0),
            self.y0.max(0),
            self.x1.min(w as i32),
            self.y1.min(h as i32),
        )
    }
}

/// Paints the pixels of `area` for which `f` has a colour.
pub(in crate::ring) fn paint(img: &mut Img<u8>, area: Area, mut f: impl FnMut(i32, i32) -> Option<Px>) {
    let a = area.cut(img.w, img.h);
    for y in a.y0..a.y1 {
        for x in a.x0..a.x1 {
            if let Some(c) = f(x, y) {
                put(img, x, y, c);
            }
        }
    }
}

/// Changes the pixels of `area`: `f` gets the place and the colour, and gives the new one.
pub(in crate::ring) fn change(img: &mut Img<u8>, area: Area, mut f: impl FnMut(i32, i32, Px) -> Px) {
    let a = area.cut(img.w, img.h);
    for y in a.y0..a.y1 {
        for x in a.x0..a.x1 {
            let p = img.px_mut(x as usize, y as usize);
            let c = f(x, y, [p[0], p[1], p[2]]);
            p[..3].copy_from_slice(&c);
        }
    }
}

/// Lays a sprite on a picture with its top left at `(x, y)`.
pub(in crate::ring) fn paste(img: &mut Img<u8>, sp: &Img<u8>, x: i32, y: i32) {
    debug_assert_eq!(sp.c, 4);
    let (x0, x1) = (x.max(0), (x + sp.w as i32).min(img.w as i32));
    let (y0, y1) = (y.max(0), (y + sp.h as i32).min(img.h as i32));
    if x1 <= x0 {
        return;
    }
    let c = img.c;
    for yy in y0..y1 {
        let s0 = sp.at((x0 - x) as usize, (yy - y) as usize);
        let d0 = img.at(x0 as usize, yy as usize);
        let n = (x1 - x0) as usize;
        let src = &sp.data[s0..s0 + n * 4];
        let dst = &mut img.data[d0..d0 + n * c];
        for (s, d) in src.as_chunks::<4>().0.iter().zip(dst.chunks_exact_mut(c)) {
            match s[3] {
                0 => {}
                255 => {
                    d[..3].copy_from_slice(&s[..3]);
                    if c == 4 {
                        d[3] = 255;
                    }
                }
                a => {
                    let a = u32::from(a);
                    for k in 0..3 {
                        d[k] = ((u32::from(s[k]) * a + u32::from(d[k]) * (255 - a) + 127) / 255) as u8;
                    }
                    if c == 4 {
                        d[3] = (a + u32::from(d[3]) * (255 - a) / 255).min(255) as u8;
                    }
                }
            }
        }
    }
}

/// A sprite with its middle at `x` and its top at `y`.
pub(in crate::ring) fn paste_mid(img: &mut Img<u8>, sp: &Img<u8>, x: f64, y: f64) {
    paste(img, sp, (x - sp.w as f64 / 2.0).round() as i32, y.round() as i32);
}

/// A still layer of the frame, cut to what is painted on it.
#[derive(Clone, Debug)]
pub(in crate::ring) struct Layer {
    pub x: i32,
    pub y: i32,
    pub art: Img<u8>,
}

impl Layer {
    pub(in crate::ring) fn new(full: &Img<u8>) -> Layer {
        let (mut x0, mut y0, mut x1, mut y1) = (full.w, full.h, 0, 0);
        for y in 0..full.h {
            for x in 0..full.w {
                if full.px(x, y)[3] > 0 {
                    x0 = x0.min(x);
                    x1 = x1.max(x + 1);
                    y0 = y0.min(y);
                    y1 = y1.max(y + 1);
                }
            }
        }
        if x1 <= x0 {
            return Layer {
                x: 0,
                y: 0,
                art: sprite(0, 0),
            };
        }
        let mut art = sprite(x1 - x0, y1 - y0);
        for y in y0..y1 {
            let a = full.at(x0, y);
            art.row_mut(y - y0).copy_from_slice(&full.data[a..a + (x1 - x0) * 4]);
        }
        Layer {
            x: x0 as i32,
            y: y0 as i32,
            art,
        }
    }

    pub(in crate::ring) fn lay(&self, img: &mut Img<u8>, (dx, dy): (i32, i32)) {
        paste(img, &self.art, self.x + dx, self.y + dy);
    }
}

/// A picture mirrored left to right.
pub(in crate::ring) fn flip(a: &Img<u8>) -> Img<u8> {
    let mut o = a.clone();
    for y in 0..a.h {
        for x in 0..a.w {
            let i = a.at(a.w - 1 - x, y);
            o.px_mut(x, y).copy_from_slice(&a.data[i..i + a.c]);
        }
    }
    o
}

/// A sprite made `kx` times as wide and `ky` times as high, pixels staying hard.
pub(in crate::ring) fn scaled(sp: &Img<u8>, kx: f64, ky: f64) -> Img<u8> {
    let (w, h) = (
        ((sp.w as f64 * kx).round() as usize).max(1),
        ((sp.h as f64 * ky).round() as usize).max(1),
    );
    let mut o = Img::new(w, h, sp.c);
    for y in 0..h {
        for x in 0..w {
            let i = sp.at(x * sp.w / w, y * sp.h / h);
            o.px_mut(x, y).copy_from_slice(&sp.data[i..i + sp.c]);
        }
    }
    o
}

/// The sprite with a one-pixel outline: one pixel bigger on every side.
pub(in crate::ring) fn outline(sp: &Img<u8>, col: Px) -> Img<u8> {
    let mut o = sprite(sp.w + 2, sp.h + 2);
    paste(&mut o, sp, 1, 1);
    let solid = |x: i32, y: i32| {
        x >= 0 && y >= 0 && x < sp.w as i32 && y < sp.h as i32 && sp.px(x as usize, y as usize)[3] > 127
    };
    for y in 0..o.h as i32 {
        for x in 0..o.w as i32 {
            let (a, b) = (x - 1, y - 1);
            if !solid(a, b) && (solid(a - 1, b) || solid(a + 1, b) || solid(a, b - 1) || solid(a, b + 1)) {
                put(&mut o, x, y, col);
            }
        }
    }
    o
}

/// A filled polygon.
pub(in crate::ring) fn poly(img: &mut Img<u8>, pts: &[(f64, f64)], c: Px) {
    let fill = [c[0], c[1], c[2], 255];
    let n = img.c;
    pil::polygon(img, pts, &fill[..n]);
}

/// A one-pixel line.
pub(in crate::ring) fn line(img: &mut Img<u8>, a: (f64, f64), b: (f64, f64), c: Px) {
    let fill = [c[0], c[1], c[2], 255];
    let n = img.c;
    pil::line(img, &[a, b], &fill[..n], 1);
}

/// A flat picture laid on a four-cornered piece of the frame, in perspective: `quad` is where its top left, top
/// right, bottom right and bottom left go.
pub(in crate::ring) fn warp_quad(out: &mut Img<u8>, tex: &Img<u8>, quad: [(f64, f64); 4]) {
    let (w, h) = (tex.w as f64, tex.h as f64);
    let src = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)];
    let mut m = [[0.0f64; 9]; 8];
    for (i, (&(x, y), &(u, v))) in quad.iter().zip(&src).enumerate() {
        m[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        m[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    // Gauss-Jordan with pivoting
    for i in 0..8 {
        let p = (i..8).fold(i, |a, b| if m[b][i].abs() > m[a][i].abs() { b } else { a });
        m.swap(i, p);
        if m[i][i].abs() < 1e-12 {
            return;
        }
        let d = m[i][i];
        for v in &mut m[i] {
            *v /= d;
        }
        for r in 0..8 {
            if r != i {
                let (k, row) = (m[r][i], m[i]);
                for (v, q) in m[r].iter_mut().zip(row) {
                    *v -= k * q;
                }
            }
        }
    }
    let q: [f64; 8] = std::array::from_fn(|i| m[i][8]);
    let lo = |f: fn(&(f64, f64)) -> f64| quad.iter().map(f).fold(f64::INFINITY, f64::min).floor() as i32 - 1;
    let hi = |f: fn(&(f64, f64)) -> f64| quad.iter().map(f).fold(f64::NEG_INFINITY, f64::max).ceil() as i32 + 1;
    let area = Area::new(lo(|p| p.0), lo(|p| p.1), hi(|p| p.0), hi(|p| p.1));
    paint(out, area, |x, y| {
        let (x, y) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
        let d = q[6] * x + q[7] * y + 1.0;
        let (u, v) = ((q[0] * x + q[1] * y + q[2]) / d, (q[3] * x + q[4] * y + q[5]) / d);
        (u >= 0.0 && u < w && v >= 0.0 && v < h)
            .then(|| tex.px(u as usize, v as usize))
            .filter(|p| p.get(3).is_none_or(|&a| a > 0))
            .map(|p| [p[0], p[1], p[2]])
    });
}

// ---------------------------------------------------------------- light

/// Adds a round, soft light, banded and dithered.
pub(in crate::ring) fn glow(img: &mut Img<u8>, x: f64, y: f64, r: f64, col: Px, k: f64, n: f64) {
    if k <= 0.0 {
        return;
    }
    change(img, Area::round(x, y, r, r), |px, py, c| {
        let (dx, dy) = ((f64::from(px) - x) / r, (f64::from(py) - y) / r);
        let d2 = dx * dx + dy * dy;
        if d2 >= 1.0 {
            return c;
        }
        let g = 1.0 - d2.sqrt();
        let g = (g * g * k * n + bayer(px, py) * 0.95).floor() / n;
        if g <= 0.0 {
            return c;
        }
        std::array::from_fn(|i| (f64::from(c[i]) + g * f64::from(col[i])).min(255.0) as u8)
    });
}

/// One glass bulb of radius `r`: `on` from 0 (dead glass) to 1 (lit).
pub(in crate::ring) fn bulb(img: &mut Img<u8>, x: i32, y: i32, r: f64, col: Px, on: f64) {
    let o = (on * 4.0).round() / 4.0;
    let n = (r + 0.35).ceil() as i32;
    let rim = mul(mixc([34, 24, 28], col, o), if o > 0.0 { 0.72 } else { 1.0 });
    let core = mixc([58, 44, 48], mixc(col, [255, 252, 236], 0.34), o);
    for dy in -n..=n {
        for dx in -n..=n {
            let (fx, fy) = (f64::from(dx), f64::from(dy));
            if fx * fx + fy * fy > (r + 0.35) * (r + 0.35) {
                continue;
            }
            let near = |s: f64, lim: f64| (fx + s) * (fx + s) + (fy + s) * (fy + s) <= lim * lim;
            let c = if o > 0.6 && near(0.5, r * 0.3) {
                [255, 254, 244]
            } else if o <= 0.6 && r >= 2.0 && dx == -1 && dy == -1 {
                mixc([92, 78, 84], [255, 240, 220], o)
            } else if near(0.3, r * 0.62) {
                core
            } else {
                rim
            };
            put(img, x + dx, y + dy, c);
        }
    }
}

/// A camera's flash in the crowd: a hard four-pointed star with a small halo, never bigger than its spot.
pub(in crate::ring) fn star(img: &mut Img<u8>, x: f64, y: f64, r: i32, col: Px, k: f64) {
    if r < 1 {
        return;
    }
    glow(img, x, y, f64::from(r) * 2.6, mul(col, 0.75), 0.8 * k, 5.0);
    let (x, y) = (x as i32, y as i32);
    for i in -r..=r {
        let a = f64::from(i.abs());
        let half = if a > f64::from(r) * 0.45 { 0 } else { 1 };
        for j in -half..=half {
            put(img, x + i, y + j, col);
            put(img, x + j, y + i, col);
        }
    }
}

/// Drifting smoke: a soft pattern of 0 to 1, twice as wide as the frame, that joins itself on every side.
#[derive(Clone, Debug)]
pub(in crate::ring) struct Smoke {
    d: Vec<f32>,
}

impl Smoke {
    pub(in crate::ring) const SPAN: i32 = 2 * WI;

    /// `scales`: how wide and how high the wisps are, big to small, and how much each counts.
    pub(in crate::ring) fn new(seed: i64, scales: [(usize, usize, f64); 3]) -> Smoke {
        let (w, h) = (Self::SPAN as usize, H);
        let mut sum = vec![0.0f64; w * h];
        for (j, &(sx, sy, k)) in scales.iter().enumerate() {
            let mut n: Vec<f64> = (0..w * h).map(|i| rnd([seed, j as i64, i as i64]) - 0.5).collect();
            // three box blurs make a round one
            for _ in 0..3 {
                blur_wrap(&mut n, w, h, sx.max(1), true);
                blur_wrap(&mut n, w, h, sy.max(1), false);
            }
            let spread = (n.iter().map(|v| v * v).sum::<f64>() / n.len() as f64)
                .sqrt()
                .max(1e-12);
            for (s, v) in sum.iter_mut().zip(&n) {
                *s += k * v / spread;
            }
        }
        let (lo, hi) = sum.iter().fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        let d = sum
            .iter()
            .map(|v| clamp01(((v - lo) / (hi - lo) - 0.30) / 0.45) as f32)
            .collect();
        Smoke { d }
    }

    pub(in crate::ring) fn at(&self, x: i32, y: i32) -> f64 {
        let (x, y) = (x.rem_euclid(Self::SPAN) as usize, y.rem_euclid(HI) as usize);
        f64::from(self.d[y * Self::SPAN as usize + x])
    }
}

/// One box blur of half-width `r` along the rows or the columns of a picture that joins itself.
fn blur_wrap(d: &mut [f64], w: usize, h: usize, r: usize, rows: bool) {
    let (n, lines) = if rows { (w, h) } else { (h, w) };
    let at = |line: usize, i: usize| if rows { line * w + i } else { i * w + line };
    let span = (2 * r + 1) as f64;
    let mut buf = vec![0.0; n];
    for l in 0..lines {
        for (i, b) in buf.iter_mut().enumerate() {
            *b = d[at(l, i)];
        }
        let mut s: f64 = (0..=2 * r).map(|i| buf[(i + n * (r / n + 1) - r) % n]).sum();
        for i in 0..n {
            d[at(l, i)] = s / span;
            s += buf[(i + r + 1) % n] - buf[(i + n * (r / n + 1) - r) % n];
        }
    }
}

/// Moves a frame-size picture by whole pixels; what is uncovered repeats the edge.
pub(in crate::ring) fn shifted(src: &Rgb8, (dx, dy): (i32, i32)) -> Rgb8 {
    if (dx, dy) == (0, 0) {
        return src.clone();
    }
    let mut o = src.clone();
    for y in 0..src.h as i32 {
        let sy = (y - dy).clamp(0, src.h as i32 - 1) as usize;
        for x in 0..src.w as i32 {
            let sx = (x - dx).clamp(0, src.w as i32 - 1) as usize;
            let i = src.at(sx, sy);
            o.px_mut(x as usize, y as usize).copy_from_slice(&src.data[i..i + 3]);
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tones_are_the_materials_own() {
        let ramp = [[1, 1, 1], [2, 2, 2], [3, 3, 3], [4, 4, 4]];
        for y in 0..8 {
            for x in 0..8 {
                for i in 0..=40 {
                    assert!(ramp.contains(&tone(f64::from(i) / 20.0 - 0.5, &ramp, 0.85, x, y)));
                }
                // a brightness in the middle of a step is one flat colour
                assert_eq!(tone(0.375, &ramp, 0.85, x, y), [2, 2, 2]);
            }
        }
    }

    #[test]
    fn the_dither_has_every_threshold_once() {
        let mut seen: Vec<i64> = (0..64).map(|i| (bayer(i % 8, i / 8) * 64.0) as i64).collect();
        seen.sort_unstable();
        assert_eq!(seen, (0..64).collect::<Vec<_>>());
    }

    #[test]
    fn a_picture_on_its_own_corners_is_itself() {
        let mut tex = sprite(6, 4);
        for y in 0..4 {
            for x in 0..6 {
                put(&mut tex, x, y, [x as u8 * 40, y as u8 * 60, 9]);
            }
        }
        let mut out = sprite(6, 4);
        warp_quad(&mut out, &tex, [(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (0.0, 4.0)]);
        assert_eq!(out, tex);
    }

    #[test]
    fn smoke_joins_itself_and_has_dark_and_light() {
        let s = Smoke::new(3, [(20, 7, 1.0), (9, 4, 0.55), (4, 2, 0.25)]);
        assert_eq!(s.at(-1, 5), s.at(Smoke::SPAN - 1, 5));
        let n = s.d.len() as f32;
        let mean = s.d.iter().sum::<f32>() / n;
        assert!((0.2..0.8).contains(&mean), "{mean}");
        assert!(s.d.contains(&0.0) && s.d.contains(&1.0));
    }

    #[test]
    fn every_fighters_light_can_be_read_on_black() {
        for c in [[18, 24, 90], [6, 60, 30], [250, 250, 250], [120, 10, 30]] {
            let l = light_of(c);
            assert!(f64::from(l[0]) * 0.3 + f64::from(l[1]) * 0.59 + f64::from(l[2]) * 0.11 > 150.0);
        }
    }
}
