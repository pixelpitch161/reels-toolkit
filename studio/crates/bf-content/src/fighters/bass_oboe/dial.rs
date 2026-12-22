//! The clock's face on the canvas round the BASS OBOE, and what CLOSING TIME leaves in it: a thin ring of minutes,
//! twelve hour marks, the numerals X to II with XII beyond the enemy, a slice of light between the two hands, and
//! after every clean clap the hour line and its XII cut into the canvas.
//!
//! Everything is told per pixel of the canvas in units of the ring, across the screen and down it, so it lies in the
//! floor; the numerals stand upright on the screen, whichever way noon is.

use std::f64::consts::PI;

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::config::BAYER;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;

use super::kit::{mix, ss, xz};

/// The dial's ring, the numerals' middle, and how far out the face goes at all.
const FACE: f64 = 2.3;
const NUMERALS: f64 = 2.72;
const EDGE: f64 = 3.2;
/// The ropes: nothing of the face is past them but the XII, which may lie on the apron.
const ROPES: f64 = 3.12;
const APRON: f64 = 3.5;
/// Pale gold on a floor that is not white, midnight blue on one that is.
const GOLD: V3 = [250.0, 226.0, 150.0];
const NIGHT: V3 = [22.0, 24.0, 92.0];
/// The floor's brightness from which it is a white one.
const WHITE_FLOOR: f64 = 150.0;
/// The light between the hands.
const SLICE: V3 = [1.0, 0.82, 0.42];

/// The clock's face at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Face {
    /// Its middle, and noon's bearing (0 right, more of it turning toward the camera).
    pub hub: [f64; 2],
    pub noon: f64,
    /// How clearly it shows, 0 to 1, and how clearly the five numerals do.
    pub show: f64,
    pub numerals: f64,
    /// The bearings of the two hands and how bright the slice between them is.
    pub hands: [f64; 2],
    pub slice: f64,
}

/// An hour line cut into the canvas: from where, along which bearing, and how much of it is left (1 all of it).
#[derive(Clone, Copy, Debug)]
pub(super) struct Cut {
    pub hub: [f64; 2],
    pub noon: f64,
    pub left: f64,
}

/// `a` turned into a half turn either way.
fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

