//! The reworked Bass Clarinet (its second form), drawn: THE PRIMA BALLERINA. A heavy ball in a stiff tutu on one leg, whose
//! toe is its floor peg, and it dances superbly. What each move draws is its own ([`Act`]: `toe.rs`, `catch.rs` and the big
//! ones); its body is in `body.rs`, the drawing board in `lay.rs`; here is who is in front of whom.
//!
//! Its form 1 is `look.rs` and `bold.rs`; `look.rs` hands every hook on to here when the fight is fought in form 2.

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::bold::HitSize;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Phase, Pic};
use bf_picture::post;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

mod act;
mod before;
mod body;
mod catch;
mod drapes;
pub(super) mod finale;
mod fir;
mod lay;
mod nut;
pub(super) mod panel;
/// The Vibraphone's drawing kit: pixels, lines, words, dust, stars.
#[path = "../vibraphone/draw.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod pen;
#[cfg(test)]
mod sheet;
mod soldier;
mod timber;
mod toe;

use act::{Act, Ball, Left, Place, Poses, Scene};
use body::{Body, Part};
use lay::Lay;
use pen::W2;

/// Its big blows: flashbulbs, sparks, a glow.
pub(super) const BIG: &[&str] = &["leap", "splat", "bonk", "pratfall", "crack", "thwack", "timber"];

/// How big one of its hits pops.
pub(super) fn hit_size(how: &str, by_damage: HitSize) -> HitSize {
    match how {
        "twirl" | "frill" | "bcrope" | "bauble" | "ribbon" => HitSize::Tap,
        "tock" | "teeth" => HitSize::Solid,
        _ if BIG.contains(&how) => HitSize::Heavy,
        _ => by_damage.max(HitSize::Solid),
    }
}

/// What it hands the painter.
enum Item {
    /// Layer `.1` of its move `.0`.
    Act(usize, u32),
    /// A part of its body, at this depth.
    Body(Lay, f64),
}

/// The second form's look.
#[derive(Default)]
pub struct Prima {
    /// Its side.
    k: usize,
    poses: Poses,
    toe: toe::Toe,
    catch: catch::Catch,
    nut: nut::Nut,
    timber: timber::Timber,
    before: before::Before,
    finale: finale::Finale,
}

/// How deep the ring-frame point `q` at height `h` lies, as the painter sorts.
fn deep(cam: &Cam, q: W2, h: f64) -> f64 {
    cam.depth(&[to_world(q[0], q[1], h)])[0]
}

/// How deep a ball is painted.
fn ball_deep(cam: &Cam, st: &BallState) -> f64 {
    deep(cam, st.p, st.paint_h.unwrap_or(R + st.lift)) - st.air_bias
}

/// Whether the second form's ACCORDION has folded its ball up: it draws all of it itself then, and there is no dancer.
fn folded(st: &BallState) -> bool {
    st.scale < 0.05
}

/// How far before and behind the middle of its ball the two halves of its body are painted.
const SKIRT: f64 = 0.02;

/// Where a ball's own spot on the floor is kept when it is drawn beside it.
const SPOT: [&str; 2] = ["prima_x", "prima_z"];
/// Kept with it when it has no shadow of its own.
const BARE: &str = "prima_bare";

impl Prima {
    /// The look of the Bass Clarinet on side `k`, if this fight is fought in its second form.
    pub fn of(p: &PictureCtx, k: usize) -> Option<Prima> {
        let mine = |e: &&Event| e.who() == Some(k);
        if !(p.bold && p.rec.events.iter().filter(mine).any(|e| e.kind == "bc_pose")) {
            return None;
        }
        let mut t = Prima { k, ..Prima::default() };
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
        for e in &events {
            t.poses.read(e);
        }
        for a in t.all_mut() {
            for e in &events {
                a.read(e);
            }
            a.finish(p, k);
        }
        Some(t)
    }

    /// Its moves, in the order they lie on each other. The specials are asked first ([`Prima::first`]).
    fn all(&self) -> [&dyn Act; 6] {
        [
            &self.toe,
            &self.catch,
            &self.nut,
            &self.timber,
            &self.before,
            &self.finale,
        ]
    }

