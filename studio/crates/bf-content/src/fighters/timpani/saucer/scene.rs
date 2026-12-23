//! One frame of the fight as the saucer's drawing sees it: both balls, the camera, the time, the pose.

use bf_picture::camera::Cam;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::kit::{P2, W2, across, ball_at};
use super::track::{Pose, Track};

/// The frame.
#[derive(Clone, Copy)]
pub(super) struct Scene<'a> {
    pub(super) p: &'a PictureCtx,
    /// Its side.
    pub(super) k: usize,
    pub(super) tr: &'a Track,
    pub(super) cam: &'a Cam,
    pub(super) t: f64,
    pub(super) me: &'a BallState,
    pub(super) foe: &'a BallState,
    pub(super) pose: Pose,
}

/// A ball on the picture.
#[derive(Clone, Copy, Debug)]
pub(super) struct Body {
    pub(super) s: P2,
    pub(super) rp: f64,
    /// How deep the painter sorts it.
    pub(super) z: f64,
}

impl Scene<'_> {
    fn body(&self, st: &BallState) -> Body {
        let (s, rp, z) = ball_at(self.cam, st);
        Body {
            s,
            rp,
            z: z - st.air_bias,
        }
    }

    pub(super) fn mine(&self) -> Body {
        self.body(self.me)
    }

    pub(super) fn theirs(&self) -> Body {
        self.body(self.foe)
    }

    pub(super) fn beat(&self) -> f64 {
        self.p.show.grid.beat
    }

    /// Beats since the fight started.
    pub(super) fn beats(&self) -> f64 {
        (self.t - self.p.show.grid.t_fight) / self.beat()
    }

    /// Where fighter `kk` was at `t`, from the recording.
    pub(super) fn was(&self, kk: usize, t: f64) -> W2 {
        self.p.run.p(self.p.sim_i(t.min(self.p.t_ko)), kk)
    }

    /// How fast the saucer goes over the floor: to the right, and toward the camera, in units a second.
    pub(super) fn speed(&self) -> P2 {
        let (a, b) = (self.was(self.k, self.t - 0.075), self.was(self.k, self.t + 0.025));
        across([(b[0] - a[0]) / 0.1, (b[1] - a[1]) / 0.1])
    }

    /// How much of its health is left, 0 to 1.
    pub(super) fn health(&self) -> f64 {
        let all = self.p.hp_at(self.k, self.p.show.grid.t_fight).max(1e-9);
        (self.p.hp_at(self.k, self.t) / all).clamp(0.0, 1.0)
    }

    /// Whether the fight is over and the video not yet on its way back to its start.
    pub(super) fn ended(&self) -> bool {
        self.t >= self.p.t_hs && self.t < self.p.show.grid.t_glide - 0.12
    }

    /// Whether the fight goes on, or just has: then its lamps show its health.
    pub(super) fn goes(&self) -> bool {
        self.t >= self.p.show.grid.t_fight && self.t < self.p.show.grid.t_glide - 0.12
    }

    /// Whether the picture is in the fight itself.
    pub(super) fn fights(&self) -> bool {
        self.t >= self.p.show.grid.t_fight && self.t < self.p.t_ko
    }
}
