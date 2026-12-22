//! SLEEPWALK, drawn: the attack everybody remembers it for. A stack of bars thumps down and tumbles out into a road
//! (`road/lane.rs`, each bar in `road/slab.rs`), the nightcap is flicked off its mallet, and whoever it lands on hops up the
//! road fast asleep (`road/sleeper.rs`) to where the club waits (`road/club.rs`). Here is what lies on the floor, who is in
//! front of whom, and the wool that is left behind: a ball of yarn at the ropes for every SMACK.
//!
//! What this move owns outside its attack too: the yarn balls at the ropes, except while the sheep are out or everybody
//! dreams, and the Vibraphone's waddle.

mod club;
mod lane;
mod slab;
mod sleeper;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::act::{Act, Ball, Pose, Scene};
use super::draw::{
    CREAM, INK, P2, RING, W2, WHITE, WOOL, WOOL_SHADE, cap, clear_spot, deep, dim, dist, dust_ring, fill, lerp, lerp2,
    line, mix, polar, puff, px, rnd, shadow, spans, spring, ss, star, tufts, word, yarn,
};
use super::hands::{Hands, Mallet, STICK, hung};
use lane::{FLICK, Lane, Swing};
use slab::{CORD, Slab, THICK};

/// A ball of yarn that came off the club: when and where, to which place at the ropes, when it lies there, and until when it
/// is this move's (the sheep are made of it).
#[derive(Clone, Copy, Debug)]
struct Yarn {
    t: f64,
    from: W2,
    to: W2,
    lies: f64,
    until: f64,
}

/// SLEEPWALK: every road of the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Road {
    lanes: Vec<Lane>,
    yarn: Vec<Yarn>,
    /// Another move has begun since the last road: whatever is told now is not about it.
    shut: bool,
    /// The dreams, from when to when: no floor, so nothing on it.
    dreams: Vec<(f64, f64)>,
    side: usize,
    /// When the K.O. falls.
    ko: f64,
}

// The layers of one road, each its thousand.
const FLOOR: u32 = 0;
const BAR: u32 = 100;
const CAP: u32 = 200;
const ON_FOE: u32 = 300;
const YARN: u32 = 900_000;

/// Seconds after the K.O.'s freeze in which everything is cleared away.
const LASTS: f64 = 1.6;
/// A yarn ball's size on the picture: a mallet's head without its stick.
const BALL: f64 = 7.0;

impl Road {
    /// The road that is on at `t`: the last one begun, until everything of it is back where it belongs.
    fn now(&self, t: f64) -> Option<(usize, &Lane)> {
        let i = self.lanes.partition_point(|l| l.begins() <= t).checked_sub(1)?;
        let l = &self.lanes[i];
        (t < l
            .gone()
            .max(l.cap_home() + 0.4 * l.beat)
            .max(if l.caught.is_some() { l.club_back() } else { 0.0 }))
        .then_some((i, l))
    }

    /// The second mallet: it flicks the cap off, and dips as the cap comes back on it.
    fn second(s: &Scene<'_>, l: &Lane) -> Option<Mallet> {
        let mut m = Hands::stroll(s).rest?;
        let c = s.me_px();
        let (t, b) = (s.t, l.beat);
        let way = l.aim_x().signum();
        let flick = l.t0 + FLICK * b;
        let whip = ss(flick - 0.07, flick, t);
        let mut turn = -0.55 * ss(l.t0, l.t0 + 0.36 * b, t) * (1.0 - whip);
        turn += 0.85 * whip * if t < flick { 1.0 } else { spring(t - flick, 1.2, 6.0) };
        turn += 0.3 * spring(t - l.cap_home(), 2.6, 7.0);
        let th = dmath::atan2(m.head.1 - c.1, m.head.0 - c.0) + way * turn;
        // the grown club has the room it needs, and the sleeper in front of it is not poked in the face
        let th = match (l.club(s), l.caught) {
            (Some(k), Some(caught)) => {
                let off = |th: f64, a: f64| (th - a + PI).rem_euclid(TAU) - PI;
                let club = dmath::atan2(k.head.1 - c.1, k.head.0 - c.0);
                let d = off(th, club);
                let room = 0.55 + 0.022 * k.r;
                let th = if !k.front && d.abs() < room {
                    club + room.copysign(d)
                } else {
                    th
                };
                let e = s.foe_px();
                let at = dmath::atan2(e.1 - c.1, e.0 - c.0);
                let near = (1.0 - ss(84.0, 116.0, dist(c, e))) * ss(caught.t, caught.t + 0.3, t);
                let side = l.rest_side();
                let d = side * off(th, at);
                if d < 0.95 { th + side * near * (0.95 - d) } else { th }
            }
            _ => th,
        };
        m.grip = polar(c, th, 14.0);
        m.head = polar(c, th, STICK);
        Some(m)
    }

