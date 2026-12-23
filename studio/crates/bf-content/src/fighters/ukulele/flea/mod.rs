//! UKULELE, form 2: THE JUMPING FLEA. The word means "jumping flea", and everybody who ever learned it tuned it to "My dog has
//! fleas": so the pink ball is the flea, on two ukulele necks for legs, and whoever it fights turns into the dog. Its fight is
//! `bf_sim::brain::ukulele`; all that is drawn here comes from that brain's events ([`story`]).
//!
//! Who stands in front of whom is here; how the two hold themselves is in [`acts`]; each move draws its own things
//! ([`scratch`], [`fetch`], [`circus`], [`sneeze`]).

use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

mod acts;
mod circus;
mod fetch;
mod hop;
mod hound;
mod ink;
mod mutt;
mod scene;
mod scratch;
mod sneeze;
mod story;

use acts::World;
use ink::{Fit, Pen, ss};
use mutt::Coat;
use scene::{Ball, Scene};
use story::Story;

/// What it hands the painter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Floor,
    /// The enemy's dog parts behind its ball and on it.
    Foe(bool),
    /// The flea's legs and headstock behind its ball, its hand on it.
    Me(bool),
    Over,
    /// The cannon; the magnifying glass.
    Cannon,
    Lens,
    /// The giant dog, its chin on the canvas.
    Dog,
}

/// The look of the second form.
#[derive(Debug, Default)]
pub(super) struct Flea {
    k: usize,
    st: Story,
    coat: Coat,
}

