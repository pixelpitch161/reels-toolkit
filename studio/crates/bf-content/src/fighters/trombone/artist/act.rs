//! What one move of the Artist tells the picture: an [`Act`]. The look ([`super::Artist`]) hands each its events once, then
//! asks for every frame where its balls are, what lies on the floor and what stands in front of what.
//!
//! Where everybody is, and where the brush points, comes from the fight: `tb_pose`, 30 times a second ([`Poses`]).

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::gear::Brush;
use super::kit::{P2, W2, lerp, ppu, px};

/// What the engine says at one moment (`tb_pose`; heights and lengths in ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    pub(super) t: f64,
    /// 0 strolls, 1 a gesture, 2 its pose after it, 3 clips, 4 SAD TROMBONE, 5 LOOK DOWN, 6 JUST PAINT.
    pub(super) mode: i64,
    /// Where the bristles point (ring frame, radians), how far out they are, how far out the U-bend is.
    pub(super) th: f64,
    pub(super) len: f64,
    pub(super) butt: f64,
    /// Which paint is on them, and how loaded they are (0 to 1).
    pub(super) paint: i64,
    pub(super) load: f64,
    /// The enemy: 0 its own thing, 1 dripping, 2 flying, 3 on the brush, 4 over the hole, 5 falling, 6 dropping in, 7 flat on
    /// the canvas, 8 on the train's nose; how high it is.
    pub(super) does: i64,
    pub(super) foe_z: f64,
    /// How high the Trombone is itself; whether it is not to be seen.
    pub(super) me_z: f64,
    pub(super) gone: bool,
}

/// All of them, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Poses(Vec<Pose>);

impl Poses {
    pub(super) fn read(&mut self, e: &Event) {
        if e.kind == "tb_pose" {
            self.0.push(Pose {
                t: e.t,
                mode: e.i(3),
                th: e.f(4),
                len: e.f(5),
                butt: e.f(6),
                paint: e.i(7),
                load: e.f(8),
                does: e.i(9),
                foe_z: e.f(10),
                me_z: e.f(11),
                gone: e.i(12) == 1,
            });
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The pose at `t`: the numbers glide from one to the next, what it does is the last one's.
    pub(super) fn at(&self, t: f64) -> Pose {
        let i = self.0.partition_point(|p| p.t <= t + 1e-9);
        let Some(a) = i.checked_sub(1).and_then(|i| self.0.get(i)).copied() else {
            return self.0.first().copied().unwrap_or_default();
        };
        let Some(b) = self.0.get(i).copied().filter(|b| b.t - a.t < 0.08) else {
            return a;
        };
        let u = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        Pose {
            t,
            th: a.th + bf_core::py::wrap_pi(b.th - a.th) * u,
            len: lerp(a.len, b.len, u),
            butt: lerp(a.butt, b.butt, u),
            load: lerp(a.load, b.load, u),
            foe_z: lerp(a.foe_z, b.foe_z, u),
            me_z: lerp(a.me_z, b.me_z, u),
            ..a
        }
    }
}

/// How a move draws a ball: beyond where the fight has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ball {
    /// Where it is instead (ring frame), if not where the fight has it.
    pub(super) at: Option<W2>,
    /// How high (ring units); how wide and how tall it is squashed; how far it has turned over (radians).
    pub(super) lift: f64,
    pub(super) sx: f64,
    pub(super) sy: f64,
    pub(super) turn: f64,
    /// How much nearer than it is it is painted (over what it flies past).
    pub(super) near: f64,
    /// Its size (under 0.95 its health ring is not drawn).
    pub(super) scale: f64,
    pub(super) hidden: bool,
}

impl Ball {
    /// A round ball, `lift` high.
    pub(super) fn up(lift: f64) -> Ball {
        Ball {
            at: None,
            lift,
            sx: 1.0,
            sy: 1.0,
            turn: 0.0,
            near: if lift > 0.02 { 0.6 } else { 0.0 },
            scale: 1.0,
            hidden: false,
        }
    }

