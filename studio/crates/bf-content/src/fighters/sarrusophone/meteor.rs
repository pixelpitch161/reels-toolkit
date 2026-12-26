//! METEOR SNACK (`bf_sim::brain::sarrus::meteor`) in the picture: the strip of shadow, the burning rock slanting in, the
//! catch, the furrows its feet plough, the dust that hides it, the embers of the CRUNCH, the new heart that shines
//! through the glass and beats green rings into the floor, and the ROAR of a SARRUSOSAURUS. The body is the rig's
//! (`track.rs`); the rock in its teeth and the glow in its neck are drawn with it.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::layer_blend;
use bf_picture::scene::R_BALL as R;

use super::canvas::{Canvas, Rgb};
use super::props::{
    LIVING, Prop, ease, floor_disc, floor_poly, lerp, lerp2, puff, rig_scale, rnd, screen, seed, slam, star, vfx,
};
use super::rig::{self, EMBER, OUT, SKIN};
use super::track::{ROCK, W2};

/// Seconds the rock is seen falling, how far back along its way and how high it comes from (ring units).
const FALL: f64 = 0.62;
const FAR: f64 = 5.2;
const HIGH: f64 = 7.5;
/// The embers, as the fight flies them: how many, how fast, for how many beats.
const EMBERS: usize = 10;
const EMBER_V: f64 = 5.0;
const EMBER_BEATS: f64 = 1.3;
/// Fire, from its heart out.
const FIRE: [Rgb; 4] = [[255, 244, 190], [255, 204, 84], [255, 132, 32], [214, 56, 30]];
const DUST: [Rgb; 2] = [[232, 214, 192], [172, 146, 130]];
/// The low special's name for it.
pub(super) const ALIVE: &str = "SARRUSOSAURUS";

/// One METEOR SNACK.
#[derive(Clone, Debug)]
pub(super) struct Rock {
    t0: f64,
    way: W2,
    at: W2,
    t_catch: f64,
    beat: f64,
    /// The push: when, from where, to where, until when.
    push: Option<(f64, W2, W2, f64)>,
    sweep: Option<(f64, W2)>,
    /// The dust: from when until when.
    dust: Option<(f64, f64)>,
    crunch: Option<(f64, W2, f64)>,
    hit: Option<f64>,
    gulp: Option<(f64, f64)>,
    thumps: Vec<f64>,
    pub roar: Option<f64>,
}

/// Reads fighter `k`'s rocks (there is one a fight).
pub(super) fn read(p: &PictureCtx, k: usize) -> Vec<Rock> {
    let mut out: Vec<Rock> = Vec::new();
    let mine = |e: &&Event| e.who() == Some(k) && e.t <= p.t_ko;
    for e in p.rec.events.iter().filter(mine) {
        let t = e.t;
        if e.kind == "sx_whistle" {
            out.push(Rock {
                t0: t,
                way: [e.f(3), e.f(4)],
                at: [e.f(5), e.f(6)],
                t_catch: e.f(7),
                beat: p.show.grid.beat,
                push: None,
                sweep: None,
                dust: None,
                crunch: None,
                hit: None,
                gulp: None,
                thumps: Vec::new(),
                roar: None,
            });
            continue;
        }
        let Some(m) = out.last_mut() else { continue };
        match e.kind.as_str() {
            "sx_catch" => m.push = Some((t, [e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7))),
            "sx_sweep" => m.sweep = Some((t, [e.f(3), e.f(4)])),
            "sx_still" => m.dust = Some((t, e.f(3))),
            "sx_crunch" => m.crunch = Some((t, [e.f(3), e.f(4)], e.f(5))),
            "sx_ember" => m.hit = Some(t),
            "sx_gulp" => m.gulp = Some((t, e.f(3))),
            "sx_thump" => m.thumps.push(t),
            "sx_roar" => m.roar = Some(t),
            _ => {}
        }
    }
    out
}

