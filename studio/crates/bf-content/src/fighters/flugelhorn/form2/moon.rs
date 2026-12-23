//! BIG LAMP: the lights go out, the moon comes up over the top post, and the moth flies to it, smaller and smaller. Up there it
//! knocks its head against it, *tonk*; down here its shadow fills the ring, and at every tonk a wing of it lifts off the floor and
//! slaps down. In the shadow's eyespots nothing happens to anybody. Then both wings; then the moon tilts, on a cord; it was a
//! lamp. It comes down on the enemy, and the moth with it.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, POST_H, R_BALL as R};

use super::act::{Act, Ball, Pose, Scene, is, was};
use super::body::{Body, Held, eyes};
use super::draw::{dust_ring, spring};
use super::kit::{
    CAGE, FUR, INK, MOON, NIGHT, P2, Pix, SAGE, SPOT, Sheet, W2, WHITE, WINE, burst, deep, edge, fill, lerp, line, mix,
    px, rnd, specks, ss,
};
use super::moth::Wings;

/// Beats from the start (`bf_sim::brain::flugel::moon`).
const LOOKS: f64 = 1.5;
const UP: f64 = 4.0;
const TONKS: [f64; 3] = [5.0, 7.0, 9.0];
const SLABS: [f64; 3] = [6.0, 8.0, 10.0];
const CLAP: f64 = 11.0;
const TILT: f64 = 12.0;
const FALLS: f64 = 13.0;
const CRASH: f64 = 14.0;
const OUT: f64 = 15.5;
/// The shadow's eyespots: to the right of the ring's middle and toward the camera, and how big (ring units).
const EYE: [f64; 2] = [1.75, 0.1];
const EYE_R: f64 = 0.55;
/// How big the shadow is, and how far under the ring's middle its own is (pixels).
const SHADOW: f64 = 1.75;
const LOW: f64 = 14.0;
/// The moon's radius (pixels).
const BIG: f64 = 30.0;
/// What the shadow's wings are made of when they are up.
const GHOST: [V3; 3] = [[52.0, 38.0, 92.0], [150.0, 176.0, 150.0], [30.0, 20.0, 56.0]];

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;

#[derive(Clone, Copy, Debug, Default)]
struct Slab {
    t: f64,
    at: W2,
    hit: bool,
    side: f64,
}

/// The one BIG LAMP of a fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Moon {
    t0: Option<f64>,
    beat: f64,
    slabs: Vec<Slab>,
    sides: Vec<f64>,
    clap: Option<Slab>,
    crash: Option<Slab>,
    /// Where the moth was when it left.
    from: W2,
    end: f64,
}

mod kind {
    pub(super) const NIGHT: u32 = 0;
    pub(super) const WINGS: u32 = 1;
    pub(super) const LAMP: u32 = 2;
    pub(super) const WRECK: u32 = 3;
    pub(super) const HITS: u32 = 4;
}

impl Moon {
    fn b(&self, t: f64) -> Option<f64> {
        let t0 = self.t0?;
        (t >= t0 && t < self.end + 0.5).then(|| (t - t0) / self.beat)
    }

    /// How dark it is (0..1); how much of the moon's light there is.
    fn dark(&self, t: f64) -> f64 {
        self.b(t).map_or(0.0, |b| {
            ss(0.0, 0.35, b) * (1.0 - ss(OUT + 0.25, OUT + 0.9, b)) * (1.0 - ss(0.0, 0.3, t - self.end))
        })
    }

    fn shine(&self, t: f64) -> f64 {
        self.b(t).map_or(0.0, |b| {
            let up = 0.7 * ss(0.5, LOOKS, b) + 0.3 * ss(LOOKS, UP, b);
            let broken = if b >= CRASH { 0.55 } else { 1.0 };
            // CLICK
            if b >= OUT { 0.0 } else { up * broken }
        })
    }

