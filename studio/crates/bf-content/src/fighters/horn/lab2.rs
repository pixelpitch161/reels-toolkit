//! FRENCH HORN's rework, round 2, in the picture: the six standard attacks of `bf_sim::brain::horn2`, each drawn
//! as it would look in the app. It goes with the workbench once the pick is built.

#![allow(
    clippy::needless_range_loop,
    clippy::collapsible_if,
    clippy::manual_is_multiple_of,
    clippy::too_many_arguments
)]

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold::floor;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{self, A, R_BALL as R};

use super::vfx::{self, At, Band, Field, Flame, P2, Scorch, dirw, rnd};
use super::{BRASS, BRASS_DK, HornLook};

type W2 = [f64; 2];

const INK: V3 = [26.0, 18.0, 22.0];
const WHITE: V3 = [255.0, 255.0, 255.0];
const RED: V3 = [255.0, 78.0, 60.0];
const VOLT: V3 = [136.0, 176.0, 255.0];
const STEEL: V3 = [208.0, 216.0, 232.0];
const STEEL_DK: V3 = [112.0, 122.0, 152.0];
const SMOKE_DK: V3 = [44.0, 36.0, 44.0];
const SMOKE_LT: V3 = [104.0, 92.0, 98.0];
/// Thin smoke off a flame: warm and pale enough that it never reads as a stain on the floor.
const FUME_DK: V3 = [96.0, 74.0, 84.0];
const FUME_LT: V3 = [176.0, 152.0, 160.0];

// the flamethrower (the engine's numbers)
const PUFF_SPEED: f64 = 8.6;
const PUFF_LIFE: f64 = 0.52;
const PUFF_DRAG: f64 = 1.5;

fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

fn seed_of(e: &Event, n: u64) -> u64 {
    ((e.t * 1000.0).round() as u64).wrapping_mul(977).wrapping_add(n)
}

fn sub(a: W2, b: W2) -> W2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn len(a: W2) -> f64 {
    dmath::hypot(a[0], a[1])
}

fn unit(a: W2) -> W2 {
    let n = len(a);
    if n < 1e-9 { [1.0, 0.0] } else { [a[0] / n, a[1] / n] }
}

fn lerp(a: W2, b: W2, s: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]
}

fn inside(q: W2) -> W2 {
    [q[0].clamp(-A, A), q[1].clamp(-A, A)]
}

fn add(a: W2, u: W2, s: f64) -> W2 {
    [a[0] + u[0] * s, a[1] + u[1] * s]
}

