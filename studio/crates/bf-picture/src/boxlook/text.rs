//! Text and panels at Boxing's quality, so a game's own HUD and cards draw the way Boxing's do: the outlined pixel
//! font, the dark panels, the big outlined text, the hit numbers' look (re-exported as they are), and five drawing
//! helpers in the look of Boxing's HUD ([`bar`], [`pill`], [`pip`], [`glow_add`], [`panel_clear`]).
//!
//! These are drawing primitives, not layouts: each takes a rectangle or a point and colours and knows nothing of
//! fighters, sides or games. The kit has no HP bars of its own, no per-ball numbers, no VS card and no count-in;
//! each game designs its HUD and cards for its own view (Aedan, 2026-12-18: "it's just the same visual quality/art
//! style, not literally a one for one copy"). The helpers are new kit code with the formulas of Boxing's HUD
//! drawing (`ui::hud`'s bar, pill and level pips, `ui::label::panel`, `raster::add_glow`), each named where it is
//! followed; Boxing never calls them.
//!
//! Everything here draws on the finished 360 x 640 bytes ([`super::Drawn::img`]), after the post chain, as Boxing
//! draws its HUD. A rectangle is `(x0, y0, x1, y1)`: the columns `x0..x1` of the rows `y0..y1`, ends excluded (as
//! `ui::hud`'s bar boxes); whatever lies off the picture is cut by its edge (a rectangle is never wrapped round, as a
//! numpy slice with a negative bound would be). An empty rectangle, a radius that is not above 0 or a point that is
//! not a number draws nothing; a share, a lit level or an alpha is held to 0..1 (not a number counts as 0). Each
//! helper that takes a [`DrawLog`] files its box in it (the box asked for, whole, as Boxing's labels and panels are
//! filed), so a game's safe-zone check sees it.

pub use crate::bold::hits::{draw_number, shown, sized}; // the hit numbers' look
pub use crate::font::OUTLINE; // Boxing's text outline colour
pub use crate::ring::hud::big_text; // big outlined text (Boxing's count-in lettering)
pub use crate::ui::label::{PANEL_EDGE, PANEL_FILL}; // `panel`'s colours
pub use crate::ui::{DrawLog, Kind, label, panel}; // outlined text, dark panels

use bf_core::dmath;

use crate::font::{self, ADV};
use crate::img::Rgb8;
use crate::np;
use crate::raster::{GLOW_MAX, glow_kernel};
use crate::ui::{INK, round_i32};

/// A bar's empty well (`ui::hud`'s bar: `[40, 30, 52]`).
const WELL: [u8; 3] = [40, 30, 52];
/// A bar's pale drain trail (`ui::hud`'s bar: `[255, 236, 200]`).
const TRAIL: [u8; 3] = [255, 236, 200];
/// White-hot: a lit pill's text (`ui::hud::ABIL_HOT`).
const HOT: [f64; 3] = [255.0, 250.0, 232.0];
/// An unlit pip (`ui::hud`'s level pips: `[70, 64, 88]`).
const PIP_OFF: [f64; 3] = [70.0, 64.0, 88.0];
/// `panel_clear`'s drop shadow (`ui::label::panel`: `(6, 8, 18)`).
const SHADOW: [u8; 3] = [6, 8, 18];
/// `panel_clear`'s lit line under the top edge (`ui::label::panel`: `(40, 50, 84)`).
const LIT_LINE: [u8; 3] = [40, 50, 84];

/// A number held to 0..1; not a number is 0.
pub(super) fn unit(v: f64) -> f64 {
    if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) }
}

/// The pixels of `(x0, y0, x1, y1)` that lie on the picture, as column and row ranges (empty when none do).
fn on_picture(img: &Rgb8, (x0, y0, x1, y1): (i32, i32, i32, i32)) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
    let cut = |a: i32, n: usize| a.clamp(0, n as i32) as usize;
    let (xa, xb) = (cut(x0, img.w), cut(x1, img.w));
    let (ya, yb) = (cut(y0, img.h), cut(y1, img.h));
    (xa..xb.max(xa), ya..yb.max(ya))
}

/// The rectangle filled with `col`, cut to the picture.
fn fill(img: &mut Rgb8, rect: (i32, i32, i32, i32), col: [u8; 3]) {
    let (xs, ys) = on_picture(img, rect);
    for y in ys {
        for x in xs.clone() {
            img.px_mut(x, y).copy_from_slice(&col);
        }
    }
}

