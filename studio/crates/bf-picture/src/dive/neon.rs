//! The screen's own drawing: neon and glass at a festival. Dark see-through plates with a thin lit edge and a glow in
//! their side's colour ([`Plate`]), halos ([`halo`]), beat pips ([`pip`]), words of lit cells as an LED sign writes
//! them ([`Sign`]), a sheen that crosses a plate once ([`sheen`]) and glowing stars ([`star`]). The top bar
//! ([`super::hud`]), the side banner ([`super::banner`]) and the cards ([`super::cards`]) are made of these.
//!
//! A glow falls off in five bands with a dither between them, as Boxing's glows do ([`crate::raster::glow_kernel`]).
//! Everything draws on any [`Surface`]: the finished picture, or a layer of the top bar's that breaks off.

use bf_core::dmath;

use super::pen::{INK, mix};
use super::runs;
use crate::bold::px::{self, Surface};
use crate::camera::V3;
use crate::font;
use crate::img::Img;

const WHITE: V3 = [255.0; 3];
/// How many bands a glow falls off in.
const BANDS: f64 = 5.0;
/// The order of the dither between two bands.
const BAYER: [[f64; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

/// `v` (0 to 1) held to a glow's bands, dithered at pixel `(x, y)`.
pub(super) fn banded(v: f64, x: i32, y: i32) -> f64 {
    let d = (BAYER[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0;
    ((v * BANDS + d).floor() / BANDS).clamp(0.0, 1.0)
}

/// The WCAG contrast ratio of two colours (0-255 sRGB): the lighter's relative luminance plus 0.05 over the
/// darker's, 1 to 21.
pub(super) fn contrast(a: V3, b: V3) -> f64 {
    let luminance = |c: V3| {
        let lin = |v: f64| {
            let v = v / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                dmath::pow((v + 0.055) / 1.055, 2.4)
            }
        };
        0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
    };
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `col` made light enough to read on the dark `under`: at least `least` to 1 against it, no lighter than it takes.
pub(super) fn legible(col: V3, under: V3, least: f64) -> V3 {
    (0..=50)
        .map(|k| mix(col, WHITE, f64::from(k) / 50.0).map(f64::round))
        .find(|&c| contrast(c, under) >= least)
        .unwrap_or(WHITE)
}

/// `col` turned down to `k` (1 as it is, 0 out) as a lamp turns down: a yellow goes through amber to brown, where its
/// plain dark is an olive.
pub(super) fn deep(col: V3, k: f64) -> V3 {
    let top = col[0].max(col[1]).max(1.0);
    let yellow = ((col[0].min(col[1]) - col[2]) / top).clamp(0.0, 1.0);
    [col[0] * k, col[1] * k * (1.0 - 0.7 * yellow * (1.0 - k)), col[2] * k]
}

/// `col` turned down to `k` ([`deep`]) over `under`: glass in that colour before it.
pub(super) fn tinted(col: V3, under: V3, k: f64) -> V3 {
    let c = deep(col, k);
    std::array::from_fn(|i| c[i] + under[i] * (1.0 - k))
}

/// A flash of light in `col` cooling into the dark `under`: at a `heat` of 1 white-hot, then the colour, at 0 gone.
pub(super) fn cooling(col: V3, under: V3, heat: f64) -> V3 {
    if heat > 0.6 {
        mix(col, WHITE, 0.95 * (heat - 0.6) / 0.4)
    } else {
        tinted(col, under, heat.max(0.0) / 0.6)
    }
}

/// `col` dimmed as far as it still reads on the dark `under`, `least` to 1 (a colour too dark as it is, made lighter).
pub(super) fn dimmed(col: V3, under: V3, least: f64) -> V3 {
    (0..=50)
        .map(|k| tinted(col, under, f64::from(k) / 50.0).map(f64::round))
        .find(|&c| contrast(c, under) >= least)
        .unwrap_or_else(|| legible(col, under, least))
}

/// The bright line of a neon tube in `col`: the colour, half way to white.
pub(super) fn tube(col: V3) -> V3 {
    mix(col, WHITE, 0.42)
}

/// A dark see-through plate with a lit edge and a glow round it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plate {
    /// Its box `(x0, y0, x1, y1)`, ends excluded.
    pub bx: (f64, f64, f64, f64),
    /// Its corners' radius.
    pub r: f64,
    /// Its dark at its top and at its foot, and how much of the picture it covers.
    pub fill: (V3, V3),
    pub cover: f64,
    /// The colour of its edge's light on the left and on the right.
    pub edge: (V3, V3),
    /// How hot the edge's line is: 0 the plate's own (no line), 1 a tube of light.
    pub line: f64,
    /// How strongly its edge glows, 0 to 1, and how far, pixels.
    pub glow: (f64, f64),
}

impl Plate {
    /// The edge's colour at column `x`: the left's, the right's, and the two meeting across the middle.
    fn at(&self, x: f64) -> V3 {
        let u = ((x - self.bx.0) / (self.bx.2 - self.bx.0).max(1.0) - 0.3) / 0.4;
        let u = u.clamp(0.0, 1.0);
        mix(self.edge.0, self.edge.1, u * u * (3.0 - 2.0 * u))
    }

    /// Draws it on `s` in `a`.
    pub fn draw(&self, s: &mut dyn Surface, a: f64) {
        let (x0, y0, x1, y1) = self.bx;
        if a <= 0.0 || x1 <= x0 || y1 <= y0 {
            return;
        }
        let (w, h) = s.size();
        let (glow, far) = self.glow;
        let r = self.r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0);
        let (cx, cy, hx, hy) = (
            (x0 + x1) / 2.0,
            (y0 + y1) / 2.0,
            (x1 - x0) / 2.0 - r,
            (y1 - y0) / 2.0 - r,
        );
        let reach = far.ceil() + 1.0;
        for y in (y0 - reach).floor().max(0.0) as i32..((y1 + reach).ceil() as i32).min(h as i32) {
            let py = f64::from(y) + 0.5;
            let qy = (py - cy).abs() - hy;
            for x in (x0 - reach).floor().max(0.0) as i32..((x1 + reach).ceil() as i32).min(w as i32) {
                let px = f64::from(x) + 0.5;
                let qx = (px - cx).abs() - hx;
                // how far outside the plate's outline, below 0 inside
                let d = dmath::hypot(qx.max(0.0), qy.max(0.0)) + qx.max(qy).min(0.0) - r;
                let col = self.at(px);
                if d > 0.0 {
                    let v = banded((1.0 - d / far.max(1.0)).max(0.0), x, y);
                    if d <= 1.0 {
                        s.mix(x, y, INK, 0.55 * a);
                    }
                    if v > 0.0 {
                        s.add(x, y, col, 0.55 * glow * v * v * a);
                    }
                    continue;
                }
                if d > -1.0 {
                    s.mix(
                        x,
                        y,
                        mix(self.fill.0, tube(col), self.line),
                        a * self.cover.max(self.line),
                    );
                    continue;
                }
                let v = (py - y0) / (y1 - y0);
                s.mix(x, y, mix(self.fill.0, self.fill.1, v), self.cover * a);
                if self.line <= 0.0 {
                    continue;
                }
                // the edge's light falls on the glass, and most on its top
                let inner = banded((1.0 + d / (0.8 * far).max(1.0)).max(0.0), x, y);
                s.add(x, y, col, 0.34 * glow * inner * inner * a);
                if d > -2.0 && py < cy {
                    s.add(x, y, WHITE, 0.16 * a);
                }
            }
        }
    }
}

/// Light round a disc: `col` added from radius `r` out to `far` pixels past it, `k` strong at the disc's edge.
pub(super) fn halo(s: &mut dyn Surface, c: (f64, f64), r: f64, far: f64, col: V3, k: f64) {
    if k <= 0.0 || far <= 0.0 {
        return;
    }
    let (w, h) = s.size();
    let reach = r + far;
    for y in (c.1 - reach).floor().max(0.0) as i32..((c.1 + reach).ceil() as i32).min(h as i32) {
        for x in (c.0 - reach).floor().max(0.0) as i32..((c.0 + reach).ceil() as i32).min(w as i32) {
            let d = dmath::hypot(f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1) - r;
            if d > 0.0 && d < far {
                let v = banded(1.0 - d / far, x, y);
                s.add(x, y, col, k * v * v);
            }
        }
    }
}

/// A round lamp of radius `r` in `col`: dark glass at `lit` 0, a glowing bulb with a hot middle at 1.
pub(super) fn pip(s: &mut dyn Surface, c: (f64, f64), r: f64, col: V3, lit: f64) {
    let lit = lit.clamp(0.0, 1.0);
    halo(s, c, r, 2.0 + 1.4 * r, col, 0.8 * lit);
    runs::disc(s, c, r + 1.0, INK, 1.0);
    let off = mix([44.0, 41.0, 58.0], col, 0.12);
    runs::disc(s, c, r, mix(off, col, lit), 1.0);
    if r >= 2.0 {
        let hot = mix([92.0, 88.0, 112.0], mix(col, WHITE, 0.75), lit);
        runs::disc(s, (c.0 - 0.18 * r, c.1 - 0.24 * r), 0.48 * r, hot, 0.35 + 0.65 * lit);
    }
}

/// A band of light `wide` pixels across, leaning as `/`, crossing the box `bx` as `u` runs from 0 to 1, `k` strong;
/// only on pixels that `on` keeps.
pub(super) fn sheen(
    s: &mut dyn Surface,
    bx: (f64, f64, f64, f64),
    u: f64,
    wide: f64,
    k: f64,
    on: &dyn Fn(f64, f64) -> bool,
) {
    if !(0.0..1.0).contains(&u) || k <= 0.0 {
        return;
    }
    let (x0, y0, x1, y1) = bx;
    let (w, h) = s.size();
    let lean = 0.6 * (y1 - y0);
    let mid = x0 - wide - lean + u * (x1 - x0 + 2.0 * wide + 2.0 * lean);
    for y in y0.max(0.0) as i32..(y1 as i32).min(h as i32) {
        let py = f64::from(y) + 0.5;
        let m = mid + 0.6 * (y1 - py);
        for x in x0.max(0.0) as i32..(x1 as i32).min(w as i32) {
            let px = f64::from(x) + 0.5;
            let v = 1.0 - (px - m).abs() / (wide / 2.0);
            if v > 0.0 && on(px, py) {
                s.add(x, y, WHITE, k * banded(v, x, y));
            }
        }
    }
}

/// A glowing star of outer radius `r`.
pub(super) fn star(s: &mut dyn Surface, c: (f64, f64), r: f64, rot: f64, col: V3, glow: f64, a: f64) {
    halo(s, c, 0.45 * r, 1.5 * r, col, glow * a);
    runs::poly(s, &px::star_points(c, r + 2.2, 0.5 * r + 2.0, 5, rot), INK, a);
    runs::poly(s, &px::star_points(c, r, 0.46 * r, 5, rot), col, a);
    let up = (c.0 - 0.06 * r, c.1 - 0.1 * r);
    runs::poly(
        s,
        &px::star_points(up, 0.62 * r, 0.3 * r, 5, rot),
        mix(col, WHITE, 0.6),
        a,
    );
}

/// How far each pixel round a mask is from its nearest set pixel (0 on them), `pad` pixels round it, in steps of 1
/// straight and 1.4 across.
fn far_from(m: &Img<u8>, pad: usize) -> Img<f64> {
    let (w, h) = (m.w + 2 * pad, m.h + 2 * pad);
    let mut d: Img<f64> = Img::filled(w, h, &[1e9]);
    for y in 0..m.h {
        for (x, &on) in m.row(y).iter().enumerate() {
            if on != 0 {
                d.data[(y + pad) * w + x + pad] = 0.0;
            }
        }
    }
    let near = |d: &mut Img<f64>, x: usize, y: usize, from: [(i32, i32, f64); 4]| {
        for (dx, dy, step) in from {
            let (u, v) = (x as i32 + dx, y as i32 + dy);
            if u >= 0 && v >= 0 && (u as usize) < w && (v as usize) < h {
                let k = d.data[v as usize * w + u as usize] + step;
                let at = &mut d.data[y * w + x];
                *at = at.min(k);
            }
        }
    };
    for y in 0..h {
        for x in 0..w {
            near(&mut d, x, y, [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, 1.4), (1, -1, 1.4)]);
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            near(&mut d, x, y, [(1, 0, 1.0), (0, 1, 1.0), (1, 1, 1.4), (-1, 1, 1.4)]);
        }
    }
    d
}

/// Light round the set pixels of `m` (its top left at `(x, y)`), out to `far` pixels, `k` strong next to them.
pub(super) fn mask_glow(s: &mut dyn Surface, m: &Img<u8>, (x, y): (i32, i32), far: f64, col: V3, k: f64) {
    if k <= 0.0 {
        return;
    }
    let pad = far.ceil() as usize;
    let d = far_from(m, pad);
    for my in 0..d.h {
        for mx in 0..d.w {
            let v = 1.0 - d.data[my * d.w + mx] / far;
            if v > 0.0 && v < 1.0 {
                let (px, py) = (x + mx as i32 - pad as i32, y + my as i32 - pad as i32);
                let v = banded(v, px, py);
                s.add(px, py, col, k * v * v);
            }
        }
    }
}

/// Words written in lit cells, as an LED sign writes them: each pixel of the font a block of `cell` pixels with a dark
/// gap round it, white-hot in its middle, on a dark edge, glowing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sign {
    /// The cells' colour, and the hot colour of their middles.
    pub col: V3,
    pub hot: V3,
    /// The light round the letters: how strong, how far.
    pub glow: (f64, f64),
}

