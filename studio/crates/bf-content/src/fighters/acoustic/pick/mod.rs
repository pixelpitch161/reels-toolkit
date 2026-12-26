//! The ACOUSTIC's second form on the picture: WHERE'S MY PICK? He breaks every guitar he owns over the enemy looking for his pick, and it is on
//! his head. What each move draws is its own ([`act::Act`]: `smash.rs`, `tuning.rs`, `grip.rs`, `lost.rs`), he himself is `man.rs`, his guitars
//! `guitar.rs`, the pencils `kit.rs`; here is who is in front of whom.
//!
//! `../look.rs` hands every hook over to this one in a fight of the second form (one whose recording has his `ag_pose`).

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

mod act;
/// (the Vibraphone's pencils: lines, ovals, stars, springs)
#[path = "../../vibraphone/draw.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod draw;
mod end;
mod grip;
mod guitar;
mod kit;
mod lost;
mod man;
mod poster;
mod smash;
mod tuning;

use act::{Act, Ball, Poses, Scene};
use end::End;
use grip::Press;
use kit::ss;
use lost::Lost;
use man::Man;
pub(super) use poster::posters;
use smash::Smash;
use tuning::Tuning;

/// What he hands the painter.
enum Item {
    /// Layer `.1` of his move `.0`.
    Act(usize, u32),
    /// Socks and sandals.
    Feet,
}

/// The second form's look.
#[derive(Clone, Debug, Default)]
pub(super) struct PickLook {
    /// His side.
    k: usize,
    poses: Poses,
    man: Man,
    smash: Smash,
    tuning: Tuning,
    press: Press,
    lost: Lost,
    end: End,
}

impl PickLook {
    /// The look of side `k`, if the fight has the second form there.
    pub(super) fn of(p: &PictureCtx, k: usize) -> Option<PickLook> {
        let mut l = PickLook {
            k,
            ..PickLook::default()
        };
        let own = || p.rec.events.iter().filter(|e| e.who() == Some(k));
        for e in own() {
            l.poses.read(e);
        }
        if l.poses.none() {
            return None;
        }
        let acts: [&mut dyn Act; 4] = [&mut l.lost, &mut l.press, &mut l.tuning, &mut l.smash];
        for a in acts {
            for e in own() {
                a.read(e);
            }
            a.finish(p, k);
        }
        for e in own() {
            l.man.read(e);
        }
        l.man.finish(p);
        l.end = End::of(p, k);
        Some(l)
    }

    /// His four moves, in the order they lie on each other.
    fn all(&self) -> [&dyn Act; 4] {
        [&self.lost, &self.press, &self.tuning, &self.smash]
    }

    /// The moves that are on at `t`: from the bell until the hit that ends it, and then as long as each needs to clear away what it has in the
    /// ring ([`Act::lasts`]).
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