/// The rectangle mixed toward `col` by `a` (`(img * (1 - a) + col * a).astype(np.uint8)`, as `ui::hud`'s mixes),
/// cut to the picture; `skip` leaves the pixels inside it as they are.
fn mix(img: &mut Rgb8, rect: (i32, i32, i32, i32), col: [u8; 3], a: f64, skip: Option<(i32, i32, i32, i32)>) {
    let (xs, ys) = on_picture(img, rect);
    let inside = |x: usize, y: usize| {
        skip.is_some_and(|(sx0, sy0, sx1, sy1)| {
            let (x, y) = (x as i32, y as i32);
            sx0 <= x && x < sx1 && sy0 <= y && y < sy1
        })
    };
    for y in ys {
        for x in xs.clone() {
            if inside(x, y) {
                continue;
            }
            for (p, &c) in img.px_mut(x, y).iter_mut().zip(&col) {
                *p = np::f64_to_u8(f64::from(*p) * (1.0 - a) + f64::from(c) * a);
            }
        }
    }
}

/// A bar row in Boxing's HP-bar look, at any rectangle: a game's own HP bar, timer or meter, filling from its left
/// end (see [`bar_from_right`] for one that fills from its right end). Follows `ui::hud`'s bar: an ink frame one
/// pixel round the rectangle ([`crate::ui::INK`]), the dark well, the pale drain trail out to `drain` (a lagging
/// value that catches up; less than `frac` is `frac`), the fill out to `frac` in `col` with a lit top row
/// (`col x 0.55 + 115`) and a shaded bottom row (`col x 0.65`), and the quarter ticks in ink on its two bottom
/// rows. `low`, when given, is the fill's colour in place of `col` (Boxing turns its bar `[255, 96, 52]` at a
/// quarter of the HP or less and pulses it; when and how is the game's). `frac` and `drain` 0..1. Filed as a panel,
/// frame included.
pub fn bar(
    img: &mut Rgb8,
    log: &mut DrawLog,
    rect: (i32, i32, i32, i32),
    frac: f64,
    drain: f64,
    col: [u8; 3],
    low: Option<[u8; 3]>,
) {
    bar_at(img, log, rect, frac, drain, col, low, false);
}

/// [`bar`] filling from its right end (Boxing's right fighter's bar: damage eats it from the middle).
pub fn bar_from_right(
    img: &mut Rgb8,
    log: &mut DrawLog,
    rect: (i32, i32, i32, i32),
    frac: f64,
    drain: f64,
    col: [u8; 3],
    low: Option<[u8; 3]>,
) {
    bar_at(img, log, rect, frac, drain, col, low, true);
}

#[allow(clippy::too_many_arguments)] // bar's arguments and the end it fills from
fn bar_at(
    img: &mut Rgb8,
    log: &mut DrawLog,
    (x0, y0, x1, y1): (i32, i32, i32, i32),
    frac: f64,
    drain: f64,
    col: [u8; 3],
    low: Option<[u8; 3]>,
    from_right: bool,
) {
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let frac = unit(frac);
    let drain = unit(drain).max(frac);
    let w = x1 - x0;
    // the frame and the empty well
    fill(img, (x0 - 1, y0 - 1, x1 + 1, y1 + 1), INK);
    fill(img, (x0, y0, x1, y1), WELL);
    let (ft, fh) = (f64::from(w) * drain, f64::from(w) * frac);
    let seg = |len: f64| {
        if from_right {
            (x1.saturating_sub(round_i32(len)), x1)
        } else {
            (x0, x0.saturating_add(round_i32(len)))
        }
    };
    let (seg_t, seg_h) = (seg(ft), seg(fh));
    if seg_t.1 > seg_t.0 {
        fill(img, (seg_t.0, y0, seg_t.1, y1), TRAIL);
    }
    if seg_h.1 > seg_h.0 {
        let bc = low.unwrap_or(col).map(f64::from);
        let rgb = |c: [f64; 3]| c.map(np::clip_u8);
        fill(img, (seg_h.0, y0, seg_h.1, y1), rgb(bc));
        fill(img, (seg_h.0, y0, seg_h.1, y0 + 1), rgb(bc.map(|v| v * 0.55 + 115.0)));
        fill(img, (seg_h.0, y1 - 1, seg_h.1, y1), rgb(bc.map(|v| v * 0.65)));
    }
    // the quarter ticks
    for k in 1..4 {
        let xt = x0 + round_i32(f64::from(w * k) / 4.0);
        fill(img, (xt, y1 - 2, xt + 1, y1), INK);
    }
    log.note(x0 - 1, y0 - 1, x1 + 1, y1 + 1, Kind::Panel, "bar");
}

