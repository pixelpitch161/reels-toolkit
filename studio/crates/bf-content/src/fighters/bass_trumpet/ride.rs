//! BASS TRUMPET's level 2 special VALKYRIE RIDE (try-out VK1, `bf_sim::brain::btrumpet::ride`) in the picture: four
//! burning winged horses, each with a Valkyrie on its back, charge rope to rope along lanes that light up a beat
//! before their rider comes. The horn calls each lane with a ring of its colour; the lane burns on the floor with
//! arrows running the way the rider will come; the rider gallops through with a streak behind it and leaves the
//! lane burnt; where it tramples the enemy, a burst of sparks along its way and a shock ring on the floor.
//!
//! Four themes, from `bk_lane` (the engine's `VK1E`, `VK1G`, `VK1B`, `VK1S`): 0 ember riders (horses of fire), 1
//! winged gold (gilded horses with white wings), 2 ghost blue (pale see-through riders), 3 storm clouds (dark riders
//! with lightning crackling from their spears).
//!
//! The rider is drawn standing up in screen space (the sketch page's rider, ported): its feet on the floor where the
//! engine puts it, sized by how near the camera it is, facing left or right by its way across the screen, tipped a
//! little as it runs up or down the screen.

#![allow(clippy::too_many_arguments, clippy::too_many_lines)]

use bf_core::dmath::{self, TAU};
use bf_picture::bold::light;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::ring::PictureCtx;

use super::lab::{beam, glow, star, steps};

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;

use vfx::P2;

type W2 = [f64; 2];

/// How wide a rider is on the floor (the engine's `RIDER_R`).
const RIDER_R: f64 = 0.5;
/// How long a burnt lane, a hit's scorch and a horn call last.
const BURNT: f64 = 0.9;
const SCORCH: f64 = 1.5;
const CALL: f64 = 0.35;
/// How long a hit's burst lasts.
const BURST: f64 = 0.45;
/// How long a rider shows before it reaches the ropes and after it leaves them (it rides on over the apron).
const OVER: f64 = 0.12;
/// The rider's size: local units (the sketch's) in ring units.
const LOCAL: f64 = 0.43;
const WHITE: V3 = [255.0, 255.0, 255.0];

/// One theme's colours.
#[derive(Clone, Copy, Debug)]
struct Rc {
    body: V3,
    dark: V3,
    hi: V3,
    rider: V3,
    wing: V3,
    glow: V3,
    shaft: V3,
    head: V3,
    fire: [V3; 3],
    trail: V3,
    /// How solid the rider is (the ghosts are see-through).
    solid: f64,
}

fn rc(theme: usize) -> Rc {
    match theme {
        1 => Rc {
            body: [240.0, 184.0, 64.0],
            dark: [122.0, 82.0, 16.0],
            hi: [255.0, 242.0, 176.0],
            rider: [255.0, 242.0, 200.0],
            wing: [255.0, 255.0, 255.0],
            glow: [255.0, 210.0, 90.0],
            shaft: [122.0, 90.0, 42.0],
            head: [255.0, 255.0, 255.0],
            fire: [[201.0, 138.0, 28.0], [255.0, 210.0, 74.0], [255.0, 246.0, 200.0]],
            trail: [255.0, 210.0, 74.0],
            solid: 1.0,
        },
        2 => Rc {
            body: [127.0, 210.0, 255.0],
            dark: [29.0, 74.0, 122.0],
            hi: [232.0, 251.0, 255.0],
            rider: [216.0, 244.0, 255.0],
            wing: [191.0, 234.0, 255.0],
            glow: [110.0, 200.0, 255.0],
            shaft: [58.0, 90.0, 122.0],
            head: [255.0, 255.0, 255.0],
            fire: [[42.0, 106.0, 184.0], [127.0, 210.0, 255.0], [232.0, 251.0, 255.0]],
            trail: [127.0, 210.0, 255.0],
            solid: 0.72,
        },
        3 => Rc {
            body: [90.0, 95.0, 120.0],
            dark: [26.0, 28.0, 42.0],
            hi: [223.0, 232.0, 255.0],
            rider: [201.0, 210.0, 234.0],
            wing: [154.0, 164.0, 196.0],
            glow: [170.0, 200.0, 255.0],
            shaft: [58.0, 63.0, 85.0],
            head: [255.0, 255.0, 255.0],
            fire: [[58.0, 63.0, 96.0], [143.0, 156.0, 207.0], [255.0, 255.0, 255.0]],
            trail: [207.0, 224.0, 255.0],
            solid: 1.0,
        },
        _ => Rc {
            body: [255.0, 122.0, 30.0],
            dark: [138.0, 30.0, 18.0],
            hi: [255.0, 224.0, 122.0],
            rider: [255.0, 217.0, 160.0],
            wing: [255.0, 207.0, 122.0],
            glow: [255.0, 120.0, 30.0],
            shaft: [106.0, 58.0, 26.0],
            head: [255.0, 243.0, 200.0],
            fire: [[184.0, 38.0, 26.0], [255.0, 122.0, 30.0], [255.0, 224.0, 122.0]],
            trail: [255.0, 122.0, 30.0],
            solid: 1.0,
        },
    }
}

