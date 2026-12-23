//! The TROMBONE's second form, THE ARTIST (design `docs/studio/2026-12-23-trombone-rework-design.md`): it paints its
//! masterpiece on the ring floor, and the enemy is the brush. The ball it always was, a flat crimson beret, and one giant
//! paintbrush whose handle is the trombone's slide.
//!
//! What each move draws is its own ([`Act`]: `standard.rs`, `face.rs`, `hole.rs`, `train.rs`), what it wears and holds is
//! `gear.rs`, the paint is `paint.rs`, what is painted in one fight `masterpiece.rs`, the end `finale.rs`; here is who is in
//! front of whom. `TromboneLook` hands its frames over to [`Artist`] when the recording is one of this form's.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

mod act;
mod card;
mod face;
mod finale;
mod gear;
mod hole;
/// The Vibraphone's drawing kit: pixels, polygons, words, puffs.
#[path = "../vibraphone/draw.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod kit;
mod masterpiece;
/// The Alto Clarinet's painter of solids.
#[path = "../alto_clarinet/mesh.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod mesh;
mod paint;
mod standard;
mod train;

use act::{Act, Ball, Poses, Scene};
use face::Face;
use gear::{Beret, Brush};
use hole::Hole;
use kit::ss;
use mesh::Sheet;
use paint::Floor;
use standard::{Standard, write_back};
use train::Train;

/// What it hands the painter.
enum Item {
    /// Layer `.1` of its move `.0`.
    Act(usize, u32),
    /// The brush's shadow, on the floor.
    Shadow,
    /// The brush and the beret.
    Gear,
    /// The end: the frame on the floor; the edge of the loser that lies in it.
    Frame,
    Pancake,
}

/// THE ARTIST.
#[derive(Clone, Debug, Default)]
pub(super) struct Artist {
    /// Whether the recording is this form's.
    pub(super) on: bool,
    /// Its side.
    k: usize,
    poses: Poses,
    floor: Floor,
    standard: Standard,
    face: Face,
    hole: Hole,
    train: Train,
}

/// Its half of the VS card.
pub(super) fn panel(base: &mut bf_picture::img::RgbF) {
    card::panel(base);
}

/// What it does to the enemy there.
pub(super) fn sticker(own: usize, layout: &bf_picture::title::layout::Layout) -> bf_picture::title::Sticker {
    card::sticker(own, layout)
}