/// A lit pill with centred outlined text (a move's level pill, the active special, a lit letter), as Boxing lights
/// its ability pills (`ui::hud`'s pill, under a name in use): a rectangle with corners rounded by 2.5 px, its body
/// `col x 0.74 + 22`, its two top rows lit (`col x 0.9 + 60`) and its bottom row shaded (`col x 0.55 + 6`), an
/// anti-aliased edge and a soft halo, all mixed into the picture by `lit` (0..1; Boxing draws none under 0.004).
/// The text is Boxing's scale-1 pixel font centred in the rectangle (`(w - text width) / 2` and `(h - 7) / 2`, so
/// Boxing's own 10-row pill, three pixels wider than the text each side, puts it where Boxing does), in
/// `col x 0.85 + 38` turning white-hot as `lit` rises, its outline turning from [`OUTLINE`] to a deep shade of `col`
/// so the pill reads as one glow. Unlit, it is the text alone in the colour. Filed as a panel (the rectangle and its
/// halo pixel) and the text as a label.
pub fn pill(img: &mut Rgb8, log: &mut DrawLog, rect: (i32, i32, i32, i32), text: &str, col: [u8; 3], lit: f64) {
    let (px0, py0, px1, py1) = rect;
    if px1 <= px0 || py1 <= py0 {
        return;
    }
    let g = unit(lit);
    let col = col.map(f64::from);
    if g > 0.004 {
        pill_body(img, rect, col, g);
    }
    log.note(px0 - 1, py0 - 1, px1 + 1, py1 + 1, Kind::Panel, text);
    if text.is_empty() {
        return;
    }
    let nw = text.chars().count() as i32 * ADV - 1;
    let (tx, ty) = (
        px0 + (px1 - px0 - nw).div_euclid(2),
        py0 + (py1 - py0 - 7).div_euclid(2),
    );
    // `ui::hud`'s ability row, unlocked: ncol = ncol * (1 - g) + HOT * g; the outline lit toward col * 0.38
    let ink0 = OUTLINE.map(f64::from);
    let ncol: [f64; 3] = std::array::from_fn(|c| np::clip(col[c] * 0.85 + 38.0, 0.0, 255.0) * (1.0 - g) + HOT[c] * g);
    let ol: [f64; 3] = std::array::from_fn(|c| ink0[c] * (1.0 - g) + np::clip(col[c] * 0.38, 0.0, 255.0) * g);
    let trunc = |c: [f64; 3]| c.map(|v| v as u8);
    let m = font::text_mask(text, 1);
    font::stamp(img, &m, tx, ty, trunc(ncol), Some(trunc(ol)), true, 1.0);
    log.note(tx, ty, tx + m.w as i32, ty + m.h as i32, Kind::Label, text);
}

