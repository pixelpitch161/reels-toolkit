//! FLUGELHORN's second form in the picture: THE MOTH, whose enemy is its lamp
//! (`docs/studio/2026-12-23-flugelhorn-rework-design.md`). What each move draws is its own ([`Act`]: `lamp.rs` and `bar.rs` the
//! standard attack, `thread.rs`, `glow.rs`, `moon.rs` the specials), the end is in `finale.rs`; `body.rs` is how the moth holds
//! itself, `moth.rs` how it is drawn. Here is who is in front of whom.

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
mod bar;
mod body;
mod card;
#[path = "../../vibraphone/draw.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod draw;
mod finale;
mod glow;
mod kit;
mod lamp;
mod moon;
mod moth;
mod thread;

use act::{Act, Ball, Pose, Poses, Scene, does};
use body::{Body, Held};
use kit::{Pix, ss};

/// What it hands the painter.
enum Item {
    /// Layer `.1` of its move `.0`.
    Act(usize, u32),
    /// Layer `.0` of the fight's end.
    End(u32),
    /// Its shadow; its wings; its head.
    Shadow,
    Wings,
    Head,
}

/// The moth's look.
#[derive(Default)]
pub struct Moth {
    /// Its side.
    k: usize,
    poses: Poses,
    moon: moon::Moon,
    lamp: lamp::Lamp,
    bars: bar::Bars,
    thread: thread::Thread,
    glow: glow::Glow,
    end: finale::End,
}

impl Moth {
    /// The look of the moth on side `k`, if that is who fights there.
    pub fn of(p: &PictureCtx, k: usize) -> Option<Box<Moth>> {
        let mut s = Moth { k, ..Moth::default() };
        let own = || p.rec.events.iter().filter(|e| e.who() == Some(k));
        for e in own() {
            s.poses.read(e);
        }
        if s.poses.is_empty() {
            return None;
        }
        for a in s.all_mut() {
            for e in own() {
                a.read(e);
            }
            a.finish(p, k);
        }
        s.end = finale::End::of(p, k);
        Some(Box::new(s))
    }

    /// Its moves, in the order they lie on each other.
    fn all(&self) -> [&dyn Act; 5] {
        [&self.moon, &self.lamp, &self.bars, &self.thread, &self.glow]
    }

    fn all_mut(&mut self) -> [&mut dyn Act; 5] {
        [
            &mut self.moon,
            &mut self.lamp,
            &mut self.bars,
            &mut self.thread,
            &mut self.glow,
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
            pale: p.dark_floor() > 0.5,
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
                    Self::flutters(p, t, &pose)
                } else {
                    Ball::of_foe(&pose)
                }
            })
    }

    /// The moth's own ball: it bobs on its wings, lies flat, is squashed against the glass.
    fn flutters(p: &PictureCtx, t: f64, pose: &Pose) -> Ball {
        let x = (t - p.show.grid.t_fight) / p.show.grid.beat;
        let bob = 0.5 - 0.5 * bf_core::dmath::cos(x * bf_core::dmath::TAU);
        let since = t - pose.since;
        match pose.does {
            does::IDLE => Ball::up(pose.me_z + 0.12 * bob * ss(0.0, 0.3, since)),
            does::STARES => Ball::up(pose.me_z + 0.16 * ss(0.0, 0.08, since)),
            does::LOADS => {
                let u = ss(0.0, 0.25, since);
                Ball::up(pose.me_z + 0.16 * (1.0 - u)).squash(1.0 + 0.07 * u, 1.0 - 0.09 * u)
            }
            does::FLAT => {
                let u = ss(0.0, 0.14, since);
                Ball::up(0.0).squash(1.0 + 0.1 * u, 1.0 - 0.2 * u)
            }
            _ => {
                let mut b = Ball::up(pose.me_z);
                if pose.me_z > 0.02 || pose.does == does::SHUT {
                    b.near = 0.5;
                }
                b
            }
        }
    }

    /// How deep ball `kk` is painted.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0] - st.air_bias
    }

    /// How it holds itself now.
    fn body(&self, s: &Scene<'_>) -> Body {
        let mut held: Held = body::held(s);
        for a in self.all() {
            a.hold(s, &mut held);
        }
        let mut b = Body::of(s, held, self.lamp.light(s.t), s.p.hp_at(self.k, s.t) / 100.0);
        b.scarf = self.thread.scarves(s.t);
        b.frizz = self.glow.frizz(s.t);
        // (its wings open as it comes in)
        let from = s.p.show.grid.t_fight;
        let open = ss(from - 0.4, from - 0.05, s.f.t);
        b.held.open = b.held.open.map(|o| o * open);
        if s.f.t >= s.p.t_hs {
            self.end.body(s, &mut b);
        }
        b
    }

    /// Whether the moth itself is drawn.
    fn seen(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> bool {
        let st = &f.fs[self.k];
        st.vis && !st.shattered && f.t >= p.show.grid.t_fight - 0.4 && f.t < p.show.grid.t_reassemble
    }
}