impl Sign {
    /// How thick the dark edge round letters of `cell` pixels a cell is: more than half a cell, so that small ones stand
    /// out from a bright wall too.
    pub fn edge(cell: i32) -> i32 {
        ((cell + 1) / 2).max(1)
    }

    /// Writes `text` with its top left at `(x, y)`, `cell` pixels a cell, in `a`: its box, the dark edge in it.
    pub fn write(&self, s: &mut dyn Surface, text: &str, (x, y): (i32, i32), cell: i32, a: f64) -> [i32; 4] {
        let m = font::text_mask(text, 1);
        let big = font::text_mask(text, cell as u32);
        let edge = Sign::edge(cell);
        mask_glow(s, &big, (x, y), self.glow.1, self.col, self.glow.0 * a);
        let dark = font::dilate(&big, edge as u32);
        for dy in 0..dark.h {
            for (dx, &on) in dark.row(dy).iter().enumerate() {
                if on != 0 {
                    s.mix(x - edge + dx as i32, y - edge + dy as i32, INK, 0.92 * a);
                }
            }
        }
        for my in 0..m.h {
            for (mx, &on) in m.row(my).iter().enumerate() {
                if on == 0 {
                    continue;
                }
                let (cx, cy) = (x + mx as i32 * cell, y + my as i32 * cell);
                for dy in 0..cell {
                    for dx in 0..cell {
                        s.mix(cx + dx, cy + dy, self.shade(dx, dy, cell), a);
                    }
                }
            }
        }
        [x - edge, y - edge, x + big.w as i32 + edge, y + big.h as i32 + edge]
    }