fn perp(u: W2) -> W2 {
    [-u[1], u[0]]
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// One sample of the flamethrower: when, the ball, where the bell points, the ball's speed, burning or not.
#[path = "lab3.rs"]
mod lab3;

#[derive(Clone, Copy)]
struct Jet {
    t: f64,
    o: W2,
    th: f64,
    v: W2,
    on: bool,
    /// A special's hold on the jet: its reach and width as multiples, and 1 for the blue flame.
    rk: f64,
    wide: f64,
    blue: bool,
}

/// A blob of the fire: where, how high, how wide, how hot, how far through its life, and its seed.
#[derive(Clone, Copy)]
struct Puff {
    p: W2,
    y: f64,
    rad: f64,
    heat: f64,
    s: f64,
    seed: u64,
    blue: bool,
}

fn jets(p: &PictureCtx, k: usize, t: f64, back: f64) -> Vec<Jet> {
    recent(p, k, t, back)
        .filter(|e| e.kind == "fx_fl")
        .map(|e| Jet {
            t: e.t,
            o: [e.f(3), e.f(4)],
            th: e.f(5),
            v: [e.f(6), e.f(7)],
            on: e.i(8) == 1,
            rk: if e.f(9) > 0.0 { e.f(9) } else { 1.0 },
            wide: if e.f(10) > 0.0 { e.f(10) } else { 1.0 },
            blue: e.i(11) == 1,
        })
        .collect()
}

/// The fire of the flamethrower at `t`: every blob still burning, and the smoke the burnt-out ones leave.
fn jet_puffs(js: &[Jet], t: f64) -> (Vec<Puff>, Vec<Puff>) {
    const M: u64 = 7;
    let (mut fire, mut smoke) = (Vec::new(), Vec::new());
    let lim = A - 0.06;
    for j in js.iter().filter(|j| j.on) {
        for m in 0..M {
            let seed = ((j.t * 1000.0).round() as u64) * 31 + m;
            let age = t - (j.t + m as f64 / (30.0 * M as f64));
            if age < 0.0 {
                continue;
            }
            let life = PUFF_LIFE * (0.82 + 0.42 * rnd(seed, 1));
            let ang = j.th + (rnd(seed, 2) - 0.5) * 0.3 * if j.blue { 0.3 } else { 1.0 };
            let u = dirw(ang);
            let spd = PUFF_SPEED * j.rk * (0.8 + 0.4 * rnd(seed, 3));
            let reach = |a: f64| spd * (1.0 - dmath::exp(-PUFF_DRAG * a)) / PUFF_DRAG;
            let s = age / life;
            // the stream snakes: each moment's fire leaves a little to one side, and keeps that as it flies
            let snake = (vfx::noise3(j.t * 5.5, 0.0, 0.0) - 0.5) * 0.9 * j.wide * s.min(1.0) * s.min(1.0);
            let wob = dmath::sin(age * 14.0 + rnd(seed, 4) * TAU) * 0.12 * s.min(1.0) + snake;
            let d = R + 0.04 + reach(age.min(life * 1.6));
            let mut q = add(add(add(j.o, u, d), perp(u), wob), j.v, 0.35 * age.min(life));
            // fire that meets a rope runs up it
            let mut up = 0.0;
            for c in &mut q {
                if c.abs() > lim {
                    up += (c.abs() - lim) * 0.8;
                    *c = lim * c.signum();
                }
            }
            if s < 1.0 {
                fire.push(Puff {
                    p: q,
                    y: 0.6 + (rnd(seed, 5) - 0.5) * 0.12 + 1.3 * age * age + up,
                    rad: (0.07 + 0.98 * age) * j.wide,
                    heat: dmath::pow(1.0 - s, 1.15) * if j.blue { 1.25 } else { 0.92 },
                    s,
                    seed,
                    blue: j.blue,
                });
            }
            // what is left of it rises as smoke
            let sa = age - life * 0.8;
            if m % 3 == 0 && sa > 0.0 && sa < 0.55 {
                let ss_ = sa / 0.55;
                smoke.push(Puff {
                    p: add(q, u, 0.25 * sa),
                    y: 0.75 + 1.3 * life * life + up + 2.4 * sa,
                    rad: 0.24 + 0.3 * ss_,
                    heat: if j.blue {
                        0.0
                    } else {
                        0.62 * (1.0 - ss_) * ss(0.0, 0.2, ss_)
                    },
                    s: ss_,
                    seed,
                    blue: j.blue,
                });
            }
        }
    }
    (fire, smoke)
}

/// Light in a soft disc.
fn glow(arr: &mut Img<f32>, depth: &Img<f32>, c: P2, r: f64, z: f64, col: V3, k: f64) {
    let ri = r.ceil() as i64 + 1;
    for dy in -ri..=ri {
        for dx in -ri..=ri {
            let (x, y) = ((c.0 + dx as f64).floor() + 0.5, (c.1 + dy as f64).floor() + 0.5);
            let d = dmath::hypot(x - c.0, y - c.1) / r;
            if d < 1.0 {
                vfx::dot(arr, depth, (x, y), z, col, k * (1.0 - d) * (1.0 - d));
            }
        }
    }
}

/// The bell as a nozzle on the ball: a flared brass horn pointing along `th`, its mouth `hot` (0 cold to 1 white).
/// Returns where its mouth is.
#[allow(clippy::too_many_arguments)]
fn nozzle(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, o: W2, th: f64, y: f64, hot: f64, big: f64) -> At {
    let u = dirw(th);
    let n = 8;
    // the flare: a thin pipe that opens out
    let prof = |s: f64| (0.065 + 0.245 * s * s * s) * big;
    let len = 0.52 * big;
    let ax = |s: f64| add(o, u, R * 0.8 + len * s);
    let base = vfx::at(cam, ax(0.0)[0], ax(0.0)[1], y);
    let tip = vfx::at(cam, ax(1.0)[0], ax(1.0)[1], y);
    let z = base.z.min(tip.z) - 0.05;
    // its outline on the screen: the widest it looks from here, sideways or upward
    let side = |s: f64, sign: f64| -> P2 {
        let c = ax(s);
        let w = prof(s);
        let a = vfx::at(cam, c[0], c[1], y);
        let ph = vfx::at(cam, c[0] + perp(u)[0] * w, c[1] + perp(u)[1] * w, y);
        let up = vfx::at(cam, c[0], c[1], y + w);
        let (hx, hy) = (ph.s.0 - a.s.0, ph.s.1 - a.s.1);
        let (vx, vy) = (up.s.0 - a.s.0, up.s.1 - a.s.1);
        // the screen normal of the axis
        let (dx, dy) = (tip.s.0 - base.s.0, tip.s.1 - base.s.1);
        let dl = dmath::hypot(dx, dy).max(1e-6);
        let (nx, ny) = (-dy / dl, dx / dl);
        let ext = dmath::hypot(hx * nx + hy * ny, vx * nx + vy * ny).max(1.0);
        (a.s.0 + nx * ext * sign, a.s.1 + ny * ext * sign)
    };
    let mut shape: Vec<P2> = (0..=n).map(|j| side(j as f64 / n as f64, 1.0)).collect();
    shape.extend((0..=n).rev().map(|j| side(j as f64 / n as f64, -1.0)));
    // the mouth: a ring seen at an angle
    let c = ax(1.0);
    let w = prof(1.0);
    let ph = vfx::at(cam, c[0] + perp(u)[0] * w, c[1] + perp(u)[1] * w, y);
    let up = vfx::at(cam, c[0], c[1], y + w);
    let rim = |k: f64| -> Vec<P2> {
        (0..20)
            .map(|j| {
                let a = j as f64 / 20.0 * TAU;
                (
                    tip.s.0 + ((ph.s.0 - tip.s.0) * dmath::cos(a) + (up.s.0 - tip.s.0) * dmath::sin(a)) * k,
                    tip.s.1 + ((ph.s.1 - tip.s.1) * dmath::cos(a) + (up.s.1 - tip.s.1) * dmath::sin(a)) * k,
                )
            })
            .collect()
    };
    let open = tip.z < base.z - 0.02;
    let mouth = if hot > 0.66 {
        [255.0, 250.0, 220.0]
    } else if hot > 0.33 {
        [255.0, 170.0, 40.0]
    } else if hot > 0.05 {
        [196.0, 52.0, 18.0]
    } else {
        [48.0, 22.0, 20.0]
    };
    let draw_mouth = |arr: &mut Img<f32>| {
        let r = rim(1.0);
        vfx::poly(arr, depth, &r, z - 0.01, BRASS, 1.0);
        vfx::outline(arr, depth, &r, z - 0.01, 1.0, INK, 1.0);
        vfx::poly(arr, depth, &rim(0.7), z - 0.02, mouth, 1.0);
    };
    if !open {
        // seen from behind: the mouth is the far end, so it goes first
        draw_mouth(arr);
    }
    vfx::poly(arr, depth, &shape, z, BRASS, 1.0);
    // the shaded underside and a light along the top
    let lower: Vec<P2> = (0..=n)
        .map(|j| side(j as f64 / n as f64, if base.s.0 <= tip.s.0 { 1.0 } else { -1.0 }))
        .chain((0..=n).rev().map(|j| {
            let s = j as f64 / n as f64;
            let a = vfx::at(cam, ax(s)[0], ax(s)[1], y);
            let e = side(s, if base.s.0 <= tip.s.0 { 1.0 } else { -1.0 });
            (a.s.0 + (e.0 - a.s.0) * 0.35, a.s.1 + (e.1 - a.s.1) * 0.35)
        }))
        .collect();
    vfx::poly(arr, depth, &lower, z - 0.005, BRASS_DK, 1.0);
    vfx::outline(arr, depth, &shape, z - 0.01, 1.0, INK, 1.0);
    if open {
        draw_mouth(arr);
    }
    tip
}

impl HornLook {
    /// Round 2 over the ring: fire and the rest, in the scene's own depth.
    pub(super) fn r2_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if !f.in_fight {
            return;
        }
        self.flamethrower(p, f, arr, depth);
        self.afterburner(p, f, arr, depth);
        self.saw(p, f, arr, depth);
        self.coil(p, f, arr, depth);
        self.twister(p, f, arr, depth);
        self.rockets(p, f, arr, depth);
    }

    /// RA1.
    fn flamethrower(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let o = 1 - k;
        let js = jets(p, k, t, 1.6);
        let mut burning = false;
        let mut breath: Option<f64> = None;
        let mut seen = false;
        for e in recent(p, k, t, 3.0) {
            match e.kind.as_str() {
                "flame_on" => {
                    burning = true;
                    breath = None;
                    seen = true;
                }
                "flame_off" => {
                    burning = false;
                    breath = Some(e.t);
                    seen = true;
                }
                _ => {}
            }
        }
        if !seen && js.is_empty() {
            return;
        }
        let me = f.fs[k].p;
        let th = js.last().map_or(0.0, |j| j.th);
        if let Some(j) = js.last() {
            if t - j.t < 0.08 {
                burning = j.on;
            }
        }
        let (fire, smoke) = jet_puffs(&js, t);
        let u = dirw(th);

        // ---- smoke behind the fire, and the air above it wavering
        let mut sm = Field::new();
        for q in &smoke {
            let a = vfx::at(cam, q.p[0], q.p[1], q.y);
            sm.splat(a.s, q.rad * a.ppu, q.heat, a.z);
        }
        let mut hz = Field::new();
        for q in fire.iter().filter(|q| q.s > 0.25 && q.seed % 3 == 0) {
            let a = vfx::at(cam, q.p[0], q.p[1], q.y + 0.55);
            hz.oval(a.s, q.rad * a.ppu * 1.5, q.rad * a.ppu * 2.4, 0.5, a.z);
        }
        vfx::haze(arr, &hz, t, 1.6);
        vfx::smoke(arr, depth, &sm, t, FUME_DK, FUME_LT, 0.4);

        // ---- the fire
        let mut fld = Field::new();
        let mut cold = Field::new();
        for q in &fire {
            let a = vfx::at(cam, q.p[0], q.p[1], q.y);
            if q.blue {
                cold.splat(a.s, (q.rad * a.ppu).max(2.2), q.heat, a.z);
            } else {
                fld.splat(a.s, q.rad * a.ppu, q.heat, a.z);
            }
        }
        let a0 = vfx::at(cam, me[0], me[1], 0.6);
        let a1 = vfx::at(cam, me[0] + u[0], me[1] + u[1], 0.6);
        let flow = ((a1.s.0 - a0.s.0) * 2.4, (a1.s.1 - a0.s.1) * 2.4 - 14.0);
        vfx::burn(arr, depth, &fld, t, &Flame::fire(flow));
        vfx::burn(
            arr,
            depth,
            &cold,
            t,
            &Flame {
                bands: &lab3::BLUE,
                cell: 5.0,
                rough: 0.3,
                halo: [70.0, 130.0, 255.0],
                ..Flame::fire((flow.0 * 2.0, flow.1 * 2.0))
            },
        );
        self.r3_over(p, f, arr, depth);

        // ---- embers: thrown out with the fire, then they float up and go out
        for j in js.iter().filter(|j| j.on) {
            for m in 0..3u64 {
                let seed = ((j.t * 1000.0).round() as u64) * 131 + m;
                let age = t - (j.t + rnd(seed, 0) / 30.0);
                let life = 0.45 + 0.7 * rnd(seed, 1);
                if age < 0.0 || age > life {
                    continue;
                }
                let ue = dirw(j.th + (rnd(seed, 2) - 0.5) * 0.75);
                let spd = 3.2 + 4.6 * rnd(seed, 3);
                let vy = 0.5 + 1.6 * rnd(seed, 4);
                let pos = |a: f64| -> At {
                    let d = R + spd * (1.0 - dmath::exp(-2.2 * a)) / 2.2;
                    let sway = dmath::sin(a * 9.0 + rnd(seed, 5) * TAU) * 0.12 * a;
                    let q = add(add(j.o, ue, d), perp(ue), sway);
                    vfx::at(cam, q[0].clamp(-A, A), q[1].clamp(-A, A), 0.6 + vy * a + 0.9 * a * a)
                };
                let (h, tl) = (pos(age), pos((age - 0.035).max(0.0)));
                let s = age / life;
                let col = if s < 0.3 {
                    [255.0, 244.0, 190.0]
                } else if s < 0.65 {
                    [255.0, 170.0, 50.0]
                } else {
                    [230.0, 76.0, 22.0]
                };
                let kk = if s > 0.8 { (1.0 - s) / 0.2 } else { 1.0 };
                vfx::streak(arr, depth, tl.s, h.s, h.z, col, 0.95 * kk);
            }
        }

        // ---- the enemy alight
        let mut lit = 0.0f64;
        let i0 = p.ev_t.partition_point(|&te| te < t - 0.5);
        let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
        for e in &p.rec.events[i0..i1] {
            if e.kind == "hit" && e.who() == Some(k) && matches!(super::how(e), "flame" | "burn") {
                lit = lit.max(1.0 - (t - e.t) / 0.5);
            }
        }
        if lit > 0.0 {
            let foe = f.fs[o].p;
            let mut ff = Field::new();
            let mut fs_ = Field::new();
            for j in 0..12u64 {
                let ph = dmath::fmod(t * (1.7 + 0.6 * rnd(j, 1)) + rnd(j, 2), 1.0);
                let an = rnd(j, 3) * TAU + t * 0.7;
                let rr = 0.2 + 0.34 * rnd(j, 4);
                let q = add(foe, dirw(an), rr);
                let a = vfx::at(cam, q[0], q[1], R * 1.1 + 0.25 + ph * 1.0);
                let front = vfx::at(cam, foe[0], foe[1], R).z - R * 0.9;
                ff.splat(
                    a.s,
                    (0.26 - 0.14 * ph) * a.ppu,
                    (1.0 - ph) * 0.95 * lit.min(1.0) * ss(0.0, 0.12, ph),
                    front,
                );
                if j % 3 == 0 {
                    let a2 = vfx::at(cam, q[0], q[1], R * 2.0 + 0.5 + ph * 1.1);
                    fs_.splat(a2.s, (0.22 + 0.2 * ph) * a2.ppu, 0.5 * (1.0 - ph) * lit, front);
                }
            }
            vfx::smoke(arr, depth, &fs_, t, FUME_DK, FUME_LT, 0.4);
            vfx::burn(arr, depth, &ff, t, &Flame::fire((0.0, -34.0)));
        }

        // ---- the bell: a nozzle that glows, and the breath it takes
        let hot = if burning {
            1.0
        } else if let Some(t0) = breath {
            0.2 + 0.35 * ss(0.0, 0.4, t - t0)
        } else {
            0.0
        };
        let swell = breath.map_or(0.0, |t0| ss(0.0, 0.3, t - t0) * (1.0 - ss(0.3, 0.43, t - t0)));
        let tip = nozzle(arr, depth, cam, me, th, 0.6, hot, 1.2 + 0.14 * swell);
        if burning {
            let fl = 0.8 + 0.2 * dmath::sin(t * 61.0);
            glow(arr, depth, tip.s, 9.0, tip.z - 0.07, [255.0, 214.0, 120.0], 0.9 * fl);
        } else if let Some(t0) = breath {
            // air drawn in to the bell, and a pilot light waiting
            let b = t - t0;
            for j in 0..16u64 {
                let ph = dmath::fmod(b * 3.4 + rnd(j, 1), 1.0);
                let an = th + (rnd(j, 2) - 0.5) * 1.5;
                let far = 0.45 + 1.5 * (1.0 - ph) * (1.0 - ph);
                let q0 = add(me, dirw(an), R + 0.3 + far);
                let q1 = add(me, dirw(an), R + 0.3 + (far - 0.22).max(0.0));
                let (s0, s1) = (vfx::at(cam, q0[0], q0[1], 0.62), vfx::at(cam, q1[0], q1[1], 0.62));
                vfx::streak(
                    arr,
                    depth,
                    s0.s,
                    s1.s,
                    s1.z,
                    [236.0, 240.0, 255.0],
                    0.34 * ss(0.0, 0.25, ph) * (1.0 - ss(0.36, 0.43, b)),
                );
            }
            let mut pf = Field::new();
            for j in 0..4u64 {
                let ph = dmath::fmod(t * 5.0 + j as f64 / 4.0, 1.0);
                let q = add(me, u, R * 0.86 + 0.42 + 0.22 * ph);
                let a = vfx::at(cam, q[0], q[1], 0.6 + 0.1 * ph);
                pf.splat(a.s, (0.11 - 0.05 * ph) * a.ppu, 1.2 * (1.0 - ph), a.z - 0.08);
            }
            vfx::burn(
                arr,
                depth,
                &pf,
                t,
                &Flame {
                    bands: &vfx::JET,
                    cell: 4.0,
                    rough: 0.3,
                    halo_k: 0.3,
                    ..Flame::fire((0.0, -20.0))
                },
            );
        }
    }

    /// RA2: the afterburner.
    fn afterburner(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let o = 1 - k;
        let me = f.fs[k].p;
        let foe = f.fs[o].p;
        let mut tell: Option<(f64, f64)> = None;
        let mut flying = false;
        let mut seen = false;
        for e in recent(p, k, t, 3.0) {
            match e.kind.as_str() {
                "burner" => {
                    tell = Some((e.t, e.f(3)));
                    flying = false;
                    seen = true;
                }
                "burner_go" => {
                    flying = true;
                    seen = true;
                }
                "burner_off" => {
                    flying = false;
                    tell = None;
                    seen = true;
                }
                _ => {}
            }
        }
        if !seen {
            return;
        }
        let js: Vec<(f64, W2, W2)> = recent(p, k, t, 0.6)
            .filter(|e| e.kind == "fx_jet")
            .map(|e| (e.t, [e.f(3), e.f(4)], [e.f(5), e.f(6)]))
            .collect();

        // ---- the line of fire it leaves
        let mut fld = Field::new();
        let mut sm = Field::new();
        let mut hz = Field::new();
        for e in recent(p, k, t, 2.6).filter(|e| e.kind == "patch") {
            let (age, keep) = (t - e.t, e.f(5));
            if age > keep {
                continue;
            }
            let left = 1.0 - age / keep;
            let strength = ss(0.0, 0.1, age) * (left / 0.22).min(1.0);
            let c = [e.f(3), e.f(4)];
            standing_fire(&mut fld, Some(&mut sm), cam, c, t, seed_of(e, 0), 1.55, strength, None);
            if seed_of(e, 0) % 3 == 0 {
                let a = vfx::at(cam, c[0], c[1], 1.0);
                hz.oval(a.s, 0.3 * a.ppu, 0.6 * a.ppu, 0.5 * strength, a.z);
            }
        }
        // ---- the exhaust: fire left behind in the air as the ball goes
        let mut jet = Field::new();
        for (te, pos, h) in &js {
            for m in 0..12u64 {
                let seed = ((te * 1000.0).round() as u64) * 53 + m;
                let age = t - (te + m as f64 / 360.0);
                let life = 0.27 * (0.8 + 0.5 * rnd(seed, 1));
                if age < 0.0 {
                    continue;
                }
                let back = dirw(dmath::atan2(-h[1], -h[0]) + (rnd(seed, 2) - 0.5) * 0.3);
                let d = R * 0.8 + 0.6 + 3.6 * (1.0 - dmath::exp(-3.0 * age.min(life))) / 3.0;
                let s = age / life;
                let q = inside(add(
                    add(*pos, back, d),
                    perp(back),
                    dmath::sin(age * 30.0 + rnd(seed, 3) * TAU) * 0.07 * s.min(1.0),
                ));
                if s < 1.0 {
                    let a = vfx::at(cam, q[0], q[1], 0.6 + (rnd(seed, 4) - 0.5) * 0.08 + 0.9 * age * age);
                    jet.splat(a.s, (0.1 + 0.8 * age) * a.ppu, dmath::pow(1.0 - s, 1.3) * 0.95, a.z);
                }
                let sa = age - life * 0.8;
                if m % 4 == 0 && sa > 0.0 && sa < 0.6 {
                    let u = sa / 0.6;
                    let a = vfx::at(cam, q[0], q[1], 0.7 + 1.3 * sa);
                    sm.splat(a.s, (0.2 + 0.34 * u) * a.ppu, 0.6 * (1.0 - u) * ss(0.0, 0.2, u), a.z);
                }
            }
        }
        let back_now = js.last().map(|(_, _, h)| [-h[0], -h[1]]);
        vfx::haze(arr, &hz, t, 1.4);
        vfx::smoke(arr, depth, &sm, t, SMOKE_DK, SMOKE_LT, 0.6);
        vfx::burn(arr, depth, &fld, t, &Flame::fire((0.0, -30.0)));
        let b = back_now.unwrap_or_else(|| unit(sub(me, foe)));
        let (a0, a1) = (
            vfx::at(cam, me[0], me[1], 0.6),
            vfx::at(cam, me[0] + b[0], me[1] + b[1], 0.6),
        );
        let flow = ((a1.s.0 - a0.s.0) * 3.0, (a1.s.1 - a0.s.1) * 3.0);
        vfx::burn(
            arr,
            depth,
            &jet,
            t,
            &Flame {
                bands: &vfx::JET,
                cell: 6.0,
                rough: 0.42,
                ..Flame::fire(flow)
            },
        );

        // ---- wind past the ball as it flies
        if let (true, Some(b)) = (flying, back_now) {
            for j in 0..10u64 {
                let ph = dmath::fmod(t * (3.0 + rnd(j, 1)) + rnd(j, 2), 1.0);
                let side = (rnd(j, 3) - 0.5) * 1.5;
                let q0 = add(add(me, b, -0.4 + 2.2 * ph), perp(b), side);
                let q1 = add(q0, b, 0.5);
                let (s0, s1) = (
                    vfx::at(cam, q0[0], q0[1], 0.5 + rnd(j, 4) * 0.5),
                    vfx::at(cam, q1[0], q1[1], 0.5 + rnd(j, 4) * 0.5),
                );
                vfx::streak(arr, depth, s1.s, s0.s, s0.z, [238.0, 240.0, 255.0], 0.3 * (1.0 - ph));
            }
        }
        // ---- what it rams
        let i0 = p.ev_t.partition_point(|&te| te < t - 0.5);
        let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
        for e in &p.rec.events[i0..i1] {
            if e.kind == "hit" && e.who() == Some(k) && super::how(e) == "ram" {
                let c = [e.f(5), e.f(6)];
                let age = t - e.t;
                spray(
                    arr,
                    depth,
                    cam,
                    c,
                    0.6,
                    age,
                    seed_of(e, 3),
                    26,
                    7.0,
                    None,
                    SPARK_HOT,
                    0.5,
                );
                if age < 0.1 {
                    let a = vfx::at(cam, c[0], c[1], 0.6);
                    glow(
                        arr,
                        depth,
                        a.s,
                        26.0 * (0.5 + age / 0.1),
                        a.z - 0.7,
                        [255.0, 240.0, 200.0],
                        1.6 * (1.0 - age / 0.1),
                    );
                }
            }
        }
        // ---- the bell: it swings round to the back and lights
        let (th, hot, big) = match (flying, back_now, tell) {
            (true, Some(b), _) => (dmath::atan2(b[1], b[0]), 1.0, 1.3),
            (_, _, Some((t0, d))) if t - t0 < d + 0.05 => {
                let u = ((t - t0) / d).clamp(0.0, 1.0);
                let to_foe = dmath::atan2(foe[1] - me[1], foe[0] - me[0]);
                (to_foe + PI * ss(0.0, 0.75, u), 0.25 + 0.6 * u, 1.15 + 0.15 * u)
            }
            _ => (dmath::atan2(me[1] - foe[1], me[0] - foe[0]), 0.12, 1.15),
        };
        let tip = nozzle(arr, depth, cam, me, th, 0.6, hot, big);
        if flying {
            glow(arr, depth, tip.s, 10.0, tip.z - 0.07, [190.0, 226.0, 255.0], 0.9);
        } else if let Some((t0, d)) = tell.filter(|(t0, d)| t - t0 < *d) {
            // it coughs fire before it catches
            let u = (t - t0) / d;
            let mut pf = Field::new();
            let bdir = dirw(th);
            for j in 0..5u64 {
                let ph = dmath::fmod(t * 9.0 + j as f64 / 5.0, 1.0);
                let q = add(me, bdir, R * 0.8 + 0.62 + (0.15 + 0.5 * u) * ph);
                let a = vfx::at(cam, q[0], q[1], 0.6 + 0.08 * ph);
                pf.splat(
                    a.s,
                    (0.13 - 0.05 * ph) * a.ppu,
                    (0.8 + 0.6 * u) * (1.0 - ph),
                    a.z - 0.08,
                );
            }
            vfx::burn(
                arr,
                depth,
                &pf,
                t,
                &Flame {
                    bands: &vfx::JET,
                    cell: 4.0,
                    rough: 0.35,
                    ..Flame::fire((0.0, -10.0))
                },
            );
            spray(
                arr,
                depth,
                cam,
                add(me, bdir, R + 0.5),
                0.6,
                dmath::fmod(t - t0, 0.14),
                (t0 * 100.0) as u64 + ((t - t0) / 0.14) as u64,
                5,
                3.0,
                Some((th, 0.6)),
                SPARK_HOT,
                0.3,
            );
        }
    }

    /// RA6: the valve rockets.
    #[allow(clippy::too_many_lines)]
    fn rockets(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let o = 1 - k;
        let me = f.fs[k].p;
        let foe = f.fs[o].p;
        // id -> launch time, place, heading, which valve
        let mut launched: Vec<(i64, f64, W2, f64, i64)> = Vec::new();
        let mut boomed: Vec<(i64, f64, W2, i64)> = Vec::new();
        let mut reload: Option<(f64, f64)> = None;
        for e in recent(p, k, t, 4.0) {
            match e.kind.as_str() {
                "rocket" => launched.push((e.i(3), e.t, [e.f(4), e.f(5)], e.f(6), e.i(7))),
                "boom" => boomed.push((e.i(3), e.t, [e.f(4), e.f(5)], e.i(6))),
                "fx_reload" => reload = Some((e.t, e.f(3))),
                _ => {}
            }
        }
        if launched.is_empty() && boomed.is_empty() && reload.is_none() {
            return;
        }
        let mut sm = Field::new();
        let mut trail = Field::new();
        let mut fld = Field::new();
        let mut hz = Field::new();
        // ---- the trails: white smoke along the way each one came
        let mut now: Vec<(i64, f64, W2, f64)> = Vec::new();
        for e in recent(p, k, t, 1.0).filter(|e| e.kind == "fx_rk") {
            let (id, q, th) = (e.i(3), [e.f(4), e.f(5)], e.f(6));
            let age = t - e.t;
            let u = age / 1.0;
            let back = add(q, dirw(th), -0.22);
            let drift = (vfx::noise3(e.t * 7.0, id as f64, 0.0) - 0.5) * 0.3 * u;
            let a = vfx::at(cam, back[0] + drift, back[1] - drift, 0.72 + 0.55 * age);
            trail.splat(a.s, (0.12 + 0.26 * u) * a.ppu, 1.5 * (1.0 - u) * (1.0 - u), a.z);
            match now.iter_mut().find(|n| n.0 == id) {
                Some(n) => *n = (id, e.t, q, th),
                None => now.push((id, e.t, q, th)),
            }
        }
        // ---- the blasts
        for &(_, tb, c, landed) in &boomed {
            let age = t - tb;
            let big = if landed == 2 { 1.15 } else { 1.0 };
            if age < 0.5 {
                let seed = (tb * 1000.0) as u64;
                for j in 0..18u64 {
                    let (an, el) = (rnd(seed, j * 4) * TAU, rnd(seed, j * 4 + 1) * 1.25);
                    let far = (0.25 + 0.75 * rnd(seed, j * 4 + 2)) * 0.85 * big * (1.0 - dmath::exp(-9.0 * age));
                    let q = inside(add(c, dirw(an), far * dmath::cos(el)));
                    let a = vfx::at(cam, q[0], q[1], 0.45 + far * dmath::sin(el) + 0.7 * age);
                    let heat = dmath::pow((1.0 - age / 0.5).max(0.0), 0.9) * 1.35;
                    fld.splat(a.s, (0.24 + 0.5 * age) * big * a.ppu, heat, a.z - 0.3);
                }
                if age < 0.09 {
                    let a = vfx::at(cam, c[0], c[1], 0.6);
                    fld.splat(a.s, 1.0 * big * a.ppu, 3.0 * (1.0 - age / 0.09), a.z - 0.9);
                }
                let a = vfx::at(cam, c[0], c[1], 1.3);
                hz.oval(a.s, 1.0 * a.ppu, 1.3 * a.ppu, 0.7 * (1.0 - age / 0.5), a.z);
            }
            if age > 0.1 && age < 1.1 {
                let seed = (tb * 1000.0) as u64 + 7;
                let sa = (age - 0.1) / 1.0;
                for j in 0..10u64 {
                    let an = rnd(seed, j * 3) * TAU;
                    let rr = 0.15 + 0.5 * rnd(seed, j * 3 + 1);
                    let q = inside(add(c, dirw(an), rr * (0.6 + 0.6 * sa)));
                    let a = vfx::at(cam, q[0], q[1], 0.5 + (1.3 + rnd(seed, j * 3 + 2)) * sa * 1.4);
                    sm.splat(
                        a.s,
                        (0.3 + 0.36 * sa) * a.ppu,
                        0.75 * (1.0 - sa) * ss(0.0, 0.12, sa),
                        a.z - 0.2,
                    );
                }
            }
        }
        vfx::haze(arr, &hz, t, 2.2);
        vfx::smoke(arr, depth, &trail, t, [244.0, 242.0, 250.0], [186.0, 182.0, 204.0], 0.8);
        vfx::smoke(arr, depth, &sm, t, [118.0, 104.0, 118.0], [208.0, 198.0, 208.0], 0.55);
        // ---- each rocket, and the fire it rides
        let mut ex = Field::new();
        for &(id, t0, p0, th0, _) in &launched {
            if boomed.iter().any(|b| b.0 == id) {
                continue;
            }
            let (q, th) = now.iter().find(|n| n.0 == id).map_or((p0, th0), |n| (n.2, n.3));
            let u = dirw(th);
            let y = 0.72 + 0.05 * dmath::sin((t - t0) * 20.0);
            for j in 0..5u64 {
                let ph = dmath::fmod(t * 11.0 + j as f64 / 5.0, 1.0);
                let b = add(q, u, -0.2 - 0.4 * ph);
                let a = vfx::at(cam, b[0], b[1], y);
                ex.splat(a.s, (0.1 - 0.05 * ph) * a.ppu, 1.5 * (1.0 - ph), a.z);
            }
            rocket(arr, depth, cam, q, th, y);
        }
        vfx::burn(
            arr,
            depth,
            &ex,
            t,
            &Flame {
                cell: 4.0,
                rough: 0.3,
                ..Flame::fire((0.0, -12.0))
            },
        );
        vfx::burn(
            arr,
            depth,
            &fld,
            t,
            &Flame {
                cell: 8.0,
                rough: 0.55,
                halo_k: 0.6,
                ..Flame::fire((0.0, -26.0))
            },
        );
        for &(_, tb, c, _) in &boomed {
            let age = t - tb;
            spray(
                arr,
                depth,
                cam,
                c,
                0.5,
                age,
                (tb * 1000.0) as u64,
                22,
                6.5,
                None,
                SPARK_HOT,
                0.7,
            );
        }
        // ---- the three valves on the ball: launch tubes that kick and smoke
        let aim = dmath::atan2(foe[1] - me[1], foe[0] - me[0]);
        for (v, off) in [0.95, -0.95, 0.0].iter().enumerate() {
            let last = launched.iter().rev().find(|l| l.4 == v as i64);
            let since = last.map_or(9.0, |l| t - l.1);
            let th = last.filter(|_| since < 0.5).map_or(aim + off, |l| l.3);
            let kick = if since < 0.18 { 1.0 - since / 0.18 } else { 0.0 };
            let ready = reload.map_or(1.0, |(tr, d)| if t - tr < d { ss(0.0, d, t - tr) } else { 1.0 });
            let loaded = if since < 0.5 { 0.0 } else { ready };
            let tip = nozzle(
                arr,
                depth,
                cam,
                add(me, dirw(th), -0.12 * kick),
                th,
                0.62,
                0.9 * kick + 0.2 * loaded,
                0.78,
            );
            if since < 0.14 {
                glow(
                    arr,
                    depth,
                    tip.s,
                    13.0,
                    tip.z - 0.1,
                    [255.0, 232.0, 150.0],
                    1.5 * (1.0 - since / 0.14),
                );
            }
            if since < 0.6 {
                // a ring of smoke where it left
                let mut ring = Field::new();
                let c = add(me, dirw(th), R + 0.5 + 0.7 * since);
                for j in 0..8 {
                    let a = j as f64 / 8.0 * TAU;
                    let rr = 0.12 + 0.45 * since;
                    let side = perp(dirw(th));
                    let a3 = vfx::at(
                        cam,
                        c[0] + side[0] * rr * dmath::cos(a),
                        c[1] + side[1] * rr * dmath::cos(a),
                        0.62 + rr * dmath::sin(a),
                    );
                    ring.splat(a3.s, 0.11 * a3.ppu, 0.6 * (1.0 - since / 0.6), a3.z);
                }
                vfx::smoke(arr, depth, &ring, t, [90.0, 84.0, 100.0], [220.0, 216.0, 228.0], 0.6);
            }
        }
    }

    /// RA4: the lightning coil.
    #[allow(clippy::too_many_lines)]
    fn coil(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let o = 1 - k;
        let me = f.fs[k].p;
        let foe = f.fs[o].p;
        let mut lead: Option<(f64, f64, f64)> = None;
        let mut th = 0.0;
        let mut locked: Option<f64> = None;
        // when, from, to, landed, the rope's axis and side, how long it stays live
        let mut bolts: Vec<(f64, W2, W2, bool, usize, f64, f64)> = Vec::new();
        let mut zaps: Vec<(f64, W2)> = Vec::new();
        for e in recent(p, k, t, 2.6) {
            match e.kind.as_str() {
                "bolt_lead" => {
                    lead = Some((e.t, e.f(3), e.f(4)));
                    locked = None;
                }
                "fx_lead" => th = e.f(3),
                "fx_bolt_lock" => {
                    th = e.f(3);
                    locked = Some(e.t);
                }
                "bolt" => {
                    lead = None;
                    bolts.push((
                        e.t,
                        [e.f(3), e.f(4)],
                        [e.f(5), e.f(6)],
                        e.i(7) == 1,
                        e.i(8) as usize,
                        e.f(9),
                        e.f(10),
                    ));
                }
                "fx_rope_zap" => zaps.push((e.t, [e.f(3), e.f(4)])),
                _ => {}
            }
        }
        if lead.is_none() && bolts.is_empty() {
            return;
        }
        let tick = (t * 15.0).floor() as u64;
        let ball = vfx::at(cam, me[0], me[1], 0.6);
        // arcs that crawl over a ball
        let crawl = |arr: &mut Img<f32>, c: W2, n: u64, seed: u64, kk: f64| {
            for j in 0..n {
                let sd = seed * 31 + j + tick * 977;
                let a1 = rnd(sd, 0) * TAU;
                let a2 = a1 + 0.7 + 1.1 * rnd(sd, 1);
                let (q1, q2) = (add(c, dirw(a1), R * 1.05), add(c, dirw(a2), R * 1.05));
                let (s1, s2) = (
                    vfx::at(cam, q1[0], q1[1], 0.2 + rnd(sd, 2)),
                    vfx::at(cam, q2[0], q2[1], 0.2 + rnd(sd, 3)),
                );
                let path = vfx::bolt_path(s1.s, s2.s, sd, 0.28, 3);
                vfx::bolt(arr, depth, &path, s1.z.min(s2.z) - 0.1, 1.0, VOLT, kk);
            }
        };
        // ---- the charge, and the leader feeling for its way
        if let Some((t0, beat, lock_in)) = lead {
            let u = ((t - t0) / beat).clamp(0.0, 1.0);
            glow(arr, depth, ball.s, 30.0, ball.z - R, VOLT, 0.25 + 0.6 * u);
            crawl(arr, me, 2 + (5.0 * u) as u64, (t0 * 100.0) as u64, 0.9);
            let dir = dirw(th);
            let far = wall_dist(me, dir);
            let grown = (((t - t0) / (lock_in * 0.8)).min(1.0) * far / 0.35).floor() * 0.35;
            let reach = grown.clamp(0.0, far);
            if reach > R + 0.2 {
                let (a, b) = (add(me, dir, R), add(me, dir, reach));
                let (sa, sb) = (vfx::at(cam, a[0], a[1], 0.6), vfx::at(cam, b[0], b[1], 0.6));
                let seed = (t0 * 100.0) as u64 + tick / 2 * 13;
                let path = vfx::bolt_path(sa.s, sb.s, seed, 0.06, 4);
                let kk = if locked.is_some() {
                    0.8
                } else {
                    0.42 + 0.2 * rnd(tick, 5)
                };
                zline(arr, depth, &path, sa.z, sb.z, 1.0, [150.0, 150.0, 255.0], kk);
                // its head forks, looking
                let head = *path.last().unwrap_or(&sb.s);
                for j in 0..2u64 {
                    let an = dmath::atan2(sb.s.1 - sa.s.1, sb.s.0 - sa.s.0) + (rnd(seed, 40 + j) - 0.5) * 1.6;
                    let tip = (head.0 + dmath::cos(an) * 12.0, head.1 + dmath::sin(an) * 12.0);
                    vfx::bolt(
                        arr,
                        depth,
                        &vfx::bolt_path(head, tip, seed + j, 0.2, 2),
                        sb.z,
                        1.0,
                        [150.0, 150.0, 255.0],
                        kk * 0.8,
                    );
                }
            }
            if let Some(tl) = locked {
                // the rope answers: a streamer climbs from where it will strike
                let end = add(me, dir, far);
                let up = ss(0.0, 0.12, t - tl);
                let (s0, s1) = (
                    vfx::at(cam, end[0], end[1], 0.3),
                    vfx::at(cam, end[0], end[1], 0.3 + 1.1 * up),
                );
                vfx::bolt(
                    arr,
                    depth,
                    &vfx::bolt_path(s0.s, s1.s, tick, 0.2, 3),
                    s0.z - 0.1,
                    1.0,
                    VOLT,
                    0.9,
                );
                glow(arr, depth, s0.s, 12.0, s0.z - 0.2, VOLT, 0.7);
            }
        }
        // ---- the strike
        for &(tb, a, b, landed, ax, side, live) in &bolts {
            let age = t - tb;
            let (sa, sb) = (vfx::at(cam, a[0], a[1], 0.62), vfx::at(cam, b[0], b[1], 0.62));
            let seed = (tb * 1000.0) as u64;
            if age < 0.2 {
                // the hall goes dark round the bolt, so the bolt is the light
                let dim = 0.45 + 0.55 * (age / 0.2);
                for v in &mut arr.data {
                    *v *= dim as f32;
                }
            }
            if age < 0.3 {
                let sd = if age < 0.14 { seed + tick * 7 } else { seed };
                let path = vfx::bolt_path(sa.s, sb.s, sd, 0.085, 5);
                let kk = 1.0 - 0.6 * (age / 0.3);
                let w = if age < 0.1 { 6.0 } else { 3.5 };
                // forks off the channel
                if age < 0.16 {
                    let main = dmath::atan2(sb.s.1 - sa.s.1, sb.s.0 - sa.s.0);
                    for j in 0..6u64 {
                        let at_i = 2 + ((path.len() - 4) as f64 * rnd(sd, 60 + j)) as usize;
                        let from = path[at_i.min(path.len() - 1)];
                        let an = main + (if j % 2 == 0 { 1.0 } else { -1.0 }) * (0.35 + 0.7 * rnd(sd, 70 + j));
                        let ln = 16.0 + 34.0 * rnd(sd, 80 + j);
                        let tip = (from.0 + dmath::cos(an) * ln, from.1 + dmath::sin(an) * ln);
                        let fz = sa.z + (sb.z - sa.z) * at_i as f64 / path.len() as f64;
                        vfx::bolt(
                            arr,
                            depth,
                            &vfx::bolt_path(from, tip, sd + j, 0.22, 3),
                            fz - 0.1,
                            if age < 0.1 { 2.0 } else { 1.0 },
                            VOLT,
                            kk * 0.85,
                        );
                    }
                }
                zbolt(arr, depth, &path, sa.z, sb.z, w, VOLT, kk);
                glow(arr, depth, sa.s, 16.0, sa.z - R, [220.0, 232.0, 255.0], 0.6 * kk);
                glow(arr, depth, sb.s, 18.0, sb.z - 0.3, [220.0, 232.0, 255.0], 0.8 * kk);
            } else if age < 0.7 {
                // what the eye keeps of it
                let path = vfx::bolt_path(sa.s, sb.s, seed, 0.085, 5);
                zline(
                    arr,
                    depth,
                    &path,
                    sa.z,
                    sb.z,
                    1.0,
                    [170.0, 150.0, 255.0],
                    0.6 * (1.0 - (age - 0.3) / 0.4),
                );
            }
            spray(arr, depth, cam, b, 0.6, age, seed + 5, 20, 6.0, None, SPARK_VOLT, 0.55);
            if landed && age < 0.45 {
                crawl(arr, foe, 5, seed + 9, 1.0 - age / 0.45);
                let fa = vfx::at(cam, foe[0], foe[1], 0.6);
                glow(arr, depth, fa.s, 28.0, fa.z - R, VOLT, 0.9 * (1.0 - age / 0.45));
                spray(
                    arr,
                    depth,
                    cam,
                    foe,
                    0.7,
                    age,
                    seed + 11,
                    14,
                    5.0,
                    None,
                    SPARK_VOLT,
                    0.4,
                );
            }
            // ---- the rope it earthed in stays live
            if age < live {
                let fade = ((live - age) / 0.25).min(1.0);
                for (ri, y) in scene::ROPE_Y.iter().enumerate() {
                    for j in 0..4u64 {
                        let sd = seed + ri as u64 * 17 + j * 5 + tick * 131;
                        let c = (rnd(sd, 0) * 2.0 - 1.0) * (A - 0.4);
                        let half = 0.25 + 0.4 * rnd(sd, 1);
                        let pt = |v: f64| -> At {
                            let mut q = [0.0, 0.0];
                            q[ax] = side * A;
                            q[1 - ax] = v.clamp(-A, A);
                            vfx::at(cam, q[0], q[1], *y)
                        };
                        let (s0, s1) = (pt(c - half), pt(c + half));
                        vfx::bolt(
                            arr,
                            depth,
                            &vfx::bolt_path(s0.s, s1.s, sd, 0.16, 3),
                            s0.z.min(s1.z) - 0.3,
                            1.0,
                            VOLT,
                            0.95 * fade,
                        );
                    }
                }
                let mut mid = [0.0, 0.0];
                mid[ax] = side * A;
                for v in [-1.6, 0.0, 1.6] {
                    mid[1 - ax] = v;
                    let s = vfx::at(cam, mid[0], mid[1], 0.8);
                    glow(
                        arr,
                        depth,
                        s.s,
                        20.0,
                        s.z - 0.4,
                        VOLT,
                        0.3 * fade * (0.7 + 0.3 * rnd(tick, 9)),
                    );
                }
            }
        }
        for &(tz, c) in &zaps {
            let age = t - tz;
            if age < 0.5 {
                spray(
                    arr,
                    depth,
                    cam,
                    c,
                    0.7,
                    age,
                    (tz * 1000.0) as u64,
                    22,
                    6.0,
                    None,
                    SPARK_VOLT,
                    0.5,
                );
                crawl(arr, c, 4, (tz * 1000.0) as u64, 1.0 - age / 0.5);
                if age < 0.12 {
                    let s = vfx::at(cam, c[0], c[1], 0.7);
                    glow(
                        arr,
                        depth,
                        s.s,
                        30.0,
                        s.z - R,
                        [226.0, 236.0, 255.0],
                        1.5 * (1.0 - age / 0.12),
                    );
                }
            }
        }
    }

    /// RA3: the buzz saw.
    fn saw(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let me = f.fs[k].p;
        let mut rev: Option<(f64, f64)> = None;
        let mut go: Option<(f64, W2, W2, f64)> = None;
        // when, caught, where, slammed, at a rope
        let mut end: Option<(f64, bool, W2, bool, bool)> = None;
        let mut seen = false;
        for e in recent(p, k, t, 3.2) {
            match e.kind.as_str() {
                "saw_rev" => {
                    rev = Some((e.t, e.f(3)));
                    go = None;
                    end = None;
                    seen = true;
                }
                "saw_go" => go = Some((e.t, [e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7))),
                "saw_end" => end = Some((e.t, e.i(3) == 1, [e.f(4), e.f(5)], e.i(6) == 1, e.i(7) == 1)),
                "fx_grind" => seen = true,
                _ => {}
            }
        }
        if !seen {
            return;
        }
        // how fast it turns: idle, revving up, flat out, and running down
        let fast = match (rev, go, end) {
            (_, _, Some((te, ..))) => 1.0 - ss(0.0, 0.55, t - te),
            (_, Some(_), None) => 1.0,
            (Some((t0, beat)), None, None) => ss(0.0, beat * 0.9, t - t0),
            _ => 0.0,
        };
        let stuck = end.is_some_and(|(te, caught, _, _, wall)| wall && !caught && t - te < 0.34);
        let jitter = if stuck { 0.12 * dmath::sin(t * 70.0) } else { 0.0 };
        // ---- the lunge leaves streaks of itself
        if let Some((tg, from, to, dur)) = go {
            let age = t - tg;
            if age < dur + 0.25 {
                let q = (age / dur).min(1.0);
                let head = lerp(from, to, q);
                let u = unit(sub(to, from));
                let fade = if age > dur { 1.0 - (age - dur) / 0.25 } else { 1.0 };
                for j in 0..9 {
                    let side = (j as f64 / 8.0 - 0.5) * 1.7;
                    let tail = lerp(from, head, 0.25 + 0.5 * rnd(j, 1));
                    let (a, b) = (add(tail, perp(u), side), add(add(head, perp(u), side), u, -0.2));
                    let (sa, sb) = (vfx::at(cam, a[0], a[1], 0.6), vfx::at(cam, b[0], b[1], 0.6));
                    vfx::streak(arr, depth, sa.s, sb.s, sb.z, [240.0, 244.0, 255.0], 0.5 * fade);
                }
            }
        }
        blade(arr, depth, cam, me, t * 3.0 + fast * t * 37.0 + jitter, fast, 0.62);
        // ---- sparks: off whatever the teeth are in
        for e in recent(p, k, t, 0.7).filter(|e| e.kind == "fx_grind") {
            let c = [e.f(3), e.f(4)];
            let age = t - e.t;
            let back = dmath::atan2(me[1] - c[1], me[0] - c[0]);
            let side = if seed_of(e, 0) % 2 == 0 { 1.25 } else { -1.25 };
            spray(
                arr,
                depth,
                cam,
                lerp(c, me, 0.45),
                0.6,
                age,
                seed_of(e, 1),
                16,
                9.5,
                Some((back + side, 0.55)),
                SPARK_HOT,
                0.6,
            );
            if age < 0.07 {
                let s = vfx::at(cam, (c[0] + me[0]) / 2.0, (c[1] + me[1]) / 2.0, 0.62);
                glow(
                    arr,
                    depth,
                    s.s,
                    16.0,
                    s.z - 0.5,
                    [255.0, 240.0, 190.0],
                    1.3 * (1.0 - age / 0.07),
                );
            }
        }
        if let Some((te, caught, at_, slam, wall)) = end {
            let age = t - te;
            if slam && age < 0.7 {
                spray(
                    arr,
                    depth,
                    cam,
                    at_,
                    0.7,
                    age,
                    (te * 1000.0) as u64,
                    40,
                    9.0,
                    None,
                    SPARK_HOT,
                    0.7,
                );
                if age < 0.1 {
                    let s = vfx::at(cam, at_[0], at_[1], 0.7);
                    glow(
                        arr,
                        depth,
                        s.s,
                        34.0,
                        s.z - 0.8,
                        [255.0, 244.0, 210.0],
                        1.8 * (1.0 - age / 0.1),
                    );
                }
            } else if wall && !caught && age < 0.34 {
                // the teeth are in the rope: it chews and throws sparks until it is free
                let n = (age / 0.06).floor();
                spray(
                    arr,
                    depth,
                    cam,
                    add(me, unit(sub(at_, me)), R + 0.2),
                    0.7,
                    age - n * 0.06,
                    (te * 1000.0) as u64 + n as u64,
                    7,
                    5.0,
                    None,
                    SPARK_HOT,
                    0.3,
                );
            }
        }
    }

    /// RA5: the twisters.
    fn twister(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        // id, born, spin-up, and then where it is now and its state
        let mut born: Vec<(i64, f64, f64, W2)> = Vec::new();
        let mut gone: Vec<(i64, f64, W2)> = Vec::new();
        let mut flung: Vec<(f64, W2, W2)> = Vec::new();
        for e in recent(p, k, t, 5.0) {
            match e.kind.as_str() {
                "twister" => born.push((e.i(3), e.t, e.f(6), [e.f(4), e.f(5)])),
                "fx_tw_gone" => gone.push((e.i(3), e.t, [e.f(4), e.f(5)])),
                "tw_fling" => flung.push((e.t, [e.f(4), e.f(5)], [e.f(6), e.f(7)])),
                _ => {}
            }
        }
        if born.is_empty() && gone.is_empty() {
            return;
        }
        let mut now: Vec<(i64, W2, i64)> = Vec::new();
        for e in recent(p, k, t, 0.12).filter(|e| e.kind == "fx_tw") {
            let v = (e.i(3), [e.f(4), e.f(5)], e.i(6));
            match now.iter_mut().find(|n| n.0 == v.0) {
                Some(n) => *n = v,
                None => now.push(v),
            }
        }
        for &(id, t0, spin_up, p0) in &born {
            if gone.iter().any(|g| g.0 == id) {
                continue;
            }
            let (c, state) = now.iter().find(|n| n.0 == id).map_or((p0, 0), |n| (n.1, n.2));
            let grow = ss(0.0, spin_up, t - t0);
            let wide = if state == 2 { 1.3 } else { 0.55 + 0.45 * grow };
            funnel(
                arr,
                depth,
                cam,
                c,
                t,
                id as u64,
                0.4 + 1.9 * grow,
                wide,
                1.0,
                state == 2,
            );
        }
        // one that has blown itself out unwinds
        for &(id, tg, c) in &gone {
            let age = t - tg;
            if age < 0.45 {
                let u = age / 0.45;
                funnel(
                    arr,
                    depth,
                    cam,
                    c,
                    t,
                    id as u64,
                    2.1 * (1.0 - 0.5 * u),
                    1.0 + 1.2 * u,
                    1.0 - u,
                    false,
                );
            }
        }
        // the wind that throws
        for &(tf, c, out) in &flung {
            let age = t - tf;
            if age < 0.45 {
                for j in 0..14u64 {
                    let side = (rnd(j, 1) - 0.5) * 1.3;
                    let d0 = 0.2 + age * (5.0 + 4.0 * rnd(j, 2));
                    let (a, b) = (
                        add(add(c, out, d0), perp(out), side),
                        add(add(c, out, d0 + 0.6), perp(out), side * 1.1),
                    );
                    let (sa, sb) = (
                        vfx::at(cam, inside(a)[0], inside(a)[1], 0.3 + rnd(j, 3)),
                        vfx::at(cam, inside(b)[0], inside(b)[1], 0.3 + rnd(j, 3)),
                    );
                    vfx::streak(
                        arr,
                        depth,
                        sa.s,
                        sb.s,
                        sb.z,
                        [240.0, 244.0, 255.0],
                        0.75 * (1.0 - age / 0.45),
                    );
                }
            }
        }
        // each blow as it spins the enemy
        for e in recent(p, k, t, 0.3).filter(|e| e.kind == "fx_tw_hit") {
            let age = t - e.t;
            let c = [e.f(5), e.f(6)];
            spray(
                arr,
                depth,
                cam,
                c,
                0.8,
                age,
                seed_of(e, 0),
                10,
                5.0,
                None,
                [[255.0, 255.0, 255.0], [214.0, 224.0, 255.0], [150.0, 160.0, 220.0]],
                0.3,
            );
        }
    }

    /// The light the effects give: on the floor, the ropes and the balls.
    pub(super) fn r2_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        self.r3_light(p, l, t);
        let k = self.k;
        let t = t.min(p.t_ko);
        let js = jets(p, k, t, 0.5);
        if !js.is_empty() {
            let (fire, _) = jet_puffs(&js, t);
            // three lamps along the fire: near, middle and far
            let fl = 0.82 + 0.18 * dmath::sin(t * 47.0) * dmath::sin(t * 13.0 + 1.0);
            for (lo, hi, rgb, r) in [
                (0.0, 0.3, [2.3, 1.5, 0.6], 1.0),
                (0.3, 0.62, [2.1, 1.0, 0.3], 1.25),
                (0.62, 1.0, [1.5, 0.5, 0.14], 1.4),
            ] {
                let (mut sx, mut sz, mut n) = (0.0, 0.0, 0.0);
                for q in fire.iter().filter(|q| q.s >= lo && q.s < hi) {
                    sx += q.p[0];
                    sz += q.p[1];
                    n += 1.0;
                }
                if n > 3.0 {
                    let w = (n / 24.0f64).min(1.0) * fl;
                    l.point(scene::to_world(sx / n, sz / n, 0.75), rgb.map(|c: f64| c * w), r);
                }
            }
        }
        let fl = 0.8 + 0.2 * dmath::sin(t * 41.0) * dmath::sin(t * 17.0 + 2.0);
        let mut n_patch = 0;
        for e in recent(p, k, t, 2.6) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_jet" if age < 0.05 => {
                    let q = [e.f(3) - e.f(5) * 1.3, e.f(4) - e.f(6) * 1.3];
                    l.point(scene::to_world(q[0], q[1], 0.7), [1.3, 1.5, 2.4].map(|c| c * fl), 1.2);
                }
                "patch" if age < e.f(5) => {
                    n_patch += 1;
                    if n_patch % 4 == 0 {
                        let left = (1.0 - age / e.f(5)).min(0.3) / 0.3;
                        l.point(
                            scene::to_world(e.f(3), e.f(4), 0.45),
                            [1.7, 0.7, 0.18].map(|c| c * fl * left),
                            0.9,
                        );
                    }
                }
                "fx_rk" if age < 0.04 => l.point(scene::to_world(e.f(4), e.f(5), 0.7), [1.5, 0.9, 0.3], 0.7),
                "boom" if age < 0.4 => {
                    let w = 1.0 - age / 0.4;
                    l.point(
                        scene::to_world(e.f(4), e.f(5), 0.9),
                        [4.6, 3.0, 1.3].map(|c| c * w * w),
                        2.2,
                    );
                }
                "bolt_lead" if age < e.f(3) => {
                    if let Some(st) = self.at_now(p, t) {
                        l.point(
                            scene::to_world(st[0], st[1], 0.9),
                            [0.5, 0.7, 1.5].map(|c| c * age / e.f(3)),
                            1.3,
                        );
                    }
                }
                "bolt" => {
                    let (a, b) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    if age < 0.22 {
                        let w = 1.0 - age / 0.22;
                        for s in [0.15, 0.5, 0.85] {
                            let q = lerp(a, b, s);
                            l.point(scene::to_world(q[0], q[1], 0.8), [0.5, 0.6, 1.1].map(|c| c * w), 1.5);
                        }
                    }
                    if age < e.f(10) {
                        let (ax, side) = (e.i(8) as usize, e.f(9));
                        let fade = ((e.f(10) - age) / 0.25).min(1.0) * (0.7 + 0.3 * rnd((t * 15.0) as u64, 3));
                        for v in [-1.5, 1.5] {
                            let mut q = [0.0, 0.0];
                            q[ax] = side * (A - 0.2);
                            q[1 - ax] = v;
                            l.point(scene::to_world(q[0], q[1], 0.8), [0.7, 0.9, 1.9].map(|c| c * fade), 1.3);
                        }
                    }
                }
                "fx_grind" if age < 0.12 => {
                    l.point(
                        scene::to_world(e.f(3), e.f(4), 0.7),
                        [2.8, 2.1, 0.9].map(|c| c * (1.0 - age / 0.12)),
                        1.2,
                    );
                }
                _ => {}
            }
        }
    }

    /// Where its ball is at `t`.
    fn at_now(&self, p: &PictureCtx, t: f64) -> Option<W2> {
        Some(p.fighter(self.k, t).p)
    }

    /// What has burnt the floor: where, how wide, when, how long it shows, how strong.
    fn burns(&self, p: &PictureCtx, t: f64) -> Vec<(W2, f64, f64, f64, f64)> {
        let k = self.k;
        let mut out = Vec::new();
        let mut n_fl = 0;
        for e in recent(p, k, t, 7.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_fl" if age < 2.4 => {
                    n_fl += 1;
                    if n_fl % 2 == 0 && e.i(8) == 1 {
                        let (o, u) = ([e.f(3), e.f(4)], dirw(e.f(5)));
                        for (d, r, kk) in [(1.4, 0.15, 0.45), (2.2, 0.2, 0.65), (3.0, 0.22, 0.5)] {
                            let q = add(o, u, d * e.f(9).max(0.3));
                            out.push((
                                [q[0].clamp(-A + 0.1, A - 0.1), q[1].clamp(-A + 0.1, A - 0.1)],
                                r,
                                e.t + 0.2,
                                2.2,
                                kk,
                            ));
                        }
                    }
                }
                "patch" if age < e.f(5) + 0.8 => out.push(([e.f(3), e.f(4)], 0.3, e.t, e.f(5) + 0.8, 0.8)),
                "boom" if age < 3.0 => out.push(([e.f(4), e.f(5)], 0.5, e.t, 3.0, 0.7)),
                "bolt" if age < 3.2 => {
                    let (a, b) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let n = (len(sub(b, a)) / 0.16).ceil().max(1.0);
                    for j in 2..=(n as usize) {
                        out.push((lerp(a, b, j as f64 / n), 0.1, e.t, 3.2, 0.9));
                    }
                }
                "saw_go" if age < 4.0 => {
                    let (a, b) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let done = (age / e.f(7)).min(1.0);
                    let n = (len(sub(b, a)) / 0.12).ceil().max(1.0);
                    for j in 0..=((n * done) as usize) {
                        out.push((lerp(a, b, j as f64 / n), 0.085, e.t + e.f(7) * j as f64 / n, 4.0, 0.85));
                    }
                }
                _ => {}
            }
        }
        self.r3_burns(p, t, &mut out);
        out
    }

    /// What the effects leave on the floor.
    pub(super) fn r2_albedo(&self, p: &PictureCtx, alb: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        self.r3_albedo(p, alb, c);
        let t = c.t.min(p.t_ko);
        let burns = self.burns(p, t);
        if burns.is_empty() {
            return;
        }
        let mut sc = Scorch::new();
        for &(q, r, t0, keep, kk) in &burns {
            let age = t - t0;
            if age > 0.0 && age < keep {
                sc.add(
                    q[0],
                    q[1],
                    r,
                    kk * ss(0.0, 0.25, age) * (1.0 - ss(keep * 0.5, keep, age)),
                );
            }
        }
        for j in 0..alb.len() {
            let (x, z) = (c.sxp[j], c.szp[j]);
            let s = sc.get(x, z);
            if s > 0.02 {
                let n = vfx::fbm3(x * 6.0, z * 6.0, 0.0);
                let v = (s * (0.6 + 0.8 * n)).min(1.2);
                let d = 1.0 - 0.3 * ss(0.15, 0.8, v);
                for ch in &mut alb[j] {
                    *ch *= d;
                }
            }
        }
    }

    /// The effects in the floor's own light: where a thing will go, the rings of a blast, a floor still hot.
    #[allow(clippy::too_many_lines)]
    pub(super) fn r2_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        self.r3_canvas(p, ic, c);
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let o = 1 - k;
        let (me, foe) = (c.fs[k].p, c.fs[o].p);
        // ---- a floor still hot glows before it goes black
        let burns = self.burns(p, t);
        if !burns.is_empty() {
            let mut hot = Scorch::new();
            let mut any = false;
            for &(q, r, t0, _, kk) in &burns {
                let age = t - t0;
                if age > 0.0 && age < 0.9 {
                    any = true;
                    hot.add(q[0], q[1], r * 1.15, kk * (1.0 - age / 0.9) * (1.0 - age / 0.9));
                }
            }
            if any {
                for (j, light) in ic.iter_mut().enumerate() {
                    let s = hot.get(c.sxp[j], c.szp[j]);
                    if s > 0.03 {
                        let n = vfx::fbm3(c.sxp[j] * 7.0, c.szp[j] * 7.0, t * 3.0);
                        let v = (s * (0.5 + n)).min(1.3);
                        light[0] += 1.5 * v;
                        light[1] += 0.5 * v * v;
                        light[2] += 0.1 * v * v;
                    }
                }
            }
        }
        let mut rev: Option<f64> = None;
        let mut saw_lock: Option<(W2, W2)> = None;
        let mut lead: Option<(f64, f64)> = None;
        let mut lead_th = 0.0;
        let mut lead_lock = false;
        let mut tell: Option<(f64, f64)> = None;
        for e in recent(p, k, t, 5.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "saw_rev" => {
                    rev = Some(e.t);
                    saw_lock = None;
                }
                "fx_saw_lock" => saw_lock = Some(([e.f(3), e.f(4)], [e.f(5), e.f(6)])),
                "saw_go" => {
                    rev = None;
                    saw_lock = None;
                }
                "bolt_lead" => {
                    lead = Some((e.t, e.f(3)));
                    lead_lock = false;
                }
                "fx_lead" => lead_th = e.f(3),
                "fx_bolt_lock" => {
                    lead_th = e.f(3);
                    lead_lock = true;
                }
                "bolt" => {
                    lead = None;
                    if age < 0.2 {
                        let w = 1.0 - age / 0.2;
                        floor::ring(ic, c, e.f(5), e.f(6), 0.3 + 2.4 * age / 0.2, 0.14, [0.7, 0.8, 1.4], w);
                    }
                }
                "burner" => tell = Some((e.t, e.f(3))),
                "burner_go" => {
                    tell = None;
                    if age < 0.36 {
                        let w = 1.0 - age / 0.36;
                        floor::ring(ic, c, me[0], me[1], 0.5 + 2.6 * age / 0.36, 0.12, [1.2, 0.9, 0.6], w);
                    }
                }
                "boom" if age < 0.4 => {
                    let w = 1.0 - age / 0.4;
                    floor::ring(
                        ic,
                        c,
                        e.f(4),
                        e.f(5),
                        0.3 + 2.0 * ss(0.0, 0.4, age),
                        0.16,
                        [1.6, 1.1, 0.6],
                        w,
                    );
                    floor::disc(ic, c, e.f(4), e.f(5), 1.1, [1.6, 0.9, 0.3], 1.3 * w * w);
                }
                "fx_tw" if age < 0.04 => {
                    // the floor round a twister turns with it
                    let (cx, cz) = (e.f(4), e.f(5));
                    for (j, light) in ic.iter_mut().enumerate() {
                        let (dx, dz) = (c.sxp[j] - cx, c.szp[j] - cz);
                        let d = dmath::hypot(dx, dz);
                        if d < 1.8 && d > 0.15 {
                            let a = dmath::atan2(dz, dx);
                            let v = dmath::sin(a * 2.0 + d * 4.2 + t * 9.0);
                            if v > 0.8 {
                                let kk = 0.34 * (1.0 - d / 1.8);
                                light[0] += kk;
                                light[1] += kk;
                                light[2] += kk * 1.2;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        // ---- where the saw will go
        if let Some(t0) = rev {
            let (from, to, kk) = match saw_lock {
                Some((a, b)) => (a, b, 1.0),
                None => (me, add(me, unit(sub(foe, me)), len(sub(foe, me)).min(3.8)), 0.45),
            };
            if saw_lock.is_some() {
                floor::lane(
                    ic,
                    c,
                    from,
                    to,
                    0.7,
                    RED.map(|v| v / 255.0),
                    0.7 + 0.4 * dmath::sin((t - t0) * 40.0).abs(),
                );
                floor::lane(ic, c, from, to, 0.08, [1.5, 1.4, 1.2], 0.9);
            } else {
                floor::dashes(ic, c, from, to, 0.5, 0.45, (t - t0) * 5.0, RED.map(|v| v / 255.0), kk);
            }
        }
        // ---- where the bolt will go
        if let Some((t0, _)) = lead {
            let dir = dirw(lead_th);
            let end = add(me, dir, wall_dist(me, dir));
            if lead_lock {
                floor::lane(
                    ic,
                    c,
                    me,
                    end,
                    0.3,
                    [0.55, 0.65, 1.4],
                    0.75 + 0.25 * dmath::sin(t * 80.0),
                );
                floor::lane(ic, c, me, end, 0.06, [1.4, 1.5, 1.8], 1.0);
            } else {
                floor::dashes(ic, c, me, end, 0.14, 0.3, (t - t0) * 6.0, [0.5, 0.6, 1.3], 0.5);
            }
        }
        // ---- where the afterburner will go
        if let Some((t0, d)) = tell {
            if t - t0 < d {
                let dir = unit(sub(foe, me));
                let end = add(me, dir, wall_dist(me, dir).min(4.5));
                floor::dashes(
                    ic,
                    c,
                    me,
                    end,
                    0.55,
                    0.5,
                    (t - t0) * 8.0,
                    [1.0, 0.45, 0.2],
                    0.4 + 0.5 * (t - t0) / d,
                );
            }
        }
    }

    /// The effects' own glows in the lens.
    pub(super) fn r2_glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        self.r3_glows(p, f, fr);
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let fl = 0.85 + 0.15 * dmath::sin(t * 53.0);
        let scr = |x: f64, z: f64, y: f64| f.cam.wp(&[scene::to_world(x.clamp(-A, A), z.clamp(-A, A), y)])[0];
        for e in recent(p, k, t, 0.5) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_fl" if age < 0.04 && e.i(8) == 1 => {
                    let u = dirw(e.f(5));
                    for (d, r, a) in [(0.9, 16.0, 0.34), (1.7, 22.0, 0.26), (2.4, 20.0, 0.16)] {
                        let s = scr(e.f(3) + u[0] * d, e.f(4) + u[1] * d, 0.7);
                        fr.glow(s.0, s.1, r, [255.0, 150.0, 60.0], a * fl);
                    }
                }
                "fx_jet" if age < 0.04 => {
                    let s = scr(e.f(3) - e.f(5) * 1.3, e.f(4) - e.f(6) * 1.3, 0.6);
                    fr.glow(s.0, s.1, 20.0, [150.0, 190.0, 255.0], 0.4 * fl);
                }
                "boom" if age < 0.3 => {
                    let s = scr(e.f(4), e.f(5), 0.7);
                    fr.glow(s.0, s.1, 44.0, [255.0, 200.0, 120.0], 0.9 * (1.0 - age / 0.3));
                }
                "bolt" if age < 0.2 => {
                    for q in [0.0, 0.5, 1.0] {
                        let s = scr(e.f(3) + (e.f(5) - e.f(3)) * q, e.f(4) + (e.f(6) - e.f(4)) * q, 0.6);
                        fr.glow(s.0, s.1, 26.0, [170.0, 200.0, 255.0], 0.22 * (1.0 - age / 0.2));
                    }
                }
                _ => {}
            }
        }
    }
}

