//! The MARIMBA's second form, NO PEEKING (design `docs/studio/2026-12-23-marimba-rework-design.md`): a piñata party. The
//! Marimba is blindfolded and dizzy, holds one enormous mallet, and is certain that the enemy is the piñata.
//!
//! The kit: `sprites.rs` (people and things in letters), `can.rs` (the paper that props are drawn on), `props.rs` (cone,
//! mallet, bandana, crescent, spiky star), `pot.rs` (the big star, ropes), `marks.rs` (what a blow leaves), `act.rs` (what a
//! turn tells the picture). What is always there: `gear.rs` (the mallet in a hand, the bandana, the eyes), `cones.rs`,
//! `sweets.rs`, `dad.rs`, `hung.rs` (the little star). What each turn draws is its own ([`Act`]: `standard.rs` with
//! `blows.rs`); here is who is in front of whom. `MarimbaLook` hands its frames over to [`Party`] when the recording is one of
//! this form's.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

mod act;
mod blows;
mod can;
pub(super) mod card;
mod cones;
mod dad;
mod everybody;
mod finale;
mod gear;
mod grandma;
mod heap;
mod hung;
mod kids;
/// The Vibraphone's drawing kit: places on the picture, eases, chance.
#[path = "../vibraphone/draw.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod kit;
mod marks;
mod pot;
mod props;
#[cfg(test)]
mod sheet;
mod sprites;
mod standard;
mod sweets;
mod turn;
mod wrecker;
mod your_turn;

use act::{Act, Ball, Eyes, Foe, Pose, Poses, Scene, Thing};
use can::{Can, On, Paper, Seen};
use cones::Cones;
use dad::Dad;
use everybody::Everybody;
use finale::Finale;
use gear::Held;
use grandma::GrandmasTurn;
use hung::Hung;
use kit::{lerp, lerp2, pop, ss};
use standard::Standard;
use sweets::Sweets;
use your_turn::YourTurn;

/// What it hands the painter.
enum Item {
    /// Layer `.1` of its turn `.0`.
    Act(usize, u32),
    /// A sweet, by its number.
    Sweet(u32),
    /// A corner post's cone.
    PostCone(u32),
    /// The Dad's head, over the ropes.
    Dad,
    /// The enemy's cones; those that have come off it.
    Cones,
    Loose,
    /// The bandana's half behind ball `.0`, and what of it and of the eyes is in front.
    Behind(usize),
    Before(usize),
    Crescent,
    Mallet,
}

/// The party.
#[derive(Default)]
pub(super) struct Party {
    /// Whether the recording is this form's.
    pub(super) on: bool,
    /// Its side.
    k: usize,
    poses: Poses,
    cones: Cones,
    sweets: Sweets,
    dad: Dad,
    hung: Hung,
    standard: Standard,
    your_turn: YourTurn,
    grandma: GrandmasTurn,
    everybody: Everybody,
    finale: Finale,
}