/// One rider's lane, from its `bk_lane`.
#[derive(Clone, Copy, Debug)]
struct Lane {
    /// When it lit up, when its rider goes, how long it takes to cross.
    t: f64,
    t_go: f64,
    secs: f64,
    p0: W2,
    p1: W2,
    /// Which rider (0 to 3).
    i: usize,
}

impl Lane {
    fn u(&self) -> W2 {
        let d = [self.p1[0] - self.p0[0], self.p1[1] - self.p0[1]];
        let n = dmath::hypot(d[0], d[1]).max(1e-9);
        [d[0] / n, d[1] / n]
    }

    fn len(&self) -> f64 {
        dmath::hypot(self.p1[0] - self.p0[0], self.p1[1] - self.p0[1])
    }

    /// How far across its rider is at `t` (0 at the start, 1 at the end; beyond either while it is over the apron).
    fn s(&self, t: f64) -> f64 {
        (t - self.t_go) / self.secs.max(1e-6)
    }

    fn at(&self, s: f64) -> W2 {
        [
            self.p0[0] + (self.p1[0] - self.p0[0]) * s,
            self.p0[1] + (self.p1[1] - self.p0[1]) * s,
        ]
    }
}

/// A rider trampling them, from its `bk_hit`.
#[derive(Clone, Copy, Debug)]
struct Hit {
    t: f64,
    at: W2,
    u: W2,
}

/// The ride, read off the fight's events.
#[derive(Clone, Debug, Default)]
pub(super) struct Ride {
    theme: usize,
    lanes: Vec<Lane>,
    hits: Vec<Hit>,
}

