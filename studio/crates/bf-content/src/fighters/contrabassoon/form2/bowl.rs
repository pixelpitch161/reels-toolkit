//! FISHBOWL in the picture. Every fighter is a glass ball: the silver crook of the instrument bends over the enemy like a tap
//! and fills it up in three goes, a goldfish drops in, the water slops from side to side, and once there is a hole in the
//! glass it leaves by it and drives the enemy round the ring.
//!
//! The first time the duck sits on top and looks at the fish; the second time it is in there itself.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene, is, was};
use super::kit::{
    self, FOAM, INK, P2, Pix, RED, STEEL, W2, WATER, WHITE, crown, deep, drops, duck, fish, jet, lerp, lerp_p, line,
    oval, polar, pop, ppu, puddle, px, rnd, ss, star, step_from, tube,
};

/// How full the last third makes it.
const FULL: f64 = 0.86;
/// Seconds a third takes to run in, and the water to slop out.
const RUNS_IN: f64 = 0.3;
const SLOPS: f64 = 0.22;
/// How far the waterline tilts (radians).
const TILT: f64 = 0.42;

/// One FISHBOWL.
#[derive(Clone, Debug)]
struct One {
    t0: f64,
    taps: Vec<f64>,
    fish: f64,
    tinks: Vec<(f64, bool, W2)>,
    /// The hole: when, where on the enemy's edge, which way it looks.
    hole: Option<(f64, W2, W2)>,
    misses: Vec<f64>,
    bumps: Vec<(f64, W2, W2)>,
    /// When it is empty, where, and whether it was driven round.
    out: Option<(f64, W2, bool)>,
    end: f64,
    /// Whether the duck is in it, not the fish.
    duck: bool,
}

impl One {
    /// How full it is at `t`, from 0 to 1.
    fn full(&self, t: f64) -> f64 {
        let mut f = 0.0;
        for (i, &t0) in self.taps.iter().enumerate() {
            let to = FULL * (i + 1) as f64 / 3.0;
            f += (to - f) * ss(t0, t0 + RUNS_IN, t);
        }
        if let Some((t0, ..)) = self.hole {
            let t1 = self.out.map_or(t0 + 0.8, |o| o.0);
            f *= 1.0 - 0.92 * ((t - t0) / (t1 - t0).max(0.05)).clamp(0.0, 1.0);
        }
        if let Some((t1, ..)) = self.out {
            f *= 1.0 - ((t - t1) / SLOPS).clamp(0.0, 1.0);
        }
        f
    }

    fn on(&self, t: f64) -> bool {
        t >= self.t0 && t < self.end
    }
}

/// All of them.
#[derive(Default)]
pub(super) struct Fishbowl {
    k: usize,
    beat: f64,
    all: Vec<One>,
    /// A fish that has landed on the floor stays there, until the bowl takes it.
    landed: Vec<(f64, W2)>,
    drained: f64,
}

mod kind {
    pub(super) const FLOOR: u32 = 0;
    pub(super) const CROOK: u32 = 1;
    pub(super) const JET: u32 = 2;
    pub(super) const SPLASH: u32 = 3;
    pub(super) const SITS: u32 = 4;
    pub(super) const GLASS: u32 = 5;
    pub(super) const LANDS: u32 = 6;
}

impl Fishbowl {
    fn now(&self, t: f64) -> Option<&One> {
        self.all.iter().find(|o| o.on(t))
    }

    /// How the waterline tilts at `t`: the engine pushes the enemy to and fro in the same time.
    fn tilt(&self, o: &One, t: f64) -> f64 {
        let x = (t - o.t0) / self.beat;
        let mut a = TILT * dmath::sin(x * 0.5 * TAU);
        // a new load makes it jump
        for &t0 in o.taps.iter().chain(o.tinks.iter().map(|q| &q.0)) {
            let age = t - t0;
            if (0.0..0.8).contains(&age) {
                a += 0.3 * dmath::exp(-5.0 * age) * dmath::sin(26.0 * age);
            }
        }
        a
    }

