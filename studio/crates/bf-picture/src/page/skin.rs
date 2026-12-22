//! The HUD's drawing at Boxing's quality (the Bar Fight look plan; look spike 2): an ink panel, a ball's HP bar, a pill
//! lit and dark, a lit pip, the lit edge that names a side, the light round what is on, and the colours they share.
//! The HUD ([`super::hud`]), the mini-map ([`super::minimap`]), a special's banner ([`super::specials`]) and the cards
//! ([`super::cards`]) draw with them, each part at its own place: nothing here knows a fighter, a side or a place on
//! the screen.
//!
//! They are the look kit's own helpers ([`crate::boxlook::text`]: Boxing's panels, bars, pills, pips and glows) with
//! what a Bar Fight's parts need on top: the page seen dark through a panel, the gloss a bar twice as high as Boxing's
//! takes, a popped ball's cracked bar, a dark pill in the lit one's shape, the hollow pips of the beats to come, a
//! light that follows a box's edge, an oval pool of light, and a picture set into a panel with its lit beads (the map's
//! page and its balls).
//! All of it goes on the finished frame, after the post chain, as Boxing's HUD does.
//!
//! A box is `[x0, y0, x1, y1]`: the columns `x0..x1` of the rows `y0..y1`. The kit files a box in the log it is given;
//! what a part of the screen is called, its own drawing files, so nothing here is logged.

use bf_core::dmath;

use super::lit::{STEP, lifted};
use crate::bold::px::{self, Surface};
use crate::boxlook::text::{self, DrawLog, PANEL_EDGE, PANEL_FILL};
use crate::camera::V3;
use crate::config::BAYER;
use crate::img::Rgb8;
use crate::np;
use crate::ui::{self, round_i32};

/// The screen's red: the shooter's edge, the one's beat and the camera's view on the mini-map.
pub(crate) const RED: V3 = [255.0, 59.0, 48.0];
/// A bar's fill at a quarter of the ball's HP or less, as Boxing's bars turn.
pub(crate) const LOW: V3 = [255.0, 96.0, 52.0];
/// The totals, the banner's words and the beat now.
pub(crate) const CREAM: [u8; 3] = [255, 244, 224];
/// The K.O. number.
pub(crate) const GOLD: [u8; 3] = [255, 214, 96];
/// White-hot: a lit pill's word and the box round an active one, as Boxing's.
pub(crate) const HOT: [u8; 3] = [255, 250, 232];
/// A dark pill's word.
pub(crate) const LOCKED: [u8; 3] = [96, 94, 116];
/// The one's beat while it is on, and its ring while it is to come or past.
const ONE: ([u8; 3], V3) = ([255, 92, 70], [170.0, 50.0, 46.0]);
/// The other beats' rings, and the dark inside every ring.
const RING: V3 = [70.0, 64.0, 88.0];
const HOLE: V3 = [8.0, 10.0, 20.0];
/// The light round the beat now (round the one, [`RED`]).
const WARM: V3 = [255.0, 236.0, 190.0];
/// A panel's shadow on what lies under it, and how much of it (look spike 2's drop shadow).
const SHADOW: (V3, f64) = ([6.0, 8.0, 18.0], 0.75);
/// A bar's empty well under its top edge.
const WELL_SHADE: [u8; 3] = [26, 20, 36];
/// A popped ball's bar: its crack's dark line, and the light on its edge with how strong it is.
const CRACK: (V3, V3, f64) = ([12.0, 16.0, 30.0], [120.0, 110.0, 140.0], 0.6);
/// How dark a panel's edge shades what is set into it.
const INSET: f64 = 0.35;
/// A dark pill's body inside its ink frame.
const PILL_DARK: V3 = [30.0, 28.0, 46.0];

/// The box as the kit takes it.
fn kit_box([x0, y0, x1, y1]: [i32; 4]) -> (i32, i32, i32, i32) {
    (x0, y0, x1, y1)
}

/// The colour `col` as bytes.
fn bytes(col: V3) -> [u8; 3] {
    col.map(np::clip_u8)
}

/// The pixels `x0..x1`, `y0..y1` mixed toward `col` at strength `a`.
pub(crate) fn rect<S: Surface + ?Sized>(s: &mut S, [x0, y0, x1, y1]: [i32; 4], col: V3, a: f64) {
    for y in y0..y1 {
        for x in x0..x1 {
            s.mix(x, y, col, a);
        }
    }
}

/// A side's colour as its name is written on a panel: lifted ([`lifted`]), then paled as Boxing writes a fighter's
/// (`col x 0.85 + 38`), so a near-black side's reads too.
pub(crate) fn written(col: V3) -> [u8; 3] {
    bytes(lifted(col).map(|v| v * 0.85 + 38.0))
}

