//! VIBRAPHONE's look: THE SANDMAN. A rose-gold ball with the vibraphone in it, two mallets over its back and a nightcap on one
//! of them. What each move draws is its own ([`Act`]: `road.rs`, `sheep.rs`, `plate.rs`, `dream.rs`), what it holds is in
//! `hands.rs`; here is who is in front of whom.

use std::f64;

use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::{Img, RgbF};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::ui::DrawLog;

use super::act::{Act, Ball, Poses, Scene};
use super::draw::ss;
use super::dream::Dream;
use super::finale;
use super::hands::Hands;
use super::plate::Plate;
use super::road::Road;
use super::sheep::Sheep;

/// What it hands the painter.
enum Item {
    /// Layer `.1` of its move `.0`.
    Act(usize, u32),
    /// What it holds, behind its ball and in front of it.
    Hands(bool),
}

/// VIBRAPHONE's look.
#[derive(Default)]
pub struct VibraphoneLook {
    /// Its side.
    k: usize,
    poses: Poses,
    road: Road,
    sheep: Sheep,
    plate: Plate,
    dream: Dream,
}

impl VibraphoneLook {
    /// Its four moves, in the order they lie on each other.
    fn all(&self) -> [&dyn Act; 4] {
        [&self.plate, &self.dream, &self.road, &self.sheep]
    }

    /// The moves that are on at `t`: from the bell until the hit that ends it, and then as long as each needs to clear away
    /// what it has in the ring ([`Act::lasts`]).
    fn acts(&self, p: &PictureCtx, t: f64) -> impl Iterator<Item = &dyn Act> {
        self.numbered(p, t).map(|(_, a)| a)
    }

    fn numbered(&self, p: &PictureCtx, t: f64) -> impl Iterator<Item = (usize, &dyn Act)> {
        let (from, hs) = (p.show.grid.t_fight, p.t_hs);
        self.all()
            .into_iter()
            .enumerate()
            .filter(move |(_, a)| t >= from && t < hs + a.lasts())
    }

    /// The clock of its moves: it stands still while the picture is frozen on the K.O.
    fn clock(p: &PictureCtx, t: f64) -> f64 {
        p.fx_clock(t)
    }

    fn scene<'a>(&self, p: &'a PictureCtx, f: &'a FrameCtx<'a>) -> Scene<'a> {
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        Scene {
            p,
            f,
            k: self.k,
            t: Self::clock(p, f.t),
            beat: p.show.grid.beat,
            me: me.p,
            foe: foe.p,
            me_z: me.lift,
            foe_z: foe.lift,
            pose: self.poses.at(f.t.min(p.t_ko)),
        }
    }

    /// How ball `kk` is drawn at `t`.
    fn ball_at(&self, p: &PictureCtx, kk: usize, t: f64) -> Ball {
        let own = kk == self.k;
        let pose = self.poses.at(t);
        self.all()
            .iter()
            .find_map(|a| a.ball(p, t, own, &pose))
            .unwrap_or_else(|| Ball::up(if own { pose.me_z } else { pose.foe_z }))
    }

    /// How deep ball `kk` is painted.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0] - st.air_bias
    }
}

