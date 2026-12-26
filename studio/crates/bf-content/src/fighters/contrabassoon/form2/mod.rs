//! CONTRABASSOON's second form in the picture: THE PLUMBER, the worst in the world
//! (`docs/studio/2026-12-23-contrabassoon-rework-design.md`). What each move draws is its own ([`Act`]: `works.rs`,
//! `bowl.rs`, `bend.rs`, `flush.rs`), the end is in `finale.rs`; here is who is in front of whom, and the wrench, which it
//! never lets go of.

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::{Img, RgbF};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::ui::DrawLog;

mod act;
mod bend;
mod bowl;
mod chain;
#[path = "../../vibraphone/draw.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod draw;
mod finale;
mod flush;
mod kit;
mod works;
mod wrench;

pub(super) use finale::{lost, won};

use act::{Act, Ball, Pose, Poses, Scene, does, is};
use kit::{Pix, ss};
use wrench::{Part, Wrench};

/// What it hands the painter.
enum Item {
    /// Layer `.1` of its move `.0`.
    Act(usize, u32),
    /// A part of the wrench.
    Wrench(Part),
    /// The wrench on its back.
    Back,
    /// A layer of the end.
    End(u32),
}

/// Seconds before a blow of the wrench at which it is wound up, and at which it comes.
const WIND: f64 = 0.34;
const COMES: f64 = 0.1;

/// The plumber's look.
#[derive(Default)]
pub struct Plumber {
    /// Its side.
    k: usize,
    poses: Poses,
    /// When its wrench swings and lands, and from which side (+1 or -1).
    swings: Vec<(f64, f64)>,
    chain: chain::Chain,
    works: works::Works,
    bowl: bowl::Fishbowl,
    bend: bend::Pipe,
    flush: flush::Toilet,
    end: finale::End,
}

impl Plumber {
    /// The look of the plumber on side `k`, if that is who fights there.
    pub fn of(p: &PictureCtx, k: usize) -> Option<Box<Plumber>> {
        let mut s = Plumber {
            k,
            ..Plumber::default()
        };
        let own = || p.rec.events.iter().filter(|e| e.who() == Some(k));
        for e in own() {
            s.poses.read(e);
        }
        if s.poses.is_empty() {
            return None;
        }
        let mut wound: Option<f64> = None;
        for e in own() {
            // (a miss moves the blow: the last word counts)
            match e.kind.as_str() {
                "cfa_wind" | "cfb_wait" => wound = Some(e.f(3)),
                "cfb_start" | "cf_line" => wound = Some(e.f(4)),
                "cfa_clonk" | "cfb_swing" | "cf_clang" => {
                    if let Some(t) = wound.take() {
                        let side = if s.swings.len().is_multiple_of(2) { 1.0 } else { -1.0 };
                        s.swings.push((t.min(e.t), side));
                    }
                }
                _ => {}
            }
        }
        for a in s.all_mut() {
            for e in own() {
                a.read(e);
            }
            a.finish(p, k);
        }
        s.end = finale::End::of(p, k, &s.works);
        Some(Box::new(s))
    }

    /// Its moves, in the order they lie on each other.
    fn all(&self) -> [&dyn Act; 5] {
        [&self.flush, &self.bend, &self.works, &self.bowl, &self.chain]
    }

    fn all_mut(&mut self) -> [&mut dyn Act; 5] {
        [
            &mut self.flush,
            &mut self.bend,
            &mut self.works,
            &mut self.bowl,
            &mut self.chain,
        ]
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
            .unwrap_or_else(|| {
                if own {
                    Self::stands(p, t, &pose)
                } else {
                    Ball::of_foe(&pose)
                }
            })
    }

    /// The plumber: it rocks from foot to foot, shrugs, leans.
    fn stands(p: &PictureCtx, t: f64, pose: &Pose) -> Ball {
        let x = (t - p.show.grid.t_fight) / p.show.grid.beat;
        let b = Ball::up(pose.up);
        let swing = bf_core::dmath::sin(x * bf_core::dmath::TAU);
        let mut b = match pose.does {
            does::WALKS => b.squash(1.0 + 0.035 * swing, 1.0 - 0.035 * swing),
            does::SHRUGS => {
                let u = 0.5 - 0.5 * bf_core::dmath::cos(x * bf_core::dmath::TAU);
                b.squash(1.0 + 0.06 * u, 1.0 - 0.09 * u)
            }
            does::PEERS | does::LEANS => b.squash(0.95, 1.06),
            _ => b,
        };
        if pose.up > 0.02 {
            b.near = 0.6;
        }
        b
    }

