//! The festival stage at sunset (design 5.2 and 6.2, JV2), ported from the sketch kit `kit14.js`: its geometry
//! (`useGeo`, `tc`, `sqRect`), the static scene (`stage7` with `cab7`, `rim7`; `crowd7`) and what moves on it every
//! frame (`wall7`'s LED bars, `lights7`).
//!
//! The world is the 360 x 640 frame at zoom 1. A [`View`] ([`super::pen`]) maps the world onto a picture: the frame through the camera,
//! or the static layers, which are drawn once at twice the size ([`Layers`]) and sampled through the camera each
//! frame, so a close-up stays sharp.

use bf_core::dmath;
use bf_stagedive::time::VIDEO;

use super::banner::TOP_BAR;
use super::pen::{Pen, Rgba, View};
use crate::bold::px;
use crate::camera::V3;
use crate::config::{H, W, lerp};
use crate::img::{Img, Rgb8};

/// A colour from its hex code.
const fn hex(h: u32) -> V3 {
    [((h >> 16) & 255) as f64, ((h >> 8) & 255) as f64, (h & 255) as f64]
}

/// The kit's dark ink.
pub const INK: V3 = hex(0x150f22);
/// The sky at the top.
pub const BG: V3 = hex(0x120c2a);
/// The sunset at the bottom of the sky.
pub const STAND: V3 = hex(0xd0583a);
/// The crowd's shirts.
pub const CROWD: [V3; 8] = [
    hex(0xffd0a0),
    hex(0x3ad0c0),
    hex(0xff7a5a),
    hex(0xf4e8d0),
    hex(0x2a8aa0),
    hex(0xffb84a),
    hex(0xe85a8a),
    hex(0x6ae0d0),
];
/// The stage's light: the rim, the speakers' LEDs, the LED wall's bars.
pub const LINE: V3 = hex(0x3ae8d8);
/// The second light: the LED wall's peaks and every other beam.
pub const LINE2: V3 = hex(0xff9a5a);
/// The warm white of the other beams.
pub const LIGHT: V3 = hex(0xffe8c0);
const WHITE: V3 = [255.0, 255.0, 255.0];

/// The kit's square width (`CW`) the other sizes were drawn for.
const KIT_CW: f64 = 44.0;
/// The kit's ball radius (`BR`) on its square.
const KIT_BR: f64 = 16.0;
/// The kit's 6 x 6 floor's middle (`Y0 + 3 * CH`), where every floor's middle sits.
const FLOOR_MID: f64 = 336.0;
/// The top of the LED wall: just under the top bar (Ruling 39); the band above the bar shows the truss and its lamps.
pub const LED_TOP: f64 = TOP_BAR + 4.0;
/// The top of the lighting truss, in the band above the top bar (outside the safe zone), so the whole stage shows it.
const TRUSS_Y: f64 = 58.0;
/// Where the lamps hang from the truss: their light's middle.
const LAMP_Y: f64 = TRUSS_Y + 17.0;
/// How many times the beams sweep to and fro over the video, so they end where they started and the video loops.
const SWEEPS: f64 = 7.0;

/// `a` mixed toward `b` by `k` (the kit's `mix`).
pub fn mix(a: V3, b: V3, k: f64) -> V3 {
    let k = k.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// Where the stage stands for a side of `n` squares (`useGeo`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geo {
    /// Squares a side.
    pub n: u8,
    /// A square's width: `min(44, 300 / n)`.
    pub cw: f64,
    /// A square's height: `cw * 38 / 44`.
    pub ch: f64,
    /// The floor's left edge: the floor is centred at x 180.
    pub x0: f64,
    /// The floor's back edge: its middle is at y 336.
    pub y0: f64,
}

impl Geo {
    /// The stage of side `n`.
    pub fn new(n: u8) -> Geo {
        let n = n.max(1);
        let cw = KIT_CW.min(300.0 / f64::from(n));
        let ch = cw * 38.0 / 44.0;
        Geo {
            n,
            cw,
            ch,
            x0: W as f64 / 2.0 - f64::from(n) * cw / 2.0,
            y0: FLOOR_MID - f64::from(n) * ch / 2.0,
        }
    }

    /// The kit's sizes times this: 1 for a square as wide as the kit's.
    pub fn k(&self) -> f64 {
        self.cw / KIT_CW
    }

