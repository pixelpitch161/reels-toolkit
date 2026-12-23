//! ROYAL FLUSH in the picture: the ring is a toilet. The seat comes down round it, the cistern stands behind the top corner;
//! the water sinks lap by lap while the enemy goes round in it; GLUG, and only the duck is left, turning; and what went down
//! comes down, out of a pipe in the top edge of the video.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::look::{CanvasCtx, DrawnBall};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene, does, is, was};
use super::kit::{
    self, CHINA, FOAM, INK, P2, Pix, STEEL, W2, WATER, WHITE, crown, deep, drops, duck, edge, fill, lerp, line, mix,
    oval, pop, px, rnd, says, screen, slab, ss, star,
};

/// The beats, as in the engine (`bf_sim::brain::cfagott::flush`).
const SEAT: f64 = 4.0;
const LAPS: f64 = 5.0;
const GLUG: f64 = 11.0;
const SPLASH: f64 = 13.0;
/// The seat: from here to there round the middle (units).
const RIM: [f64; 2] = [2.6, 3.26];
/// The down-screen way of a point that is one unit deeper.
const FALLS: f64 = 0.61;
/// The dark at the bottom.
const DEEP: V3 = [8.0, 18.0, 38.0];
/// The pipe in the top edge: how far down it reaches (pixels).
const SPOUT: f64 = 40.0;
/// Seconds the seat takes to come and to go.
const COMES: f64 = 0.3;
const GOES: f64 = 0.42;

/// ROYAL FLUSH's part of the picture.
#[derive(Default)]
pub(super) struct Toilet {
    k: usize,
    beat: f64,
    /// When the ring is a toilet, whether the enemy is in it, which way round it goes.
    seat: f64,
    has: bool,
    way: f64,
    glug: f64,
    shade: Option<(f64, W2)>,
    splash: Option<(f64, W2, bool)>,
    duck: f64,
    end: f64,
    /// When the duck has somewhere else to be again.
    leaves: f64,
}

mod kind {
    pub(super) const BEHIND: u32 = 0;
    pub(super) const WAKES: u32 = 1;
    pub(super) const DUCK: u32 = 2;
    pub(super) const SPLASH: u32 = 3;
    pub(super) const ROLL: u32 = 4;
    pub(super) const SPOUT: u32 = 5;
}

impl Toilet {
    /// Which beat of the move it is.
    fn x(&self, t: f64) -> f64 {
        SEAT + (t - self.seat) / self.beat
    }

    fn on(&self, t: f64) -> bool {
        self.seat > 0.0 && t >= self.seat - 0.02 && t < self.end
    }

    /// How far it has come over the ring (0 to 1).
    fn open(&self, t: f64) -> f64 {
        ss(self.seat - 0.02, self.seat + COMES, t) * (1.0 - ss(self.end - GOES, self.end, t))
    }

    /// The water: how deep it stands, how far it reaches, how wide the hole in it is (units).
    fn pool(&self, t: f64) -> (f64, f64, f64) {
        let x = self.x(t);
        let u = ((x - LAPS) / (GLUG - LAPS)).clamp(0.0, 1.0);
        let gone = ss(GLUG, GLUG + 0.5, x);
        let deep = lerp(0.35 * ss(SEAT, LAPS, x) + 0.6 * u, 0.55, gone);
        let far = lerp(lerp(2.5, 1.3, u), 1.0, gone);
        let hole = (0.08 * ss(LAPS - 0.5, LAPS, x) + 0.55 * u * u) * (1.0 - gone);
        (deep, far, hole)
    }

    /// How far round the water has gone (turns), like the enemy in it.
    fn turns(&self, t: f64) -> f64 {
        let x = self.x(t);
        let u = ((x - LAPS) / 2.0).clamp(0.0, 3.0);
        // (after the GLUG it goes on by itself, slower and slower)
        let on = (x - GLUG).max(0.0);
        u * (0.7 + 0.1 * u) + 0.35 * (1.0 - dmath::exp(-0.9 * on)) + 0.12 * (x.min(LAPS) - SEAT)
    }