const SPARK_HOT: [V3; 3] = [[255.0, 250.0, 214.0], [255.0, 196.0, 70.0], [236.0, 96.0, 24.0]];
const SPARK_VOLT: [V3; 3] = [[240.0, 246.0, 255.0], [150.0, 190.0, 255.0], [96.0, 112.0, 255.0]];

/// How far it is from `p` along `u` to the ropes.
fn wall_dist(p: W2, u: W2) -> f64 {
    let mut best = f64::MAX;
    for ax in 0..2 {
        if u[ax].abs() > 1e-6 {
            best = best.min((u[ax].signum() * A - p[ax]) / u[ax]);
        }
    }
    best.clamp(0.0, 9.0)
}

/// A thin line of light along a path whose ends are `z0` and `z1` deep.
#[allow(clippy::too_many_arguments)]
fn zline(arr: &mut Img<f32>, depth: &Img<f32>, path: &[P2], z0: f64, z1: f64, w: f64, col: V3, k: f64) {
    let n = path.len().max(2) as f64 - 1.0;
    for (j, wd) in path.windows(2).enumerate() {
        let z = z0 + (z1 - z0) * j as f64 / n;
        vfx::seg(arr, depth, wd[0], wd[1], z - 0.05, w, col, k.clamp(0.0, 1.0));
    }
}