fn ramp(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

impl Ride {
    /// Reads fighter `k`'s rides off the fight's events.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Ride {
        let mut ride = Ride::default();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            match e.kind.as_str() {
                "bk_lane" => {
                    ride.theme = e.i(10).clamp(0, 3) as usize;
                    ride.lanes.push(Lane {
                        t: e.t,
                        i: e.i(3).clamp(0, 9) as usize,
                        p0: [e.f(4), e.f(5)],
                        p1: [e.f(6), e.f(7)],
                        t_go: e.t + e.f(8),
                        secs: e.f(9),
                    });
                }
                "bk_hit" => ride.hits.push(Hit {
                    t: e.t,
                    at: [e.f(3), e.f(4)],
                    u: [e.f(6), e.f(7)],
                }),
                _ => {}
            }
        }
        ride
    }

    fn live(&self, t: f64) -> impl Iterator<Item = &Lane> {
        self.lanes
            .iter()
            .filter(move |l| t >= l.t && t <= l.t_go + l.secs + BURNT.max(OVER))
    }

    /// On the floor: each lane lit with arrows running its rider's way, the rider's shadow, the burning track behind
    /// it and the burnt lane after; where a rider trampled them, a flash, a shock ring and a scorch.
    pub(super) fn canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        let lanes: Vec<&Lane> = self.live(t).collect();
        let hits: Vec<(&Hit, f64)> = self
            .hits
            .iter()
            .filter(|h| t >= h.t && t - h.t < SCORCH)
            .map(|h| (h, t - h.t))
            .collect();
        if lanes.is_empty() && hits.is_empty() {
            return;
        }
        let pl = rc(self.theme);
        let (trail, glo, hot, core) = (light(pl.trail), light(pl.glow), light(pl.fire[1]), light(pl.fire[2]));
        for (j, li) in ic.iter_mut().enumerate() {
            let q = [c.sxp[j], c.szp[j]];
            for l in &lanes {
                let u = l.u();
                let len = l.len();
                let rel = [q[0] - l.p0[0], q[1] - l.p0[1]];
                let along = rel[0] * u[0] + rel[1] * u[1];
                let across = (rel[1] * u[0] - rel[0] * u[1]).abs();
                if across > 0.62 || along < -0.6 || along > len + 0.6 {
                    continue;
                }
                let s = l.s(t);
                let at = s * len;
                // the rider's shadow
                let (da, dc) = ((along - at) / 0.62, across / 0.24);
                if (-OVER / l.secs..=1.0 + OVER / l.secs).contains(&s) && da * da + dc * dc < 1.0 {
                    let m = 1.0 - 0.45 * steps(c, j, 1.0 - (da * da + dc * dc));
                    for ch in li.iter_mut() {
                        *ch *= m;
                    }
                }
                if along < 0.0 || along > len {
                    continue;
                }
                let lit = t < l.t_go + l.secs;
                if lit && along >= at {
                    // lit, ahead of the rider: a soft band (the line and its arrows are drawn over the ring)
                    let lv = ramp((t - l.t) / 0.12);
                    if across < RIDER_R {
                        let b = 1.0 - across / RIDER_R;
                        let v = steps(c, j, 0.2 * b * b * lv);
                        for ch in 0..3 {
                            li[ch] += v * trail[ch];
                        }
                    }
                } else if s >= 0.0 && along < at {
                    // behind the rider: burning while it is near, then burnt
                    let gone = if s > 1.0 { (t - l.t_go - l.secs) / BURNT } else { 0.0 };
                    let k = 1.0 - ramp(gone);
                    let back = (at.min(len) - along) / 2.0;
                    let near = 1.0 - ramp(back);
                    let heat = near * near * k;
                    if across < 0.3 {
                        let w = 1.0 - across / 0.3;
                        let m = 1.0 - 0.38 * steps(c, j, w) * k.sqrt();
                        for ch in li.iter_mut() {
                            *ch *= m;
                        }
                        let v = steps(c, j, heat * w) * 0.9;
                        let col = if across < 0.08 { core } else { hot };
                        for ch in 0..3 {
                            li[ch] += v * col[ch];
                        }
                    }
                }
            }
            for &(h, age) in &hits {
                let d = dmath::hypot(q[0] - h.at[0], q[1] - h.at[1]);
                if d > 2.0 {
                    continue;
                }
                if age < 0.15 && d < 1.0 {
                    let v = steps(c, j, (1.0 - d) / 0.5) * (1.0 - age / 0.15);
                    for ch in 0..3 {
                        li[ch] += v * glo[ch];
                    }
                }
                if age < 0.45 {
                    let r = 0.35 + 3.2 * age;
                    let band = 1.0 - (d - r).abs() / 0.1;
                    if band > 0.0 {
                        let v = steps(c, j, band) * (1.0 - age / 0.45) * 0.9;
                        for ch in 0..3 {
                            li[ch] += v * trail[ch];
                        }
                    }
                }
                if d < 0.5 {
                    let m = 1.0 - 0.45 * steps(c, j, (0.5 - d) / 0.25) * (1.0 - age / SCORCH);
                    for ch in li.iter_mut() {
                        *ch *= m;
                    }
                }
            }
        }
    }

    /// Over the ring: the horn's call for each lane, each rider with its streak, and each hit's burst.
    pub(super) fn over(&self, f: &FrameCtx<'_>, k: usize, arr: &mut Img<f32>, depth: &Img<f32>) {
        let t = f.t;
        let pl = rc(self.theme);
        let me = f.fs[k].p;
        for l in &self.lanes {
            let age = t - l.t;
            if (0.0..CALL).contains(&age) {
                call(arr, depth, f.cam, me, age / CALL, &pl);
            }
            if age >= 0.0 && t < l.t_go + l.secs {
                lane(arr, depth, f.cam, l, t, &pl);
            }
        }
        // the riders, the farthest first
        let mut riders: Vec<(&Lane, f64)> = self
            .lanes
            .iter()
            .filter(|l| {
                let s = l.s(t);
                s > -OVER / l.secs && s < 1.0 + OVER / l.secs
            })
            .map(|l| (l, vfx::at(f.cam, l.at(l.s(t))[0], l.at(l.s(t))[1], 0.0).z))
            .collect();
        riders.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (l, _) in riders {
            let s = l.s(t);
            let a = ramp((s + OVER / l.secs) * l.secs / OVER) * ramp((1.0 + OVER / l.secs - s) * l.secs / OVER);
            let p = l.at(s);
            let u = l.u();
            // the streak behind it
            let back = (s.max(0.0) * l.len()).min(1.6) + 0.1;
            let q = [p[0] - u[0] * back, p[1] - u[1] * back];
            let (sp, sq) = (vfx::at(f.cam, p[0], p[1], 0.32), vfx::at(f.cam, q[0], q[1], 0.32));
            let z = sp.z.min(sq.z) + 0.05;
            beam(arr, depth, sq.s, sp.s, z, 0.24 * sp.ppu, pl.trail, 0.32 * a);
            let mid = (0.5 * (sq.s.0 + sp.s.0), 0.5 * (sq.s.1 + sp.s.1));
            beam(arr, depth, mid, sp.s, z - 0.01, 2.5, pl.fire[2], 0.5 * a);
            // embers shed behind it
            let seed = (l.t * 1000.0) as u64 + l.i as u64;
            for e in 0..8u64 {
                let off = 0.15 + 0.9 * vfx::rnd(seed, e);
                let up = 0.15 + 0.7 * vfx::rnd(seed, e + 20) + 0.6 * vfx::rnd(seed, e + 40) * off;
                let side = (vfx::rnd(seed, e + 60) - 0.5) * 0.5;
                let b = [p[0] - u[0] * off - u[1] * side, p[1] - u[1] * off + u[0] * side];
                let at = vfx::at(f.cam, b[0], b[1], up);
                vfx::pix(arr, depth, at.s, at.z, pl.fire[2 - (e % 2) as usize], 0.9 * a);
            }
            let c = vfx::at(f.cam, p[0], p[1], 0.75);
            glow(arr, depth, c.s, 0.95 * c.ppu, c.z, pl.glow, 0.38 * a);
            rider(arr, depth, f.cam, p, u, t, a * pl.solid, &pl, l.i as f64);
            if self.theme == 3 && !(f.f / 2 + l.i).is_multiple_of(3) {
                // lightning from the spear's point to the floor
                let tip = rider_point(f.cam, p, u, 3.6, 2.95);
                let fl = vfx::at(f.cam, p[0] + u[0] * 1.0, p[1] + u[1] * 1.0, 0.0);
                let pts = vfx::bolt_path(tip.0, fl.s, seed + f.f as u64, 0.35, 4);
                vfx::bolt(arr, depth, &pts, fl.z - 0.4, 1.0, pl.trail, 1.2 * a);
            }
        }
        for h in &self.hits {
            let age = t - h.t;
            if (0.0..BURST).contains(&age) {
                burst(arr, depth, f.cam, h, age / BURST, &pl, self.theme);
            }
        }
    }
}