/// A tongue of fire of `n` discs from `c` toward `d` (px), `r` px at its root.
fn flames(cv: &mut Canvas, c: (f64, f64), d: (f64, f64), r: f64, t: f64, n: usize) {
    let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
    let side = (-d.1 / l, d.0 / l);
    // the outside first, then what is hotter over it
    for (layer, k) in [(3usize, 1.0), (2, 0.78), (1, 0.5), (0, 0.26)] {
        for i in (0..n).rev() {
            let u = i as f64 / n as f64;
            if u > 0.35 + 0.65 * k {
                continue;
            }
            let wob = dmath::sin(u * 7.0 - t * 34.0) * u * r * 0.55;
            let c = (c.0 + d.0 * u + side.0 * wob, c.1 + d.1 * u + side.1 * wob);
            let q = r * (1.0 - 0.82 * u) * k * (0.9 + 0.2 * dmath::sin(t * 47.0 + i as f64 * 2.0));
            cv.disc(c, q.max(0.8), FIRE[layer]);
        }
    }
}

impl Rock {
    fn on(&self, t: f64) -> bool {
        t >= self.t0
    }

    /// Where the rock's shadow is before the catch.
    fn shadow(&self, t: f64) -> Option<(W2, f64)> {
        let a = self.t_catch - t;
        if !(0.0..FALL).contains(&a) || self.cut(t) {
            return None;
        }
        let u = 1.0 - a / FALL;
        let back = FAR * (1.0 - u);
        Some(([self.at[0] - self.way[0] * back, self.at[1] - self.way[1] * back], u))
    }

    /// Whether the fight ended before the rock came.
    fn cut(&self, t: f64) -> bool {
        t >= self.t_catch && self.push.is_none()
    }

    pub fn floor(&self, cam: &Cam, t: f64, me: W2, arr: &mut Img<f32>) {
        if !self.on(t) || self.cut(t) {
            return;
        }
        let dark = [12.0, 6.0, 14.0];
        let w = [-self.way[1], self.way[0]];
        let along = |x: f64, y: f64| -> W2 {
            [
                self.at[0] + self.way[0] * x + w[0] * y,
                self.at[1] + self.way[1] * x + w[1] * y,
            ]
        };
        // the strip it will come down, running in from the ropes
        if t < self.t_catch {
            let u = ease((t - self.t0) / (1.6 * self.beat));
            let lim = 3.35;
            let mut far = 0.0f64;
            while far < 6.0 && along(-far, 0.0).iter().all(|v| v.abs() < lim) {
                far += 0.05;
            }
            let near = -far + (far + 0.3) * u;
            let blink = 0.30 + 0.08 * dmath::sin((t - self.t0) / self.beat * TAU * 2.0);
            let q = [
                along(-far, -0.62),
                along(-far, 0.62),
                along(near, 0.5),
                along(near + 0.4, 0.0),
                along(near, -0.5),
            ];
            layer_blend(arr, &[floor_poly(cam, &q)], dark, blink, None);
            // its edges glow, brighter as the fire comes: the lane shows on a black floor too
            let hot = 0.45 + 0.45 * ((t - self.t0) / (self.t_catch - self.t0)).clamp(0.0, 1.0) + blink - 0.30;
            let edges: Vec<Vec<(f64, f64)>> = [1.0, -1.0]
                .into_iter()
                .flat_map(|sd| {
                    let side = [
                        along(-far, 0.62 * sd),
                        along(-far, 0.70 * sd),
                        along(near, 0.58 * sd),
                        along(near, 0.5 * sd),
                    ];
                    let tip = [
                        along(near, 0.5 * sd),
                        along(near, 0.58 * sd),
                        along(near + 0.48, 0.0),
                        along(near + 0.38, 0.0),
                    ];
                    [floor_poly(cam, &side), floor_poly(cam, &tip)]
                })
                .collect();
            layer_blend(arr, &edges, FIRE[2].map(f64::from), hot, None);
        }
        if let Some((q, u)) = self.shadow(t) {
            layer_blend(arr, &[floor_disc(cam, q, 0.3 + 0.5 * u)], dark, 0.25 + 0.35 * u, None);
        }
        // the furrows
        if let Some((tc, from, _, t1)) = self.push
            && t >= tc
            && t < t1 + 5.0
        {
            let to = if t < t1 { me } else { self.push.map_or(me, |q| q.2) };
            let l = [to[0] - from[0], to[1] - from[1]];
            let a = 0.55 * (1.0 - ((t - t1 - 3.0) / 2.0).max(0.0));
            for off in [-0.26, 0.20] {
                let mut left = Vec::new();
                let mut right = Vec::new();
                for i in 0..=10 {
                    let u = f64::from(i) / 10.0;
                    let g = [
                        from[0] + l[0] * u - self.way[0] * 0.5,
                        from[1] + l[1] * u - self.way[1] * 0.5,
                    ];
                    let rough = 0.07 + 0.05 * rnd(41 + i as u64, 3);
                    left.push([g[0] + w[0] * (off - rough), g[1] + w[1] * (off - rough)]);
                    right.push([g[0] + w[0] * (off + rough), g[1] + w[1] * (off + rough)]);
                }
                right.reverse();
                left.extend(right);
                layer_blend(arr, &[floor_poly(cam, &left)], dark, a, None);
            }
        }
    }

