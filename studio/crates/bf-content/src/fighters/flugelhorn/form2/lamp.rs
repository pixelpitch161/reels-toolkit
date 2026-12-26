//! The enemy is a lamp: a wine-red shade askew on its head, with a gold fringe and a bead chain; its glass glows amber,
//! yellow, white, or has burst. And the light it throws: the floor round it goes dark, a pool under it, six hard dashes. A
//! corner post the moth ran into lights up too.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{POST_H, R_BALL as R};

use super::act::{Act, Scene, was};
use super::draw::{puff, spring};
use super::kit::{
    GLOW, GOLD, INK, NIGHT, P2, Pix, SHADE, SHADE_LIT, Sheet, W2, WHITE, deep, line, mix, px, ss, turned,
};

/// What the lamp does from a moment on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Lit {
    Off,
    /// Amber, yellow, white (1 to 3).
    On(usize),
    Burst,
}

/// Seconds the floor takes to go dark or light.
const DIMS: f64 = 0.09;
/// The pool of light round the lamp, in ring units: outer and inner, for each brightness.
const POOL: [(f64, f64); 4] = [(0.0, 0.0), (1.2, 0.86), (1.36, 0.98), (1.55, 1.12)];

/// The lamp's life.
#[derive(Clone, Debug, Default)]
pub(super) struct Lamp {
    /// From when on it does what.
    life: Vec<(f64, Lit)>,
    /// When it was switched (the chain swings), and when it was hit, along the picture's x.
    pulled: Vec<f64>,
    hit: Vec<(f64, f64)>,
    /// The corner posts that are lit: where, from, until.
    posts: Vec<(W2, f64, f64)>,
    /// When it puts the shade on.
    on: f64,
    pops: Vec<f64>,
}

mod kind {
    pub(super) const SHADE: u32 = 0;
    pub(super) const RAYS: u32 = 1;
    pub(super) const POST: u32 = 2;
}

impl Lamp {
    fn put(&mut self, t: f64, l: Lit) {
        // (what was meant to come later does not come any more)
        self.life.retain(|q| q.0 < t);
        self.life.push((t, l));
    }

    pub(super) fn at(&self, t: f64) -> (Lit, f64) {
        let i = self.life.partition_point(|q| q.0 <= t);
        i.checked_sub(1)
            .map_or((Lit::Off, 0.0), |i| (self.life[i].1, self.life[i].0))
    }

    /// The colour of its light at `t`, if it is lit.
    pub(super) fn light(&self, t: f64) -> Option<V3> {
        match self.at(t).0 {
            Lit::On(n) => Some(GLOW[n]),
            _ => None,
        }
    }

    /// How dark the floor is (0..1), and how bright the lamp is.
    fn dark(&self, t: f64) -> (f64, usize) {
        let i = self.life.partition_point(|q| q.0 <= t);
        let level = |l: Lit| if let Lit::On(n) = l { n } else { 0 };
        let now = i.checked_sub(1).map_or((0.0, Lit::Off), |i| self.life[i]);
        let before = i.checked_sub(2).map_or(Lit::Off, |i| self.life[i].1);
        let u = ((t - now.0) / DIMS).clamp(0.0, 1.0);
        match (level(before), level(now.1)) {
            (0, 0) => (0.0, 0),
            (n, 0) => (1.0 - u, n),
            (0, n) => (u, n),
            (_, n) => (1.0, n),
        }
    }

