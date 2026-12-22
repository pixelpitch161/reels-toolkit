//! The end of a fight: what it breaks into, the cap on the loser, the dream that was none.

use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;

use super::act::Scene;

/// Its shatter parts and how many of each.
pub(super) const PARTS: [(&str, usize); 4] = [("bar", 7), ("tube", 5), ("yarn", 3), ("stick", 3)];

/// One of them, flying.
pub(super) fn part(arr: &mut Img<f32>, cam: &Cam, kind: &str, pos: V3, rot: f64, size: f64) {
    let _ = (arr, cam, kind, pos, rot, size);
}

/// Over the finished ring, from the K.O. on.
pub(super) fn draw(s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {
    let _ = (s, arr, drawn);
}