/// Lightning along a path whose ends are `z0` and `z1` deep.
#[allow(clippy::too_many_arguments)]
fn zbolt(arr: &mut Img<f32>, depth: &Img<f32>, path: &[P2], z0: f64, z1: f64, w: f64, col: V3, k: f64) {
    let n = path.len();
    let parts = 5;
    for c in 0..parts {
        let (i0, i1) = (c * (n - 1) / parts, ((c + 1) * (n - 1) / parts).min(n - 1));
        if i1 > i0 {
            let z = z0 + (z1 - z0) * (c as f64 + 0.5) / parts as f64;
            vfx::bolt(arr, depth, &path[i0..=i1], z - 0.08, w, col, k);
        }
    }
}

/// A small fire standing on the floor at `c`: blobs that rise and go out, over and over.
#[allow(clippy::too_many_arguments)]
fn standing_fire(
    fld: &mut Field,
    sm: Option<&mut Field>,
    cam: &Cam,
    c: W2,
    t: f64,
    seed: u64,
    size: f64,
    strength: f64,
    z_front: Option<f64>,
) {
    if strength <= 0.0 {
        return;
    }
    for j in 0..4u64 {
        let ph = dmath::fmod(t * (1.5 + 0.9 * rnd(seed, j * 5)) + rnd(seed, j * 5 + 1), 1.0);
        let off = [
            (rnd(seed, j * 5 + 2) - 0.5) * 0.26 * size,
            (rnd(seed, j * 5 + 3) - 0.5) * 0.26 * size,
        ];
        let hgt = 0.06 + ph * (0.5 + 0.35 * rnd(seed, j * 5 + 4)) * size * (0.5 + 0.5 * strength);
        let a = vfx::at(cam, c[0] + off[0], c[1] + off[1], hgt);
        let heat = ((1.0 - ph) * 0.95 + if j == 0 { 0.25 } else { 0.0 }) * strength;
        fld.oval(
            a.s,
            (0.2 - 0.11 * ph) * size * a.ppu,
            (0.27 - 0.13 * ph) * size * a.ppu,
            heat,
            z_front.unwrap_or(a.z),
        );
    }
    if let Some(sm) = sm {
        if seed % 3 == 0 {
            let ph = dmath::fmod(t * 0.9 + rnd(seed, 30), 1.0);
            let a = vfx::at(cam, c[0], c[1], 0.7 + 1.3 * ph);
            sm.splat(a.s, (0.15 + 0.24 * ph) * a.ppu, 0.4 * (1.0 - ph) * strength, a.z);
        }
    }
}

