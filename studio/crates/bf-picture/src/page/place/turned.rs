//! A turned solid (a bottle, a glass) as a near camera sees it from straight above: its discs from the foot up, each
//! leaning away from the frame's middle. It is drawn from the top disc down, so each pixel is shaded once.

use super::{Cam, Layer, Rgb, bayer};
use crate::config::{H, W};

/// A turned solid: where its foot stands, and its radius at some heights, from the foot up (straight between them).
pub(super) struct Turned<'a> {
    pub at: (f64, f64),
    pub outline: &'a [(f64, f64)],
}

/// A point of a solid's side: how far across it lies as the camera sees it leaning (-1 to 1), which way its disc's edge
/// faces there (a point in the unit disc), and its height.
pub(super) struct Side {
    pub across: f64,
    pub faces: (f64, f64),
    pub h: f64,
}

/// A point of a solid's top: pixels from its middle, and how far out it lies as a share of its radius.
pub(super) struct Top {
    pub dx: f64,
    pub dy: f64,
    pub r: f64,
    pub q: f64,
}

/// Draws the solid `s` as the next thing of `layer`, its side shaded by `side` and its top by `top` (each with the
/// dither's threshold), with its dark outline.
pub(super) fn draw(
    layer: &mut Layer,
    cam: &Cam,
    s: &Turned,
    side: impl Fn(&Side, f64) -> Rgb,
    top: impl Fn(&Top, f64) -> Rgb,
) {
    layer.thing();
    let (Some(&(h0, _)), Some(&(h1, r1))) = (s.outline.first(), s.outline.last()) else {
        return;
    };
    let (x, y) = s.at;
    let (ax, ay, _) = cam.lean(x, y, h0);
    let (bx, by, k1) = cam.lean(x, y, h1);
    let (lx, ly) = (bx - ax, by - ay);
    let long = (lx * lx + ly * ly).sqrt();
    // across the lean
    let (px, py) = if long > 1e-6 {
        (-ly / long, lx / long)
    } else {
        (0.0, 1.0)
    };
    let mut last = (cam.at(bx, by), r1 * k1 * cam.z);
    disc(layer, last, None, |dx, dy, r, bayer| {
        let q = (dx * dx + dy * dy).sqrt() / r;
        top(&Top { dx, dy, r, q }, bayer)
    });
    let steps = (long * cam.z * 1.6) as usize + 2;
    for i in (0..steps).rev() {
        let h = h0 + (h1 - h0) * i as f64 / (steps - 1) as f64;
        let (cx, cy, k) = cam.lean(x, y, h);
        let now = (cam.at(cx, cy), (radius(s.outline, h) * k * cam.z).max(0.6));
        disc(layer, now, Some(last), |dx, dy, r, bayer| {
            let faces = (dx / r, dy / r);
            let across = faces.0 * px + faces.1 * py;
            side(&Side { across, faces, h }, bayer)
        });
        last = now;
    }
    layer.outline();
}

/// The radius at the height `h` of the outline `o`.
fn radius(o: &[(f64, f64)], h: f64) -> f64 {
    let k = o.partition_point(|p| p.0 <= h).clamp(1, o.len() - 1);
    let ((h0, r0), (h1, r1)) = (o[k - 1], o[k]);
    r0 + (r1 - r0) * ((h - h0) / (h1 - h0).max(1e-9)).clamp(0.0, 1.0)
}

/// A disc on the frame: its middle and its radius, in pixels.
type Disc = ((f64, f64), f64);

/// Every free pixel of the disc `now` as `shade` makes it from where it lies from the middle, the radius and the
/// dither's threshold. The pixels of the disc drawn `last` are all taken, so they are not looked at again.
fn disc(layer: &mut Layer, now: Disc, last: Option<Disc>, shade: impl Fn(f64, f64, f64, f64) -> Rgb) {
    let (c, r) = now;
    let (y0, y1) = ((c.1 - r).max(0.0), (c.1 + r + 1.0).clamp(0.0, H as f64));
    for sy in y0 as usize..y1 as usize {
        let Some((x0, x1)) = across(now, sy) else {
            continue;
        };
        let (from, to) = last.and_then(|d| across(d, sy)).unwrap_or((x1, x1));
        for sx in (x0..x1.min(from)).chain(x0.max(to)..x1) {
            if layer.free(sx, sy) {
                let col = shade(sx as f64 + 0.5 - c.0, sy as f64 + 0.5 - c.1, r, bayer(sx, sy));
                layer.put(sx, sy, col);
            }
        }
    }
}

/// The pixels of the frame's row `sy` whose middles lie in the disc: the first and the one after the last.
fn across((c, r): Disc, sy: usize) -> Option<(usize, usize)> {
    let dy = sy as f64 + 0.5 - c.1;
    let half2 = r * r - dy * dy;
    if half2 < 0.0 {
        return None;
    }
    let half = half2.sqrt();
    let x0 = (c.0 - half - 0.5).ceil().max(0.0);
    let x1 = (c.0 + half - 0.5).floor().min(W as f64 - 1.0);
    (x0 <= x1).then(|| (x0 as usize, x1 as usize + 1))
}
