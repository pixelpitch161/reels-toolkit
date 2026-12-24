//! The glasses before the page: a mug of cream soda with its foam and its thick handle, and short glasses of fizz with
//! ice in them. The drink rings when a blow lands on the page.

use super::super::lit::{Tint, hash2, vnoise};
use super::turned::{self, Side, Top, Turned};
use super::{Cam, Layer, Rgb, W, bayer, by, hx, times, tone};
use crate::config::{H, ss};
use bf_core::dmath;

/// Cream soda, its foam, and the mug's clear glass, dark to light.
const CREAM: [Rgb; 5] = [
    hx(0x5A_1E_0C),
    hx(0xA8_4C_10),
    hx(0xE8_92_1A),
    hx(0xFF_C5_48),
    hx(0xFF_F2_B8),
];
pub(super) const FOAM: [Rgb; 4] = [hx(0x7C_4C_40), hx(0xC0_8C_60), hx(0xE8_C8_90), hx(0xFF_F0_CC)];
const CLEAR: [Rgb; 4] = [hx(0x3A_2A_48), hx(0x8A_7A_90), hx(0xE0_D8_D0), hx(0xFF_FF_FF)];
const LIP: [Rgb; 3] = [hx(0x6A_5A_78), hx(0xC8_BC_C8), hx(0xFF_F8_E8)];
const LOOP: [Rgb; 4] = [hx(0x4A_1C_10), hx(0xA8_58_1C), hx(0xF0_B0_50), hx(0xFF_F4_D0)];
/// A short glass, and the ice in it.
const SHORT: [Rgb; 4] = [hx(0x2A_24_44), hx(0x6A_64_88), hx(0xC0_BC_D0), hx(0xFF_FF_FF)];
const ICE: [Rgb; 4] = [hx(0x6A_4A_5A), hx(0xC8_9A_80), hx(0xFF_E2_B0), hx(0xFF_FF_FF)];
const ICE_EDGE: [Rgb; 2] = [hx(0xFF_FF_FF), hx(0x8A_5A_50)];
/// The fizzes a short glass holds: orange, lime, cherry.
pub(super) const FIZZ: [[Rgb; 4]; 3] = [
    [hx(0x5A_16_08), hx(0xB8_4A_0C), hx(0xF0_8A_1C), hx(0xFF_D0_60)],
    [hx(0x0A_34_1C), hx(0x1E_84_38), hx(0x7A_D0_3A), hx(0xE8_FF_90)],
    [hx(0x42_06_20), hx(0xA0_14_3C), hx(0xF0_4864), hx(0xFF_C0_B0)],
];
/// The mug: how tall it is, how round at its foot and at its lip, and how far up the soda stands.
const MUG: (f64, f64, f64, f64) = (235.0, 36.0, 48.0, 0.80);
/// A short glass: how tall it is, and how round.
const GLASS: (f64, f64) = (120.0, 44.0);
/// The mug's handle: how thick its loop is, and between which heights it stands out from the mug (shares of its
/// height): its lower end, and its upper.
const HANDLE: (f64, [f64; 4]) = (8.5, [0.16, 0.27, 0.76, 0.88]);
/// How much light a glass has of its own, as if the counter's shine came up through it.
const GLOW: f64 = 0.22;
/// How high a mug and a short glass count for their shadows: they let some light through.
const SHADOW_OF: (f64, f64) = (200.0, 110.0);

/// The light on a glass, `most` a channel: the room's and the lamp's on it, and a little of its own.
fn light(t: &Tint, most: f64) -> Rgb {
    std::array::from_fn(|c| (t.amb[c] * 1.2 + t.key[c] * 1.05 + GLOW).min(most))
}

