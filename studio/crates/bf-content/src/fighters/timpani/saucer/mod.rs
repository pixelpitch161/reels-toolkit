//! TIMPANI's second form on the picture: THE FLYING SAUCER (`bf_sim::brain::timpani`). The fighter's own glass ball is
//! the dome of a flying kettledrum; its mallets are the antennae; it has come for a cow. `kit.rs` is what everything is
//! drawn with, `craft.rs` the saucer, `cow.rs` the cow, `flight.rs` the standard attack, and one file each the specials
//! (`holy.rs`, `crop.rs`, `mother.rs`) and how a fight ends (`finish.rs`). Everything is whole pixels in flat steps with
//! one ink outline.

use std::any::Any;

use bf_core::event::Event;
use bf_picture::bold::HitSize;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

pub mod beats;
mod cow;
mod craft;
mod crop;
mod finish;
mod flight;
mod holy;
mod kit;
mod mother;
pub(super) mod panel;
mod scene;
mod track;

use flight::Craft;
use kit::{Layer, Sheet, dither};
use scene::Scene;
use track::Track;

/// The second form's look.
#[derive(Clone, Debug, Default)]
pub struct Saucer {
    k: usize,
    tr: Track,
    /// The track with nothing on it but the pose the video starts with: for its last second.
    start: Track,
}

/// How high it must be to be drawn over the front ropes.
const OVER: f64 = 1.5;

impl Saucer {
    /// The look, when fighter `k` fights in the second form (and the picture has the bold effects).
    pub(super) fn of(p: &PictureCtx, k: usize) -> Option<Saucer> {
        let tr = Track::read(p, k);
        let start = Track {
            poses: tr.poses.first().copied().into_iter().collect(),
            ..Track::default()
        };
        (!tr.poses.is_empty()).then_some(Saucer { k, tr, start })
    }