    /// The middle of square `(c, r)` (`tc`); fractions give the points between squares.
    pub fn tc(&self, c: f64, r: f64) -> (f64, f64) {
        (self.x0 + self.cw * (c + 0.5), self.y0 + self.ch * (r + 0.5))
    }

    /// Square `(c, r)` as `(x, y, w, h)`, `ins` in from each side (`sqRect`).
    pub fn sq_rect(&self, c: f64, r: f64, ins: f64) -> (f64, f64, f64, f64) {
        (
            self.x0 + c * self.cw + ins,
            self.y0 + r * self.ch + ins,
            self.cw - 2.0 * ins,
            self.ch - 2.0 * ins,
        )
    }

    /// A fighter's ball radius: the kit's `BR` (16 on its 44 px square) at this stage's size, so the ball is 0.73 of
    /// a square across (stills #11). Every ball on the stage, in the crowd and in the powers' strokes is this size.
    pub fn ball_r(&self) -> f64 {
        KIT_BR * self.k()
    }

    /// Where a fighter's ball sits on square `(c, r)`: `0.45` of its radius above the square's middle.
    pub fn ball_at(&self, c: f64, r: f64) -> (f64, f64) {
        let (x, y) = self.tc(c, r);
        (x, y - 0.45 * self.ball_r())
    }

    /// The floor's right edge.
    pub fn x1(&self) -> f64 {
        self.x0 + f64::from(self.n) * self.cw
    }

    /// The floor's front edge (`FY`).
    pub fn front(&self) -> f64 {
        self.y0 + f64::from(self.n) * self.ch
    }

    /// The depth of the stage's front face (`SD`).
    pub fn face(&self) -> f64 {
        22.0 * self.k()
    }

    /// The bottom of the LED wall: just above the floor.
    pub fn led_bottom(&self) -> f64 {
        self.y0 - 16.0
    }
}

/// How much bigger than the frame the static layers are drawn.
pub const LAYER_SCALE: f64 = 2.0;

/// The static scene, drawn once at [`LAYER_SCALE`] times the size: what is behind the fighters (the sky, the
/// truss, the LED wall's frame, the speaker stacks, the stage and its rim light) and the crowd in front of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Layers {
    /// Behind the fighters: RGB.
    pub back: Rgb8,
    /// The crowd in front of the stage and at its sides: RGBA.
    pub crowd: Img<u8>,
}

impl Layers {
    /// The layers of the stage `geo`.
    pub fn new(geo: &Geo) -> Layers {
        let v = View::layer(LAYER_SCALE);
        let (w, h) = (v.w as usize, v.h as usize);
        let mut back = Img::new(w, h, 3);
        sky(&mut back);
        {
            let mut pen = Pen::new(&mut back, v);
            truss(&mut pen);
            led_frame(&mut pen, geo);
            for x in [2.0, 322.0] {
                for y in [112.0, 158.0] {
                    cab(&mut pen, x, y, 36.0, 46.0);
                }
            }
            stage_body(&mut pen, geo);
        }
        rim(&mut Pen::light(&mut back, v), geo);
        let mut crowd = Img::new(w, h, 4);
        crowd_people(&mut Pen::new(&mut Rgba(&mut crowd), v), geo);
        Layers { back, crowd }
    }
}

/// The sky: the dark at the top down to the sunset (`sky(g, bg, mix(stand, bg, 0.25))`).
fn sky(img: &mut Rgb8) {
    let (top, bottom) = (BG, mix(STAND, BG, 0.25));
    for y in 0..img.h {
        let u = (y as f64 + 0.5) / img.h as f64;
        let col = mix(top, bottom, u).map(|c| c.round().clamp(0.0, 255.0) as u8);
        for px in img.row_mut(y).as_chunks_mut::<3>().0 {
            px.copy_from_slice(&col);
        }
    }
}

/// The lighting truss across the top, above the top bar.
fn truss(pen: &mut Pen) {
    let (top, foot) = (TRUSS_Y, TRUSS_Y + 9.0);
    pen.rect(0.0, top, W as f64, 9.0, hex(0x5a5a66), 1.0);
    let mut x = 0.0;
    while x < W as f64 {
        let zig = hex(0x9a9aa8);
        pen.line((x, top), (x + 7.0, foot), 1.5, zig, 1.0);
        pen.line((x + 7.0, foot), (x + 14.0, top), 1.5, zig, 1.0);
        x += 14.0;
    }
    pen.rect(0.0, top, W as f64, 2.0, hex(0xb8b8c4), 1.0);
}

