//! The end of a fight: it won (hush, roses from the stands, the bull lies down beside it, the cape floats down over the place where
//! the enemy was) or lost (its own rose lies on the canvas).

use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall};
use bf_picture::ring::PictureCtx;

use super::act::Scene;

/// On the floor, after the K.O.
pub(super) fn paint(_p: &PictureCtx, _k: usize, _col: &mut [V3], _c: &CanvasCtx<'_>) {}

/// Over the finished ring, after the K.O.
pub(super) fn draw(_s: &Scene<'_>, _arr: &mut Img<f32>, _drawn: &[DrawnBall]) {}
