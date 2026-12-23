//! PIANO's second form in the picture (`docs/studio/2026-12-23-piano-rework-design.md`): a crazy little grand piano that
//! cannot finish *Für Elise*, because the last key is wired to a bundle of dynamite. What the fight says is read once
//! ([`read::Data`]); how it looks is `face.rs`' and drawn by `body.rs`; its rows of keys and the red one are in `rows.rs`,
//! what flies in `hammers.rs`. Here is who is in front of whom.

use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::img::{Img, RgbF};
use bf_picture::look::{DrawnBall, FrameCtx, Look as Hooks, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::font::{self, ADV};
use bf_picture::ui::{self, DrawLog};

mod board;
mod body;
mod boom;
#[path = "../../harp/form2/canvas.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod canvas;
mod face;
mod grand;
mod hammers;
mod read;
mod rows;
mod sticks;

use board::{Board, P2, W2, bang, deep, lerp2, px, ss};
use face::{Face, LEGS, Now};
use grand::Grand;
use read::{Data, is};

/// The form of the PIANO this is.
pub(super) const FORM: i64 = 2;

/// What it hands the painter.
enum Item {
    /// Its rows of keys, their lanes, the red key and the bundle: under everything.
    Floor,
    /// Its legs, lid and case behind its ball; its face before it.
    Back,
    Front,
    /// A hammer; a key of its row on its way down again.
    Ham(usize),
    Plank(usize),
    /// The two chopsticks, behind and before whoever is between them.
    Stick(bool),
    /// The whole grand piano: behind the enemy it swallows, behind its own ball, before that.
    Grand(u8),
}

/// How high its ball lies on the desk of the grand piano (ring units).
const DESK: f64 = 0.25;

/// The look of the second form.
#[derive(Default)]
pub struct Elise {
    /// Its side.
    k: usize,
    d: Data,
    face: Face,
}

/// One frame.
struct Scene<'a> {
    f: &'a FrameCtx<'a>,
    /// The clock of what it does: it stands still while the picture is frozen on the K.O.
    t: f64,
    now: Now<'a>,
}

impl Elise {
    /// The look of the second form on side `k`, if that is who fights there.
    pub fn of(p: &PictureCtx, k: usize) -> Option<Box<Elise>> {
        super::ending::second_form(&p.rec.events, k).then(|| {
            let d = Data::of(p, k);
            let face = Face::of(&d);
            Box::new(Elise { k, d, face })
        })
    }