impl Look for VibraphoneLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::vibraphone`]).
    fn title_pattern(&self, base: &mut RgbF) {
        crate::fighters::shared::panels::vibraphone(base);
    }

    /// Its shatter parts: bars, tubes, yarn heads, sticks, the cap.
    fn shards(&self) -> Vec<String> {
        finale::PARTS
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn shards_behind(&self) -> bool {
        true
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        *self = VibraphoneLook {
            k,
            ..VibraphoneLook::default()
        };
        let acts: [&mut dyn Act; 4] = [&mut self.plate, &mut self.dream, &mut self.road, &mut self.sheep];
        for a in acts {
            for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
                a.read(e);
            }
            a.finish(p, k);
        }
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            self.poses.read(e);
        }
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase == Phase::Tail && kk == p.win && t < p.t_hs + 0.5 {
            // whoever won was in the air: it comes down, it does not drop out of the picture
            let b = self.ball_at(p, kk, p.t_ko);
            let left = 1.0 - ss(p.t_hs, p.t_hs + 0.5, t);
            st.lift = st.lift.max(b.lift * left);
            st.sx = Some(1.0 + (b.sx - 1.0) * left);
            st.sy = Some(1.0 + (b.sy - 1.0) * left);
            if kk == self.k && b.near > 0.0 {
                st.paint_h = Some(R);
            }
            return;
        }
        if phase != Phase::Fight {
            return;
        }
        // (the K.O.'s freeze holds the last moment)
        let b = self.ball_at(p, kk, t.min(p.t_ko));
        if b.hidden {
            st.vis = false;
            return;
        }
        if b == Ball::up(0.0) {
            return;
        }
        st.lift = st.lift.max(b.lift);
        if (b.sx, b.sy) != (1.0, 1.0) {
            st.sx = Some(b.sx);
            st.sy = Some(b.sy);
        }
        st.scale *= b.scale;
        st.air_bias = st.air_bias.max(b.near);
        if kk == self.k && b.near > 0.0 {
            st.paint_h = Some(R);
        }
    }

    /// Who flies turns over.
    fn ball(&self, p: &PictureCtx, kk: usize, _st: &BallState, t: f64, glass: [f64; 3], roll: f64) -> ([f64; 3], f64) {
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return (glass, roll);
        }
        (glass, roll + self.ball_at(p, kk, t.min(p.t_ko)).turn)
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        self.all().iter().find_map(|a| a.shake(e))
    }

    fn rope(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.kind == "slam" {
            return Some(0.9);
        }
        if e.who() != Some(self.k) {
            return None;
        }
        self.all().iter().find_map(|a| a.rope(e))
    }

    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        for a in self.acts(p, t) {
            a.rope_give(p, s, y, Self::clock(p, t), u, disp);
        }
    }

    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        self.acts(p, t).any(|a| a.hides_hp(Self::clock(p, t), kk == self.k))
            || kk == self.k && finale::hides_hp(p, self.k, t)
    }

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let now = CanvasCtx {
            t: Self::clock(p, c.t),
            ..*c
        };
        for a in self.acts(p, c.t) {
            a.paint(p, self.k, col, ic, &now);
        }
        finale::paint(p, self.k, col, c);
    }

    fn canvas_hidden(&self, p: &PictureCtx, c: &CanvasCtx<'_>) -> bool {
        self.acts(p, c.t).any(|a| a.hides_floor(Self::clock(p, c.t)))
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut items: Vec<(f64, Payload)> = Vec::new();
        let s = self.scene(p, f);
        // (the painter keeps the order of what lies equally deep)
        for (i, a) in self.numbered(p, f.t) {
            for (d, layer) in a.layers(&s) {
                items.push((d, Box::new(Item::Act(i, layer))));
            }
        }
        if f.fs[self.k].vis {
            let d = Self::depth(f.cam, &f.fs[self.k]);
            items.push((d + 0.02, Box::new(Item::Hands(false))));
            items.push((d - 0.02, Box::new(Item::Hands(true))));
        }
        items
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let s = self.scene(p, f);
        let mut arr = fr.array();
        match *item {
            Item::Act(i, layer) => self.all()[i].draw(&s, layer, &mut arr),
            Item::Hands(front) => self
                .acts(p, f.t)
                .find_map(|a| a.hands(&s))
                .unwrap_or_else(|| Hands::stroll(&s))
                .draw(&s, &mut arr, front),
        }
        // (`Frame::set_array` without its way through `f64`: there are up to a dozen of these a frame)
        for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
            *b = *a as u8;
        }
    }

    /// The end, over the finished ring, and what must shine through the low-health light.
    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.t < p.show.grid.t_fight {
            return;
        }
        let draw = |arr: &mut Img<f32>| {
            let s = self.scene(p, f);
            for a in self.acts(p, f.t) {
                a.after(&s, arr, drawn);
            }
            if p.t_ko.is_finite() && f.t >= p.t_hs {
                finale::draw(&s, arr, drawn);
            }
        };
        match img {
            Pic::F32(arr) => draw(arr),
            Pic::F64(pic) => {
                // (the kit draws on the ring's own kind of picture)
                let mut arr = Img::<f32>::new(pic.w, pic.h, pic.c);
                for (a, b) in arr.data.iter_mut().zip(&pic.data) {
                    *a = *b as f32;
                }
                let was = arr.clone();
                draw(&mut arr);
                for ((a, w), b) in arr.data.iter().zip(&was.data).zip(&mut pic.data) {
                    if a != w {
                        *b = f64::from(*a);
                    }
                }
            }
        }
    }

    /// What sits on a ball or has it in its teeth: over its health ring, which is drawn after everything else.
    fn after_post(
        &self,
        p: &PictureCtx,
        img: &mut Img<u8>,
        _log: &mut DrawLog,
        f: &FrameCtx<'_>,
        _drawn: &[DrawnBall],
    ) {
        let t = Self::clock(p, f.t);
        if !self.acts(p, f.t).any(|a| a.tops(t)) {
            return;
        }
        let mut arr = Img::<f32>::new(img.w, img.h, img.c);
        for (a, b) in arr.data.iter_mut().zip(&img.data) {
            *a = f32::from(*b);
        }
        let s = self.scene(p, f);
        for a in self.acts(p, f.t).filter(|a| a.tops(t)) {
            a.top(&s, &mut arr);
        }
        for (a, b) in arr.data.iter().zip(&mut img.data) {
            // (a cast stops at 0 and 255 by itself)
            *b = (a + 0.5) as u8;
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
}