/// A mug of cream soda at `at`, held `up` over the counter, its handle turned `turn` from the left, in the light `t`;
/// `drift` moves its foam.
pub(super) fn mug(layer: &mut Layer, cam: &Cam, at: (f64, f64), up: f64, turn: f64, t: &Tint, drift: f64) {
    let lit = light(t, 1.0);
    let (tall, foot, lip, full) = MUG;
    let side = |s: &Side, bayer: f64| {
        let (a, u) = (s.across, (s.h - up) / tall);
        let c = if u > full {
            tone(
                &FOAM,
                0.95 - 0.55 * a.abs() * a.abs().sqrt() - 0.12 * dmath::sin(s.h * 0.4 + a * 9.0),
                bayer,
            )
        } else if u < 0.09 {
            tone(
                &CLEAR,
                0.5 + if (a + 0.4).abs() < 0.3 { 0.4 } else { 0.0 } - 0.3 * a.abs(),
                bayer,
            )
        } else {
            let v = if a.abs() > 0.90 {
                0.12
            } else if (a - 0.62).abs() < 0.06 {
                0.85
            } else if (a + 0.55).abs() < 0.09 {
                1.0
            } else {
                0.42 + 0.30 * (1.0 - u) - 0.30 * a * a
            };
            tone(&CREAM, v, bayer)
        };
        by(c, lit)
    };
    let top = |s: &Top, bayer: f64| {
        let toward = (s.dx * 0.5 + s.dy * 0.6) / s.r;
        if s.q > 0.90 {
            return by(tone(&LIP, 0.55 - 0.6 * toward, bayer), lit);
        }
        let bubble = hash2(
            (s.dx / 2.0 + at.0).floor() as i64,
            (s.dy / 2.0 + at.1).floor() as i64,
            11,
        ) > 0.90;
        let c = if bubble && s.q < 0.82 {
            FOAM[1]
        } else {
            let n = vnoise(s.dx * 0.42 + at.0 + drift, s.dy * 0.42 + at.1, 5);
            let v = 0.80 - 0.30 * (s.dx * 0.4 + s.dy * 0.5) / s.r - 0.35 * ss(0.7, 0.95, s.q) + 0.35 * (n - 0.5);
            tone(&FOAM, v, bayer)
        };
        by(c, lit)
    };
    let outline = [(up, foot), (up + 0.08 * tall, foot), (up + tall, lip)];
    turned::draw(layer, cam, &Turned { at, outline: &outline }, side, top);
    layer.casts(at, up + SHADOW_OF.0);
    handle(layer, cam, at, up, turn, lit);
    layer.casts(at, up + SHADOW_OF.0);
}

/// The handle of the mug standing at `at`, or held `up` over it: a thick loop of glass beside it, drawn from its top
/// down as the camera sees it lean.
fn handle(layer: &mut Layer, cam: &Cam, at: (f64, f64), up: f64, turn: f64, lit: Rgb) {
    const STEPS: usize = 46;
    layer.thing();
    let (tall, foot, lip, _) = MUG;
    let (thick, [low, low_end, high_end, high]) = HANDLE;
    let (ca, sa) = (-dmath::cos(turn), -dmath::sin(turn));
    for i in (0..STEPS).rev() {
        let u = low + (high - low) * i as f64 / (STEPS - 1) as f64;
        let r = foot + (lip - foot) * u;
        let (cx, cy, k) = cam.lean(at.0, at.1, up + u * tall);
        let c = cam.at(cx, cy);
        let z = k * cam.z;
        // the loop's end stands off the mug; its two arms run in to it
        let arm = u < low_end || u > high_end;
        let reach = (r + 21.0 + thick) * z + 1.0;
        let (x0, x1) = (
            (c.0 - reach).max(0.0) as usize,
            (c.0 + reach).clamp(0.0, W as f64) as usize,
        );
        let (y0, y1) = (
            (c.1 - reach).max(0.0) as usize,
            (c.1 + reach).clamp(0.0, H as f64) as usize,
        );
        for sy in y0..y1 {
            for sx in x0..x1 {
                if !layer.free(sx, sy) {
                    continue;
                }
                let (dx, dy) = ((sx as f64 + 0.5 - c.0) / z, (sy as f64 + 0.5 - c.1) / z);
                let (along, off) = (dx * ca + dy * sa, dy * ca - dx * sa);
                if off.abs() >= thick || along < 0.6 * r {
                    continue;
                }
                let end = along - r - 21.0;
                if end * end + off * off >= thick * thick && !(arm && end < 0.0) {
                    continue;
                }
                let v = 0.45 - 0.40 * off / thick
                    + if (off + 3.5).abs() < 1.6 { 0.25 } else { 0.0 }
                    + if u > high_end { 0.12 } else { -0.12 };
                layer.put(sx, sy, by(tone(&LOOP, v, bayer(sx, sy)), lit));
            }
        }
    }
    layer.outline();
}

