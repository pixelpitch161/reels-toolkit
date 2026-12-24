//! A fighter's own pattern as cloth: its panel on the VS card, turned into a brightness that can be cut to any size
//! and dyed. The banners, the ring's sides, the carpets, the canvas' rim, the flags and the signs are all cut from it.
//!
//! Some fighters' panels are plain. Their cloth gets a weave of its own: slanted stripes with the instrument sewn on.

use super::mood::{Cut, Look};
use super::px::{self, Area, Px, bayer, clamp01, mul, outline, paint, put, rnd, sprite, tone};
use crate::config::{H, W};
use crate::img::{Img, RgbF};
use bf_core::dmath;

/// A panel whose pattern stands out by less than this (of 255) is a plain one.
const PLAIN: f64 = 9.0;

/// One fighter's cloth, the size of the frame.
#[derive(Clone, Debug)]
pub(super) struct Cloth {
    /// Its brightness, 0 to 1, as it is and softened for pieces cut at a larger scale.
    fine: Vec<f32>,
    soft: Vec<f32>,
    /// The heart of the pattern.
    pub heart: (f64, f64),
}

/// A piece cut out of a cloth, `w` by `h`: how many of the cloth's pixels one of its own spans, the place in the cloth
/// its middle is, and after how many pixels the piece round it comes back (to and fro, so there is no seam).
#[derive(Clone, Copy, Debug)]
pub(super) struct Piece<'a> {
    cloth: &'a Cloth,
    w: f64,
    h: f64,
    scale: f64,
    mid: (f64, f64),
    every: (Option<f64>, Option<f64>),
}

impl Piece<'_> {
    /// Cut round another place of the cloth than its heart.
    pub(super) fn round(self, x: f64, y: f64) -> Self {
        Piece { mid: (x, y), ..self }
    }

    pub(super) fn every_x(self, n: f64) -> Self {
        Piece {
            every: (Some(n), self.every.1),
            ..self
        }
    }

    pub(super) fn every_y(self, n: f64) -> Self {
        Piece {
            every: (self.every.0, Some(n)),
            ..self
        }
    }

    /// The brightness at a pixel of the piece.
    pub(super) fn at(&self, x: i32, y: i32) -> f64 {
        let fold = |u: f64, every: Option<f64>| match every {
            Some(p) => ((u + p / 2.0).rem_euclid(2.0 * p) - p).abs() - p / 2.0,
            None => u,
        };
        let u = fold(f64::from(x) - self.w / 2.0 + 0.5, self.every.0);
        let v = fold(f64::from(y) - self.h / 2.0 + 0.5, self.every.1);
        self.cloth.look_up(
            self.mid.0 + u * self.scale,
            self.mid.1 + v * self.scale,
            self.scale >= 1.5,
        )
    }
}

impl Cloth {
    /// The cloth of fighter `k`, from its panel on the VS card and its close-up there.
    pub(super) fn new(k: usize, panel: &RgbF, closeup: &Img<u8>) -> Cloth {
        let lum: Vec<f32> = (panel.data.as_chunks::<3>().0.iter())
            .map(|c| (0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]) as f32)
            .collect();
        let near = box_blur(&lum, 1);
        let wide = box_blur(&near, 30);
        let rough: Vec<f32> = near.iter().zip(&wide).map(|(a, b)| a - b).collect();
        // the light and the dark of the pattern on the fighter's own half
        let mut own: Vec<f32> = (0..W * H)
            .filter(|i| {
                let s = (i / W) as f64 + 0.72 * (i % W) as f64;
                if k == 0 { s < 420.0 } else { s > 440.0 }
            })
            .map(|i| rough[i])
            .collect();
        own.sort_unstable_by(f32::total_cmp);
        let part = |q: f64| f64::from(own[((own.len() - 1) as f64 * q) as usize]);
        let (lo, hi) = (part(0.08), part(0.92));
        let heart = if k == 0 { (62.0, 236.0) } else { (298.0, 404.0) };
        let fine: Vec<f32> = if hi - lo < PLAIN {
            sewn(heart, closeup)
        } else {
            rough
                .iter()
                .map(|&v| clamp01((f64::from(v) - lo) / (hi - lo)) as f32)
                .collect()
        };
        let soft = box_blur(&fine, 1)
            .iter()
            .map(|&v| ((v - 0.5) * 1.25 + 0.5).clamp(0.0, 1.0))
            .collect();
        Cloth { fine, soft, heart }
    }

    /// The brightness at a place of the whole cloth.
    pub(super) fn look_up(&self, x: f64, y: f64, soft: bool) -> f64 {
        let (x, y) = (
            x.clamp(0.0, W as f64 - 1.0) as usize,
            y.clamp(0.0, H as f64 - 1.0) as usize,
        );
        f64::from(if soft { &self.soft } else { &self.fine }[y * W + x])
    }

    /// A piece of `w` by `h` pixels round the pattern's heart.
    pub(super) fn cut(&self, w: i32, h: i32, scale: f64) -> Piece<'_> {
        Piece {
            cloth: self,
            w: f64::from(w),
            h: f64::from(h),
            scale,
            mid: self.heart,
            every: (None, None),
        }
    }
}