    fn scene<'a>(&'a self, p: &PictureCtx, f: &'a FrameCtx<'a>) -> Scene<'a> {
        let t = p.fx_clock(f.t);
        let mid = |st: &BallState| px(f.cam, st.p, R + st.lift);
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        // (how fast it goes, from where the recording has it around now)
        let was = |t: f64| p.run.p(p.sim_i(t.clamp(self.d.bell, self.d.ko)), self.k);
        let v = if t > self.d.bell && t < self.d.ko {
            let (a, b) = (px(f.cam, was(t - 0.06), 0.0), px(f.cam, was(t + 0.06), 0.0));
            ((b.0 - a.0) / 0.12, (b.1 - a.1) / 0.12)
        } else {
            (0.0, 0.0)
        };
        Scene {
            f,
            t,
            now: Now {
                d: &self.d,
                cam: f.cam,
                t,
                c: mid(me),
                v,
                foe: mid(foe),
                hp: p.hp_at(self.k, f.t),
            },
        }
    }

    /// How deep ball `st` is painted.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0] - st.air_bias
    }

    /// How high its ball is at `t` of the fight.
    fn up(&self, t: f64) -> f64 {
        let pose = self.d.poses.at(t);
        let stands = LEGS * (1.0 - self.d.poses.held(t)) + pose.up + self.face.hop(&self.d, t);
        if self.d.grand(t).is_some() { DESK } else { stands }
    }

    /// The grand piano it is now.
    fn grand(&self, s: &Scene<'_>) -> Option<Grand> {
        let j = self.d.grand(s.t)?;
        let n = &s.now;
        let big = self.d.poses.at(s.t).big;
        Some(Grand::of(j, s.t, big, n.foe.0 - n.c.0, n.hp, n.v.0, self.d.sooty(s.t)))
    }

    /// What of itself is before its ball, and the rest of it.
    fn own(&self, s: &Scene<'_>) -> (Board, Vec<Board>) {
        if let Some(g) = self.grand(s) {
            return (g.front(s.now.c, s.t), Vec::new());
        }
        let look = self.face.look(&s.now);
        (
            body::front(s.now.c, &look, s.t),
            vec![body::back(s.now.c, &look), body::legs(s.now.c, &look)],
        )
    }

    /// Where hammer `i` is, how high, how far it has turned, how large it is.
    fn hammer(&self, i: usize, t: f64) -> (W2, f64, f64, f64) {
        let h = &self.d.hammers[i];
        let u = (t - h.t0) / (h.t1 - h.t0).max(0.05);
        let q = lerp2((h.a[0], h.a[1]), (h.b[0], h.b[1]), u);
        let big = match h.kind {
            0 if h.low => 1.15,
            0 => 0.9,
            1 => 1.6,
            _ => 1.7,
        };
        let age = t - h.t0;
        let k = big * (0.55 + 0.45 * ss(0.0, 0.08, age));
        let up = 0.25 + (0.5 * big.max(1.0)) * ss(0.0, 0.12, age) + 0.5 * board::hill(0.0, 1.0, u.min(1.0));
        // over the ropes it goes, and down
        let over = (t - h.t1).max(0.0);
        let way = if h.key % 2 == 0 { 1.0 } else { -1.0 };
        let deg = 60.0 + way * if h.kind == 0 { 1080.0 } else { 700.0 } * age;
        ([q.0, q.1], up - 9.0 * over * over, deg, k)
    }

    /// Until when hammer `i` is to be seen.
    fn flies(&self, i: usize) -> f64 {
        let h = &self.d.hammers[i];
        h.t1 + if h.how == 0 { 0.2 } else { 0.0 }
    }

    /// The rows, the lanes, the red key and its bundle.
    fn floor(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (d, cam, t) = (&self.d, s.f.cam, s.t);
        if d.boom.is_none_or(|b| t < b) {
            for b in self.red(s) {
                b.lay(arr);
            }
        } else if let Some(b) = d.boom.filter(|b| t > b + 0.3) {
            let puffs = d.dares.iter().copied().chain([b + 0.75]).filter(|a| *a <= t);
            boom::stump(arr, rows::red_at(cam), t, puffs.reduce(f64::max).map(|a| t - a));
        }
        for h in &d.hammers {
            let since = t - h.t0;
            if h.kind == 0 && (0.0..0.36).contains(&since) {
                rows::lane(arr, cam, h.row, h.key, false, since / 0.1, 0.0);
            }
        }
        for r in &d.rounds {
            let (Some(l), Some(_)) = (r.leap, r.stamped) else { continue };
            let gone = r.stamp + 1.1 * d.beat;
            if t > l.t0 + 0.05 && t < gone.min(r.over + 0.2) {
                let run = (t * 3.2).fract();
                rows::lane(arr, cam, r.row, l.key, true, (t - l.t0 - 0.05) / 0.2, run);
            }
        }
        // (the farther row first: they meet in the corner)
        for row in 0..2 {
            rows::row(arr, cam, row, &d.keys(row, t));
        }
        for l in &d.lids {
            // it stands up and trembles, falls, lies a moment, and is gone up the rope
            if t >= l.t0 && t < l.snap + 0.42 {
                let up = ss(l.t0, l.t0 + 0.1, t) * (1.0 - ss(l.snap - 0.05, l.snap, t)) + ss(l.snap + 0.26, l.snap + 0.42, t);
                let shiver = if t < l.snap - 0.05 { 0.05 * bf_core::dmath::sin(70.0 * t) } else { 0.0 };
                rows::flap(arr, cam, l.row, l.s, up, shiver);
                if (0.0..0.09).contains(&(t - l.snap)) {
                    bang(arr, rows::at(cam, l.row, l.s, 1.3, 0.5), 30.0, 9);
                }
            }
        }
        if let Some(c) = d.waltz(t) {
            sticks::shadows(arr, c, cam, t);
        }
    }

    /// The red key and the bundle it is wired to.
    fn red(&self, s: &Scene<'_>) -> [Board; 2] {
        let (d, cam, t) = (&self.d, s.f.cam, s.t);
        let red = rows::red_at(cam);
        let hangs = d
            .rounds
            .iter()
            .any(|r| r.hole.is_some_and(|h| t > h && t < r.leap.map_or(r.stamp, |l| l.t0)) && t < r.over)
            || d.right.as_ref().is_some_and(|r| r.sit.is_some_and(|a| t > a));
        [
            rows::dynamite(rows::bundle_at(cam), 5, Some(red), self.spark(t)),
            rows::red_key(red, self.sinks(t), hangs),
        ]
    }

    /// How far the red key is down (pixels).
    fn sinks(&self, t: f64) -> f64 {
        if let Some(r) = self.d.right.as_ref().filter(|r| r.thrown.is_some_and(|a| t > a)) {
            // under the enemy: a little, a little more, and all the way
            let step = |a: Option<f64>, by: f64| a.map_or(0.0, |a| by * ss(a, a + 0.12, t));
            return step(r.sit, 1.0) + step(r.sinks[0], 2.0) + step(r.sinks[1], 2.0);
        }
        self.d
            .rounds
            .iter()
            .filter(|r| r.how == super::holes::MINE)
            .filter_map(|r| r.hole)
            .map(|h| {
                let x = (t - h) / self.d.beat;
                2.0 * ss(super::holes::CLICK - 0.1, super::holes::CLICK, x)
                    * (1.0 - ss(super::holes::LEG, super::holes::LEG + 0.2, x))
            })
            .fold(0.0, f64::max)
    }

    /// How far a spark has run along the wire.
    fn spark(&self, t: f64) -> Option<f64> {
        if let Some((r, b)) = self.d.right.as_ref().and_then(|r| r.boom.map(|b| (r, b.0))) {
            // the last half beat: all the way
            let from = b - 0.6 * self.d.beat;
            if r.t0 < t && t > from && t < b {
                return Some((t - from) / (b - from));
            }
        }
        let r = self.d.rounds.iter().find(|r| {
            r.how == super::holes::POKES
                && r.hole
                    .is_some_and(|h| ((t - h) / self.d.beat - super::holes::POKE - 0.1).abs() < 0.9)
        })?;
        let x = (t - r.hole?) / self.d.beat;
        let u = (x - super::holes::POKE - 0.1) / (super::holes::DIES - super::holes::POKE - 0.1);
        (0.0..1.0).contains(&u).then_some(0.35 * u)
    }
}

