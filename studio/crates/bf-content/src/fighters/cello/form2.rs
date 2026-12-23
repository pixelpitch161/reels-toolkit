//! The reworked Cello (its second form), drawn: WILLIAM TELL. An archer with a cello bow, one arrow and a green hat, and an
//! enemy with a fruit on its head. What each move draws is its own ([`Act`]: `shot.rs`, `love.rs`, `bow.rs`, `last.rs`,
//! `finale.rs`); the bow, the arrow and the sprites are in `kit.rs`; here is who is in front of whom.
//!
//! Its form 1 is `look.rs` and `bold.rs`; `look.rs` hands every hook on to here when the fight is fought in form 2.

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

mod act;
mod bow;
mod finale;
mod kit;
mod last;
mod love;
/// The Vibraphone's drawing kit: pixels, lines, words, dust, stars.
#[path = "../vibraphone/draw.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod pen;
mod shot;

use act::{Act, Ball, Fruit, Hands, Poses, Scene};
use pen::ss;

/// What it hands the painter.
enum Item {
    /// Layer `.1` of its move `.0`.
    Act(usize, u32),
    /// What it holds, behind its ball and in front of it.
    Hands(bool),
}

/// The second form's look.
#[derive(Default)]
pub struct Tell {
    /// Its side.
    k: usize,
    poses: Poses,
    shots: shot::Shots,
    love: love::Love,
    bow: bow::Bows,
    last: last::Last,
    finale: finale::Finale,
}

impl Tell {
    /// The look of the Cello on side `k`, if this fight is fought in its second form.
    pub fn of(p: &PictureCtx, k: usize) -> Option<Tell> {
        let mine = |e: &&Event| e.who() == Some(k);
        if !(p.bold && p.rec.events.iter().filter(mine).any(|e| e.kind == "ce_pose")) {
            return None;
        }
        let mut t = Tell { k, ..Tell::default() };
        let acts: [&mut dyn Act; 5] = [&mut t.shots, &mut t.love, &mut t.bow, &mut t.last, &mut t.finale];
        // the recording rounds an event's time: the blow of the K.O. can be a hair later than the K.O. itself, and would not
        // be in the picture that stands still
        let events: Vec<Event> = (p.rec.events.iter().filter(mine))
            .map(|e| {
                let mut e = e.clone();
                if (p.t_ko..p.t_ko + 1e-3).contains(&e.t) {
                    e.t = p.t_ko;
                }
                e
            })
            .collect();
        for a in acts {
            for e in &events {
                a.read(e);
            }
            a.finish(p, k);
        }
        for e in p.rec.events.iter().filter(mine) {
            t.poses.read(e);
        }
        Some(t)
    }

    /// Its moves, in the order they lie on each other. The specials are asked first ([`Tell::first`]).
    fn all(&self) -> [&dyn Act; 5] {
        [&self.shots, &self.bow, &self.love, &self.last, &self.finale]
    }

    /// The first of its moves, the end and the specials before the standard attack, that has something to say.
    fn first<T>(&self, ask: impl Fn(&dyn Act) -> Option<T>) -> Option<T> {
        self.all().into_iter().rev().find_map(ask)
    }

