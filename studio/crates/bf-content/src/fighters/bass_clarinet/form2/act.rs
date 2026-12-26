//! What one move of the ballerina tells the picture: an [`Act`]. The look ([`super`]) hands each its events once, then asks
//! for every frame how its [`Body`] stands, where the balls are, what lies on the floor and what stands in front of what.
//!
//! What everybody does comes from the fight: `bc_pose`, 60 times a second ([`Poses`]).

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, Phase};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, S2};

use super::body::{Body, RIG_R};
use super::lay::{Board, P2};
use super::pen::{W2, dirv, lerp, ppu, px, ss};

/// What it does ([`Pose::mode`]).
#[allow(dead_code)] // (each move knows its own)
pub(super) mod mode {
    pub const TIPTOE: i64 = 0;
    pub const PLIE: i64 = 1;
    pub const WHIRL: i64 = 2;
    pub const LEAP: i64 = 3;
    pub const BOW: i64 = 4;
    pub const HOLD: i64 = 5;
    pub const DIZZY: i64 = 6;
    pub const SPLIT: i64 = 7;
    pub const SLIP: i64 = 8;
    pub const BLIND: i64 = 9;
    pub const CATCH: i64 = 10;
    pub const NUT: i64 = 11;
    pub const TIMBER: i64 = 12;
}

/// What the enemy does ([`Pose::does`]).
#[allow(dead_code)]
pub(super) mod foe {
    pub const OWN: i64 = 0;
    pub const FLIES: i64 = 1;
    pub const BACK: i64 = 2;
    pub const TOCK: i64 = 3;
    pub const READY: i64 = 4;
    pub const HOLDS: i64 = 5;
    pub const FLAT: i64 = 6;
    pub const HELD: i64 = 7;
    pub const DROPPED: i64 = 8;
    pub const JAW: i64 = 9;
    pub const OUT: i64 = 10;
    pub const RIBBON: i64 = 11;
    pub const TRUNK: i64 = 12;
    pub const UNDER: i64 = 13;
}

/// What the engine says at one moment (`bc_pose`; places in the ring frame, heights in ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    pub t: f64,
    /// What it does ([`mode`]) and the figure it dances: 0 the fouetté, 1 the leap, 2 the bow.
    pub mode: i64,
    pub figure: i64,
    /// Which way its free leg points (ring frame, radians, never wrapped), how far it is out (0 to 1), how far its sole is
    /// from the middle of it when it is out.
    pub way: f64,
    pub out: f64,
    pub sole: f64,
    /// How far its axis leans and which way (radians).
    pub lean: f64,
    pub lean_way: f64,
    pub layers: i64,
    /// What the enemy does ([`foe`]), how high it is, how high it is itself.
    pub does: i64,
    pub foe_z: f64,
    pub me_z: f64,
    pub tries: i64,
    pub bar: i64,
}

/// All of them, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Poses(Vec<Pose>);

impl Poses {
    pub fn read(&mut self, e: &Event) {
        if e.kind == "bc_pose" {
            self.0.push(Pose {
                t: e.t,
                mode: e.i(3),
                figure: e.i(4),
                way: e.f(5),
                out: e.f(6),
                sole: e.f(7),
                lean: e.f(8),
                lean_way: e.f(9),
                layers: e.i(10),
                does: e.i(11),
                foe_z: e.f(12),
                me_z: e.f(13),
                tries: e.i(14),
                bar: e.i(15),
            });
        }
    }

    /// The pose at `t`: the numbers glide from one to the next, what they do is the last one's.
    pub fn at(&self, t: f64) -> Pose {
        let i = self.0.partition_point(|p| p.t <= t + 1e-9);
        let Some(a) = i.checked_sub(1).and_then(|i| self.0.get(i)).copied() else {
            return self.0.first().copied().unwrap_or(Pose {
                layers: 1,
                ..Pose::default()
            });
        };
        let Some(b) = self.0.get(i).copied().filter(|b| b.t - a.t < 0.05) else {
            return a;
        };
        let u = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        Pose {
            t,
            way: lerp(a.way, b.way, u),
            out: lerp(a.out, b.out, u),
            sole: lerp(a.sole, b.sole, u),
            lean: lerp(a.lean, b.lean, u),
            foe_z: lerp(a.foe_z, b.foe_z, u),
            me_z: lerp(a.me_z, b.me_z, u),
            ..a
        }
    }