/// The weave of a plain fighter: slanted stripes, and its instrument sewn on in rows, one of them on the heart.
fn sewn(heart: (f64, f64), closeup: &Img<u8>) -> Vec<f32> {
    const CELL: (f64, f64) = (64.0, 58.0);
    // the instrument's box in its close-up
    let solid = |x: usize, y: usize| closeup.px(x, y)[3] > 127;
    let (mut a, mut b, mut c, mut d) = (closeup.w, closeup.h, 0, 0);
    for y in 0..closeup.h {
        for x in 0..closeup.w {
            if solid(x, y) {
                (a, b, c, d) = (a.min(x), b.min(y), c.max(x + 1), d.max(y + 1));
            }
        }
    }
    let size = c.saturating_sub(a).max(d.saturating_sub(b)).max(1) as f64;
    let mid = ((a + c) as f64 / 2.0, (b + d) as f64 / 2.0);
    let shape = |u: f64, v: f64| {
        let (x, y) = (mid.0 + u * size / 46.0, mid.1 + v * size / 46.0);
        x >= 0.0 && y >= 0.0 && x < closeup.w as f64 && y < closeup.h as f64 && solid(x as usize, y as usize)
    };
    (0..W * H)
        .map(|i| {
            let (x, y) = ((i % W) as f64 - heart.0, (i / W) as f64 - heart.1);
            let row = ((y + CELL.1 / 2.0) / CELL.1).floor();
            let x2 = x + if row.rem_euclid(2.0) > 0.5 { CELL.0 / 2.0 } else { 0.0 };
            let u = (x2 + CELL.0 / 2.0).rem_euclid(CELL.0) - CELL.0 / 2.0;
            let v = (y + CELL.1 / 2.0).rem_euclid(CELL.1) - CELL.1 / 2.0;
            let stitch = [(1.6, 0.0), (-1.6, 0.0), (0.0, 1.6), (0.0, -1.6)];
            (if shape(u, v) {
                0.96
            } else if stitch.iter().any(|s| shape(u + s.0, v + s.1)) {
                0.02
            } else if (x + y).rem_euclid(16.0) < 6.0 {
                0.46
            } else {
                0.26
            }) as f32
        })
        .collect()
}

/// A box blur of half-width `r` of a frame-size plane; the edge pixels stand for what is outside.
pub(super) fn box_blur(d: &[f32], r: usize) -> Vec<f32> {
    let pass = |d: &[f32], n: usize, lines: usize, at: &dyn Fn(usize, usize) -> usize| {
        let mut o = vec![0.0f32; d.len()];
        let r = r as i64;
        for l in 0..lines {
            let v = |i: i64| f64::from(d[at(l, i.clamp(0, n as i64 - 1) as usize)]);
            let mut s: f64 = (-r..=r).map(v).sum();
            for i in 0..n as i64 {
                o[at(l, i as usize)] = (s / (2 * r + 1) as f64) as f32;
                s += v(i + r + 1) - v(i - r);
            }
        }
        o
    };
    let rows = pass(d, W, H, &|l, i| l * W + i);
    pass(&rows, H, W, &|l, i| i * W + l)
}

// ---------------------------------------------------------------- cloth that hangs

/// A fighter's cloth, its seven tones and the light it throws, for what is sewn from them.
#[derive(Clone, Copy)]
pub(super) struct Dye<'a> {
    pub cloth: &'a Cloth,
    pub ramp: &'a [Px; 7],
    pub look: &'a Look,
}