/// The LED wall's dark screen and frame, from [`LED_TOP`] to just above the floor.
fn led_frame(pen: &mut Pen, geo: &Geo) {
    let (top, bottom) = (LED_TOP - 4.0, geo.led_bottom() + 4.0);
    pen.rrect_edged(42.0, top, 276.0, bottom - top, 6.0, hex(0x05050a), hex(0x2a2a34), 3.0);
}

/// A speaker cabinet (`cab7`).
fn cab(pen: &mut Pen, x: f64, y: f64, w: f64, h: f64) {
    pen.rrect_edged(x, y, w, h, 4.0, hex(0x121218), INK, 2.5);
    pen.rrect_edged(
        x + 4.0,
        y + 4.0,
        w - 8.0,
        h - 8.0,
        3.0,
        hex(0x1e1e26),
        hex(0x2e2e38),
        1.5,
    );
    let r = (h * 0.3).min(w * 0.3);
    let c = (x + w / 2.0, y + h / 2.0);
    pen.disc(c, r, hex(0x0a0a0e), 1.0);
    pen.ring(c, r, 2.0, hex(0x3c3c48), 1.0);
    pen.disc(c, r * 0.4, hex(0x2a2a34), 1.0);
    pen.rect(x + 6.0, y + h - 8.0, 10.0, 2.5, LINE, 0.9);
}

/// The stage: its dark body with the front face, and the deck squares (`stage7`).
fn stage_body(pen: &mut Pen, geo: &Geo) {
    let (n, cw, ch, sd) = (geo.n, geo.cw, geo.ch, geo.face());
    let (w, h) = (f64::from(n) * cw, f64::from(n) * ch);
    for (e, col) in [(9.5, INK), (8.0, hex(0x0c0c12))] {
        pen.rect(geo.x0 - e, geo.y0 - e, w + 2.0 * e, h + 2.0 * e + sd, col, 1.0);
    }
    // the front face under the front row, with its slats
    let fy = geo.front() + 8.0;
    let slats = (cw / 6.6).round().max(1.0) as usize;
    for c in 0..n {
        let x = geo.x0 + f64::from(c) * cw;
        let l = if c == 0 { 6.0 } else { 0.0 };
        let r = if c + 1 == n { 6.0 } else { 0.0 };
        pen.rect(x - l, fy, cw + l + r, sd - 2.0, hex(0x111118), 1.0);
        for i in 0..slats {
            let sx = x + i as f64 * cw / slats as f64 + 1.0;
            pen.rect(sx, fy + 4.0, 2.2, sd - 10.0, hex(0x24242e), 1.0);
        }
    }
    for c in 0..n {
        for r in 0..n {
            let (x, y, sw, sh) = geo.sq_rect(f64::from(c), f64::from(r), 0.0);
            let deck = if (c + r) % 2 == 1 { hex(0x1d1d26) } else { hex(0x24242f) };
            pen.rect(x + 1.0, y + 1.0, sw - 2.0, sh - 2.0, deck, 1.0);
            pen.rect(x + 1.0, y + 1.0, sw - 2.0, 2.0, hex(0x34343f), 0.9);
            for (dx, dy) in [(4.0, 4.0), (sw - 5.0, 4.0), (4.0, sh - 5.0), (sw - 5.0, sh - 5.0)] {
                pen.disc((x + dx, y + dy), 1.1, hex(0x4a4a56), 1.0);
            }
        }
    }
}

/// The rim light round the stage's edge (`rim7`), added.
fn rim(pen: &mut Pen, geo: &Geo) {
    let e = 7.0;
    let (x0, y0, x1, y1) = (geo.x0 - e, geo.y0 - e, geo.x1() + e, geo.front() + e);
    for (p, q) in [
        ((x0, y0), (x1, y0)),
        ((x1, y0), (x1, y1)),
        ((x1, y1), (x0, y1)),
        ((x0, y1), (x0, y0)),
    ] {
        pen.line(p, q, 2.5, LINE, 0.85);
    }
}

