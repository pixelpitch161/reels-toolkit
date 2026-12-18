//! The kit's effects. So far the backdrop [`sky_wall`]; the sparks, the shatter, the trail, the LED panel and the
//! re-exports of Boxing's effects join with the kit's effects task.

use super::View;
use crate::camera::V3;
use crate::config::{H, W};
use crate::img::Img;
use crate::raster::SKY_DEPTH;
use crate::ring::bayer;

/// A backdrop: every pixel's ray ([`View::ray`]) meets the upright plane `y = at_y` (floor units, behind the floor) at
/// height `h`, coloured by the gradient `stops` (height in floor units, colour 0-255, sorted by height), dithered in
/// steps of 6 as Boxing's arena floor (`np.floor(c / 6 + BAYER_FULL) * 6`). An ortho view's rays go straight down and
/// never meet it. Below the first stop a pixel takes the first, between two stops the straight mix, above the last stop
/// the last; so does a pixel whose ray does not reach the plane (looking away from it). Depth: far ([`SKY_DEPTH`]), so
/// everything else stands in front of it. No stops: nothing is drawn. A surface covers it wherever the surface is hit,
/// and under Boxing's pitch every pixel's ray meets an endless surface (`Surface::rect` `None`): a field in front of a
/// sky wall needs a rectangle ending at the wall.
pub fn sky_wall(arr: &mut Img<f32>, depth: &mut Img<f32>, view: &View, at_y: f64, stops: &[(f64, V3)]) {
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return;
    };
    let floor = view.floor();
    let zw = floor.to_world(0.0, at_y, 0.0)[2];
    let colour = |h: f64| -> V3 {
        if h <= first.0 {
            return first.1;
        }
        for ab in stops.windows(2) {
            let ((h0, c0), (h1, c1)) = (ab[0], ab[1]);
            if h <= h1 {
                let u = if h1 > h0 { (h - h0) / (h1 - h0) } else { 1.0 };
                return std::array::from_fn(|c| c0[c] + (c1[c] - c0[c]) * u);
            }
        }
        last.1
    };
    for y in 0..H {
        let rows: Vec<f64> = vec![y as f64; W];
        let cols: Vec<f64> = (0..W).map(|x| x as f64).collect();
        let rays = view.rays(&cols, &rows);
        for (x, (o, dw)) in rays.into_iter().enumerate() {
            let t = (zw - o[2]) / dw[2];
            let col = if t.is_finite() && t > 0.0 {
                colour((o[1] + t * dw[1]) / floor.scale())
            } else {
                last.1
            };
            let b = bayer(x, y);
            let i = y * W + x;
            for (c, v) in col.iter().enumerate() {
                arr.data[i * 3 + c] = ((v / 6.0 + b).floor() * 6.0) as f32;
            }
            depth.data[i] = SKY_DEPTH as f32;
        }
    }
}

/// A K.O. shatter (Boxing's `ring::shards::shards`, to be lifted). Not made yet: its flight and drawing join with
/// the kit's effects task, so a [`super::Shot`]'s `shatters` is empty until then.
#[derive(Clone, Debug, PartialEq)]
pub struct Shatter {
    _flight: (),
}