    /// Where the duck is: the floor point, how high, which way it looks, how it leans.
    fn duck_at(&self, s: &Scene<'_>) -> Option<(P2, f64, bool, f64, f64)> {
        let t = s.t;
        if self.seat <= 0.0 || t < self.seat || t >= self.leaves {
            return None;
        }
        let cam = s.cam();
        let x = self.x(t);
        let (d, ..) = self.pool(t);
        let sits = |s: &Scene<'_>| {
            let c = s.foe_px();
            (c.0, c.1 - s.ball_r(s.foe) - 5.0)
        };
        if t >= self.duck {
            // on the enemy's head, and it stays there
            let age = t - self.duck;
            let c = sits(s);
            let hop = 5.0 * dmath::exp(-6.0 * age) * dmath::cos(22.0 * age);
            let left = s.me_px().0 < c.0;
            let k = if self.leaves.is_finite() {
                1.0 - ss(self.leaves - 0.3, self.leaves, t)
            } else {
                1.0
            };
            let dep = deep(cam, s.foe, R + s.foe_z) - 0.35;
            return Some((
                (c.0, c.1 - hop.abs()),
                dep,
                left,
                0.12 * dmath::sin(9.0 * t) * dmath::exp(-age),
                k,
            ));
        }
        if let Some((t0, at, _)) = self.splash
            && t >= t0
        {
            // up with the water, and down on whoever is there
            let u = ((t - t0) / (self.duck - t0).max(0.1)).clamp(0.0, 1.0);
            let a = px(cam, at, 0.4);
            let b = sits(s);
            let c = (lerp(a.0, b.0, u), lerp(a.1, b.1, u) - 470.0 * u * (1.0 - u));
            return Some((c, f64::MIN, u < 0.5, 12.0 * u, 1.0));
        }
        // round at half the pace, in the end on the spot
        let a = self.way * (0.5 * self.turns(t) + 0.4) * TAU + 1.0;
        let r = lerp(1.95, 0.75, ((x - LAPS) / 6.0).clamp(0.0, 1.0)) * (1.0 - ss(GLUG, GLUG + 0.6, x));
        let q = [r * dmath::cos(a), r * dmath::sin(a)];
        let drop = ss(self.seat, self.seat + 0.35, t);
        let c = px(cam, q, -d + 5.0 * (1.0 - drop) * (1.0 - drop));
        let left = if x > GLUG {
            // alone, it turns and turns
            dmath::cos(PI * (x - GLUG) * 1.5) < 0.0
        } else {
            let b = a + 0.1 * self.way;
            px(cam, [r * dmath::cos(b), r * dmath::sin(b)], 0.0).0 < c.0
        };
        let dep = deep(cam, q, 0.3);
        Some((c, dep, left, 0.1 * dmath::sin(5.0 * t), 1.0))
    }

    /// The cistern with its lid, and the seat's lid leaning on it.
    fn behind(&self, s: &Scene<'_>, arr: &mut Pix) {
        let t = s.t;
        let u = self.open(t);
        let c = px(s.cam(), screen(0.0, -4.5), 0.0);
        // it falls into place
        let y = c.1 - 14.0 - 190.0 * (1.0 - u) * (1.0 - u);
        // (at the CLACK's end it still rattles)
        let rattle = 1.6 * dmath::exp(-5.0 * (t - self.seat).max(0.0)) * dmath::sin(70.0 * t);
        let x = c.0 + rattle;
        let rect = |x0: f64, y0: f64, x1: f64, y1: f64| [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        slab(
            arr,
            &rect(x - 72.0, y - 58.0, x + 72.0, y + 2.0),
            2.0,
            [CHINA[0], CHINA[1], CHINA[2]],
        );
        fill(arr, &rect(x + 58.0, y - 50.0, x + 72.0, y + 2.0), CHINA[0], 1.0);
        fill(arr, &rect(x - 66.0, y - 46.0, x - 61.0, y - 8.0), WHITE, 1.0);
        slab(
            arr,
            &rect(x - 79.0, y - 68.0, x + 79.0, y - 58.0),
            3.0,
            [CHINA[0], CHINA[1], WHITE],
        );
        // the seat's lid stands up against it
        let m = (x, y + 10.0);
        let k = pop(ss(self.seat, self.seat + COMES, t)) * u;
        oval(arr, (m.0, m.1 + 3.0), 97.0 * k + 3.0, 31.0 * k + 3.0, INK, 1.0);
        oval(arr, (m.0, m.1 + 3.0), 97.0 * k, 31.0 * k, CHINA[0], 1.0);
        oval(arr, m, 97.0 * k, 31.0 * k, CHINA[1], 1.0);
        oval(arr, m, 82.0 * k, 23.0 * k, CHINA[2], 1.0);
        oval(arr, (m.0 + 2.0, m.1 + 2.0), 78.0 * k, 20.0 * k, CHINA[1], 1.0);
        for side in [-1.0, 1.0] {
            // its hinges
            let q = (m.0 + 40.0 * side, m.1 + 31.0 * k);
            line(arr, (q.0 - 7.0, q.1), (q.0 + 7.0, q.1), 10.0, INK, u);
            line(arr, (q.0 - 6.0, q.1 - 1.0), (q.0 + 6.0, q.1 - 1.0), 6.4, STEEL[2], u);
        }
    }

    /// The roll on the right-hand post.
    fn roll(&self, s: &Scene<'_>, arr: &mut Pix) {
        let k = pop(self.open(s.t));
        if k < 0.05 {
            return;
        }
        let c = (331.0, 254.0);
        let l = 24.0 + 5.0 * dmath::sin(2.4 * s.t);
        // the sheet hangs down, waving
        let w = 2.4 * dmath::sin(3.1 * s.t);
        let sheet = [
            (c.0 + 2.0, c.1),
            (c.0 + 16.0, c.1),
            (c.0 + 16.0 + w, c.1 + l * k),
            (c.0 + 2.0 + w, c.1 + l * k),
        ];
        edge(arr, &sheet, 3.4, INK, 1.0);
        fill(arr, &sheet, CHINA[2], 1.0);
        line(arr, sheet[3], sheet[2], 1.6, CHINA[0], 1.0);
        oval(arr, c, 17.0 * k + 1.8, 14.0 * k + 1.8, INK, 1.0);
        oval(arr, c, 17.0 * k, 14.0 * k, CHINA[2], 1.0);
        kit::round(c, 17.0 * k, 14.0 * k, |x, y, d| {
            if d > 0.72 && y as f64 > c.1 {
                kit::put(arr, x, y, CHINA[0], 1.0);
            }
        });
        oval(arr, c, 6.0 * k + 1.2, 5.0 * k + 1.2, INK, 1.0);
        oval(arr, c, 5.0 * k, 4.0 * k, [176.0, 128.0, 80.0], 1.0);
        oval(arr, c, 2.4 * k, 2.0 * k, INK, 1.0);
    }

    /// Foam behind whoever goes round.
    fn wakes(&self, s: &Scene<'_>, arr: &mut Pix) {
        let (cam, t) = (s.cam(), s.t);
        let x = self.x(t);
        let (d, ..) = self.pool(t);
        if self.has && (SEAT..GLUG).contains(&x) {
            let n = 11;
            let at = |i: i32| px(cam, s.was(1 - self.k, t - 0.034 * f64::from(i)), -d - 0.1);
            for grow in [1.8, 0.0] {
                for i in (1..=n).rev() {
                    let r = 9.5 * (1.0 - f64::from(i) / f64::from(n + 1));
                    let c = at(i);
                    let c = (c.0 + 2.0 * (rnd(i as u64, 1) - 0.5), c.1 + 9.0);
                    let col = if grow > 0.0 {
                        WATER[0]
                    } else if i % 3 == 0 {
                        WATER[2]
                    } else {
                        FOAM
                    };
                    oval(arr, c, r + grow, 0.7 * r + grow, col, 1.0);
                }
            }
        }
        if let Some((t0, at)) = self.shade
            && self.splash.is_none_or(|q| t < q.0)
            && t >= t0
        {
            // a shadow grows
            let t1 = self.splash.map_or(t0 + 0.7 * self.beat, |q| q.0);
            let u = ((t - t0) / (t1 - t0).max(0.05)).clamp(0.0, 1.0);
            let c = px(cam, at, if self.has { -0.5 } else { 0.0 });
            let r = lerp(8.0, 31.0, u);
            oval(arr, c, r, 0.8 * r, INK, 0.72);
        }
    }

    /// The pipe the enemy comes out of.
    fn spout(&self, s: &Scene<'_>, arr: &mut Pix) {
        let t = s.t;
        let Some((t1, at, _)) = self.splash else { return };
        let u = ss(self.glug + 0.2, self.glug + 0.6, t) * (1.0 - ss(t1 + 0.15, t1 + 0.5, t));
        // it swells as the enemy comes through
        let from = t1 - 0.62 * self.beat;
        let comes = ((t - from) / 0.12).clamp(0.0, 1.0) * (1.0 - ((t - from - 0.12 * self.beat) / 0.1).clamp(0.0, 1.0));
        let shakes = if t < t1 { ss(t1 - 1.6 * self.beat, from, t) } else { 0.0 };
        spout(arr, px(s.cam(), at, 0.0).0, u, comes, t, shakes);
    }

    /// SPLASH.
    fn splashes(&self, s: &Scene<'_>, arr: &mut Pix) {
        let Some((t0, at, _)) = self.splash else { return };
        let age = s.t - t0;
        let c = px(s.cam(), at, 0.0);
        let u = age / 0.5;
        if (0.0..1.0).contains(&u) {
            let g = 42.0 + 26.0 * (1.0 - (1.0 - u) * (1.0 - u));
            let h = 44.0 * (1.0 - u) * (0.35 + 2.2 * u).min(1.0);
            crown(arr, c, g, 0.8 * g, h, 11, false, 0.3);
            crown(arr, c, g, 0.8 * g, h, 11, true, 0.3);
        }
        if (0.0..0.2).contains(&age) {
            star(arr, c, 30.0, 104.0, 12, age / 0.2, 5, FOAM);
        }
        drops(arr, s.cam(), at, 0.2, age, 0.95, 26, 3.4, 2.6, None, 91);
    }
}