/// The pill's body (`ui::hud`'s pill, with its rectangle and glow given): the rounded rectangle's coverage, its
/// halo, the three bands, mixed in by `g`.
fn pill_body(img: &mut Rgb8, (px0, py0, px1, py1): (i32, i32, i32, i32), col: [f64; 3], g: f64) {
    let (cx0, cx1) = ((px0 - 1).max(0), (px1 + 1).min(img.w as i32));
    let (cy0, cy1) = ((py0 - 1).max(0), (py1 + 1).min(img.h as i32));
    // the body colour is a float32 in Boxing's (its region is float32); the edge rows float64
    let body = col.map(|v| f64::from(np::clip(v * 0.74 + 22.0, 0.0, 255.0) as f32));
    let lit = col.map(|v| np::clip(v * 0.9 + 60.0, 0.0, 255.0));
    let shade = col.map(|v| np::clip(v * 0.55 + 6.0, 0.0, 255.0));
    // distance outside a rounded rectangle (corner radius 2.5): 0 inside, growing outward
    let outside = |centre: f64, lo: i32, hi: i32| {
        np::maximum(
            np::maximum(f64::from(lo) + 2.5 - centre, centre - (f64::from(hi) - 2.5)),
            0.0,
        )
    };
    for yy in cy0..cy1 {
        let qy = outside(f64::from(yy) + 0.5, py0, py1);
        let band = yy - py0;
        let colour = if band >= py1 - py0 - 1 {
            shade
        } else if band <= 1 {
            lit
        } else {
            body
        };
        for xx in cx0..cx1 {
            let qx = outside(f64::from(xx) + 0.5, px0, px1);
            let dist = dmath::hypot(qx, qy) - 2.5;
            let core = if dist <= -0.5 {
                0.92
            } else if dist <= 0.5 {
                0.92 * (0.5 - dist)
            } else {
                0.0
            };
            // the soft halo
            let halo = np::clip(0.24 * (1.2 - dist) / 1.2, 0.0, 0.24) * if dist > -0.5 { 1.0 } else { 0.0 };
            let a = np::maximum(core, halo) * g;
            for (p, c) in img.px_mut(xx as usize, yy as usize).iter_mut().zip(colour) {
                *p = np::clip_u8(f64::from(*p) * (1.0 - a) + c * a);
            }
        }
    }
}

/// A small lit dot of radius `r` px at `at` (a beat pip, a turn marker), in the look of Boxing's level pips (an ink
/// frame round a lit fill of `col x 0.9 + 30`, or `[70, 64, 88]` unlit) made round and lit as its pills are: an ink
/// ring one pixel wide, the fill from unlit to lit by `lit` (0..1), its top lit toward `col x 0.9 + 60` and its
/// bottom shaded toward `col x 0.55 + 6`, anti-aliased edges (the pill's half-pixel ramp) and, lit, the pill's soft
/// halo outside the ring.
pub fn pip(img: &mut Rgb8, at: (f64, f64), r: f64, col: [u8; 3], lit: f64) {
    if !(r.is_finite() && r > 0.0 && at.0.is_finite() && at.1.is_finite()) {
        return;
    }
    let g = unit(lit);
    let col = col.map(f64::from);
    let toward = |a: [f64; 3], b: [f64; 3]| -> [f64; 3] { std::array::from_fn(|c| a[c] * (1.0 - g) + b[c] * g) };
    let body = toward(PIP_OFF, col.map(|v| np::clip(v * 0.9 + 30.0, 0.0, 255.0)));
    let top = toward(PIP_OFF, col.map(|v| np::clip(v * 0.9 + 60.0, 0.0, 255.0)));
    let bottom = toward(PIP_OFF, col.map(|v| np::clip(v * 0.55 + 6.0, 0.0, 255.0)));
    let ink = INK.map(f64::from);
    let ro = r + 1.0;
    let reach = ro + 1.2;
    let (xa, xb) = ((at.0 - reach).floor() as i64, (at.0 + reach).ceil() as i64);
    let (ya, yb) = ((at.1 - reach).floor() as i64, (at.1 + reach).ceil() as i64);
    let (w, h) = (img.w as i64, img.h as i64);
    // the pill's coverage of an edge at signed distance `d` (negative inside): a half-pixel ramp
    let cover = |d: f64| {
        if d <= -0.5 {
            1.0
        } else if d <= 0.5 {
            0.5 - d
        } else {
            0.0
        }
    };
    for y in ya.max(0)..yb.min(h) {
        for x in xa.max(0)..xb.min(w) {
            let (dx, dy) = (x as f64 + 0.5 - at.0, y as f64 + 0.5 - at.1);
            let d = dmath::hypot(dx, dy);
            let fill = if dy < -0.35 * r {
                top
            } else if dy > 0.45 * r {
                bottom
            } else {
                body
            };
            let p = img.px_mut(x as usize, y as usize);
            let mut v: [f64; 3] = std::array::from_fn(|c| f64::from(p[c]));
            // the halo, the ink ring, the fill, each over what is under it
            let halo = np::clip(0.24 * (1.2 - (d - ro)) / 1.2, 0.0, 0.24) * g;
            let layers = [(halo, body), (cover(d - ro), ink), (cover(d - r), fill)];
            for (a, c) in layers {
                if a > 0.0 {
                    v = std::array::from_fn(|k| v[k] * (1.0 - a) + c[k] * a);
                }
            }
            for (pc, vc) in p.iter_mut().zip(v) {
                *pc = np::clip_u8(vc);
            }
        }
    }
}

