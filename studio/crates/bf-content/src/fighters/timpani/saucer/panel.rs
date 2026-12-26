//! Its half of the VS card: a clear night over a field of wheat, silver on silver, and in every piece of the sky a flying
//! drum with a light, and in the light, on her back, a cow. The light is the one green thing.

use bf_core::dmath::{self, PI};
use bf_picture::camera::V3;
use bf_picture::img::RgbF;

use super::cow::{Cow, Pose};
use super::craft::{Drum, tipped};
use super::kit::{INK, Sheet, mix, rnd};

/// One piece of the pattern.
const WIDE: f64 = 176.0;
const HIGH: f64 = 172.0;
const MINT: V3 = [150.0, 255.0, 214.0];
const LAMP: V3 = [255.0, 214.0, 40.0];
const FELT: V3 = [240.0, 236.0, 226.0];

/// How the wheat of a piece stands at `x`: how high its ear is and where its stalk is.
fn wheat(x: f64) -> (f64, f64) {
    let i = (x / 7.0).floor();
    let salt = i as i64 as usize;
    (
        12.0 + 12.0 * rnd(salt, 5),
        x - (i + 0.5) * 7.0 - 2.0 * (rnd(salt, 6) - 0.5),
    )
}

/// The drum, its two mallets and its cow, round `c`; `n` turns her.
fn visit(c: (f64, f64), n: i64, sh: &mut Sheet) {
    let roll = [-0.16, 0.12, 0.0][n.rem_euclid(3) as usize];
    let mut cow = Cow::new((c.0 + 2.0, c.1 + 88.0));
    cow.size = (0.86, 0.86);
    cow.pose = Pose::Up(n % 2 == 0);
    cow.turn = PI + 2.0 * roll;
    cow.left = n % 2 == 0;
    cow.wide = true;
    cow.mouth = if n.rem_euclid(3) == 0 { 2 } else { 0 };
    cow.draw(sh);
    let mut ship = Sheet::new();
    for side in [-1.0, 1.0] {
        let (root, tip) = ((c.0 + side * 7.0, c.1 - 14.0), (c.0 + side * 17.0, c.1 - 37.0));
        ship.seg(root, tip, 3.0, [196.0, 142.0, 80.0]);
        ship.oval(tip, 5.0, 5.0, FELT);
    }
    let mut d = Drum::new(c, 42.0, tipped(24.0, roll));
    d.turn = 0.4 * n as f64;
    d.draw(&mut ship);
    for i in 0..7 {
        let a = PI * (f64::from(i) + 0.5) / 7.0;
        let (q, _) = d.on(dmath::cos(a) * 1.02, dmath::sin(a) * 1.02, 0.02);
        ship.oval(q, 3.4, 3.4, LAMP);
    }
    // the dome
    let top = (c.0 - 3.0 * roll, c.1 - 9.0);
    ship.oval(top, 16.0, 16.0, INK);
    ship.oval(top, 14.5, 14.5, [186.0, 194.0, 210.0]);
    ship.oval((top.0 - 4.5, top.1 - 5.0), 5.0, 4.0, [250.0; 3]);
    ship.outline(1, INK);
    sh.put(&ship);
}

/// Paints the panel.
pub(in super::super) fn paint(base: &mut RgbF) {
    let (w, h) = (base.w as f64, base.h as f64);
    // the pieces that touch the card: a brick wall of them
    let mut top = Sheet::new();
    let mut lights: Vec<((f64, f64), f64)> = Vec::new();
    let mut rows = Vec::new();
    for row in -1..=(h / HIGH) as i64 + 1 {
        let y = row as f64 * HIGH + 34.0;
        rows.push(y);
        for col in -1..=(w / WIDE) as i64 + 1 {
            let c = (col as f64 * WIDE + if row.rem_euclid(2) == 0 { 62.0 } else { 150.0 }, y);
            lights.push((c, y));
            visit(c, row * 2 + col, &mut top);
        }
    }
    for y in 0..base.h {
        for x in 0..base.w {
            let (fx, fy) = (x as f64, y as f64);
            let v = (fy - 34.0).rem_euclid(HIGH);
            // night: darker up, and a few stars
            let mut mul = 0.58 + 0.20 * (v / HIGH);
            let mut lift = 0.0;
            let (gx, gy) = ((fx / 22.0).floor(), (fy / 22.0).floor());
            let salt = (gx + 40.0 * gy) as usize;
            let star = (
                gx * 22.0 + 3.0 + 16.0 * rnd(salt, 1),
                gy * 22.0 + 3.0 + 16.0 * rnd(salt, 2),
            );
            if rnd(salt, 3) > 0.55 && (fx - star.0).abs() + (fy - star.1).abs() < 1.6 {
                lift = 0.38;
            }
            // the field, in the light of the moon
            let ground = HIGH - 30.0;
            let (ear, off) = wheat(fx + 31.0 * ((fy - 34.0) / HIGH).floor());
            let up = ground - v;
            if v > ground {
                mul = 0.80 - 0.10 * ((v - ground) / 30.0);
                lift = if (v - ground) % 9.0 < 1.6 { 0.06 } else { 0.0 };
            }
            if (0.0..ear).contains(&up) && off.abs() < 0.9 {
                (mul, lift) = (1.0, 0.10);
            } else if (ear..ear + 9.0).contains(&up) {
                let fat = 2.6 * dmath::sin(PI * (up - ear) / 9.0);
                if off.abs() < fat {
                    (mul, lift) = if off < 0.0 { (1.0, 0.30) } else { (1.0, 0.14) };
                }
            }
            let px = base.px_mut(x, y);
            for q in px.iter_mut() {
                *q = *q * mul + 255.0 * lift;
            }
            // the light
            for &(c, _) in &lights {
                let d = fy - c.1 - 22.0;
                let half = 12.0 + 0.24 * d;
                if (0.0..118.0).contains(&d) && (fx - c.0).abs() < half {
                    let rim = half - (fx - c.0).abs() < 2.0;
                    let a = if rim { 0.72 } else { 0.40 - 0.0012 * d };
                    let now = [px[0], px[1], px[2]];
                    px.copy_from_slice(&mix(now, MINT, a));
                }
            }
        }
    }
    top.set_ones(|x, y, col| {
        if (0..base.w as i64).contains(&x) && (0..base.h as i64).contains(&y) {
            base.px_mut(x as usize, y as usize).copy_from_slice(&col);
        }
    });
}
