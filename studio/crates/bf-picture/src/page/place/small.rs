//! The small things that lie before the page: coins, crown caps and a die. A blow makes them hop.

use super::super::lit::Tint;
use super::{Cam, Layer, Rgb, W, bayer, by, hx, times, tone};
use crate::config::H;
use bf_core::dmath;

/// A coin's metal: gold, silver, copper, dark to light.
const METALS: [[Rgb; 4]; 3] = [
    [hx(0x5A_2A_08), hx(0xB8_70_1A), hx(0xF2_B8_3A), hx(0xFF_F2_A8)],
    [hx(0x2E_2A_4A), hx(0x7A_78_98), hx(0xC8_C8_DC), hx(0xFF_FF_FF)],
    [hx(0x3A_14_10), hx(0x8A_3C_20), hx(0xD4_7A_40), hx(0xFF_D0_A0)],
];
/// The inside of a cap that lies on its back.
const TIN: [Rgb; 4] = [hx(0x5A_54_70), hx(0xA8_A4_BC), hx(0xE8_E4_F0), hx(0xFF_FF_FF)];
/// How round a cap is, and how many teeth its edge has.
const CAP: (f64, f64) = (13.0, 21.0);
/// The die: half its side, its colour and that of its pips, and where they lie on a five (shares of its half side).
const DIE: (f64, Rgb, Rgb) = (15.0, hx(0xF4_E8_D0), hx(0xA0_18_30));
const PIPS: [(f64, f64); 5] = [(-0.55, -0.55), (0.55, 0.55), (-0.55, 0.55), (0.55, -0.55), (0.0, 0.0)];

/// A small thing: what it is.
#[derive(Clone, Copy)]
pub(super) enum Small {
    /// A coin of a metal (gold, silver, copper), so round.
    Coin(usize, f64),
    /// A crown cap of a colour, on its back or not.
    Cap(Rgb, bool),
    Die,
}

/// The light on a small thing.
fn light(t: &Tint) -> Rgb {
    std::array::from_fn(|c| (t.amb[c] * 1.25 + t.key[c] * 1.02 + 0.10).min(1.35))
}

/// Draws the thing lying at `at` in the light `t`, `lift` over the counter and turned over by `turns` half turns as it
/// hops.
pub(super) fn draw(layer: &mut Layer, cam: &Cam, what: Small, at: (f64, f64), t: &Tint, (lift, turns): (f64, f64)) {
    let (lit, spin) = (light(t), dmath::PI * turns);
    layer.thing();
    match what {
        Small::Coin(metal, r) => {
            // it turns over about a line across it
            let (thin, c, s) = (dmath::cos(spin).abs().max(0.18), dmath::cos(0.6), dmath::sin(0.6));
            each(layer, cam, at, lift, r, |dx, dy, bayer| {
                let (u, v) = (dx * c + dy * s, (dy * c - dx * s) / thin);
                let d = (u * u + v * v).sqrt() / r;
                (d < 1.0).then(|| {
                    let v = 0.55 - 0.42 * (dx + dy) / (2.0 * r)
                        + if d > 0.62 && d < 0.78 { -0.35 } else { 0.0 }
                        + if d < 0.30 { 0.2 } else { 0.0 };
                    by(tone(&METALS[metal], v, bayer), lit)
                })
            });
        }
        Small::Cap(col, on_its_back) => {
            let ramp = [
                times(col, 0.28),
                times(col, 0.62),
                col,
                col.map(|c| (c * 0.6 + 130.0).min(255.0)),
            ];
            let (r, teeth) = CAP;
            each(layer, cam, at, lift, 1.09 * r, |dx, dy, bayer| {
                let d = (dx * dx + dy * dy).sqrt();
                let tooth = dmath::cos(teeth * dmath::atan2(dy, dx));
                (d < r * (1.0 + 0.09 * tooth)).then(|| {
                    let toward = (dx + dy) / (2.0 * r);
                    if on_its_back && d < 0.78 * r {
                        return by(tone(&TIN, 0.4 + 0.3 * toward, bayer), lit);
                    }
                    let edge = if d > 0.80 * r {
                        if tooth > 0.0 { 0.08 } else { -0.22 }
                    } else {
                        0.0
                    };
                    by(tone(&ramp, 0.52 - 0.36 * toward + edge, bayer), lit)
                })
            });
        }
        Small::Die => {
            let (half, white, pip) = DIE;
            let (c, s) = (dmath::cos(0.5 + spin), dmath::sin(0.5 + spin));
            let face = |dx: f64, dy: f64| {
                let (u, v) = ((dx * c + dy * s) / half, (dy * c - dx * s) / half);
                // a square with round corners
                let (qx, qy) = (u.abs() - 0.7, v.abs() - 0.7);
                let out = (qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0)).sqrt() + qx.max(qy).min(0.0);
                (out < 0.3).then_some((u, v))
            };
            each(layer, cam, at, lift + half, 1.5 * half, |dx, dy, _| {
                face(dx, dy).map(|(u, v)| {
                    let on = PIPS
                        .iter()
                        .any(|p| (u - p.0) * (u - p.0) + (v - p.1) * (v - p.1) < 0.21 * 0.21);
                    by(if on { pip } else { times(white, 1.0 - 0.10 * (u + v)) }, lit)
                })
            });
            // its sides, down to where it stands
            for k in 1..=3 {
                let h = lift + half * (1.0 - f64::from(k) / 3.0);
                each(layer, cam, at, h, 1.5 * half, |dx, dy, _| {
                    face(dx, dy).map(|_| by(times(white, 0.52), lit))
                });
            }
        }
    }
    layer.outline();
}

/// Every free pixel within `r` of the point `at` at the height `h` that `shade` gives a colour, from where it lies from
/// there and the dither's threshold.
pub(super) fn each(
    layer: &mut Layer,
    cam: &Cam,
    at: (f64, f64),
    h: f64,
    r: f64,
    shade: impl Fn(f64, f64, f64) -> Option<Rgb>,
) {
    let (cx, cy, k) = cam.lean(at.0, at.1, h);
    let (c, z) = (cam.at(cx, cy), k * cam.z);
    let far = r * z + 1.0;
    let (x0, x1) = (
        (c.0 - far).max(0.0) as usize,
        (c.0 + far + 1.0).clamp(0.0, W as f64) as usize,
    );
    let (y0, y1) = (
        (c.1 - far).max(0.0) as usize,
        (c.1 + far + 1.0).clamp(0.0, H as f64) as usize,
    );
    for sy in y0..y1 {
        for sx in x0..x1 {
            if !layer.free(sx, sy) {
                continue;
            }
            let (dx, dy) = ((sx as f64 + 0.5 - c.0) / z, (sy as f64 + 0.5 - c.1) / z);
            if let Some(col) = shade(dx, dy, bayer(sx, sy)) {
                layer.put(sx, sy, col);
            }
        }
    }
}