    fn all_mut(&mut self) -> [&mut dyn Act; 6] {
        [
            &mut self.toe,
            &mut self.catch,
            &mut self.nut,
            &mut self.timber,
            &mut self.before,
            &mut self.finale,
        ]
    }

    /// The first of its moves, the end and the specials before the standard attack, that has something to say.
    fn first<T>(&self, ask: impl Fn(&dyn Act) -> Option<T>) -> Option<T> {
        self.all().into_iter().rev().find_map(ask)
    }

    /// From the bell on.
    fn on(&self, p: &PictureCtx, t: f64) -> bool {
        t >= p.show.grid.t_doors.0
    }

    /// The moment `t` with the balls' spots at `at`.
    fn scene<'a>(&'a self, p: &'a PictureCtx, t: f64, at: [W2; 2]) -> Scene<'a> {
        let phase = if t < p.show.grid.t_fight {
            Phase::Rev
        } else if t < p.t_hs {
            Phase::Fight
        } else {
            Phase::Tail
        };
        let mut s = Scene {
            p,
            cam: p.camera(t),
            k: self.k,
            t: p.fx_clock(t),
            now: t,
            phase,
            beat: p.show.grid.beat,
            me: at[self.k],
            foe: at[1 - self.k],
            pose: self.poses.at(t.min(p.t_ko)),
            poses: &self.poses,
            foe_ball: Ball::up(0.0),
            aloft: false,
            left: None,
        };
        if phase != Phase::Fight {
            (s.pose.me_z, s.pose.foe_z) = (0.0, 0.0);
        }
        if phase == Phase::Tail {
            let end = self.scene(p, p.t_ko, p.p_ko);
            s.left = Some(Left {
                at: end.me,
                z: end.pose.me_z,
                body: self.body(&end),
            });
        }
        for a in self.all() {
            a.stage(&mut s);
        }
        s.foe_ball = self
            .first(|a| a.ball(&s, false))
            .unwrap_or_else(|| Ball::up(s.pose.foe_z));
        s
    }