impl Party {
    pub(super) fn setup(p: &PictureCtx, k: usize) -> Party {
        let mut me = Party { k, ..Party::default() };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            me.poses.read(e);
        }
        if me.poses.is_empty() {
            return me;
        }
        me.on = true;
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            me.cones.read(e);
            me.sweets.read(e);
            me.dad.read(e);
            me.hung.read(e);
            me.standard.read(e);
            me.your_turn.read(e);
            me.grandma.read(e);
            me.everybody.read(e);
        }
        for c in &p.show.caps_ability[k] {
            let wait = c.lines.first().map_or(0.0, |name| me.waits(p, name));
            me.hung.makes_way(c.t0 + wait, (c.t1 + wait).min(p.t_ko));
        }
        me.dad.finish(&me.poses, p.show.grid.t_reassemble);
        let acts: [&mut dyn Act; 5] = [
            &mut me.standard,
            &mut me.your_turn,
            &mut me.grandma,
            &mut me.everybody,
            &mut me.finale,
        ];
        for a in acts {
            a.finish(p, k, &me.poses);
        }
        // (the children whom the K.O. finds in the ring stay for the end)
        me.finale.finds(me.everybody.children(p, k, p.t_ko));
        me
    }

    /// Seconds the banner of the move `name` waits after it has begun: EVERYBODY'S TURN is only said once the Marimba has seen
    /// the little star and hit it.
    pub(super) fn waits(&self, p: &PictureCtx, name: &str) -> f64 {
        if name != roster::EVERYBODYS_TURN {
            return 0.0;
        }
        let from = p.show.caps_ability[self.k]
            .iter()
            .find(|c| c.lines.first().is_some_and(|n| n == name));
        from.map_or(0.0, |c| self.hung.waits(c.t0))
    }

    /// Its turns, in the order they are asked.
    fn all(&self) -> [&dyn Act; 5] {
        [
            &self.standard,
            &self.your_turn,
            &self.grandma,
            &self.everybody,
            &self.finale,
        ]
    }

    /// The turns that are on at `t`: from the bell until the hit that ends the fight, and then as long as each needs to clear
    /// away what it has in the ring ([`Act::lasts`]).
    fn acts(&self, p: &PictureCtx, t: f64) -> impl Iterator<Item = (usize, &dyn Act)> {
        let (from, hs) = (p.show.grid.t_fight, p.t_hs);
        self.all()
            .into_iter()
            .enumerate()
            .filter(move |(_, a)| t >= from && t < hs + a.lasts())
    }

    /// The clock of its turns: it stands still while the picture is frozen on the K.O.
    fn clock(p: &PictureCtx, t: f64) -> f64 {
        p.fx_clock(t)
    }

    /// The pose at `t`. Before the bell and after the K.O. there is none: the mallet goes with its ball then, over its
    /// shoulder.
    fn pose(&self, p: &PictureCtx, me: [f64; 2], t: f64) -> Pose {
        let from = p.show.grid.t_fight;
        let shoulder = [me[0] + 0.66, me[1] - 0.66];
        let at_rest = |mut q: Pose, k: f64, was: [f64; 2]| {
            let own = [q.head[0] - was[0] + me[0], q.head[1] - was[1] + me[1]];
            q.head = lerp2(own, shoulder, k);
            q.head_z = lerp(q.head_z, 2.7, k);
            q.mode = act::IDLE;
            q
        };
        if t < from {
            let mut q = at_rest(
                self.poses.at(from),
                1.0 - ss(from - 0.35, from, t),
                act::was(p, self.k, from),
            );
            (q.cones, q.foe, q.holder) = (0, Foe::Free, act::Holder::Marimba);
            return q;
        }
        if t >= p.t_hs {
            let mut q = at_rest(self.poses.at(p.t_ko), ss(p.t_hs, p.t_hs + 0.5, t), p.p_ko[self.k]);
            (q.foe, q.holder, q.me_z, q.foe_z) = (Foe::Free, act::Holder::Marimba, 0.0, 0.0);
            // (a video begins again where it ends)
            if t >= p.show.grid.t_reassemble {
                (q.cones, q.size, q.eyes) = (0, 0, Eyes::Blind);
            }
            self.finale.poses(&mut q, t);
            return q;
        }
        self.poses.at(t.min(p.t_ko))
    }

    fn scene<'a>(&'a self, p: &'a PictureCtx, f: &'a FrameCtx<'a>) -> Scene<'a> {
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
            pose: self.pose(p, me.p, f.t),
            poses: &self.poses,
        }
    }

    /// How ball `kk` is drawn at `t`.
    fn ball_at(&self, p: &PictureCtx, kk: usize, t: f64) -> Ball {
        let own = kk == self.k;
        let pose = self.poses.at(t);
        let q = Ball::up(if own { pose.me_z } else { pose.foe_z });
        self.all().iter().find_map(|a| a.ball(p, t, own, &pose, q)).unwrap_or(q)
    }

    /// Whether one of its turns draws `what` itself now.
    fn taken(&self, s: &Scene<'_>, what: Thing) -> bool {
        self.acts(s.p, s.f.t).any(|(_, a)| a.takes(s, what))
    }

    /// The mallet as somebody holds it now.
    fn mallet(&self, s: &Scene<'_>) -> Option<Held> {
        let g = &s.p.show.grid;
        // (folded up it has its mallet out as long as it has a turn, and not while it is carried down the stairs)
        let swings = s.folded() && s.pose.mode != act::IDLE;
        if !s.seen(s.k) && !swings && s.pose.holder == act::Holder::Marimba || self.taken(s, Thing::Mallet) {
            return None;
        }
        // (it comes when its ball has fallen into the ring, and goes when that glides home)
        let come = pop(((s.f.t - g.t_fight + 0.8) / 0.32).clamp(0.0, 1.0));
        let k = come * (1.0 - ss(g.t_glide - 0.3, g.t_glide, s.f.t));
        if k < 0.05 {
            return None;
        }
        let q = Held::new(s);
        let q = match self.acts(s.p, s.f.t).find_map(|(_, a)| a.mallet(s, q)) {
            Some(q) => q?,
            None => q,
        };
        Some(Held { k: k * q.k, ..q })
    }

    /// Whether ball `kk` wears the bandana, and how: which way its wearer looks, whether it is a headband.
    fn worn(&self, s: &Scene<'_>, kk: usize) -> Option<(f64, bool)> {
        if !s.seen(kk) || self.taken(s, Thing::Bandana) {
            return None;
        }
        if kk == s.k {
            let up = match s.pose.eyes {
                Eyes::Blind => false,
                Eyes::Headband => true,
                Eyes::Bare => return None,
            };
            return Some((s.facing(s.pose.look), up));
        }
        if !s.pose.foe.blind() {
            return None;
        }
        if let Some(face) = self.acts(s.p, s.f.t).find_map(|(_, a)| a.face(s, kk)) {
            return Some((face, false));
        }
        // (it looks where it staggers to, or for the noise)
        let v = s.speed(kk);
        let to = (s.me[0] - s.foe[0], s.me[1] - s.foe[1]);
        Some(if dmath::hypot(v.0, v.1) > 40.0 {
            (dmath::atan2(v.1 / marks::SQUINT, v.0), false)
        } else {
            (s.facing(dmath::atan2(to.1, to.0)), false)
        })
    }

    /// What of the bandana and the eyes is in front of ball `kk`.
    fn before(&self, s: &Scene<'_>, kk: usize, on: &mut dyn Paper) {
        if let Some((face, up)) = self.worn(s, kk) {
            let b = gear::bandana(s, kk, face, up);
            let mut paper: Can = b.paper();
            b.front(&mut paper);
            paper.outline();
            paper.lay(on);
        }
        if kk == s.k && s.pose.eyes != Eyes::Blind && s.seen(kk) && !self.taken(s, Thing::Eyes) {
            let name = self.acts(s.p, s.f.t).find_map(|(_, a)| a.eyes(s));
            gear::eyes(s, kk, s.facing(s.pose.look), name, on);
        }
    }

    // ------------------------------------------------------------ the look's hooks

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase) {
        if phase == Phase::Tail
            && let Some(b) = self.finale.body(p, kk, t, st.p)
        {
            st.p = b.at.unwrap_or(st.p);
            st.lift = st.lift.max(b.lift);
            if (b.sx - 1.0).abs() > 0.004 {
                (st.sx, st.sy) = (Some(b.sx), Some(b.sy));
            }
            return;
        }
        if phase == Phase::Tail && kk == p.win && t < p.t_hs + 0.5 {
            // whoever won was in the air: it comes down, it does not drop out of the picture
            let b = self.ball_at(p, kk, p.t_ko);
            let left = 1.0 - ss(p.t_hs, p.t_hs + 0.5, t);
            st.lift = st.lift.max(b.lift * left);
            st.p = lerp2(st.p, b.at.unwrap_or(p.p_ko[kk]), left);
            st.sx = Some(1.0 + (b.sx - 1.0) * left);
            st.sy = Some(1.0 + (b.sy - 1.0) * left);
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
        if let Some(q) = b.at {
            st.p = q;
        }
        st.lift = st.lift.max(b.lift);
        if (b.sx - 1.0).abs() > 0.004 {
            st.sx = Some(b.sx);
            st.sy = Some(b.sy);
        }
        st.scale *= b.scale;
        st.air_bias = st.air_bias.max(b.near);
    }

    /// Who reels, slides or flies turns over.
    pub(super) fn turn(&self, p: &PictureCtx, kk: usize, t: f64) -> f64 {
        if t < p.show.grid.t_fight {
            return 0.0;
        }
        if t >= p.t_hs {
            return self.finale.turned(p, kk, t);
        }
        self.ball_at(p, kk, t.min(p.t_ko)).turn
    }

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        self.all().iter().find_map(|a| a.shake(e))
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        self.all().iter().find_map(|a| a.rope(e))
    }

    pub(super) fn shakes(&self, e: &Event) -> Vec<(f64, f64)> {
        self.all().iter().flat_map(|a| a.shakes(e)).collect()
    }

    /// More give on a rope.
    pub(super) fn give(&self, p: &PictureCtx, side: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        let now = Self::clock(p, t);
        for (_, a) in self.acts(p, t) {
            for (d, &u) in disp.iter_mut().zip(u) {
                *d += a.give(side, y, now, u);
            }
        }
    }

    pub(super) fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        self.acts(p, t)
            .any(|(_, a)| a.hides_hp(Self::clock(p, t), kk == self.k))
    }

    pub(super) fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let now = CanvasCtx {
            t: Self::clock(p, c.t),
            ..*c
        };
        for (_, a) in self.acts(p, c.t) {
            a.paint(p, self.k, col, ic, &now);
        }
    }

    /// What lies on the floor; and the Dad stands outside the two upper ropes, so he is on the picture before they are.
    pub(super) fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let s = self.scene(p, f);
        for (_, a) in self.acts(p, f.t) {
            a.floor(&s, arr);
        }
        if !self.taken(&s, Thing::Dad) {
            self.dad.draw(&s, false, arr);
        }
    }

    pub(super) fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut items: Vec<(f64, Payload)> = Vec::new();
        let s = self.scene(p, f);
        let mut add = |z: f64, item: Item| items.push((z, Box::new(item)));
        // (the painter keeps the order of what lies equally deep)
        let mut layers: Vec<(usize, f64, u32)> = Vec::new();
        for (i, a) in self.acts(p, f.t) {
            layers.extend(a.layers(&s).into_iter().map(|(z, n)| (i, z, n)));
        }
        for &(i, z, n) in layers.iter().filter(|l| l.1 == f64::MAX) {
            add(z, Item::Act(i, n));
        }
        if !self.taken(&s, Thing::Dad) {
            add(f64::MAX, Item::Dad);
        }
        if !self.taken(&s, Thing::Sweets) {
            for (z, i) in self.sweets.layers(&s) {
                add(z, Item::Sweet(i));
            }
        }
        for (q, i) in self.cones.post_layers(s.t) {
            // (a little before its post)
            add(kit::deep(f.cam, q, 1.0) - 0.4, Item::PostCone(i));
        }
        let (me, foe) = (self.k, 1 - self.k);
        if s.seen(foe) && !self.taken(&s, Thing::Cones) {
            add(s.depth(foe) + 0.012, Item::Cones);
        }
        if self.cones.any_loose(s.t) {
            add(s.depth(foe) - 0.3, Item::Loose);
        }
        for kk in [me, foe] {
            if s.seen(kk) {
                add(s.depth(kk) + 0.01, Item::Behind(kk));
                add(s.depth(kk) - 0.01, Item::Before(kk));
            }
        }
        if let Some(m) = self.mallet(&s) {
            add(m.z + 0.005, Item::Crescent);
            add(m.z, Item::Mallet);
        }
        for &(i, z, n) in layers.iter().filter(|l| l.1 != f64::MAX) {
            add(z, Item::Act(i, n));
        }
        items
    }

    pub(super) fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let s = self.scene(p, f);
        let foe = 1 - self.k;
        match *item {
            Item::Act(i, layer) => self.all()[i].draw(&s, layer, fr),
            Item::Sweet(i) => self.sweets.draw(&s, i, &mut On { fr, z: f64::MAX }),
            Item::PostCone(i) => self.cones.draw_post(&s, i, &mut On { fr, z: f64::MAX }),
            Item::Dad => self.dad.draw(&s, true, &mut On { fr, z: f64::MAX }),
            Item::Cones => {
                let turn = self.turn(p, foe, f.t);
                self.cones.draw(
                    &s,
                    turn,
                    &mut On {
                        fr,
                        z: s.depth(foe) + 0.012,
                    },
                );
            }
            Item::Loose => self.cones.flying(
                &s,
                &mut On {
                    fr,
                    z: s.depth(foe) - 0.3,
                },
            ),
            Item::Behind(kk) => {
                if let Some((face, up)) = self.worn(&s, kk) {
                    let b = gear::bandana(&s, kk, face, up);
                    let mut paper = b.paper();
                    b.behind(&mut paper);
                    paper.outline();
                    paper.lay(&mut On {
                        fr,
                        z: s.depth(kk) + 0.01,
                    });
                }
            }
            Item::Before(kk) => self.before(
                &s,
                kk,
                &mut On {
                    fr,
                    z: s.depth(kk) - 0.01,
                },
            ),
            Item::Crescent => {
                if f.in_fight
                    && let Some(m) = self.mallet(&s)
                    && let Some(c) = gear::crescent(&s, m.m.head, m.m.r)
                {
                    c.lay(&mut On { fr, z: m.z + 0.005 });
                }
            }
            Item::Mallet => {
                if let Some(m) = self.mallet(&s) {
                    m.draw(&mut On { fr, z: m.z });
                }
            }
        }
    }

    /// What of the bandanas, the eyes, the mallet and of its turns stands in front of the balls' health rings.
    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        let s = self.scene(p, f);
        let mut seen = Seen {
            depth,
            z: f64::MIN,
            out: Vec::new(),
        };
        for (_, a) in self.acts(p, f.t) {
            a.front(&s, &mut seen);
        }
        for kk in 0..2 {
            seen.z = s.depth(kk) - 0.01;
            self.before(&s, kk, &mut seen);
        }
        if let Some(m) = self.mallet(&s) {
            seen.z = m.z;
            m.draw(&mut seen);
        }
        seen.out
    }

    /// Over the finished ring.
    pub(super) fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if self.acts(p, f.t).next().is_none() {
            return;
        }
        let draw = |arr: &mut Img<f32>| {
            let s = self.scene(p, f);
            for (_, a) in self.acts(p, f.t) {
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

    /// Over the health rings, only under the number in the ball.
    pub(super) fn after_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>) {
        let t = Self::clock(p, f.t);
        if !self.acts(p, f.t).any(|(_, a)| a.tops(t)) {
            return;
        }
        let s = self.scene(p, f);
        for (_, a) in self.acts(p, f.t).filter(|(_, a)| a.tops(t)) {
            a.top(&s, img);
        }
    }

    /// The little star, over the names and the banners too: it hangs where they come in, so it is hoisted while one of its
    /// fighter's banners is up, and when the fight is over, so that the words can be read.
    pub(super) fn over_ui(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>) {
        let s = self.scene(p, f);
        if !self.taken(&s, Thing::LittleStar) {
            let g = &p.show.grid;
            let up = pop(((f.t - p.t_ko) / 0.4).clamp(0.0, 1.0));
            let down = ss(g.t_reassemble - 0.1, g.t_reassemble + 0.5, f.t);
            let up = (up * (1.0 - down)).max(self.hung.aside(f.t));
            self.hung.draw(img, f.cam, s.t, s.beat, up);
        }
        self.finale.photo(&s, img);
    }
}