    /// How far each wing of the shadow is off the floor (0 flat, 1 straight up).
    fn lifted(&self, b: f64) -> [f64; 2] {
        let mut up = [0.0; 2];
        for (i, (&t1, &t2)) in TONKS.iter().zip(&SLABS).enumerate() {
            let Some(&side) = self.sides.get(i) else { break };
            if (t1..t2 + 0.3).contains(&b) {
                let u = if b < t2 {
                    // up, it hangs there, and down it comes
                    ss(t1, t1 + 0.62, b) * (1.0 - ((b - t2 + 0.13) / 0.13).clamp(0.0, 1.0))
                } else {
                    0.0
                };
                up[usize::from(side > 0.0)] = 0.72 * u;
            }
        }
        if (SLABS[2] + 0.12..CLAP + 0.7).contains(&b) {
            let u = if b < CLAP {
                0.8 * ss(SLABS[2] + 0.12, CLAP - 0.18, b) + 0.2 * ss(CLAP - 0.12, CLAP, b)
            } else {
                1.0 - ss(CLAP + 0.12, CLAP + 0.7, b)
            };
            up = [u, u];
        }
        up
    }

    /// The shadow on the floor: `mid` the ring's middle on the picture. `None`: there is none.
    fn shadow(&self, t: f64, mid: P2, at: P2) -> Option<Wings> {
        let b = self.b(t)?;
        if !(2.2..CRASH).contains(&b) {
            return None;
        }
        let grown = ((b - 2.2) / (UP - 2.2)).clamp(0.0, 1.0);
        let falls = ((b - FALLS) / (CRASH - FALLS)).clamp(0.0, 1.0);
        let k = lerp(0.2, SHADOW, grown * grown) * (1.0 + 0.09 * spring(((b - UP) * self.beat).max(0.0), 2.4, 5.0));
        let k = k * (1.0 - 0.72 * falls * falls);
        let up = self.lifted(b);
        let breath = 1.0 - 0.05 * (0.5 - 0.5 * dmath::cos(TAU * 0.5 * b));
        let swing = if b > TILT {
            0.16 * dmath::sin(TAU * 0.75 * (b - TILT)) * (1.0 - falls)
        } else {
            0.0
        };
        Some(Wings {
            c: (lerp(mid.0, at.0, falls * falls), lerp(mid.1 + LOW, at.1, falls * falls)),
            k,
            rot: swing,
            open: up.map(|u| breath * dmath::cos(0.5 * dmath::PI * u)),
            fwd: 0.0,
            lag: (0.0, 0.0),
        })
    }

    /// Where the moon is on the picture, how big, and how it is turned.
    fn moon(&self, s: &Scene<'_>) -> (P2, f64, f64) {
        let b = self.b(s.t).unwrap_or(0.0);
        let top = px(s.cam(), [-A, -A], POST_H);
        let up = ss(0.15, LOOKS, b);
        let mut c = (top.0, top.1 - 46.0 + 74.0 * (1.0 - up));
        let mut th = 0.0;
        if b >= TILT {
            // it has come loose
            let x = b - TILT;
            let drop = 9.0 * ss(0.0, 0.12, x) + 7.0 * ss(0.5, 0.6, x);
            th = 0.42 * ss(0.0, 0.3, x) + 0.2 * dmath::sin(TAU * 1.5 * x) * ss(0.0, 0.2, x);
            c = (c.0 + 10.0 * dmath::sin(TAU * 0.75 * x), c.1 + drop);
        }
        for (i, t1) in TONKS.iter().enumerate() {
            // tonk
            let v = spring(((b - t1) * self.beat).max(0.0), 6.0, 9.0);
            c.0 += 3.0 * v * if i % 2 == 0 { 1.0 } else { -1.0 };
        }
        let mut r = BIG;
        if b >= FALLS {
            let u = ((b - FALLS) / (CRASH - FALLS)).min(1.0);
            let to = self.lands(s);
            let to = px(s.cam(), to, 0.75);
            c = (lerp(c.0, to.0, u), lerp(c.1, to.1, u * u) - 34.0 * u * (1.0 - u));
            r = lerp(BIG, 1.5 * BIG, u * u);
            th += 3.4 * u * u;
        }
        (c, r, th)
    }

    fn lands(&self, s: &Scene<'_>) -> W2 {
        self.crash.map_or(s.foe, |q| q.at)
    }
}

/// Whether a pixel of the picture is on the ring's floor.
fn on_floor(s: &Scene<'_>) -> impl Fn(i64, i64) -> bool {
    let q = [[-A, -A], [A, -A], [A, A], [-A, A]].map(|q| px(s.cam(), q, 0.0));
    move |x, y| {
        let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
        (0..4).all(|i| {
            let (a, b) = (q[i], q[(i + 1) % 4]);
            (b.0 - a.0) * (fy - a.1) - (b.1 - a.1) * (fx - a.0) >= 0.0
        })
    }
}

