//! UKULELE, form 2: IT SURFS EVERYTHING. A ball on two bare feet on a koa longboard, and always some water under it: a wave a
//! bar, a bent palm tree, a floor of lava, and at the end the whole ring. Its fight is `bf_sim::brain::ukulele`; all that is
//! drawn here comes from that brain's events ([`story`]), the water's shape from [`bf_core::surfing`], which the brain moves
//! both fighters along.
//!
//! Who stands in front of whom is here; how it holds itself is in [`rider`]; the water is in [`water`]; each special draws its
//! own things ([`palm`], [`lava`], [`tube`]).

use bf_core::dmath::{PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Phase, Pic, Tip};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

mod crab;
pub(crate) mod finale;
mod ink;
mod lava;
mod palm;
pub(in crate::fighters::ukulele) mod panel;
mod rider;
mod scene;
pub(crate) mod story;
mod tube;
mod water;

use finale::End;
pub(in crate::fighters::ukulele) use ink::rnd;
use ink::{Pen, ss};
use rider::Stance;
use scene::{Ball, Scene, UP};
use story::{Story, does};

/// What it hands the painter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Floor,
    /// Every wave there is: under both fighters, so no water ever hides one.
    Water,
    /// The palm tree; its hand when it is down.
    Tree(bool),
    /// The Ukulele's board and feet, and what is in front of its ball.
    Me(bool),
    Foe(bool),
    /// After the K.O.: what is left of it when it lost, and the crab in the ring.
    Left,
    Crab,
    Over,
}

/// The look of the second form.
#[derive(Debug, Default)]
pub(super) struct Surfer {
    k: usize,
    st: Story,
}

