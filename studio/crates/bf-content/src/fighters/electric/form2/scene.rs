//! One frame as the second ELECTRIC's picture sees it ([`Scene`]), and how a ball is drawn beyond where the fight has it
//! ([`Ball`]).

use bf_core::dmath;
use bf_picture::camera::Cam;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::ink::{P2, deep, ppu, px};
use super::story::{Story, W2};

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// To the right on the picture, and down it (ring frame).
pub(super) const U2: W2 = [S2, -S2];
pub(super) const D2: W2 = [S2, S2];
/// A ball's radius on the picture, about; one ring unit across; one down the floor; one up.
pub(super) const BALL: f64 = 22.0;
pub(super) const ACROSS: f64 = 36.0;
pub(super) const DOWN: f64 = 31.0;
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

pub(super) fn mix2(a: W2, b: W2, u: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

/// How far to the right of the picture's middle a ring-frame point lies, and how far down (ring units).
pub(super) fn on_screen(q: W2) -> P2 {
    (dot(q, U2), dot(q, D2))
}

/// The way `th` (radians on the floor) as the picture has it: to the right, and toward us.
pub(super) fn seen(th: f64) -> P2 {
    on_screen([dmath::cos(th), dmath::sin(th)])
}

/// How a ball is drawn beyond where the fight has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ball {
    /// Pixels off its place: to the right, and up.
    pub(super) off: P2,
    /// How high (ring units), how wide and tall it is squashed.
    pub(super) lift: f64,
    pub(super) sx: f64,
    pub(super) sy: f64,
    /// How much nearer than it is it is painted.
    pub(super) near: f64,
    pub(super) scale: f64,
    pub(super) hidden: bool,
}

impl Ball {
    pub(super) fn up(lift: f64) -> Ball {
        Ball {
            off: (0.0, 0.0),
            lift: lift.max(0.0),
            sx: 1.0,
            sy: 1.0,
            near: if lift > 0.05 { 0.6 } else { 0.0 },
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
            q = add(q, mul(D2, -h * UP / DOWN));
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
    /// The Electric's side; the enemy's is `1 - k`.
    pub(super) k: usize,
    pub(super) t: f64,
    pub(super) beat: f64,
    pub(super) st: &'a Story,
    /// Both on the floor (ring frame) and how high, as drawn.
    pub(super) me: W2,
    pub(super) foe: W2,
    pub(super) me_z: f64,
    pub(super) foe_z: f64,
    pub(super) paint: super::split::Paint,
    /// The picture's own time: [`Scene::t`] stands still while the K.O. freezes.
    pub(super) rt: f64,
    /// After the K.O.: how it ends.
    pub(super) end: Option<&'a super::finale::End>,
}

impl Scene<'_> {
    pub(super) fn px(&self, q: W2, h: f64) -> P2 {
        px(self.cam, q, h)
    }

    /// The middle of its own ball on the picture; the enemy's.
    pub(super) fn me_px(&self) -> P2 {
        self.px(self.me, R + self.me_z)
    }

    pub(super) fn foe_px(&self) -> P2 {
        self.px(self.foe, R + self.foe_z)
    }

    /// Pixels a pixel of the drawings: they are made for a ball of [`BALL`] pixels, and stay as they are drawn unless the
    /// camera goes in.
    pub(super) fn size(&self, q: W2) -> f64 {
        let k = R * ppu(self.cam, q, R) / BALL;
        if (k - 1.0).abs() < 0.16 { 1.0 } else { k }
    }

    pub(super) fn deep(&self, q: W2, h: f64) -> f64 {
        deep(self.cam, q, h)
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

    /// The picture's own time.
    pub(super) fn real(&self) -> f64 {
        self.rt
    }

    /// Thirty times a second another number, for what flickers.
    pub(super) fn tick(&self) -> u64 {
        (self.t * 15.0).max(0.0) as u64
    }
}

/// Where the recording has fighter `kk` at `t`.
pub(super) fn was(p: &PictureCtx, kk: usize, t: f64) -> W2 {
    p.run.p(p.sim_i(t.clamp(p.show.grid.t_fight, p.t_ko)), kk)
}