    /// The crook over the enemy: from the plumber's glass up and over, and down to the tap.
    fn crook(&self, s: &Scene<'_>, o: &One, arr: &mut Pix) {
        let t = s.t;
        let (me, foe) = (s.me_px(), s.foe_px());
        let r = s.ball_r(s.foe);
        // it unfolds, and folds away once the fish is in
        let u = ss(o.t0 - 0.12, o.t0 + 0.1, t) * (1.0 - ss(o.fish + 0.35, o.fish + 0.6, t));
        if u < 0.05 {
            return;
        }
        let from = (me.0, me.1 - 0.8 * r);
        let tap = (foe.0, foe.1 - r - 21.0);
        let high = from.1.min(tap.1) - 26.0;
        // up, over, down: rounded corners
        let bend = 9.0_f64.min(0.45 * (tap.0 - from.0).abs());
        let way = (tap.0 - from.0).signum();
        let mut pts = vec![from, (from.0, high + bend)];
        for i in 1..=3 {
            let a = f64::from(i) / 3.0 * std::f64::consts::FRAC_PI_2;
            pts.push((
                from.0 + way * bend * (1.0 - dmath::cos(a)),
                high + bend * (1.0 - dmath::sin(a)),
            ));
        }
        for i in 0..=3 {
            let a = f64::from(i) / 3.0 * std::f64::consts::FRAC_PI_2;
            pts.push((
                tap.0 - way * bend * (1.0 - dmath::sin(a)),
                high + bend * (1.0 - dmath::cos(a)),
            ));
        }
        pts.push(tap);
        let far: f64 = pts.windows(2).map(|w| kit::dist(w[0], w[1])).sum::<f64>() * u;
        let mut left = far;
        let mut some = vec![pts[0]];
        for w in pts.windows(2) {
            let l = kit::dist(w[0], w[1]);
            if l >= left {
                some.push(lerp_p(w[0], w[1], left / l.max(1e-6)));
                break;
            }
            some.push(w[1]);
            left -= l;
        }
        // the water first: it comes out of the tap
        if u > 0.95 {
            for &t0 in &o.taps {
                let age = t - t0;
                if (0.0..RUNS_IN + 0.12).contains(&age) {
                    let to = foe.1 + r * (1.0 - 2.0 * o.full(t)).clamp(-0.6, 0.8);
                    let top = lerp(tap.1, to, ((age - RUNS_IN) / 0.12).clamp(0.0, 1.0));
                    let low = lerp(tap.1, to, (age / 0.07).min(1.0));
                    if low > top + 1.0 {
                        line(arr, (tap.0, top), (tap.0, low), 11.0, INK, 1.0);
                        kit::bar_in(arr, (tap.0, low), (tap.0, top), 8.0, WATER);
                        oval(arr, (tap.0, low), 6.5, 4.0, FOAM, 1.0);
                    }
                }
            }
        }
        tube(arr, &some, 9.0, STEEL);
        // its end: a collar, and the wheel that opens it
        if u > 0.95 {
            line(arr, (tap.0 - 7.0, tap.1), (tap.0 + 7.0, tap.1), 6.4, INK, 1.0);
            line(arr, (tap.0 - 6.0, tap.1), (tap.0 + 6.0, tap.1), 3.4, STEEL[2], 1.0);
            let w = (tap.0, high - 1.0);
            let spin: f64 = o.taps.iter().map(|&t0| 2.4 * ss(t0 - 0.1, t0 + 0.08, t)).sum();
            line(arr, (w.0, w.1 - 9.0), w, 4.6, INK, 1.0);
            let c = (w.0, w.1 - 10.0);
            oval(arr, c, 10.0, 5.6, INK, 1.0);
            oval(arr, c, 8.2, 4.0, RED[1], 1.0);
            for i in 0..3 {
                let a = spin + f64::from(i) * TAU / 3.0;
                let q = (c.0 + 7.6 * dmath::cos(a), c.1 + 3.6 * dmath::sin(a));
                line(arr, c, q, 1.8, RED[2], 1.0);
            }
        }
    }