impl Look for Moth {
    fn shards(&self) -> Vec<String> {
        finale::PARTS
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn title_worn(&self, side: usize, r: f64) -> Option<[Img<u8>; 2]> {
        Some(card::worn(side, r))
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase == Phase::Tail && kk == p.win {
            if t < p.t_hs + 0.5 {
                // whoever won was in the air: it comes down, it does not drop out of the picture
                let b = self.ball_at(p, kk, p.t_ko);
                let left = 1.0 - ss(p.t_hs, p.t_hs + 0.5, t);
                st.lift = st.lift.max(b.lift * left);
            }
            self.end.state(kk, st, t);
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

    /// The glass that glows; who flies turns.
    fn ball(&self, p: &PictureCtx, kk: usize, _st: &BallState, t: f64, glass: [f64; 3], roll: f64) -> ([f64; 3], f64) {
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return (glass, roll);
        }
        let now = Self::clock(p, t);
        let glass = self
            .all()
            .iter()
            .fold(glass, |g, a| a.glass(p, now, kk == self.k, g).unwrap_or(g));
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
        if c.t >= p.t_hs {
            self.end.paint(p, col, ic, c);
        }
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
        if f.t >= p.t_hs {
            for (d, layer) in self.end.layers(&s) {
                items.push((d, Box::new(Item::End(layer))));
            }
        }
        if self.seen(p, f) {
            let d = Self::depth(f.cam, &f.fs[self.k]);
            let flat = s.pose.does == does::FLAT && f.t < p.t_hs;
            if !flat {
                items.push((f64::MAX, Box::new(Item::Shadow)));
            }
            items.push((if flat { f64::MAX } else { d + 0.05 }, Box::new(Item::Wings)));
            items.push((d - 0.05, Box::new(Item::Head)));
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
            Item::Shadow => {
                let b = self.body(&s);
                let c = kit::px(s.cam(), s.me, 0.0);
                let open = 0.5 * (b.held.open[0] + b.held.open[1]);
                draw::shadow(
                    &mut arr,
                    (c.0 + 6.0, c.1 + 5.0),
                    20.0 + 34.0 * open.min(1.0),
                    12.0,
                    0.36,
                );
            }
            Item::Wings => {
                let b = self.body(&s);
                if b.held.no_wings || b.held.unseen {
                    return;
                }
                let sh = b.back();
                if b.held.hide > 0.0 {
                    sh.hide(&mut arr, 1.0);
                    if b.held.hide < 1.0 {
                        sh.lay(&mut arr, 1.0 - b.held.hide);
                    }
                } else {
                    sh.stamp(&mut arr, s.pale);
                }
            }
            Item::Head => {
                let b = self.body(&s);
                if b.held.unseen {
                    return;
                }
                let mut sh = b.front(s.t);
                if f.t >= p.t_hs {
                    self.end.phones(f.t, &mut sh, &b);
                }
                sh.stamp(&mut arr, s.pale);
            }
        }
        // (`Frame::set_array` without its way through `f64`: there are up to a dozen of these a frame)
        for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
            *b = *a as u8;
        }
    }

    /// What must shine through the low-health light.
    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {
        let draw = |arr: &mut Pix| {
            let s = self.scene(p, f);
            for a in self.acts(p, f.t) {
                a.after(&s, arr);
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
}

impl Moth {
    /// One of its shatter parts that is not of the horn: a scale off a wing.
    pub fn draw_scale(arr: &mut Pix, cam: &Cam, pos: V3, rot: f64, size: f64) {
        finale::scale(arr, cam, pos, rot, size);
    }
}