/// An additive glow on the finished frame (a HUD glow after the post chain): Boxing's glow kernel
/// (`raster::glow_kernel`: a round falloff banded into fifths and dithered) of radius `r` px (rounded, held to
/// 1..=60), centred on the rounded `at`, times `k` and `col`, added to the bytes and held to 255, as
/// `raster::add_glow` adds a glow to the frame before the bloom. A `k` or an `r` not above 0 adds nothing (so a
/// glow fading by its radius goes out).
pub fn glow_add(img: &mut Rgb8, at: (f64, f64), r: f64, col: [u8; 3], k: f64) {
    if at.0.is_nan() || at.1.is_nan() || r.is_nan() || r <= 0.0 || k.is_nan() || k <= 0.0 {
        return;
    }
    let r = bf_core::py::round_half_even(r).clamp(1.0, GLOW_MAX as f64) as i64;
    let kernel = glow_kernel(r as usize);
    let (x, y) = (bf_core::py::round_half_even(at.0), bf_core::py::round_half_even(at.1));
    let (w, h) = (img.w as f64, img.h as f64);
    let rf = r as f64;
    if x + rf + 1.0 <= 0.0 || y + rf + 1.0 <= 0.0 || x - rf >= w || y - rf >= h {
        return;
    }
    let (x, y) = (x as i64, y as i64);
    let col = col.map(f64::from);
    for py in (y - r).max(0)..(y + r + 1).min(img.h as i64) {
        let ky = (py - (y - r)) as usize;
        for px in (x - r).max(0)..(x + r + 1).min(img.w as i64) {
            let kx = (px - (x - r)) as usize;
            let kk = kernel.data[ky * kernel.w + kx] * k;
            if kk == 0.0 {
                continue;
            }
            for (p, c) in img.px_mut(px as usize, py as usize).iter_mut().zip(col) {
                *p = np::clip_u8(f64::from(*p) + kk * c);
            }
        }
    }
}

/// `panel` see-through: Boxing's HUD box (`ui::label::panel`: a drop shadow two pixels down and right, the fill, a
/// 1 px edge and a lighter line under the top edge) on the rectangle, the picture showing under the fill and the
/// shadow at `alpha` (0..1: `img x (1 - alpha) + colour x alpha`, as Boxing's HUD mixes), the edge and the lit line
/// solid. At `alpha` 1 it is `panel(x0, y0, x1 - 1, y1 - 1, fill, edge)` to the byte for a rectangle two pixels or
/// more each way (Pillow's outline of a box one pixel high or wide has quirks of its own that are not followed).
/// Filed as `panel` files its box (with its shadow).
pub fn panel_clear(
    img: &mut Rgb8,
    log: &mut DrawLog,
    rect: (i32, i32, i32, i32),
    fill: [u8; 3],
    alpha: f64,
    edge: [u8; 3],
) {
    let (x0, y0, x1, y1) = rect;
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let a = unit(alpha);
    // the shadow where the box does not cover it, then the fill
    mix(img, (x0 + 2, y0 + 2, x1 + 2, y1 + 2), SHADOW, a, Some(rect));
    mix(img, rect, fill, a, None);
    // the edge (Pillow's 1 px outline of the box's corners x0, y0, x1 - 1, y1 - 1)
    self::fill(img, (x0, y0, x1, y0 + 1), edge);
    self::fill(img, (x0, y1 - 1, x1, y1), edge);
    self::fill(img, (x0, y0, x0 + 1, y1), edge);
    self::fill(img, (x1 - 1, y0, x1, y1), edge);
    // the lit line: Pillow's line from (x0 + 1, y0 + 1) to (x1 - 2, y0 + 1), both ends drawn
    let (la, lb) = (x0 + 1, x1 - 2);
    self::fill(img, (la.min(lb), y0 + 1, la.max(lb) + 1, y0 + 2), LIT_LINE);
    log.note(x0, y0, x1 + 2, y1 + 2, Kind::Panel, "");
}