/// Sparks thrown from a point `age` seconds ago: `n` streaks, in every direction or in a cone `(aim, half)`.
/// They fly, fall, hop off the floor and go out.
#[allow(clippy::too_many_arguments)]
fn spray(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    c: W2,
    y0: f64,
    age: f64,
    seed: u64,
    n: u64,
    speed: f64,
    cone: Option<(f64, f64)>,
    cols: [V3; 3],
    life: f64,
) {
    if age < 0.0 || age > life {
        return;
    }
    for j in 0..n {
        let sd = seed.wrapping_mul(197).wrapping_add(j);
        let lf = life * (0.5 + 0.5 * rnd(sd, 0));
        if age > lf {
            continue;
        }
        let an = match cone {
            Some((aim, half)) => aim + (rnd(sd, 1) - 0.5) * 2.0 * half,
            None => rnd(sd, 1) * TAU,
        };
        let sp = speed * (0.4 + 0.8 * rnd(sd, 2));
        let vy = 1.0 + 3.8 * rnd(sd, 3);
        let pos = |a: f64| -> At {
            let d = sp * (1.0 - dmath::exp(-2.6 * a)) / 2.6;
            let q = inside(add(c, dirw(an), d));
            let mut y = y0 + vy * a - 6.5 * a * a;
            if y < 0.03 {
                y = 0.03 + (0.03 - y) * 0.35;
            }
            vfx::at(cam, q[0], q[1], y)
        };
        let (h, tl) = (pos(age), pos((age - 0.045).max(0.0)));
        let s = age / lf;
        let col = if s < 0.35 {
            cols[0]
        } else if s < 0.7 {
            cols[1]
        } else {
            cols[2]
        };
        let kk = if s > 0.75 { (1.0 - s) / 0.25 } else { 1.0 };
        vfx::streak(arr, depth, tl.s, h.s, h.z - 0.05, col, 1.15 * kk);
        if j % 3 == 0 {
            vfx::pix(arr, depth, h.s, h.z - 0.06, cols[0], kk);
        }
    }
}