    /// How deep ball `kk` is painted.
    fn depth(s: &Scene<'_>, kk: usize) -> f64 {
        let st = &s.f.fs[kk];
        s.cam()
            .depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0]
            - st.air_bias
    }

    /// What lies on the floor: the light, the cords, the bars, the balls' shadows on them, the dust.
    fn draw_floor(s: &Scene<'_>, l: &Lane, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.t);
        let slabs = l.slabs(t, s.me);
        let lies: Vec<&Slab> = slabs.iter().filter(|b| !b.2).map(|b| &b.1).collect();
        // a hard patch of light under the bar that sounds, a little longer than the bar
        for b in lies.iter().filter(|b| b.lit > 0.02) {
            for (more, a) in [(0.56, 0.2), (0.26, 0.42)] {
                let q = Slab {
                    len: b.len + 2.0 * more,
                    wide: b.wide + 1.2 * more,
                    h: 0.0,
                    ..**b
                };
                let p = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(l, w)| q.at(cam, l, w, -1.0));
                fill(arr, &p, mix(CREAM, WHITE, 0.3), a * b.lit);
            }
        }
        for (_, b, _) in &slabs {
            b.shadow(arr, cam);
        }
        // the two cords, as far as bars lie on them
        let there: Vec<usize> = slabs.iter().filter(|b| !b.2).map(|b| b.0).collect();
        if let (Some(&lo), Some(&hi)) = (there.iter().min(), there.iter().max()) {
            let side = l.side();
            for c in [-CORD, CORD] {
                let at = |i: f64| {
                    let d = lane::STEP * i;
                    let q = [l.b0[0] + l.u[0] * d + side[0] * c, l.b0[1] + l.u[1] * d + side[1] * c];
                    px(cam, q, 0.09)
                };
                let (p, q) = (at(lo as f64 - 0.62), at(hi as f64 + 0.62));
                line(arr, p, q, 4.0, INK, 1.0);
                line(arr, (p.0, p.1 - 0.5), (q.0, q.1 - 0.5), 1.6, WOOL_SHADE, 0.75);
                for k in [p, q] {
                    super::draw::oval(arr, k, 3.0, 2.6, INK, 1.0);
                    super::draw::oval(arr, k, 1.7, 1.4, WOOL_SHADE, 1.0);
                }
            }
        }
        let mut order: Vec<&(usize, Slab, bool)> = slabs.iter().filter(|b| !b.2).collect();
        order.sort_by(|a, b| deep(cam, b.1.c, 0.0).total_cmp(&deep(cam, a.1.c, 0.0)));
        for (i, b, _) in order {
            b.draw(arr, cam);
            b.holes(arr, cam, l.bars[*i].1);
            // whoever is over it throws a shadow on it
            let top = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(l, w)| b.at(cam, l, w, 1.0));
            for st in s.f.fs.iter().filter(|st| st.vis) {
                let up = 1.0 / (1.0 + 0.5 * st.lift);
                let c = px(cam, st.p, b.h + THICK);
                let c = (c.0 + 3.0 + 4.0 * st.lift, c.1 + 2.0 + 3.0 * st.lift);
                let (rx, ry) = (25.0 * st.scale * up, 15.0 * st.scale * up);
                spans(&top, |x, y| {
                    let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
                    if dx * dx + dy * dy <= 1.0 {
                        dim(arr, x, y, 1.0 - 0.42 * up);
                    }
                });
            }
        }
        // every bar lands with a puff at both its ends
        for i in 0..l.n {
            let age = t - l.laid(i);
            if (0.0..0.3).contains(&age) && t < l.fold.t && l.bars.len() == l.n {
                let (len, aside) = l.bars[i];
                let (c, side) = (l.bar(i), l.side());
                for e in [-1.0, 1.0] {
                    let d = aside + e * (0.5 * len + 0.1 + 0.8 * age);
                    let p = px(cam, [c[0] + side[0] * d, c[1] + side[1] * d], 0.1 + 0.5 * age);
                    puff(arr, p, 5.0 * (1.0 - age / 0.3), [214.0, 208.0, 220.0], 0.9);
                }
            }
        }
        if let (Some(h), Some(c)) = (l.smack, l.caught) {
            let (n, far) = if c.swing == Swing::Nail { (12, 1.9) } else { (7, 1.1) };
            dust_ring(arr, cam, h.from, t - h.t, 0.55, n, far, l.seed());
        }
        if let Some(at) = l.bonk {
            dust_ring(arr, cam, s.me, t - at, 0.45, 7, 1.0, l.seed() + 5);
        }
    }

    /// Yarn ball `y` at `t`: where, how high, how far it has rolled, how big.
    fn yarn_at(&self, y: &Yarn, t: f64) -> Option<(W2, f64, f64, f64)> {
        if t < y.t || t >= y.until {
            return None;
        }
        let u = ((t - y.t) / (y.lies - y.t).max(1e-6)).clamp(0.0, 1.0);
        let go = 1.0 - (1.0 - u) * (1.0 - u);
        // knocked off high, two more hops, then it rolls out
        let high = if u < 0.4 {
            1.5 * dmath::sin(PI * (u / 0.4 * 0.75 + 0.25))
        } else if u < 0.62 {
            0.6 * dmath::sin(PI * (u - 0.4) / 0.22)
        } else if u < 0.75 {
            0.2 * dmath::sin(PI * (u - 0.62) / 0.13)
        } else {
            0.0
        };
        let far = dmath::hypot(y.to[0] - y.from[0], y.to[1] - y.from[1]);
        let way = (y.to[0] - y.from[0]) - (y.to[1] - y.from[1]);
        // no floor, no yarn on it
        let mut k = 1.0;
        for &(a, z) in &self.dreams {
            k *= 1.0 - ss(a, a + 0.35, t) * (1.0 - ss(z, z + 0.35, t));
        }
        // and at the end somebody tidies up
        k *= 1.0 - ss(self.ko + LASTS - 0.4, self.ko + LASTS - 0.05, t);
        (k > 0.02).then(|| (lerp2(y.from, y.to, go), high.max(0.0), 2.2 * far * go * way.signum(), k))
    }

    fn draw_yarn(&self, s: &Scene<'_>, y: &Yarn, arr: &mut Img<f32>) {
        let Some((q, h, roll, k)) = self.yarn_at(y, s.t) else {
            return;
        };
        let cam = s.cam();
        let p = px(cam, q, 0.0);
        shadow(arr, (p.0 + 2.0 + 3.0 * h, p.1 + 1.0 + 2.0 * h), 8.0 * k, 4.0 * k, 0.4);
        let c = px(cam, q, h);
        // the end it has come undone by trails after it, and is short once it lies
        let u = ((s.t - y.t) / (y.lies - y.t).max(1e-6)).clamp(0.0, 1.0);
        let back = lerp(1.6, 0.55, ss(0.5, 1.0, u)) * ss(0.0, 0.2, u);
        let d = [y.from[0] - y.to[0], y.from[1] - y.to[1]];
        let l = dmath::hypot(d[0], d[1]).max(1e-6);
        let mut last = (c.0, c.1 - 1.0);
        for i in 1..=9 {
            let v = f64::from(i) / 9.0;
            let w = 0.13 * dmath::sin(1.3 * TAU * v + 2.0 * roll);
            let g = [
                q[0] + d[0] / l * back * v - d[1] / l * w,
                q[1] + d[1] / l * back * v + d[0] / l * w,
            ];
            let e = px(cam, g, h * (1.0 - v) * (1.0 - v));
            line(arr, last, e, 3.4, INK, 0.9 * k);
            line(arr, last, e, 1.6, WOOL, k);
            last = e;
        }
        yarn(arr, (c.0, c.1 - BALL * k), BALL * k, roll, (1.0, 1.0), 1.0);
    }

    /// The blow: a star where the club meets the ball, and wool.
    fn draw_blow(s: &Scene<'_>, l: &Lane, arr: &mut Img<f32>) {
        let t = s.t;
        if let (Some(h), Some(c)) = (l.smack, l.caught) {
            let age = t - h.t;
            let e = px(s.cam(), h.from, R);
            let at = if c.swing == Swing::Nail { (e.0, e.1 + 14.0) } else { e };
            if (0.0..0.26).contains(&age) {
                star(arr, at, 30.0, 74.0, 11, age / 0.26, l.seed(), CREAM);
            }
            tufts(arr, at, age, 13, l.seed() + 9);
            // the wind behind the one that flies
            let u = age / (h.t1 - h.t).max(1e-6);
            if c.swing != Swing::Nail && (0.12..0.8).contains(&u) {
                let (now, was) = (s.foe_px(), px(s.cam(), h.from, R));
                let d = dmath::hypot(now.0 - was.0, now.1 - was.1);
                if d > 24.0 {
                    let w = ((now.0 - was.0) / d, (now.1 - was.1) / d);
                    let r = s.ball_r(s.foe);
                    let fade = ss(0.8, 0.45, u);
                    for (j, side) in [-0.78, -0.3, 0.24, 0.72].into_iter().enumerate() {
                        let from =
                            r * dmath::sin(PI * (0.5 + 0.5 * side)) + RING + 4.0 + 5.0 * rnd(l.seed(), 40 + j as u64);
                        let long = (d - from).min(16.0 + 22.0 * rnd(l.seed(), 50 + j as u64)) * fade;
                        if long < 4.0 {
                            continue;
                        }
                        let p = |b: f64| (now.0 - w.0 * b - w.1 * side * r, now.1 - w.1 * b + w.0 * side * r);
                        line(arr, p(from), p(from + long), 4.6, INK, 1.0);
                        line(arr, p(from), p(from + long), 2.4, CREAM, 1.0);
                    }
                }
            }
        }
        if let Some(k) = l.bonk {
            let age = t - k;
            let me = s.me_px();
            let top = (me.0, me.1 - s.ball_r(s.me) - RING + 4.0);
            if (0.0..0.26).contains(&age) {
                star(arr, top, 22.0, 60.0, 9, age / 0.26, l.seed() + 3, CREAM);
            }
            tufts(arr, top, age, 9, l.seed() + 13);
        }
    }

    /// The jab at the end of its own road: a poke with the bare end of nothing much.
    fn poke(s: &Scene<'_>, l: &Lane) -> Option<(P2, f64)> {
        let (at, _) = l.jab?;
        let b = l.beat;
        let (me, foe) = (s.me_px(), s.foe_px());
        let th = dmath::atan2(foe.1 - me.1, foe.0 - me.0);
        let (from, to) = (at - 0.34 * b, at + 0.55 * b);
        if s.t < from || s.t >= to {
            return None;
        }
        // back, out, and in again
        let long = if s.t < at - 0.05 {
            lerp(STICK, 36.0, ss(from, at - 0.1 * b, s.t))
        } else if s.t < at {
            lerp(36.0, 82.0, (s.t - at + 0.05) / 0.05)
        } else {
            lerp(82.0, STICK, ss(at + 0.05, to, s.t))
        };
        let c = Hands::stroll(s).club?.head;
        let rest = dmath::atan2(c.1 - me.1, c.0 - me.0);
        let on = ss(from, from + 0.18 * b, s.t) * (1.0 - ss(at + 0.2 * b, to, s.t));
        let d = (th - rest + PI).rem_euclid(TAU) - PI;
        Some((polar(me, rest + d * on, long), on))
    }
}

