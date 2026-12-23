//! What one move of the reworked Cello tells the picture: an [`Act`]. The look ([`super`]) hands each its events once, then
//! asks for every frame where its balls are, how the Cello holds its bow and its arrow, where the fruit is, what lies on the
//! floor and what stands in front of what.
//!
//! Where everybody is comes from the fight: `ce_pose`, 30 times a second ([`Poses`]).

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::kit::{Arrow, Bow, lerp_a};
use super::pen::{P2, W2, lerp, lerp2, ppu, px};

/// What the engine says at one moment (`ce_pose`; places in the ring frame, heights in ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    pub(super) t: f64,
    /// 0 walks, 1 draws, 2 the hush, 3 the arrow is in the air, 4 the enemy flies on it or is nailed, 5 the enemy runs with it,
    /// 6 it flies back with it, 7 a miss, 8 the wood, 9 the arrow went up; 10 to 12 its specials.
    pub(super) mode: i64,
    /// Which way it looks (ring frame, radians).
    pub(super) th: f64,
    pub(super) open: f64,
    /// The arrow: 0 on its back, 1 on the hair, 2 in the air, 3 in the enemy, 4 stuck somewhere, 5 up there, 6 in its hand;
    /// where its point is and which way it points.
    pub(super) arrow: i64,
    pub(super) tip: W2,
    pub(super) way: f64,
    /// The enemy: 0 its own thing, 1 slowed, 2 on the arrow, 3 nailed, 4 the arrow sticks in it, 5 in love, 6 slapped, 7 out of
    /// the ring, 8 flat, 9 it bows, 10 proud, 11 relieved, 12 thrown, 13 it climbs back.
    pub(super) does: i64,
    pub(super) foe_z: f64,
    pub(super) me_z: f64,
    /// The fruit: 0 an apple, 1 a pineapple, 2 a melon, 3 a cherry; fruit hit, arrows shot.
    pub(super) fruit: i64,
    pub(super) hits: i64,
    pub(super) tries: i64,
}

/// All of them, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Poses(Vec<Pose>);

impl Poses {
    pub(super) fn read(&mut self, e: &Event) {
        if e.kind == "ce_pose" {
            self.0.push(Pose {
                t: e.t,
                mode: e.i(3),
                th: e.f(4),
                open: e.f(5),
                arrow: e.i(6),
                tip: [e.f(7), e.f(8)],
                way: e.f(9),
                does: e.i(10),
                foe_z: e.f(11),
                me_z: e.f(12),
                fruit: e.i(13),
                hits: e.i(14),
                tries: e.i(15),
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
        let mut c = a;
        c.t = t;
        c.th = lerp_a(a.th, b.th, u);
        c.open = lerp(a.open, b.open, u);
        if a.arrow == b.arrow {
            c.tip = lerp2(a.tip, b.tip, u);
            c.way = lerp_a(a.way, b.way, u);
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
    /// Drawn this far from where the fight has it (ring frame).
    pub(super) off: W2,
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
            off: [0.0; 2],
        }
    }

    /// The same ball, `sx` wide and `sy` tall.
    pub(super) fn squash(self, sx: f64, sy: f64) -> Ball {
        Ball { sx, sy, ..self }
    }
}

/// What the Cello holds, and its hat.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hands {
    /// Its bow, and whether that is in front of its ball.
    pub(super) bow: Option<(Bow, bool)>,
    /// Its arrow, and whether that is over everything but the words (the health rings do not cut it), not on its back.
    pub(super) arrow: Option<(Arrow, bool)>,
    pub(super) hat: Option<Hat>,
}

/// Its green hat: the middle of its opening, its turn, mirrored, whether the second arrow is still in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hat {
    pub(super) at: P2,
    pub(super) th: f64,
    pub(super) left: bool,
    pub(super) feather: bool,
    pub(super) k: P2,
}

/// The fruit on (or over, or beside) the enemy's head: which one, its foot, its turn, its size across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Fruit {
    pub(super) kind: i64,
    pub(super) at: P2,
    pub(super) th: f64,
    pub(super) k: P2,
    /// How far it is from where it lies on the floor (pixels), for its shadow; `None`: it sits on somebody.
    pub(super) over: Option<f64>,
}