/// The moon: a disc with its stains. `lamp`: one sees that it is a lamp (0..1).
fn disc(sh: &mut Sheet, c: P2, r: f64, th: f64, lamp: f64) {
    let on = |x: f64, y: f64| {
        let q = super::kit::turned((x * r, y * r), th);
        (c.0 + q.0, c.1 + q.1)
    };
    if lamp > 0.0 {
        // the cap it hangs on
        let y = -0.86 - 0.3 * lamp;
        sh.solid(&[on(-0.36, y), on(0.36, y), on(0.44, -0.8), on(-0.44, -0.8)], CAGE, 2);
        sh.solid(
            &[on(-0.16, y - 0.2), on(0.16, y - 0.2), on(0.2, y), on(-0.2, y)],
            [SPOT, WHITE, [190.0, 140.0, 50.0]],
            1,
        );
    }
    sh.ball(c, r, r, MOON, 3);
    for (x, y, q) in [
        (-0.35, -0.3, 0.24),
        (0.36, -0.12, 0.15),
        (0.05, 0.42, 0.2),
        (-0.5, 0.3, 0.1),
        (0.3, -0.56, 0.1),
    ] {
        let p = on(x, y);
        sh.oval((p.0 + 1.0, p.1 + 1.0), q * r, q * r, MOON[1]);
        sh.oval(p, q * r, q * r, MOON[2]);
    }
}

