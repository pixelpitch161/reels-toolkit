//! What one move of the herald tells the picture: an [`Act`]. The look ([`super::Herald`]) hands each its events once, then asks
//! for every frame where its balls are, what the gloves do, what lies on the floor and what stands in the ring.
//!
//! What everybody is doing, and how high they are, comes from the fight: `tp_pose`, 30 times a second ([`Poses`]).

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::kit::{P2, W2, lerp, ppu, px};
use super::mesh::{Mesh, Pose as Put, Sheet, Turn};
use super::stamp::Stamp;

/// What the herald is doing.
pub(super) mod doing {
    pub(in super::super) const KNIGHT: i64 = 5;
    pub(in super::super) const GUARD: i64 = 6;
    pub(in super::super) const CROWN: i64 = 7;
}

/// What the engine says at one moment (`tp_pose`; heights in ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    pub(super) t: f64,
    /// 0 strolls, 1 a phrase with a carpet, 2 one with an old one, 3 gloves only, 4 bows, 5 KNIGHTY KNIGHT, 6 GUARD OF HONOR, 7
    /// IF THE CROWN FITS.
    pub(super) mode: i64,
    /// Which way it faces (ring frame, radians).
    pub(super) th: f64,
    /// The enemy: 0 its own thing, 1 stuck on a carpet, 2 flying, 3 pulled in, 4 rolled up, 5 flat, 6 bowled along, 7 hauled up
    /// the avenue, 8 in front of the great roll, 9 under the crown.
    pub(super) does: i64,
    pub(super) foe_z: f64,
    pub(super) me_z: f64,
    /// For how many beats its special has been going on.
    pub(super) clock: f64,
}

/// All of them, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Poses(Vec<Pose>);

impl Poses {
    pub(super) fn read(&mut self, e: &Event) {
        if e.kind == "tp_pose" {
            self.0.push(Pose {
                t: e.t,
                mode: e.i(3),
                th: e.f(4),
                does: e.i(5),
                foe_z: e.f(6),
                me_z: e.f(7),
                clock: e.f(8),
            });
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// To which side of it its feather falls, all through the fight.
    pub(super) fn sides(&self) -> Sides {
        let (mut to, mut now) = (0.0f64, 0.0f64);
        let mut was = None;
        Sides(
            self.0
                .iter()
                .map(|p| {
                    let x = dmath::cos(p.th) - dmath::sin(p.th);
                    if to == 0.0 || x.abs() > 0.4 && x * to > 0.0 {
                        to = if x >= 0.0 { -1.0 } else { 1.0 };
                    }
                    let dt = p.t - was.unwrap_or(p.t - 9.0);
                    was = Some(p.t);
                    let go = 7.0 * dt;
                    now += (to - now).clamp(-go, go);
                    (p.t, now)
                })
                .collect(),
        )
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
            foe_z: lerp(a.foe_z, b.foe_z, u),
            me_z: lerp(a.me_z, b.me_z, u),
            clock: if b.clock >= a.clock {
                lerp(a.clock, b.clock, u)
            } else {
                a.clock
            },
            ..a
        }
    }
}

/// See [`Poses::sides`].
#[derive(Clone, Debug, Default)]
pub(super) struct Sides(Vec<(f64, f64)>);

impl Sides {
    pub(super) fn at(&self, t: f64) -> f64 {
        let i = self.0.partition_point(|p| p.0 <= t);
        let a = self.0.get(i.saturating_sub(1)).map_or(-1.0, |p| p.1);
        // (never flat against its head)
        if a.abs() < 0.12 {
            0.12 * if a < 0.0 { -1.0 } else { 1.0 }
        } else {
            a
        }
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
        }
    }

    /// The same ball, `sx` wide and `sy` tall.
    pub(super) fn squash(self, sx: f64, sy: f64) -> Ball {
        Ball {
            sx: self.sx * sx,
            sy: self.sy * sy,
            ..self
        }
    }
}