    /// The moment of a frame.
    fn scene_of<'a>(&'a self, p: &'a PictureCtx, f: &FrameCtx<'_>) -> Scene<'a> {
        let at = [0, 1].map(|kk| {
            let st = &f.fs[kk];
            match SPOT.map(|key| st.extra.get(key).copied()) {
                [Some(x), Some(z)] => [x, z],
                _ => st.p,
            }
        });
        self.scene(p, f.t, at)
    }

    /// How it stands now; `None`: it is a plain ball.
    fn body(&self, s: &Scene<'_>) -> Option<Body> {
        let mut b = self.first(|a| a.body(s)).unwrap_or_else(|| {
            let lost = s.phase == Phase::Tail && s.p.lose == self.k;
            (!lost).then(|| toe::walk(s))
        })?;
        for a in self.all() {
            a.dress(s, &mut b);
        }
        if s.now < s.p.show.grid.t_fight + 0.85 || s.now >= s.p.t_hs {
            // (without its health ring its ball is smaller, and the tiara sits on the glass)
            let (sin, cos) = (dmath::sin(b.tiara.turn), dmath::cos(b.tiara.turn));
            b.tiara.off.0 -= 6.5 * sin;
            b.tiara.off.1 += 6.5 * cos;
        }
        Some(b)
    }

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase) {
        if phase == Phase::Tail && kk == p.lose {
            if kk != self.k || !self.finale.whole(p, t) {
                // (it lies in pieces)
                return;
            }
            st.shattered = false;
            st.vis = true;
            st.scale = 1.0;
            st.glow = 0.9 * (1.0 - pen::ss(p.t_hs, p.t_hs + 0.4, t));
        }
        if t < p.show.grid.t_doors.0 {
            return;
        }
        let mut at = [st.p; 2];
        if phase == Phase::Fight {
            at[1 - kk] = p.run.p(p.sim_i(t.min(p.t_ko)), 1 - kk);
        }
        let s = self.scene(p, t, at);
        for (key, v) in SPOT.iter().zip(st.p) {
            st.extra.insert((*key).to_string(), v);
        }
        if kk == self.k {
            if folded(st) {
                return;
            }
            let own = self.first(|a| a.ball(&s, true));
            if own.is_some_and(|b| b.hidden) {
                st.vis = false;
                return;
            }
            let Some(b) = self.body(&s) else { return };
            let q = s.place(&b);
            st.p = [s.me[0] + q.off[0], s.me[1] + q.off[1]];
            st.lift = st.lift.max(q.lift);
            st.scale *= q.scale;
            st.paint_h = Some(R + s.pose.me_z);
            st.air_bias = st
                .air_bias
                .max(own.map_or(if s.pose.me_z > 0.02 { 0.6 } else { 0.0 }, |b| b.near));
            if (b.sx, b.sy) != (1.0, 1.0) {
                (st.sx, st.sy) = (Some(b.sx), Some(b.sy));
            }
            return;
        }
        let b = s.foe_ball;
        if b.hidden {
            st.vis = false;
            return;
        }
        if b.shadeless {
            st.extra.insert(BARE.to_string(), 1.0);
        }
        st.p = [s.foe[0] + b.off[0], s.foe[1] + b.off[1]];
        st.lift = st.lift.max(b.lift);
        if (b.sx, b.sy) != (1.0, 1.0) {
            (st.sx, st.sy) = (Some(b.sx), Some(b.sy));
        }
        st.scale *= b.scale;
        st.air_bias = st.air_bias.max(b.near);
    }

    /// Whether the piece of the other's ball at `at` (ring-frame x, height, ring-frame z) is behind its curtain or under its
    /// roses.
    pub(super) fn hides_shard(&self, p: &PictureCtx, cam: &Cam, at: V3, t: f64) -> bool {
        if t < p.t_hs {
            return false;
        }
        let s = self.scene(p, t, [[0.0; 2]; 2]);
        let q = [at[0], at[2]];
        self.finale.hides(&s, pen::px(cam, q, at[1]), deep(cam, q, at[1]))
    }

    /// How far a ball's instrument has turned over (degrees).
    pub(super) fn roll(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64) -> f64 {
        let [Some(x), Some(z)] = SPOT.map(|key| st.extra.get(key).copied()) else {
            return 0.0;
        };
        let mut at = [[x, z]; 2];
        if t >= p.show.grid.t_fight && t < p.t_hs {
            at[1 - kk] = p.run.p(p.sim_i(t.min(p.t_ko)), 1 - kk);
        }
        let s = self.scene(p, t, at);
        let turn = if kk == self.k {
            self.body(&s).map_or(0.0, |b| b.lean + b.bend)
        } else {
            s.foe_ball.turn
        };
        // (every turn is drawn once and kept: in steps)
        -(turn.to_degrees() / 5.0).round() * 5.0
    }

    /// Whether ball `kk` has no shadow of its own: up on its toe its skirt throws one, right under it, and an enemy on its
    /// own two feet throws one there ([`Ball::shadeless`]).
    pub(super) fn shadeless(&self, p: &PictureCtx, kk: usize, st: &BallState) -> bool {
        // (its own spot is kept only while it dances)
        if !st.extra.contains_key(SPOT[0]) || p.looks.is_empty() {
            return false;
        }
        if kk == self.k {
            st.paint_h.is_some()
        } else {
            st.extra.contains_key(BARE)
        }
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
                a.rope_give(p, s, y, p.fx_clock(t), u, disp);
            }
        }
    }

    pub(super) fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        if t >= p.t_hs {
            // (its own end is not the place for numbers)
            return kk == self.k && t < p.show.grid.t_glide + 0.35;
        }
        if t < p.show.grid.t_fight {
            return false;
        }
        let i = p.sim_i(t.min(p.t_ko));
        let s = self.scene(p, t, [p.run.p(i, 0), p.run.p(i, 1)]);
        self.all().iter().any(|a| a.hides_hp(&s, kk == self.k))
    }

    /// How deep the crowd bows, or how high it jumps for joy (`up`).
    pub(super) fn crowd(&self, p: &PictureCtx, t: f64, up: bool) -> Option<f64> {
        if t < p.show.grid.t_fight {
            return None;
        }
        let t = p.fx_clock(t);
        let most = (self.all().iter())
            .map(|a| if up { a.crowd_up(t) } else { a.crowd_bow(t) })
            .fold(0.0, f64::max);
        (most > 0.0).then_some(most)
    }

    pub(super) fn paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        if !self.on(p, c.t) {
            return;
        }
        let at = [0, 1].map(|kk| match SPOT.map(|key| c.fs[kk].extra.get(key).copied()) {
            [Some(x), Some(z)] => [x, z],
            _ => c.fs[kk].p,
        });
        let s = self.scene(p, c.t, at);
        for a in self.all() {
            a.paint(&s, col, ic, c);
        }
    }

    /// Its body's parts and how deep each lies: behind its ball, before it, and its shoe on whom it meets.
    fn parts(&self, s: &Scene<'_>, f: &FrameCtx<'_>) -> Vec<(Part, f64)> {
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        if !me.vis || me.shattered || folded(me) {
            return Vec::new();
        }
        let Some(b) = self.body(s) else { return Vec::new() };
        let (z, zf) = (ball_deep(&s.cam, me), ball_deep(&s.cam, foe));
        let mut out = vec![(Part::Back, z + SKIRT), (Part::Front, z - SKIRT)];
        if s.phase == Phase::Fight && s.pose.out > 0.5 && !b.behind && matches!(s.pose.mode, 2..=5) {
            out.push((Part::Shoe, z.min(zf) - 0.03));
        }
        out
    }

    fn drawn(&self, s: &Scene<'_>, part: Part) -> Lay {
        self.body(s).map_or_else(Lay::new, |b| {
            let Place { board, .. } = s.place(&b);
            b.draw(&board, part)
        })
    }

    pub(super) fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut items: Vec<(f64, Payload)> = Vec::new();
        if !self.on(p, f.t) {
            return items;
        }
        let s = self.scene_of(p, f);
        // (the painter keeps the order of what lies equally deep)
        for (i, a) in self.all().into_iter().enumerate() {
            for (d, layer) in a.layers(&s) {
                items.push((d, Box::new(Item::Act(i, layer))));
            }
        }
        for (part, z) in self.parts(&s, f) {
            items.push((z, Box::new(Item::Body(self.drawn(&s, part), z))));
        }
        items
    }

    pub(super) fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        match payload.downcast_ref::<Item>() {
            Some(Item::Body(l, z)) => l.on_frame(fr, *z),
            Some(&Item::Act(i, layer)) => {
                let s = self.scene_of(p, f);
                let mut arr = fr.array();
                self.all()[i].draw(&s, layer, &mut arr);
                // (`Frame::set_array` without its way through `f64`: there are up to a dozen of these a frame)
                for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
                    *b = *a as u8;
                }
            }
            None => {}
        }
    }

    /// The skirt's front lies over its own health ring, and what is nearer than the enemy over the enemy's.
    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        if !self.on(p, f.t) {
            return Vec::new();
        }
        let s = self.scene_of(p, f);
        let mut out = Vec::new();
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        let nearer = ball_deep(&s.cam, me) - SKIRT < ball_deep(&s.cam, foe);
        let own = self.body(&s).map(|b| s.place(&b).board.c);
        let near = |c: Option<(f64, f64)>, x: i32, y: i32| {
            c.is_some_and(|c| {
                let (dx, dy) = (f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1);
                dx * dx + dy * dy < 33.0 * 33.0
            })
        };
        let foe_c = foe.vis.then(|| s.foe_px());
        for (part, z) in self.parts(&s, f) {
            self.drawn(&s, part).each(|x, y, _| {
                let i = y as usize * W + x as usize;
                let shown = depth.px(i % W, i / W)[0] >= z as f32 - 1e-3;
                let keep = match part {
                    Part::Back => nearer && near(foe_c, x, y) && !near(own, x, y),
                    Part::Front => nearer || !near(foe_c, x, y),
                    Part::Shoe => true,
                };
                if shown && keep {
                    out.push(i);
                }
            });
        }
        // who is carried, or falls past, has the other's health ring behind its glass
        let glass = [(me, own), (foe, foe_c)];
        let (near_c, far_c) = if ball_deep(&s.cam, me) < ball_deep(&s.cam, foe) {
            (glass[0], glass[1])
        } else {
            (glass[1], glass[0])
        };
        if let ((st, Some(c)), (_, Some(o))) = (near_c, far_c)
            && (c.0 - o.0).abs().max((c.1 - o.1).abs()) < 56.0
            && st.vis
        {
            let r = pen::ppu(&s.cam, st.p, R + st.lift) * R * st.scale - 1.0;
            let (rx, ry) = (r * st.sx.unwrap_or(1.0), r * st.sy.unwrap_or(1.0));
            for y in (c.1 - ry).max(0.0) as usize..((c.1 + ry).max(0.0) as usize).min(H) {
                for x in (c.0 - rx).max(0.0) as usize..((c.0 + rx).max(0.0) as usize).min(W) {
                    let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
                    if dx * dx + dy * dy < 1.0 {
                        out.push(y * W + x);
                    }
                }
            }
        }
        for a in self.all() {
            for l in a.covers(&s) {
                l.each(|x, y, _| out.push(y as usize * W + x as usize));
            }
        }
        out
    }

    /// Takes the dark at the top of the hall off what a move has drawn up there, and off whoever is before it; and lays the
    /// dark on everything else when a move wants the light down.
    fn brighten(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let s = self.scene_of(p, f);
        let lit: Vec<Lay> = self.all().iter().flat_map(|a| a.bright(&s)).collect();
        let night = self.first(|a| a.night(&s)).filter(|n| n.dark > 0.01);
        if night.is_none() && lit.iter().all(Lay::is_empty) {
            return;
        }
        let mut on = vec![false; W * H];
        let own = self.parts(&s, f).into_iter().map(|(part, _)| self.drawn(&s, part));
        for l in lit.into_iter().chain(own) {
            l.each(|x, y, _| on[y as usize * W + x as usize] = true);
        }
        for d in drawn {
            let st = &f.fs[d.k];
            let (rx, ry) = (d.rp * st.sx.unwrap_or(1.0) + 1.0, d.rp * st.sy.unwrap_or(1.0) + 1.0);
            let c = (d.s.0, d.s.1 + d.rp * (1.0 - st.sy.unwrap_or(1.0)));
            pen::round(c, rx, ry, |x, y, _| {
                if x < W as i64 && y < H as i64 {
                    on[y as usize * W + x as usize] = true;
                }
            });
        }
        // (the two tables of the ring's own last step)
        let (vig, scrim) = (
            post::vignette(0.45, 0.55, 0.5, 0.47),
            post::top_scrim(0.45, 100.0, 90.0),
        );
        for (i, _) in on.iter().enumerate().filter(|(_, on)| **on) {
            let k = 1.0 / (vig.data[i] * scrim.data[i]).max(0.2);
            img.set(i, img.at(i).map(|v| (v * k).min(255.0)));
        }
        let Some(n) = night else { return };
        for (i, _) in on.iter().enumerate().filter(|(_, on)| !**on) {
            let (x, y) = ((i % W) as f64 + 0.5 - n.at.0, (i / W) as f64 + 0.5 - n.at.1);
            let far = (x / n.wide.0) * (x / n.wide.0) + (y / n.wide.1) * (y / n.wide.1);
            // (the spot in two hard steps, and its beam over it)
            let beam = y < 0.0 && x.abs() < n.wide.0 * (1.0 + 0.8 * y / n.at.1.max(1.0));
            let left = if far < 1.0 {
                continue;
            } else if far < 1.25 {
                0.72
            } else if beam {
                0.5
            } else {
                0.3
            };
            let k = 1.0 - n.dark * (1.0 - left);
            img.set(i, img.at(i).map(|v| v * k));
        }
    }

    /// Over the finished ring, under the health rings.
    pub(super) fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if !self.on(p, f.t) {
            return;
        }
        self.brighten(p, img, f, drawn);
        let draw = |arr: &mut Img<f32>| {
            let s = self.scene_of(p, f);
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

    /// Over the health rings and the hits' numbers.
    pub(super) fn after_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>) {
        if !self.on(p, f.t) {
            return;
        }
        let mut arr = Img::<f32>::new(img.w, img.h, img.c);
        for (a, b) in arr.data.iter_mut().zip(&img.data) {
            *a = f32::from(*b);
        }
        let s = self.scene_of(p, f);
        for a in self.all() {
            a.top(&s, &mut arr);
        }
        for (a, b) in arr.data.iter().zip(&mut img.data) {
            // (a cast stops at 0 and 255 by itself)
            *b = (a + 0.5) as u8;
        }
    }
}
