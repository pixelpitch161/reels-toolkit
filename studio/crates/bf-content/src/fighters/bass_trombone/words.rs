//! What BASS TROMBONE says: small, polite, with a full stop.

use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;

use super::stone::{INK, LIT, mix};

/// Cuts `s` into a stone with its middle at `c`: dark letters, their lower right edge lit.
pub fn carve(arr: &mut Img<f32>, s: &str, c: (f64, f64), scale: u32, a: f64) {
    if a <= 0.02 {
        return;
    }
    let m = font::text_mask(s, scale);
    let (w, h) = (m.w as i64, m.h as i64);
    let (x0, y0) = ((c.0 - 0.5 * w as f64).round() as i64, (c.1 - 0.5 * h as f64).round() as i64);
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

/// `s` in as many lines as it takes to be no wider than `most` pixels, broken between its words.
pub fn lines(s: &str, scale: u32, most: f64) -> Vec<String> {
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
    out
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