/// One of its gloves at the end of its rod.
#[derive(Clone, Copy, Debug)]
pub(super) struct Glove {
    /// The middle of the fist, and where its rod comes out of the ball (world).
    pub(super) at: V3,
    pub(super) root: V3,
    /// How big it is (ring units).
    pub(super) r: f64,
    /// Whether it holds something, which goes along this way (world).
    pub(super) holds: Option<V3>,
}

/// What it does with its gloves and its trumpet.
#[derive(Clone, Debug, Default)]
pub(super) struct Hands {
    pub(super) gloves: Vec<Glove>,
    /// The trumpet: 0 held out in front of it, 1 over its shoulder.
    pub(super) away: f64,
}

/// One frame, as a move sees it.
pub(super) struct Scene<'a> {
    pub(super) p: &'a PictureCtx,
    pub(super) f: &'a FrameCtx<'a>,
    /// The Trumpet's side; the enemy's is `1 - k`.
    pub(super) k: usize,
    /// The clock of its moves (it stands still while the picture is frozen on the K.O.).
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

    /// A ball's radius on the picture at `q` (without its health ring, which is some 7 pixels more).
    pub(super) fn ball_r(&self, q: W2) -> f64 {
        R * ppu(self.cam(), q, R)
    }

    /// The world's place `h` over the ring's `q`, on the picture; and how deep it lies there.
    pub(super) fn on(&self, q: W2, h: f64) -> P2 {
        px(self.cam(), q, h)
    }

    /// The same of a place in the world.
    pub(super) fn see(&self, w: V3) -> (P2, f64) {
        (self.cam().wp(&[w])[0], self.cam().depth(&[w])[0])
    }

    /// Pixels a unit at a place in the world.
    pub(super) fn unit(&self, w: V3) -> f64 {
        self.cam().f / self.cam().depth(&[w])[0].max(0.5)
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

/// The world's place `h` over the ring's `q`.
pub(super) fn world(q: W2, h: f64) -> V3 {
    to_world(q[0], q[1], h)
}

/// The world's way of the ring's `d`.
pub(super) fn way(d: W2) -> V3 {
    to_world(d[0], d[1], 0.0)
}

/// The solids of a frame.
pub(super) struct Solids<'a> {
    cam: &'a Cam,
    pub(super) sheet: Sheet,
}

impl<'a> Solids<'a> {
    pub(super) fn new(cam: &'a Cam) -> Solids<'a> {
        Solids {
            cam,
            sheet: Sheet::new(),
        }
    }

    /// One thing, with a line round it.
    pub(super) fn put(&mut self, m: &Mesh) {
        self.sheet.draw(
            self.cam,
            m,
            &Put::new([0.0; 3], Turn::about([0.0, 1.0, 0.0], 0.0), 1.0),
            1,
            None,
        );
    }
}

/// One of its moves.
#[allow(unused_variables)] // most moves need a few of these
pub(super) trait Act: Send + Sync {
    /// One of the Trumpet's own events, in order (setup).
    fn read(&mut self, e: &Event);

    /// After the last one.
    fn finish(&mut self, p: &PictureCtx, k: usize) {}

    /// How it draws a ball at `t` (`own`: the Trumpet's; else the enemy's), if it has it.
    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        None
    }

    /// What its gloves do, if this move has something for them to do.
    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        None
    }

    /// Straight on the floor: `col` the lit floor as it is, `ic` the light on it.
    fn paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}

    /// On the floor, under the balls: dust.
    fn under(&self, s: &Scene<'_>, arr: &mut Img<f32>) {}

    /// The solid things it has in the ring.
    fn solids(&self, s: &Scene<'_>, out: &mut Solids<'_>) {}

    /// The flat ones, each with how deep it lies.
    fn stamps(&self, s: &Scene<'_>, out: &mut Vec<(f64, Stamp)>) {}

    /// Over both balls: stars, feathers in the air, confetti.
    fn over(&self, s: &Scene<'_>, arr: &mut Img<f32>) {}

    /// How many seconds it goes on after the K.O.'s freeze (0: it is gone at once).
    fn lasts(&self) -> f64 {
        0.0
    }

    /// The camera's shake and the ropes' for one of its events.
    fn shake(&self, e: &Event) -> Option<f64> {
        None
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        None
    }
}
