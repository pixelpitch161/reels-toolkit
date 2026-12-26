//! CONTRA-ALTO CLARINET's look: a pale pink ball with the folded silver clarinet in it, and the desk it fights with.
//! What each move draws is in `clips.rs`, `stamp.rs`, `meeting.rs` and `shredder.rs`; here is who is in front of whom:
//! what lies on the floor first, then the balls with the clip the fighter carries and the one that bites the enemy,
//! then the stars and the words.

use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::{Img, RgbF};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::title::layout::Layout;

use super::clips::{Clips, Loose};
use super::draw::{Clip, W2, dist, lay_back, px, spat};
use super::finale;
use super::meeting;
use super::shredder::{self, Ball};
use super::stamp::{self, Under};

/// How much nearer than it is a ball that flies over the other is drawn.
const OVERHEAD: f64 = 3.0;

/// What it hands the painter.
enum Item {
    /// Everything on the floor, under both balls.
    Floor,
    /// The clips on it when the fight is over.
    Left,
    /// The chain when the fight is over: its clips ping off.
    Burst,
    /// The magnet over the rope.
    Magnet,
    /// The clip at its front.
    Loaded,
    /// The clip on the enemy's rim, and what sticks to its glass.
    Bite,
    /// TAKE A NUMBER's stamp.
    Stamp,
    /// The stars and words, over both.
    Over,
}

/// CONTRA-ALTO CLARINET's look.
#[derive(Clone, Debug, Default)]
pub struct ContraAltoLook {
    /// Its side.
    pub(super) k: usize,
    pub(super) clips: Clips,
    pub(super) stamps: Vec<stamp::Run>,
    pub(super) meetings: Vec<meeting::Run>,
    pub(super) shreds: Vec<shredder::Run>,
}

/// How far across the picture (not into it) a way on the floor goes, 0 to 1.
fn across(w: W2) -> f64 {
    ((w[0] - w[1]) * std::f64::consts::FRAC_1_SQRT_2).abs().min(1.0)
}

impl ContraAltoLook {
    /// The enemy at `t`, while the chain or the magnet has it: its lift, width, height and turn.
    fn foe(&self, t: f64) -> Option<(f64, f64, f64, f64)> {
        meeting::foe(&self.meetings, t, across).or_else(|| self.clips.foe(t, across))
    }

    /// Whether its moves are on at `t`: from the bell until the last thing the K.O. stopped has left.
    fn plays(p: &PictureCtx, t: f64) -> bool {
        t >= p.show.grid.t_fight && t < p.t_hs + 1.0
    }

    /// Whether the stamp's block hides ball `kk`, its ring and its number.
    fn blocked(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        let at = |k: usize| p.run.p(p.sim_i(t), k);
        stamp::hides(&self.stamps, t, at(kk), at(1 - self.k))
    }

    /// The clip at its front.
    fn loaded(&self, f: &FrameCtx<'_>) -> Option<(W2, Clip)> {
        let turned = meeting::carried(&self.meetings, f.t, f.fs[self.k].p);
        self.clips.loaded(f, self.k, turned)
    }

    /// How deep ball `kk` is painted.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0] - st.air_bias
    }
}