impl Act for Road {
    fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "vb_road" => {
                self.shut = false;
                self.lanes.push(Lane::start(e));
            }
            "vs_start" | "vp_start" | "vb_tune" => {
                self.shut = true;
                if e.kind == "vs_start" {
                    // they grow legs
                    for y in &mut self.yarn {
                        y.until = y.until.min(e.t);
                    }
                }
                if e.kind == "vb_tune" {
                    self.dreams.push((e.t, f64::MAX));
                }
            }
            "vd_end" => {
                if let Some(d) = self.dreams.last_mut() {
                    d.1 = e.t;
                }
            }
            "vb_yarn" => {
                let y = Yarn {
                    t: e.t,
                    from: [e.f(4), e.f(5)],
                    to: [e.f(6), e.f(7)],
                    lies: e.f(8),
                    until: f64::MAX,
                };
                // the one that lies there is taken along
                for o in self.yarn.iter_mut().filter(|o| o.to == y.to) {
                    o.until = o.until.min(y.lies);
                }
                self.yarn.push(y);
            }
            _ => {
                if let Some(l) = self.lanes.last_mut().filter(|_| !self.shut) {
                    l.read(e);
                }
            }
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.side = k;
        self.ko = p.t_ko.min(1e9);
        let mut walked = 0;
        for l in &mut self.lanes {
            l.finish(p, k, walked, p.shard_seed);
            walked += usize::from(l.caught.is_some());
        }
    }

    /// What is in the air at the K.O. comes down, what lies there is tidied away.
    fn lasts(&self) -> f64 {
        LASTS
    }

    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let lane = self.now(t).map(|v| v.1);
        if !own {
            return lane?.foe_ball(t, pose);
        }
        if let Some(b) = lane.and_then(|l| l.me_ball(t, pose)) {
            return Some(b);
        }
        // it waddles: over the foot it stands on
        if !(0..=2).contains(&pose.mode) || pose.me_z > 0.0 {
            return None;
        }
        let at = |t: f64| p.run.p(p.sim_i(t.max(p.show.grid.t_fight).min(p.t_ko)), self.side);
        let half = 0.5 * p.show.grid.beat;
        let (a, b) = (at(t - half), at(t + half));
        let fast = dmath::hypot(b[0] - a[0], b[1] - a[1]) / (2.0 * half);
        let n = (t - p.show.grid.t_fight) / p.show.grid.beat;
        let turn = 0.13 * dmath::sin(PI * n) * ss(0.3, 1.2, fast);
        (turn.abs() > 0.004).then(|| Ball { turn, ..Ball::up(0.0) })
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        let (_, l) = self.now(s.t)?;
        let base = Hands::stroll(s);
        let c = s.me_px();
        let mut club = base.club;
        if let Some(k) = l.club(s) {
            let d = dmath::hypot(k.head.0 - c.0, k.head.1 - c.1).max(1.0);
            club = (!k.front).then(|| Mallet {
                grip: super::draw::lerp_p(c, k.head, (14.0 / d).min(0.9)),
                head: k.head,
                w: lerp(
                    super::hands::THICK,
                    6.0,
                    (k.r - super::hands::HEAD) / (club::GROWN - super::hands::HEAD),
                ),
                r: k.r,
                roll: k.roll,
                front: false,
            });
        } else if let (Some((head, on)), Some(m)) = (Self::poke(s, l), base.club) {
            club = Some(Mallet {
                grip: polar(c, dmath::atan2(head.1 - c.1, head.0 - c.0), 14.0),
                head,
                front: on > 0.5,
                ..m
            });
        }
        let rest = Self::second(s, l);
        let hat = if l.cap(s).is_some() {
            None
        } else {
            rest.as_ref().zip(base.hat).map(|(m, h)| hung(m, h.left, h.th))
        };
        Some(Hands {
            club,
            rest,
            hat,
            slippers: true,
        })
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        for (j, y) in self.yarn.iter().enumerate() {
            if let Some((q, h, _, _)) = self.yarn_at(y, s.t) {
                out.push((deep(s.cam(), q, h + 0.2), YARN + j as u32));
            }
        }
        let Some((i, l)) = self.now(s.t) else {
            return out;
        };
        let id = |n: u32| 1000 * i as u32 + n;
        out.push((f64::MAX, id(FLOOR)));
        for (n, b, _) in l.slabs(s.t, s.me).iter().filter(|b| b.2) {
            // (a stack: the upper ones over the lower)
            out.push((deep(s.cam(), b.c, 0.0) - 0.05 - 0.4 * b.h, id(BAR + *n as u32)));
        }
        if l.cap(s).is_some_and(|c| c.lies) {
            let q = if l.lost { s.me } else { l.bar(l.n - 1) };
            out.push((deep(s.cam(), q, 0.1), id(CAP)));
        }
        if s.f.fs[1 - s.k].vis {
            out.push((Self::depth(s, 1 - s.k) - 0.012, id(ON_FOE)));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        if layer >= YARN {
            if let Some(y) = self.yarn.get((layer - YARN) as usize) {
                self.draw_yarn(s, y, arr);
            }
            return;
        }
        let Some(l) = self.lanes.get(layer as usize / 1000) else {
            return;
        };
        match layer % 1000 {
            FLOOR => Self::draw_floor(s, l, arr),
            CAP => {
                if let Some(c) = l.cap(s) {
                    shadow(arr, (c.at.0 + 1.0, c.at.1 - 1.0), 15.0 * c.k, 4.0 * c.k, 0.4);
                    cap(arr, c.at, c.k, c.left, c.th, c.sq);
                }
            }
            ON_FOE => l.draw_print(s, arr),
            n => {
                let n = (n - BAR) as usize;
                for (_, b, _) in l.slabs(s.t, s.me).iter().filter(|b| b.2 && b.0 == n) {
                    b.draw(arr, s.cam());
                }
            }
        }
    }

    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, _drawn: &[DrawnBall]) {
        let Some((_, l)) = self.now(s.t) else { return };
        l.draw_eyes(s, arr);
    }

    fn tops(&self, t: f64) -> bool {
        self.now(t).is_some_and(|(_, l)| {
            let on = |a: f64, b: f64| (a..b).contains(&t);
            on(l.t0 + FLICK * l.beat, l.cap_home())
                || l.smack.is_some_and(|h| on(h.t - l.beat, h.t + 1.2 * l.beat))
                || l.bonk.is_some_and(|k| on(k, k + 1.5 * l.beat))
        })
    }

    /// The cap in the air and on a head, the z's, the club as it comes round.
    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some((_, l)) = self.now(s.t) else { return };
        let hat = l.cap(s).filter(|c| !c.lies);
        l.draw_flat_ring(s, arr);
        Self::draw_blow(s, l, arr);
        let club = l.club(s).filter(|_| s.f.fs[s.k].vis);
        if let Some(c) = club.filter(|c| !c.front) {
            l.draw_winding(s, arr, &c);
        }
        l.draw_whoosh(s, arr);
        // (a club that comes down from above flattens the cap; one that lies beside it is behind it)
        let nail = l.caught.is_some_and(|c| c.swing == Swing::Nail) || l.bonk.is_some();
        if let Some(c) = club.filter(|c| c.front && !nail) {
            l.draw_club(s, arr, &c);
        }
        if let Some(c) = hat {
            cap(arr, c.at, c.k, c.left, c.th, c.sq);
        }
        if let Some(c) = club.filter(|c| c.front && nail) {
            l.draw_club(s, arr, &c);
        }
        l.draw_zs(s, arr);
        if let Some(k) = l.bonk {
            let age = s.t - k;
            if (0.0..0.9 * l.beat).contains(&age) {
                let me = s.me_px();
                // (under it, or beside it, wherever the enemy's number was not as it struck)
                let at = |kk: usize| px(s.cam(), s.was(kk, k), R);
                let (own, foe) = (at(s.k), at(1 - s.k));
                let spots = [(0.0, 58.0), (-74.0, 26.0), (74.0, 26.0)].map(|d| (own.0 + d.0, own.1 + d.1));
                let spot = clear_spot(&spots, (40.0, 12.0), &[foe]);
                let off = (spot.0 - own.0, spot.1 - own.1);
                let grow = super::draw::pop(age / 0.13) * (1.0 - ss(0.75 * l.beat, 0.9 * l.beat, age));
                // (not as a speck)
                if grow > 0.3 {
                    word(
                        arr,
                        "BONK!",
                        (me.0 + off.0, me.1 + off.1),
                        3,
                        grow,
                        [CREAM, [255.0, 200.0, 120.0]] as [V3; 2],
                        1.0,
                    );
                }
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "vb_smack" => Some(if e.i(8) == 2 { 1.3 } else { 0.9 }),
            "vb_bonk" => Some(0.8),
            "vb_jab" if e.i(5) != 0 => Some(0.3),
            _ => None,
        }
    }
}