    /// What the enemy's water does to its glass: `rp` its radius on the picture.
    fn water(&self, o: &One, t: f64, arr: &mut Pix, c: P2, rp: f64) {
        let f = o.full(t);
        if f < 0.02 {
            return;
        }
        let r = rp - 0.5;
        let a = self.tilt(o, t);
        let (co, si) = (dmath::cos(a), dmath::sin(a));
        // where the waterline is, from the middle down (radii)
        let y0 = 1.0 - 2.0 * f;
        let rows = -r.ceil() as i64..=r.ceil() as i64;
        for dy in rows.clone() {
            for dx in rows.clone() {
                let (x, y) = (dx as f64 / r, dy as f64 / r);
                let d = x * x + y * y;
                if d > 1.0 {
                    continue;
                }
                // along and across the waterline
                let (u, v) = (x * co + y * si, -x * si + y * co);
                let v = (v - y0 + 0.03 * dmath::sin(9.0 * u + 13.0 * t)) * r;
                if v < 0.0 {
                    continue;
                }
                let (px, py) = ((c.0.round() as i64) + dx, (c.1.round() as i64) + dy);
                if v < 3.0 {
                    kit::put(arr, px, py, FOAM, 1.0);
                } else if v < 4.6 {
                    kit::put(arr, px, py, WATER[0], 1.0);
                } else {
                    // deep at the bottom, light at the right edge; what is in it is still to be seen
                    let (col, k) = if d > 0.8 && x > 0.1 {
                        (WATER[2], 0.9)
                    } else if d > 0.72 || y > 0.55 {
                        (WATER[0], 0.8)
                    } else {
                        (WATER[1], 0.68)
                    };
                    kit::put(arr, px, py, col, k);
                }
            }
        }
        // bubbles
        for i in 0..4 {
            let u = (t * (0.7 + 0.2 * rnd(i, 1)) + rnd(i, 2)).rem_euclid(1.0);
            let q = (0.7 * (2.0 * rnd(i, 3) - 1.0), 0.85 - (0.85 - y0 - 0.15) * u);
            if q.1 > y0 + 0.2 && q.0 * q.0 + q.1 * q.1 < 0.75 {
                let p = (c.0 + r * q.0 + 1.5 * dmath::sin(9.0 * t + i as f64), c.1 + r * q.1);
                oval(arr, p, 1.7, 1.7, WATER[2], 1.0);
            }
        }
        // who lives there
        let x = (t - o.t0) / self.beat;
        if t < o.fish - 0.05 || f < 0.12 {
            return;
        }
        let drop = ss(o.fish, o.fish + 0.25, t);
        let scared = o
            .tinks
            .iter()
            .map(|q| t - q.0)
            .filter(|a| (0.0..0.7).contains(a))
            .fold(0.0, |_, a| dmath::exp(-4.0 * a));
        if o.duck {
            // it floats, whatever happens
            let q = (c.0 - 0.1 * r * dmath::sin(x * 0.5 * TAU), c.1 + r * (y0 + 0.12));
            duck(arr, q, 0.85 * drop, (x / 4.0).floor() as i64 % 2 == 0, 0.6 * a);
            return;
        }
        let swim = x * 0.5 * TAU + 9.0 * scared * dmath::sin(20.0 * t);
        let left = dmath::cos(swim) > 0.0;
        let q = (
            -0.48 * dmath::sin(swim),
            (y0 + 1.0) * 0.5 + 0.08 * dmath::sin(1.7 * swim),
        );
        let q = (c.0 + r * q.0, lerp(c.1 - 0.9 * r, c.1 + r * q.1, drop));
        fish(arr, q, 1.0, left, 0.25 * dmath::sin(11.0 * t) + 1.2 * (1.0 - drop));
    }

    /// The water that drives the enemy round: a jet out of the hole, against the way it goes.
    fn drive(&self, s: &Scene<'_>, o: &One, arr: &mut Pix) {
        let Some((t0, _, hole)) = o.hole else { return };
        let t1 = o.out.map_or(t0, |q| q.0);
        if s.t < t0 || s.t > t1 {
            return;
        }
        let th = self.back(s.p, t0, hole, s.t);
        let u = (s.t - t0) / (t1 - t0).max(0.05);
        let far = lerp(2.2, 1.2, u);
        let (a, b) = (step_from(s.foe, th, 0.42, 0.0), step_from(s.foe, th, 0.42 + far, 0.0));
        let (a, b) = (px(s.cam(), a, 0.55), px(s.cam(), b, 0.12));
        jet(arr, a, b, lerp(17.0, 10.0, u), 1.0, s.t);
    }

