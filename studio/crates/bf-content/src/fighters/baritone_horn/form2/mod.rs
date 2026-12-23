//! The Baritone Horn's second form in the picture: THE TOREADOR (design
//! `docs/studio/2026-12-23-baritone-horn-rework-design.md`). The bold look only, drawn from the `bh_*`, `bhp_*`, `bhl_*` and
//! `bhr_*` events alone. What each move draws is its own ([`Act`]: `ole.rs`, `fence.rs`, `bull.rs`, `rose.rs`), what everybody wears
//! is in `wear.rs`; here is who is in front of whom.

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::ui::DrawLog;

mod act;
mod bull;
mod draw;
mod fence;
mod finale;
mod ole;
mod rose;
mod wear;

use act::{Act, Ball, Poses, Scene};
use bull::Love;
use draw::{RING, ss};
use fence::Fence;
use ole::Ole;
use rose::Rose;
use wear::{Costume, Dress};

/// What it hands the painter.
enum Item {
    /// Layer `.1` of its move `.0`.
    Act(usize, u32),
    /// What ball `.0` wears, behind it and in front of it.
    Wear(usize, bool),
}

/// The second form's look.
#[derive(Default)]
pub(super) struct Form2 {
    /// Whether this fight has it.
    pub(super) on: bool,
    /// Its side.
    k: usize,
    poses: Poses,
    ole: Ole,
    fence: Fence,
    love: Love,
    rose: Rose,
}

impl Form2 {
    /// Its four moves, in the order they lie on each other.
    fn all(&self) -> [&dyn Act; 4] {
        [&self.rose, &self.ole, &self.fence, &self.love]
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

    /// What the enemy wears at the scene's moment: its ladder's costume, as the move that has it says.
    fn costume(&self, s: &Scene<'_>) -> Costume {
        let base = self.ole.wears(s);
        self.acts(s.p, s.f.t)
            .find_map(|a| a.costume(s, &base))
            .unwrap_or(base)
    }

    /// Draws what ball `kk` wears, behind it or in front of it.
    fn wear(&self, s: &Scene<'_>, kk: usize, front: bool, arr: &mut Img<f32>) {
        let st = &s.f.fs[kk];
        let own = kk == self.k;
        let (c, at) = if own { (s.me_px(), s.me) } else { (s.foe_px(), s.foe) };
        let r = (s.ball_r(at) + RING * 0.5) * st.scale;
        let k = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        if own {
            let d = self
                .acts(s.p, s.f.t)
                .find_map(|a| a.dress(s))
                .unwrap_or_else(Dress::default);
            d.draw(arr, c, r, k, front);
        } else {
            self.costume(s).draw(arr, c, r, k, front);
        }
    }

    /// How deep ball `kk` is painted.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0] - st.air_bias
    }
}

impl Look for Form2 {
    fn setup(&mut self, p: &PictureCtx, k: usize) {
        *self = Form2 {
            k,
            ..Form2::default()
        };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            self.poses.read(e);
        }
        self.on = p.bold && self.poses.any();
        if !self.on {
            return;
        }
        let acts: [&mut dyn Act; 4] = [&mut self.rose, &mut self.ole, &mut self.fence, &mut self.love];
        for a in acts {
            for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
                a.read(e);
            }
            a.finish(p, k);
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
        for kk in [self.k, 1 - self.k] {
            if f.fs[kk].vis {
                let d = Self::depth(f.cam, &f.fs[kk]);
                items.push((d + 0.02, Box::new(Item::Wear(kk, false))));
                items.push((d - 0.02, Box::new(Item::Wear(kk, true))));
            }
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
            Item::Wear(kk, front) => self.wear(&s, kk, front, &mut arr),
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

    /// Where what is worn, or a cape, stands in front of a health ring (the rings are drawn after everything else).
    fn before_rings(&self, _p: &PictureCtx, _f: &FrameCtx<'_>, _depth: &Img<f32>) -> Vec<usize> {
        Vec::new()
    }
}
