//! SUB-CONTRABASS SAX's look. The ball is its model (the black-lacquer full-size horn with gold keys); its attacks
//! are drawn from the events of its brain (`bf_sim::brain::subsax`) by `lacquer.rs` (26 HERTZ, TIMBER and the
//! footfalls in liquid lacquer), `flood.rs` (13 METRES in lacquer), `record.rs` (WORLD RECORD: the sash and the
//! stomps), `attacks.rs` (the humming ropes) and `specials.rs` (164 YEARS), in the order set here; `finale.rs` is
//! the end of its fights (the victory stomp, its own confetti, and its K.O.: it melts into a pool of lacquer, it
//! does not shatter). On the VS card its panel is black lacquer and its name a bright white.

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

use super::attacks::hum_hit_ink;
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
pub(super) const BIG_STEP: f64 = 1.4;

impl Look for SubContrabassSaxLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::sub_contrabass_sax`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::sub_contrabass_sax(base);
    }

    /// Pitch black cannot be read on the HUD's dark plate: its name, HP bar and pips are a steel violet there.
    fn hud_colour(&self) -> Option<[f64; 3]> {
        Some(HUD)
    }

    /// On the bold VS card: its key cups and drips at the divider ([`crate::fighters::shared::panels::sub_contrabass_sax_deco`]).
    fn title_deco(
        &self,
        side: usize,
        _card: &bf_picture::title::layout::Layout,
    ) -> Option<(bf_picture::img::RgbF, Img<f64>)> {
        Some(crate::fighters::shared::panels::sub_contrabass_sax_deco(side))
    }

    /// On the VS card's black lacquer its name is as bright as the enemy's (ZC15): a white with lacquer's lilac.
    fn title_name_colour(&self) -> Option<[f64; 3]> {
        Some([238.0, 232.0, 255.0])
    }

    /// It does not shatter: it melts into a pool of its lacquer ([`super::finale`], ZC24).
    fn shatters(&self) -> bool {
        false
    }

    /// When it wins it rains its own black and gold confetti ([`super::finale`], ZC21).
    fn own_confetti(&self) -> bool {
        true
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

    /// The record breaker: the ball is drawn as big as it is. After the K.O. it stomps its laps or melts
    /// ([`super::finale`]).
    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, gl: f64) {
        if kk == self.k && phase == Phase::Fight {
            st.scale *= self.scale_at(p, t);
        }
        if kk == self.k && phase == Phase::Tail {
            self.finale_state(p, st, t, gl);
        }
    }

    /// Its HP number is not drawn while it lies melted.
    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        kk == self.k && self.finale_hides_hp(p, t)
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "timber" | "built" => Some(2.2),
            "fx_step" if e.f(6) > BIG_STEP => Some(0.7),
            "fx_step" => Some(0.25),
            "hit" if bf_picture::bold::how(e) == "rumble" => Some(0.35),
            _ => None,
        }
    }

    /// The floor under its moves, in this order: the scorch of a built horn, the blueprint paper of 164 YEARS, the
    /// heat of the ropes, the work light of 164 YEARS. (13 METRES, the record breaker's stomps and its standard
    /// attack's marks are on the canvas overlay, under the balls.)
    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko));
        for e in recent(p, k, t, BACK) {
            if e.kind == "built" {
                Self::built_canvas(ic, c, e, t - e.t);
            }
        }
        self.years_canvas(p, ic, c, t);
        self.hum_canvas(p, ic, c, t);
        self.years_light(p, ic, c, t);
    }

    /// Its attacks over the picture: 164 YEARS (its plan, then the horn in lengths), the record breaker's stomps,
    /// the hummed ropes' hits, 13 METRES's drops, the standard attack in lacquer (with the horn), the ropes, and the
    /// record breaker's sash.
    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        // the end of the fight: the victory stomp's drops, its confetti, its melt's splash
        self.finale_air(p, img, f);
        if !f.in_fight {
            return;
        }
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        self.years_plan(p, img, f, me);
        self.years_ink(p, img, f, drawn);
        self.stomp_air(p, img, cam, t);
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            if e.kind == "hum_hit" && age < 0.35 {
                hum_hit_ink(img, cam, e, age, foe, t);
            }
        }
        self.flood_air(p, img, f);
        self.lacquer_air(p, img, f, drawn);
        self.hum_now(p, img, cam, t);
        if let Some(d) = me {
            self.sash_ink(p, img, t, d);
        }
    }

    /// 13 METRES's lacquer ([`super::flood`]), the record breaker's stomps ([`super::record`]) and its standard
    /// attack's marks ([`super::lacquer`]) on the floor, under the balls.
    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if f.in_fight {
            self.flood_floor(p, f, arr);
            self.stomp_floor(p, f, arr);
            self.lacquer_floor(p, f, arr);
        }
        // the end of the fight: the victory stomp's prints, the pool it melts into
        self.finale_floor(p, f, arr);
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
