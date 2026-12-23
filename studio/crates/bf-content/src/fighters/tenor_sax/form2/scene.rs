//! What the goose's scenes share: things drawn already and laid among the balls ([`Prop`]), where a point of the ring is
//! on the screen, and the fight's events of this form.

use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::ink::P2;
use crate::fighters::sarrusophone::canvas::Canvas;

/// A point of the ring's floor, in ring units.
pub(super) type W2 = [f64; 2];

/// Something drawn already, to be laid among the balls: at depth `z`, `a` of it.
pub(super) struct Prop {
    pub cv: Canvas,
    pub z: f64,
    pub a: f64,
}

impl Prop {
    /// Solid.
    pub fn new(cv: Canvas, z: f64) -> Prop {
        Prop { cv, z, a: 1.0 }
    }

    /// Lays it on the frame.
    pub fn lay(&self, fr: &mut Frame) {
        if self.a >= 1.0 {
            self.cv.lay(fr, self.z);
        } else if self.a > 0.0 {
            self.cv.lay_glass(fr, self.z, self.a);
        }
    }
}

/// Where a point of the ring is on the screen, `h` world units over the floor, in pixels.
pub(super) fn screen(cam: &Cam, q: W2, h: f64) -> P2 {
    cam.wp(&[to_world(q[0], q[1], h)])[0]
}

/// How far that point is from the camera.
pub(super) fn depth(cam: &Cam, q: W2, h: f64) -> f64 {
    cam.depth(&[to_world(q[0], q[1], h)])[0]
}

/// The scale of the drawings there: 1 where a ball's radius is 27 px.
pub(super) fn scale(cam: &Cam, q: W2, h: f64) -> f64 {
    R * cam.f / depth(cam, q, h) / 27.0
}

/// The fight's events of `kind` that fighter `k`'s goose made.
pub(super) fn mine<'a>(p: &'a PictureCtx, k: usize, kind: &'a str) -> impl Iterator<Item = &'a Event> {
    p.rec
        .events
        .iter()
        .filter(move |e| e.kind == kind && e.who() == Some(k))
}