/// A lit lane ahead of its rider: a bright line on the floor, and arrows running along it the way the rider will
/// come.
fn lane(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, l: &Lane, t: f64, pl: &Rc) {
    let (u, len) = (l.u(), l.len());
    let n = [-u[1], u[0]];
    let lv = ramp((t - l.t) / 0.12);
    let pulse = 0.75 + 0.25 * dmath::sin(TAU * 4.0 * (t - l.t));
    let from = (l.s(t).max(0.0) * len).min(len);
    let pt = |a: f64, c: f64| {
        let q = [l.p0[0] + u[0] * a + n[0] * c, l.p0[1] + u[1] * a + n[1] * c];
        vfx::at(cam, q[0], q[1], 0.02)
    };
    // the line, in pieces so a ball in front hides the right part
    let pieces = 12;
    for j in 0..pieces {
        let (a0, a1) = (
            from + (len - from) * j as f64 / pieces as f64,
            from + (len - from) * (j + 1) as f64 / pieces as f64,
        );
        let (p0, p1) = (pt(a0, 0.0), pt(a1, 0.0));
        let z = p0.z.min(p1.z) - 0.02;
        beam(arr, depth, p0.s, p1.s, z, 3.0, pl.glow, 0.35 * pulse * lv);
        vfx::seg(arr, depth, p0.s, p1.s, z, 1.0, pl.fire[2], 0.7 * pulse * lv);
    }
    // the arrows: apex ahead, arms back
    let gap = 0.62;
    let mut a = (3.2 * (t - l.t)).rem_euclid(gap);
    while a < len {
        if a > from + 0.35 && a > 0.3 {
            let fade = ramp((len - a) / 0.5) * ramp(a / 0.5);
            let apex = pt(a, 0.0);
            let arms = [pt(a - 0.32, -0.36), pt(a - 0.32, 0.36)];
            let z = arms.iter().fold(apex.z, |m, q| m.min(q.z)) - 0.02;
            for arm in &arms {
                beam(arr, depth, arm.s, apex.s, z, 5.0, pl.glow, 0.3 * lv * fade);
            }
            // a dark edge under each arrow, so it reads on a floor of its own colour
            for arm in &arms {
                vfx::seg(arr, depth, arm.s, apex.s, z, 5.0, pl.dark, 0.55 * lv * fade);
            }
            for arm in &arms {
                vfx::seg(arr, depth, arm.s, apex.s, z, 3.0, pl.fire[1], 0.95 * lv * fade);
            }
            for arm in &arms {
                vfx::seg(arr, depth, arm.s, apex.s, z, 1.0, pl.fire[2], 0.95 * lv * fade);
            }
        }
        a += gap;
    }
}