/// A rocket: a brass body, a red nose, fins.
fn rocket(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, q: W2, th: f64, y: f64) {
    let u = dirw(th);
    let (nose, tail) = (
        vfx::at(cam, q[0] + u[0] * 0.27, q[1] + u[1] * 0.27, y),
        vfx::at(cam, q[0] - u[0] * 0.2, q[1] - u[1] * 0.2, y),
    );
    let (dx, dy) = (nose.s.0 - tail.s.0, nose.s.1 - tail.s.1);
    let ln = dmath::hypot(dx, dy).max(4.0);
    let (ux, uy) = (dx / ln, dy / ln);
    // the normal that points up the screen
    let (nx, ny) = if ux >= 0.0 { (uy, -ux) } else { (-uy, ux) };
    let hw = (0.085 * nose.ppu).max(2.2);
    let z = nose.z.min(tail.z) - 0.25;
    let pt = |s: f64, w: f64| (tail.s.0 + ux * ln * s + nx * w, tail.s.1 + uy * ln * s + ny * w);
    let ln = ln.max(9.0);
    let pt2 = |s: f64, w: f64| (tail.s.0 + ux * ln * s + nx * w, tail.s.1 + uy * ln * s + ny * w);
    let _ = pt;
    let hull = [
        pt2(0.0, hw),
        pt2(0.62, hw),
        pt2(1.0, 0.0),
        pt2(0.62, -hw),
        pt2(0.0, -hw),
    ];
    for sgn in [1.0, -1.0] {
        let fin = [pt2(0.28, hw * sgn), pt2(-0.12, hw * 2.6 * sgn), pt2(0.0, hw * sgn)];
        vfx::poly(arr, depth, &fin, z, [176.0, 52.0, 40.0], 1.0);
        vfx::outline(arr, depth, &fin, z - 0.01, 1.0, INK, 1.0);
    }
    vfx::poly(
        arr,
        depth,
        &[pt2(0.0, hw), pt2(0.62, hw), pt2(0.62, -hw), pt2(0.0, -hw)],
        z - 0.02,
        BRASS,
        1.0,
    );
    vfx::poly(
        arr,
        depth,
        &[pt2(0.0, -hw * 0.2), pt2(0.62, -hw * 0.2), pt2(0.62, -hw), pt2(0.0, -hw)],
        z - 0.03,
        BRASS_DK,
        1.0,
    );
    vfx::poly(
        arr,
        depth,
        &[pt2(0.62, hw), pt2(1.0, 0.0), pt2(0.62, -hw)],
        z - 0.03,
        [232.0, 62.0, 46.0],
        1.0,
    );
    vfx::seg(arr, depth, pt2(0.4, hw), pt2(0.4, -hw), z - 0.04, 1.0, WHITE, 1.0);
    vfx::seg(
        arr,
        depth,
        pt2(0.05, hw * 0.55),
        pt2(0.58, hw * 0.55),
        z - 0.04,
        1.0,
        [255.0, 240.0, 190.0],
        0.9,
    );
    vfx::outline(arr, depth, &hull, z - 0.05, 1.0, INK, 1.0);
}

