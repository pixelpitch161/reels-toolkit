//! What one part of the moth's fight tells the picture: an [`Act`]. The look ([`super::Moth`]) hands each its events once, then
//! asks for every frame where its balls are, what lies on the floor and what stands in front of what.
//!
//! Where everybody is comes from the fight: `fh_pose`, 30 times a second ([`Poses`]).

use bf_core::dmath::TAU;
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::body::Held;
use super::kit::{P2, Pix, W2, lerp, ppu, px};

/// What it does (`bf_sim::brain::flugel`, its `doing`).
pub(super) mod does {
    pub(crate) const IDLE: i64 = 0;
    pub(crate) const STARES: i64 = 1;
    pub(crate) const LOADS: i64 = 2;
    pub(crate) const FLIES: i64 = 3;
    pub(crate) const LAPS: i64 = 4;
    pub(crate) const HANGS: i64 = 5;
    pub(crate) const SHUT: i64 = 6;
    pub(crate) const THROWN: i64 = 7;
    pub(crate) const POST: i64 = 8;
    pub(crate) const FLAT: i64 = 9;
}

/// What the enemy does.
pub(super) mod is {
    pub(crate) const FLIES: i64 = 3;
    pub(crate) const TOP: i64 = 5;
    pub(crate) const COCOON: i64 = 7;
    pub(crate) const HANGS: i64 = 8;
    pub(crate) const BZZT: i64 = 9;
    pub(crate) const DROPS: i64 = 10;
    pub(crate) const ON_ITS_BACK: i64 = 11;
}

/// What the engine says at one moment (`fh_pose`; heights in ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    pub(super) t: f64,
    pub(super) does: i64,
    /// How far its wings are shut (0 open, 1 shut).
    pub(super) shut: f64,
    pub(super) me_z: f64,
    pub(super) foe_z: f64,
    pub(super) foe_is: i64,
    /// How often the enemy has turned.
    pub(super) spin: f64,
    /// It is not in the ring.
    pub(super) gone: bool,
    /// What it did before, and since when it does this.
    pub(super) before: i64,
    pub(super) since: f64,
}

/// All of them, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Poses(Vec<Pose>);

impl Poses {
    pub(super) fn read(&mut self, e: &Event) {
        if e.kind != "fh_pose" {
            return;
        }
        let mut p = Pose {
            t: e.t,
            does: e.i(3),
            shut: e.f(4),
            me_z: e.f(5),
            foe_z: e.f(6),
            foe_is: e.i(7),
            spin: e.f(8),
            gone: e.i(9) == 1,
            before: e.i(3),
            since: e.t,
        };
        if let Some(q) = self.0.last() {
            (p.before, p.since) = if q.does == p.does {
                (q.before, q.since)
            } else {
                (q.does, e.t)
            };
        }
        self.0.push(p);
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The pose at `t`: the numbers glide from one to the next, what they do is the last one's.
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
        c.shut = lerp(a.shut, b.shut, u);
        c.me_z = lerp(a.me_z, b.me_z, u);
        c.foe_z = lerp(a.foe_z, b.foe_z, u);
        // (a new flight counts its turns from 0 again)
        if (a.spin - b.spin).abs() < 0.6 {
            c.spin = lerp(a.spin, b.spin, u);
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
    /// Its size.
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
            near: 0.0,
            scale: 1.0,
            hidden: false,
        }
    }

    /// The enemy as the fight has it.
    pub(super) fn of_foe(pose: &Pose) -> Ball {
        let mut b = Ball::up(pose.foe_z);
        b.turn = pose.spin * TAU;
        if pose.foe_is == is::FLIES || pose.foe_is == is::DROPS {
            b.near = 0.6;
        }
        b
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
    /// The moth's side; the enemy's is `1 - k`.
    pub(super) k: usize,
    pub(super) t: f64,
    pub(super) beat: f64,
    /// Both on the floor (ring frame), and how high they are drawn.
    pub(super) me: W2,
    pub(super) foe: W2,
    pub(super) me_z: f64,
    pub(super) foe_z: f64,
    pub(super) pose: Pose,
    /// On a black floor everything gets a pale line round its ink.
    pub(super) pale: bool,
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

    /// A ball's radius on the picture at `q` (without its health ring).
    pub(super) fn ball_r(&self, q: W2) -> f64 {
        R * ppu(self.cam(), q, R)
    }

    /// Where the recording has fighter `kk` at another time.
    pub(super) fn was(&self, kk: usize, t: f64) -> W2 {
        was(self.p, kk, t)
    }

    /// The beats since the fight's first.
    pub(super) fn beats(&self) -> f64 {
        (self.t - self.p.show.grid.t_fight) / self.beat
    }

    /// Beats since `t0`.
    pub(super) fn since(&self, t0: f64) -> f64 {
        (self.t - t0) / self.beat
    }
}

/// Where the recording has fighter `kk` at `t`.
pub(super) fn was(p: &PictureCtx, kk: usize, t: f64) -> W2 {
    p.run.p(p.sim_i(t.clamp(p.show.grid.t_fight, p.t_ko)), kk)
}

/// One of its moves.
#[allow(unused_variables)] // most moves need a few of these
pub(super) trait Act: Send + Sync {
    /// One of the moth's own events, in order (setup).
    fn read(&mut self, e: &Event);

    /// After the last one.
    fn finish(&mut self, p: &PictureCtx, k: usize) {}

    /// How it draws a ball at `t` (`own`: the moth's; else the enemy's), if it has it.
    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        None
    }

    /// How the moth holds itself, if a special has it (`h`: as it would otherwise).
    fn hold(&self, s: &Scene<'_>, h: &mut Held) {}

    /// The colour of the enemy's glass at `t`, if it changes it (it comes in as `was`).
    fn glass(&self, p: &PictureCtx, t: f64, own: bool, was: V3) -> Option<V3> {
        None
    }

    /// What it draws in a ball's glass, over the instrument and under the glass's rim: `s` the ball's middle on the picture,
    /// `rp` its radius (`t`: the moves' clock).
    fn inside(&self, p: &PictureCtx, t: f64, own: bool, arr: &mut Pix, s: P2, rp: f64) {}

    /// The floor's own colours, pixel by pixel: `col` the lit floor as it is, `ic` the light on it.
    fn paint(&self, p: &PictureCtx, k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}

    /// What it draws in the ring: how deep each lies (`f64::MAX`: on the floor under everything; `f64::MIN`: over
    /// everything) and its own number for it.
    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        Vec::new()
    }

    /// Draws one of them.
    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {}

    /// Over the finished picture (after the low-health light has dimmed it).
    fn after(&self, s: &Scene<'_>, arr: &mut Pix) {}

    /// Whether it draws anything over the balls' health rings at `t` ([`Act::top`]).
    fn tops(&self, t: f64) -> bool {
        false
    }

    /// Over the health rings and the hits' numbers too.
    fn top(&self, s: &Scene<'_>, arr: &mut Pix) {}

    /// How many seconds it goes on after the K.O.'s freeze, to clear away what it has in the ring (0: it is gone at once).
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
