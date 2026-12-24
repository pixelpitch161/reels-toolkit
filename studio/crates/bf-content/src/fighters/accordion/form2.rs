//! The ACCORDION's second form (design `docs/studio/2026-12-23-accordion-rework-design.md`): it hugs its enemy into
//! an accordion, and then it plays him. The magenta ball it always was, and its two halves are two big flat hands on
//! pleated arms: a board of piano keys, a board of buttons.
//!
//! Who does what in a frame: `body.rs` has its arms and its boards, `foe.rs` its enemy folded, `hug.rs` the squeeze
//! and the tune, `dolls.rs`, `stairs.rs` and `big.rs` its three specials, `end.rs` the end, `fold.rs` a picture
//! folded like a bellows (the VS card, the whole video), `px.rs` the pixels and the pleats, `pose.rs` what the engine
//! says. Here is who is in front of whom. `AccordionLook` hands its frames over to [`Form2`] when the recording is
//! one of this form's.

use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;
use bf_picture::ui::{HudPart, HudSide};

mod big;
mod body;
mod dolls;
mod end;
mod foe;
mod fold;
mod hug;
/// The Vibraphone's drawing kit: places on the picture, curves, shapes.
#[path = "../vibraphone/draw.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod kit;
mod pose;
mod px;
mod stairs;

use big::Big;
use body::{Body, LIMP};
use dolls::Dolls;
use hug::Squeezes;
use kit::deep;
use pose::{Poses, Scene, doing, is};
use px::{INK, Layer};
use stairs::Stairs;

/// What it hands the painter.
enum Item {
    /// The marks on the floor where its hands will meet.
    Marks,
    /// Its ball, when there is no air in it.
    Limp,
    /// One of its arms, one of its boards.
    Arm(usize),
    Board(usize),
    /// Its enemy, folded.
    Foe,
    /// The paper dolls on both sides of him; the one that it wears.
    Dolls,
    Worn,
    /// The stairs, and what is on their near side.
    Stairs,
    Rail,
    /// What flies about when boards meet, and other small things of the squeeze.
    Bits,
}

/// The hugger.
#[derive(Clone, Debug, Default)]
pub(super) struct Form2 {
    /// Whether the recording is this form's.
    pub(super) on: bool,
    /// Its side.
    k: usize,
    poses: Poses,
    hugs: Squeezes,
    dolls: Dolls,
    stairs: Stairs,
    big: Big,
}