impl Artist {
    pub(super) fn setup(p: &PictureCtx, k: usize) -> Artist {
        let mut me = Artist { k, ..Artist::default() };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            me.poses.read(e);
        }
        if me.poses.is_empty() {
            return me;
        }
        me.on = true;
        let acts: [&mut dyn Act; 4] = [&mut me.face, &mut me.hole, &mut me.train, &mut me.standard];
        for a in acts {
            for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
                a.read(e);
            }
            a.finish(p, k);
        }
        me.floor = masterpiece::build(p, k, p.show.grid.beat);
        me
    }

    /// Its moves, in the order they lie on each other.
    fn all(&self) -> [&dyn Act; 4] {
        [&self.face, &self.hole, &self.train, &self.standard]
    }

    /// The moves that are on at `t`: from the bell until the hit that ends it, and then as long as each needs to clear away
    /// what it has in the ring ([`Act::lasts`]).
    fn acts(&self, p: &PictureCtx, t: f64) -> impl Iterator<Item = (usize, &dyn Act)> {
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
        if own && pose.gone {
            return Ball::hidden();
        }
        self.all()
            .iter()
            .find_map(|a| a.ball(p, t, own, &pose))
            .unwrap_or_else(|| Ball::up(if own { pose.me_z } else { pose.foe_z }))
    }

    /// The brush in its hand, if it has one now.
    fn brush(&self, s: &Scene<'_>) -> Option<Brush> {
        let grid = &s.p.show.grid;
        if s.f.t < grid.t_fight - 0.8 || s.f.t > grid.t_glide || !s.f.fs[self.k].vis {
            return None;
        }
        let col = self.floor.palette.at(s.pose.paint).wet;
        let b = self.standard.held(s, col);
        let mut b = match self.acts(s.p, s.f.t).find_map(|(_, a)| a.brush(s, b)) {
            Some(b) => b?,
            None => b,
        };
        if s.f.t >= s.p.t_hs {
            b = finale::brush(s, b, self.floor.palette.at(3).wet);
        }
        // (it falls with its ball, and is as small as that)
        let here = kit::ss(grid.t_fight - 0.8, grid.t_fight - 0.5, s.f.t)
            * (1.0 - ss(grid.t_glide - 0.3, grid.t_glide, s.f.t));
        let k = s.f.fs[self.k].scale * here;
        if k < 0.05 {
            return None;
        }
        if k < 0.98 {
            b.tip *= k;
            b.butt *= k;
            b.head *= k;
            b.h *= k;
        }
        Some(b)
    }

    /// The beret on its head.
    fn beret(&self, s: &Scene<'_>) -> Option<Beret> {
        let (late, mut up) = self
            .acts(s.p, s.f.t)
            .map(|(_, a)| a.hat(s.t))
            .find(|h| *h != (0.0, 0.0))
            .unwrap_or_default();
        // (it goes with the head)
        let mut tilt = 0.0;
        if s.f.t >= s.p.t_hs {
            if self.k == s.p.win {
                let m = finale::manners(s.p, s.f.t);
                tilt = m.0;
                up += standard::DOFF * m.1 - 4.0 * m.2;
            }
        } else if matches!(s.pose.mode, 0..=3) {
            tilt = self.standard.tilt(s.t);
        }
        // (it may be behind its ball: then it is where that was)
        let was = (late > 0.0).then(|| {
            let mut st = s.f.fs[self.k].clone();
            let b = self.ball_at(s.p, self.k, s.t - late);
            st.p = b.at.unwrap_or_else(|| s.was(self.k, s.t - late));
            (st.lift, st.scale) = (b.lift, b.scale);
            (st.sx, st.sy) = (Some(b.sx), Some(b.sy));
            st
        });
        let st = was.as_ref().unwrap_or(&s.f.fs[self.k]);
        if !st.vis || st.scale < 0.06 {
            return None;
        }
        let c = kit::px(s.cam(), st.p, R + st.lift);
        let r = s.ball_r(st.p) * st.scale;
        // it hangs to the side the brush does not point to, and jumps when its ball is squashed
        let d = kit::dirv(s.pose.th);
        let side = if d[0] - d[1] > 0.0 { -1.0 } else { 1.0 };
        let (sx, sy) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        let nod = if s.pose.mode == 0 {
            0.06 * dmath::sin(PI * s.t / s.beat)
        } else {
            0.0
        };
        let high = r * sy + 1.5 + up;
        Some(Beret {
            at: (c.0 + high * dmath::sin(tilt), c.1 - high * dmath::cos(tilt)),
            th: nod - 0.05 * side + tilt,
            k: st.scale * (0.5 + 0.5 * sx),
            flat: 1.0,
            side,
        })
    }

    fn gear(&self, s: &Scene<'_>) -> (Sheet, Option<Beret>) {
        let mut sheet = Sheet::new();
        if let Some(b) = self.brush(s) {
            b.onto(s.cam(), &mut sheet);
        }
        (sheet, self.beret(s))
    }

    /// How deep ball `st` is.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], R + st.lift)])[0]
    }

    // ------------------------------------------------------------ the look's hooks

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, gl: f64) {
        if phase == Phase::Tail && self.k == p.win {
            finale::state(p, kk, st, t, gl);
        }
        if phase == Phase::Tail && kk == p.win && t < p.t_hs + 0.5 {
            // whoever won was in the air: it comes down, it does not drop out of the picture
            let b = self.ball_at(p, kk, p.t_ko);
            let left = 1.0 - ss(p.t_hs, p.t_hs + 0.5, t);
            st.lift = st.lift.max(b.lift * left);
            st.p = kit::lerp2(st.p, b.at.unwrap_or(p.p_ko[kk]), left);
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
        if b == Ball::up(0.0) {
            return;
        }
        if let Some(q) = b.at {
            st.p = q;
        }
        st.lift = st.lift.max(b.lift);
        if (b.sx, b.sy) != (1.0, 1.0) {
            st.sx = Some(b.sx);
            st.sy = Some(b.sy);
        }
        st.scale *= b.scale;
        st.air_bias = st.air_bias.max(b.near);
    }

    /// Who flies turns over.
    pub(super) fn turn(&self, p: &PictureCtx, kk: usize, t: f64) -> f64 {
        if t >= p.t_hs && self.k == p.win && kk == p.lose {
            return finale::turn(p, t);
        }
        if t >= p.t_hs && self.k == p.win && kk == self.k {
            return finale::manners(p, t).0;
        }
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return 0.0;
        }
        self.ball_at(p, kk, t.min(p.t_ko)).turn
    }

    /// Whose instrument is squeezed with its ball: the enemy's, by everything that is done to it.
    pub(super) fn squeezes(&self, kk: usize) -> bool {
        kk != self.k
    }

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        self.all().iter().find_map(|a| a.shake(e))
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        self.all().iter().find_map(|a| a.rope(e))
    }

    pub(super) fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        // (a pancake with a moustache has no number)
        if t >= p.t_hs && self.k == p.win && kk == p.lose && t < finale::away(p) + 0.9 {
            return true;
        }
        self.acts(p, t)
            .any(|(_, a)| a.hides_hp(Self::clock(p, t), kk == self.k))
    }

    pub(super) fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let t = Self::clock(p, c.t);
        self.floor.paint(col, c, t, p.show.grid.beat);
        let now = CanvasCtx { t, ..*c };
        for (_, a) in self.acts(p, c.t) {
            a.paint(p, self.k, col, ic, &now);
        }
    }

    pub(super) fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut items: Vec<(f64, Payload)> = Vec::new();
        let s = self.scene(p, f);
        if f.t >= p.t_hs {
            items.push((f64::MAX, Box::new(Item::Frame)));
            if self.k == p.win {
                items.push((finale::pancake_depth(&s), Box::new(Item::Pancake)));
            }
        }
        items.push((f64::MAX, Box::new(Item::Shadow)));
        // (the painter keeps the order of what lies equally deep)
        for (i, a) in self.acts(p, f.t) {
            for (d, layer) in a.layers(&s) {
                items.push((d, Box::new(Item::Act(i, layer))));
            }
        }
        let near =
            f.fs.iter()
                .filter(|st| st.vis)
                .map(|st| Self::depth(f.cam, st) - st.air_bias)
                .fold(f64::MAX, f64::min);
        if near < f64::MAX {
            items.push((near - 0.02, Box::new(Item::Gear)));
        }
        items
    }

    pub(super) fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let s = self.scene(p, f);
        match *item {
            Item::Act(i, layer) => self.all()[i].draw(&s, layer, fr),
            Item::Frame => finale::floor(&s, fr),
            Item::Pancake => finale::pancake(&s, fr),
            Item::Shadow => {
                if let Some(b) = self.brush(&s) {
                    let mut arr = fr.array();
                    b.shadow(f.cam, &mut arr, 0.62);
                    write_back(&arr, fr);
                }
            }
            Item::Gear => {
                let (sheet, beret) = self.gear(&s);
                sheet.lay(fr);
                if let Some(b) = beret {
                    b.lay(fr, Self::depth(f.cam, &f.fs[self.k]) - 0.8);
                }
            }
        }
    }

    /// What of its brush and its beret stands in front of the balls' health rings.
    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        if f.t < p.show.grid.t_fight - 0.8 {
            return Vec::new();
        }
        let s = self.scene(p, f);
        let (sheet, beret) = self.gear(&s);
        let mut out = gear::covers(&sheet, depth);
        if let Some(b) = beret {
            out.extend(
                b.pixels()
                    .iter()
                    .map(|q| q.1 as usize * bf_picture::config::W + q.0 as usize),
            );
        }
        out
    }

    /// Over the finished ring.
    pub(super) fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.t < p.show.grid.t_fight - 0.75 {
            // (the VS card's moustache is still on it)
            let st = &f.fs[1 - self.k];
            if let Pic::F32(arr) = img
                && f.t < p.show.grid.t_fight - 0.8
                && st.vis
            {
                let c = kit::px(f.cam, st.p, R + st.lift);
                finale::moustache(arr, (c.0, c.1 + 3.0), 0.72 * R * kit::ppu(f.cam, st.p, R), 1.0);
            }
            return;
        }
        let draw = |arr: &mut Img<f32>| {
            let s = self.scene(p, f);
            for (_, a) in self.acts(p, f.t) {
                a.after(&s, arr, drawn);
            }
            finale::draw(&s, arr, self.floor.palette.at(3).wet);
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
        let mut arr = Img::<f32>::new(img.w, img.h, img.c);
        for (a, b) in arr.data.iter_mut().zip(&img.data) {
            *a = f32::from(*b);
        }
        let s = self.scene(p, f);
        for (_, a) in self.acts(p, f.t).filter(|(_, a)| a.tops(t)) {
            a.top(&s, &mut arr);
        }
        for (a, b) in arr.data.iter().zip(&mut img.data) {
            // (a cast stops at 0 and 255 by itself)
            *b = (a + 0.5) as u8;
        }
    }
}