/// The dark edge of a lit pill's word: its colour's deep shade, so the pill reads as one glow.
pub(crate) fn deep(col: V3) -> [u8; 3] {
    bytes(col.map(|v| v * 0.38))
}

/// An ink panel on the box `b`: Boxing's HUD box ([`text::panel_clear`]) with its drop shadow two pixels down and
/// right, its 1 px edge and the lit line under it, `see` of what lies under it showing through its fill (0 none), as
/// dark as the panel's own shadow has it, so the words on it read over the bright page as over the desk.
pub(crate) fn ink_panel(img: &mut Rgb8, b: [i32; 4], see: f64) {
    if see > 0.0 {
        rect(img, b, SHADOW.0, SHADOW.1);
    }
    text::panel_clear(img, &mut DrawLog::new(), kit_box(b), PANEL_FILL, 1.0 - see, PANEL_EDGE);
}

/// A bar of light in the colour `col` along a panel's edge, on the box `b`: its two top rows lit and its two bottom
/// rows shaded, as the bars are.
pub(crate) fn lit_edge(img: &mut Rgb8, b: [i32; 4], col: V3) {
    let [x0, y0, x1, y1] = b;
    rect(img, b, col, 1.0);
    rect(
        img,
        [x0, y0, x1, y0 + 2],
        col.map(|v| (v * 0.55 + 115.0).min(255.0)),
        1.0,
    );
    rect(img, [x0, y1 - 2, x1, y1], col.map(|v| v * 0.65), 1.0);
}

/// A band `w` pixels wide just inside the box `b`, all round it, in `col` at strength `a`.
pub(crate) fn band(img: &mut Rgb8, [x0, y0, x1, y1]: [i32; 4], w: i32, col: V3, a: f64) {
    for b in [
        [x0, y0, x1, y0 + w],
        [x0, y1 - w, x1, y1],
        [x0, y0 + w, x0 + w, y1 - w],
        [x1 - w, y0 + w, x1, y1 - w],
    ] {
        rect(img, b, col, a);
    }
}

/// A ball's HP bar on the box `b`, its ink frame a pixel round it, filling from its left end: Boxing's bar
/// ([`text::bar`]: the dark well, the drain's pale trail out to `drain`, the fill out to `hp`, the quarter ticks), its
/// fill in `col`, or [`LOW`] while the ball has a quarter of its HP or less; `hp` and `drain` are shares of the ball's
/// whole HP, 0 to 1. A bar twice as high as Boxing's takes twice its gloss: the fill's two top rows lit and the third
/// between, its two bottom rows shaded, and the well shaded under its top edge. A ball standing shows two columns of
/// its bar at the least; a `popped` one's is empty and cracked across. A share past either end is the end, one that is
/// no number is none, and what of the bar lies off the picture is not drawn.
pub(crate) fn hp_bar(img: &mut Rgb8, b: [i32; 4], hp: f64, drain: f64, col: V3, popped: bool) {
    bar_at(img, b, hp, drain, col, popped, false);
}

/// [`hp_bar`] filling from its right end: side B's, so both sides' balls lose their HP toward the middle.
pub(crate) fn hp_bar_from_right(img: &mut Rgb8, b: [i32; 4], hp: f64, drain: f64, col: V3, popped: bool) {
    bar_at(img, b, hp, drain, col, popped, true);
}

fn bar_at(img: &mut Rgb8, b: [i32; 4], hp: f64, drain: f64, col: V3, popped: bool, from_right: bool) {
    let [x0, y0, x1, y1] = b;
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let w = f64::from(x1 - x0);
    let low = hp <= 0.25;
    let col = if low { LOW } else { col };
    let hp = if popped || hp.is_nan() || hp <= 0.0 {
        0.0
    } else {
        hp.max(2.0 / w).min(1.0)
    };
    let drain = drain.max(hp).min(1.0);
    let bar = if from_right { text::bar_from_right } else { text::bar };
    bar(img, &mut DrawLog::new(), kit_box(b), hp, drain, bytes(col), None);
    // the columns a share of the bar takes, as the kit's bar has them
    let span = |share: f64| {
        let n = round_i32(w * share);
        if from_right { (x1 - n, x1) } else { (x0, x0 + n) }
    };
    let (trail, full) = (span(drain), span(hp));
    let well = if from_right {
        [x0, y0, trail.0, y0 + 1]
    } else {
        [trail.1, y0, x1, y0 + 1]
    };
    rect(img, well, WELL_SHADE.map(f64::from), 1.0);
    if full.1 > full.0 {
        let row = |img: &mut Rgb8, y: i32, c: V3| rect(img, [full.0, y, full.1, y + 1], bytes(c).map(f64::from), 1.0);
        row(img, y0 + 1, col.map(|v| v * 0.55 + 115.0));
        row(img, y0 + 2, col.map(|v| v * 0.8 + 50.0));
        // the row over the kit's shaded one, but for the ticks that stand on both
        let (foot, wide, high) = (y1 - 1, img.w as i32, img.h as i32);
        for x in full.0.max(0)..full.1.min(wide) {
            if (0..high).contains(&foot) && img.px(x as usize, foot as usize) != ui::INK {
                rect(
                    img,
                    [x, y1 - 2, x + 1, y1 - 1],
                    bytes(col.map(|v| v * 0.65)).map(f64::from),
                    1.0,
                );
            }
        }
    }
    if popped {
        crack(img, b);
    }
}