    /// Its light on the floor.
    pub fn light(&self, ic: &mut [[f64; 3]], c: &CanvasCtx<'_>, me: W2) {
        use bf_picture::bold::floor::{self, Family};
        let t = c.t;
        if !self.on(t) || self.cut(t) {
            return;
        }
        let fire = [1.0, 0.5, 0.12];
        if let Some((q, u)) = self.shadow(t) {
            floor::disc(ic, c, q[0], q[1], 0.8 + 1.2 * u, fire, 0.5 * u);
        }
        if let Some((tc, from, ..)) = self.push {
            let a = t - tc;
            if (0.0..0.55).contains(&a) {
                let u = a / 0.55;
                let r = 0.4 + 4.0 * (1.0 - (1.0 - u) * (1.0 - u));
                floor::band(
                    ic,
                    c,
                    Family::Quake,
                    from[0],
                    from[1],
                    r,
                    1.0 - u,
                    t,
                    [1.0, 0.8, 0.5],
                    0.9,
                );
            }
            if a >= 0.0 && self.crunch.is_none_or(|x| t < x.0) {
                let flick = 0.8 + 0.2 * dmath::sin(t * 31.0) * dmath::sin(t * 17.0);
                let q = [me[0] - self.way[0] * 1.2, me[1] - self.way[1] * 1.2];
                floor::disc(ic, c, q[0], q[1], 2.0, fire, 0.7 * flick);
            }
        }
        if let Some((tc, q, _)) = self.crunch {
            let u = (t - tc) / 0.45;
            if (0.0..1.0).contains(&u) {
                floor::disc(ic, c, q[0], q[1], 2.4, fire, 1.0 - u);
            }
        }
        for &tb in &self.thumps {
            let u = (t - tb) / 0.62;
            if (0.0..1.0).contains(&u) {
                let r = 0.6 + 3.4 * (1.0 - (1.0 - u) * (1.0 - u));
                let g = [0.62, 1.0, 0.16];
                floor::ring(ic, c, me[0], me[1], r, 0.16, g, 0.95 * (1.0 - u));
                floor::disc(ic, c, me[0], me[1], 1.5, g, 0.5 * (1.0 - u));
            }
        }
        if let Some(tr) = self.roar {
            for i in 0..3 {
                let u = (t - tr - 0.11 * f64::from(i)) / 0.7;
                if (0.0..1.0).contains(&u) {
                    let g = [0.8, 1.0, 0.45];
                    floor::band(ic, c, Family::Quake, me[0], me[1], 0.5 + 5.2 * u, 1.0 - u, t, g, 0.8);
                }
            }
        }
    }