/// A long banner, flat: the pattern, a hem and a tail.
pub(super) fn banner(dye: Dye<'_>, k: usize, w: i32, h: i32, scale: f64) -> Img<u8> {
    let Dye { cloth, ramp: rt, look } = dye;
    let (piece, metal, cut) = (cloth.cut(w, h, scale), look.metal, look.cut);
    let (lo, hi) = look.cloth;
    let dyed = look.cloth_ramp(rt);
    let mut a = sprite(w as usize, h as usize);
    let half = f64::from(w) / 2.0;
    // where the cloth ends at each column
    let ragged = |x: i32| {
        (-1..=1)
            .map(|d| rnd([k as i64 * 5 + 11, i64::from(w), i64::from(x + d)]))
            .sum::<f64>()
            / 3.0
    };
    let end = |x: i32| {
        let c = (f64::from(x) - (half - 0.5)).abs() / half;
        let foot = f64::from(h - 1);
        match cut {
            Cut::Swallow => foot - (1.0 - c) * f64::from(w) * 0.32,
            Cut::Point => foot - c * f64::from(w) * 0.62,
            Cut::Torn => foot - 20.0 * (ragged(x) - 0.15).abs() * (0.6 + 0.8 * c),
            Cut::Fringe | Cut::Flat | Cut::Scarf => foot,
        }
    };
    paint(&mut a, Area::new(0, 0, w, h), |x, y| {
        let e = x.min(w - 1 - x);
        let d = end(x) - f64::from(y);
        if d < 0.0 {
            return None;
        }
        let q = piece.at(x, y);
        let mut f = lo + (hi - lo) * q;
        if e < 2 {
            f = 0.86;
        } else if e == 2 {
            f = 0.14;
        }
        if y < 4 {
            f = if y == 3 { 0.15 } else { 0.55 };
        }
        let plain = tone(clamp01(f), &dyed, 0.55, x, y);
        Some(match cut {
            Cut::Swallow | Cut::Point if d < 2.0 => rt[5],
            Cut::Swallow | Cut::Point => plain,
            Cut::Torn => match d {
                d if d < 2.2 => [255, 150, 40],
                d if d < 3.4 => [170, 40, 12],
                d if d < 9.0 => tone(0.05 + d * 0.03, rt, 0.5, x, y),
                _ => plain,
            },
            Cut::Fringe if y > h - 9 => tone(if x % 2 == 1 { 0.8 } else { 0.45 }, metal, 0.3, x, y),
            Cut::Fringe if y > h - 11 => metal[metal.len() - 2],
            Cut::Fringe if (2..4).contains(&e) => rt[4],
            Cut::Fringe => plain,
            Cut::Flat if d < 8.0 => tone(if x % 3 == 0 { 0.42 } else { 0.74 }, metal, 0.3, x, y),
            Cut::Flat if d < 10.0 => rt[1],
            Cut::Flat if (2..5).contains(&e) => metal[4],
            Cut::Flat => plain,
            Cut::Scarf if y > h - 10 => {
                if x % 3 == 0 {
                    return None;
                }
                tone(if x % 3 == 1 { 0.92 } else { 0.62 }, rt, 0.3, x, y)
            }
            Cut::Scarf => {
                // knitted, with light bands near its end
                let knit = if (x + (y % 6 - 3).abs()) % 4 < 1 { -0.13 } else { 0.03 };
                let f = if y > h - 34 {
                    if (y / 9) % 2 == 0 { 0.95 } else { 0.50 }
                } else {
                    f * 0.9 + 0.06
                };
                tone(clamp01(f + knit), rt, 0.5, x, y)
            }
        })
    });
    a
}

/// How far a waving cloth's rows slide to the sides.
const SWAY: i32 = 4;