/// How far `p` is from the line from `a` to `b`.
fn line(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (d, q) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let u = ((q[0] * d[0] + q[1] * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
    dmath::hypot(q[0] - u * d[0], q[1] - u * d[1])
}

/// How deep the point `p` (from the middle, across and down) is in the numeral `s`, `high` units high: over 0 inside.
fn numeral(s: &str, p: [f64; 2], high: f64) -> f64 {
    let h = 0.5 * high;
    if p[1].abs() > h + 0.03 {
        return -1.0;
    }
    let wide = |c: char| if c == 'I' { 0.28 * high } else { 0.62 * high };
    let gap = 0.08 * high;
    let all: f64 = s.chars().map(wide).sum::<f64>() + gap * (s.len() as f64 - 1.0);
    let mut x = -0.5 * all;
    let mut deep = -1.0_f64;
    for c in s.chars() {
        let w = wide(c);
        let (l, r) = (x + 0.12 * high, x + w - 0.12 * high);
        let m = x + 0.5 * w;
        x += w + gap;
        let (thick, thin) = (0.085 * high, 0.036 * high);
        let strokes: [(f64, f64, f64); 2] = match c {
            'I' => [(m, m, thick), (m, m, thick)],
            'V' => [(l, m, thick), (r, m, thin)],
            _ => [(l, r, thick), (r, l, thin)],
        };
        for (top, foot, half) in strokes {
            deep = deep.max(half - line(p, [top, -h], [foot, h]));
        }
        // the serifs
        let feet: &[(f64, f64)] = match c {
            'I' => &[(m, -h), (m, h)],
            'V' => &[(l, -h), (r, -h)],
            _ => &[(l, -h), (r, -h), (l, h), (r, h)],
        };
        for &(at, y) in feet {
            deep = deep.max(0.03 * high - line(p, [at - 0.12 * high, y], [at + 0.12 * high, y]));
        }
    }
    deep
}

/// Whether the pixel `j` of the canvas shows at `k` (0 to 1): a fade in dithered steps.
fn shows(c: &CanvasCtx<'_>, j: usize, k: f64) -> bool {
    k > BAYER[c.ys[j] % 4][c.xs[j] % 4] + 0.03
}

/// How white the canvas is, 0 or 1.
fn white(col: &[V3]) -> f64 {
    let (mut sum, mut n) = (0.0, 0.0);
    for q in col.iter().step_by(97) {
        sum += 0.3 * q[0] + 0.59 * q[1] + 0.11 * q[2];
        n += 1.0;
    }
    ss(WHITE_FLOOR - 20.0, WHITE_FLOOR + 20.0, sum / f64::max(n, 1.0))
}

/// The slice of light between the hands.
pub(super) fn light(f: &Face, ic: &mut [V3], c: &CanvasCtx<'_>) {
    if f.slice <= 0.01 {
        return;
    }
    let from = [0, 1].map(|h| wrap(f.hands[h] - f.noon));
    let (lo, hi) = (from[0].min(from[1]), from[0].max(from[1]));
    for (j, light) in ic.iter_mut().enumerate() {
        let [x, z] = xz([c.sxp[j] - f.hub[0], c.szp[j] - f.hub[1]]);
        let d = dmath::hypot(x, z);
        if !(0.5..FACE).contains(&d) {
            continue;
        }
        let a = wrap(dmath::atan2(z, x) - f.noon);
        if a < lo || a > hi {
            continue;
        }
        let k = (f.slice * 4.0 + BAYER[c.ys[j] % 4][c.xs[j] % 4]).floor() / 4.0;
        for ch in 0..3 {
            light[ch] += SLICE[ch] * k;
        }
    }
}

/// The face and the old cuts, painted on the lit canvas.
pub(super) fn paint(p: &PictureCtx, face: Option<&Face>, cuts: &[Cut], col: &mut [V3], c: &CanvasCtx<'_>) {
    if face.is_none() && cuts.is_empty() {
        return;
    }
    let bright = white(col);
    let ink = mix(GOLD, NIGHT, bright);
    // a cut is dark with a lit lip; on a near black floor it is lit all over
    let dark = p.dark_floor();
    let lip = 0.35 + 0.4 * dark;
    let deep = |q: V3, k: f64| mix(q.map(|v| k * v), ink, 0.4 * dark);
    for (j, q) in col.iter_mut().enumerate() {
        let ring = [c.sxp[j], c.szp[j]];
        let out = ring[0].abs().max(ring[1].abs());
        if out > APRON {
            continue;
        }
        for cut in cuts {
            if !shows(c, j, cut.left) {
                continue;
            }
            let v = xz([ring[0] - cut.hub[0], ring[1] - cut.hub[1]]);
            let (cs, sn) = (dmath::cos(cut.noon), dmath::sin(cut.noon));
            let (along, side) = (v[0] * cs + v[1] * sn, v[1] * cs - v[0] * sn);
            if (0.7..FACE).contains(&along) && side.abs() < 0.06 {
                // the shadowed side of the groove is the one up the screen
                let up = side * cs < 0.0;
                *q = if up { deep(*q, 0.35) } else { mix(*q, ink, lip) };
            }
            let at = [v[0] - NUMERALS * cs, v[1] - NUMERALS * sn];
            if numeral("XII", at, 0.62) > 0.0 {
                *q = if numeral("XII", [at[0], at[1] - 0.035], 0.62) > 0.0 {
                    deep(*q, 0.4)
                } else {
                    mix(*q, ink, lip)
                };
            }
        }
        let Some(f) = face else {
            continue;
        };
        let v = xz([ring[0] - f.hub[0], ring[1] - f.hub[1]]);
        let d = dmath::hypot(v[0], v[1]);
        if d > EDGE + 0.4 || d < 1.9 {
            continue;
        }
        if f.numerals > 0.0 && d > FACE + 0.02 {
            for (i, s) in ["X", "XI", "XII", "I", "II"].iter().enumerate() {
                let noon = i == 2;
                if out > if noon { APRON } else { ROPES } {
                    continue;
                }
                let a = f.noon + (i as f64 - 2.0) * PI / 6.0;
                let at = [v[0] - NUMERALS * dmath::cos(a), v[1] - NUMERALS * dmath::sin(a)];
                let high = if noon { 0.62 } else { 0.46 };
                let deep = numeral(s, at, high);
                if deep > 0.0 && shows(c, j, f.numerals) {
                    *q = mix(*q, ink, if noon { 0.95 } else { 0.7 });
                } else if deep > -0.028 && shows(c, j, f.numerals) {
                    *q = q.map(|v| v * (0.45 + 0.4 * bright));
                }
            }
        }
        if out > ROPES || d > FACE + 0.06 {
            continue;
        }
        // the hours, the ring and its minutes
        let a = wrap(dmath::atan2(v[1], v[0]) - f.noon).rem_euclid(2.0 * PI) / (PI / 6.0);
        let hour = a.round();
        let off = (a - hour).abs() * d * PI / 6.0;
        let quarter = hour as i64 % 3 == 0;
        let long = if quarter { 0.30 } else { 0.2 };
        let mark = d < FACE && d > FACE - long && off < if quarter { 0.045 } else { 0.026 };
        let minute = (5.0 * a - (5.0 * a).round()).abs() * d * PI / 30.0 < 0.014;
        let rim = (d - FACE).abs() < 0.014 || (d > FACE - 0.07 && d < FACE && minute);
        if mark {
            *q = mix(*q, ink, (if quarter { 0.75 } else { 0.55 }) * f.show);
        } else if rim {
            *q = mix(*q, ink, 0.4 * f.show);
        }
    }
}
