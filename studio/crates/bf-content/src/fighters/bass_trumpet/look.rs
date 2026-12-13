//! BASS TRUMPET's look. The ball is its model; the chain and the red-hot blade are drawn by `lab.rs` from the
//! fight's events. It shatters into brass tube,
//! valves and links of chain.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx, Look, Phase};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::to_world;

use super::anvil::Anvil;
use super::charge::Charge;
use super::lab::Lab;
use super::ride::Ride;

/// Its brass.
const BRASS: V3 = [212.0, 160.0, 72.0];
/// A valve's silver.
const VALVE: V3 = [200.0, 204.0, 210.0];
/// A link of its chain.
const LINK: V3 = [120.0, 124.0, 132.0];

/// BASS TRUMPET's look.
#[derive(Clone, Debug, Default)]
pub struct BassTrumpetLook {
    /// Its side.
    pub(super) k: usize,
    /// The chain blade, read off the fight's events.
    pub(super) lab: Lab,
    /// Its level 2 special, VALKYRIE RIDE, read off the fight's events.
    pub(super) ride: Ride,
    /// Its level 3 special, SHIELD CHARGE, read off the fight's events.
    pub(super) charge: Charge,
    /// Its low special, SPLITTING THE ANVIL, read off the fight's events.
    pub(super) anvil: Anvil,
}

impl Look for BassTrumpetLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::bass_trumpet`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::bass_trumpet(base);
    }

    /// Its shatter parts: lengths of brass tube, valves and links of its chain.
    fn shards(&self) -> Vec<String> {
        [("tube", 6), ("valve", 4), ("link", 5)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.lab = Lab::read(p, k);
        self.ride = Ride::read(p, k);
        self.charge = Charge::read(p, k);
        self.anvil = Anvil::read(p, k);
    }

    /// The enemy thrown up into the air by the anvil's burst.
    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase == Phase::Fight && kk != self.k {
            self.anvil.lift(t.min(p.t_ko), st);
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "bt_hit" => Some(0.35),
            "bk_hit" => Some(0.6),
            "bs_hit" => Some(0.9),
            "bs_stop" if e.i(5) == 1 => Some(0.35),
            "ba_land" => Some(0.5),
            "ba_split" => Some(0.45),
            "ba_burst" if e.i(5) == 0 => Some(1.0),
            "ba_burst" => Some(0.35),
            _ => None,
        }
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.in_fight {
            self.ride.canvas(ic, c);
            self.charge.canvas(ic, c, self.k);
            self.anvil.canvas(ic, c);
            self.lab_canvas(p, ic, c);
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if f.in_fight {
            self.ride.over(f, self.k, arr, depth);
            self.charge.over(f, self.k, arr, depth);
            self.anvil.over(f, arr, depth);
            self.lab_over(p, f, arr, depth);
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
            "tube" => (0.16, 0.045, BRASS),
            "valve" => (0.06, 0.06, VALVE),
            _ => (0.05, 0.03, LINK),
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