/// The crack across a popped ball's empty bar: a jagged line down its middle with a splinter off it, dark with the
/// light on one edge.
fn crack(img: &mut Rgb8, [x0, y0, x1, y1]: [i32; 4]) {
    let (dark, light, a) = CRACK;
    let (cx, h) = (f64::from(x0 + x1) / 2.0, f64::from(y1 - y0));
    // its corners, shares of the bar's height across from its middle and down from its top
    let at = |(u, v): (f64, f64)| (cx + u * h, f64::from(y0) + v * h);
    let lines: [&[(f64, f64)]; 2] = [
        &[(-0.34, 0.04), (-0.04, 0.36), (-0.12, 0.56), (0.3, 0.96)],
        &[(-0.04, 0.36), (0.36, 0.2)],
    ];
    for (off, col, k) in [(0.0, dark, 1.0), (1.0, light, a)] {
        for line in lines {
            let pts: Vec<(f64, f64)> = line.iter().map(|&p| at(p)).map(|(x, y)| (x + off, y)).collect();
            px::polyline(img, &pts, 1.0, col, k);
        }
    }
}

/// A lit pill's body on the box `b` in `col`, `g` of it lit: Boxing's ([`text::pill`]), its two top rows lit, its
/// bottom one shaded, its corners rounded and a soft halo round it. Its word goes over it in [`HOT`], edged in
/// [`deep`].
pub(crate) fn lit_pill(img: &mut Rgb8, b: [i32; 4], col: V3, g: f64) {
    text::pill(img, &mut DrawLog::new(), kit_box(b), "", bytes(col), g);
}

/// A pill whose special is not ready on the box `b`: dark in an ink frame, in the lit pill's shape. Its word goes over
/// it in [`LOCKED`].
pub(crate) fn dark_pill(img: &mut Rgb8, [x0, y0, x1, y1]: [i32; 4]) {
    rounded(img, [x0, y0, x1, y1], 2.5, ui::INK.map(f64::from));
    rounded(img, [x0 + 1, y0 + 1, x1 - 1, y1 - 1], 1.5, PILL_DARK);
}

/// The box `b` in `col`, its corners rounded by `r` pixels, a half-pixel ramp on its edge as the lit pill's.
fn rounded(img: &mut Rgb8, [x0, y0, x1, y1]: [i32; 4], r: f64, col: V3) {
    let outside = |c: f64, lo: i32, hi: i32| (f64::from(lo) + r - c).max(c - (f64::from(hi) - r)).max(0.0);
    for y in y0..y1 {
        for x in x0..x1 {
            let (qx, qy) = (outside(f64::from(x) + 0.5, x0, x1), outside(f64::from(y) + 0.5, y0, y1));
            let d = dmath::hypot(qx, qy) - r;
            img.mix(x, y, col, (0.5 - d).clamp(0.0, 1.0));
        }
    }
}

/// A beat's pip at `c`: the `current` beat's white-hot ([`text::pip`] in [`CREAM`], or red on the `one`) with a glint
/// and its light round it; any other a hollow ring in ink, the one's red.
pub(crate) fn lit_pip(img: &mut Rgb8, c: (f64, f64), current: bool, one: bool) {
    if current {
        let (col, glow) = if one { (ONE.0, RED) } else { (CREAM, WARM) };
        hud_glow(img, c, 8.0, glow, 0.6);
        text::pip(img, c, 3.7, col, 1.0);
        px::disc(img, c, 2.9, col.map(f64::from), 0.75);
        px::disc(img, (c.0 - 0.9, c.1 - 0.9), 1.2, [255.0; 3], 0.9);
    } else {
        px::disc(img, c, 3.8, HOLE, 1.0);
        px::ring(img, c, 3.3, 1.2, if one { ONE.1 } else { RING }, 1.0);
    }
}