    /// How deep ball `kk` is painted.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0] - st.air_bias
    }

    /// Where the wrench is if not in its hands ([`Act::stows`]): on its back too while it has both hands full or just looks,
    /// unless a blow is coming.
    fn stowed(&self, s: &Scene<'_>) -> u32 {
        let looks = matches!(
            s.pose.does,
            does::PEERS | does::LEANS | does::HANGS | does::FILLS | does::LEAVES
        );
        let swings = |&(t1, _): &(f64, f64)| s.t > t1 - WIND - 0.25 && s.t < t1 + 0.5;
        let idle = u32::from(looks && !self.swings.iter().any(swings));
        self.all().iter().map(|a| a.stows(s.t)).fold(idle, u32::max)
    }

    /// The wrench now, and how far its head has just come round (from which angle, how strong that is).
    fn wrench(&self, s: &Scene<'_>) -> (Wrench, Option<(f64, f64)>) {
        let q = &s.pose;
        let mut w = Wrench {
            at: s.me,
            h: R + s.me_z,
            th: q.th,
            out: q.out.max(1.2),
            jaw: q.jaw.max(0.3),
        };
        if q.foe_is == is::HELD && q.does == does::HOLDS {
            w.h = R + 0.8 * s.foe_z;
        }
        if q.does == does::JABS {
            // the handle end first
            w.th += std::f64::consts::PI;
        }
        if q.does == does::TAPS {
            let x = (s.t - s.p.show.grid.t_fight) / s.beat;
            w.h += 0.35 * (0.5 - 0.5 * bf_core::dmath::cos(x * bf_core::dmath::TAU));
        }
        let i = self.swings.partition_point(|&(t, _)| t + 0.5 < s.t);
        let mut arc = None;
        if let Some(&(t1, side)) = self.swings.get(i)
            && s.t > t1 - WIND - 0.25
        {
            // back, round, through, and home again
            let lands = -0.42;
            let a = |t: f64| {
                if t < t1 - COMES {
                    -2.0 * ss(t1 - WIND - 0.25, t1 - WIND + 0.08, t) - 0.15 * ss(t1 - WIND, t1 - COMES, t)
                } else if t < t1 {
                    -2.15 + (2.15 + lands) * (t - t1 + COMES) / COMES
                } else {
                    let u = ((t - t1) / 0.12).min(1.0);
                    (lands + (0.75 - lands) * (1.0 - (1.0 - u) * (1.0 - u))) * (1.0 - ss(t1 + 0.2, t1 + 0.5, t))
                }
            };
            let th = w.th;
            w.th = th + side * a(s.t);
            w.out = w.out.max(1.9);
            if s.t > t1 - COMES && s.t < t1 + 0.16 {
                let tail = a((s.t - 0.075).max(t1 - COMES));
                arc = Some((th + side * tail, 1.0 - ss(t1 + 0.08, t1 + 0.16, s.t)));
            }
        }
        (w, arc)
    }
}

impl Look for Plumber {
    /// Its shatter parts: pipe, bends, bolts, wood.
    fn shards(&self) -> Vec<String> {
        finale::PARTS
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase == Phase::Tail && kk == p.win && t < p.t_hs + 0.5 {
            // whoever won was in the air: it comes down, it does not drop out of the picture
            let b = self.ball_at(p, kk, p.t_ko);
            let left = 1.0 - ss(p.t_hs, p.t_hs + 0.5, t);
            st.lift = st.lift.max(b.lift * left);
            st.sx = Some(1.0 + (b.sx - 1.0) * left);
            st.sy = Some(1.0 + (b.sy - 1.0) * left);
            return;
        }
        if phase == Phase::Tail {
            self.end.state(kk, st, t);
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
        st.lift = if b.lift < 0.0 { b.lift } else { st.lift.max(b.lift) };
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

    /// Who flies, or is unscrewed, turns.
    fn ball(&self, p: &PictureCtx, kk: usize, _st: &BallState, t: f64, glass: [f64; 3], roll: f64) -> ([f64; 3], f64) {
        if t >= p.t_hs {
            return (glass, roll + self.end.turned(kk, t));
        }
        if t < p.show.grid.t_fight {
            return (glass, roll);
        }
        (glass, roll + self.ball_at(p, kk, t.min(p.t_ko)).turn)
    }

    fn ball_after_sprite(
        &self,
        p: &PictureCtx,
        kk: usize,
        _st: &BallState,
        t: f64,
        arr: &mut Img<f32>,
        s: (f64, f64),
        rp: f64,
    ) {
        for a in self.acts(p, t) {
            a.inside(p, Self::clock(p, t), kk == self.k, arr, s, rp);
        }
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
        let stowed = self.stowed(&s);
        if f.fs[self.k].vis && f.t >= p.show.grid.t_fight && f.t < p.t_hs && stowed < 2 {
            let d = Self::depth(f.cam, &f.fs[self.k]);
            if stowed == 1 {
                items.push((d + 0.03, Box::new(Item::Back)));
            } else {
                let (w, _) = self.wrench(&s);
                for part in [Part::Hook, Part::Shank, Part::Handle] {
                    let deep = w.depth(f.cam, part) - if s.me_z > 0.02 { 0.6 } else { 0.0 };
                    items.push((deep, Box::new(Item::Wrench(part))));
                }
            }
        }
        if p.t_ko.is_finite() && f.t >= p.t_hs {
            for (d, layer) in self.end.layers(&s) {
                items.push((d, Box::new(Item::End(layer))));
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
            Item::End(layer) => self.end.draw(&s, layer, &mut arr),
            Item::Wrench(part) => {
                let (w, arc) = self.wrench(&s);
                if let Some((from, a)) = arc.filter(|_| part == Part::Hook) {
                    w.sweep(f.cam, &mut arr, from, a);
                }
                w.draw(f.cam, &mut arr, part);
            }
            Item::Back => {
                let (c, r) = (s.me_px(), s.ball_r(s.me));
                wrench::flat(
                    &mut arr,
                    (c.0 + 0.55 * r, c.1 - 0.75 * r),
                    -0.8,
                    21.0,
                    [kit::RED, kit::STEEL],
                );
            }
        }
        // (`Frame::set_array` without its way through `f64`: there are up to a dozen of these a frame)
        for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
            *b = *a as u8;
        }
    }

    /// What must shine through the low-health light.
    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let draw = |arr: &mut Pix| {
            let s = self.scene(p, f);
            for a in self.acts(p, f.t) {
                a.after(&s, arr, drawn);
            }
            self.end.after(&s, arr);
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

    /// What covers a ball: over its health ring, which is drawn after everything else.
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

    fn title_pattern(&self, base: &mut RgbF) {
        crate::fighters::shared::panels::contrabassoon_plumber(base);
    }
}