impl Look for ContraAltoLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::contra_alto_clarinet`]).
    fn title_pattern(&self, base: &mut RgbF) {
        crate::fighters::shared::panels::contra_alto_clarinet(base);
    }

    /// On the bold VS card: a note clipped to its panel, with the name players give it.
    fn title_deco(&self, side: usize, _card: &Layout) -> Option<(RgbF, Img<f64>)> {
        Some(finale::aka(side))
    }

    /// Its shatter parts: lengths of silver tube, bent paperclips, keys.
    fn shards(&self) -> Vec<String> {
        finale::PARTS
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.clips = Clips::default();
        self.stamps.clear();
        self.meetings.clear();
        self.shreds.clear();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            self.clips.read(e);
            stamp::read(&mut self.stamps, e);
            meeting::read(&mut self.meetings, e);
            shredder::read(&mut self.shreds, e);
        }
        stamp::finish(&mut self.stamps, p, k);
        meeting::finish(&mut self.meetings, p.t_ko, p.t_hs);
        shredder::finish(&mut self.shreds, p.t_ko, p.t_hs);
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase != Phase::Fight || t >= p.t_ko {
            return;
        }
        let ball = if kk == self.k {
            shredder::own(&self.shreds, t)
        } else {
            shredder::foe(&self.shreds, t)
        };
        match ball {
            Some(Ball::Gone) => {
                st.vis = false;
                return;
            }
            Some(Ball::Moved(lift, sx, sy)) => {
                st.lift = lift;
                st.sx = Some(sx);
                st.sy = Some(sy);
                if lift > 0.3 {
                    st.air_bias = st.air_bias.max(0.6);
                }
                return;
            }
            None => {}
        }
        if self.blocked(p, kk, t) {
            // (a ball under 0.95 of its size has no health ring round it)
            st.scale = st.scale.min(0.94);
        }
        if kk != self.k {
            match stamp::foe(&self.stamps, t) {
                Some(Under::Hidden) => st.vis = false,
                Some(Under::Flat(sx, sy, flat)) => {
                    st.sx = Some(sx);
                    st.sy = Some(sy);
                    if flat {
                        st.scale = st.scale.min(0.94);
                    }
                }
                None => {}
            }
            if let Some((lift, sx, sy, _)) = self.foe(t) {
                st.lift = st.lift.max(lift);
                st.sx = Some(sx);
                st.sy = Some(sy);
                if self.clips.foe_flies(t) {
                    st.air_bias = st.air_bias.max(OVERHEAD);
                }
            }
            return;
        }
        let (lift, sx, sy) = meeting::own(&self.meetings, t).unwrap_or_else(|| self.clips.own(t));
        st.lift = lift;
        st.sx = Some(sx);
        st.sy = Some(sy);
        if lift > 0.02 {
            st.air_bias = 0.6;
            st.paint_h = Some(R);
        }
    }

    /// The yanked enemy goes head over heels.
    fn ball(&self, p: &PictureCtx, kk: usize, _st: &BallState, t: f64, glass: [f64; 3], roll: f64) -> ([f64; 3], f64) {
        if kk != self.k
            && t < p.t_ko
            && let Some((.., turn)) = self.foe(t)
        {
            return (glass, roll + turn);
        }
        (glass, roll)
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "ca_stomp" => Some(0.5),
            "ca_yank" => Some(0.8),
            "ca_land" => Some(if e.i(5) >= 4 { 2.2 } else { 1.6 }),
            "cs_stamp" => Some(if e.i(3) == 2 { 2.6 } else { 1.3 }),
            "cm_box" => Some(0.6),
            "cm_clang" => Some(if e.i(7) != 0 { 2.4 } else { 1.0 }),
            "cm_clonk" => Some(1.0),
            "cp_in" => Some(0.9),
            "cp_strip" => Some(0.5),
            "cp_jam" => Some(1.9),
            "cp_cough" => Some(1.0),
            "cp_slap" => Some(2.4),
            _ => None,
        }
    }

    /// The stamp shakes the ropes too.
    fn rope(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "cs_stamp" if e.who() == Some(self.k) => Some(if e.i(3) == 2 { 1.2 } else { 0.5 }),
            "cm_clang" if e.who() == Some(self.k) => Some(1.2),
            "cm_clonk" if e.who() == Some(self.k) => Some(0.6),
            "cp_jam" | "cp_slap" if e.who() == Some(self.k) => Some(1.0),
            "slam" => Some(0.9),
            _ => None,
        }
    }

    /// The ruled sheet over the canvas.
    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        if Self::plays(p, c.t) {
            shredder::paint(&self.shreds, col, ic, c);
        }
    }

    /// The shredder's paper covers the whole floor.
    fn canvas_hidden(&self, p: &PictureCtx, c: &CanvasCtx<'_>) -> bool {
        Self::plays(p, c.t) && shredder::covers(&self.shreds, c.t)
    }

    /// The enemy that came out of the shredder is in strips.
    fn ball_after_sprite(
        &self,
        p: &PictureCtx,
        kk: usize,
        st: &BallState,
        t: f64,
        arr: &mut Img<f32>,
        s: (f64, f64),
        rp: f64,
    ) {
        if kk != self.k
            && !st.shattered
            && t < p.t_ko
            && let Some((off, wrong)) = shredder::striped(&self.shreds, t)
        {
            shredder::slice(arr, s, rp, &off, wrong);
        }
    }

    /// While the stamp stands on the enemy, or it lies flat, its number is not drawn; nor is a ball's behind the block.
    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        let under = stamp::foe(&self.stamps, t);
        kk != self.k && matches!(under, Some(Under::Hidden | Under::Flat(_, _, true))) || self.blocked(p, kk, t)
    }

    /// Once its gold frame hangs round it, the loser's splinters do not lie on its portrait.
    fn hides_shard(&self, p: &PictureCtx, cam: &Cam, at: V3, t: f64) -> bool {
        p.win == self.k && finale::on_portrait(p, cam, self.k, at, t)
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut items: Vec<(f64, Payload)> = Vec::new();
        if Self::plays(p, f.t) {
            if meeting::shows(&self.meetings, f.t) {
                items.push((f64::MAX / 2.0, Box::new(Item::Magnet)));
            }
            if let Some(d) = stamp::item(&self.stamps, f, self.k) {
                items.push((d, Box::new(Item::Stamp)));
            }
        }
        if !f.in_fight {
            // the clips of the floor stay there until the ring is swept, and the chain bursts
            if f.t >= p.t_hs && f.t < finale::swept(p) {
                items.push((f64::MAX, Box::new(Item::Left)));
                items.push((f64::MIN, Box::new(Item::Burst)));
            }
            return items;
        }
        items.push((f64::MAX, Box::new(Item::Floor)));
        if f.t < p.t_ko {
            if let Some((at, _)) = self.loaded(f) {
                items.push((f.cam.depth(&[to_world(at[0], at[1], 0.4)])[0], Box::new(Item::Loaded)));
            }
            items.push((Self::depth(f.cam, &f.fs[1 - self.k]) - 0.01, Box::new(Item::Bite)));
        }
        items.push((f64::MIN, Box::new(Item::Over)));
        items
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, _depth: &mut Img<f32>) {
        if Self::plays(p, f.t) {
            shredder::machine(&self.shreds, p, arr, f, fr, self.k);
            shredder::over(&self.shreds, arr, f);
            self.clips
                .words(arr, f, |k, t| px(f.cam, p.run.p(p.sim_i(t.min(p.t_ko)), k), R));
            meeting::words(&self.meetings, arr, f, self.k);
        }
    }

    /// The end, over the finished ring: its gold frame if it won, its pink slip if it lost.
    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.t < p.t_hs || !p.t_ko.is_finite() {
            return;
        }
        let me = drawn.iter().find(|d| d.k == self.k).map(|d| (d.s, d.rp));
        let end = |arr: &mut Img<f32>| {
            if p.win == self.k {
                finale::award(p, arr, f, self.k, me);
            } else {
                finale::draw_slip(p, arr, f, self.k);
            }
        };
        match img {
            Pic::F32(arr) => end(arr),
            Pic::F64(pic) => {
                // (the kit draws on the ring's own kind of picture)
                let mut arr = Img::<f32>::new(pic.w, pic.h, pic.c);
                for (a, b) in arr.data.iter_mut().zip(&pic.data) {
                    *a = *b as f32;
                }
                end(&mut arr);
                for (a, b) in arr.data.iter().zip(&mut pic.data) {
                    *b = f64::from(*a);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)] // the ring's signature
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
        finale::part(arr, cam, kind, pos, rot, size);
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let mut arr = fr.array();
        let rides = |l: &Loose| shredder::rides(&self.shreds, l, f.t);
        match item {
            Item::Floor => {
                // the shredder's paper covers what was stamped before
                let paper = shredder::corners(&self.shreds, f).map(|q| (q, arr.clone()));
                stamp::floor(&self.stamps, &mut arr, f, self.k);
                if let Some((q, was)) = &paper {
                    stamp::paper(&self.stamps, &mut arr, f);
                    lay_back(&mut arr, was, q);
                }
                meeting::floor(&self.meetings, &mut arr, f, self.k);
                self.clips.floor(&mut arr, f, self.k, rides);
                if paper.is_none() {
                    stamp::paper(&self.stamps, &mut arr, f);
                }
            }
            Item::Left => {
                stamp::floor(&self.stamps, &mut arr, f, self.k);
                let a = ((finale::swept(p) - f.t) / 0.5).clamp(0.0, 1.0);
                self.clips.left(&mut arr, f, rides, a);
            }
            Item::Burst => {
                for (i, (q, red)) in self.clips.torn(p.t_ko).into_iter().enumerate() {
                    spat(
                        &mut arr,
                        px(f.cam, q, 0.3),
                        f.t - p.t_hs - 0.03 * i as f64,
                        60 + i as u64,
                        red,
                    );
                }
            }
            Item::Magnet => meeting::magnet(&self.meetings, &mut arr, f, &self.clips),
            Item::Loaded => {
                if let Some((at, clip)) = self.loaded(f) {
                    let drop = dist(px(f.cam, at, 0.0), clip.c);
                    clip.shadow(&mut arr, drop.max(3.0));
                    clip.draw(&mut arr);
                }
            }
            Item::Bite => {
                stamp::on_ball(&self.stamps, &mut arr, f, self.k);
                if f.fs[1 - self.k].vis {
                    self.clips.bite(&mut arr, f, self.k);
                }
            }
            Item::Stamp => stamp::draw(&self.stamps, &mut arr, f, self.k),
            Item::Over => {
                stamp::over(&self.stamps, &mut arr, f);
                self.clips.over_all(&mut arr, f, self.k);
                meeting::over(&self.meetings, &mut arr, f, self.k, &self.clips);
                shredder::spits(&self.shreds, &mut arr, f, &self.clips);
            }
        }
        fr.set_array(&arr, None);
    }
}