    /// Its things at `f.t`; `mouth` is where the T. rex's mouth is on the screen.
    pub fn items(&self, f: &FrameCtx<'_>, k: usize, mouth: Option<(f64, f64)>) -> Vec<Prop> {
        let (t, cam) = (f.t, f.cam);
        let me = f.fs[k].p;
        let mut out = Vec::new();
        if !self.on(t) || self.cut(t) {
            return out;
        }
        let near = vfx::at(cam, me[0], me[1], R).z;
        let sc = rig_scale(cam, me);
        let big = ROCK * rig::P * sc;
        // the way the rock flies, on the screen
        let sway = {
            let (a, b) = (
                screen(cam, self.at, 0.0),
                screen(cam, [self.at[0] + self.way[0], self.at[1] + self.way[1]], 0.0),
            );
            let d = (b.0 - a.0, b.1 - a.1);
            let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
            (d.0 / l, d.1 / l)
        };
        // ---- it falls
        if let Some((_, u)) = self.shadow(t) {
            let end = mouth.unwrap_or_else(|| screen(cam, self.at, 1.8));
            let from = screen(
                cam,
                [self.at[0] - self.way[0] * FAR, self.at[1] - self.way[1] * FAR],
                HIGH,
            );
            let v = u * (0.75 + 0.25 * u);
            let c = (lerp(from.0, end.0, v), lerp(from.1, end.1, v));
            let d = (from.0 - end.0, from.1 - end.1);
            let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
            let r = big * lerp(1.9, 1.15, u);
            let mut cv = Canvas::round((c.0 + d.0 / l * 45.0, c.1 + d.1 / l * 45.0), 110, 110);
            flames(&mut cv, c, (d.0 / l * 105.0, d.1 / l * 105.0), r * 1.35, t, 18);
            rig::rock(&mut cv, c, r, t, 0.5);
            out.push(Prop::new(cv, 1.0));
        }
        if let Some((tc, from, _, t1)) = self.push {
            let a = t - tc;
            // ---- caught: teeth on stone
            if (0.0..0.16).contains(&a)
                && let Some(m) = mouth
            {
                let mut cv = Canvas::round(m, 70, 70);
                star(&mut cv, m, 26.0 + 120.0 * a, 11, 0.3, [255, 255, 250]);
                star(&mut cv, m, 14.0 + 80.0 * a, 9, 0.7, FIRE[1]);
                out.push(Prop {
                    cv,
                    z: near + 0.3,
                    a: 1.0 - 2.5 * a,
                });
            }
            // the fire streams off it, back where it came from
            if a >= 0.0
                && t < t1 + 0.1
                && let Some(m) = mouth
            {
                let mut cv = Canvas::round(m, 80, 60);
                let k = 1.0 - ((t - t1 + 0.1) / 0.2).clamp(0.0, 1.0);
                flames(
                    &mut cv,
                    m,
                    (-sway.0 * 58.0 * k, (-sway.1 - 0.35) * 58.0 * k),
                    big * 1.25,
                    t,
                    13,
                );
                out.push(Prop::new(cv, near + 0.25));
            }
            // dust off its heels
            if a >= 0.0 && t < t1 + 0.35 {
                let mut cv = Canvas::round(screen(cam, me, 0.0), 100, 70);
                for i in 0..14u64 {
                    let born = tc + 0.15 + (t1 - tc - 0.1) * i as f64 / 14.0;
                    let v = (t - born) / 0.42;
                    if !(0.0..1.0).contains(&v) {
                        continue;
                    }
                    let r = |n: u64| rnd(seed(tc) + i, n);
                    let u = ease(((born - tc) / (t1 - tc)).clamp(0.0, 1.0));
                    let to = self.push.map_or(me, |q| q.2);
                    let g = lerp2(from, to, u);
                    let q = [
                        g[0] + self.way[0] * (0.5 + 0.5 * v) + (r(0) - 0.5) * 0.8,
                        g[1] + self.way[1] * (0.5 + 0.5 * v) + (r(1) - 0.5) * 0.8,
                    ];
                    let c = screen(cam, q, 0.1 + 0.9 * v * r(2));
                    puff(&mut cv, c, 4.0 + 5.0 * r(3) * (0.4 + v), v, DUST);
                }
                out.push(Prop::new(cv, near - 0.3));
            }
        }
        if let Some((ts, q)) = self.sweep {
            let a = t - ts;
            if (0.0..0.13).contains(&a) {
                let c = screen(cam, q, R + 0.4);
                let mut cv = Canvas::round(c, 60, 60);
                star(&mut cv, c, 22.0 + 100.0 * a, 9, 1.0, [255, 255, 250]);
                out.push(Prop {
                    cv,
                    z: near - 0.8,
                    a: 1.0 - 3.0 * a,
                });
            }
        }
        // ---- the dust that hides it, and lets it out again
        if let Some((td, t1)) = self.dust
            && t >= td
            && t < t1 + 0.7
        {
            let mut far = Canvas::round(screen(cam, me, 1.0), 130, 110);
            let mut front = far.clone();
            for i in 0..30u64 {
                let r = |n: u64| rnd(seed(td) + 3 * i, n);
                let a = TAU * (i as f64 * 0.382 + 0.1 * r(0));
                let d = 0.25 + 1.55 * r(1).sqrt();
                let grow = ease((t - td - 0.10 * r(2)) / 0.22);
                if grow <= 0.0 {
                    continue;
                }
                let drift = 0.25 * (t - td);
                let q = [me[0] + (d + drift) * dmath::cos(a), me[1] + (d + drift) * dmath::sin(a)];
                let h = 0.2 + 2.0 * r(3) * (1.0 - 0.45 * d / 1.8) + 0.3 * (t - td);
                let c = screen(cam, q, h);
                // it thins from the top down
                let end = t1 - 0.45 + 0.6 * r(4);
                let u = if t < end {
                    0.3
                } else {
                    0.45 + 0.55 * ((t - end) / 0.5).min(1.0)
                };
                if u >= 1.0 {
                    continue;
                }
                let roll = 1.0 + 0.12 * dmath::sin(t * 5.0 + i as f64);
                let back = dmath::cos(a) + dmath::sin(a) < -0.4;
                let cv = if back { &mut far } else { &mut front };
                puff(cv, c, (9.0 + 9.0 * r(5)) * grow * roll * sc, u, DUST);
            }
            out.push(Prop::new(far, near + 0.5));
            out.push(Prop::new(front, near - 0.9));
        }
        // ---- CRUNCH
        if let Some((tc, q, a0)) = self.crunch {
            let a = t - tc;
            if (0.0..EMBER_BEATS * self.beat).contains(&a) {
                let u = a / (EMBER_BEATS * self.beat);
                for i in 0..EMBERS {
                    let b = a0 + TAU * i as f64 / EMBERS as f64;
                    let d = [dmath::cos(b), dmath::sin(b)];
                    if i == 0 && self.hit.is_some_and(|h| t >= h) {
                        continue;
                    }
                    let at = |s: f64| {
                        let r = 0.5 + EMBER_V * s.max(0.0);
                        let h = lerp(1.7, 0.5, (s / (0.5 * self.beat)).clamp(0.0, 1.0));
                        vfx::at(cam, q[0] + d[0] * r, q[1] + d[1] * r, h)
                    };
                    let (c, tail) = (at(a), at(a - 0.07));
                    let mut cv = Canvas::round(c.s, 34, 34);
                    let r = 3.6 * (1.0 - 0.6 * u) * sc;
                    let back = (tail.s.0 - c.s.0, tail.s.1 - c.s.1 - 2.0);
                    flames(&mut cv, c.s, back, r * 1.3, t + i as f64, 8);
                    cv.disc(c.s, r * 0.7, [120, 52, 44]);
                    cv.disc((c.s.0 - 0.5, c.s.1 - 0.5), r * 0.35, FIRE[1]);
                    out.push(Prop::new(cv, c.z - 0.1));
                }
            }
            if let Some(m) = mouth {
                if (0.0..0.14).contains(&a) {
                    let mut cv = Canvas::round(m, 60, 60);
                    star(&mut cv, m, 22.0 + 130.0 * a, 10, 0.2, FIRE[0]);
                    out.push(Prop {
                        cv,
                        z: near - 0.7,
                        a: 1.0 - 2.5 * a,
                    });
                }
                out.extend(slam(
                    (m.0, m.1 - 42.0),
                    "CRUNCH!",
                    5,
                    [255, 246, 180],
                    [255, 96, 28],
                    t,
                    tc,
                    0.7,
                ));
            }
        }
        // ---- the ROAR
        if let Some(tr) = self.roar {
            let a = t - tr;
            if (0.0..0.62).contains(&a)
                && let Some(m) = mouth
            {
                let c = screen(cam, me, R + 0.9);
                let to = dmath::atan2(m.1 - c.1, m.0 - c.0);
                let mut cv = Canvas::round(m, 120, 120);
                for i in 0..5 {
                    let v = a - 0.09 * f64::from(i);
                    let u = v / 0.3;
                    if (0.0..1.0).contains(&u) {
                        arc(&mut cv, m, 12.0 + 74.0 * u, 3.0 * (1.0 - u) + 0.8, to, 0.62);
                    }
                }
                out.push(Prop::new(cv, near - 1.0));
            }
            let c = screen(cam, [2.0, 2.0], 0.0);
            out.extend(slam((180.0, c.1 - 14.0), ALIVE, 4, LIVING, SKIN[1], t, tr, 1.7));
        }
        out
    }