/// The horn's call: a ring of the theme's colour out from the horn as a lane lights.
fn call(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, me: W2, u: f64, pl: &Rc) {
    let c = vfx::at(cam, me[0], me[1], 0.5);
    let r = (0.55 + 0.9 * u) * c.ppu;
    let k = (1.0 - u) * (1.0 - u);
    let n = 28;
    for j in 0..n {
        let (a0, a1) = (TAU * j as f64 / n as f64, TAU * (j + 1) as f64 / n as f64);
        let p0 = (c.s.0 + dmath::cos(a0) * r, c.s.1 + dmath::sin(a0) * r * 0.55);
        let p1 = (c.s.0 + dmath::cos(a1) * r, c.s.1 + dmath::sin(a1) * r * 0.55);
        // the half in front of the horn shows over it, the half behind it hides
        let z = if dmath::sin(a0) > 0.0 { c.z - 0.6 } else { c.z + 0.6 };
        beam(arr, depth, p0, p1, z, 3.5, pl.glow, 1.3 * k);
        beam(arr, depth, p0, p1, z - 0.01, 1.5, pl.hi, 0.9 * k);
    }
    glow(arr, depth, c.s, 0.6 * c.ppu, c.z - 0.6, pl.glow, 0.5 * k);
}

/// A trample: a burst of light, sparks flung on along the rider's way.
fn burst(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, h: &Hit, u: f64, pl: &Rc, theme: usize) {
    let c = vfx::at(cam, h.at[0], h.at[1], 0.5);
    let k = 1.0 - u;
    star(arr, depth, c.s, 16.0 * k + 3.0, c.z - 0.6, pl.hi, k);
    glow(
        arr,
        depth,
        c.s,
        0.8 * c.ppu * (0.6 + 0.6 * u),
        c.z - 0.6,
        pl.glow,
        0.7 * k,
    );
    let seed = (h.t * 1000.0) as u64;
    let age = u * BURST;
    for i in 0..14u64 {
        let a = dmath::atan2(h.u[1], h.u[0]) + (vfx::rnd(seed, i) - 0.5) * 2.2;
        let sp = 1.6 + 2.6 * vfx::rnd(seed, i + 30);
        let vy = 0.6 + 1.8 * vfx::rnd(seed, i + 60);
        let pos = |x: f64| {
            vfx::at(
                cam,
                h.at[0] + dmath::cos(a) * sp * x,
                h.at[1] + dmath::sin(a) * sp * x,
                (0.5 + vy * x - 4.0 * x * x).max(0.02),
            )
        };
        let (p0, p1) = (pos((age - 0.05).max(0.0)), pos(age));
        let col = pl.fire[(i % 3) as usize];
        vfx::streak(arr, depth, p0.s, p1.s, p1.z - 0.3, col, 1.3 * k);
    }
    if theme == 3 && u < 0.5 {
        // the storm's strike from above
        let top = (c.s.0 + 6.0, c.s.1 - 4.0 * c.ppu);
        let pts = vfx::bolt_path(top, c.s, seed, 0.3, 5);
        vfx::bolt(arr, depth, &pts, c.z - 0.6, 2.0, WHITE, 1.4 * (1.0 - 2.0 * u));
    }
}