    /// The same ball, `sx` wide and `sy` tall.
    pub(super) fn squash(self, sx: f64, sy: f64) -> Ball {
        Ball { sx, sy, ..self }
    }

    pub(super) fn hidden() -> Ball {
        Ball {
            hidden: true,
            ..Ball::up(0.0)
        }
    }
}

/// One frame, as a move sees it.
pub(super) struct Scene<'a> {
    pub(super) p: &'a PictureCtx,
    pub(super) f: &'a FrameCtx<'a>,
    /// The Trombone's side; the enemy's is `1 - k`.
    pub(super) k: usize,
    pub(super) t: f64,
    pub(super) beat: f64,
    /// Both on the floor (ring frame), and how high they are drawn.
    pub(super) me: W2,
    pub(super) foe: W2,
    pub(super) me_z: f64,
    pub(super) foe_z: f64,
    pub(super) pose: Pose,
}

impl<'a> Scene<'a> {
    pub(super) fn cam(&self) -> &'a Cam {
        self.f.cam
    }

    /// The middle of its own ball on the picture; the enemy's.
    pub(super) fn me_px(&self) -> P2 {
        px(self.cam(), self.me, R + self.me_z)
    }

    pub(super) fn foe_px(&self) -> P2 {
        px(self.cam(), self.foe, R + self.foe_z)
    }

    /// A ball's radius on the picture at `q` (without its health ring, which is some 7 pixels more).
    pub(super) fn ball_r(&self, q: W2) -> f64 {
        R * ppu(self.cam(), q, R)
    }

    /// Where the recording has fighter `kk` at another time.
    pub(super) fn was(&self, kk: usize, t: f64) -> W2 {
        was(self.p, kk, t)
    }
}

/// Where the recording has fighter `kk` at `t`.
pub(super) fn was(p: &PictureCtx, kk: usize, t: f64) -> W2 {
    p.run.p(p.sim_i(t.clamp(p.show.grid.t_fight, p.t_ko)), kk)
}

/// One of its moves.
#[allow(unused_variables)] // most moves need a few of these
pub(super) trait Act: Send + Sync {
    /// One of the Trombone's own events, in order (setup).
    fn read(&mut self, e: &Event);

    /// After the last one.
    fn finish(&mut self, p: &PictureCtx, k: usize) {}

    /// How it draws a ball at `t` (`own`: the Trombone's; else the enemy's), if it has it.
    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        None
    }

    /// How it holds the brush, if this move holds it its own way: `q` is how it would hold it; `Some(None)`: it has none
    /// in its hand.
    fn brush(&self, s: &Scene<'_>, q: Brush) -> Option<Option<Brush>> {
        None
    }

    /// How many seconds the beret is behind its ball (it stays in the air when the ball falls), and how far it is lifted
    /// (pixels).
    fn hat(&self, t: f64) -> (f64, f64) {
        (0.0, 0.0)
    }

    /// Straight on the floor, over the paint: `col` the lit floor as it is, `ic` the light on it.
    fn paint(&self, p: &PictureCtx, k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}

    /// What it draws in the ring: how deep each lies (`f64::MAX`: on the floor under everything; `f64::MIN`: over
    /// everything) and its own number for it.
    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        Vec::new()
    }

    /// Draws one of them.
    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {}

    /// Over the finished picture (after the low-health light has dimmed it).
    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {}

    /// Whether it draws anything over the balls' health rings at `t` ([`Act::top`]).
    fn tops(&self, t: f64) -> bool {
        false
    }

    /// Over the health rings and the hits' numbers too, only under the number in the ball.
    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {}

    /// How many seconds it goes on after the K.O.'s freeze (0: it is gone at once).
    fn lasts(&self) -> f64 {
        0.0
    }

    /// Whether ball `own`'s number is not to be read now.
    fn hides_hp(&self, t: f64, own: bool) -> bool {
        false
    }

    /// The camera's shake and the ropes' for one of its events.
    fn shake(&self, e: &Event) -> Option<f64> {
        None
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        None
    }
}