    fn scene<'a>(&self, p: &'a PictureCtx, f: &'a FrameCtx<'a>) -> Scene<'a> {
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        Scene {
            p,
            f,
            k: self.k,
            t: p.fx_clock(f.t),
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
            .unwrap_or_else(|| {
                if own {
                    Ball::up(pose.me_z).head(self.man.looks(t))
                } else {
                    Ball::up(pose.foe_z)
                }
            })
    }

    /// How deep ball `kk` is painted.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0] - st.air_bias
    }

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase) {
        if phase == Phase::Tail && kk == p.win && t < p.t_hs + 0.5 {
            // whoever won was in the air: it comes down, it does not drop out of the picture
            let b = self.ball_at(p, kk, p.t_ko);
            let left = 1.0 - ss(p.t_hs, p.t_hs + 0.5, t);
            st.lift = st.lift.max(b.lift * left);
            st.sx = Some(1.0 + (b.sx - 1.0) * left);
            st.sy = Some(1.0 + (b.sy - 1.0) * left);
            if b.near > 0.0 {
                st.paint_h = Some(R);
            }
            return;
        }
        if phase == Phase::Tail && kk == self.k && kk == p.win {
            let (_, sx, sy) = self.end.moves(t);
            if (sx, sy) != (1.0, 1.0) {
                st.sx = Some(sx);
                st.sy = Some(sy);
            }
            return;
        }
        if phase != Phase::Fight {
            return;
        }
        // (the K.O.'s freeze holds the last moment)
        let b = self.ball_at(p, kk, t.min(p.t_ko));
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
        if let Some(q) = b.at {
            st.p = q;
        }
        let aside = b.aside * std::f64::consts::FRAC_1_SQRT_2;
        st.p = [st.p[0] + aside, st.p[1] - aside];
        if b.near > 0.0 {
            st.paint_h = Some(R);
        }
    }

    /// Who flies turns over.
    pub(super) fn ball(&self, p: &PictureCtx, kk: usize, t: f64, glass: [f64; 3], roll: f64) -> ([f64; 3], f64) {
        if t >= p.t_hs && kk == self.k && kk == p.win {
            return (glass, roll + self.end.moves(t).0);
        }
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return (glass, roll);
        }
        (glass, roll + self.ball_at(p, kk, t.min(p.t_ko)).turn)
    }

    pub(super) fn squeezes(&self, st: &BallState) -> bool {
        st.sx.is_some() || st.sy.is_some()
    }

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        self.all().iter().find_map(|a| a.shake(e))
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        if e.kind == "slam" {
            return Some(0.9);
        }
        if e.who() != Some(self.k) {
            return None;
        }
        self.all().iter().find_map(|a| a.rope(e))
    }

    pub(super) fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        kk == self.k && self.end.hides_hp(t) || self.acts(p, t).any(|a| a.hides_hp(p.fx_clock(t), kk == self.k))
    }

    pub(super) fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let now = CanvasCtx {
            t: p.fx_clock(c.t),
            ..*c
        };
        for a in self.acts(p, c.t) {
            a.paint(p, col, ic, &now);
        }
    }

    pub(super) fn canvas_hidden(&self, p: &PictureCtx, c: &CanvasCtx<'_>) -> bool {
        self.acts(p, c.t).any(|a| a.hides_floor(p.fx_clock(c.t)))
    }

    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<usize> {
        let s = self.scene(p, f);
        self.acts(p, f.t).flat_map(|a| a.over_rings(&s)).collect()
    }

    pub(super) fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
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
            items.push((d - 0.01, Box::new(Item::Feet)));
        }
        items
    }

    pub(super) fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let s = self.scene(p, f);
        let mut arr = fr.array();
        match *item {
            Item::Act(i, layer) => self.all()[i].draw(&s, layer, &mut arr),
            Item::Feet => Man::feet(&s, &mut arr),
        }
        // (`Frame::set_array` without its way through `f64`: there are up to a dozen of these a frame)
        for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
            *b = *a as u8;
        }
    }

    /// What is left of him when he has lost.
    pub(super) fn shards() -> Vec<String> {
        end::parts()
    }

    /// One piece of it; whether it is one of these.
    pub(super) fn draw_shard(arr: &mut Img<f32>, cam: &Cam, kind: &str, pos: V3, rot: f64, size: f64) -> bool {
        end::part(arr, cam, kind, pos, rot, size)
    }

    /// What sits on a ball: over its health ring, which is drawn after everything else.
    pub(super) fn after_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.t < p.show.grid.count[0].0 {
            return;
        }
        let t = p.fx_clock(f.t);
        let mut arr = Img::<f32>::new(img.w, img.h, img.c);
        for (a, b) in arr.data.iter_mut().zip(&img.data) {
            *a = f32::from(*b);
        }
        let s = self.scene(p, f);
        for a in self.acts(p, f.t).filter(|a| a.tops(t)) {
            a.top(&s, &mut arr);
        }
        if f.t < p.t_hs {
            let gleams = [self.man.gleams(t), self.smash.gleams(t), self.lost.gleams(t)];
            self.man
                .pick(&s, &mut arr, self.smash.preens(t), gleams.into_iter().flatten().next());
            self.man.holds(&s, &mut arr, self.smash.stroke(t));
        } else {
            self.end.draw(&s, &mut arr, drawn);
        }
        for (a, b) in arr.data.iter().zip(&mut img.data) {
            // (a cast stops at 0 and 255 by itself)
            *b = (a + 0.5) as u8;
        }
    }
}