/// Draws hanging cloth in a slow draught, its top middle at `(x, y)`: the rows slide sideways, folds run down, and it
/// throws a shadow on what is behind it.
pub(super) fn hang(img: &mut Img<u8>, sp: &Img<u8>, x: f64, y: f64, t: f64, seed: f64) {
    let (w, h) = (sp.w as i32, sp.h as i32);
    let (x0, y0) = ((x - sp.w as f64 / 2.0).round() as i32 - SWAY, y.round() as i32);
    let slide: Vec<i32> = (0..h)
        .map(|r| {
            let r = f64::from(r);
            (2.2 * dmath::sin(r * 0.055 - t * 1.5 + seed) * dmath::pow(r / f64::from(h), 1.2)).round() as i32
        })
        .collect();
    let from = |cx: i32, cy: i32| {
        let sx = cx - SWAY - slide[cy as usize];
        ((0..w).contains(&sx))
            .then(|| sp.px(sx as usize, cy as usize))
            .filter(|p| p[3] > 0)
            .map(|p| (sx, [p[0], p[1], p[2]]))
    };
    let (ww, hh) = (img.w as i32, img.h as i32);
    for cy in 0..h {
        for cx in 0..w + 2 * SWAY {
            let (px, py) = (x0 + cx + 5, y0 + cy + 6);
            if px < ww && py < hh && px >= 0 && py >= 0 && from(cx, cy).is_some() {
                let p = img.px_mut(px as usize, py as usize);
                for v in &mut p[..3] {
                    *v = (u32::from(*v) * 145 / 255) as u8;
                }
            }
        }
    }
    for cy in 0..h {
        let deep = 0.35 + 0.65 * f64::from(cy) / f64::from(h);
        for cx in 0..w + 2 * SWAY {
            if let Some((sx, c)) = from(cx, cy) {
                let fold = dmath::sin(f64::from(sx) * 0.42 + f64::from(cy) * 0.05 - t * 1.5 + seed * 1.7);
                let f = ((1.0 + 0.20 * fold * deep) * 8.0 + bayer(cx, cy) * 0.9).floor() / 8.0;
                put(img, x0 + cx, y0 + cy, mul(c, f));
            }
        }
    }
}

/// How many pictures a waving flag has.
pub(super) const FLAG_PICS: usize = 8;

/// A flag on a stick held by a fan, one of [`FLAG_PICS`]: the hand is at the bottom of the stick, one pixel in.
pub(super) fn flag(dye: Dye<'_>, w: i32, h: i32, pic: usize) -> Img<u8> {
    let Dye { cloth, ramp: rt, look } = dye;
    let piece = cloth.cut(w, h, if h < 14 { 1.9 } else { 1.3 });
    let p = pic as f64 / FLAG_PICS as f64 * 2.0 * dmath::PI;
    let mut a = sprite(w as usize + 4, h as usize * 2 + 8);
    for x in 0..w {
        let u = f64::from(x) * 0.45 - p;
        let d = (dmath::sin(u) * 1.6 * (f64::from(x) / 6.0).min(1.0)).round() as i32;
        for y in 0..h {
            let c = if y == 0 || y == h - 1 {
                rt[5]
            } else {
                tone(
                    clamp01(0.30 + 0.44 * piece.at(x, y) + 0.14 * dmath::cos(u)),
                    rt,
                    0.5,
                    x,
                    y,
                )
            };
            put(&mut a, x + 2, y + 3 + d, c);
        }
    }
    for y in 1..a.h as i32 {
        put(&mut a, 1, y, look.metal[4]);
    }
    outline(&a, [10, 7, 18])
}

/// A little three-cornered pennant on a stick, stiff felt with a light edge.
pub(super) fn pennant(dye: Dye<'_>, w: i32, h: i32, pic: usize) -> Img<u8> {
    let Dye { cloth, ramp: rt, .. } = dye;
    let (ww, hh) = (w + 4, h * 2 + 8);
    let piece = cloth.cut(ww, hh, 1.2);
    let lean = dmath::sin(pic as f64 / FLAG_PICS as f64 * 2.0 * dmath::PI) * 1.5;
    let mut a = sprite(ww as usize, hh as usize);
    paint(&mut a, Area::new(2, 0, ww, hh), |x, y| {
        let along = f64::from(x) / f64::from(w);
        let half = f64::from(h) / 2.0 * (1.0 - f64::from(x - 2) / f64::from(w));
        let off = (f64::from(y) - 3.0 - f64::from(h) / 2.0 - lean * along).abs();
        (off < half).then(|| {
            if x < 6 {
                [250, 238, 210]
            } else {
                tone(clamp01(0.36 + 0.3 * piece.at(x, y)), rt, 0.5, x, y)
            }
        })
    });
    for y in 1..hh {
        put(&mut a, 1, y, [150, 104, 62]);
    }
    outline(&a, [16, 9, 14])
}

/// The widest a cloth with a move's name gets, and how far from its outer end the ball's middle is.
pub(super) const PLATE_W: i32 = 346;
pub(super) const PLATE_BALL: i32 = 17;
/// And how far its words are.
pub(super) const PLATE_WORDS: i32 = 32;