/// The crowd at the stage's sides and in front of it (`crowd7`), each person placed by the dice of `i`.
fn crowd_people(pen: &mut Pen, geo: &Geo) {
    let sd = geo.face();
    // nobody stands on the stage or in front of its face
    let (sx0, sx1, sy0, sy1) = (geo.x0 - 9.0, geo.x1() + 9.0, geo.y0 - 12.0, geo.front() + 10.0 + sd);
    let clear =
        |x: f64, y: f64, s: f64| !(x + s * 0.9 > sx0 && x - s * 0.9 < sx1 && y + s * 3.2 > sy0 && y - s * 1.2 < sy1);
    let rnd = |i: u64, k: u64| px::rnd(i, k);
    let put = |pen: &mut Pen, x: f64, y: f64, s: f64, i: u64| {
        let col = mix(CROWD[i as usize % CROWD.len()], [0.0; 3], 0.42 + 0.3 * rnd(i, 9));
        if rnd(i, 3) > 0.6 {
            pen.line(
                (x - s * 0.7, y + s * 0.3),
                (x - s * 1.4, y - s * 2.2),
                s * 0.45,
                col,
                1.0,
            );
            pen.line(
                (x + s * 0.7, y + s * 0.3),
                (x + s * 1.4, y - s * 2.2),
                s * 0.45,
                col,
                1.0,
            );
        }
        pen.ellipse((x, y + s * 1.9), s * 1.75, s * 1.6, col, 1.0);
        pen.disc((x, y), s, col, 1.0);
        if rnd(i, 4) > 0.88 {
            // a phone held up
            pen.rect(x + s * 1.3, y - s * 1.7, s * 0.6, s * 0.9, hex(0xd8e8ff), 1.0);
        }
    };
    let mut i = 0u64;
    let fy = geo.front() + sd + 14.0;
    let mut y = 214.0;
    while y < fy {
        for k in 0..7 {
            for side in [false, true] {
                let x0 = 9.0 + f64::from(k) * 22.0 + rnd(i, 1) * if k > 0 { 8.0 } else { 24.0 };
                let x = if side { W as f64 - x0 } else { x0 };
                let yy = y + rnd(i, 2) * 6.0;
                if clear(x, yy, 5.5) {
                    put(pen, x, yy, 5.5, i);
                }
                i += 1;
            }
        }
        y += 15.0;
    }
    for row in 0..10 {
        let y = fy + 8.0 + f64::from(row) * 22.0;
        let s = 6.0 + f64::from(row);
        if y > H as f64 + 24.0 {
            break;
        }
        let mut x = -6.0 + f64::from(row % 2) * 13.0;
        while x < W as f64 + 10.0 {
            let (xx, yy) = (x + rnd(i, 1) * 8.0, y + rnd(i, 2) * 5.0);
            if clear(xx, yy, s) {
                put(pen, xx, yy, s, i);
            }
            i += 1;
            x += 22.0 + f64::from(row) * 1.6;
        }
    }
}