/// One frame, as a move sees it.
pub(super) struct Scene<'a> {
    pub(super) p: &'a PictureCtx,
    pub(super) f: &'a FrameCtx<'a>,
    /// The Cello's side; the enemy's is `1 - k`.
    pub(super) k: usize,
    pub(super) t: f64,
    pub(super) beat: f64,
    /// Both on the floor (ring frame), as they are drawn, and how high.
    pub(super) me: W2,
    pub(super) foe: W2,
    pub(super) me_z: f64,
    pub(super) foe_z: f64,
    /// The fruit that is on the enemy's head now ([`Pose::fruit`] is the next shot's).
    pub(super) kind: i64,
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

    /// The angle on the picture of the way `way` (ring frame, radians), at `q`.
    pub(super) fn angle_px(&self, q: W2, way: f64) -> f64 {
        let d = super::pen::dirv(way);
        let (a, b) = (
            px(self.cam(), q, R),
            px(self.cam(), [q[0] + 0.5 * d[0], q[1] + 0.5 * d[1]], R),
        );
        super::kit::angle(a, b)
    }

    /// Where the recording has fighter `kk` at another time.
    pub(super) fn was(&self, kk: usize, t: f64) -> W2 {
        self.p
            .run
            .p(self.p.sim_i(t.clamp(self.p.show.grid.t_fight, self.p.t_ko)), kk)
    }

    /// How fast fighter `kk` moves across the picture (pixels a second, to the right and down).
    pub(super) fn speed(&self, kk: usize) -> P2 {
        let (a, b) = (self.was(kk, self.t - 0.05), self.was(kk, self.t + 0.05));
        let (p, q) = (px(self.cam(), a, R), px(self.cam(), b, R));
        ((q.0 - p.0) / 0.1, (q.1 - p.1) / 0.1)
    }
}

/// One of its moves. Every method with a time gets the moves' own clock, which stands still while the picture is frozen on the
/// K.O. ([`Scene::t`] is the same).
#[allow(unused_variables)] // most moves need a few of these
pub(super) trait Act: Send + Sync {
    /// One of the Cello's own events, in order (setup).
    fn read(&mut self, e: &Event);

    /// After the last one.
    fn finish(&mut self, p: &PictureCtx, k: usize) {}

    /// How it draws a ball at `t` (`own`: the Cello's; else the enemy's), if it has it.
    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        None
    }

    /// What the Cello holds, and how, if this move says so (else [`super::shot`] does).
    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        None
    }

    /// Where the fruit is, if this move says so: `Some(None)`, there is none to be seen.
    fn fruit(&self, s: &Scene<'_>) -> Option<Option<Fruit>> {
        None
    }

    /// The floor's own colours, pixel by pixel: `col` the lit floor as it is, `ic` the light on it.
    fn paint(&self, p: &PictureCtx, k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}

    /// What it draws in the ring: how deep each lies (`f64::MAX`: on the floor under everything; `f64::MIN`: over
    /// everything) and its own number for it.
    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        Vec::new()
    }

    /// Draws one of them.
    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {}

    /// Over the finished picture (after the low-health light has dimmed it), under the health rings and the hits' numbers.
    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {}

    /// Over the health rings and the hits' numbers, only under the number in the ball: words, and what must not be cut by a
    /// ring. The hat, the fruit and the arrow are drawn before this.
    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {}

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

    /// How deep the crowd bows at `t`, from 0 to 1.
    fn crowd_bow(&self, t: f64) -> f64 {
        0.0
    }

    /// How high the crowd jumps for joy at `t`, from 0 to 1.
    fn crowd_up(&self, t: f64) -> f64 {
        0.0
    }

    /// How far the rope on side `s` of the ring hangs out at `t`, at height `y`, along it at each `u` (0 to 1): adds to `disp`.
    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {}
}