    fn scene<'a>(
        &'a self,
        p: &'a PictureCtx,
        cam: &'a Cam,
        t: f64,
        me: &'a BallState,
        foe: &'a BallState,
    ) -> Scene<'a> {
        let home = t >= p.show.grid.t_glide - 0.12;
        let tr = if home { &self.start } else { &self.tr };
        let pose = tr.pose(t.min(p.t_ko));
        Scene {
            p,
            k: self.k,
            tr,
            cam,
            t,
            me,
            foe,
            pose: if home {
                finish::start_pose(p, self.k, me, pose, t)
            } else {
                pose
            },
        }
    }

    fn frame<'a>(&'a self, p: &'a PictureCtx, f: &'a FrameCtx<'_>) -> Scene<'a> {
        self.scene(p, f.cam, f.t, &f.fs[self.k], &f.fs[1 - self.k])
    }

    /// The saucer of this frame, worked out once.
    fn craft<'a>(&self, s: &Scene, f: &'a FrameCtx<'_>) -> Option<&'a Craft> {
        let slot: &Box<dyn Any + Send + Sync> = f.memo[self.k]
            .get_or_init(|| Box::new((s.me.vis && s.me.scale > 0.2 && !s.me.shattered).then(|| flight::craft(s))));
        slot.downcast_ref::<Option<Craft>>().and_then(Option::as_ref)
    }

    /// Whether the enemy is drawn over the front ropes, with the saucer: on its way into the hatch and out of it.
    fn foe_late(&self, t: f64, foe: &BallState) -> bool {
        foe.lift > OVER && self.tr.holy(t).is_some_and(|(_, u)| u < beats::holy::OUT)
            || self.tr.mother(t).is_some_and(|(_, u)| mother::late(u))
    }

    /// Whether ball `kk` shows no number now: the saucer's dome is behind its own hull, or the saucer sits on the enemy.
    pub(super) fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        kk == self.k
            && (self.tr.holy(t).is_some_and(|(_, u)| holy::reared(u) > 0.35)
                || self.tr.mother(t).is_some_and(|(_, u)| mother::out(u)))
            && t < p.t_hs
            || kk == self.k && finish::faces(p, self.k, t)
            || kk != self.k && t < p.t_hs && self.tr.crop(t).is_some_and(|(q, u)| crop::sits(q, u))
    }

    /// Whether a splinter of the loser's is behind the saucer.
    pub(super) fn hides_shard(&self, p: &PictureCtx, cam: &Cam, at: V3, t: f64) -> bool {
        p.win == self.k && {
            let (c, r, _) = kit::ball_at(cam, &p.fighter(self.k, t));
            finish::covers(p, t, (c, r), cam.wp(&[at])[0])
        }
    }

    fn own(&self, e: &Event) -> bool {
        e.who() == Some(self.k)
    }

    // ---------------------------------------------------------------- the balls

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase) {
        let own = kk == self.k;
        if matches!(phase, Phase::Tail) {
            finish::shape(p, &self.tr, own, self.k, st, t);
        } else {
            flight::shape(&self.tr, own, st, t.min(p.t_ko));
        }
    }

    pub(super) fn ball_late(&self, _p: &PictureCtx, kk: usize, f: &FrameCtx<'_>, st: &BallState) -> bool {
        if kk == self.k {
            st.lift > OVER
        } else {
            self.foe_late(f.t, st)
        }
    }

    // ---------------------------------------------------------------- the hits

    pub(super) fn hit_name(&self, e: &Event) -> Option<&'static str> {
        let _ = e;
        None
    }

    pub(super) fn bold_hit_size(&self, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        if e.kind == "hit" && self.own(e) && matches!(e.s(7), "reap" | "bulge") {
            return None;
        }
        Some(by_damage)
    }

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        if !self.own(e) {
            return None;
        }
        match e.kind.as_str() {
            "tk_bom" => Some(if e.i(6) != 0 { 1.5 } else { 0.5 }),
            "tk_ram" if e.i(7) != 0 => Some(0.7),
            "tk_thud" => Some(0.5),
            "tk_skid" => Some(0.8),
            "tkb_bulge" => Some(0.4),
            "tkb_out" => Some(1.1),
            "tkb_slam" => Some(if e.i(7) != 0 { 2.0 } else { 1.2 }),
            "tkc_stamp" => Some(1.8),
            "tkc_slam" | "tkc_park" => Some(2.1),
            "tkd_tip" => Some(1.0),
            "tkd_stroke" => Some(1.7),
            "tkd_rip" => Some(1.2),
            "tkd_crash" => Some(3.0),
            _ => None,
        }
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        if !self.own(e) {
            return None;
        }
        match e.kind.as_str() {
            "tk_bom" if e.i(5) == 1 => Some(1.2),
            "tkb_slam" => Some(1.3),
            "tkc_slam" => Some(1.3),
            "tkd_crash" => Some(1.0),
            _ => None,
        }
    }

    // ---------------------------------------------------------------- the ring

    pub(super) fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let s = self.frame(p, f);
        if f.t < p.show.grid.t_glide - 0.12 {
            crop::floor(&s, arr);
            mother::floor(&s, arr);
            flight::floor(&s, arr);
        }
    }

    pub(super) fn items_ball(&self, p: &PictureCtx, f: &FrameCtx<'_>, _st: &BallState) -> Vec<(f64, Payload)> {
        let s = self.frame(p, f);
        let mut out: Vec<Layer> = Vec::new();
        if let Some(c) = self.craft(&s, f) {
            let z = s.mine().z;
            let mut sh = Sheet::new();
            c.back(&mut sh);
            out.push(Layer::new(z + 0.02, sh));
            let mut sh = Sheet::new();
            c.front(&mut sh);
            crop::sticks(&s, c, &mut sh);
            out.push(Layer::new(z - 0.02, sh));
        }
        if f.t < p.t_hs {
            if self.foe_late(f.t, s.foe) {
                holy::layers(&s, &mut out);
            }
            mother::layers(&s, &mut out);
        } else if s.ended()
            && p.win == self.k
            && let Some(c) = self.craft(&s, f)
        {
            finish::win_layers(&s, c, &mut out);
        }
        lay_up(out)
    }

    pub(super) fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let s = self.frame(p, f);
        let mut out: Vec<Layer> = Vec::new();
        if !s.ended() {
            if let Some(c) = self.craft(&s, f) {
                flight::layers(&s, c, &mut out);
            }
            flight::cow(&s, &mut out);
        } else if p.win != self.k {
            finish::loss_layers(&s, &mut out);
        }
        holy::halves(&s, &mut out);
        if f.t < p.t_hs && !self.foe_late(f.t, s.foe) {
            holy::layers(&s, &mut out);
        }
        lay_up(out)
    }

    pub(super) fn draw_item(&self, fr: &mut Frame, payload: &Payload) {
        if let Some(l) = payload.downcast_ref::<Layer>() {
            let mut arr = fr.array();
            l.sheet.lay(&mut arr, |x, y| dither(x, y, l.solid));
            fr.set_array(&arr, None);
        }
    }

    pub(super) fn after_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {
        let s = self.frame(p, f);
        if s.goes() {
            let mut sh = Sheet::new();
            flight::marks(&s, &mut sh);
            sh.lay_bytes(img, |_, _| true);
        }
    }
}

/// Layers as the painter takes them (an empty one is left out).
fn lay_up(out: Vec<Layer>) -> Vec<(f64, Payload)> {
    out.into_iter()
        .filter(|l| !l.sheet.empty())
        .map(|l| (l.z, Box::new(l) as Payload))
        .collect()
}