impl Form2 {
    pub(super) fn setup(p: &PictureCtx, k: usize) -> Form2 {
        let mut me = Form2 { k, ..Form2::default() };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            me.poses.read(e);
            me.hugs.read(e);
            me.dolls.read(e);
            me.stairs.read(e);
            me.big.read(e);
        }
        me.on = !me.poses.is_empty();
        me
    }

    fn scene<'a>(&self, p: &'a PictureCtx, f: &'a FrameCtx<'a>) -> Scene<'a> {
        let t = f.t.min(p.t_ko);
        let mut s = Scene {
            p,
            f,
            k: self.k,
            t: p.fx_clock(f.t),
            beat: p.show.grid.beat,
            me: f.fs[self.k].p,
            foe: f.fs[1 - self.k].p,
            pose: self.poses.me(t),
            his: self.poses.foe(t),
        };
        let alone = (s.fighting() && s.pose.doing == doing::ALONE)
            .then(|| self.hugs.alone(s.t, s.beat))
            .flatten();
        if let Some((much, rocks)) = alone {
            // both boards round its own front, whichever way it faces
            let side = 0.07 * rocks * std::f64::consts::FRAC_1_SQRT_2;
            let q = [s.me[0] + side, s.me[1] - side];
            let own = body::hang(&s, q, std::f64::consts::FRAC_PI_4, 0.50, 0.42, 0.22, 1.0);
            for (h, own) in s.pose.hands.iter_mut().zip(own) {
                *h = end::glide(*h, own, much);
            }
        }
        s
    }

    /// Whether its enemy is folded in this frame, so that this form draws him instead of his ball.
    fn folds(s: &Scene<'_>) -> bool {
        s.fighting() && !matches!(s.his.is, is::ROUND | is::DOLL | is::SHUT) && s.f.fs[1 - s.k].vis
    }

    // ------------------------------------------------------------ the look's hooks

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase == Phase::Tail {
            if kk != self.k && p.win == kk && end::own(p, self.k) {
                end::cuddled(p, st, t);
            }
            if kk == self.k && end::own(p, kk) {
                if p.win == kk {
                    end::state(p, st, t);
                } else {
                    end::beaten(p, kk, st, t);
                    self.limp(st, end::sag(p, t));
                }
            }
            return;
        }
        if phase != Phase::Fight {
            return;
        }
        let now = t.min(p.t_ko);
        if kk == self.k {
            let me = self.poses.me(now);
            st.lift = st.lift.max(me.z);
            if me.z > 0.02 {
                st.air_bias = st.air_bias.max(0.6);
            }
            if me.sag > 0.01 {
                self.limp(st, me.sag);
            } else if let Some((sx, sy)) = self.hugs.squash(now, p.show.grid.beat) {
                st.sx = Some(sx);
                st.sy = Some(sy);
            }
            return;
        }
        let his = self.poses.foe(now);
        if his.is == is::DOLL {
            let beat = p.show.grid.beat;
            let x = self.dolls.looks(now, beat) + 0.007 * self.dolls.tilts(now, beat);
            let x = x * std::f64::consts::FRAC_1_SQRT_2;
            st.p = [st.p[0] + x, st.p[1] - x];
        }
        if his.z > 0.0 {
            // (he alone jumps higher than his dolls)
            let more = if his.is == is::DOLL { 1.7 } else { 1.0 };
            st.lift = st.lift.max(more * his.z);
            st.air_bias = st.air_bias.max(0.6);
        }
        if !matches!(his.is, is::ROUND | is::DOLL) {
            // (too small to be drawn, and there all the same: his own look may still hide him)
            st.scale = 0.049;
            st.glow = 0.0;
        }
    }

    /// The air is out of it: its ball is drawn here, and not by the ring.
    fn limp(&self, st: &mut BallState, sag: f64) {
        if sag > 0.01 {
            st.extra.insert(LIMP.into(), sag);
            st.scale = 0.049;
            st.glow = 0.0;
        }
    }

    /// The roll of ball `kk`'s instrument: he sways as he dances with his paper dolls.
    pub(super) fn roll(&self, p: &PictureCtx, kk: usize, t: f64, roll: f64) -> f64 {
        if kk == self.k || self.poses.foe(t).is != is::DOLL {
            return roll;
        }
        roll + self.dolls.tilts(t, p.show.grid.beat)
    }

    /// The way its instrument is turned in its ball: always so that its keys are to be seen, wherever it is.
    pub(super) fn yaw(yaw: f64) -> f64 {
        66.0 + 0.4 * (yaw - 72.0)
    }

    /// How far its own instrument is tilted, in degrees: it rocks itself when nobody was there.
    pub(super) fn tips(&self, p: &PictureCtx, t: f64) -> f64 {
        if t > p.t_ko || self.poses.me(t).doing != doing::ALONE {
            return 0.0;
        }
        self.hugs.alone(t, p.show.grid.beat).map_or(0.0, |a| 16.0 * a.1)
    }

    pub(super) fn squeezes(&self, p: &PictureCtx, kk: usize) -> bool {
        kk == self.k || p.win == kk && end::own(p, self.k)
    }

    /// It has no health left to show, until everybody goes back to the corners.
    pub(super) fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        kk == self.k && p.win != kk && end::own(p, kk) && (p.t_hs..p.show.grid.t_glide).contains(&t)
    }

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "acc_clap" => Some(if e.i(5) == 2 { 1.0 } else { 1.6 }),
            "acc_snap" => Some(1.6),
            "acc_rope" => Some(if e.i(5) == 1 { 2.2 } else { 1.2 }),
            "accb_shut" | "accc_post" => Some(3.0),
            "accc_flop" => Some(0.9),
            _ => None,
        }
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        (e.who() == Some(self.k) && e.kind == "acc_rope").then(|| if e.i(5) == 1 { 1.2 } else { 0.7 })
    }

    pub(super) fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let s = self.scene(p, f);
        let mut items: Vec<(f64, Payload)> = Vec::new();
        let mut add = |d: f64, i: Item| items.push((d, Box::new(i)));
        if s.fighting() {
            add(f64::MAX, Item::Marks);
        }
        let folds = Form2::folds(&s);
        let his = if folds { foe::depth(&s) } else { deep(f.cam, s.foe, R) };
        if folds {
            add(his, Item::Foe);
        }
        if s.fighting() {
            if self.dolls.row(&s) {
                add(deep(f.cam, s.foe, R) + 0.02, Item::Dolls);
            }
            if let Some((back, front)) = self.stairs.depths(&s) {
                add(back, Item::Stairs);
                add(front, Item::Rail);
            }
        }
        if self.dolls.wears(f.t, p.show.grid.t_reassemble) && f.fs[self.k].vis {
            add(deep(f.cam, s.me, R) - f.fs[self.k].air_bias - 0.03, Item::Worn);
        }
        if f.fs[self.k].extra.contains_key(LIMP) {
            add(deep(f.cam, s.me, R), Item::Limp);
        }
        if let Some(b) = Body::of(&s).filter(|_| !(s.fighting() && self.big.shut(s.t))) {
            let ball = deep(f.cam, s.me, R + f.fs[self.k].lift) - f.fs[self.k].air_bias;
            for i in 0..2 {
                let hand = deep(f.cam, b.hands[i].at.p, R);
                // (a board that holds him is in front of him; its arm goes round behind its own ball if the board is
                // behind it)
                let holds = s.fighting() && b.holds && folds;
                let d = if holds { hand.min(his - 0.05) } else { hand };
                add(
                    0.5 * (ball + hand) + if hand > ball { 0.05 } else { -0.05 },
                    Item::Arm(i),
                );
                add(d - 0.05, Item::Board(i));
            }
        }
        if s.fighting() {
            add(f64::MIN, Item::Bits);
        }
        items
    }

    /// What is in front of its own health ring, or of its enemy's: who is folded, and the boards.
    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<usize> {
        let s = self.scene(p, f);
        if !s.fighting() {
            return Vec::new();
        }
        let ball = deep(f.cam, s.me, R + f.fs[self.k].lift);
        let folds = Form2::folds(&s);
        let mut l = Layer::new();
        if folds && foe::depth(&s) < ball {
            l = foe::layer(&s, &self.poses).0;
        }
        if let Some(b) = Body::of(&s) {
            for i in 0..2 {
                let d = deep(f.cam, b.hands[i].at.p, R);
                if d < ball || b.holds && folds && foe::depth(&s) < ball {
                    b.lay_board(&s, i, &mut l);
                }
            }
        }
        if self.dolls.wears(f.t, p.show.grid.t_reassemble) {
            self.dolls.worn(&s, &mut l);
            l.outline(INK);
        }
        l.spots()
    }

    pub(super) fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let s = self.scene(p, f);
        match *item {
            Item::Marks => self.hugs.marks(&s, fr),
            Item::Foe => foe::draw(&s, &self.poses, fr),
            Item::Limp => Body::ball(&s, fr),
            Item::Arm(i) => {
                if let Some(b) = Body::of(&s) {
                    b.arm(&s, i, fr);
                }
            }
            Item::Board(i) => {
                if let Some(b) = Body::of(&s) {
                    b.board(&s, i, fr);
                }
            }
            Item::Dolls => {
                if let Some(b) = Body::of(&s) {
                    self.dolls.draw(&s, &b, fr);
                }
            }
            Item::Worn => {
                let mut l = Layer::new();
                self.dolls.worn(&s, &mut l);
                l.outline(INK);
                l.lay(&mut fr.pil, 1.0);
            }
            Item::Stairs => self.stairs.back(&s, fr),
            Item::Rail => self.stairs.front(&s, fr),
            Item::Bits => {
                self.hugs.bits(&s, fr);
                let mut l = Layer::new();
                self.dolls.sweat(&s, &mut l);
                l.outline(INK);
                l.lay(&mut fr.pil, 1.0);
            }
        }
    }

    /// The number of a folded enemy, who has no ball to write it in.
    pub(super) fn after_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {
        let s = self.scene(p, f);
        if Form2::folds(&s) {
            let n = (p.hp_at(1 - self.k, f.t) * 10.0 - 1e-6).ceil() as i64;
            px::number(img, n, foe::number_at(&s, &self.poses));
        }
        if s.fighting() && f.fs[self.k].extra.contains_key(LIMP) {
            let n = (p.hp_at(self.k, f.t) * 10.0 - 1e-6).ceil() as i64;
            let c = s.me_px();
            px::number(img, n, (c.0, c.1 + 24.0 * s.size(s.me)));
        }
    }

    /// Over everything, the health bars too.
    pub(super) fn over_ui(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let s = self.scene(p, f);
        if s.fighting() {
            let foe = Form2::folds(&s).then(|| (foe::layer(&s, &self.poses).0, foe::number_at(&s, &self.poses)));
            self.big.over(&s, img, drawn, foe);
        } else if f.t >= p.t_hs {
            end::over(&s, img, drawn);
        }
    }

    pub(super) fn foe_hud(&self, img: &mut Img<u8>, part: HudPart, at: &HudSide<'_>, t: f64) -> bool {
        self.big.hud(img, part, at, t)
    }

    /// Its two boards come over the edges of the VS card, shut the other one's half of it, and that springs back.
    pub(super) fn over_title(&self, p: &PictureCtx, img: &mut Img<u8>, t: f64) {
        use super::when::card;
        let b = t / p.show.grid.beat;
        if b >= 3.0 {
            return;
        }
        let ss = kit::ss;
        // (it is only half shut, and not for long: whom it fights must be read)
        let far = 1.0 - 0.18 * ss(card::REACH - 0.35, card::REACH + 0.1, b);
        let u = ((b - card::REACH - 0.15) / (card::SHUT - card::REACH - 0.15)).clamp(0.0, 1.0);
        let shut = kit::lerp(far, 0.52, u * u);
        let age = (b - card::SPRING).max(0.0);
        let half = shut + (1.02 - shut) * ss(0.0, 0.3, age);
        let above = self.k == 1;
        // (the Main Event's card is cut along another line, and its balls stand elsewhere)
        let mid = match (p.is_main_event(), above) {
            (true, true) => 225.0,
            (true, false) => 190.0,
            (false, true) => 250.0,
            (false, false) => 175.0,
        };
        fold::half_card(img, above, 330.0 * half, p.card_divider(), mid);
    }
}