/// The saw: a toothed steel ring round the ball at `c`, turned to `ang`; `fast` 0 to 1 blurs its teeth.
fn blade(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, c: W2, ang: f64, fast: f64, y: f64) {
    const N: usize = 16;
    let step = TAU / N as f64;
    let (r0, r1, r2) = (0.86, 1.08, 1.32);
    let pt = |r: f64, a: f64| vfx::at(cam, c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a), y);
    let blur = fast > 0.4;
    // the far half first, so the near half lies over it
    let mut order: Vec<(f64, usize)> = (0..N).map(|i| (pt(r1, ang + (i as f64 + 0.5) * step).z, i)).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (zc, i) in order {
        let a0 = ang + i as f64 * step;
        let a1 = a0 + step;
        let am = a0 + step * 0.5;
        let z = zc - 0.03;
        // a light that stays where it is while the teeth go by
        let shine = dmath::cos(am - 2.2).max(0.0);
        let shine = shine * shine * shine;
        let base = if i % 2 == 0 { STEEL } else { [168.0, 178.0, 204.0] };
        let col =
            [0, 1, 2].map(|ch| base[ch] + (255.0 - base[ch]) * shine * 0.9 - 52.0 * dmath::cos(am - 2.2 + PI).max(0.0));
        let body = [pt(r0, a0).s, pt(r1, a0).s, pt(r1, a1).s, pt(r0, a1).s];
        if blur {
            // the teeth smear into a pale band behind themselves
            let band = [pt(r1, a0).s, pt(r2 * 0.97, a0).s, pt(r2 * 0.97, a1).s, pt(r1, a1).s];
            vfx::poly(arr, depth, &band, z + 0.01, STEEL, 0.3 + 0.2 * shine);
        }
        vfx::poly(arr, depth, &body, z, col, 1.0);
        vfx::seg(arr, depth, body[0], body[3], z - 0.01, 1.0, STEEL_DK, 1.0);
        // a raked tooth: flat back, hooked front
        let tooth = [pt(r1, a0).s, pt(r2, a0 + step * 0.22).s, pt(r1, a0 + step * 0.86).s];
        vfx::poly(arr, depth, &tooth, z, col, 1.0);
        vfx::seg(arr, depth, tooth[0], tooth[1], z - 0.01, 1.0, INK, 1.0);
        vfx::seg(arr, depth, tooth[1], tooth[2], z - 0.01, 1.0, INK, 1.0);
        vfx::seg(arr, depth, tooth[2], pt(r1, a1).s, z - 0.01, 1.0, INK, 1.0);
    }
    if blur {
        // streaks of light on the rim
        for j in 0..5 {
            let a = ang * 0.31 + j as f64 * TAU / 5.0;
            let pts: Vec<P2> = (0..6).map(|s| pt(r2 * 0.93, a + s as f64 * 0.09).s).collect();
            let z = pt(r2, a + 0.2).z - 0.05;
            for w in pts.windows(2) {
                vfx::seg(arr, depth, w[0], w[1], z, 1.0, WHITE, 0.85 * fast);
            }
        }
    }
}