/// How the rider's local units (x forward, y up; the sketch page's) go onto the screen for a rider at `p` going
/// `u`: its feet's point, units a local unit, which way it faces on the screen (+1 right), how far it tips.
fn frame(cam: &Cam, p: W2, u: W2) -> (vfx::At, f64, f64, f64) {
    let a = vfx::at(cam, p[0], p[1], 0.0);
    let b = vfx::at(cam, p[0] + u[0] * 0.5, p[1] + u[1] * 0.5, 0.0);
    let (dx, dy) = (b.s.0 - a.s.0, b.s.1 - a.s.1);
    let fx = if dx >= 0.0 { 1.0 } else { -1.0 };
    let rot = fx * dmath::atan2(dy, dx.abs() + 1e-6).clamp(-0.42, 0.42);
    (a, a.ppu * LOCAL, fx, rot)
}

/// One point of the rider on the screen, and how deep.
fn rider_point(cam: &Cam, p: W2, u: W2, lx: f64, ly: f64) -> (P2, f64) {
    let (a, un, fx, rot) = frame(cam, p, u);
    let (x, y) = (fx * un * lx, -un * ly);
    let (cr, sr) = (dmath::cos(rot), dmath::sin(rot));
    ((a.s.0 + x * cr - y * sr, a.s.1 + x * sr + y * cr), a.z)
}