impl Act for Toilet {
    fn read(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        match e.kind.as_str() {
            "cfc_seat" => {
                self.seat = e.t;
                self.has = e.i(4) == 1;
                self.way = e.f(5);
                self.end = f64::INFINITY;
                self.duck = f64::INFINITY;
                self.leaves = f64::INFINITY;
                self.glug = f64::INFINITY;
            }
            "cfc_glug" => self.glug = e.t,
            "cfc_shade" => self.shade = Some((e.t, at(3))),
            "cfc_splash" => self.splash = Some((e.t, at(3), e.i(5) == 1)),
            "cfc_duck" => self.duck = e.t,
            "cfc_end" => self.end = e.t,
            // (the next hole has it)
            "cf_leak" | "cfa_start" | "cfb_start" if self.duck.is_finite() && self.leaves.is_infinite() => {
                self.leaves = e.t - 0.05
            }
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        self.beat = p.show.grid.beat;
        if self.seat > 0.0 && self.end.is_infinite() {
            // the fight ended in the middle of it
            self.end = p.t_ko + 0.6;
            self.leaves = self.leaves.min(self.end);
        }
    }

    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        if !self.on(t) {
            return None;
        }
        let x = self.x(t);
        if own {
            if pose.does == does::LEANS {
                // it leans over the hole, a good look
                let u = ss(11.5, 12.0, x) * (1.0 - ss(12.5, 12.7, x));
                return Some(Ball::up(0.0).squash(1.0 - 0.1 * u, 1.0 + 0.16 * u));
            }
            return None;
        }
        if !self.has {
            return None;
        }
        let mut b = Ball::of_foe(pose);
        let (d, ..) = self.pool(t);
        match pose.foe_is {
            is::GONE => b.hidden = true,
            is::FALLS if self.splash.is_some_and(|q| t >= q.0) => {
                // flat, and slowly round again
                let u = 1.0 - ((x - SPLASH) / 1.0).clamp(0.0, 1.0);
                let _ = p;
                return Some(b.squash(1.0 + 0.42 * u, 1.0 - 0.45 * u));
            }
            is::FALLS => return Some(b.squash(0.86, 1.18)),
            _ if x < GLUG => {
                // in the water; at the last moment it is sucked down
                let u = ss(GLUG - 0.55, GLUG, x);
                b.lift = -d * ss(SEAT, SEAT + 0.7, x) - 0.6 * u;
                b.scale = 1.0 - 0.72 * u;
            }
            _ => {}
        }
        Some(b)
    }