/// The cloth with a move's name that drops from a fighter's sign: its ball is sewn on the outer end. `tail` at the
/// inner end. `bare`: the words are not written on it, for somebody else plays with them.
pub(super) fn plate(dye: Dye<'_>, (light, tint): (Px, Px), k: usize, txt: &str, bare: bool, ball: &Img<u8>) -> Img<u8> {
    use super::letters::{Hang, Ink, level, small_w, tall, tall_w};
    let Dye { cloth, ramp: rt, .. } = dye;
    let h = 27;
    // (words that are played with are written in the series' letters, twice their size)
    let words = if bare { small_w(txt, 2) } else { tall_w(txt, 1) };
    let w = (words + 46).clamp(104, PLATE_W);
    let piece = cloth.cut(w, h, 1.0).every_x(60.0);
    let mut a = sprite(w as usize, h as usize);
    paint(&mut a, Area::new(0, 0, w, h), |x, y| {
        let x = if k == 1 { w - 1 - x } else { x };
        let e = y.min(h - 1 - y);
        let notch = (f64::from(h) / 2.0 - (f64::from(y) - f64::from(h) / 2.0 + 0.5).abs()) * 0.75;
        let end = f64::from(w - 1) - notch;
        if f64::from(x) > end {
            return None;
        }
        let f = if f64::from(x) > end - 3.0 || e < 2 {
            0.82
        } else if e == 2 {
            0.12
        } else {
            0.30 + 0.20 * piece.at(x, y)
        };
        Some(tone(f, rt, 0.5, x, y))
    });
    let mut a = outline(&a, [10, 6, 16]);
    let (x, hang) = if k == 0 {
        (PLATE_WORDS, Hang::Left)
    } else {
        (w + 2 - PLATE_WORDS, Hang::Right)
    };
    if !bare {
        tall(&mut a, txt, (x, 9), hang, Ink::on_cloth(light, tint), &level);
    }
    if words + 46 <= PLATE_W {
        let cx = if k == 0 { PLATE_BALL } else { w + 2 - PLATE_BALL };
        px::paste_mid(
            &mut a,
            ball,
            f64::from(cx),
            f64::from(h) / 2.0 + 1.0 - ball.h as f64 / 2.0,
        );
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn striped(plain: bool) -> Cloth {
        let mut p: RgbF = Img::new(W, H, 3);
        for y in 0..H {
            for x in 0..W {
                let v = if !plain && (x + y) % 24 < 9 { 190.0 } else { 90.0 };
                p.px_mut(x, y).fill(v + (x as f64) * 0.05);
            }
        }
        let mut ball: Img<u8> = Img::new(40, 40, 4);
        for y in 6..34 {
            for x in 16..24 {
                ball.px_mut(x, y).fill(255);
            }
        }
        Cloth::new(0, &p, &ball)
    }

    #[test]
    fn a_pattern_comes_out_dark_and_light_even_on_a_plain_panel() {
        for plain in [false, true] {
            let c = striped(plain);
            let mut v: Vec<f64> = Vec::new();
            let piece = c.cut(60, 60, 1.0);
            for y in 0..60 {
                v.extend((0..60).map(|x| piece.at(x, y)));
            }
            assert!(v.iter().all(|q| (0.0..=1.0).contains(q)));
            v.sort_unstable_by(f64::total_cmp);
            assert!(v[v.len() * 9 / 10] - v[v.len() / 10] > 0.3, "plain {plain}");
        }
    }

    #[test]
    fn a_piece_that_comes_back_has_no_seam() {
        let c = striped(false);
        let p = c.cut(200, 10, 1.0).every_x(40.0);
        // the piece runs to and fro: its halves mirror each other
        for d in 0..40 {
            assert_eq!(p.at(120 + d, 5), p.at(119 - d, 5));
        }
    }

    #[test]
    fn a_banner_ends_as_its_mood_cuts_it() {
        let c = striped(false);
        let ramp = px::ramp_of([80, 200, 160]);
        for mood in crate::ring::venue::Mood::ALL {
            let look = Look::of(mood);
            let dye = Dye {
                cloth: &c,
                ramp: &ramp,
                look,
            };
            let b = banner(dye, 0, 36, 92, 1.5);
            assert!((0..36).all(|x| b.px(x, 0)[3] == 255), "{mood:?}: its top is whole");
            let foot = (0..36).filter(|&x| b.px(x, 91)[3] > 0).count();
            assert_eq!(
                foot == 36,
                matches!(look.cut, Cut::Fringe | Cut::Flat),
                "{mood:?}: {foot}"
            );
        }
    }
}