impl Hooks for Elise {
    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if kk != self.k {
            if phase == Phase::Fight {
                let pose = self.d.poses.at(t.min(p.t_ko));
                if pose.foe_is != 0 {
                    st.lift = st.lift.max(pose.foe_up);
                    if pose.foe_is != is::INSIDE {
                        st.air_bias = st.air_bias.max(0.5);
                    }
                }
                if t < p.t_ko && self.d.inside(t) {
                    st.vis = false;
                }
            }
            return;
        }
        let up = if phase == Phase::Fight { self.up(t.min(p.t_ko)) } else { LEGS };
        if up > 0.0 {
            st.lift = st.lift.max(up);
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut items: Vec<(f64, Payload)> = Vec::new();
        let s = self.scene(p, f);
        items.push((f64::MAX, Box::new(Item::Floor)));
        let me = &f.fs[self.k];
        if me.vis && !me.shattered {
            let d = Self::depth(f.cam, me);
            if self.d.grand(s.t).is_some() {
                let back = [me.p[0] - 0.707 * Grand::BACK, me.p[1] - 0.707 * Grand::BACK];
                items.push((deep(f.cam, back, 0.6).max(d + 0.05), Box::new(Item::Grand(0))));
                items.push((d + 0.03, Box::new(Item::Grand(1))));
                items.push((d - 0.03, Box::new(Item::Grand(2))));
            } else {
                items.push((d + 0.03, Box::new(Item::Back)));
                items.push((d - 0.03, Box::new(Item::Front)));
            }
        }
        if let Some(c) = self.d.waltz(s.t).filter(|_| f.t < p.t_hs + 0.6) {
            let d = if self.d.poses.at(s.t).foe_is == is::PINCHED {
                Self::depth(f.cam, &f.fs[1 - self.k])
            } else {
                sticks::depth(c, f.cam, s.t)
            };
            items.push((d + 0.2, Box::new(Item::Stick(false))));
            items.push((d - 0.2, Box::new(Item::Stick(true))));
        }
        for i in boom::planks(&self.d, s.t) {
            let (q, up) = boom::plank_at(&self.d, i, s.t);
            items.push((deep(f.cam, q, up) - 0.2, Box::new(Item::Plank(i))));
        }
        if f.t < p.t_hs {
            for (i, h) in self.d.hammers.iter().enumerate() {
                if s.t >= h.t0 && s.t < self.flies(i) + 0.1 {
                    let (q, up, ..) = self.hammer(i, s.t);
                    items.push((deep(f.cam, q, up.max(0.0)) - 0.3, Box::new(Item::Ham(i))));
                }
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
            Item::Floor => self.floor(&s, &mut arr),
            Item::Back => {
                let look = self.face.look(&s.now);
                body::legs(s.now.c, &look).lay(&mut arr);
                body::back(s.now.c, &look).lay(&mut arr);
            }
            Item::Front => {
                let look = self.face.look(&s.now);
                body::front(s.now.c, &look, s.t).lay(&mut arr);
            }
            Item::Stick(front) => {
                if let Some(c) = self.d.waltz(s.t) {
                    if front {
                        sticks::leaving(&mut arr, c, f.cam, s.t);
                    }
                    sticks::draw(&mut arr, c, f.cam, s.t, front);
                }
            }
            Item::Plank(i) => boom::plank(&mut arr, f.cam, &self.d, i, s.t),
            Item::Grand(layer) => {
                if let Some(g) = self.grand(&s) {
                    match layer {
                        0 => {
                            g.shadow(&mut arr, f.cam, f.fs[self.k].p);
                            g.back(&mut arr, s.now.c);
                        }
                        1 => g.middle(&mut arr, s.now.c, p.col[1 - self.k].map(|v| v as u8)),
                        _ => {
                            g.front(s.now.c, s.t).lay(&mut arr);
                            g.claps(&mut arr, s.now.c);
                        }
                    }
                }
            }
            Item::Ham(i) => {
                let h = &self.d.hammers[i];
                let (q, up, deg, k) = self.hammer(i, s.t);
                if s.t < self.flies(i) {
                    let way = [h.b[0] - h.a[0], h.b[1] - h.a[1]];
                    hammers::flying(&mut arr, f.cam, q, way, up, deg, k, h.kind != 0);
                } else if h.how != 0 {
                    let c: P2 = px(f.cam, h.b, 0.7);
                    bang(&mut arr, c, if h.kind == 0 { 17.0 } else { 34.0 }, 8);
                }
            }
        }
        // (`Frame::set_array` without its way through `f64`)
        for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
            *b = *a as u8;
        }
    }

