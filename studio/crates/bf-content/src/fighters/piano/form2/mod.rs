//! PIANO's second form in the picture (`docs/studio/2026-12-23-piano-rework-design.md`): a crazy little grand piano that
//! cannot finish *Für Elise*, because the last key is wired to a bundle of dynamite. What the fight says is read once
//! ([`read::Data`]); how it looks is `face.rs`' and drawn by `body.rs`; its rows of keys and the red one are in `rows.rs`,
//! what flies in `hammers.rs`. Here is who is in front of whom.

use bf_core::event::Event;
use bf_core::roster::RIGHT_NOTE;
use bf_core::show::HITSTOP;
use bf_picture::bold::BannerParted;
use bf_picture::camera::Cam;
use bf_picture::font::{self, ADV};
use bf_picture::img::{Img, RgbF};
use bf_picture::look::{DrawnBall, FrameCtx, Look as Hooks, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::title::layout::Layout;
use bf_picture::ui::{self, DrawLog};

mod board;
mod body;
mod boom;
#[path = "../../harp/form2/canvas.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod canvas;
mod cat;
mod face;
mod finale;
mod grand;
mod hammers;
mod panel;
mod read;
mod road;
mod rows;
mod sticks;

use super::ending::{AFTER_WORDS, Kind, POP, PUFF};
use board::{Board, INK, P2, W2, bang, deep, lerp, lerp2, px, ss};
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

/// How long the banner of RIGHT NOTE is there (seconds).
const BANNER: f64 = 2.6;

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
    /// The clock of what it does ([`Elise::clock`]).
    t: f64,
    now: Now<'a>,
    /// After the K.O.
    tail: Option<finale::Tail<'a>>,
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

    /// The clock of what it does: the clock of all effects, which stands still while the picture is frozen on the K.O. If that
    /// is the bomb's it does not stand still: a bang without a picture is none. It goes on and then a little slower, until it is
    /// where the others are.
    fn clock(&self, p: &PictureCtx, t: f64) -> f64 {
        if t > p.t_ko && self.d.boom.is_some_and(|b| (b - p.t_ko).abs() < 0.05) {
            t - HITSTOP * ss(p.t_ko + 0.2, p.t_ko + 1.8, t)
        } else {
            p.fx_clock(t)
        }
    }

    fn scene<'a>(&'a self, p: &PictureCtx, f: &'a FrameCtx<'a>) -> Scene<'a> {
        let t = self.clock(p, f.t);
        let mid = |st: &BallState| px(f.cam, st.p, R + st.lift);
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        // (how fast it goes, from where the recording has it around now)
        let after = f.t >= p.t_hs;
        let was = |t: f64| {
            if after {
                p.fighter(self.k, t.max(p.t_hs)).p
            } else {
                p.run.p(p.sim_i(t.clamp(self.d.bell, self.d.ko)), self.k)
            }
        };
        let v = if t > self.d.bell && (t < self.d.ko || after) {
            let t = if after { f.t } else { t };
            let (a, b) = (px(f.cam, was(t - 0.06), 0.0), px(f.cam, was(t + 0.06), 0.0));
            ((b.0 - a.0) / 0.12, (b.1 - a.1) / 0.12)
        } else {
            (0.0, 0.0)
        };
        let g = &p.show.grid;
        let tail = after.then(|| finale::Tail {
            d: &self.d,
            cam: f.cam,
            t: f.t,
            b: self.d.ending.b(f.t),
            home: ss(g.t_glide, g.t_rev, f.t),
            c: mid(me),
            foe: mid(foe),
        });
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
            tail,
        }
    }

    /// How it looks: before the bell, in the fight, after it.
    fn body(&self, s: &Scene<'_>) -> body::Look {
        match &s.tail {
            Some(n) => finale::look(n, self.face.look(&s.now)),
            None if s.t < self.d.bell => face::count_in(&s.now),
            None => self.face.look(&s.now),
        }
    }

    /// Whether the winner does what it wants with its beaten ball: then it is not its own any more.
    fn taken(&self, p: &PictureCtx, t: f64) -> bool {
        t >= p.t_hs && p.win != self.k && t < p.show.grid.t_glide && p.looks[p.win].takes_ko()
    }

    /// Whether there is anything of it to be seen. (An ACCORDION that has it folded makes its ball too small for that, and
    /// draws it itself.)
    fn seen(&self, p: &PictureCtx, me: &BallState, t: f64) -> bool {
        me.vis && !me.shattered && me.scale > 0.05 && !self.taken(p, t)
    }

    /// Where it is after the K.O., and how high; `gl`: how far on the way home.
    fn ends(&self, p: &PictureCtx, st: &mut BallState, t: f64, gl: f64) {
        let away = 1.0 - gl;
        if p.win == self.k {
            let q = finale::goes(&self.d, t);
            st.p = [st.p[0] + q[0] * away, st.p[1] + q[1] * away];
            st.lift = st.lift.max(LEGS + self.falls(p, t));
            return;
        }
        if self.taken(p, t) {
            return;
        }
        let from = p.p_ko[self.k];
        let b = finale::beaten(&self.d, from, t);
        st.p = [st.p[0] + (b.q[0] - from[0]) * away, st.p[1] + (b.q[1] - from[1]) * away];
        st.shattered = false;
        st.vis = true;
        st.scale = 1.0;
        st.glow = 0.0;
        st.lift = lerp(LEGS, b.up, away) + self.falls(p, t);
    }

    /// How high it still is after the K.O., if that has caught it in the air.
    fn falls(&self, p: &PictureCtx, t: f64) -> f64 {
        let u = ((t - p.t_hs) / 0.34).clamp(0.0, 1.0);
        self.d.poses.at(p.t_ko).up * (1.0 - u * u)
    }

    /// How deep ball `st` is painted.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0] - st.air_bias
    }

    /// How high its ball is at `t` of the fight.
    fn up(&self, t: f64) -> f64 {
        let pose = self.d.poses.at(t);
        let stands = LEGS * (1.0 - self.d.poses.held(t)) + pose.up;
        if self.d.grand(t).is_some() { DESK } else { stands }
    }

    /// The grand piano it is now.
    fn grand(&self, s: &Scene<'_>) -> Option<Grand> {
        let j = self.d.grand(s.t)?;
        let n = &s.now;
        let big = self.d.big(s.t);
        Some(Grand::of(j, s.t, big, n.foe.0 - n.c.0, n.hp, n.v.0, self.d.sooty(s.t)))
    }

    /// What of itself is before its ball, and the rest of it.
    fn own(&self, s: &Scene<'_>) -> (Board, Vec<Board>) {
        if let Some(g) = self.grand(s) {
            return (g.front(s.now.c, s.t), vec![g.middle(s.now.c, INK), g.back(s.now.c)]);
        }
        let look = self.body(s);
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
        let gone = d.bang(t);
        if gone.is_none() {
            for b in self.red(s) {
                b.lay(arr);
            }
        } else if let Some(b) = gone.filter(|b| t > b + 0.3) {
            // (the last puff is the foot on the burnt out stump, after a win)
            let foot = (d.ending.kind == Kind::Falls).then(|| d.ending.at(PUFF) - HITSTOP);
            let puffs = d
                .dares
                .iter()
                .copied()
                .chain([b + 0.75])
                .chain(foot)
                .filter(|a| *a <= t);
            boom::stump(arr, rows::red_at(cam), t, puffs.reduce(f64::max).map(|a| t - a));
        }
        for h in &d.hammers {
            let since = t - h.t0;
            if let Some(row) = h.row.filter(|_| h.kind == 0 && (0.0..0.36).contains(&since)) {
                rows::lane(arr, cam, row, h.key, since / 0.1);
            }
        }
        // (the farther row first: they meet in the corner)
        for row in 0..2 {
            rows::row(arr, cam, row, &d.keys(row, t));
        }
        road::draw(arr, cam, d, t);
        for r in &d.rounds {
            let (Some(l), Some((c, way))) = (r.leap, r.aim) else {
                continue;
            };
            let gone = r.stamp + 1.1 * d.beat;
            if t > l.t0 + 0.05 && t < gone.min(r.over + 0.2) {
                road::aim(arr, cam, c, way, (t - l.t0 - 0.05) / 0.2, (t * 3.2).fract());
            }
            road::patch(arr, cam, d, r, t);
        }
        for l in &d.lids {
            // it stands up and trembles, falls, lies a moment, and is gone up the rope
            if t >= l.t0 && t < l.snap + 0.42 {
                let up = ss(l.t0, l.t0 + 0.1, t) * (1.0 - ss(l.snap - 0.05, l.snap, t))
                    + ss(l.snap + 0.26, l.snap + 0.42, t);
                let shiver = if t < l.snap - 0.05 {
                    0.05 * bf_core::dmath::sin(70.0 * t)
                } else {
                    0.0
                };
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
        // they come up out of the dark in the count-in, behind its back
        let x = (t - d.bell) / d.beat;
        let beats = 1.0 - (2.0 * x).rem_euclid(1.0);
        let mut low = 74.0 * (1.0 - ss(-2.05, -1.5, x)) - 5.0 * board::hill(-1.6, -1.1, x);
        if let Some(n) = &s.tail {
            // and down there they wait while the big words stand where they are
            let b = n.b + AFTER_WORDS;
            low = 74.0 * ss(d.ko + 0.5, d.ko + 0.75, t) * (1.0 - ss(-0.6, -0.1, b)) - 5.0 * board::hill(-0.2, 0.3, b);
        }
        let down = |p: P2| (p.0, p.1 + low.round());
        let mut out = [
            rows::dynamite(down(rows::bundle_at(cam)), 5, Some(down(red)), self.spark(t)),
            rows::red_key(down(red), self.sinks(t), if hangs { 0.5 + 0.5 * beats } else { 0.0 }),
        ];
        if low > 0.5 {
            for b in &mut out {
                b.keep(|_, y| y < red.1 + 31.0);
            }
        }
        out
    }

    /// The light goes down while it does not dare, and stays on the red key, on the Piano and a little on the enemy.
    fn hush(&self, s: &Scene<'_>, img: &mut Pic) {
        let u = self.d.hush(s.t);
        if u < 0.02 {
            return;
        }
        let red = rows::red_at(s.f.cam);
        let spot = |c: P2, r: f64, x: f64, y: f64| {
            let (dx, dy) = ((x - c.0) / r, (y - c.1) / r);
            1.0 - ss(0.6, 1.25, (dx * dx + dy * dy).sqrt())
        };
        // (and on what it pokes with)
        let pole = self.body(s).pole.map(|(a, b)| {
            let c = s.now.c;
            ((c.0 + a.0, c.1 + a.1), (c.0 + b.0, c.1 + b.1))
        });
        let along = |a: P2, b: P2, x: f64, y: f64| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let u = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
            spot((a.0 + u * dx, a.1 + u * dy), 7.0, x, y)
        };
        for y in 0..bf_picture::config::H {
            for x in 0..bf_picture::config::W {
                let (fx, fy) = (x as f64, y as f64);
                let lit = spot(red, 62.0, fx, fy)
                    .max(spot(s.now.c, 62.0, fx, fy))
                    .max(0.45 * spot(s.now.foe, 52.0, fx, fy))
                    .max(pole.map_or(0.0, |(a, b)| along(a, b, fx, fy)));
                let k = 1.0 - 0.62 * u * (1.0 - lit);
                if k < 0.995 {
                    let i = y * bf_picture::config::W + x;
                    img.set(i, img.at(i).map(|v| v * k));
                }
            }
        }
    }

    /// The red key stands in the middle of the banner that is about it: RIGHT, the key, NOTE.
    fn over_banner(&self, s: &Scene<'_>, img: &mut Img<u8>, drawn: &[DrawnBall]) {
        let on = |r: &read::Right| s.t > r.t0 && s.t < r.t0 + BANNER;
        if s.tail.is_some() || self.d.bang(s.t).is_some() || !self.d.right.as_ref().is_some_and(on) {
            return;
        }
        let (front, rest) = self.own(s);
        let free = |x: i32, y: i32| {
            !drawn.iter().any(|d| {
                let (dx, dy) = (f64::from(x) + 0.5 - d.s.0, f64::from(y) + 0.5 - d.s.1);
                dx * dx + dy * dy < (d.rp + 6.0) * (d.rp + 6.0)
            }) && front.cv.get(x, y).is_none()
                && !rest.iter().any(|b| b.cv.get(x, y).is_some())
        };
        lay_bytes(img, &self.red(s)[1], free);
    }

    /// How far the red key is down (pixels).
    fn sinks(&self, t: f64) -> f64 {
        if let Some(a) = self.d.last.filter(|a| t > a - 0.1) {
            return 7.0 * ss(a - 0.05, a, t);
        }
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
    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, gl: f64) {
        if kk != self.k {
            if phase == Phase::Fight {
                let pose = self.d.poses.at(t.min(p.t_ko));
                if pose.foe_is != 0 {
                    st.lift = st.lift.max(pose.foe_up);
                    if pose.foe_is != is::INSIDE {
                        st.air_bias = st.air_bias.max(0.5);
                    }
                }
                if pose.foe_is == is::SEAT {
                    // (the key sinks with them)
                    st.lift -= self.sinks(t) / 30.0;
                }
                if t < p.t_ko && self.d.inside(t) {
                    st.vis = false;
                }
            }
            return;
        }
        let up = match phase {
            Phase::Fight => self.up(t.min(p.t_ko)),
            Phase::Tail => return self.ends(p, st, t, gl),
            Phase::Rev => LEGS,
        };
        if up > 0.0 {
            st.lift = st.lift.max(up);
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut items: Vec<(f64, Payload)> = Vec::new();
        let s = self.scene(p, f);
        items.push((f64::MAX, Box::new(Item::Floor)));
        let me = &f.fs[self.k];
        if self.seen(p, me, f.t) {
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
        if let Some(c) = self.d.waltz(s.t) {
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
                let look = self.body(&s);
                body::legs(s.now.c, &look).lay(&mut arr);
                body::back(s.now.c, &look).lay(&mut arr);
            }
            Item::Front => {
                let look = self.body(&s);
                body::front(s.now.c, &look, s.t).lay(&mut arr);
            }
            Item::Stick(front) => {
                if let Some(c) = self.d.waltz(s.t) {
                    sticks::draw(&mut arr, c, f.cam, s.t, s.now.c, front);
                    if front {
                        sticks::flying(&mut arr, c, f.cam, s.t, s.now.c);
                    }
                }
            }
            Item::Plank(i) => boom::plank(&mut arr, f.cam, &self.d, i, s.t),
            Item::Grand(layer) => {
                if let Some(g) = self.grand(&s) {
                    match layer {
                        0 => {
                            g.shadow(&mut arr, f.cam, f.fs[self.k].p);
                            g.back(s.now.c).lay(&mut arr);
                        }
                        1 => g.middle(s.now.c, p.col[1 - self.k].map(|v| v as u8)).lay(&mut arr),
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

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let (d, t, red) = (&self.d, self.clock(p, f.t), rows::red_at(f.cam));
        if boom::black(d, t) {
            let foe = px(f.cam, f.fs[1 - self.k].p, R);
            boom::soot_crowd(arr, f.cam, red, t, foe);
        }
        if !(f.t >= p.t_hs && finale::cat_gone(d, d.ending.b(f.t))) {
            // the cat in the front row: its head goes after every hammer
            let at = (red.0 - 52.0, red.1 - 2.0);
            let ham = d.hammers.iter().rfind(|h| t > h.t0 && t < h.t1 + 0.2);
            let to = ham.map_or(px(f.cam, f.fs[self.k].p, R), |h| {
                let u = ((t - h.t0) / (h.t1 - h.t0).max(0.05)).min(1.0);
                px(f.cam, [lerp(h.a[0], h.b[0], u), lerp(h.a[1], h.b[1], u)], 0.6)
            });
            let look = ((to.0 - at.0) / 40.0).round().clamp(-1.0, 1.0);
            cat::front_row(arr, at, look, (t * 0.7).rem_euclid(2.3) < 0.1);
        }
    }

    fn ball(&self, p: &PictureCtx, kk: usize, _st: &BallState, t: f64, glass: [f64; 3], roll: f64) -> ([f64; 3], f64) {
        if kk == self.k {
            // its beaten ball rolls
            let lies = t >= p.t_hs && p.win != self.k && !self.taken(p, t);
            let home = ss(p.show.grid.t_glide, p.show.grid.t_rev, t);
            let turn = if lies {
                finale::beaten(&self.d, p.p_ko[kk], t).turn * (1.0 - home)
            } else {
                0.0
            };
            return (glass, roll + turn.to_radians());
        }
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return (glass, roll);
        }
        (glass, roll + self.d.tumbles(t.min(p.t_ko)))
    }

    /// The red key and what goes on over it are drawn once more at full light: up there the picture is dim, and it is what
    /// everything is about.
    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let s = self.scene(p, f);
        self.hush(&s, img);
        let near = |x: i32, y: i32, k: usize| {
            drawn.iter().filter(|d| d.k == k).any(|d| {
                let (dx, dy) = (f64::from(x) + 0.5 - d.s.0, f64::from(y) + 0.5 - d.s.1);
                dx * dx + dy * dy < (d.rp + 6.0) * (d.rp + 6.0)
            })
        };
        let me = &f.fs[self.k];
        let own = self.seen(p, me, f.t).then(|| self.own(&s));
        let mine = |x: i32, y: i32| {
            near(x, y, self.k)
                || own
                    .as_ref()
                    .is_some_and(|(a, b)| a.cv.get(x, y).is_some() || b.iter().any(|b| b.cv.get(x, y).is_some()))
        };
        let foe = 1 - self.k;
        let waltz = self
            .d
            .waltz(s.t)
            .map(|c| sticks::boards(c, f.cam, s.t, s.now.c))
            .unwrap_or_default();
        let held = |x: i32, y: i32| waltz.iter().any(|b| b.cv.get(x, y).is_some());
        for b in &waltz {
            // (where the picture gets dim)
            lay_on(img, b, |x, y| y < 190 && !near(x, y, foe) && !mine(x, y));
        }
        match self.d.bang(s.t) {
            None => {
                for b in self.red(&s) {
                    lay_on(img, &b, |x, y| !near(x, y, foe) && !mine(x, y) && !held(x, y));
                }
                // where it jumps on the key itself it is up in the dark
                if let (Some((front, rest)), Some(_)) =
                    (&own, self.d.right.as_ref().and_then(|r| r.jump).filter(|j| s.t > j.0))
                {
                    let ball = |x: i32, y: i32| {
                        let (dx, dy) = (f64::from(x) + 0.5 - s.now.c.0, f64::from(y) + 0.5 - s.now.c.1);
                        dx * dx + dy * dy < 21.0 * 21.0
                    };
                    for b in rest.iter().rev() {
                        lay_on(img, b, |x, y| !ball(x, y) && !near(x, y, foe));
                    }
                    lay_on(img, front, |x, y| !near(x, y, foe));
                }
                // its foot over the key
                if self.d.grand(s.t).is_none()
                    && let Some((_, rest)) = &own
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
                let since = s.t - b;
                // (the Main Event and its remaster have no white flashes)
                if since < 1.0 / 30.0 && !p.no_white_flash() {
                    for y in 0..bf_picture::config::H {
                        for x in 0..bf_picture::config::W {
                            let i = y * bf_picture::config::W + x;
                            img.set(i, boom::bleach(img.at(i), mine(x as i32, y as i32)));
                        }
                    }
                }
                let mut c = Board::over(&[(0.0, 0.0), (359.0, 420.0)], 0.0);
                let who = self
                    .d
                    .right
                    .as_ref()
                    .and_then(|r| r.boom)
                    .filter(|b| b.1 && s.tail.is_none());
                let who = who.map(|_| s.now.foe);
                boom::corner(&mut c, red, since, who);
                let out = since > boom::IN_FIRE;
                lay_on(img, &c, |x, y| !mine(x, y) && !(out && near(x, y, foe)));
            }
            _ => {}
        }
        if let Some(b) = s.tail.as_ref().and_then(finale::cat_board) {
            // (whatever goes off beside it: there is not a hair out of place)
            lay_on(img, &b, |_, _| true);
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, _depth: &mut Img<f32>) {
        let s = self.scene(p, f);
        let Some(n) = &s.tail else { return };
        if p.win != self.k && !self.taken(p, f.t) {
            finale::teeth(arr, &self.d, px(f.cam, p.p_ko[self.k], R), f.t);
        }
        if self.d.ending.kind == Kind::Falls {
            finale::red_again(n).lay(arr);
        }
    }

    /// The red key comes down on the winner's head: on top of whatever that wears there.
    fn after_post(
        &self,
        p: &PictureCtx,
        img: &mut Img<u8>,
        _log: &mut DrawLog,
        f: &FrameCtx<'_>,
        _drawn: &[DrawnBall],
    ) {
        if f.t < p.t_hs || self.d.ending.kind != Kind::Hits {
            return;
        }
        let s = self.scene(p, f);
        let Some(n) = &s.tail else { return };
        lay_bytes(img, &finale::red_again(n), |_, _| true);
    }

    /// Black with soot: whoever sat on the red key, for a while; itself, for good.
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
        if kk == self.k {
            return;
        }
        let e = &self.d.ending;
        // whoever has beaten it is as black as itself in the end
        let late = match e.kind {
            Kind::Dares => e.a + 0.1,
            Kind::Hits => e.at(POP) + 0.06,
            _ => f64::INFINITY,
        };
        let since = match self.d.right.as_ref().and_then(|r| r.boom) {
            _ if t >= late => t - late,
            Some((b, true)) if t < p.t_hs => t.min(p.t_ko) - b,
            _ => return,
        };
        if (0.0..3.4).contains(&since) {
            boom::charred(arr, s, rp, 1.0 - ss(1.8, 3.4, since), t);
        }
    }

    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        if kk == self.k && t >= p.t_hs && p.win != self.k {
            return true;
        }
        let since = self.d.boom.map_or(-1.0, |b| self.clock(p, t) - b);
        kk != self.k && (0.0..boom::IN_FIRE).contains(&since)
    }

    fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, _depth: &Img<f32>) -> Vec<usize> {
        let me = &f.fs[self.k];
        if !self.seen(p, me, f.t) {
            return Vec::new();
        }
        let s = self.scene(p, f);
        let foe = &f.fs[1 - self.k];
        let over = foe.vis && Self::depth(f.cam, foe) < Self::depth(f.cam, me);
        let mut out = Vec::new();
        if let Some(b) = self.d.bang(s.t).filter(|b| s.t - b < boom::IN_FIRE) {
            // the fire is over whoever is in it
            let mut c = Board::over(&[(0.0, 0.0), (359.0, 420.0)], 0.0);
            boom::corner(&mut c, rows::red_at(f.cam), s.t - b, None);
            c.cv.each(|x, y, _| {
                if (0..360).contains(&x) && (0..640).contains(&y) {
                    out.push(y as usize * bf_picture::config::W + x as usize);
                }
            });
        }
        self.own(&s).0.cv.each(|x, y, _| {
            let (dx, dy) = (f64::from(x) - s.now.foe.0, f64::from(y) - s.now.foe.1);
            if (0..360).contains(&x) && (0..640).contains(&y) && !(over && dx * dx + dy * dy < 30.0 * 30.0) {
                out.push(y as usize * bf_picture::config::W + x as usize);
            }
        });
        out
    }

    fn bold_banner_parted(&self, _p: &PictureCtx, name: &str) -> Option<BannerParted> {
        (name == RIGHT_NOTE).then_some(BannerParted {
            y: 100.0,
            chars: 5,
            until: 132,
            from: 218,
        })
    }

    /// The red key stands where the Main Event lets down its great cloth: the cat washes itself there, and whoever comes down
    /// the row has the last two keys to go.
    fn needs_the_back(&self) -> Option<f64> {
        Some(self.d.ending.at(-7.0))
    }

    /// The number of whoever is shut in stands on their bump.
    fn over_ui(&self, p: &PictureCtx, img: &mut Img<u8>, log: &mut DrawLog, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let s = self.scene(p, f);
        self.over_banner(&s, img, drawn);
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

    /// It does not break: it rolls away. Its teeth fly.
    fn shatters(&self) -> bool {
        false
    }

    /// Its teeth along the crack, and the bomb.
    fn title_own_panel(&self) -> bool {
        true
    }

    fn title_panel_stays(&self) -> bool {
        true
    }

    fn title_pattern_with(&self, base: &mut RgbF, card: &Layout) {
        panel::draw(base, card, 0);
    }

    fn title_pattern_frames(&self) -> usize {
        panel::PICTURES
    }

    fn title_pattern_frame(&self, base: &mut RgbF, card: &Layout, i: usize, _n: usize) {
        panel::draw(base, card, i);
    }

    fn title_worn(&self, side: usize, r: f64) -> Option<[Img<u8>; 2]> {
        Some(panel::worn(side, r, 0))
    }

    fn title_worn_frames(&self) -> usize {
        panel::FACES
    }

    fn title_worn_frame(&self, side: usize, r: f64, i: usize) -> Option<[Img<u8>; 2]> {
        Some(panel::worn(side, r, i))
    }
}

/// Lays a drawing on the finished picture where `ok` says so.
fn lay_bytes(img: &mut Img<u8>, b: &Board, ok: impl Fn(i32, i32) -> bool) {
    b.cv.each(|x, y, c| {
        if x >= 0 && y >= 0 && (x as usize) < img.w && (y as usize) < img.h && ok(x, y) {
            img.px_mut(x as usize, y as usize).copy_from_slice(&c);
        }
    });
}

/// Lays a drawing on the graded picture where `ok` says so.
fn lay_on(img: &mut Pic, b: &Board, ok: impl Fn(i32, i32) -> bool) {
    b.cv.each(|x, y, c| {
        if (0..bf_picture::config::W as i32).contains(&x) && (0..bf_picture::config::H as i32).contains(&y) && ok(x, y)
        {
            img.set(y as usize * bf_picture::config::W + x as usize, c.map(f64::from));
        }
    });
}