    /// Since when it has been doing what it does at `t`, and until when, and what it did before that.
    pub fn since(&self, t: f64) -> (f64, f64, i64) {
        let i = self.0.partition_point(|p| p.t <= t + 1e-9);
        let Some(now) = i.checked_sub(1).and_then(|i| self.0.get(i)) else {
            return (t, t, mode::TIPTOE);
        };
        let from = self.0[..i].iter().rposition(|p| p.mode != now.mode);
        let to = self.0[i..].iter().find(|p| p.mode != now.mode);
        (
            self.0[from.map_or(0, |j| j + 1)].t,
            to.map_or(f64::MAX, |p| p.t),
            from.map_or(now.mode, |j| self.0[j].mode),
        )
    }
}

/// How a move draws a ball, beyond where the fight has it. The ballerina's own follows from her [`Body`]; a move says
/// something here only to hide it or to paint it nearer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ball {
    /// How high (ring units); how wide and how tall it is squashed; how far it has turned over (radians, clockwise on the
    /// picture).
    pub lift: f64,
    pub sx: f64,
    pub sy: f64,
    pub turn: f64,
    /// How much nearer than it is it is painted (over what it flies past).
    pub near: f64,
    /// Its size (under 0.95 its health ring is not drawn).
    pub scale: f64,
    pub hidden: bool,
    /// Drawn this far from where the fight has it (ring frame).
    pub off: W2,
    /// Whether it has no shadow of its own on the canvas (the move draws one).
    pub shadeless: bool,
}

impl Ball {
    /// A round ball, `lift` high.
    pub fn up(lift: f64) -> Ball {
        Ball {
            lift,
            sx: 1.0,
            sy: 1.0,
            turn: 0.0,
            near: if lift > 0.02 { 0.6 } else { 0.0 },
            scale: 1.0,
            hidden: false,
            off: [0.0; 2],
            shadeless: false,
        }
    }

    /// The same ball, `sx` wide and `sy` tall.
    pub fn squash(self, sx: f64, sy: f64) -> Ball {
        Ball { sx, sy, ..self }
    }
}

/// One frame, as a move sees it.
pub(super) struct Scene<'a> {
    pub p: &'a PictureCtx,
    pub cam: Cam,
    /// Its side; the enemy's is `1 - k`.
    pub k: usize,
    /// The moves' own clock, which stands still while the picture is frozen on the K.O., and the video's.
    pub t: f64,
    pub now: f64,
    pub phase: Phase,
    pub beat: f64,
    /// The spots on the floor both stand over (ring frame).
    pub me: W2,
    pub foe: W2,
    pub pose: Pose,
    pub poses: &'a Poses,
    /// How the enemy's ball is drawn (its height is in it).
    pub foe_ball: Ball,
    /// Whether it is so far off the floor that its skirt throws no shadow on it.
    pub aloft: bool,
    /// After the K.O.: how it was drawn when that came.
    pub left: Option<Left>,
}

/// The ballerina at the moment of the K.O.: over which spot, how high, how it stood.
#[derive(Clone, Copy, Debug)]
pub(super) struct Left {
    pub at: W2,
    pub z: f64,
    pub body: Option<Body>,
}

/// The hall in the dark but for one spot.
#[derive(Clone, Copy, Debug)]
pub(super) struct Night {
    /// How dark it is (0 to 1); the middle of the spot on the picture and its half-axes.
    pub dark: f64,
    pub at: P2,
    pub wide: P2,
}

/// How deep a ball lies that is drawn as big as in the middle of the ring.
pub(super) const LEVEL: f64 = 27.4;

/// Where its body stands on the picture: its board, how high its ball is then, how far beside its spot (ring frame), how
/// much smaller it is drawn.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub board: Board,
    pub lift: f64,
    pub off: W2,
    pub scale: f64,
}