    fn inside(&self, _p: &PictureCtx, t: f64, own: bool, arr: &mut Pix, s: P2, rp: f64) {
        // the water it lies in
        let x = self.x(t);
        if own || !self.has || !self.on(t) || !(SEAT + 0.4..GLUG).contains(&x) {
            return;
        }
        let bob = 0.3 + 0.07 * dmath::sin(7.0 * t);
        kit::round(s, rp, rp, |px, py, _| {
            let u = (px as f64 + 0.5 - s.0) / rp;
            let v = (py as f64 + 0.5 - s.1) / rp - bob - 0.13 * (1.0 - u * u);
            if v > 0.0 {
                let col = if v < 0.15 {
                    FOAM
                } else if v < 0.24 {
                    WATER[0]
                } else {
                    WATER[1]
                };
                kit::put(arr, px, py, col, if v < 0.24 { 1.0 } else { 0.86 });
            }
        });
    }

    fn paint(&self, _p: &PictureCtx, _k: usize, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        if !self.on(c.t) {
            return;
        }
        let open = self.open(c.t);
        let (d, far, hole) = self.pool(c.t);
        let rot = self.turns(c.t);
        // the seat comes down from above: wider, then right
        let k = lerp(1.35, 1.0, open.min(1.0));
        let wipe = 5.4 * open;
        let half = std::f64::consts::FRAC_1_SQRT_2;
        for (j, out) in col.iter_mut().enumerate() {
            let (x, z) = ((c.sxp[j] - c.szp[j]) * half, (c.sxp[j] + c.szp[j]) * half);
            let r = dmath::hypot(x, z);
            if r > wipe {
                continue;
            }
            let (inner, outer) = (RIM[0] * k, RIM[1] * k);
            *out = if r > outer + 0.05 {
                // a bathroom floor
                let (u, v) = ((x / 0.64).rem_euclid(1.0), (z / 0.72).rem_euclid(1.0));
                if r < outer + 0.34 && z > 0.0 {
                    mix(CHINA[0], INK, 0.35)
                } else if u < 0.09 || v < 0.09 {
                    mix(CHINA[0], WATER[2], 0.35)
                } else if ((x / 0.64).floor() + (z / 0.72).floor()).rem_euclid(2.0) < 0.5 {
                    mix(WATER[2], CHINA[1], 0.62)
                } else {
                    CHINA[1]
                }
            } else if r > outer - 0.05 || (r - inner).abs() < 0.05 {
                INK
            } else if r > inner {
                // the seat: light above, its front face below
                let e = (r - inner) / (outer - inner);
                if z > 0.0 && e > 0.74 || z < 0.0 && e < 0.2 {
                    CHINA[0]
                } else if z < 0.0 && e > 0.72 || z > 0.0 && e < 0.24 {
                    WHITE
                } else {
                    CHINA[2]
                }
            } else {
                let zz = z - d * FALLS;
                let q = dmath::hypot(x, zz);
                let a = dmath::atan2(zz, x);
                if q > far {
                    // the slope, wet, with threads of water running round it
                    let s = (a / TAU * 5.0 * self.way - 2.0 * rot + 0.9 * q).rem_euclid(1.0);
                    if q < far + 0.07 {
                        INK
                    } else if s < 0.13 {
                        WATER[2]
                    } else if z < 0.0 && r > inner - 0.3 {
                        mix(CHINA[0], INK, 0.25)
                    } else if z < 0.0 {
                        CHINA[0]
                    } else {
                        CHINA[1]
                    }
                } else if q < hole {
                    if zz < -0.62 * hole { WATER[0] } else { DEEP }
                } else if q < hole + 0.08 && hole > 0.05 {
                    FOAM
                } else {
                    let s = (3.0 * (a / TAU * self.way - rot) + 0.62 * q).rem_euclid(1.0);
                    let calm = self.x(c.t) > GLUG + 0.5;
                    if q > far - 0.1 {
                        FOAM
                    } else if s < if calm { 0.06 } else { 0.17 } {
                        FOAM
                    } else if s < 0.3 {
                        WATER[2]
                    } else if s > 0.84 {
                        WATER[0]
                    } else {
                        WATER[1]
                    }
                }
            };
        }
    }

