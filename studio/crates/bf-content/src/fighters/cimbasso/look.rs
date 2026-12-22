//! CIMBASSO's look. The ball is its model; everything it throws is painted scenery, put up by `fronts.rs`, `glass.rs`,
//! `doors.rs` and `theatre.rs` with the one board tool in `flat.rs`.

use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx, Look, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::bits::Bits;
use super::fronts::{self, Fronts};

/// Its light: limelight.
pub(super) const LIME: V3 = [206.0, 255.0, 150.0];

/// What an item draws.
enum Part {
    Lying,
    Standing,
    Shutters,
}

/// CIMBASSO's look.
#[derive(Clone, Debug, Default)]
pub struct CimbassoLook {
    /// Its side.
    k: usize,
    fronts: Fronts,
}

impl Look for CimbassoLook {
    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.fronts = Fronts::new(p.show.grid.beat);
        for e in &p.rec.events {
            if e.t <= p.t_ko + 0.01 && e.who() == Some(k) {
                self.fronts.read(e);
            }
        }
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase != Phase::Fight || t >= p.t_ko {
            return;
        }
        st.lift += self.fronts.under(t, st.p);
        if kk == self.k {
            if let Some((age, _, _)) = self.fronts.blowing(t) {
                // it swells and gives as it blows
                let x = (age / 0.5).clamp(0.0, 1.0);
                let s = 0.16 * bf_core::dmath::sin(bf_core::dmath::PI * x) * (1.0 - 0.4 * x);
                st.sx = Some(1.0 + s);
                st.sy = Some(1.0 - 0.7 * s);
            }
            return;
        }
        if let Some(age) = self.fronts.thrown(t) {
            let x = age / 0.42;
            st.lift += 1.5 * 4.0 * x * (1.0 - x);
            st.air_bias = st.air_bias.max(0.6);
        }
        if let Some(age) = self.fronts.clapped(t) {
            let x = 1.0 - age / 0.3;
            st.sx = Some(1.0 - 0.3 * x);
            st.sy = Some(1.0 + 0.22 * x);
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "cs_slam" => Some(if e.i(3) == 1 { 1.7 } else { 1.0 }),
            _ => None,
        }
    }

    fn rope(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "cs_slam" => Some(0.7),
            _ => None,
        }
    }

    fn canvas(&self, _p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.in_fight {
            self.fronts.canvas(c.fs[self.k].p, ic, c);
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = Vec::new();
        if !f.in_fight || f.t >= p.t_ko {
            return out;
        }
        let [lies, stands] = self.fronts.draws(f.t);
        if lies {
            out.push((1e3, Box::new(Part::Lying)));
        }
        if stands {
            out.push((-1.0, Box::new(Part::Standing)));
        }
        if fronts::has_shutters(&self.fronts, f.t) {
            out.push((-2.0, Box::new(Part::Shutters)));
        }
        out
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let own = f.fs[self.k].p;
        match payload.downcast_ref::<Part>() {
            Some(Part::Lying) => self.fronts.draw(p, own, f, fr, true),
            Some(Part::Standing) => self.fronts.draw(p, own, f, fr, false),
            Some(Part::Shutters) => fronts::draw_shutters(&self.fronts, f, fr),
            None => {}
        }
    }

    fn over_ring(&self, _p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if !f.in_fight {
            return;
        }
        let mut bits = Bits::default();
        self.fronts.bits(f.t, &mut bits);
        bits.draw(f, arr, depth);
        fronts::rings(arr, f, f.fs[self.k].p, &self.fronts, LIME);
    }
}