    /// From the bell on.
    fn on(&self, p: &PictureCtx, t: f64) -> bool {
        t >= p.show.grid.t_doors.1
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
            kind: self.shots.kind(Self::clock(p, f.t)),
            pose: self.poses.at(f.t.min(p.t_ko)),
        }
    }

    /// How ball `kk` is drawn at `t`.
    fn ball_at(&self, p: &PictureCtx, kk: usize, t: f64) -> Ball {
        let own = kk == self.k;
        let pose = self.poses.at(t);
        self.first(|a| a.ball(p, t, own, &pose))
            .unwrap_or_else(|| Ball::up(if own { pose.me_z } else { pose.foe_z }))
    }

    /// The last moment of the fight, seen by the camera of `s`: what the end starts from.
    fn then<'a>(&self, s: &Scene<'a>) -> Scene<'a> {
        let (me, foe) = (s.p.fighter(self.k, s.p.t_ko), s.p.fighter(1 - self.k, s.p.t_ko));
        Scene {
            t: s.p.t_ko,
            me: me.p,
            foe: foe.p,
            me_z: me.lift,
            foe_z: foe.lift,
            ..*s
        }
    }

    fn hands(&self, s: &Scene<'_>) -> Hands {
        let fight = |s: &Scene<'_>| self.first(|a| a.hands(s)).unwrap_or_else(|| shot::Shots::walk(s));
        let mut h = if self.finale.age(s.f.t).is_none() {
            fight(s)
        } else {
            let then = self.then(s);
            let kind = self.fruit(&then).map_or(0, |f| f.kind);
            self.finale.holds(s, &then, fight(&then), kind)
        };
        if let Some(hat) = h.hat.as_mut().filter(|_| !self.finale.strewn(s.f.t)) {
            self.last.thanks(s.t, hat);
        }
        h
    }

    fn fruit(&self, s: &Scene<'_>) -> Option<Fruit> {
        self.first(|a| a.fruit(s)).flatten()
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
            st.p = [st.p[0] + b.off[0] * left, st.p[1] + b.off[1] * left];
            st.lift = st.lift.max(b.lift * left);
            st.sx = Some(1.0 + (b.sx - 1.0) * left);
            st.sy = Some(1.0 + (b.sy - 1.0) * left);
            return;
        }
        if phase == Phase::Tail
            && let Some(b) = self.finale.ball(t, kk == self.k)
        {
            st.p = [st.p[0] + b.off[0], st.p[1] + b.off[1]];
            st.sx = Some(b.sx);
            st.sy = Some(b.sy);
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
        st.p = [st.p[0] + b.off[0], st.p[1] + b.off[1]];
        st.lift = st.lift.max(b.lift);
        if (b.sx, b.sy) != (1.0, 1.0) {
            st.sx = Some(b.sx);
            st.sy = Some(b.sy);
        }
        st.scale *= b.scale;
        st.air_bias = st.air_bias.max(b.near);
    }

    /// Who flies turns over.
    pub(super) fn roll(&self, p: &PictureCtx, kk: usize, t: f64) -> f64 {
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return 0.0;
        }
        self.ball_at(p, kk, t.min(p.t_ko)).turn
    }

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        self.first(|a| a.shake(e))
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        self.first(|a| a.rope(e))
    }

    pub(super) fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        if t >= p.show.grid.t_fight && t < p.t_hs {
            for a in self.all() {
                a.rope_give(p, s, y, Self::clock(p, t), u, disp);
            }
        }
    }

    pub(super) fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        t >= p.show.grid.t_fight && self.all().iter().any(|a| a.hides_hp(Self::clock(p, t), kk == self.k))
    }

    pub(super) fn crowd_bow(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return None;
        }
        let deep = self
            .all()
            .iter()
            .map(|a| a.crowd_bow(Self::clock(p, t)))
            .fold(0.0, f64::max);
        (deep > 0.0).then_some(deep)
    }

    pub(super) fn crowd_up(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return None;
        }
        let high = self
            .all()
            .iter()
            .map(|a| a.crowd_up(Self::clock(p, t)))
            .fold(0.0, f64::max);
        (high > 0.0).then_some(high)
    }

    pub(super) fn paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        if c.t < p.show.grid.t_fight {
            return;
        }
        let now = CanvasCtx {
            t: Self::clock(p, c.t),
            ..*c
        };
        for a in self.all() {
            a.paint(p, self.k, col, ic, &now);
        }
    }

    pub(super) fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut items: Vec<(f64, Payload)> = Vec::new();
        if !self.on(p, f.t) {
            return items;
        }
        let s = self.scene(p, f);
        // (the painter keeps the order of what lies equally deep)
        for (i, a) in self.all().into_iter().enumerate() {
            for (d, layer) in a.layers(&s) {
                items.push((d, Box::new(Item::Act(i, layer))));
            }
        }
        if f.fs[self.k].vis || self.finale.strewn(f.t) {
            let d = Self::depth(f.cam, &f.fs[self.k]);
            items.push((d + 0.02, Box::new(Item::Hands(false))));
            items.push((d - 0.02, Box::new(Item::Hands(true))));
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
            Item::Hands(front) => {
                let h = self.hands(&s);
                if let Some((b, _)) = h.bow.filter(|b| b.1 == front) {
                    b.draw(&mut arr);
                }
                if let Some((a, _)) = h.arrow.filter(|a| !a.1 && !front) {
                    a.draw(&mut arr);
                }
            }
        }
        // (`Frame::set_array` without its way through `f64`: there are up to a dozen of these a frame)
        for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
            *b = *a as u8;
        }
    }

    /// Over the finished ring, under the health rings.
    pub(super) fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.t < p.show.grid.t_fight {
            return;
        }
        let draw = |arr: &mut Img<f32>| {
            let s = self.scene(p, f);
            for a in self.all() {
                a.after(&s, arr, drawn);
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

    /// Over the health rings: the hat, the fruit, the arrow, and what the moves lay over them.
    pub(super) fn after_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>) {
        if !self.on(p, f.t) {
            return;
        }
        let mut arr = Img::<f32>::new(img.w, img.h, img.c);
        for (a, b) in arr.data.iter_mut().zip(&img.data) {
            *a = f32::from(*b);
        }
        let s = self.scene(p, f);
        let h = self.hands(&s);
        // whoever stands further back is drawn first
        let back = s.foe_px().1 < s.me_px().1;
        for own in [!back, back] {
            if own {
                if let Some(hat) = h.hat.filter(|_| f.fs[self.k].vis || self.finale.strewn(f.t)) {
                    shot::draw_hat(&mut arr, &hat);
                }
            } else if self.finale.age(f.t).is_none()
                && let Some(fruit) = self.fruit(&s)
            {
                shot::draw_fruit(&mut arr, &fruit);
            }
        }
        if let Some((a, _)) = h.arrow.filter(|a| a.1) {
            a.draw(&mut arr);
        }
        for a in self.all() {
            a.top(&s, &mut arr);
        }
        if self.finale.age(f.t).is_some() {
            // (its hands and its fruit in the end are the end's own)
            let was = self.fruit(&self.then(&s));
            self.finale.over(&s, &h, was, &mut arr);
        }
        for (a, b) in arr.data.iter().zip(&mut img.data) {
            // (a cast stops at 0 and 255 by itself)
            *b = (a + 0.5) as u8;
        }
    }
}
