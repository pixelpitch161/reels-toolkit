//! What one move of the ACOUSTIC's second form tells the picture: an [`Act`], as the Vibraphone's do. The look ([`super`])
//! hands each its events once, then asks for every frame where its balls are, what lies on the floor and what stands in front of what.
//!
//! Where everybody is comes from the fight: `ag_pose`, 30 times a second ([`Poses`]).

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::kit::{P2, RING, W2, lerp, lerp2, ppu, px};

/// What the engine says at one moment (`ag_pose`; heights in ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    pub(super) t: f64,
    /// 0 strolls, 1 a guitar in his hands, 2 the enemy wears it, 3 he has its neck, 4 he slings it, 5 it flies, 10 tuning, 11
    /// the F, 12 the giant guitar.
    pub(super) mode: i64,
    /// Which way he faces (ring frame, radians).
    pub(super) th: f64,
    pub(super) foe_z: f64,
    pub(super) me_z: f64,
    /// Which way the neck of the guitar the enemy wears points; where the raised guitar's shadow lies.
    pub(super) neck: f64,
    pub(super) spot: W2,
}

/// All of them, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Poses(Vec<Pose>);

/// From angle `a` towards `b` the short way.
pub(super) fn turn(a: f64, b: f64, u: f64) -> f64 {
    let d = (b - a).rem_euclid(bf_core::dmath::TAU);
    a + u * if d > bf_core::dmath::PI {
        d - bf_core::dmath::TAU
    } else {
        d
    }
}

impl Poses {
    pub(super) fn read(&mut self, e: &Event) {
        if e.kind == "ag_pose" {
            self.0.push(Pose {
                t: e.t,
                mode: e.i(3),
                th: e.f(4),
                foe_z: e.f(5),
                me_z: e.f(6),
                neck: e.f(7),
                spot: [e.f(8), e.f(9)],
            });
        }
    }

    pub(super) fn none(&self) -> bool {
        self.0.is_empty()
    }

    /// The pose at `t`: the numbers glide from one to the next, what he does is the last one's.
    pub(super) fn at(&self, t: f64) -> Pose {
        let i = self.0.partition_point(|p| p.t <= t + 1e-9);
        let Some(a) = i.checked_sub(1).and_then(|i| self.0.get(i)).copied() else {
            return self.0.first().copied().unwrap_or_default();
        };
        let Some(b) = self.0.get(i).copied().filter(|b| b.t - a.t < 0.08) else {
            return a;
        };
        let u = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        let mut c = a;
        c.t = t;
        c.th = turn(a.th, b.th, u);
        c.neck = turn(a.neck, b.neck, u);
        c.foe_z = lerp(a.foe_z, b.foe_z, u);
        c.me_z = lerp(a.me_z, b.me_z, u);
        if a.mode == b.mode {
            c.spot = lerp2(a.spot, b.spot, u);
        }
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
    /// Where it is drawn on the floor, if not where the fight has it.
    pub(super) at: Option<W2>,
    /// How far to the picture's right of there (ring units).
    pub(super) aside: f64,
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
            at: None,
            aside: 0.0,
        }
    }

    /// Its head turned: -1 as far to the left of the picture as it goes, 1 to the right.
    pub(super) fn head(self, way: f64) -> Ball {
        Ball {
            turn: self.turn + 0.7 * way,
            aside: self.aside + 0.15 * way,
            ..self
        }
    }

    pub(super) fn squash(self, sx: f64, sy: f64) -> Ball {
        Ball { sx, sy, ..self }
    }
}

/// One frame, as a move sees it.
pub(super) struct Scene<'a> {
    pub(super) p: &'a PictureCtx,
    pub(super) f: &'a FrameCtx<'a>,
    /// His side; the enemy's is `1 - k`.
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

    /// The middle of ball `k` on the picture, as it is drawn: one that is squashed keeps its lowest point where it was.
    fn ball_px(&self, k: usize) -> P2 {
        let st = &self.f.fs[k];
        let c = px(self.cam(), st.p, R + st.lift);
        let r = R * ppu(self.cam(), st.p, R + st.lift) * st.scale;
        (c.0, c.1 + r * (1.0 - st.sy.unwrap_or(1.0)))
    }

    /// The middle of his ball on the picture; the enemy's.
    pub(super) fn me_px(&self) -> P2 {
        self.ball_px(self.k)
    }

    pub(super) fn foe_px(&self) -> P2 {
        self.ball_px(1 - self.k)
    }

    /// A ball's radius on the picture at `q`, with its health ring.
    pub(super) fn ball_r(&self, q: W2) -> f64 {
        R * ppu(self.cam(), q, R) + RING
    }

    /// How big his things are against the drawings they were made on (a ball with its ring 60 pixels across).
    pub(super) fn size(&self, q: W2) -> f64 {
        self.ball_r(q) / 30.0
    }

    /// +1 if he faces the right of the picture, -1 the left.
    pub(super) fn faces(&self) -> f64 {
        let w = super::kit::dirv(self.pose.th);
        if w[0] - w[1] >= 0.0 { 1.0 } else { -1.0 }
    }
}

/// The angle on the picture's floor (0 to the right, down is plus, the floor's own flattening not counted) of a direction in the
/// ring.
pub(super) fn floor_ang(th: f64) -> f64 {
    let w = super::kit::dirv(th);
    bf_core::dmath::atan2(w[0] + w[1], w[0] - w[1])
}

/// One of his moves.
#[allow(unused_variables)] // most moves need a few of these
pub(super) trait Act: Send + Sync {
    /// One of his own events, in order (setup).
    fn read(&mut self, e: &Event);

    /// After the last one.
    fn finish(&mut self, p: &PictureCtx, k: usize) {}

    /// How it draws a ball at `t` (`own`: his; else the enemy's), if it has it.
    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        None
    }

    /// The floor's own colours, pixel by pixel: `col` the lit floor as it is, `ic` the light on it.
    fn paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}

    /// Whether it covers the whole floor (whatever the arena lays there is then not drawn).
    fn hides_floor(&self, t: f64) -> bool {
        false
    }

    /// What it draws in the ring: how deep each lies (`f64::MAX`: on the floor under everything; `f64::MIN`: over everything) and
    /// its own number for it.
    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        Vec::new()
    }

    /// Draws one of them.
    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {}

    /// The frame's pixels where something of it stands in front of the health rings.
    fn over_rings(&self, s: &Scene<'_>) -> Vec<usize> {
        Vec::new()
    }

    /// Whether it draws anything over the health rings at `t` ([`Act::top`]).
    fn tops(&self, t: f64) -> bool {
        false
    }

    /// Over the health rings and the hits' numbers, only under the number in the ball.
    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {}

    /// Seconds it goes on after the K.O.'s freeze, to clear away what it has in the ring.
    fn lasts(&self) -> f64 {
        0.0
    }

    /// Whether a ball's number is not to be read now.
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