    fn hides_floor(&self, t: f64) -> bool {
        self.on(t) && self.open(t) > 0.9
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let t = s.t;
        let mut all = Vec::new();
        if self.on(t) {
            all.push((2e6, kind::BEHIND));
            all.push((f64::MAX, kind::WAKES));
            all.push((f64::MIN, kind::ROLL));
        }
        if self.splash.is_some_and(|q| t > self.glug && t < q.0 + 0.5) {
            all.push((f64::MIN, kind::SPOUT));
        }
        if let Some((at, _)) = self.splash.map(|q| (q.1, q.0)).filter(|q| t >= q.1 && t < q.1 + 1.0) {
            all.push((deep(s.cam(), at, R) - 0.9, kind::SPLASH));
        }
        if let Some((_, d, ..)) = self.duck_at(s) {
            all.push((d, kind::DUCK));
        }
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        match layer {
            kind::BEHIND => self.behind(s, arr),
            kind::WAKES => self.wakes(s, arr),
            kind::ROLL => self.roll(s, arr),
            kind::SPOUT => self.spout(s, arr),
            kind::SPLASH => self.splashes(s, arr),
            _ => {
                if let Some((c, _, left, th, k)) = self.duck_at(s) {
                    duck(arr, c, k, left, th);
                }
            }
        }
    }