    /// Where the shade sits and how it leans: `(up in pixels, tilt)`; `v` how fast the enemy goes on the picture (pixels a
    /// second).
    fn worn(&self, t: f64, v: P2) -> (f64, f64) {
        let mut up = (0.012 * v.1).clamp(-1.0, 7.0);
        let mut tilt = -0.12 - (0.0016 * v.0).clamp(-0.4, 0.4);
        if t < self.on + 0.5 {
            // it drops on
            let u = ((t - self.on + 0.32) / 0.32).clamp(0.0, 1.0);
            up += 120.0 * (1.0 - u * u);
            tilt += 1.4 * (1.0 - u) + 0.2 * spring((t - self.on).max(0.0), 5.0, 9.0);
        }
        for &(t1, x) in &self.hit {
            let age = t - t1;
            if (0.0..0.9).contains(&age) {
                tilt += 0.3 * x * dmath::exp(-5.0 * age) * dmath::cos(17.0 * age);
                up += 5.0 * dmath::exp(-7.0 * age) * dmath::sin(20.0 * age).abs();
            }
        }
        if let Some(&t1) = self.pops.iter().rev().find(|&&q| t >= q && t < q + 1.1) {
            // blown up, and down again
            let u = ((t - t1) / 0.62).min(1.0);
            up += 150.0 * u * (1.0 - u) + 4.0 * dmath::exp(-9.0 * (t - t1));
            tilt += -TAU * u + 0.25 * spring((t - t1 - 0.62).max(0.0), 5.0, 8.0) * ss(0.6, 0.62, t - t1);
        }
        (up, tilt)
    }
}

/// How high above the ball's middle the shade's lower edge sits (pixels, at a ball of 22), and how far to the side: on top of
/// what the enemy wears itself.
pub(super) fn brim(p: &PictureCtx, kk: usize) -> P2 {
    let _ = (p, kk);
    (0.0, -22.0)
}

/// The shade: `at` the middle of its lower edge, `k` its size, `lit`, how far it leans.
pub(super) fn shade(sh: &mut Sheet, at: P2, k: f64, lit: bool, tilt: f64, t: f64, pulled: f64) {
    let (w1, w2, h) = (13.0, 28.0, 22.0);
    let on = |x: f64, y: f64| {
        let q = turned((x, y + 0.5 * h), tilt);
        (at.0 + k * q.0, at.1 + k * (q.1 - 0.5 * h))
    };
    let tone = if lit { SHADE_LIT } else { SHADE };
    let gold = if lit { GOLD[1] } else { GOLD[0] };
    // the chain: six beads and a drop; it swings when it has been pulled
    let sw = 0.35 * spring(pulled.max(0.0), 3.2, 4.0) * f64::from(u8::from(pulled >= 0.0)) - 0.6 * tilt;
    let top = on(19.0, 0.0);
    let tug = if (0.0..0.12).contains(&pulled) { 3.0 } else { 0.0 };
    for i in 0..6 {
        let y = (3.0 * f64::from(i) + 3.0) * k + tug;
        let x = sw * y;
        sh.rect(
            top.0 + x,
            top.1 + y,
            2,
            2,
            if lit {
                [250.0, 236.0, 190.0]
            } else {
                [206.0, 196.0, 172.0]
            },
        );
    }
    let y = 22.0 * k + tug;
    sh.oval((top.0 + sw * y + 0.5, top.1 + y), 2.4, 3.2, gold);
    sh.solid(&[on(-w1, -h), on(w1, -h), on(w2, 0.0), on(-w2, 0.0)], tone, 2);
    for q in [-0.62, -0.22, 0.22, 0.62] {
        sh.line(
            on(w1 * q, -h + 2.0),
            on(w2 * q, -2.0),
            1.0,
            if lit { [255.0, 150.0, 96.0] } else { tone[2] },
        );
    }
    sh.line(on(-w1, -h + 1.0), on(w1, -h + 1.0), 2.2, gold);
    sh.line(on(-w2, 0.0), on(w2, 0.0), 2.6, gold);
    let _ = t;
    let mut x = -w2 + 1.5;
    while x < w2 {
        let q = on(x, 2.4);
        sh.rect(
            q.0,
            q.1,
            2,
            3,
            if lit {
                [255.0, 236.0, 150.0]
            } else {
                [222.0, 170.0, 70.0]
            },
        );
        x += 4.0;
    }
}

/// Six hard dashes round a light.
pub(super) fn rays(arr: &mut Pix, c: P2, r: f64, col: V3, turn: f64) {
    for i in 0..6 {
        let a = [0.0_f64, 26.0, 52.0, 128.0, 154.0, 180.0][i].to_radians() + turn;
        let d = (dmath::cos(a), dmath::sin(a));
        let (p, q) = (
            (c.0 + r * d.0, c.1 + r * d.1),
            (c.0 + 1.24 * r * d.0, c.1 + 1.24 * r * d.1),
        );
        line(arr, p, q, 4.4, INK, 1.0);
        line(arr, p, q, 2.2, mix(col, WHITE, 0.25), 1.0);
    }
}

