//! SOPRILLO SAX's look while it is on the try-out workbench. The ball is its model (the gold-lacquer soprillo with
//! its black mouthpiece and keys as big as its body); everything its try-outs do is drawn by `lab.rs` from the
//! workbench's events. It shatters into bits of gold tube, keys and pearls.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Phase, Pic};
use bf_picture::np;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::to_world;

/// Its gold lacquer.
pub(super) const GOLD: V3 = [232.0, 186.0, 92.0];
/// Its own colour, the canary yellow of its marks.
pub(super) const CANARY: V3 = [255.0, 236.0, 0.0];
/// A pearl.
const PEARL: V3 = [252.0, 242.0, 240.0];

/// SOPRILLO SAX's look.
#[derive(Clone, Debug, Default)]
pub struct SoprilloSaxLook {
    /// Its side.
    pub(super) k: usize,
}

impl Look for SoprilloSaxLook {
    /// Its shatter parts: short lengths of gold tube, keys and pearls.
    fn shards(&self) -> Vec<String> {
        [("tube", 4), ("key", 7), ("pearl", 4)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, _p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
    }

    /// Both balls as its try-outs leave them: its own size, hops and stretches, and the shrunk enemy.
    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase == Phase::Fight {
            self.lab_state(p, kk, st, t);
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "sling_hit" if e.i(5) == 1 => Some(2.0),
            "waltz_slam" => Some(1.3),
            "stomp" if e.i(6) == 1 => Some(0.9 + 0.3 * e.i(7) as f64),
            "ring_snap" if e.i(6) == 1 => Some(1.1),
            "fam_fire" => Some(0.3 + 0.12 * e.i(4) as f64),
            "blast" => Some(0.8),
            "rocket" | "spring" => Some(0.5),
            "unlatch" if e.i(5) == 1 => Some(0.7),
            _ => None,
        }
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.in_fight {
            self.lab_canvas(p, ic, c);
            super::vis::canvas(super::vis::looks(p), self.k, p, ic, c);
        }
    }

    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.in_fight {
            self.lab_ink(p, img, f, drawn);
            super::vis::ink(super::vis::looks(p), self.k, p, img, f, drawn);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_shard(
        &self,
        _p: &PictureCtx,
        arr: &mut Img<f32>,
        cam: &Cam,
        kind: &str,
        pos: V3,
        rot: f64,
        size: f64,
        _curl: f64,
    ) {
        let (sx, sz) = (pos[0], pos[2]);
        let d = [dmath::cos(rot), dmath::sin(rot)];
        let nn = [-d[1], d[0]];
        let at = |q: [f64; 2]| to_world(q[0], q[1], pos[1]);
        let (ln, wd, col) = match kind {
            "tube" => (0.1, 0.04, GOLD),
            "key" => (0.05, 0.05, [255.0, 222.0, 150.0]),
            _ => (0.035, 0.035, PEARL),
        };
        let q4: Vec<V3> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(a1, a2)| {
                at([
                    sx + d[0] * ln * a1 * size / 0.1 + nn[0] * wd * a2,
                    sz + d[1] * ln * a1 * size / 0.1 + nn[1] * wd * a2,
                ])
            })
            .collect();
        let sp = ring::screen(cam, &q4);
        let shade_k = 0.75 + 0.25 * dmath::cos(rot * 2.0);
        ring::layer_blend(arr, &[sp], col.map(|c| np::clip(c * shade_k, 0.0, 255.0)), 1.0, None);
    }
}