impl Act for Moon {
    fn read(&mut self, e: &Event) {
        let slab = |hit: usize| Slab {
            t: e.t,
            at: [e.f(3), e.f(4)],
            hit: e.i(hit) == 1,
            side: 0.0,
        };
        match e.kind.as_str() {
            "fhc_start" => {
                self.t0 = Some(e.f(3));
                self.beat = e.f(4);
                self.end = f64::INFINITY;
            }
            "fhc_tonk" => self.sides.push(e.f(4)),
            "fhc_slab" => self.slabs.push(Slab {
                side: e.f(6),
                ..slab(5)
            }),
            "fhc_clap" => self.clap = Some(slab(5)),
            "fhc_crash" => self.crash = Some(slab(5)),
            "fhc_end" => self.end = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        if let Some(t0) = self.t0 {
            self.from = was(p, k, t0 + LOOKS * self.beat);
            self.end = self.end.min(if p.t_ko.is_finite() { p.t_ko + 0.1 } else { 1e9 });
        }
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let b = self.b(t).filter(|_| t < self.end)?;
        if own {
            let mut q = Ball::up(if b < LOOKS || b > CRASH { pose.me_z } else { 0.0 });
            q.hidden = (LOOKS..CRASH + 0.2).contains(&b);
            return Some(q);
        }
        (pose.foe_is == is::ON_ITS_BACK).then(|| {
            let v = spring(((b - CLAP) * self.beat).max(0.0), 5.0, 8.0);
            Ball::of_foe(pose).squash(1.08 + 0.2 * v, 0.88 - 0.22 * v)
        })
    }

    fn hold(&self, s: &Scene<'_>, h: &mut Held) {
        let Some(b) = self.b(s.t).filter(|_| s.t < self.end) else {
            return;
        };
        *h = if b < CRASH {
            Held {
                feel: ss(0.4, 1.0, b),
                look: (0.0, -3.2 * ss(0.4, 0.7, b)),
                open: [1.0 - 0.3 * (0.5 - 0.5 * dmath::cos(TAU * 2.0 * b)); 2],
                ..Held::default()
            }
        } else {
            // its lamp, or what is left of it
            let out = b >= OUT;
            Held {
                feel: if out { -2.0 } else { 0.2 },
                look: (0.0, if out { 0.0 } else { 2.4 }),
                shut: if out { 0.0 } else { 1.0 },
                open: [0.8 + 0.06 * dmath::sin(TAU * b); 2],
                ..Held::default()
            }
        };
    }

    fn paint(&self, p: &PictureCtx, k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let dark = self.dark(c.t);
        if dark <= 0.0 {
            return;
        }
        let shine = self.shine(c.t);
        let b = self.b(c.t).unwrap_or(0.0);
        // where the floor's middle and the enemy are on the picture
        let near = |q: W2| {
            let mut best = (f64::MAX, (0.0, 0.0));
            for i in 0..c.sxp.len() {
                let d = (c.sxp[i] - q[0]).abs() + (c.szp[i] - q[1]).abs();
                if d < best.0 {
                    best = (d, (c.xs[i] as f64, c.ys[i] as f64));
                }
            }
            best.1
        };
        let foe = was(p, 1 - k, c.t);
        let lands = self.crash.map_or(foe, |q| q.at);
        let mid = near([0.0; 2]);
        let mut sh = Sheet::new(mid, 176.0);
        let shadow = self.shadow(c.t, mid, near(lands));
        if let Some(w) = &shadow {
            for side in 0..2 {
                for o in w.outlines(side) {
                    sh.poly(&o, NIGHT);
                }
            }
            sh.oval(w.c, 15.0 * w.k, 20.0 * w.k, NIGHT);
            sh.oval((w.c.0, w.c.1 - 25.0 * w.k), 10.5 * w.k, 8.5 * w.k, NIGHT);
            for s in [-1.0, 1.0] {
                let q = |x: f64, y: f64| (w.c.0 + w.k * s * x, w.c.1 + w.k * y);
                sh.line(q(4.0, -30.0), q(12.0, -42.0), 2.6 * w.k, NIGHT);
                sh.line(q(12.0, -42.0), q(24.0, -47.0), 2.2 * w.k, NIGHT);
            }
        }
        let up = self.lifted(b);
        let eyes_on = (UP - 0.1..FALLS + 0.2).contains(&b);
        // it comes down: its light with it
        let falls = ((b - FALLS) / (CRASH - FALLS)).clamp(0.0, 1.0);
        let pool = if b >= CRASH { 1.7 } else { lerp(9.0, 1.9, falls) };
        let black = p.dark_floor() > 0.5;
        for (i, q) in col.iter_mut().enumerate() {
            let l = ((ic[i][0] + ic[i][1] + ic[i][2]) / 3.0).clamp(0.6, 1.1);
            let (x, y) = (c.xs[i] as i64, c.ys[i] as i64);
            let (sx, sz) = (c.sxp[i], c.szp[i]);
            let night = mix(*q, NIGHT.map(|v| 0.8 * v * l), 0.74);
            let d = ((sx - lands[0]) * (sx - lands[0]) + (sz - lands[1]) * (sz - lands[1])).sqrt();
            let light = if d < pool { shine } else { 0.0 };
            let step = if d < 0.72 * pool || falls == 0.0 { 1.0 } else { 0.6 };
            let lit = mix(
                night,
                MOON[0].map(|v| v * 0.98 * l),
                if black { 0.62 } else { 0.84 } * light * step,
            );
            let mut to = lit;
            if shadow.is_some() {
                if sh.get(x, y).is_some() {
                    to = mix(*q, NIGHT.map(|v| v * l), 0.9);
                    let rim = [(-2, 0), (2, 0), (0, -2), (0, 2)]
                        .iter()
                        .any(|&(dx, dy)| sh.get(x + dx, y + dy).is_none());
                    if rim {
                        to = mix(to, [150.0, 176.0, 130.0], 0.75);
                    }
                }
                if eyes_on {
                    let (u, v) = ((sx - sz) * S2, (sx + sz) * S2);
                    for s in [0, 1] {
                        // (a wing that is up has its eye with it)
                        if up[s] > 0.08 {
                            continue;
                        }
                        let e = [EYE[0] * if s == 0 { -1.0 } else { 1.0 }, EYE[1]];
                        let (du, dv) = (u - e[0], v - e[1]);
                        let d = (du * du + dv * dv).sqrt();
                        if d < EYE_R + 0.13 {
                            // it looks at the enemy
                            let f = [(foe[0] - foe[1]) * S2 - e[0], (foe[0] + foe[1]) * S2 - e[1]];
                            let n = (f[0] * f[0] + f[1] * f[1]).sqrt().max(0.6);
                            let (pu, pv) = (du - 0.24 * f[0] / n, dv - 0.24 * f[1] / n);
                            let pd = (pu * pu + pv * pv).sqrt();
                            to = if d > EYE_R {
                                WINE
                            } else if pd < 0.2 {
                                INK
                            } else if d > 0.72 * EYE_R {
                                SPOT
                            } else {
                                [255.0, 246.0, 196.0]
                            };
                        }
                    }
                }
            }
            *q = mix(*q, to, dark);
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some(b) = self.b(s.t) else { return Vec::new() };
        let mut all = vec![(f64::MAX, kind::NIGHT)];
        if b < CRASH {
            all.push((if b > FALLS { f64::MIN } else { f64::MAX }, kind::LAMP));
            if self.lifted(b).iter().any(|&u| u > 0.03) {
                all.push((f64::MIN, kind::WINGS));
            }
        } else if let Some(q) = self.crash {
            all.push((deep(s.cam(), q.at, 0.3) - 1.0, kind::WRECK));
        }
        all.push((f64::MIN, kind::HITS));
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        let t = s.t;
        let Some(b) = self.b(t) else { return };
        match layer {
            kind::NIGHT => {
                // outside the ring it is dark too
                let dark = 0.62 * self.dark(t);
                let ring = on_floor(s);
                for y in 0..arr.h as i64 {
                    for x in 0..arr.w as i64 {
                        if !ring(x, y) {
                            super::kit::put(arr, x, y, [10.0, 6.0, 26.0], dark);
                        }
                    }
                }
            }
            kind::WINGS => self.wings(s, b, arr),
            kind::LAMP if b < LOOKS => {
                // it rises behind the ring
                let was = arr.clone();
                self.lamp(s, b, arr);
                let ring = on_floor(s);
                for y in 0..arr.h as i64 {
                    for x in 0..arr.w as i64 {
                        if ring(x, y) {
                            let i = (y as usize * arr.w + x as usize) * 3;
                            arr.data[i..i + 3].copy_from_slice(&was.data[i..i + 3]);
                        }
                    }
                }
            }
            kind::LAMP => self.lamp(s, b, arr),
            kind::WRECK => {
                let Some(q) = self.crash else { return };
                // (before both: the moth sits in it)
                let c = px(s.cam(), q.at, 0.0);
                let c = (c.0, c.1 + 9.0);
                let out = b >= OUT;
                let mut sh = Sheet::new(c, 62.0);
                // half a globe, its edge broken; its cap beside it
                let pts: Vec<P2> = (0..=16)
                    .map(|i| {
                        let a = dmath::PI * f64::from(i) / 16.0;
                        (c.0 + 38.0 * dmath::cos(a), c.1 + 26.0 * dmath::sin(a))
                    })
                    .chain((1..8).map(|i| {
                        let x = -38.0 + 9.5 * f64::from(i);
                        (c.0 + x, c.1 + if i % 2 == 0 { -10.0 } else { 3.0 })
                    }))
                    .collect();
                let tone = if out {
                    [[120.0, 112.0, 140.0], [176.0, 168.0, 190.0], [78.0, 72.0, 100.0]]
                } else {
                    MOON
                };
                sh.solid(&pts, tone, 3);
                let cap = [(44.0, 14.0), (58.0, 8.0), (62.0, 20.0), (48.0, 26.0)].map(|p| (c.0 + p.0, c.1 + p.1));
                sh.solid(&cap, CAGE, 2);
                sh.stamp(arr, s.pale);
            }
            _ => self.hits(s, b, arr),
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "fhc_slab" => Some(1.1),
            "fhc_clap" => Some(1.6),
            "fhc_crash" => Some(2.2),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "fhc_crash" || e.kind == "fhc_clap").then_some(0.8)
    }
}

impl Moon {
    /// The wings of the shadow that are off the floor.
    fn wings(&self, s: &Scene<'_>, b: f64, arr: &mut Pix) {
        let mid = px(s.cam(), [0.0; 2], 0.0);
        let Some(w) = self.shadow(s.t, mid, mid) else { return };
        let up = self.lifted(b);
        for (side, u) in up.into_iter().enumerate() {
            if u <= 0.03 {
                continue;
            }
            let sx = if side == 0 { -1.0 } else { 1.0 };
            let (co, si) = (dmath::cos(0.5 * dmath::PI * u), dmath::sin(0.5 * dmath::PI * u));
            // the further out, the higher it stands
            let flat = Wings { open: [1.0; 2], ..w };
            let lift = |q: P2| {
                let x = (q.0 - w.c.0) * sx;
                (w.c.0 + sx * x * co, q.1 - 0.95 * x.max(0.0) * si)
            };
            let mut sh = Sheet::new((w.c.0, w.c.1 - 40.0), 210.0);
            for o in flat.outlines(side) {
                let pts: Vec<P2> = o.iter().map(|&q| lift(q)).collect();
                sh.solid(&pts, GHOST, 3);
            }
            // its eye comes with it
            let e = lift(px(
                s.cam(),
                [EYE[0] * sx * S2 + EYE[1] * S2, -EYE[0] * sx * S2 + EYE[1] * S2],
                0.0,
            ));
            let r = 20.0;
            sh.oval(e, (r + 4.0) * co.max(0.3), r + 4.0, WINE);
            sh.oval(e, r * co.max(0.26), r, SPOT);
            sh.oval(e, 0.72 * r * co.max(0.26), 0.72 * r, [255.0, 246.0, 196.0]);
            sh.oval((e.0, e.1 + 4.0), 7.0 * co.max(0.26), 7.0, INK);
            sh.stamp(arr, true);
        }
    }

    /// The moon, or the lamp, and the moth on it.
    fn lamp(&self, s: &Scene<'_>, b: f64, arr: &mut Pix) {
        let t = s.t;
        let (c, r, th) = self.moon(s);
        let lamp = ss(TILT, TILT + 0.2, b);
        // rays
        for i in 0..12 {
            let a = TAU * (f64::from(i) + 0.5) / 12.0 + th;
            let d = (dmath::cos(a), dmath::sin(a));
            let (r0, r1) = (r + 8.0, r + if i % 2 == 0 { 17.0 } else { 13.0 });
            let (p, q) = ((c.0 + r0 * d.0, c.1 + r0 * d.1), (c.0 + r1 * d.0, c.1 + r1 * d.1));
            line(arr, p, q, 4.4, INK, 1.0);
            line(arr, p, q, 2.4, MOON[1], 1.0);
        }
        if lamp > 0.0 {
            // it hangs on a cord; then it does not
            let q = super::kit::turned((0.0, -1.36 * r), th);
            let tie = (c.0 + q.0, c.1 + q.1);
            let (a, z) = if b < FALLS {
                ((180.0, -6.0), tie)
            } else {
                (((tie.0 + 8.0 * dmath::sin(9.0 * b)), tie.1 - 46.0), tie)
            };
            line(arr, a, z, 5.0, INK, 1.0);
            line(arr, a, z, 2.6, [214.0, 200.0, 180.0], 1.0);
        }
        let mut sh = Sheet::new(c, 1.7 * r);
        disc(&mut sh, c, r, th, lamp);
        sh.stamp(arr, false);
        if b < LOOKS {
            return;
        }
        // the moth, on its way up; then with its arms round it
        let u = ((b - LOOKS) / (UP - LOOKS)).clamp(0.0, 1.0);
        let from = px(s.cam(), self.from, R);
        let sit = (c.0 + 0.1 * r, c.1 + 0.5 * r);
        let v = u * u * (3.0 - 2.0 * u);
        let mut at = (
            lerp(from.0, sit.0, v) + 34.0 * dmath::sin(TAU * 1.25 * u) * (1.0 - u),
            lerp(from.1, sit.1, v),
        );
        let mut size = lerp(22.0, 7.6, 1.0 - (1.0 - u) * (1.0 - u));
        let mut head = 0.0;
        for (i, t1) in TONKS.iter().enumerate() {
            // back, and: tonk
            let x = b - t1;
            if (-0.6..0.4).contains(&x) {
                let back = if x < 0.0 {
                    ss(-0.6, -0.15, x) * (1.0 - ((x + 0.12) / 0.12).clamp(0.0, 1.0))
                } else {
                    0.4 * dmath::exp(-9.0 * x)
                };
                let d = if i % 2 == 0 { 1.0 } else { -1.0 };
                at = (at.0 + d * 17.0 * back, at.1 + 13.0 * back);
                head = -0.7 * d * back;
            }
        }
        if b > FALLS {
            size *= r / BIG;
        }
        let quick = if b > UP && b < TILT { 1.0 } else { 3.0 };
        let held = Held {
            feel: if b > TILT { -1.0 } else { 0.7 },
            look: if b > TILT {
                (0.0, 1.0)
            } else {
                eyes((c.0 - at.0, c.1 - at.1 - 8.0))
            },
            head,
            shut: if u >= 1.0 && b < TILT { 1.0 } else { 0.0 },
            open: [1.0 - 0.45 * (0.5 - 0.5 * dmath::cos(TAU * quick * b)); 2],
            ..Held::default()
        };
        let body = Body {
            c: at,
            r: size,
            held,
            lag: if b > FALLS { (0.0, -8.0) } else { (0.0, 5.0 * (1.0 - u)) },
            torn: 0,
            scarf: 0,
            frizz: 0.0,
            shine: None,
        };
        body.back().stamp(arr, false);
        let mut sh = Sheet::new(at, 2.0 * size);
        sh.ball(at, 1.25 * size, 1.25 * size, SAGE, 1);
        sh.ball(
            at,
            0.95 * size,
            0.95 * size,
            [[226.0, 236.0, 216.0], FUR[1], [170.0, 188.0, 164.0]],
            1,
        );
        sh.stamp(arr, false);
        body.front(t).stamp(arr, false);
        for t1 in TONKS {
            let age = (b - t1) * self.beat;
            if (0.0..0.12).contains(&age) {
                burst(arr, (sit.0, sit.1 - 12.0), 11.0, 6, 0.3, WHITE);
            }
        }
    }

    fn hits(&self, s: &Scene<'_>, b: f64, arr: &mut Pix) {
        let t = s.t;
        let mid = px(s.cam(), [0.0; 2], 0.0);
        for (i, q) in self.slabs.iter().enumerate() {
            let age = t - q.t;
            if !(0.0..0.7).contains(&age) {
                continue;
            }
            // air and dust out from under the whole wing
            let at = [0.95 * q.side * S2 * 1.4, -0.95 * q.side * S2 * 1.4];
            dust_ring(arr, s.cam(), at, age, 0.6, 12, 1.5, 410 + 20 * i as u64);
            for j in 0..7 {
                let a = -1.2 + 2.4 * f64::from(j) / 6.0;
                let d = (q.side * dmath::cos(a), 0.86 * dmath::sin(a));
                let far = 58.0 + 46.0 * (1.0 - dmath::exp(-9.0 * age));
                let long = 26.0 * (1.0 - age / 0.35);
                if long > 1.0 {
                    let z = (mid.0 + 26.0 * q.side + far * d.0, mid.1 + far * d.1);
                    let y = (z.0 + long * d.0, z.1 + long * d.1);
                    line(arr, z, y, 4.6, INK, 1.0);
                    line(arr, z, y, 2.6, SAGE[1], 1.0);
                }
            }
            if q.hit {
                let c = px(s.cam(), q.at, R);
                if age < 0.1 {
                    burst(arr, c, 40.0, 10, 0.2, SPOT);
                }
                specks(arr, c, age, 0.7, 26, 84.0, 400 + i as u64, &[MOON[0], SAGE[1], WHITE]);
            }
        }
        if let Some(q) = self.clap {
            let age = t - q.t;
            let c = px(s.cam(), q.at, R);
            if (0.0..0.13).contains(&age) {
                burst(arr, c, 66.0 * (0.75 + 2.0 * age), 13, 0.1, SPOT);
            }
            specks(arr, c, age, 0.9, 44, 120.0, 420, &[MOON[0], SAGE[1], WHITE]);
            dust_ring(arr, s.cam(), q.at, age, 0.6, 12, 2.2, 421);
        }
        if let Some(q) = self.crash {
            let age = t - q.t;
            let c = px(s.cam(), q.at, R);
            if (0.0..0.14).contains(&age) {
                burst(arr, c, 88.0 * (0.75 + 1.8 * age), 14, 0.3, MOON[0]);
            }
            dust_ring(arr, s.cam(), q.at, age, 0.7, 14, 2.6, 430);
            if (0.0..1.0).contains(&age) {
                for i in 0..20_u64 {
                    let a = TAU * (i as f64 + rnd(i, 71)) / 20.0;
                    let v = 130.0 + 170.0 * rnd(i, 72);
                    let p = (
                        c.0 + v * age * dmath::cos(a),
                        c.1 + 0.7 * v * age * dmath::sin(a) - 110.0 * age + 270.0 * age * age,
                    );
                    let m = 9.0 * (1.0 - 0.8 * age) * (0.5 + rnd(i, 73));
                    let g = 11.0 * age * (rnd(i, 74) - 0.5) + a;
                    let tri: Vec<P2> = [0.0, 2.1, 4.1]
                        .iter()
                        .map(|w| (p.0 + m * dmath::cos(g + w), p.1 + m * dmath::sin(g + w)))
                        .collect();
                    edge(arr, &tri, 2.0, INK, 1.0);
                    fill(arr, &tri, MOON[i as usize % 3], 1.0);
                }
            }
        }
        let _ = b;
    }
}
