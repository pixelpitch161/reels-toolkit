//! One frame of the fight as the umbrella's drawing sees it: both balls, the camera, the time, what the fighter is at.

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::sprite::Mesh;

use super::kit::{P2, Sprites, W2, ball_at, see};
use super::track::Track;

/// A frame of the looks' clock.
pub(super) const F: f64 = 1.0 / 30.0;

/// How far past the ball's rim its HP ring reaches in the fight, in pixels (`bold::hits`, D8).
const HP_RING: f64 = 8.6;

/// Where a ball is on the picture and in the world.
#[derive(Clone, Copy, Debug)]
pub(super) struct Body {
    /// Its middle in the world.
    pub(super) w: V3,
    /// Its middle on the picture, its radius there in pixels, how deep it lies, pixels a unit there.
    pub(super) s: P2,
    pub(super) rp: f64,
    pub(super) z: f64,
    pub(super) ppu: f64,
    /// Its place on the floor.
    pub(super) p: W2,
    /// Its height as a part of its width.
    pub(super) sy: f64,
}

impl Body {
    pub(super) fn of(cam: &Cam, st: &BallState) -> Body {
        let (s, rp, z) = ball_at(cam, st);
        let w = to_world(st.p[0], st.p[1], R + st.lift);
        Body {
            w,
            s,
            rp,
            z,
            ppu: see(cam, w).1,
            p: st.p,
            sy: st.sy.unwrap_or(1.0),
        }
    }
}

/// The frame.
#[derive(Clone, Copy)]
pub(super) struct Scene<'a> {
    pub(super) p: &'a PictureCtx,
    /// Its side.
    pub(super) k: usize,
    pub(super) tr: &'a Track,
    pub(super) sprites: &'a Sprites,
    pub(super) cam: &'a Cam,
    pub(super) t: f64,
    pub(super) me: &'a BallState,
    pub(super) foe: &'a BallState,
}

impl Scene<'_> {
    pub(super) fn mesh(&self) -> &Mesh {
        &self.p.meshes[self.k]
    }

    pub(super) fn mine(&self) -> Body {
        Body::of(self.cam, self.me)
    }

    pub(super) fn theirs(&self) -> Body {
        Body::of(self.cam, self.foe)
    }

    /// How deep the painter sorts its ball, and the enemy's.
    pub(super) fn own_z(&self) -> f64 {
        self.mine().z - self.me.air_bias
    }

    pub(super) fn foe_z(&self) -> f64 {
        self.theirs().z - self.foe.air_bias
    }

    /// Behind both balls, and in front of both.
    pub(super) fn back(&self) -> f64 {
        self.own_z().max(self.foe_z()) + 0.02
    }

    pub(super) fn front(&self) -> f64 {
        self.own_z().min(self.foe_z()) - 0.03
    }

    pub(super) fn beat(&self) -> f64 {
        self.p.show.grid.beat
    }

    /// How far past a ball's rim its HP ring reaches now.
    pub(super) fn ring(&self) -> f64 {
        let g = &self.p.show.grid;
        if self.p.bold && self.t >= g.t_fight + 0.85 && self.t < self.p.t_hs {
            HP_RING
        } else {
            1.0
        }
    }

    /// Where fighter `kk` was at `t`, from the recording.
    pub(super) fn was(&self, kk: usize, t: f64) -> W2 {
        self.p.run.p(self.p.sim_i(t.min(self.p.t_ko)), kk)
    }

    /// 1 on each beat, gone soon after.
    pub(super) fn pulse(&self) -> f64 {
        self.p.show.grid.beat_pulse(self.t, 0.03, 0.14)
    }
}

/// 0 to 1 and back while `x` goes from 0 to 1, 0 outside.
pub(super) fn arch(x: f64) -> f64 {
    if (0.0..1.0).contains(&x) {
        dmath::sin(PI * x)
    } else {
        0.0
    }
}
