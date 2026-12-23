//! What one move of the Vibraphone tells the picture: an [`Act`]. The look ([`super::look`]) hands each its events once, then
//! asks for every frame where its balls are, what lies on the floor and what stands in front of what.
//!
//! Where everybody is comes from the fight: `vb_pose`, 30 times a second ([`Poses`]).

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::draw::{P2, W2, lerp, lerp2, ppu, px};
use super::hands::Hands;

/// What the engine says at one moment (`vb_pose`; heights in ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    pub(super) t: f64,
    /// 0 strolls, 1 road, 2 walk, 3 flight or pancake, 4 tiptoe, 5 jab, 6 looks up, 7 naps, 8 the sheep, 9 the plate, 10 the
    /// dream.
    pub(super) mode: i64,
    /// Which way it faces (ring frame, radians).
    pub(super) th: f64,
    /// Its cap: 0 on its mallet, 1 in the air, 2 on the enemy, 3 on its own head, 4 on the floor, 5 gone; and where.
    pub(super) cap: i64,
    pub(super) cap_at: W2,
    pub(super) cap_h: f64,
    /// The enemy: 0 its own thing, 1 asleep, 2 flying flat, 3 flying high, 4 a pancake, 5 in the wolf's jaws, 6 thrown up by
    /// the plate, 7 in the dream; how high it is, and its z's.
    pub(super) does: i64,
    pub(super) foe_z: f64,
    pub(super) zs: i64,
    /// How high it is itself.
    pub(super) me_z: f64,
}

/// All of them, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Poses(Vec<Pose>);

impl Poses {
    pub(super) fn read(&mut self, e: &Event) {
        if e.kind == "vb_pose" {
            self.0.push(Pose {
                t: e.t,
                mode: e.i(3),
                th: e.f(4),
                cap: e.i(5),
                cap_at: [e.f(6), e.f(7)],
                cap_h: e.f(8),
                does: e.i(9),
                foe_z: e.f(10),
                zs: e.i(11),
                me_z: e.f(12),
            });
        }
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
        let turn = {
            let d = (b.th - a.th).rem_euclid(bf_core::dmath::TAU);
            if d > bf_core::dmath::PI {
                d - bf_core::dmath::TAU
            } else {
                d
            }
        };
        let mut c = a;
        c.t = t;
        c.th = a.th + turn * u;
        if a.cap == b.cap {
            c.cap_at = lerp2(a.cap_at, b.cap_at, u);
            c.cap_h = lerp(a.cap_h, b.cap_h, u);
        }
        c.foe_z = lerp(a.foe_z, b.foe_z, u);
        c.me_z = lerp(a.me_z, b.me_z, u);
        c
    }
}

/// How a move draws a ball: beyond where the fight has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ball {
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
}

/// One frame, as a move sees it.
pub(super) struct Scene<'a> {
    pub(super) p: &'a PictureCtx,
    pub(super) f: &'a FrameCtx<'a>,
    /// The Vibraphone's side; the enemy's is `1 - k`.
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
        self.p
            .run
            .p(self.p.sim_i(t.clamp(self.p.show.grid.t_fight, self.p.t_ko)), kk)
    }

    /// +1 if the Vibraphone faces the right of the picture, -1 the left.
    pub(super) fn faces(&self) -> f64 {
        let w = super::draw::dirv(self.pose.th);
        if w[0] - w[1] >= 0.0 { 1.0 } else { -1.0 }
    }
}

/// One of its moves.
#[allow(unused_variables)] // most moves need a few of these
pub(super) trait Act: Send + Sync {
    /// One of the Vibraphone's own events, in order (setup).
    fn read(&mut self, e: &Event);

    /// After the last one.
    fn finish(&mut self, p: &PictureCtx, k: usize) {}

    /// How it draws a ball at `t` (`own`: the Vibraphone's; else the enemy's), if it has it.
    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        None
    }

    /// What the Vibraphone holds, and how, if this move says so (else it strolls with its two mallets).
    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        None
    }

    /// The floor's own colours, pixel by pixel: `col` the lit floor as it is, `ic` the light on it.
    fn paint(&self, p: &PictureCtx, k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}

    /// Whether it covers the whole floor (whatever the arena lays there is then not drawn).
    fn hides_floor(&self, t: f64) -> bool {
        false
    }

    /// What it draws in the ring: how deep each lies (`f64::MAX`: on the floor under everything; `f64::MIN`: over
    /// everything) and its own number for it.
    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        Vec::new()
    }

    /// Draws one of them.
    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {}

    /// Over the finished picture (after the low-health light has dimmed it).
    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {}

    /// Whether it draws anything over the balls' health rings at `t` ([`Act::top`]).
    fn tops(&self, t: f64) -> bool {
        false
    }

    /// Over the health rings and the hits' numbers too, only under the number in the ball: what sits on a ball, or has it in
    /// its teeth.
    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {}

    /// Whether ball `own`'s number is not to be read now.
    fn hides_hp(&self, t: f64, own: bool) -> bool {
        false
    }

    /// Whether it is still leaving the ring at `t`, after the K.O.'s hit-stop (then its floor and its layers are drawn on).
    fn lingers(&self, t: f64) -> bool {
        false
    }

    /// How high its own ball still is at `t`, from the K.O. on, when the K.O. caught it off the floor.
    fn settles(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        None
    }

    /// The camera's shake and the ropes' for one of its events.
    fn shake(&self, e: &Event) -> Option<f64> {
        None
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        None
    }

    /// How far the rope on side `s` of the ring hangs out at `t`, at height `y`, along it at each `u` (0 to 1): adds to `disp`.
    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {}
}
