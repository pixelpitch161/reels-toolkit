//! The FRENCH HORN's second form in the picture (`bf_sim::brain::horn`): the flamethrower, and the afterburner's
//! flight that the rocket rip flies (its `burner`, `fx_jet`, `fx_bank` and `patch` events). Bold look only, drawn
//! from their events alone, so a form 1 fight (which sends none of them) looks as it always did. The specials are
//! in `form2_sp.rs`.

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
#[path = "form2_sp.rs"]
mod sp;

/// TRY-OUTS of the flamethrower's look (`BF_HORN_FL=RV1` .. `RV6`).
#[path = "form2_rv.rs"]
mod rv;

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
    /// The second form over the ring: the fire, in the scene's own depth.
    pub(super) fn r2_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if !f.in_fight {
            return;
        }
        self.flamethrower(p, f, arr, depth);
        self.afterburner(p, f, arr, depth);
    }

    /// The flamethrower.
    fn flamethrower(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let o = 1 - k;
        let js = jets(p, k, t, 1.6);
        let mut burning = false;
        let mut breath: Option<f64> = None;
        let mut seen = false;
        let (mut on_t, mut off_t) = (None, None);
        for e in recent(p, k, t, 3.0) {
            match e.kind.as_str() {
                "flame_on" => {
                    burning = true;
                    breath = None;
                    seen = true;
                    on_t = Some(e.t);
                }
                "flame_off" => {
                    burning = false;
                    breath = Some(e.t);
                    seen = true;
                    off_t = Some(e.t);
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
        if rv::on() {
            let st = rv::State {
                burning,
                breath,
                on_t,
                off_t,
            };
            rv::draw(rv::style(), p, f, k, arr, depth, &js, &st);
            self.r3_over(p, f, arr, depth);
            return;
        }
        let depth: &Img<f32> = depth;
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
                bands: &sp::BLUE,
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

    /// The afterburner's flight: the rocket rip's dashes.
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
                    let w = (n / 24.0f64).min(1.0) * fl * if rv::on() { rv::lamp_k() } else { 1.0 };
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
                _ => {}
            }
        }
    }

    /// What has burnt the floor: where, how wide, when, how long it shows, how strong.
    fn burns(&self, p: &PictureCtx, t: f64) -> Vec<(W2, f64, f64, f64, f64)> {
        let k = self.k;
        let mut out = Vec::new();
        let mut n_fl = 0;
        for e in recent(p, k, t, 7.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_fl" if age < 2.4 && !rv::on() => {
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
        if rv::on() && c.in_fight {
            rv::canvas(p, self.k, ic, c);
        }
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
        let mut tell: Option<(f64, f64)> = None;
        for e in recent(p, k, t, 5.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "burner" => tell = Some((e.t, e.f(3))),
                "burner_go" => {
                    tell = None;
                    if age < 0.36 {
                        let w = 1.0 - age / 0.36;
                        floor::ring(ic, c, me[0], me[1], 0.5 + 2.6 * age / 0.36, 0.12, [1.2, 0.9, 0.6], w);
                    }
                }
                _ => {}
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
                "fx_fl" if age < 0.04 && e.i(8) == 1 && !rv::on() => {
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
                _ => {}
            }
        }
    }
}

const SPARK_HOT: [V3; 3] = [[255.0, 250.0, 214.0], [255.0, 196.0, 70.0], [236.0, 96.0, 24.0]];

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
