//! What one of GLOCKENSPIEL's specials puts into the picture: the look asks each of them in turn, hook by hook. Times are the
//! effects' clock (held through the hit-stop). Every method has a default that draws nothing.

use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::steel::W2;

/// What the mallet's stick does while a special runs.
#[derive(Clone, Copy, Debug)]
pub(super) enum StickAt {
    /// It is not there (it is in use elsewhere).
    Gone,
    /// It points this way over the floor, its end this high.
    Points(W2, f64),
    /// The special draws it itself; it is handed back pointing this way, its end this high.
    Lent(W2, f64),
}

#[allow(unused_variables)]
pub(super) trait Scene {
    /// Whether it is on at `t`.
    fn on(&self, t: f64) -> bool {
        false
    }

    /// Adds to a ball's state: the fighter's own (`mine`) or the enemy's.
    fn state(&self, mine: bool, st: &mut BallState, t: f64) {}

    /// How far a ball's instrument is tilted in it, in degrees: the enemy's or its own (`mine`).
    fn roll(&self, mine: bool, t: f64) -> f64 {
        0.0
    }

    /// Presses a rope down: the ring-frame points of one `y` high, and their heights.
    fn press(&self, y: f64, t: f64, pts: &[W2], yy: &mut [f64]) {}

    /// What its stick does.
    fn stick(&self, t: f64) -> Option<StickAt> {
        None
    }

    /// Light on the canvas, and the lit canvas's own colour.
    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {}
    fn paint(&self, p: &PictureCtx, col: &mut [V3], c: &CanvasCtx<'_>, t: f64) {}

    /// Crisp drawings on the canvas, under the ropes and everything that stands.
    fn overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, t: f64) {}

    /// Shadows on the canvas ([`super::steel::cast`]).
    fn shadows(&self, p: &PictureCtx, f: &FrameCtx<'_>, spot: V3, t: f64) -> Vec<Vec<(f64, f64)>> {
        Vec::new()
    }

    /// Its things among the balls, sorted by depth: how deep, and a number [`Scene::draw`] knows it by.
    fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>, t: f64) -> Vec<(f64, u32)> {
        Vec::new()
    }

    /// Draws one of them.
    fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, id: u32, t: f64) {}

    /// Over the ring, after the front ropes.
    fn over(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>, t: f64) {
    }

    /// Crisp marks on the graded picture.
    fn after(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Pic, drawn: &[DrawnBall], t: f64) {}

    /// Its own lights in the scene.
    fn light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {}

    /// How hard one of its events shakes the picture and the ropes.
    fn shake(&self, e: &Event) -> Option<f64> {
        None
    }
    fn rope(&self, e: &Event) -> Option<f64> {
        None
    }

    /// How far its title's ribbon has slid out of the picture, in pixels, `u` seconds after it came in.
    fn ribbon(&self, name: &str, u: f64) -> f64 {
        0.0
    }

    /// Whether ball `mine` is hidden under something of its, so its HP number is not drawn.
    fn hides_hp(&self, mine: bool, t: f64) -> bool {
        false
    }
}
