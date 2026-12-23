//! One frame as the surfing Ukulele's picture sees it ([`Scene`]), and how a ball is drawn beyond where the fight has it ([`Ball`]).

use bf_core::dmath;
use bf_picture::camera::Cam;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::ink::{P2, W2, deep, ppu, px};
use super::story::Story;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// To the right on the picture, and down it (ring frame).
pub(super) const U2: W2 = [S2, -S2];
pub(super) const D2: W2 = [S2, S2];
/// A ball's radius on the picture without its health ring, about; one ring unit across; one up.
pub(super) const BALL: f64 = 22.0;
pub(super) const ACROSS: f64 = 36.0;
pub(super) const UP: f64 = 18.0;

pub(super) fn add(a: W2, b: W2) -> W2 {
    [a[0] + b[0], a[1] + b[1]]
}

pub(super) fn sub(a: W2, b: W2) -> W2 {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn mul(a: W2, k: f64) -> W2 {
    [a[0] * k, a[1] * k]
}

pub(super) fn dot(a: W2, b: W2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub(super) fn norm(a: W2) -> f64 {
    dmath::hypot(a[0], a[1])
}

/// How far to the right of the picture's middle a ring-frame point lies, and how far down (ring units).
pub(super) fn on_screen(q: W2) -> P2 {
    (dot(q, U2), dot(q, D2))
}

pub(super) fn from_screen(x: f64, y: f64) -> W2 {
    add(mul(U2, x), mul(D2, y))
}

/// How a ball is drawn beyond where the fight has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ball {
    /// Pixels off its place: to the right, and up.
    pub(super) off: P2,
    /// How high (ring units), how wide and tall it is squashed, how far it has turned over (radians).
    pub(super) lift: f64,
    pub(super) sx: f64,
    pub(super) sy: f64,
    pub(super) turn: f64,
    /// How much nearer than it is it is painted.
    pub(super) near: f64,
    pub(super) scale: f64,
    pub(super) hidden: bool,
}

impl Ball {
    pub(super) fn up(lift: f64) -> Ball {
        Ball {
            off: (0.0, 0.0),
            lift,
            sx: 1.0,
            sy: 1.0,
            turn: 0.0,
            near: if lift > 0.02 { 0.6 } else { 0.0 },
            scale: 1.0,
            hidden: false,
        }
    }

    pub(super) fn gone() -> Ball {
        Ball {
            hidden: true,
            ..Ball::up(0.0)
        }
    }

    /// Where it is drawn if the fight has it at `p`, and how high.
    pub(super) fn place(&self, p: W2) -> (W2, f64) {
        let mut q = add(p, mul(U2, self.off.0 / ACROSS));
        let mut h = self.lift + self.off.1 / UP;
        if h < 0.0 {
            // (no deeper than the floor: down the ring instead)
            q = add(q, mul(D2, -h * UP / ACROSS));
            h = 0.0;
        }
        (q, h)
    }
}

/// One frame.
pub(super) struct Scene<'a> {
    pub(super) p: &'a PictureCtx,
    /// The frame; none while only a ball is asked for.
    pub(super) f: Option<&'a FrameCtx<'a>>,
    pub(super) cam: &'a Cam,
    /// The Ukulele's side; the enemy's is `1 - k`.
    pub(super) k: usize,
    pub(super) t: f64,
    pub(super) beat: f64,
    pub(super) st: &'a Story,
    /// Both on the floor (ring frame) and how high, as drawn.
    pub(super) me: W2,
    pub(super) foe: W2,
    pub(super) me_z: f64,
    pub(super) foe_z: f64,
    /// After the K.O.: how it ends.
    pub(super) end: Option<super::finale::End<'a>>,
}

impl<'a> Scene<'a> {
    pub(super) fn cam(&self) -> &'a Cam {
        self.cam
    }

    /// The middle of its own ball on the picture; the enemy's.
    pub(super) fn me_px(&self) -> P2 {
        px(self.cam(), self.me, R + self.me_z)
    }

    pub(super) fn foe_px(&self) -> P2 {
        px(self.cam(), self.foe, R + self.foe_z)
    }

    /// Pixels a pixel of the drawings: they are made for a ball of [`BALL`] pixels.
    pub(super) fn size(&self, q: W2) -> f64 {
        R * ppu(self.cam(), q, R) / BALL
    }

    pub(super) fn px(&self, q: W2, h: f64) -> P2 {
        px(self.cam(), q, h)
    }

    pub(super) fn deep(&self, q: W2, h: f64) -> f64 {
        deep(self.cam(), q, h)
    }

    /// How deep ball `kk` is painted.
    pub(super) fn ball_deep(&self, kk: usize) -> f64 {
        let Some(st) = self.f.map(|f| &f.fs[kk]) else {
            return 0.0;
        };
        self.deep(st.p, st.paint_h.unwrap_or(R + st.lift)) - st.air_bias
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