impl Flea {
    /// Reads fighter `k`'s fight, if it is one of this form's.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Option<Box<Flea>> {
        let st = Story::of(&p.rec, k);
        (p.bold && !st.poses.is_empty()).then(|| {
            Box::new(Flea {
                k,
                st,
                coat: Coat::of(&p.names[1 - k], p.col[1 - k]),
            })
        })
    }

    /// The circus that is in the ring, or on its way out of it.
    fn show(&self, t: f64) -> Option<&story::Circus> {
        story::last(&self.st.circuses, t, |d| d.t0).filter(|d| t < d.end + 0.4)
    }

    fn world<'a>(&'a self, p: &'a PictureCtx) -> World<'a> {
        World {
            p,
            st: &self.st,
            k: self.k,
            beat: p.show.grid.beat,
        }
    }

    fn scene<'a>(&'a self, p: &'a PictureCtx, f: &'a FrameCtx<'a>) -> Scene<'a> {
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        let t = p.fx_clock(f.t);
        Scene {
            p,
            f,
            k: self.k,
            t,
            beat: p.show.grid.beat,
            st: &self.st,
            coat: &self.coat,
            me: me.p,
            foe: foe.p,
            me_z: me.lift,
            foe_z: foe.lift,
            pose: self.st.pose(t),
        }
    }

    /// How ball `kk` is drawn at `t` (on the moves' clock).
    fn ball_at(&self, p: &PictureCtx, kk: usize, t: f64) -> Ball {
        let w = self.world(p);
        let pose = self.st.pose(t);
        if kk == self.k {
            let h = acts::hop(&w, t);
            if let Some(d) = self.st.sneeze.as_ref().filter(|_| pose.mode == 6) {
                return sneeze::ball(d, t, &h, pose.me_z);
            }
            Ball {
                off: h.off,
                sx: h.sx,
                sy: h.sy,
                turn: h.turn,
                ..Ball::up(on_top(pose.me_z))
            }
        } else {
            if let Some(b) = self.st.circus(t).and_then(|d| circus::ball(d, t)) {
                return b;
            }
            let m = acts::mutt(&w, t);
            Ball {
                off: m.off,
                sx: m.sx,
                sy: m.sy,
                turn: m.turn,
                ..Ball::up(pose.foe_z)
            }
        }
    }

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase) {
        if phase != Phase::Fight {
            return;
        }
        let b = self.ball_at(p, kk, t.min(p.t_ko));
        if b.hidden {
            st.vis = false;
            return;
        }
        let (q, h) = b.place(st.p);
        st.p = q;
        st.lift = st.lift.max(h);
        if (b.sx, b.sy) != (1.0, 1.0) {
            st.sx = Some(b.sx);
            st.sy = Some(b.sy);
        }
        st.scale *= b.scale;
        st.air_bias = st.air_bias.max(b.near);
    }

    /// The flea does not roll; the dog does, and lies on its back.
    pub(super) fn roll(&self, p: &PictureCtx, kk: usize, t: f64, roll: f64) -> f64 {
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return if kk == self.k { 0.0 } else { roll };
        }
        let b = self.ball_at(p, kk, t.min(p.t_ko));
        if kk == self.k { b.turn } else { roll + b.turn }
    }

    pub(super) fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let s = self.scene(p, f);
        let mut out: Vec<(f64, Item)> = Vec::new();
        if f.t >= p.show.grid.t_fight {
            out.push((f64::MAX, Item::Floor));
        }
        for (kk, item) in [
            (self.k, Item::Me as fn(bool) -> Item),
            (1 - self.k, Item::Foe as fn(bool) -> Item),
        ] {
            let st = &f.fs[kk];
            if st.vis && st.scale > 0.05 {
                let d = s.ball_deep(kk);
                out.push((d + 0.02, item(false)));
                out.push((d - 0.02, item(true)));
            }
        }
        if f.t >= p.show.grid.t_fight && f.t < p.t_hs {
            out.push((f64::MIN, Item::Over));
        }
        if let Some(d) = sneeze::deep(&s) {
            out.push((d, Item::Dog));
        }
        if let Some(d) = self.show(s.t).filter(|_| f.t < p.t_hs) {
            out.push((circus::deep(&s, d), Item::Cannon));
            let foe = s.ball_deep(1 - self.k);
            out.push((foe + 0.04, Item::Lens));
        }
        out.into_iter()
            .map(|(d, i)| (d, Box::new(i) as Payload))
            .collect()
    }

    /// What is drawn before the ropes: whoever sleeps behind the ring.
    pub(super) fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        sneeze::behind(&self.scene(p, f), arr);
    }

    pub(super) fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(&item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let s = self.scene(p, f);
        let mut arr = fr.array();
        self.item(&s, item, &mut Pen::on(&mut arr));
        for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
            *b = *a as u8;
        }
    }

    fn item(&self, s: &Scene<'_>, item: Item, pen: &mut Pen<'_>) {
        let w = self.world(s.p);
        match item {
            Item::Floor => {
                scratch::floor(s, pen);
                fetch::floor(s, pen);
                sneeze::floor(s, pen);
            }
            Item::Over => {
                scratch::notes(s, pen);
                scratch::over(s, pen);
                fetch::over(s, pen);
                circus::over(s, pen);
                sneeze::over(s, pen);
            }
            Item::Dog => sneeze::head(s, pen),
            Item::Cannon | Item::Lens => {
                if let Some(d) = self.show(s.t) {
                    if item == Item::Lens {
                        circus::lens(s, d, pen);
                    } else {
                        circus::cannon(s, d, pen);
                    }
                }
            }
            Item::Me(front) => {
                let h = acts::hop(&w, s.t);
                let fit = Fit::at(s.me_px()).scaled(s.size(s.me)).turned(h.lean);
                let stick = |pen: &mut Pen<'_>| {
                    if let Some(d) = self.st.fetch(s.t) {
                        fetch::held(s, d, pen, &fit, front);
                    }
                };
                if front {
                    stick(pen);
                    hop::before(pen, &fit, &h);
                } else {
                    hop::behind(pen, &fit, &h);
                    stick(pen);
                }
            }
            Item::Foe(front) => {
                let m = acts::mutt(&w, s.t);
                let g = acts::grown(&self.st, s.t);
                let fit = Fit::at(s.foe_px()).scaled(s.size(s.foe));
                let side = self.st.itch(s.t).map_or(1.0, |i| i.side);
                if front {
                    self.marks(s, pen, &fit);
                    mutt::before(pen, &fit, s.coat, &m, g, &acts::lumps(&w, s.t));
                } else {
                    fetch::behind(s, pen);
                    mutt::behind(pen, &fit, s.coat, &m, g, s.t, side);
                }
            }
        }
    }

    /// The marks its own paw has left on it: the last six.
    fn marks(&self, s: &Scene<'_>, pen: &mut Pen<'_>, fit: &Fit) {
        const AT: [(f64, f64); 6] = [
            (12.0, -13.0),
            (-13.0, 11.0),
            (13.0, 12.0),
            (-12.0, -13.0),
            (0.0, 17.0),
            (1.0, -17.0),
        ];
        let paws: Vec<&story::Kick> = self
            .st
            .kicks
            .iter()
            .filter(|k| k.t <= s.t && k.body != 2 && !(k.body == 1 && k.foot == 0))
            .collect();
        for (n, k) in paws.iter().enumerate().skip(paws.len().saturating_sub(6)) {
            let at = AT[n % 6];
            let side = k.from_side();
            let new = ss(0.1, 0.16, s.t - k.t);
            mutt::mark(
                pen,
                fit,
                (at.0 * side, at.1),
                1.05 * new * (1.0 + 0.5 * (1.0 - ss(0.1, 0.4, s.t - k.t))),
                0.3 * side * f64::from((n % 3) as u8),
            );
        }
    }

    /// The words, over the finished ring.
    pub(super) fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {
        if f.t < p.show.grid.t_fight || f.t >= p.t_hs {
            return;
        }
        let s = self.scene(p, f);
        on_pic(img, |arr| {
            let mut pen = Pen::on(arr);
            scratch::words(&s, &mut pen);
            circus::words(&s, &mut pen);
            sneeze::words(&s, &mut pen);
        });
    }

    /// Its things that stand in front of a health ring.
    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        let s = self.scene(p, f);
        let mut out = Vec::new();
        for (kk, item) in [(1 - self.k, Item::Foe(true)), (self.k, Item::Me(true))] {
            let st = &f.fs[kk];
            if !st.vis || st.scale < 0.05 {
                continue;
            }
            let mut seen = Vec::new();
            self.item(&s, item, &mut Pen::noting(&mut seen));
            // (what the other ball covers stays covered)
            let d = s.deep(st.p, R + st.lift) - st.air_bias - 0.5;
            let other = &f.fs[1 - kk];
            let c = s.px(other.p, R + other.lift);
            let r = 30.0 * s.size(other.p);
            let nearer = other.vis && s.ball_deep(1 - kk) < s.ball_deep(kk);
            out.extend(seen.into_iter().filter(|&i| {
                let (x, y) = ((i % W) as f64 + 0.5, (i / W) as f64 + 0.5);
                !(nearer && (x - c.0) * (x - c.0) + (y - c.1) * (y - c.1) < r * r)
            }));
            let _ = (d, depth);
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        Some(match e.kind.as_str() {
            "uk_kick" if e.i(7) == 1 && e.i(8) == 0 => 0.5,
            "uk_kick" if e.i(7) != 2 => 1.0,
            "uk_slam" => 0.9,
            "uk_strum" if e.i(4) == 0 => 0.18,
            "ukf_crash" => 0.8,
            "ukf_bonk" => 1.0,
            "ukc_boom" => 1.0,
            "ukc_fire" => 1.5,
            "ukc_slam" => 1.3,
            "ukb_choo" => 1.8,
            "ukb_land" => 1.0,
            "ukb_rise" => 0.3,
            _ => return None,
        })
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "uk_slam" | "ukf_crash" | "ukc_slam" | "ukb_land" => Some(0.9),
            _ => None,
        }
    }

    /// How far the top of a corner post leans (ring units): one was run into.
    pub(super) fn post_lean(&self, p: &PictureCtx, corner: usize, t: f64) -> [f64; 2] {
        let c = bf_picture::scene::CORNERS[corner];
        fetch::crooked(&self.st, corner, p.fx_clock(t))
            .map_or([0.0; 2], |(_, k)| [0.3 * k * c[0].signum(), 0.3 * k * c[1].signum()])
    }

    pub(super) fn part(&self, arr: &mut Img<f32>, cam: &Cam, kind: &str, pos: [f64; 3], rot: f64, size: f64) {
        let _ = (arr, cam, kind, pos, rot, size);
    }
}

/// On the enemy's back it sits clear of the enemy's health ring: a little higher than the fight needs it.
fn on_top(z: f64) -> f64 {
    z + 0.62 * ss(0.95, 2.4, z)
}

/// Draws on the ring's own kind of picture.
fn on_pic(img: &mut Pic, draw: impl FnOnce(&mut Img<f32>)) {
    match img {
        Pic::F32(arr) => draw(arr),
        Pic::F64(pic) => {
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