    /// Its fire's glow, and its heart's.
    pub fn glows(&self, f: &FrameCtx<'_>, fr: &mut Frame, ball: (f64, f64), rp: f64, mouth: Option<(f64, f64)>) {
        let t = f.t;
        let fire = EMBER.map(f64::from);
        if let Some((tc, ..)) = self.push
            && t >= tc
            && self.crunch.is_none_or(|c| t < c.0)
            && let Some(m) = mouth
        {
            let flick = 0.8 + 0.2 * dmath::sin(t * 23.0);
            fr.glow(m.0, m.1, 46.0, fire, 0.55 * flick);
        }
        if let Some((_, t1)) = self.gulp
            && t >= t1 - 0.15
        {
            // the swallowed fire shines through the glass; every beat of it is greener
            let n = self.thumps.iter().filter(|x| **x <= t).count();
            let last = self.thumps.iter().rev().find(|x| **x <= t).map_or(9.0, |x| t - x);
            let beat = dmath::exp(-last / 0.14) + 0.6 * dmath::exp(-(last - 0.28 * self.beat).abs() / 0.07);
            let gone = self.roar.map_or(0.0, |r| ((t - r) / 1.2).clamp(0.0, 1.0));
            let u = (n as f64 / 4.0).min(1.0);
            let green = [150.0, 236.0, 40.0];
            let col = std::array::from_fn(|i| lerp(fire[i], green[i], u));
            fr.glow(ball.0, ball.1, rp * 2.6, col, (0.45 + 0.6 * beat) * (1.0 - 0.8 * gone));
        }
    }
}

/// A piece of ring round `c`, `r` px, `w` thick, `open` radians to each side of `to`.
fn arc(cv: &mut Canvas, c: (f64, f64), r: f64, w: f64, to: f64, open: f64) {
    let n = (r * open).ceil().max(4.0);
    for (grow, col) in [(1.2, OUT), (0.0, [255, 255, 236])] {
        for i in 0..=(2.0 * n) as i32 {
            let a = to + open * (f64::from(i) / n - 1.0);
            let thin = 1.0 - 0.7 * ((a - to) / open).abs();
            cv.disc(
                (c.0 + r * dmath::cos(a), c.1 + r * dmath::sin(a)),
                (w * thin).max(0.5) + grow,
                col,
            );
        }
    }
}