    fn canvas_overlay(&self, _p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if boom::black(&self.d, f.t) {
            let foe = px(f.cam, f.fs[1 - self.k].p, R);
            boom::soot_crowd(arr, f.cam, rows::red_at(f.cam), f.t, foe);
        }
    }

    fn ball(
        &self,
        p: &PictureCtx,
        kk: usize,
        _st: &BallState,
        t: f64,
        glass: [f64; 3],
        roll: f64,
    ) -> ([f64; 3], f64) {
        if kk == self.k || t < p.show.grid.t_fight || t >= p.t_hs {
            return (glass, roll);
        }
        (glass, roll + self.d.tumbles(t.min(p.t_ko)))
    }

    /// The red key and what goes on over it are drawn once more at full light: up there the picture is dim, and it is what
    /// everything is about.
    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let s = self.scene(p, f);
        let near = |x: i32, y: i32, k: usize| {
            drawn.iter().filter(|d| d.k == k).any(|d| {
                let (dx, dy) = (f64::from(x) + 0.5 - d.s.0, f64::from(y) + 0.5 - d.s.1);
                dx * dx + dy * dy < (d.rp + 6.0) * (d.rp + 6.0)
            })
        };
        let me = &f.fs[self.k];
        let own = (me.vis && !me.shattered).then(|| self.own(&s));
        let mine = |x: i32, y: i32| {
            near(x, y, self.k)
                || own.as_ref().is_some_and(|(a, b)| {
                    a.cv.get(x, y).is_some() || b.iter().any(|b| b.cv.get(x, y).is_some())
                })
        };
        let foe = 1 - self.k;
        match self.d.boom.filter(|b| s.t >= *b) {
            None => {
                for b in self.red(&s) {
                    lay_on(img, &b, |x, y| !near(x, y, foe) && !mine(x, y));
                }
                // its foot over the key
                if let Some((_, rest)) = &own
                    && let Some(legs) = rest.last()
                {
                    let red = rows::red_at(f.cam);
                    lay_on(img, legs, |x, y| {
                        (f64::from(x) - red.0).abs() < 36.0
                            && (f64::from(y) - red.1).abs() < 40.0
                            && !near(x, y, foe)
                            && !near(x, y, self.k)
                            && !rest[..rest.len() - 1].iter().any(|b| b.cv.get(x, y).is_some())
                    });
                }
            }
            Some(b) if s.t < b + 1.9 => {
                let red = rows::red_at(f.cam);
                let mut c = Board::over(&[(0.0, 0.0), (359.0, 420.0)], 0.0);
                let who = self.d.right.as_ref().and_then(|r| r.boom).filter(|b| b.1).map(|_| s.now.foe);
                boom::corner(&mut c, red, s.t - b, who);
                lay_on(img, &c, |x, y| !mine(x, y));
            }
            _ => {}
        }
    }

    fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, _depth: &Img<f32>) -> Vec<usize> {
        let me = &f.fs[self.k];
        if !me.vis || me.shattered {
            return Vec::new();
        }
        let s = self.scene(p, f);
        let foe = &f.fs[1 - self.k];
        let over = foe.vis && Self::depth(f.cam, foe) < Self::depth(f.cam, me);
        let mut out = Vec::new();
        self.own(&s).0.cv.each(|x, y, _| {
            let (dx, dy) = (f64::from(x) - s.now.foe.0, f64::from(y) - s.now.foe.1);
            if (0..360).contains(&x) && (0..640).contains(&y) && !(over && dx * dx + dy * dy < 30.0 * 30.0) {
                out.push(y as usize * bf_picture::config::W + x as usize);
            }
        });
        out
    }

    /// The number of whoever is shut in stands on their bump.
    fn over_ui(
        &self,
        p: &PictureCtx,
        img: &mut Img<u8>,
        log: &mut DrawLog,
        f: &FrameCtx<'_>,
        _drawn: &[DrawnBall],
    ) {
        let s = self.scene(p, f);
        if !self.d.inside(s.t) || f.t >= p.t_hs {
            return;
        }
        let Some(at) = self.grand(&s).and_then(|g| g.number_at(s.now.c)) else {
            return;
        };
        let hp = p.hp_at(1 - self.k, f.t);
        let txt = format!("{}", (hp * p.hp_x - 1e-6).ceil() as i64);
        let w = txt.len() as i32 * ADV - 1;
        let (x, y) = ((at.0 - f64::from(w) / 2.0).round() as i32, at.1.round() as i32);
        if x < 4 || y < 4 || x + w + 4 > img.w as i32 || y + 12 > img.h as i32 {
            return;
        }
        for yy in y - 1..y + 8 {
            for xx in x - 2..x + w + 2 {
                for (v, ink) in img.px_mut(xx as usize, yy as usize).iter_mut().zip(ui::INK) {
                    *v = (f64::from(*v) * 0.35 + f64::from(ink) * 0.65) as u8;
                }
            }
        }
        ui::label(img, log, &txt, x, y, [255, 244, 224], 1, Some(font::OUTLINE));
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "pn_stamp" => Some(0.35),
            "pn_a" => Some(1.0),
            "pn_snap" | "pnr_land" | "pnj_push" => Some(0.4),
            "pnc_dunk" => Some(0.45),
            "pnc_clap" => Some(0.4),
            "pnj_clap" | "pnj_pop" => Some(0.6),
            "pnj_key" => Some(0.15),
            _ => None,
        }
    }

    fn title_pattern(&self, _base: &mut RgbF) {}
}

/// Lays a drawing on the graded picture where `ok` says so.
fn lay_on(img: &mut Pic, b: &Board, ok: impl Fn(i32, i32) -> bool) {
    b.cv.each(|x, y, c| {
        if (0..bf_picture::config::W as i32).contains(&x) && (0..bf_picture::config::H as i32).contains(&y) && ok(x, y) {
            img.set(y as usize * bf_picture::config::W + x as usize, c.map(f64::from));
        }
    });
}