/// A light of the radius `r` and the colour `col` round the point `c`, `k` times as strong, on the finished frame:
/// Boxing's glow ([`text::glow_add`]: its falloff, banded into fifths and dithered), but round the point itself, where
/// the kit's lies round the nearest pixel's middle and so up to a pixel off a beat's pip; dithered from that point too,
/// so it looks the same wherever it is.
pub(crate) fn hud_glow(img: &mut Rgb8, c: (f64, f64), r: f64, col: V3, k: f64) {
    let (mx, my) = (c.0.floor() as i32, c.1.floor() as i32);
    let reach = r.ceil() as i32 + 1;
    for y in my - reach..=my + reach {
        for x in mx - reach..=mx + reach {
            let d = dmath::hypot(f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1) / (r + 0.5);
            let bayer = BAYER[((y - my) & 3) as usize][((x - mx) & 3) as usize];
            img.add(x, y, col, k * falloff(d, bayer));
        }
    }
}

/// How strong a glow is a share `d` of its reach from its middle (none from 1 on): Boxing's falloff
/// (`raster::glow_kernel`), banded into fifths, the dither's value `bayer` deciding which pixels take the next.
fn falloff(d: f64, bayer: f64) -> f64 {
    np::floor_dither(dmath::pow((1.0 - d).clamp(0.0, 1.0), 1.7), 5.0, bayer, 0.999)
}

/// A light round the box `b` in `col`, `k` times as strong at its edge and gone `r` pixels off it, kept inside the box
/// `on` (the panel it lies on): [`hud_glow`]'s falloff off a box's edge.
pub(crate) fn halo(img: &mut Rgb8, on: [i32; 4], [x0, y0, x1, y1]: [i32; 4], r: f64, col: V3, k: f64) {
    let off = |v: i32, lo: i32, hi: i32| f64::from((lo - v).max(v - (hi - 1)).max(0));
    let reach = r.ceil() as i32;
    for y in (y0 - reach).max(on[1])..(y1 + reach).min(on[3]) {
        for x in (x0 - reach).max(on[0])..(x1 + reach).min(on[2]) {
            let (dx, dy) = (off(x, x0, x1), off(y, y0, y1));
            let d = dmath::hypot(dx, dy) / (r + 0.5);
            img.add(x, y, col, k * falloff(d, BAYER[(y & 3) as usize][(x & 3) as usize]));
        }
    }
}

/// A pool of light in `col` on the box `on`, `k` strong at its middle `c` and gone `far` across and down from it:
/// [`hud_glow`]'s falloff over an oval, in the dithered steps the page is lit in, and none of it past the box.
pub(crate) fn pool(img: &mut Rgb8, on: [i32; 4], c: (f64, f64), far: (f64, f64), col: V3, k: f64) {
    for y in ((c.1 - far.1) as i32).max(on[1])..((c.1 + far.1) as i32 + 1).min(on[3]) {
        for x in ((c.0 - far.0) as i32).max(on[0])..((c.0 + far.0) as i32 + 1).min(on[2]) {
            let d = dmath::hypot((f64::from(x) + 0.5 - c.0) / far.0, (f64::from(y) + 0.5 - c.1) / far.1);
            let v = k * dmath::pow((1.0 - d).clamp(0.0, 1.0), 1.7);
            let bayer = BAYER[(y & 3) as usize][(x & 3) as usize];
            for (o, c) in img.px_mut(x as usize, y as usize).iter_mut().zip(col) {
                *o = np::clip_u8(f64::from(*o) + np::floor_dither_step(v * c, STEP, bayer));
            }
        }
    }
}

/// A ball small on the mini-map, `r` pixels round at `c`: a lit bead in `col` ([`text::pip`], in its ink ring) with its
/// light round it and a glint, `lamp` of it lit (a lights-out's dark).
pub(crate) fn bead(img: &mut Rgb8, c: (f64, f64), r: f64, col: V3, lamp: f64) {
    hud_glow(img, c, r + 2.0, col, 0.5 * lamp);
    text::pip(img, c, r, bytes(col.map(|v| v * lamp)), 1.0);
    px::disc(img, (c.0 - 0.3 * r, c.1 - 0.3 * r), 0.35 * r, [255.0 * lamp; 3], 0.8);
}

/// The part of `src` in the box `b` set into a panel on the same place of `img`: an ink line round it, and the shade of
/// that edge on its top row and its first column.
pub(crate) fn inset(img: &mut Rgb8, src: &Rgb8, b: [i32; 4]) {
    let [x0, y0, x1, y1] = b;
    for y in y0..y1 {
        for x in x0..x1 {
            let (x, y) = (x as usize, y as usize);
            img.px_mut(x, y).copy_from_slice(src.px(x, y));
        }
    }
    let ink = ui::INK.map(f64::from);
    rect(img, [x0, y0, x1, y0 + 1], ink, INSET);
    rect(img, [x0, y0 + 1, x0 + 1, y1], ink, INSET);
    band(img, [x0 - 1, y0 - 1, x1 + 1, y1 + 1], 1, ink, 1.0);
}