    fn after(&self, s: &Scene<'_>, arr: &mut Pix, _drawn: &[DrawnBall]) {
        let age = s.t - self.duck;
        if self.duck > 0.0 && (0.0..0.8).contains(&age) {
            let c = px(s.cam(), was(s.p, 1 - self.k, self.duck), 0.0);
            says(arr, "QUACK", (c.0, c.1 + 50.0), age, 0.8, 1);
        }
    }

    fn lasts(&self) -> f64 {
        0.6
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "cfc_pull" => Some(if e.i(3) == 1 { 0.5 } else { 0.15 }),
            "cfc_seat" => Some(0.9),
            "cfc_glug" => Some(0.3),
            "cfc_splash" => Some(1.6),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "cfc_splash").then_some(0.8)
    }
}

/// A pipe down out of the top edge of the video at `x`: `u` how far it is out, `comes` how much it swells, `shakes` how hard
/// it shakes.
pub(super) fn spout(arr: &mut Pix, x: f64, u: f64, comes: f64, t: f64, shakes: f64) {
    if u < 0.02 {
        return;
    }
    let y = lerp(-30.0, SPOUT, u);
    let (x, w) = (x + 1.5 * shakes * dmath::sin(60.0 * t), 21.0 + 7.0 * comes);
    kit::bar(arr, (x, y - 8.0), (x, -40.0), 2.0 * w, STEEL);
    line(arr, (x - w - 5.0, y - 6.0), (x + w + 5.0, y - 6.0), 16.0, INK, 1.0);
    line(arr, (x - w - 4.0, y - 6.0), (x + w + 4.0, y - 6.0), 11.0, STEEL[2], 1.0);
    line(arr, (x - w - 4.0, y - 2.5), (x + w + 4.0, y - 2.5), 4.0, STEEL[0], 1.0);
    for i in 0..4 {
        oval(
            arr,
            (x + (w + 1.0) * (f64::from(i) - 1.5) / 1.5, y - 7.0),
            1.6,
            1.6,
            STEEL[0],
            1.0,
        );
    }
    oval(arr, (x, y + 2.0), w - 1.0, 5.5, INK, 1.0);
    // it drips
    for i in 0..3 {
        let v = (1.7 * t + 0.33 * f64::from(i)).rem_euclid(1.0);
        kit::drop(arr, (x + 9.0 * (f64::from(i) - 1.0), y + 6.0 + 70.0 * v * v), 2.6);
    }
}
