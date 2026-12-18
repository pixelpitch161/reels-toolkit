//! VOICE's look. The ball is its model (a stage mic standing in a pale rose ball); it hops from word to word, up in
//! an arc, stretched as it flies and squashed as it lands; `lab.rs` reads the hops and the lyrics off the fight's
//! events and draws the words on the floor. It shatters into bits of mesh grille, black handle and lit letters.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use std::sync::Arc;

use bf_picture::bold::HitSize;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{BallSprite, CanvasCtx, FrameCtx, Look, Payload, Phase};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::{R_BALL as R, to_world};

use super::lab::{Lab, Mics};

/// Its grille's silver, its handle's black, a lit letter's pink.
const GRILLE: V3 = [196.0, 198.0, 206.0];
const HANDLE: V3 = [36.0, 36.0, 42.0];
const LETTER: V3 = [255.0, 110.0, 200.0];

/// MIC DROP's mic as a painter item.
struct MicItem;

/// VOICE's look.
#[derive(Clone, Debug, Default)]
pub struct VoiceLook {
    /// Its side.
    pub(super) k: usize,
    /// The karaoke, read off the fight's events.
    pub(super) lab: Lab,
    /// MIC DROP's mic, drawn big, by size and roll.
    pub(super) mics: Mics,
}

impl Look for VoiceLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::voice`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::voice(base);
    }

    /// Its shatter parts: bits of mesh grille, of black handle, and letters.
    fn shards(&self) -> Vec<String> {
        [("grille", 6), ("handle", 4), ("letter", 5)]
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
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if kk != self.k {
            // the enemy, pushed up WORD STEPS' stair, stands on its blocks and is drawn over them
            if phase == Phase::Fight
                && t < p.t_ko
                && let Some(h) = self.lab.foe_lift(t)
            {
                st.lift = st.lift.max(h);
                if h > 0.02 {
                    st.air_bias = st.air_bias.max(0.6);
                }
            }
            return;
        }
        match phase {
            Phase::Rev => {
                // it bobs on the beat in its corner, as a singer waiting for the intro
                let b = p.show.grid.beat_pulse(t, 0.1, 0.12);
                st.sx = Some(1.0 + 0.05 * b);
                st.sy = Some(1.0 - 0.06 * b);
            }
            Phase::Fight => {
                if t < p.t_ko {
                    let (lift, sx, sy) = self.lab.lift(t);
                    st.lift = lift;
                    st.sx = Some(sx);
                    st.sy = Some(sy);
                    if lift > 0.02 {
                        // an airborne ball is drawn over what it hops past
                        st.air_bias = 0.6;
                        st.paint_h = Some(R);
                    }
                }
            }
            Phase::Tail => {}
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "vk_slam" => Some(if e.i(6) != 0 { 0.6 } else { 0.3 }),
            // MIC DROP's drop: the picture shakes hard (and on, in `shake_more`)
            "vq_drop" => Some(2.5),
            _ => None,
        }
    }

    /// MIC DROP: the picture keeps shaking while the floor does, less and less.
    fn shake_more(&self, _p: &PictureCtx, e: &Event) -> Vec<(f64, f64)> {
        if e.who() != Some(self.k) {
            return Vec::new();
        }
        self.lab.jolts(e)
    }

    /// MIC DROP rattles the ropes: hard at the drop, a little at each bounce.
    fn rope(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "vq_drop" => Some(1.2),
            "vq_bounce" => Some(0.45),
            "slam" => Some(0.9),
            "ability" => match e.fields.get(2) {
                Some(bf_core::event::Value::Str(s)) => self
                    .rope_kinds()
                    .iter()
                    .find(|(name, _)| *name == s.as_str())
                    .map(|&(_, k)| k),
                _ => None,
            },
            _ => None,
        }
    }

    /// While MIC DROP's mic is out, the ball is empty: no instrument in it.
    fn ball_sprite<'a>(
        &'a self,
        p: &'a PictureCtx,
        kk: usize,
        st: &BallState,
        t: f64,
        rp: f64,
        _yaw: f64,
    ) -> Option<BallSprite<'a>> {
        if kk != self.k || st.shattered || t >= p.t_ko || !self.lab.mic_out(t) {
            return None;
        }
        let r = np::clip((rp * self.sprite_k()).round(), 12.0, 30.0) as usize;
        Some(BallSprite {
            sprite: Arc::new(Img::new(2 * r + 7, 2 * r + 7, 4)),
            tint: None,
        })
    }

    /// A tick of a burning word does not pop.
    fn bold_hit_size(&self, _p: &PictureCtx, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        if e.kind == "hit" && e.s(7) == "burn" {
            None
        } else {
            Some(by_damage)
        }
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.in_fight {
            self.lab_canvas(p, ic, c);
        }
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if f.in_fight {
            self.lab_overlay(p, f, arr);
        }
    }

    /// MIC DROP's mic, out of the ball: sorted among the balls by depth, so it hangs over the enemy and lies
    /// beside it.
    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        match self.lab.mic_item(p, self.k, f) {
            Some(dz) if f.in_fight => vec![(dz, Box::new(MicItem))],
            _ => Vec::new(),
        }
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        if payload.downcast_ref::<MicItem>().is_some() {
            self.lab.draw_mic(p, self.k, &self.mics, f, fr);
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if f.in_fight {
            self.lab_over(p, f, fr, arr, depth);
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
            "grille" => (0.07, 0.07, GRILLE),
            "handle" => (0.12, 0.04, HANDLE),
            _ => (0.05, 0.05, LETTER),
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
