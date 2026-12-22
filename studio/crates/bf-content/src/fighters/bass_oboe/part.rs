//! What one part of the BASS OBOE's look (the clock's hands, the enemy's age, a special) may do. Each part reads its
//! own events in [`Part::read`] and answers what it needs; the look calls every part in one fixed order.

use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

/// What a part does to a ball at a moment: how high it is over the canvas, its squash about its foot (across and up
/// the screen, 1 is none), how far toward the camera it is drawn, whether it is out of sight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    pub lift: f64,
    pub sx: f64,
    pub sy: f64,
    pub bias: f64,
    pub hidden: bool,
}

impl Default for Pose {
    fn default() -> Pose {
        Pose {
            lift: 0.0,
            sx: 1.0,
            sy: 1.0,
            bias: 0.0,
            hidden: false,
        }
    }
}

/// What a part does to the enemy's beard at a moment. Points are `[x, z, y]`: the ring's own two axes and the height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Tug {
    /// Its tip is caught here.
    pub pin: Option<V3>,
    /// ... and it is pulled this straight (0 hanging, 1 a taut line).
    pub taut: f64,
    /// A wind on it, units a second a second.
    pub wind: V3,
    /// What it lies on is this high (0 the canvas).
    pub floor: f64,
    /// How much of its length is left (torn, burnt).
    pub length: f64,
}

impl Default for Tug {
    fn default() -> Tug {
        Tug {
            pin: None,
            taut: 0.0,
            wind: [0.0; 3],
            floor: 0.0,
            length: 1.0,
        }
    }
}

/// One part of the look. Every hook's default does nothing.
#[allow(unused_variables)]
pub(super) trait Part: Send + Sync {
    /// Reads what it needs off the fight's events (`k` its side), once.
    fn read(&mut self, p: &PictureCtx, k: usize);
    /// What it does to the enemy's ball at `t`, and to the fighter's own.
    fn foe(&self, t: f64) -> Option<Pose> {
        None
    }
    fn own(&self, t: f64) -> Option<Pose> {
        None
    }
    /// More of the enemy's picture state (its glass's tint is `ball`'s).
    fn foe_state(&self, p: &PictureCtx, st: &mut BallState, t: f64) {}
    /// Whether it shows the enemy's K.O. itself ([`bf_picture::look::Look::takes_ko`]), and the beaten enemy's picture
    /// state after the bell (the ring has it shattered and unseen until this says otherwise).
    fn takes_ko(&self) -> bool {
        false
    }
    fn foe_end(&self, p: &PictureCtx, st: &mut BallState, t: f64) {}
    /// What it does to the enemy's beard at `t`.
    fn beard(&self, t: f64) -> Option<Tug> {
        None
    }
    /// Whether the instrument is out of the ball at `t`, in this part's hands: the ball then shows its silver hub and
    /// the twelve hour ticks instead of the model.
    fn out(&self, t: f64) -> bool {
        false
    }
    /// Whether the enemy's HP number is hidden at `t`.
    fn hides_foe_hp(&self, t: f64) -> bool {
        false
    }
    /// How dark the room is at `t`: 1 as it is, 0 black (the specials dim the lights; drawn by the look).
    fn room(&self, t: f64) -> f64 {
        1.0
    }
    /// Camera shakes, and more of them later.
    fn shake(&self, e: &Event) -> Option<f64> {
        None
    }
    fn shake_more(&self, e: &Event) -> Vec<(f64, f64)> {
        Vec::new()
    }
    /// How hard one of its events rocks the ropes.
    fn rope(&self, e: &Event) -> Option<f64> {
        None
    }
    /// The canvas: its own colour, the light on it, what is painted on the lit canvas, and lines drawn over it before
    /// the balls.
    fn albedo(&self, p: &PictureCtx, alb: &mut [V3], c: &CanvasCtx<'_>) {}
    fn light(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {}
    fn paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}
    fn floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {}
    /// Things sorted by depth among the balls and the ropes: each one's depth and its number, and how each is drawn.
    fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, u32)> {
        Vec::new()
    }
    fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, which: u32) {}
    /// Things over the ring, after the front ropes (behind what stands in front, by `depth`).
    fn over(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {}
}
