//! SUB-CONTRABASS SAX's look. The ball is its model (the black-lacquer full-size horn with gold keys); its attacks
//! are drawn from the events of its brain (`bf_sim::brain::subsax`) by `attacks.rs` (26 HERTZ, TIMBER, the
//! footfalls, the humming ropes) and `specials.rs` (13 METRES, WORLD RECORD, 164 YEARS), in the order set here. It
//! shatters into lacquered tube, gold keys and pads.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Phase, Pic};
use bf_picture::np;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::{R_BALL as R, to_world};

use super::attacks::{
    aim_ink, front_canvas, front_ink, hum_hit_ink, step_canvas, step_ink, timber_canvas, timber_land_ink,
    timber_live_ink,
};
use super::restyle;
use super::shared::{BACK, recent};

/// Its black lacquer.
pub(super) const LACQUER: V3 = [30.0, 27.0, 36.0];
/// Its gold keywork.
pub(super) const KEYS: V3 = [236.0, 190.0, 84.0];
/// The lighter tone of its black that the HUD writes it in.
const HUD: V3 = [132.0, 124.0, 158.0];
/// A pad's leather.
const PAD: V3 = [196.0, 160.0, 120.0];

/// SUB-CONTRABASS SAX's look.
#[derive(Clone, Debug, Default)]
pub struct SubContrabassSaxLook {
    /// Its side.
    pub(super) k: usize,
}

/// A footfall this far past its body is one of the record breaker's.
const BIG_STEP: f64 = 1.4;

impl Look for SubContrabassSaxLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::sub_contrabass_sax`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::sub_contrabass_sax(base);
    }

    /// Pitch black cannot be read on the HUD's dark plate: its name, HP bar and pips are a steel violet there.
    fn hud_colour(&self) -> Option<[f64; 3]> {
        Some(HUD)
    }

    /// Its shatter parts: lengths of lacquered tube, gold keys and pads.
    fn shards(&self) -> Vec<String> {
        [("tube", 6), ("key", 6), ("pad", 3)]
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

    /// The record breaker: the ball is drawn as big as it is.
    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if kk == self.k && phase == Phase::Fight {
            st.scale *= self.scale_at(p, t);
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "timber" | "built" => Some(2.2),
            "fx_step" if e.f(6) > BIG_STEP => Some(0.7),
            "fx_step" => Some(0.25),
            _ => None,
        }
    }

    /// The floor under its attacks, in this order: the scorch of a built horn, the blueprint paper of 164 YEARS,
    /// each attack's own marks, the lane TIMBER is about to fall in, the heat of the ropes, the lane's work light.
    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let me = c.fs[k].p;
        let beat = p.show.grid.beat;
        for e in recent(p, k, t, BACK) {
            if e.kind == "built" {
                Self::built_canvas(ic, c, e, t - e.t);
            }
        }
        self.years_canvas(p, ic, c, t);
        // (a try-out look draws these on the canvas overlay instead)
        let ro = restyle::on();
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_front" if !ro => front_canvas(ic, c, e, age),
                "timber" if !ro => timber_canvas(ic, c, e, age),
                "fx_step" if e.f(6) <= BIG_STEP => {
                    if !ro {
                        step_canvas(ic, c, e, age);
                    }
                }
                "fx_step" => self.stomp_canvas(ic, c, e, age),
                "far" => self.far_canvas(ic, c, e, age, me, beat),
                _ => {}
            }
        }
        if !ro {
            self.timber_lane(p, ic, c, t);
        }
        self.hum_canvas(p, ic, c, t);
        self.years_light(p, ic, c, t);
    }

    /// Its attacks over the picture: the bell's cone, 164 YEARS (its plan, then the horn in lengths), each
    /// attack's own marks, the falling horn, the ropes, and the tape measure.
    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if !f.in_fight {
            return;
        }
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        let (pos, th) = (f.fs[k].p, f.fs[k].th);
        let beat = p.show.grid.beat;
        let rad = R * self.scale_at(p, t);
        let mouth = [pos[0] + rad * dmath::cos(th), pos[1] + rad * dmath::sin(th)];
        let ro = restyle::on();
        for e in recent(p, k, t, BACK) {
            if e.kind == "fx_aim" && !ro {
                aim_ink(img, cam, e, t - e.t, mouth, th, beat);
            }
        }
        self.years_plan(p, img, f, me);
        self.years_ink(p, img, f, drawn);
        let mut record: Option<&Event> = None;
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_front" if !ro => front_ink(img, cam, e, age),
                "timber" if !ro => timber_land_ink(img, cam, e, age, drawn),
                "fx_step" if e.f(6) <= BIG_STEP => {
                    if !ro {
                        step_ink(img, cam, e, age, drawn);
                    }
                }
                "fx_step" => self.stomp_ink(img, cam, e, age, drawn),
                "hum_hit" if age < 0.35 => hum_hit_ink(img, cam, e, age, foe, t),
                "far" => self.far_ink(img, f, e, age, beat, drawn),
                "record" => record = Some(e),
                _ => {}
            }
        }
        if ro {
            self.restyle_air(p, img, f, drawn);
        } else if let Some(fl) = self.fall(p, t, pos, th) {
            timber_live_ink(img, cam, &fl, t);
        }
        self.hum_now(p, img, cam, t);
        if let (Some(e), Some(d)) = (record, me) {
            self.record_ink(p, img, e, t, d);
        }
    }

    /// A try-out look's marks on the floor, under the balls ([`super::restyle`]).
    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if restyle::on() && f.in_fight {
            self.restyle_floor(p, f, arr);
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
            "tube" => (0.16, 0.05, LACQUER),
            "key" => (0.07, 0.05, KEYS),
            _ => (0.06, 0.06, PAD),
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