/// A lump of ice seen from above, `half` as wide as its sides are long: its colour at (`u`, `v`) from its middle,
/// along its sides; `None` beside it.
pub(super) fn lump(u: f64, v: f64, half: f64, bayer: f64) -> Option<Rgb> {
    let far = u.abs().max(v.abs());
    (far < half).then(|| {
        if far > half - 1.0 {
            ICE_EDGE[usize::from(u + v >= 0.0)]
        } else {
            tone(&ICE, 0.62 - 0.3 * (u + v) / (2.0 * half), bayer)
        }
    })
}

/// A short glass of the fizz `drink` with two lumps of ice at `at`, held `up` over the counter, in the light `t`;
/// `ring` (0 to 1) is how strongly the drink rings from a blow, `out` how far its rings have run.
pub(super) fn short(
    layer: &mut Layer,
    cam: &Cam,
    at: (f64, f64),
    up: f64,
    drink: &[Rgb; 4],
    t: &Tint,
    (ring, out): (f64, f64),
) {
    let lit = light(t, 1.05);
    let (tall, r) = GLASS;
    let side = |s: &Side, bayer: f64| {
        let (a, u) = (s.across, (s.h - up) / tall);
        let c = if u < 0.60 {
            tone(drink, 0.35 + 0.3 * (1.0 - u) - 0.25 * a.abs(), bayer)
        } else {
            let v = 0.30
                + if (a + 0.5).abs() < 0.11 { 0.65 } else { 0.0 }
                + if (a - 0.55).abs() < 0.07 { 0.3 } else { 0.0 };
            tone(&SHORT, v, bayer)
        };
        by(c, lit)
    };
    let top = |s: &Top, bayer: f64| {
        let toward = (s.dx * 0.5 + s.dy * 0.6) / s.r;
        if s.q > 0.86 {
            return by(tone(&SHORT, 0.62 - 0.75 * toward, bayer), lit);
        }
        let mut c = tone(
            drink,
            0.42 - 0.40 * (s.dx + s.dy) * 0.5 / s.r + 0.12 * ss(0.4, 0.8, s.q),
            bayer,
        );
        let wave = s.q * 2.6 - out;
        if ring > 0.0 && (wave - wave.floor() - 0.5).abs() < 0.17 * ring && s.q < 0.84 {
            c = drink[3];
        }
        for i in 0..2 {
            let a = 0.6 + 2.1 * f64::from(i) + at.0 * 0.01;
            let (ox, oy) = (dmath::cos(1.7 * a) * s.r * 0.32, dmath::sin(1.7 * a) * s.r * 0.30);
            let (ca, sa) = (dmath::cos(a), dmath::sin(a));
            let (u, v) = ((s.dx - ox) * ca + (s.dy - oy) * sa, (s.dy - oy) * ca - (s.dx - ox) * sa);
            c = lump(u, v, s.r * 0.27, bayer).unwrap_or(c);
        }
        by(if s.q > 0.80 { times(c, 0.55) } else { c }, lit)
    };
    let outline = [(up, 0.86 * r), (up + tall, r)];
    turned::draw(layer, cam, &Turned { at, outline: &outline }, side, top);
    layer.casts(at, up + SHADOW_OF.1);
}