    /// Which way the water leaves at `t`: against the way it flies.
    fn back(&self, p: &PictureCtx, t0: f64, hole: W2, t: f64) -> f64 {
        let (a, b) = (was(p, 1 - self.k, t - 0.05), was(p, 1 - self.k, t + 0.02));
        let v = [b[0] - a[0], b[1] - a[1]];
        if t < t0 + 0.06 || dmath::hypot(v[0], v[1]) < 0.02 {
            return dmath::atan2(hole[1], hole[0]);
        }
        dmath::atan2(-v[1], -v[0])
    }
}

impl Act for Fishbowl {
    fn read(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "cfa_start" {
            self.all.push(One {
                t0: e.t,
                taps: Vec::new(),
                fish: f64::INFINITY,
                tinks: Vec::new(),
                hole: None,
                misses: Vec::new(),
                bumps: Vec::new(),
                out: None,
                end: f64::INFINITY,
                duck: self.all.len() % 2 == 1,
            });
            return;
        }
        if e.kind == "cfc_seat" {
            self.drained = e.t;
        }
        let Some(o) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "cfa_tap" => o.taps.push(e.t),
            "cfa_fish" => o.fish = e.t,
            "cfa_tink" => o.tinks.push((e.t, e.i(4) == 1, at(5))),
            "cfa_clonk" if e.i(3) == 1 => o.hole = Some((e.t, at(4), at(6))),
            "cfa_clonk" => o.misses.push(e.t),
            "cfa_bump" => o.bumps.push((e.t, at(4), at(6))),
            "cfa_out" => o.out = Some((e.t, at(3), e.i(5) == 1)),
            "cfa_end" => o.end = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        self.beat = p.show.grid.beat;
        if self.drained <= 0.0 {
            self.drained = f64::INFINITY;
        }
        for o in &mut self.all {
            // (something else cut it short)
            if o.end.is_infinite()
                && let Some((t, ..)) = o.out
            {
                o.end = t + 1.5 * self.beat;
            }
            if let Some((t, at, _)) = o.out
                && o.fish.is_finite()
                && !o.duck
            {
                self.landed.push((t, at.map(|v| v.clamp(-2.4, 2.4))));
            }
        }
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let o = self.now(t)?;
        if own {
            return None;
        }
        let f = o.full(t);
        if f < 0.02 && pose.foe_is != is::ROUND {
            return None;
        }
        // it swells with what is in it, and wobbles like a full balloon
        let mut b = Ball::of_foe(pose);
        b.scale = 1.0 + 0.16 * f / FULL;
        let mut w = 0.03 * f * dmath::sin((t - o.t0) / self.beat * TAU);
        for &t0 in &o.taps {
            let age = t - t0;
            if (0.0..0.5).contains(&age) {
                w += 0.12 * dmath::exp(-7.0 * age) * dmath::cos(30.0 * age);
            }
        }
        for q in &o.bumps {
            let u = 1.0 - (t - q.0) / 0.2;
            if (0.0..1.0).contains(&u) {
                w += 0.2 * u;
            }
        }
        // (it is its water that turns, not what floats in it)
        b.turn = if pose.foe_is == is::ROUND {
            0.5 * pose.foe_turn
        } else {
            0.0
        };
        Some(b.squash(1.0 + w, 1.0 - w))
    }