impl Act for Lamp {
    fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "fh_click" => {
                if self.life.is_empty() {
                    self.on = e.f(4) - 0.02;
                }
                let t = if e.i(8) == 3 { e.t } else { e.f(4) };
                self.put(t, Lit::On(e.i(3).clamp(1, 3) as usize));
                self.pulled.push(t);
            }
            "fh_loose" => {
                // it flickers once, and is gone
                self.put(e.t, Lit::Off);
            }
            "fh_bonk" => {
                self.hit.push((e.t, (e.f(5) - e.f(6)).signum()));
                let hugs = e.i(8) == 3 && e.i(7) == 1;
                if e.i(7) > 0 && !hugs {
                    self.put(e.t + 0.085, Lit::Off);
                }
            }
            "fh_slap" => self.hit.push((e.t, if e.i(5) % 2 == 0 { 0.6 } else { -0.6 })),
            "fh_pop" => {
                self.put(e.t, Lit::Burst);
                self.pops.push(e.t);
            }
            "fh_post" => {
                self.put(e.t - 0.02, Lit::Off);
                self.posts.push(([e.f(3), e.f(4)], e.t, e.f(5)));
            }
            "fh_off" | "fha_start" | "fhb_start" | "fhc_start" if !matches!(self.at(e.t).0, Lit::Off) => {
                self.put(e.t, Lit::Off);
            }
            "fh_slam" => self.hit.push((e.t, 0.7)),
            _ => {}
        }
    }

    fn finish(&mut self, _p: &PictureCtx, _k: usize) {
        if self.life.is_empty() {
            self.on = f64::INFINITY;
        }
    }

    fn glass(&self, _p: &PictureCtx, t: f64, own: bool, was: V3) -> Option<V3> {
        if own {
            return None;
        }
        match self.at(t) {
            (Lit::On(n), t0) => Some(mix(was, GLOW[n], ((t - t0) / 0.05).clamp(0.0, 1.0))),
            (Lit::Burst, _) => Some(GLOW[4]),
            _ => None,
        }
    }

    /// The cracks in a burst glass.
    fn inside(&self, _p: &PictureCtx, t: f64, own: bool, arr: &mut Pix, s: P2, rp: f64) {
        if own || self.at(t).0 != Lit::Burst {
            return;
        }
        let k = rp / 22.0;
        let col = [200.0, 190.0, 220.0];
        for l in [
            [(-12.0, -10.0), (-5.0, -3.0), (-9.0, 6.0)],
            [(-5.0, -3.0), (8.0, -8.0), (13.0, -5.0)],
            [(3.0, 9.0), (7.0, 14.0), (13.0, 12.0)],
        ] {
            for w in l.windows(2) {
                let q = |p: P2| (s.0 + k * p.0, s.1 + k * p.1);
                line(arr, q(w[0]), q(w[1]), 1.2, col, 1.0);
            }
        }
    }

    fn paint(&self, p: &PictureCtx, k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let (u, n) = self.dark(c.t);
        if u <= 0.0 {
            return;
        }
        let at = was(p, 1 - k, c.t);
        let (r1, r2) = POOL[n];
        let black = p.dark_floor() > 0.5;
        let glow = GLOW[n];
        for (i, q) in col.iter_mut().enumerate() {
            let d = ((c.sxp[i] - at[0]) * (c.sxp[i] - at[0]) + (c.szp[i] - at[1]) * (c.szp[i] - at[1])).sqrt();
            let l = (ic[i][0] + ic[i][1] + ic[i][2]) / 3.0;
            *q = if d < r1 {
                // two hard steps
                let a = if d < r2 { 0.62 } else { 0.34 } * if black { 0.62 } else { 1.0 };
                let to = mix(glow, [236.0, 176.0, 84.0], if black { 0.6 } else { 0.0 });
                mix(*q, to.map(|x| x * l.clamp(0.75, 1.1)), a * u)
            } else {
                mix(*q, NIGHT.map(|x| x * l.clamp(0.6, 1.0)), 0.19 * u)
            };
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut all = Vec::new();
        let foe = &s.f.fs[1 - s.k];
        if foe.vis && s.t > self.on - 0.34 {
            let d = deep(s.cam(), s.foe, foe.paint_h.unwrap_or(R + s.foe_z)) - foe.air_bias;
            all.push((d - 0.02, kind::SHADE));
            if self.light(s.t).is_some() {
                all.push((d + 0.02, kind::RAYS));
            }
        }
        for (at, t0, t1) in &self.posts {
            if (*t0..*t1).contains(&s.t) {
                all.push((deep(s.cam(), *at, POST_H) - 0.4, kind::POST));
            }
        }
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        let t = s.t;
        match layer {
            kind::SHADE => {
                let (c, r) = (s.foe_px(), s.ball_r(s.foe));
                let k = r / 22.0;
                let (a, b) = (s.was(1 - s.k, t - 0.04), s.was(1 - s.k, t + 0.04));
                let (a, b) = (px(s.cam(), a, 0.0), px(s.cam(), b, 0.0));
                let (up, tilt) = self.worn(t, ((b.0 - a.0) / 0.08, (b.1 - a.1) / 0.08));
                let at = brim(s.p, 1 - s.k);
                let at = (c.0 + k * at.0, c.1 + k * at.1 - up);
                let pulled = self.pulled.iter().rev().find(|&&q| q <= t).map_or(-1.0, |q| t - q);
                let mut sh = Sheet::new((at.0, at.1 - 10.0 * k), 52.0 * k);
                shade(&mut sh, at, k, self.light(t).is_some(), tilt, t, pulled);
                sh.stamp(arr, s.pale);
                if let (Lit::Burst, t0) = self.at(t) {
                    // it smokes
                    for i in 0..3 {
                        let v = ((t - t0) * 0.9 + 0.33 * f64::from(i)).fract();
                        let x = c.0 + 4.0 * dmath::sin(TAU * (v + 0.3 * f64::from(i))) + 9.0 * (f64::from(i) - 1.0);
                        puff(
                            arr,
                            (x, c.1 - 46.0 * k - 34.0 * v),
                            5.5 * (1.0 - 0.6 * v),
                            [170.0, 162.0, 184.0],
                            1.0,
                        );
                    }
                }
            }
            kind::RAYS => {
                if let Some(col) = self.light(t) {
                    let c = s.foe_px();
                    let r = s.ball_r(s.foe);
                    let beat = 1.0 + 0.06 * dmath::sin(TAU * 2.0 * s.beats());
                    rays(arr, (c.0, c.1 + 0.1 * r), 1.95 * r * beat, col, 0.0);
                }
            }
            _ => {
                for (at, t0, t1) in &self.posts {
                    if (*t0..*t1).contains(&t) {
                        let c = px(s.cam(), *at, POST_H + 0.1);
                        let age = t - t0;
                        let mut sh = Sheet::new((c.0, c.1 - 8.0), 42.0);
                        sh.ball((c.0, c.1 + 1.0), 8.0, 9.0, [GLOW[2], WHITE, GLOW[1]], 2);
                        let u = (age / 0.12).min(1.0);
                        let lean = 0.25 * spring(age, 4.0, 5.0);
                        shade(
                            &mut sh,
                            (c.0, c.1 - 2.0 - 14.0 * (1.0 - u)),
                            0.62,
                            true,
                            lean - 0.1,
                            t,
                            age,
                        );
                        sh.stamp(arr, s.pale);
                        rays(arr, (c.0, c.1 + 2.0), 15.0, GLOW[2], 0.0);
                    }
                }
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "fh_bonk" => Some(if e.i(7) == 0 { 0.35 } else { 0.8 }),
            "fh_pop" => Some(1.3),
            "fh_slam" => Some(0.6),
            "fh_post" => Some(0.5),
            "fh_clap" => Some(if e.i(5) == 1 { 0.6 } else { 0.0 }),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "fh_slam" => Some(0.9),
            "fh_post" => Some(0.6),
            _ => None,
        }
    }
}