/// Lays a static layer over the frame through the camera `v`, `lift` world pixels higher (the crowd jumping):
/// each frame pixel samples the layer between its four nearest pixels. An RGB layer covers the frame; an RGBA one
/// is laid over it by its cover.
pub fn lay(frame: &mut Rgb8, layer: &Img<u8>, v: &View, lift: f64) {
    let scale = layer.w as f64 / W as f64;
    let (lw, lh) = (layer.w as f64, layer.h as f64);
    // where each frame column and row falls on the layer: the two pixels either side and the weight of the second
    let place = |p: f64, n: f64| {
        let q = (p * scale - 0.5).clamp(0.0, n - 1.0);
        let i = q.floor();
        let j = (i + 1.0).min(n - 1.0);
        (i as usize, j as usize, q - i)
    };
    let cols: Vec<(usize, usize, f64)> = (0..frame.w)
        .map(|x| place((x as f64 + 0.5 - v.w / 2.0) / v.z + v.cx, lw))
        .collect();
    let c = layer.c;
    for y in 0..frame.h {
        let (r0, r1, wy) = place((y as f64 + 0.5 - v.h / 2.0) / v.z + v.cy + lift, lh);
        let (row0, row1) = (layer.row(r0), layer.row(r1));
        let out = frame.row_mut(y);
        for (x, &(c0, c1, wx)) in cols.iter().enumerate() {
            let sample = |k: usize| {
                let a = lerp(f64::from(row0[c0 * c + k]), f64::from(row0[c1 * c + k]), wx);
                let b = lerp(f64::from(row1[c0 * c + k]), f64::from(row1[c1 * c + k]), wx);
                lerp(a, b, wy)
            };
            let px = &mut out[x * 3..x * 3 + 3];
            if c == 4 {
                // the colours are straight, so weigh them by their cover before mixing
                let cover = sample(3) / 255.0;
                if cover <= 0.0 {
                    continue;
                }
                for (k, p) in px.iter_mut().enumerate() {
                    let pre = |row: &[u8], i: usize| f64::from(row[i * c + k]) * f64::from(row[i * c + 3]) / 255.0;
                    let a = lerp(pre(row0, c0), pre(row0, c1), wx);
                    let b = lerp(pre(row1, c0), pre(row1, c1), wx);
                    let col = lerp(a, b, wy) / cover;
                    *p = (f64::from(*p) * (1.0 - cover) + col * cover).round().clamp(0.0, 255.0) as u8;
                }
            } else {
                for (k, p) in px.iter_mut().enumerate() {
                    *p = sample(k).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

/// The LED wall's bars (`wall7`): sixteen columns of blocks that jump each eighth note and swell on each beat,
/// the screen's light; `t` the music's time, `beat` a beat in seconds.
pub fn led_bars(pen: &mut Pen, geo: &Geo, t: f64, beat: f64) {
    let pulse = 1.0 - t.rem_euclid(beat) / beat;
    let step = (t / (beat / 2.0)).floor();
    let bottom = geo.led_bottom() - 10.0;
    let tall = (bottom - LED_TOP - 2.0).max(10.0);
    for i in 0..16 {
        let swing = dmath::sin(f64::from(i) * 1.7 + step * 0.9).abs();
        let h = (18.0 + 62.0 * swing * (0.55 + 0.45 * pulse)) / 80.0 * tall;
        let mut k = 0.0;
        while k * 7.0 < h {
            let col = if k * 7.0 > 0.7 * tall { LINE2 } else { LINE };
            pen.rect(52.0 + f64::from(i) * 16.2, bottom - k * 7.0, 12.0, 5.0, col, 0.55);
            k += 1.0;
        }
    }
}

/// The lights (`lights7`): six beams sweeping slowly from the lamps on the truss (a whole number of times over the
/// video, so the last frame's beams meet frame 0's), a follow spot on `spot` (a ball's place, its light's colour and
/// strength) and the lamps themselves; `t` the music's time.
pub fn lights(pen: &mut Pen, t: f64, spot: Option<((f64, f64), V3, f64)>) {
    let pace = SWEEPS * dmath::TAU / VIDEO;
    let from = LAMP_Y - 9.0;
    for i in 0..6 {
        let x = 30.0 + f64::from(i) * 60.0;
        let tx = x + dmath::sin(t.rem_euclid(VIDEO) * pace + f64::from(i) * 1.3) * 70.0;
        let col = if i % 2 == 1 { LIGHT } else { LINE2 };
        pen.beam((x, from, 4.0), (tx, 600.0, 46.0), col, 0.16, 0.0);
    }
    if let Some(((x, y), col, a)) = spot {
        let col = mix(col, WHITE, 0.45);
        pen.beam((x, from, 6.0), (x, y + 22.0, 34.0), col, 0.04, 0.3 * a);
    }
    for i in 0..6 {
        let x = 30.0 + f64::from(i) * 60.0;
        let col = if i % 2 == 1 { LIGHT } else { LINE2 };
        pen.rrect_edged(x - 7.0, LAMP_Y - 10.0, 14.0, 11.0, 3.0, hex(0x26262e), INK, 1.5);
        pen.disc((x, LAMP_Y), 3.6, col, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SAFE;

    #[test]
    fn floors_sit_where_the_brief_puts_them() {
        for n in 5..=8u8 {
            let g = Geo::new(n);
            assert_eq!(g.cw, 44.0_f64.min(300.0 / f64::from(n)));
            assert!((g.ch - g.cw * 38.0 / 44.0).abs() < 1e-12);
            assert!(((g.x0 + g.x1()) / 2.0 - 180.0).abs() < 1e-9, "{n}: centred at x 180");
            assert!(((g.y0 + g.front()) / 2.0 - 336.0).abs() < 1e-9, "{n}: middle at y 336");
            // the LED wall from just under the top bar to just above the floor (Ruling 39)
            assert_eq!(LED_TOP, TOP_BAR + 4.0);
            assert_eq!(g.led_bottom(), g.y0 - 16.0);
            assert!(
                g.led_bottom() >= TOP_BAR + 30.0 && g.led_bottom() < g.y0,
                "{n}: the LED wall above the floor, 30 px of it under the bar at the whole stage"
            );
            let (x, y) = g.ball_at(2.0, 3.0);
            assert_eq!(x, g.tc(2.0, 3.0).0);
            // one ball radius everywhere: the kit's BR (16 on its 44 px square), lifted 0.45 of it off the square
            assert!(
                (g.ball_r() - 16.0 * g.k()).abs() < 1e-12,
                "{n}: ball radius {}",
                g.ball_r()
            );
            assert!((g.tc(2.0, 3.0).1 - y - 0.45 * 16.0 * g.k()).abs() < 1e-12);
        }
        // the kit's own 6 x 6 stage
        let g = Geo::new(6);
        assert_eq!((g.x0, g.y0), (48.0, 222.0));
    }

    /// Whether `img` has a pixel of colour `col` in rows `y0..y1`.
    fn shows(img: &Rgb8, col: V3, y0: usize, y1: usize) -> bool {
        let col = col.map(|c| c as u8);
        (y0..y1).any(|y| img.row(y).as_chunks::<3>().0.contains(&col))
    }

    #[test]
    fn the_truss_and_its_lamps_hang_above_the_top_bar() {
        // at the whole stage the band above the top bar (outside the safe zone) shows the truss and its lamps
        let band = SAFE.1 as usize;
        let layers = Layers::new(&Geo::new(7));
        let s = LAYER_SCALE as usize;
        assert!(
            shows(&layers.back, hex(0xb8b8c4), 0, band * s),
            "the truss above the bar"
        );
        let mut img: Rgb8 = Img::new(W, H, 3);
        lights(&mut Pen::new(&mut img, View::frame(180.0, 320.0, 1.0)), 0.0, None);
        for col in [LIGHT, LINE2] {
            assert!(shows(&img, col, 0, band), "a lamp lit above the bar");
        }
    }

    #[test]
    fn the_lights_sweep_round_to_where_they_started() {
        // the last frame meets frame 0 (Ruling 43): the beams are where they were at 0 when the video starts again
        let at = |t: f64| {
            let mut img: Rgb8 = Img::new(W, H, 3);
            lights(&mut Pen::light(&mut img, View::frame(180.0, 320.0, 1.0)), t, None);
            img
        };
        assert!(at(0.0) == at(VIDEO), "the beams at the end are where they started");
        assert!(at(0.0) != at(VIDEO / 2.0), "and they sweep between");
    }

    #[test]
    fn layers_are_twice_the_frame() {
        let layers = Layers::new(&Geo::new(5));
        assert_eq!((layers.back.w, layers.back.h, layers.back.c), (720, 1280, 3));
        assert_eq!((layers.crowd.w, layers.crowd.h, layers.crowd.c), (720, 1280, 4));
        // the crowd stands round the stage, not on it
        let g = Geo::new(5);
        let (x, y) = g.tc(2.0, 2.0);
        assert_eq!(layers.crowd.px((2.0 * x) as usize, (2.0 * y) as usize)[3], 0);
        assert!(
            layers
                .crowd
                .data
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[3] == 255)
                .count()
                > 50_000
        );
    }

    #[test]
    fn a_layer_at_zoom_one_is_the_layer_halved() {
        let mut layer: Img<u8> = Img::new(720, 1280, 3);
        for (i, v) in layer.data.iter_mut().enumerate() {
            *v = (i % 251) as u8;
        }
        let mut frame: Rgb8 = Img::new(W, H, 3);
        lay(&mut frame, &layer, &View::frame(180.0, 320.0, 1.0), 0.0);
        for (x, y) in [(0, 0), (17, 300), (359, 639)] {
            for k in 0..3 {
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .map(|(dx, dy)| f64::from(layer.px(2 * x + dx, 2 * y + dy)[k]))
                    .iter()
                    .sum::<f64>();
                assert_eq!(
                    f64::from(frame.px(x, y)[k]),
                    (four / 4.0).round(),
                    "({x}, {y}) channel {k}"
                );
            }
        }
    }
}