    fn inside(&self, _p: &PictureCtx, t: f64, own: bool, arr: &mut Pix, s: P2, rp: f64) {
        if own {
            return;
        }
        if let Some(o) = self.now(t) {
            self.water(o, t, arr, s, rp);
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let (cam, t) = (s.cam(), s.t);
        let mut all = Vec::new();
        if self.landed.iter().any(|q| t >= q.0) && t < self.drained + 0.4 {
            all.push((f64::MAX, kind::FLOOR));
        }
        for (i, q) in self.landed.iter().enumerate() {
            if t >= q.0 && t < self.drained {
                all.push((deep(cam, q.1, 0.2), kind::LANDS * 1000 + i as u32));
            }
        }
        let Some(o) = self.now(t) else { return all };
        let ball = deep(cam, s.foe, R + s.foe_z);
        if t < o.fish.min(o.t0 + 4.0 * self.beat) + 0.6 {
            all.push((ball.min(deep(cam, s.me, R)) - 0.5, kind::CROOK * 1000));
        }
        if o.hole.is_some_and(|h| t >= h.0) {
            all.push((ball + 0.3, kind::JET * 1000));
        }
        all.push((ball - 0.45, kind::GLASS * 1000));
        if !o.duck && o.full(t) > 0.3 && o.hole.is_none_or(|h| t < h.0 + 0.6) {
            all.push((ball - 0.5, kind::SITS * 1000));
        }
        if o.out.is_some_and(|q| t >= q.0 && t < q.0 + 0.7) {
            all.push((ball - 0.6, kind::SPLASH * 1000));
        }
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        let (cam, t) = (s.cam(), s.t);
        let i = (layer % 1000) as usize;
        match layer / 1000 {
            kind::FLOOR => {
                for (i, &(t0, at)) in self.landed.iter().enumerate() {
                    let r = 0.52 * ss(t0, t0 + 0.4, t) * (1.0 - ss(self.drained, self.drained + 0.35, t));
                    puddle(arr, cam, at, r, s.tick(), 40 + i as u64);
                }
                // the wet way it has gone
                if let Some(o) = self.all.iter().rev().find(|o| o.hole.is_some_and(|h| t >= h.0))
                    && let (Some((t0, ..)), Some((t1, ..))) = (o.hole, o.out)
                {
                    let n = ((t1 - t0) / 0.05).ceil() as i64;
                    for j in 0..n {
                        let tj = t0 + 0.05 * j as f64;
                        let age = t - tj;
                        if (0.0..0.75).contains(&age) {
                            let q = s.was(1 - self.k, tj);
                            let c = px(cam, q, 0.0);
                            let w = 13.0 * (1.0 - age / 0.75);
                            oval(arr, c, w + 1.6, 0.8 * w + 1.6, INK, 1.0);
                        }
                    }
                    for j in 0..n {
                        let tj = t0 + 0.05 * j as f64;
                        let age = t - tj;
                        if (0.0..0.75).contains(&age) {
                            let q = s.was(1 - self.k, tj);
                            let c = px(cam, q, 0.0);
                            let w = 13.0 * (1.0 - age / 0.75);
                            oval(arr, c, w, 0.8 * w, WATER[1], 1.0);
                            if j % 3 == 0 {
                                oval(arr, (c.0 - 0.3 * w, c.1 - 0.3 * w), 0.3 * w, 0.2 * w, FOAM, 1.0);
                            }
                        }
                    }
                }
            }
            kind::LANDS => {
                // the fish has come out with the water; it is well
                let (t0, at) = self.landed[i];
                let age = t - t0;
                let u = (age / 0.4).min(1.0);
                let c = px(cam, at, 0.0);
                if u < 1.0 {
                    let from = px(cam, at, R);
                    let p = lerp_p(from, c, u);
                    fish(arr, (p.0, p.1 - 60.0 * u * (1.0 - u)), 1.0, false, 9.0 * u);
                } else {
                    let a = 2.1 * age;
                    let r = 0.2 * ppu(cam, at, 0.0);
                    let q = (c.0 + r * dmath::cos(a), c.1 + 0.6 * r * dmath::sin(a));
                    fish(arr, q, 0.9, dmath::sin(a) > 0.0, 0.0);
                }
            }
            _ => {
                let Some(o) = self.now(t) else { return };
                match layer / 1000 {
                    kind::CROOK => self.crook(s, o, arr),
                    kind::JET => self.drive(s, o, arr),
                    kind::GLASS => self.glass(s, o, arr),
                    kind::SITS => {
                        let c = s.foe_px();
                        let r = s.ball_r(s.foe) * (1.0 + 0.16 * o.full(t) / FULL);
                        let on = o.taps.get(1).copied().unwrap_or(o.t0);
                        let u = ((t - on) / 0.25).clamp(0.0, 1.0);
                        let off = o.hole.map_or(0.0, |h| ((t - h.0) / 0.6).clamp(0.0, 1.0));
                        let a = self.tilt(o, t);
                        // it sits up there and looks down at the fish; at the blow it is off, upright
                        let q = (
                            c.0 + 0.5 * r * a - 40.0 * off,
                            c.1 - r - 7.0 - 60.0 * (1.0 - u) * (1.0 - u) - 110.0 * off * (1.0 - off) + 60.0 * off,
                        );
                        duck(arr, q, pop(u) * (1.0 - off * off), a > 0.0, 0.5 * a);
                    }
                    kind::SPLASH => {
                        if let Some((t1, at, driven)) = o.out {
                            let age = t - t1;
                            let big = if driven { 0.7 } else { 1.15 };
                            let c = px(cam, at, 0.0);
                            let u = age / 0.32;
                            if u < 1.0 {
                                let g = big * ppu(cam, at, 0.0) * (0.6 + 0.7 * u);
                                let h = 26.0 * big * (1.0 - u) * (0.4 + 1.6 * u).min(1.0);
                                crown(arr, c, g, 0.8 * g, h, 10, false, 0.2);
                                crown(arr, c, g, 0.8 * g, h, 10, true, 0.2);
                            }
                            drops(
                                arr,
                                cam,
                                at,
                                0.6,
                                age,
                                0.65,
                                (18.0 * big) as usize,
                                2.0 * big,
                                1.2,
                                None,
                                77,
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn stows(&self, t: f64) -> u32 {
        // it needs its hands for the crook
        u32::from(self.now(t).is_some_and(|o| t < o.fish + 0.35))
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "cfa_tap" => Some(0.16),
            "cfa_clonk" if e.i(3) == 1 => Some(0.95),
            "cfa_bump" => Some(0.4),
            "cfa_out" => Some(0.35),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "cfa_bump").then_some(0.6)
    }
}

impl Fishbowl {
    /// What goes on at the glass: the taps on it, the hole, what slops over.
    fn glass(&self, s: &Scene<'_>, o: &One, arr: &mut Pix) {
        let (cam, t) = (s.cam(), s.t);
        let c = s.foe_px();
        let f = o.full(t);
        let r = s.ball_r(s.foe) * (1.0 + 0.16 * f / FULL);
        for &(t0, hit, at) in &o.tinks {
            let u = (t - t0) / 0.2;
            if hit && (0.0..1.0).contains(&u) {
                let q = px(cam, at, R);
                star(arr, q, 4.0, 17.0, 6, u, 9, WHITE);
            }
        }
        if let Some((t0, at, hole)) = o.hole {
            let u = (t - t0) / 0.2;
            if (0.0..1.0).contains(&u) {
                star(arr, px(cam, at, R), 10.0, 44.0, 9, u, 21, FOAM);
            }
            if t >= t0 && t < o.out.map_or(t0, |q| q.0) + 0.2 {
                // the hole, on the side the water leaves by
                let th = self.back(s.p, t0, hole, t);
                let q = px(cam, step_from(s.foe, th, 0.86 * R, 0.0), R + s.foe_z);
                let a = dmath::atan2(q.1 - c.1, q.0 - c.0);
                let q = polar(c, a, 0.86 * r);
                for i in 0..5 {
                    let g = a + std::f64::consts::PI + 0.62 * (f64::from(i) - 2.0);
                    line(arr, q, polar(q, g, 9.0 + 6.0 * rnd(i as u64, 8)), 1.8, INK, 1.0);
                }
                oval(arr, q, 7.0, 7.0, INK, 1.0);
                oval(arr, q, 4.6, 4.6, WATER[1], 1.0);
            }
        }
        // it slops over at the end of each swing
        if o.hole.is_none() && f > 0.6 && t > o.fish + 0.2 {
            let x = (t - o.t0) / self.beat - 0.5;
            let n = x.floor();
            let age = (x - n) * self.beat;
            let side = if n as i64 % 2 == 0 { 1.0 } else { -1.0 };
            for i in 0..3 {
                let u = (age - 0.04 * f64::from(i)) / 0.38;
                if (0.0..1.0).contains(&u) {
                    let q = (
                        c.0 + side * (0.72 * r + (10.0 + 8.0 * f64::from(i)) * u),
                        c.1 - 0.75 * r - 22.0 * u * (1.0 - u) * 2.0 + 46.0 * u * u,
                    );
                    kit::drop(arr, q, 2.8 - 0.4 * f64::from(i));
                }
            }
        }
    }
}