impl Scene<'_> {
    /// The place on the picture of the ring-frame point `q` at height `h`.
    pub fn px(&self, q: W2, h: f64) -> P2 {
        px(&self.cam, q, h)
    }

    /// The middle of the enemy's ball on the picture, as it is drawn, and its radius there (its health ring reaches 7 pixels
    /// further).
    pub fn foe_px(&self) -> P2 {
        let b = &self.foe_ball;
        self.px([self.foe[0] + b.off[0], self.foe[1] + b.off[1]], R + b.lift)
    }

    pub fn foe_r(&self) -> f64 {
        R * ppu(&self.cam, self.foe, R + self.foe_ball.lift) * self.foe_ball.scale
    }

    /// The spot its peg is in, on the picture, `me_z` high.
    pub fn foot_px(&self) -> P2 {
        self.px(self.me, self.pose.me_z)
    }

    /// The spot on the floor and the height over it of what lies on the pixel `c`, `z` deep.
    pub fn spot(&self, c: P2, z: f64) -> (W2, f64) {
        let d = self.cam.pixel_rays(&[c.0], &[c.1])[0];
        let w: V3 = std::array::from_fn(|i| self.cam.pos[i] + z * d[i]);
        ([(w[0] + w[2]) / S2, (w[2] - w[0]) / S2], w[1])
    }

    /// Puts its toe on the pixel `c`, `z` deep.
    pub fn toe_at(&mut self, c: P2, z: f64) {
        (self.me, self.pose.me_z) = self.spot(c, z);
    }

    /// The enemy's ball with its middle on the pixel `c`, `z` deep, `sx` wide and `sy` tall, without its health ring.
    pub fn foe_at(&self, c: P2, z: f64, sx: f64, sy: f64) -> Ball {
        let scale = 0.94;
        // (a ball that is squashed keeps its foot where it is)
        let r = R * self.cam.f / z.max(1.0) * scale;
        let (q, h) = self.spot((c.0, c.1 - r * (1.0 - sy)), z);
        Ball {
            scale,
            off: [q[0] - self.foe[0], q[1] - self.foe[1]],
            shadeless: true,
            near: 0.0,
            ..Ball::up((h - R).max(0.0)).squash(sx, sy)
        }
    }

    /// The angle on the picture (0 to the right, down is plus) of the ring-frame angle `way`.
    pub fn on_screen(way: f64) -> f64 {
        way + 0.25 * bf_core::dmath::PI
    }

    /// The ring-frame point `far` units from `q` the way `way`.
    pub fn from(q: W2, way: f64, far: f64) -> W2 {
        let d = dirv(way);
        [q[0] + far * d[0], q[1] + far * d[1]]
    }

    /// Where the recording has fighter `kk` at another time.
    pub fn was(&self, kk: usize, t: f64) -> W2 {
        self.p
            .run
            .p(self.p.sim_i(t.clamp(self.p.show.grid.t_fight, self.p.t_ko)), kk)
    }

    /// Where `body` stands when its toe is at [`Scene::foot_px`].
    pub fn place(&self, body: &Body) -> Place {
        self.place_at(body, self.me, self.pose.me_z)
    }

    /// Where `body` stands with its toe over the spot `q`, `z` high.
    pub fn place_at(&self, body: &Body, q: W2, z: f64) -> Place {
        let foot = self.px(q, z);
        // up there it is nearer to us: drawn a little smaller, so that it does not swell
        let scale = 1.0 - 0.045 * ss(0.0, 50.0, body.up);
        let mut lift = z + body.up / 19.0 - R;
        let mut board = body.board(foot, 1.0);
        for _ in 0..4 {
            let k = R * ppu(&self.cam, q, R + lift) * scale / RIG_R;
            board = body.board(foot, k);
            let (y, y1) = (self.px(q, R + lift).1, self.px(q, R + lift + 0.2).1);
            let slope = ((y1 - y) / 0.2).min(-1.0);
            lift = (lift + (board.c.1 - y) / slope).clamp(-0.3, 40.0);
        }
        let aside = (board.c.0 - self.px(q, R + lift).0) / ppu(&self.cam, q, R + lift).max(1.0);
        Place {
            board,
            lift,
            off: [aside / S2, -aside / S2],
            scale,
        }
    }

    /// The height over the spot `q` at which a ball's middle is in row `y` of the picture (what a ball is lifted by then).
    pub fn lift_to(&self, q: W2, y: f64) -> f64 {
        let mut lift = 0.0;
        for _ in 0..5 {
            let (a, b) = (self.px(q, R + lift).1, self.px(q, R + lift + 0.2).1);
            lift = (lift + (y - a) / ((b - a) / 0.2).min(-1.0)).clamp(-0.5, 40.0);
        }
        lift
    }

    /// Lets `body` reach with its free leg for the place `q` of the ring at height `h`, `out` of the way.
    pub fn reach(&self, body: &mut Body, q: W2, h: f64, out: f64) {
        let place = self.place(body);
        let toe = place.board.back(self.px(q, h));
        let (a, b) = (self.px(self.me, 0.0), self.px(q, 0.0));
        body.reach(toe, bf_core::dmath::atan2(b.1 - a.1, b.0 - a.0), out);
    }
}