const WIND: [Band; 4] = [
    (0.92, [248.0, 250.0, 255.0], 0.95),
    (0.72, [204.0, 212.0, 238.0], 0.9),
    (0.5, [150.0, 158.0, 204.0], 0.86),
    (0.0, [100.0, 104.0, 160.0], 0.82),
];

/// A twister standing at `c`: a funnel `hgt` high that leans and turns, dust at its foot, things caught in it.
#[allow(clippy::too_many_arguments)]
fn funnel(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    c: W2,
    t: f64,
    seed: u64,
    hgt: f64,
    wide: f64,
    fade: f64,
    angry: bool,
) {
    let sd = seed as f64 * 1.7;
    let base = vfx::at(cam, c[0], c[1], 0.02);
    let top = vfx::at(cam, c[0], c[1], hgt);
    if base.ppu <= 0.0 || top.s.1 >= base.s.1 {
        return;
    }
    let z = base.z - 0.15;
    let spin = if angry { 13.0 } else { 8.0 };
    let rad = |hf: f64| (0.14 + 0.7 * dmath::pow(hf, 1.7)) * wide;
    let lean = |hf: f64| {
        base.ppu * 0.3 * hf * dmath::sin(hf * 3.0 - t * 3.4 + sd) + base.ppu * 0.1 * dmath::sin(hf * 9.0 + t * 6.0 + sd)
    };
    let bay = bf_picture::config::bayer_full();
    // ---- what it carries, behind the funnel
    let debris = |arr: &mut Img<f32>, front: bool| {
        for j in 0..18u64 {
            let hf = dmath::fmod(rnd(seed, j * 3) + t * (0.25 + 0.3 * rnd(seed, j * 3 + 1)), 1.0);
            let a = t * (spin * 0.8 + 3.0 * rnd(seed, j * 3 + 2)) + j as f64;
            let rr = rad(hf) * 1.2 + 0.06;
            let q = [c[0] + rr * dmath::cos(a), c[1] + rr * dmath::sin(a)];
            let (s, s2) = (
                vfx::at(cam, q[0], q[1], hf * hgt),
                vfx::at(
                    cam,
                    c[0] + rr * dmath::cos(a - 0.3),
                    c[1] + rr * dmath::sin(a - 0.3),
                    hf * hgt,
                ),
            );
            if (s.z < base.z) != front {
                continue;
            }
            let col = if j % 3 == 0 {
                BRASS
            } else if j % 3 == 1 {
                [236.0, 238.0, 250.0]
            } else {
                [70.0, 62.0, 96.0]
            };
            let off = lean(hf);
            vfx::seg(
                arr,
                depth,
                (s2.s.0 + off, s2.s.1),
                (s.s.0 + off, s.s.1),
                s.z,
                1.0,
                col,
                fade,
            );
        }
    };
    debris(arr, false);
    // ---- the stem, row by row from the floor up
    let (y0, y1) = (top.s.1.floor().max(0.0) as usize, (base.s.1.ceil() as usize).min(H - 1));
    for y in y0..=y1 {
        let hf = ((base.s.1 - y as f64) / (base.s.1 - top.s.1)).clamp(0.0, 1.0);
        let w = rad(hf) * (base.ppu + (top.ppu - base.ppu) * hf);
        let cx = base.s.0 + (top.s.0 - base.s.0) * hf + lean(hf);
        let (xa, xb) = (
            (cx - w - 1.0).floor().max(0.0) as usize,
            ((cx + w + 1.0).ceil() as usize).min(W - 1),
        );
        for x in xa..=xb {
            let u = (x as f64 + 0.5 - cx) / w;
            if u.abs() >= 1.0 + 1.0 / w || !vfx::shows(depth, x, y, z) {
                continue;
            }
            let b = bay.px(x, y)[0];
            let i = (y * W + x) * 3;
            let (col, a) = if u.abs() > 1.0 - 1.2 / w {
                ([40.0, 38.0, 84.0], 0.95)
            } else {
                let an = dmath::asin(u.clamp(-1.0, 1.0));
                // bands of cloud that wind up and round it
                let v = vfx::fbm3(an * 1.5 + t * spin * 0.8 + sd, hf * 7.0 - an * 1.1 + t * 1.6, sd);
                let streak = 0.5 + 0.5 * dmath::sin(an * 2.0 + hf * 15.0 - t * spin + sd);
                let val = 0.34 * (0.5 - 0.5 * u) + 0.3 * v + 0.5 * streak * (1.0 - u * u * 0.6) + 0.14 * (b - 0.5);
                let band = WIND.iter().find(|w| val >= w.0).unwrap_or(&WIND[3]);
                (band.1, band.2)
            };
            let a = a * fade;
            for ch in 0..3 {
                arr.data[i + ch] = (f64::from(arr.data[i + ch]) * (1.0 - a) + col[ch] * a) as f32;
            }
        }
    }
    // ---- its mouth, seen from above: arms of cloud winding in to a dark eye
    let rt = rad(1.0);
    let tc = (top.s.0 + lean(1.0), top.s.1);
    let (ex, ez) = (vfx::at(cam, c[0] + rt, c[1], hgt), vfx::at(cam, c[0], c[1] + rt, hgt));
    let (e1, e2) = (
        (ex.s.0 - top.s.0, ex.s.1 - top.s.1),
        (ez.s.0 - top.s.0, ez.s.1 - top.s.1),
    );
    let det = e1.0 * e2.1 - e1.1 * e2.0;
    if det.abs() > 1e-6 {
        let ext = (e1.0.abs() + e2.0.abs()).max(e1.1.abs() + e2.1.abs()) + 2.0;
        let (xa, xb) = (
            (tc.0 - ext).floor().max(0.0) as usize,
            ((tc.0 + ext).ceil() as usize).min(W - 1),
        );
        let (ya, yb) = (
            (tc.1 - ext).floor().max(0.0) as usize,
            ((tc.1 + ext).ceil() as usize).min(H - 1),
        );
        let zm = top.z - 0.6;
        let px_w = 1.6 / dmath::hypot(e1.0, e1.1).max(1.0);
        for y in ya..=yb {
            for x in xa..=xb {
                let (dx, dy) = (x as f64 + 0.5 - tc.0, y as f64 + 0.5 - tc.1);
                let (a, b2) = ((dx * e2.1 - dy * e2.0) / det, (dy * e1.0 - dx * e1.1) / det);
                let rho = dmath::hypot(a, b2);
                if rho >= 1.0 || !vfx::shows(depth, x, y, zm) {
                    continue;
                }
                let phi = dmath::atan2(b2, a);
                let b = bay.px(x, y)[0];
                let i = (y * W + x) * 3;
                let (col, al) = if rho > 1.0 - px_w {
                    ([40.0, 38.0, 84.0], 0.95)
                } else if rho < 0.17 {
                    ([30.0, 26.0, 66.0], 0.95)
                } else {
                    let arms = 0.5 + 0.5 * dmath::sin(phi * 3.0 + rho * 8.5 + t * spin + sd);
                    let v = vfx::fbm3(phi * 1.3 + t * spin * 0.4, rho * 5.0 - t * 2.0, sd);
                    let val =
                        0.62 * arms + 0.3 * v + 0.22 * rho - 0.3 * (0.32 - rho).max(0.0) / 0.15 + 0.14 * (b - 0.5);
                    let band = WIND.iter().find(|w| val >= w.0).unwrap_or(&WIND[3]);
                    (band.1, band.2)
                };
                let al = al * fade;
                for ch in 0..3 {
                    arr.data[i + ch] = (f64::from(arr.data[i + ch]) * (1.0 - al) + col[ch] * al) as f32;
                }
            }
        }
    }
    debris(arr, true);
    // ---- dust where it meets the floor
    let mut dust = Field::new();
    for j in 0..9u64 {
        let a = t * (spin * 0.55) + j as f64 * TAU / 9.0;
        let rr = (0.3 + 0.22 * dmath::sin(t * 3.0 + j as f64)) * wide;
        let s = vfx::at(
            cam,
            c[0] + rr * dmath::cos(a),
            c[1] + rr * dmath::sin(a),
            0.1 + 0.12 * rnd(seed, 90 + j),
        );
        dust.splat(s.s, 0.2 * wide * s.ppu, 0.5 * fade, s.z - 0.1);
    }
    vfx::smoke(arr, depth, &dust, t, [120.0, 112.0, 150.0], [214.0, 212.0, 236.0], 0.6);
}