    /// A cell's colour at its own pixel `(dx, dy)`: hot in the middle, its colour round that, a dim gap at its foot
    /// and right.
    fn shade(&self, dx: i32, dy: i32, cell: i32) -> V3 {
        if cell >= 3 && (dx == cell - 1 || dy == cell - 1) {
            return mix(self.col, INK, 0.28);
        }
        let lit = cell - 1;
        if cell >= 4 && (dx == 0 || dy == 0) && (dx == lit - 1 || dy == lit - 1 || dx == dy) {
            return mix(self.col, self.hot, 0.25);
        }
        self.hot
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::img::Rgb8;

    /// A plate lights the picture outside its box and darkens it inside, its edge in its two colours.
    #[test]
    fn a_plate_glows_in_its_sides_colours() {
        let mut img: Rgb8 = Img::filled(100, 60, &[90; 3]);
        let p = Plate {
            bx: (20.0, 15.0, 80.0, 45.0),
            r: 5.0,
            fill: ([20.0, 16.0, 34.0], [8.0, 6.0, 14.0]),
            cover: 0.8,
            edge: ([255.0, 40.0, 40.0], [40.0, 80.0, 255.0]),
            line: 1.0,
            glow: (1.0, 8.0),
        };
        p.draw(&mut img, 1.0);
        assert!(img.px(50, 30).iter().all(|&v| v < 60), "{:?}", img.px(50, 30));
        let (l, r) = (img.px(20, 30), img.px(79, 30));
        assert!(l[0] > l[2] + 60 && r[2] > r[0] + 60, "{l:?} {r:?}");
        assert!(img.px(18, 30)[0] > 95 && img.px(2, 2) == [90; 3]);
        let whole = img.clone();
        p.draw(&mut img, 0.0);
        assert_eq!(img, whole);
    }

    /// A colour made to read does, and one that reads already stays.
    #[test]
    fn legible_colours_read() {
        let under = [14.0, 11.0, 24.0];
        for c in [
            [255.0, 214.0, 60.0],
            [40.0, 30.0, 160.0],
            [0.0; 3],
            [176.0, 98.0, 255.0],
        ] {
            assert!(contrast(legible(c, under, 4.5), under) >= 4.5, "{c:?}");
            assert!(contrast(dimmed(c, under, 4.5), under) >= 4.5, "{c:?}");
        }
        assert_eq!(legible([255.0, 214.0, 60.0], under, 4.5), [255.0, 214.0, 60.0]);
    }

    /// A sign's box holds everything of it but its glow.
    #[test]
    fn a_sign_keeps_to_its_box() {
        let sign = Sign {
            col: [255.0, 60.0, 160.0],
            hot: WHITE,
            glow: (0.0, 6.0),
        };
        let mut img: Rgb8 = Img::filled(120, 60, &[120; 3]);
        let b = sign.write(&mut img, "K.O.", (20, 15), 4, 1.0);
        for y in 0..60 {
            for x in 0..120 {
                let out = x < b[0] || y < b[1] || x >= b[2] || y >= b[3];
                assert!(!out || img.px(x as usize, y as usize) == [120; 3], "({x}, {y})");
            }
        }
    }
}