/// One of its moves. The time in a [`Scene`] is the moves' own clock, which stands still while the picture is frozen on the
/// K.O.
#[allow(unused_variables, dead_code)] // most moves need a few of these
pub(super) trait Act: Send + Sync {
    /// One of its own events, in order (setup).
    fn read(&mut self, e: &Event);

    /// After the last one.
    fn finish(&mut self, p: &PictureCtx, k: usize) {}

    /// Puts somebody elsewhere than the fight has them (`me`, `foe`, the heights in `pose`), before anything else is asked.
    fn stage(&self, s: &mut Scene<'_>) {}

    /// How its body stands, if this move has it (else [`super::toe`] does). `Some(None)`: it is a plain ball now.
    fn body(&self, s: &Scene<'_>) -> Option<Option<Body>> {
        None
    }

    /// Changes the body another move has said, just before it is drawn.
    fn dress(&self, s: &Scene<'_>, body: &mut Body) {}

    /// How a ball is drawn (`own`: its own; else the enemy's), if this move has it. For its own ball the height, the squash and
    /// the place come from [`Act::body`]; only `hidden`, `near` and `shadeless` count then.
    fn ball(&self, s: &Scene<'_>, own: bool) -> Option<Ball> {
        None
    }

    /// The floor's own colours, pixel by pixel: `col` the lit floor as it is, `ic` the light on it.
    fn paint(&self, s: &Scene<'_>, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}

    /// What it draws in the ring: how deep each lies (`f64::MAX`: on the floor under everything; `f64::MIN`: over
    /// everything) and its own number for it. [`super::deep`] says how deep a place is.
    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        Vec::new()
    }

    /// Draws one of them. (A [`super::lay::Lay`] goes on with `lay.on(arr, 1.0)`.)
    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {}

    /// The pixels of what it has drawn that no health ring may lie over (a [`super::lay::Lay`] each).
    fn covers(&self, s: &Scene<'_>) -> Vec<super::lay::Lay> {
        Vec::new()
    }

    /// What it has drawn so high up that the dark at the top of the hall would lie on it: it is as bright there as below, and so
    /// is a ball or a skirt before it.
    fn bright(&self, s: &Scene<'_>) -> Vec<super::lay::Lay> {
        Vec::new()
    }

    /// Whether the light is down for it.
    fn night(&self, s: &Scene<'_>) -> Option<Night> {
        None
    }

    /// Over the finished picture (after the low-health light has dimmed it), under the health rings and the hits' numbers.
    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {}

    /// Over the health rings and the hits' numbers, only under the number in the ball.
    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {}

    /// Whether a ball's number is not to be read now.
    fn hides_hp(&self, s: &Scene<'_>, own: bool) -> bool {
        false
    }

    /// The camera's shake and the ropes' for one of its events.
    fn shake(&self, e: &Event) -> Option<f64> {
        None
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        None
    }

    /// How deep the crowd bows at `t`, and how high it jumps for joy, from 0 to 1.
    fn crowd_bow(&self, t: f64) -> f64 {
        0.0
    }

    fn crowd_up(&self, t: f64) -> f64 {
        0.0
    }

    /// How far the rope on side `s` of the ring hangs out at `t`, at height `y`, along it at each `u` (0 to 1): adds to `disp`.
    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {}
}