impl Surfer {
    /// Reads fighter `k`'s fight, if it is one of this form's.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Option<Box<Surfer>> {
        let st = Story::of(&p.rec, k).closed(p.t_ko);
        (p.bold && !st.poses.is_empty()).then(|| Box::new(Surfer { k, st }))
    }

    fn scene<'a>(&'a self, p: &'a PictureCtx, f: &'a FrameCtx<'a>) -> Scene<'a> {
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        Scene {
            p,
            f: Some(f),
            cam: f.cam,
            k: self.k,
            t: p.fx_clock(f.t),
            beat: p.show.grid.beat,
            st: &self.st,
            me: me.p,
            foe: foe.p,
            me_z: me.lift,
            foe_z: foe.lift,
            end: End::of(p, self.k, f.t),
        }
    }

    /// How ball `kk` is drawn at `t` (up to the K.O., the effects' clock is the picture's).
    fn ball_at(&self, p: &PictureCtx, kk: usize, t: f64) -> Ball {
        let cam = p.camera(t);
        let s = Scene {
            p,
            f: None,
            cam: &cam,
            k: self.k,
            t,
            beat: p.show.grid.beat,
            st: &self.st,
            me: scene::was(p, self.k, t),
            foe: scene::was(p, 1 - self.k, t),
            me_z: 0.0,
            foe_z: 0.0,
            end: None,
        };
        if kk == self.k { self.me(&s) } else { self.foe(&s) }
    }

    /// And after it, when that has won.
    fn winner_at(&self, p: &PictureCtx, kk: usize, t: f64) -> Ball {
        let was = self.ball_at(p, kk, p.t_ko);
        if kk == self.k {
            let cam = p.camera(t);
            let at = p.p_ko[kk];
            let s = Scene {
                p,
                f: None,
                cam: &cam,
                k: self.k,
                t: p.fx_clock(t),
                beat: p.show.grid.beat,
                st: &self.st,
                me: at,
                foe: p.p_ko[1 - kk],
                me_z: 0.0,
                foe_z: 0.0,
                end: End::of(p, self.k, t),
            };
            return s.end.map_or(was, |e| e.me(&s, &was));
        }
        // the enemy comes down from wherever the water had it
        let u = 1.0 - ss(p.t_hs, p.t_hs + 0.35, t);
        let turn = (was.turn + PI).rem_euclid(TAU) - PI;
        Ball {
            off: (was.off.0 * u, was.off.1 * u),
            lift: was.lift * u,
            sx: 1.0 + (was.sx - 1.0) * u,
            sy: 1.0 + (was.sy - 1.0) * u,
            turn: turn * u,
            near: was.near * u,
            ..Ball::up(0.0)
        }
    }

    fn me(&self, s: &Scene<'_>) -> Ball {
        let pose = self.st.pose(s.t);
        if let Some(w) = self.st.wipe(s.t).filter(|_| pose.mode == 2 || pose.mode == 3) {
            let side = if scene::on_screen(w.u).0 < 0.0 { -1.0 } else { 1.0 };
            let (off, turn, sx, sy) = rider::tumble((s.t - w.t) / s.beat, side);
            return Ball {
                off: (off.0, 0.0),
                sx,
                sy,
                turn,
                ..Ball::up((off.1 / UP).max(0.0))
            };
        }
        let st = rider::stance(s, s.t);
        let under = self.st.lava(s.t).map_or(0.0, |d| lava::high(d, d.since(s.t)));
        let float = self.st.tube.as_ref().map_or(0.0, |d| tube::floats(d, s.t));
        Ball {
            turn: st.lean + self.looks(s, &st),
            off: (0.0, -tube::lies_back(s)),
            ..Ball::up(pose.me_z + (under + float + rider::SEAT + st.legs) / UP - R)
        }
    }

    /// Its headstock is its nose: it leans towards the enemy when it has nothing else to watch.
    fn looks(&self, s: &Scene<'_>, st: &Stance) -> f64 {
        let side = |t: f64| {
            let d = scene::on_screen(scene::sub(s.was(1 - s.k, t), s.was(s.k, t))).0;
            (d / 0.8).clamp(-1.0, 1.0)
        };
        // (smooth over a fifth of a second)
        let to = 0.25 * (0..4).map(|i| side(s.t - 0.05 * f64::from(i))).sum::<f64>();
        0.21 * to * (1.0 - 0.8 * st.kick)
    }

    fn foe(&self, s: &Scene<'_>) -> Ball {
        let pose = self.st.pose(s.t);
        let up = Ball::up(pose.foe_z);
        match pose.does {
            does::OWN => {
                // whatever water is under it lifts it
                let high = self.st.waves(s.t).map(|w| w.w.over(s.t, s.foe)).fold(0.0, f64::max);
                Ball::up(high / UP)
            }
            does::FALLS => Ball {
                turn: pose.turn.to_radians()
                    * self
                        .st
                        .riding(s.t)
                        .map_or(1.0, |w| w.w.way() * if w.w.side == 0 { 1.0 } else { -1.0 }),
                ..up
            },
            does::FLAT => match palm::flat(s) {
                Some((sx, sy, down)) => Ball {
                    sx,
                    sy,
                    off: (0.0, -down),
                    ..Ball::up(0.0)
                },
                None => up,
            },
            does::RIDDEN => {
                let under = self.st.lava(s.t).map_or(0.0, |d| lava::high(d, d.since(s.t)));
                let (sx, sy, turn) = lava::board(s).unwrap_or((1.0, 1.0, 0.0));
                Ball {
                    sx,
                    sy,
                    turn,
                    ..Ball::up(pose.foe_z + under / UP)
                }
            }
            does::UNDER | does::GONE => Ball::gone(),
            does::DECK | does::DROPS | does::SOAKED => {
                let (turn, sx, sy) = tube::foe(s, pose.does);
                Ball { sx, sy, turn, ..up }
            }
            _ => Ball {
                turn: pose.turn.to_radians(),
                ..up
            },
        }
    }

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        match phase {
            Phase::Rev => {}
            Phase::Fight | Phase::Tail => {
                let b = if t < p.t_hs {
                    self.ball_at(p, kk, t.min(p.t_ko))
                } else if kk == p.win {
                    self.winner_at(p, kk, t)
                } else {
                    return;
                };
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
        }
    }

    /// It never rolls; the enemy does what it does, and is turned over by the water.
    pub(super) fn roll(&self, p: &PictureCtx, kk: usize, t: f64, roll: f64) -> f64 {
        if t < p.show.grid.t_fight || (t >= p.t_hs && kk != p.win) {
            return if kk == self.k { 0.0 } else { roll };
        }
        let b = if t < p.t_hs {
            self.ball_at(p, kk, t.min(p.t_ko))
        } else {
            self.winner_at(p, kk, t)
        };
        if kk == self.k { b.turn } else { roll + b.turn }
    }

    pub(super) fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let s = self.scene(p, f);
        let mut out: Vec<(f64, Item)> = Vec::new();
        if f.t >= p.show.grid.t_fight {
            out.extend([(f64::MAX, Item::Floor), (1e6, Item::Water), (f64::MIN, Item::Over)]);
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
        if let Some(e) = &s.end {
            out.push((e.deep(&s), Item::Left));
            out.push((0.0, Item::Crab));
        }
        if let Some(d) = palm::deep(&s) {
            out.push((d, Item::Tree(false)));
            out.push((-1e6, Item::Tree(true)));
        }
        out.into_iter().map(|(d, i)| (d, Box::new(i) as Payload)).collect()
    }

    /// What is drawn before the ropes: the volcano behind the ring.
    pub(super) fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        lava::volcano(&self.scene(p, f), arr);
    }

    /// When the ring is a surfboard there is a sea in the arena's place: how much of the arena is gone.
    pub(super) fn at_sea(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        let d = self.st.tube.as_ref()?;
        tube::at_sea(d, p.fx_clock(t))
    }

    pub(super) fn behind_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        tube::sea(&self.scene(p, f), arr);
    }

    pub(super) fn tip(&self, p: &PictureCtx, t: f64) -> Option<Tip> {
        let d = self.st.tube.as_ref()?;
        tube::tip(d, p.fx_clock(t))
    }

    /// The stands do the wave with every wave; and the last one they do not sit down again.
    pub(super) fn crowd_wave(&self, p: &PictureCtx, t: f64, at: (f64, f64)) -> Option<(f64, f64)> {
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return None;
        }
        let t = p.fx_clock(t);
        if let Some(up) = self.st.tube.as_ref().and_then(|d| tube::crowd(d, t, at)) {
            return Some(up);
        }
        self.st
            .waves(t)
            .map(|w| {
                // along the stands with the ride, from the side it comes from
                let b = w.w.b(t);
                let u = -60.0 + 480.0 * (b + 2.2) / 3.7;
                let x = if w.w.side == 0 { u } else { 360.0 - u };
                let k = (1.0 - (at.0 - x).abs() / 60.0).max(0.0);
                let high = [3.0, 6.0, 9.0][w.w.kind.code() as usize];
                (high * k * (2.0 - k), 1.3 * k * k)
            })
            .reduce(|a, b| if a.0 > b.0 { a } else { b })
    }

    pub(super) fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        if let Some(d) = &self.st.tube {
            tube::deck(p.fx_clock(c.t), d, col, ic, c);
        }
    }

    /// After the front ropes: the crab on the apron.
    pub(super) fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if f.t < p.show.grid.t_fight {
            return;
        }
        let s = self.scene(p, f);
        let mut pen = Pen::on(arr);
        match &s.end {
            Some(e) => {
                e.left(&s, &mut pen, true);
                e.crab(&s, &mut pen, true);
            }
            None => crab::apron(&s, &mut pen),
        }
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
        match item {
            Item::Floor => {
                for w in self.st.waves(s.t) {
                    water::sheet(pen, s.cam, &w.w, s.t);
                }
                lava::floor(s, pen);
                palm::floor(s, pen);
                tube::floor(s, pen);
            }
            Item::Water => {
                for w in self.st.waves(s.t) {
                    water::wave(pen, s.cam, &w.w, s.t, (s.t * 30.0).floor() as i64);
                    if w.coconut {
                        palm::afloat(s, pen, &w.w);
                    }
                }
                lava::wave(s, pen);
                if let Some(e) = &s.end {
                    e.water(s, pen);
                }
                self.splashes(s, pen, false);
                tube::over(s, pen, false);
            }
            Item::Tree(over) => palm::tree(s, pen, over),
            Item::Me(front) => self.my(s, pen, front),
            Item::Foe(front) => self.its(s, pen, front),
            Item::Left => {
                if let Some(e) = &s.end {
                    e.left(s, pen, false);
                }
            }
            Item::Crab => {
                if let Some(e) = &s.end {
                    e.crab(s, pen, false);
                }
            }
            Item::Over => {
                self.splashes(s, pen, true);
                palm::over(s, pen);
                lava::over(s, pen);
                tube::over(s, pen, true);
            }
        }
    }

    /// Its board and feet.
    fn my(&self, s: &Scene<'_>, pen: &mut Pen<'_>, front: bool) {
        if let Some(e) = s.end.as_ref().filter(|_| !front) {
            e.hand(s, pen);
        }
        let pose = self.st.pose(s.t);
        if let Some(w) = self
            .st
            .wipe(s.t)
            .filter(|_| s.end.is_none() && (pose.mode == 2 || pose.mode == 3))
        {
            if front {
                rider::wipeout(s, pen, w);
            }
            return;
        }
        // (on the enemy, and over the nose, its feet are before everything)
        let st = rider::stance(s, s.t);
        let over = st.left < 0.0 && s.st.lava(s.t).is_some_and(|d| s.t < d.end);
        if front == over {
            rider::behind(s, pen, &st);
            rider::draw(s, pen, &st);
        }
    }

    fn its(&self, s: &Scene<'_>, pen: &mut Pen<'_>, front: bool) {
        if s.end.is_some() {
            return;
        }
        let pose = self.st.pose(s.t);
        let (c, z) = (s.foe_px(), s.size(s.foe));
        // foam round whoever floats
        if pose.does == does::OWN || pose.does == does::WET {
            let high = self.st.waves(s.t).map(|w| w.w.over(s.t, s.foe)).fold(0.0, f64::max);
            water::collar(pen, (c.0, c.1 + 17.0 * z), 23.0 * z, front, s.t, ss(5.0, 16.0, high));
        }
        if front {
            palm::souvenir(s, pen, c, z);
        }
    }

    /// Every splash there is.
    fn splashes(&self, s: &Scene<'_>, pen: &mut Pen<'_>, front: bool) {
        for w in &self.st.surfs {
            if s.t < w.w.from() || s.t > w.w.until() + 1.0 {
                continue;
            }
            let seed = w.w.ta.to_bits() % 991;
            if let Some(b) = w.blow {
                let k = [0.95, 1.2, 1.6][b.kind.clamp(0, 2) as usize];
                water::crown(pen, s.px(b.at, 0.1), s.t - b.t, k, seed, front);
            }
            if let Some((t, at)) = w.slam {
                water::crown(pen, s.px(at, 0.3), s.t - t, 1.1, seed + 7, front);
            }
        }
        for w in &self.st.wipes {
            water::crown(pen, s.px(w.at, 0.1), s.t - w.t - 0.75 * s.beat, 1.1, 5, front);
            if let Some((t, at, _, hit)) = w.bonk {
                let age = s.t - t;
                if front && hit && (0.0..0.12).contains(&age) {
                    ink::star(
                        pen,
                        s.px(at, 1.4),
                        12.0,
                        30.0 + 60.0 * age,
                        9,
                        0.2,
                        [255.0, 214.0, 96.0],
                        0.55,
                    );
                }
            }
        }
    }

    /// What is laid over the finished ring.
    pub(super) fn after_grade(&self, _p: &PictureCtx, _img: &mut Pic, _f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {}

    /// Its things that stand in front of a health ring.
    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, _depth: &Img<f32>) -> Vec<usize> {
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
            let other = &f.fs[1 - kk];
            let c = s.px(other.p, R + other.lift);
            let r = 30.0 * s.size(other.p);
            let nearer = other.vis && s.ball_deep(1 - kk) < s.ball_deep(kk);
            out.extend(seen.into_iter().filter(|&i| {
                let (x, y) = ((i % W) as f64 + 0.5, (i / W) as f64 + 0.5);
                !(nearer && (x - c.0) * (x - c.0) + (y - c.1) * (y - c.1) < r * r)
            }));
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
            "uk_blow" => [0.6, 1.1, 1.6][e.i(11).clamp(0, 2) as usize],
            "uk_slam" => 0.9,
            "uk_bonk" => 0.7,
            "ukp_smack" => 1.8,
            "ukp_tok" => 0.5,
            "ukl_hiss" => 1.2,
            "ukt_hit" => [1.5, 1.2, 0.8, 0.8, 0.9, 1.6, 1.6][e.i(3).clamp(0, 6) as usize],
            _ => return None,
        })
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "uk_slam" => Some(0.9),
            "ukt_hit" if e.i(3) == 1 => Some(1.0),
            _ => None,
        }
    }
}
