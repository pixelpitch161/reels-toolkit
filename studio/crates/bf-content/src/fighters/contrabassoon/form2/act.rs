//! What one move of the plumber's tells the picture: an [`Act`]. The look ([`super::Plumber`]) hands each its events once,
//! then asks for every frame where its balls are, what lies on the floor and what stands in front of what.
//!
//! Where everybody is comes from the fight: `cf_pose`, 30 times a second ([`Poses`]).

use bf_core::dmath::{PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::kit::{P2, Pix, W2, lerp, ppu, px};

/// What it does (`bf_sim::brain::cfagott::Does`).
pub(super) mod does {
    pub(crate) const WALKS: i64 = 0;
    pub(crate) const HOLDS: i64 = 2;
    pub(crate) const SHRUGS: i64 = 5;
    pub(crate) const JABS: i64 = 8;
    pub(crate) const FILLS: i64 = 10;
    pub(crate) const PEERS: i64 = 11;
    pub(crate) const LEAVES: i64 = 12;
    pub(crate) const HANGS: i64 = 13;
    pub(crate) const LEANS: i64 = 14;
    pub(crate) const TAPS: i64 = 15;
}

/// What the enemy does (`bf_sim::brain::cfagott::Is`).
pub(super) mod is {
    pub(crate) const HELD: i64 = 1;
    pub(crate) const FLIES: i64 = 2;
    pub(crate) const CORKS: i64 = 3;
    pub(crate) const ROUND: i64 = 6;
    pub(crate) const PIPED: i64 = 7;
    pub(crate) const GONE: i64 = 9;
    pub(crate) const FALLS: i64 = 10;
}

/// What the engine says at one moment (`cf_pose`; heights in ring units, angles in radians in the ring frame).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    pub(super) t: f64,
    pub(super) does: i64,
    /// The wrench: which way it points, how far its jaws are open, how far out they are.
    pub(super) th: f64,
    pub(super) jaw: f64,
    pub(super) out: f64,
    /// How high it is itself, how high the enemy is, how far the enemy has turned, what the enemy does.
    pub(super) up: f64,
    pub(super) foe_up: f64,
    pub(super) foe_turn: f64,
    pub(super) foe_is: i64,
}

/// All of them, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Poses(Vec<Pose>);

/// The way from one angle to another, the short way round.
pub(super) fn turn(a: f64, b: f64) -> f64 {
    let d = (b - a).rem_euclid(TAU);
    if d > PI { d - TAU } else { d }
}

impl Poses {
    pub(super) fn read(&mut self, e: &Event) {
        if e.kind == "cf_pose" {
            self.0.push(Pose {
                t: e.t,
                does: e.i(3),
                th: e.f(4),
                jaw: e.f(5),
                out: e.f(6),
                up: e.f(7),
                foe_up: e.f(8),
                foe_turn: e.f(9),
                foe_is: e.i(10),
            });
        }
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
        c.th = a.th + turn(a.th, b.th) * u;
        c.jaw = lerp(a.jaw, b.jaw, u);
        c.out = lerp(a.out, b.out, u);
        c.up = lerp(a.up, b.up, u);
        // (thrown from the top of the video, or let go: it does not glide from there)
        if (a.foe_up - b.foe_up).abs() < 3.0 {
            c.foe_up = lerp(a.foe_up, b.foe_up, u);
        }
        c.foe_turn = lerp(a.foe_turn, b.foe_turn, u);
        c
    }
}

/// How a move draws a ball: beyond where the fight has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ball {
    /// How high (ring units; under 0 it has sunk into the floor); how wide and how tall it is squashed; how far it has turned
    /// over (radians).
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
        let mut b = Ball::up(pose.foe_up);
        b.turn = pose.foe_turn;
        match pose.foe_is {
            // (on its thread it comes up faster than the fight needs, so that one sees it)
            is::HELD => b.lift *= 1.5,
            is::FLIES | is::FALLS => b.near = 0.6,
            is::GONE => b.hidden = true,
            _ => {}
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
    /// The plumber's side; the enemy's is `1 - k`.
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

    /// A ball's radius on the picture at `q` (without its health ring).
    pub(super) fn ball_r(&self, q: W2) -> f64 {
        R * ppu(self.cam(), q, R)
    }

    /// Where the recording has fighter `kk` at another time.
    pub(super) fn was(&self, kk: usize, t: f64) -> W2 {
        was(self.p, kk, t)
    }

    /// Which beat of the fight it is.
    pub(super) fn tick(&self) -> i64 {
        ((self.t - self.p.show.grid.t_fight) / self.beat).floor() as i64
    }
}

/// Where the recording has fighter `kk` at `t`.
pub(super) fn was(p: &PictureCtx, kk: usize, t: f64) -> W2 {
    p.run.p(p.sim_i(t.clamp(p.show.grid.t_fight, p.t_ko)), kk)
}

/// One of its moves.
#[allow(unused_variables)] // most moves need a few of these
pub(super) trait Act: Send + Sync {
    /// One of the plumber's own events, in order (setup).
    fn read(&mut self, e: &Event);

    /// After the last one.
    fn finish(&mut self, p: &PictureCtx, k: usize) {}

    /// How it draws a ball at `t` (`own`: the plumber's; else the enemy's), if it has it.
    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        None
    }

    /// What it draws in a ball's glass, over the instrument and under the glass's rim: `s` the ball's middle on the picture,
    /// `rp` its radius (`t`: the moves' clock).
    fn inside(&self, p: &PictureCtx, t: f64, own: bool, arr: &mut Pix, s: P2, rp: f64) {}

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
    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {}

    /// Over the finished picture (after the low-health light has dimmed it).
    fn after(&self, s: &Scene<'_>, arr: &mut Pix, drawn: &[DrawnBall]) {}

    /// Whether it draws anything over the balls' health rings at `t` ([`Act::top`]).
    fn tops(&self, t: f64) -> bool {
        false
    }

    /// Over the health rings and the hits' numbers too, only under the number in the ball.
    fn top(&self, s: &Scene<'_>, arr: &mut Pix) {}

    /// How many seconds it goes on after the K.O.'s freeze, to clear away what it has in the ring (0: it is gone at once).
    fn lasts(&self) -> f64 {
        0.0
    }

    /// Whether ball `own`'s number is not to be read now.
    fn hides_hp(&self, t: f64, own: bool) -> bool {
        false
    }

    /// Whether the duck of the leaks is not in its puddle at `t`, because this move has it.
    fn has_duck(&self, t: f64) -> bool {
        false
    }

    /// Whether the wrench is not in its hands at `t`: 1 it is on its back, 2 it is gone.
    fn stows(&self, t: f64) -> u32 {
        0
    }

    /// The camera's shake and the ropes' for one of its events.
    fn shake(&self, e: &Event) -> Option<f64> {
        None
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        None
    }
}
