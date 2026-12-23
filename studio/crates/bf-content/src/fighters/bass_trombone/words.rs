//! What BASS TROMBONE says, polite, with a full stop, cut in marble like everything it has.

use bf_picture::camera::V3;
use bf_picture::config::{self, H, W};
use bf_picture::font;
use bf_picture::img::Img;

use super::stone::{INK, LIT, mix, ramp, veins};

/// Cuts `s` into a stone with its middle at `c`: dark letters, their lower right edge lit.
pub fn carve(arr: &mut Img<f32>, s: &str, c: (f64, f64), scale: u32, a: f64) {
    if a <= 0.02 {
        return;
    }
    let m = font::text_mask(s, scale);
    let (w, h) = (m.w as i64, m.h as i64);
    let (x0, y0) = (
        (c.0 - 0.5 * w as f64).round() as i64,
        (c.1 - 0.5 * h as f64).round() as i64,
    );
    let on = |x: i64, y: i64| x >= 0 && y >= 0 && x < w && y < h && m.px(x as usize, y as usize)[0] > 0;
    for y in 0..=h {
        for x in 0..=w {
            let col = if on(x, y) {
                INK
            } else if on(x - 1, y - 1) {
                LIT
            } else {
                continue;
            };
            let (px, py) = (x0 + x, y0 + y);
            if px < 0 || py < 0 || px >= arr.w as i64 || py >= arr.h as i64 {
                continue;
            }
            let d = arr.px_mut(px as usize, py as usize);
            let now = mix([f64::from(d[0]), f64::from(d[1]), f64::from(d[2])], col, a);
            for ch in 0..3 {
                d[ch] = now[ch] as f32;
            }
        }
    }
}

/// How far a plaque reaches past its letters, to the sides and up and down, in pixels.
const MARGIN: (i64, i64) = (8, 6);

/// How big the plaque with `s` on it is.
pub fn plaque_size(s: &str, scale: u32) -> (f64, f64) {
    let m = font::text_mask(s, scale);
    ((m.w as i64 + 2 * MARGIN.0) as f64, (m.h as i64 + 2 * MARGIN.1) as f64)
}

/// A small slab of marble with its middle at `c` and `s` cut into it, `up` (0 to 1) of it out: it opens from its middle
/// line. It never leaves the picture.
pub fn plaque(arr: &mut Img<f32>, s: &str, c: (f64, f64), scale: u32, up: f64) {
    let size = plaque_size(s, scale);
    let (w, h) = (size.0 as i64, size.1 as i64);
    let x0 = ((c.0 - 0.5 * size.0).round() as i64).clamp(3, (W as i64 - w - 3).max(3));
    let y0 = ((c.1 - 0.5 * size.1).round() as i64).clamp(3, (H as i64 - h - 3).max(3));
    let open = ((0.5 * h as f64) * up.clamp(0.0, 1.0)).round() as i64;
    if open < 2 {
        return;
    }
    let mid = h / 2;
    for y in mid - open..(mid + open).min(h) {
        for x in 0..w {
            // its corners are cut off
            let (ex, ey) = (x.min(w - 1 - x), (y - (mid - open)).min((mid + open).min(h) - 1 - y));
            if ex + ey < 3 {
                continue;
            }
            let edge = ex.min(ey).min(ex + ey - 3);
            let (px, py) = ((x0 + x) as usize, (y0 + y) as usize);
            let v = match edge {
                0 => 0.0,
                1 | 2 if x == ex || y < mid => 0.98,
                1 | 2 => 0.42,
                _ => {
                    let q = [x as f64 / 30.0, y as f64 / 30.0, 0.3];
                    let dither = config::bayer_full().px(px, py)[0] - 0.5;
                    (((0.82 + 0.5 * veins(q, 71)) * 9.0 + 0.9 * dither).round() / 9.0).clamp(0.4, 0.95)
                }
            };
            let col = ramp(v);
            let d = arr.px_mut(px, py);
            for ch in 0..3 {
                d[ch] = col[ch] as f32;
            }
        }
    }
    if up >= 1.0 {
        let at = (x0 as f64 + 0.5 * size.0, y0 as f64 + 0.5 * size.1);
        carve(arr, s, at, scale, 1.0);
    }
}

/// The place for something `size` big near `c` that covers the fewest of the balls at `balls` (their middles, `r` round):
/// a little further up or down, or to a side.
pub fn clear_of(c: (f64, f64), size: (f64, f64), balls: &[(f64, f64)], r: f64) -> (f64, f64) {
    let (hw, hh) = (0.5 * size.0 + r, 0.5 * size.1 + r);
    let mut best = (f64::MAX, c);
    for dy in 0..=10 {
        for sy in [-1.0, 1.0] {
            for dx in [0.0, -36.0, 36.0] {
                let q = (
                    (c.0 + dx).clamp(0.5 * size.0 + 3.0, W as f64 - 0.5 * size.0 - 3.0),
                    (c.1 + sy * 11.0 * f64::from(dy)).clamp(60.0, 560.0),
                );
                let on = balls
                    .iter()
                    .filter(|b| (b.0 - q.0).abs() < hw && (b.1 - q.1).abs() < hh)
                    .count();
                let score = on as f64 * 60.0 + (q.0 - c.0).abs() + (q.1 - c.1).abs();
                if score < best.0 - 1e-6 {
                    best = (score, q);
                }
            }
        }
    }
    best.1
}

/// `s` in as many lines as it takes to be no wider than `most` pixels, broken between its words, and whether they are.
pub fn lines(s: &str, scale: u32, most: f64) -> (Vec<String>, bool) {
    let wide = |t: &str| f64::from(font::text_mask(t, scale).w as u32);
    let mut out: Vec<String> = Vec::new();
    for word in s.split(' ') {
        match out.last_mut() {
            Some(l) if wide(&format!("{l} {word}")) <= most => {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    let fits = out.iter().all(|l| wide(l) <= most);
    (out, fits)
}

/// Writes `s` with its middle at `c`, `scale` pixels to a dot, in `col` with an ink edge, `a` of it showing. Words that
/// would run off the picture are moved in.
pub fn say(arr: &mut Img<f32>, s: &str, c: (f64, f64), scale: u32, col: V3, a: f64) {
    if a <= 0.02 {
        return;
    }
    let m = font::text_mask(s, scale);
    let (w, h) = (m.w as i64, m.h as i64);
    let x0 = ((c.0 - 0.5 * w as f64).round() as i64).clamp(4, (W as i64 - w - 4).max(4));
    let y0 = ((c.1 - 0.5 * h as f64).round() as i64).clamp(4, (H as i64 - h - 4).max(4));
    let on = |x: i64, y: i64| x >= 0 && y >= 0 && x < w && y < h && m.px(x as usize, y as usize)[0] > 0;
    for y in -1..=h {
        for x in -1..=w {
            let ink = if on(x, y) {
                col
            } else if (-1..=1).any(|dy| (-1..=1).any(|dx| on(x + dx, y + dy))) {
                INK
            } else {
                continue;
            };
            let (px, py) = (x0 + x, y0 + y);
            if px < 0 || py < 0 || px >= arr.w as i64 || py >= arr.h as i64 {
                continue;
            }
            let d = arr.px_mut(px as usize, py as usize);
            let now = mix([f64::from(d[0]), f64::from(d[1]), f64::from(d[2])], ink, a);
            for ch in 0..3 {
                d[ch] = now[ch] as f32;
            }
        }
    }
}