/// The rider: a burning winged horse at the gallop, and the Valkyrie on its back with her spear.
fn rider(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, p: W2, u: W2, t: f64, a: f64, pl: &Rc, sd: f64) {
    if a <= 0.0 {
        return;
    }
    let (at, un, fx, rot) = frame(cam, p, u);
    if un <= 0.0 {
        return;
    }
    let (cr, sr) = (dmath::cos(rot), dmath::sin(rot));
    let m = |q: (f64, f64)| -> P2 {
        let (x, y) = (fx * un * q.0, -un * q.1);
        (at.s.0 + x * cr - y * sr, at.s.1 + x * sr + y * cr)
    };
    let z = at.z - 0.35;
    let poly = |arr: &mut Img<f32>, pts: &[(f64, f64)], col: V3, al: f64| {
        let sp: Vec<P2> = pts.iter().map(|&q| m(q)).collect();
        vfx::poly(arr, depth, &sp, z, col, a * al);
    };
    let line = |arr: &mut Img<f32>, pts: &[(f64, f64)], col: V3, w: f64, al: f64| {
        for wd in pts.windows(2) {
            vfx::seg(arr, depth, m(wd[0]), m(wd[1]), z, (w * un).max(1.0), col, a * al);
        }
    };
    let oval = |c: (f64, f64), rx: f64, ry: f64| -> Vec<(f64, f64)> {
        (0..16)
            .map(|j| {
                let th = TAU * j as f64 / 16.0;
                (c.0 + rx * dmath::cos(th), c.1 + ry * dmath::sin(th))
            })
            .collect()
    };
    let tongue = |arr: &mut Img<f32>, b: (f64, f64), tip: (f64, f64), w: f64, col: V3, al: f64| {
        let n = (-(tip.1 - b.1), tip.0 - b.0);
        let l = dmath::hypot(n.0, n.1).max(1e-6);
        let pts = [
            (b.0 + n.0 / l * w, b.1 + n.1 / l * w),
            tip,
            (b.0 - n.0 / l * w, b.1 - n.1 / l * w),
        ];
        let sp: Vec<P2> = pts.iter().map(|&q| m(q)).collect();
        vfx::poly(arr, depth, &sp, z, col, a * al);
    };
    let ph = t * 26.0 + sd * 2.1;
    let fl = |i: f64| 1.0 + 0.25 * dmath::sin(t * 17.0 + i * 2.3 + sd);
    let leg = |arr: &mut Img<f32>, hx: f64, a1: f64, b: f64, col: V3, w: f64| {
        let (kx, ky) = (hx + dmath::sin(a1) * 0.8, 1.75 - dmath::cos(a1) * 0.8);
        let (fx2, fy) = (kx + dmath::sin(a1 + b) * 0.78, ky - dmath::cos(a1 + b) * 0.78);
        line(arr, &[(hx, 1.8), (kx, ky), (fx2, fy)], col, w, 1.0);
    };
    let legs = |arr: &mut Img<f32>, near: bool| {
        let (col, w, o2) = if near {
            (pl.body, 0.26, 0.0)
        } else {
            (pl.dark, 0.22, 0.7)
        };
        let (fa, ba) = (0.6 * dmath::sin(ph + o2), 0.55 * dmath::sin(ph + 2.4 + o2));
        leg(arr, 0.95, fa + 0.1, -0.9 * dmath::cos(ph + o2).max(0.0), col, w);
        leg(
            arr,
            -0.85,
            ba - 0.1,
            0.8 * (-dmath::cos(ph + 2.4 + o2)).max(0.0),
            col,
            w,
        );
    };
    let wf = dmath::sin(ph * 0.45);
    let wing = |arr: &mut Img<f32>, dx: f64, al: f64| {
        let pts = [
            (0.45 + dx, 2.5),
            (-0.2 + dx, 4.2 + 0.6 * wf),
            (-1.3 + dx, 4.9 + 0.9 * wf),
            (-1.05 + dx, 4.1 + 0.5 * wf),
            (-1.75 + dx, 3.75 + 0.35 * wf),
            (-0.7 + dx, 2.6),
        ];
        poly(arr, &pts, pl.wing, al);
        line(
            arr,
            &[(0.1 + dx, 2.7), (-0.9 + dx, 4.3 + 0.7 * wf)],
            pl.dark,
            0.06,
            0.5 * al,
        );
        line(
            arr,
            &[(-0.2 + dx, 2.65), (-1.3 + dx, 3.8 + 0.4 * wf)],
            pl.dark,
            0.06,
            0.5 * al,
        );
    };
    // the tail of fire, the far legs, the far wing
    for (i, &col) in pl.fire.iter().enumerate() {
        let i = i as f64;
        let tip = (
            -2.5 - 0.25 * dmath::sin(t * 9.0 + sd) + i * 0.35,
            2.55 + 0.25 * dmath::sin(t * 11.0 + sd) - i * 0.1,
        );
        tongue(arr, (-1.25, 2.2), tip, 0.34 - i * 0.09, col, 1.0);
    }
    legs(arr, false);
    wing(arr, 0.35, 0.55);
    // the body, neck and head, with a dark line round them
    let neck = [(0.85, 2.4), (1.05, 1.8), (1.95, 2.85), (1.65, 3.3)];
    let body = oval((0.0, 2.05), 1.35, 0.6);
    let head = [(1.65, 3.3), (1.95, 3.32), (2.65, 2.78), (2.52, 2.56), (1.85, 2.72)];
    for sh in [&neck[..], &body[..], &head[..]] {
        let sp: Vec<P2> = sh.iter().map(|&q| m(q)).collect();
        vfx::outline(arr, depth, &sp, z, (0.16 * un).max(1.5), pl.dark, a);
    }
    poly(arr, &neck, pl.body, 1.0);
    poly(arr, &body, pl.body, 1.0);
    poly(arr, &oval((0.1, 1.85), 0.95, 0.24), pl.hi, 0.55);
    poly(arr, &head, pl.body, 1.0);
    poly(arr, &[(1.72, 3.25), (1.78, 3.62), (1.95, 3.3)], pl.body, 1.0);
    poly(arr, &oval((2.05, 3.05), 0.08, 0.08), pl.dark, 1.0);
    // the mane of fire
    for (i, q) in [(0.95, 2.55), (1.2, 2.85), (1.45, 3.1), (1.7, 3.35)]
        .into_iter()
        .enumerate()
    {
        let g = fl(i as f64);
        tongue(arr, q, (q.0 - 0.55 * g, q.1 + 0.45 * g), 0.16, pl.fire[1], 1.0);
        tongue(arr, q, (q.0 - 0.3 * g, q.1 + 0.25 * g), 0.08, pl.fire[2], 1.0);
    }
    legs(arr, true);
    wing(arr, -0.25, 1.0);
    // the Valkyrie: a cape of fire, her body, head, winged helmet, spear
    let cape = (
        -1.2 - 0.2 * dmath::sin(t * 10.0 + sd),
        3.1 + 0.2 * dmath::sin(t * 13.0 + sd),
    );
    tongue(arr, (0.0, 3.45), cape, 0.28, pl.fire[1], 0.9);
    let torso = [(-0.3, 2.55), (0.25, 2.55), (0.38, 3.55), (-0.05, 3.62)];
    let thigh = [(-0.25, 2.55), (0.45, 2.45), (0.55, 2.1), (-0.1, 2.2)];
    let head = oval((0.22, 3.95), 0.28, 0.28);
    let wing_l = [(0.02, 4.12), (-0.55, 4.62), (-0.38, 4.25), (-0.6, 4.1), (-0.1, 3.98)];
    let helm = [(-0.02, 4.0), (0.45, 4.05), (0.5, 4.22), (0.05, 4.25)];
    for sh in [&torso[..], &thigh[..], &head[..], &wing_l[..], &helm[..]] {
        let sp: Vec<P2> = sh.iter().map(|&q| m(q)).collect();
        vfx::outline(arr, depth, &sp, z, (0.14 * un).max(1.5), pl.dark, a);
    }
    poly(arr, &torso, pl.rider, 1.0);
    poly(arr, &thigh, pl.rider, 1.0);
    poly(arr, &head, pl.rider, 1.0);
    poly(arr, &wing_l, pl.hi, 1.0);
    poly(arr, &helm, pl.hi, 0.9);
    line(arr, &[(-1.1, 3.4), (3.0, 2.98)], pl.shaft, 0.13, 1.0);
    poly(arr, &[(2.95, 3.12), (3.65, 2.92), (2.95, 2.84)], pl.head, 1.0);
    line(arr, &[(0.2, 3.35), (0.95, 3.15)], pl.rider, 0.17, 1.0);
    // a glint on the spear's point
    let (tip, tz) = rider_point(cam, p, u, 3.4, 2.98);
    let tw = 0.5 + 0.5 * dmath::sin(t * 23.0 + sd * 1.7);
    star(arr, depth, tip, 2.0 + 3.0 * tw, tz - 0.4, pl.head, 0.6 * a * tw);
}
