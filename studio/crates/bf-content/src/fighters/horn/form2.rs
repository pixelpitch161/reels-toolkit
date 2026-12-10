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
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{self, A, R_BALL as R};

use super::HornLook;
use super::vfx::{self, Field, Scorch, dirw, rnd};

type W2 = [f64; 2];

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
#[path = "form2_fire.rs"]
mod fire;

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
                });
            }
        }
    }
    (fire, smoke)
}

impl HornLook {
    /// The second form over the ring: the fire, in the scene's own depth.
    pub(super) fn r2_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if !f.in_fight {
            return;
        }
        self.flamethrower(p, f, arr, depth);
        self.r3_over(p, f, arr, depth);
        self.afterburner(p, f, arr, depth);
    }

    /// The flamethrower.
    fn flamethrower(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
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
        if let Some(j) = js.last() {
            if t - j.t < 0.08 {
                burning = j.on;
            }
        }
        // the rocket rip swings the same bell round: whichever moved last has it
        let rip = recent(p, k, t, 3.0)
            .filter(|e| matches!(e.kind.as_str(), "burner" | "burner_go" | "burner_off"))
            .map(|e| e.t)
            .last();
        let lit = match (on_t, off_t) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        let st = fire::State {
            burning,
            breath,
            on_t,
            off_t,
        };
        fire::draw(
            p,
            f,
            k,
            arr,
            depth,
            &js,
            &st,
            rip.is_none_or(|tr| lit.is_some_and(|tl| tl > tr)),
        );
    }

    /// The afterburner's flight: the rocket rip's dashes.
    fn afterburner(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let o = 1 - k;
        let me = f.fs[k].p;
        let foe = f.fs[o].p;
        let mut tell: Option<(f64, f64)> = None;
        let mut flying = false;
        let mut seen = false;
        let (mut lit, mut rip) = (f64::MIN, f64::MIN);
        for e in recent(p, k, t, 3.0) {
            match e.kind.as_str() {
                "flame_on" | "flame_off" => lit = e.t,
                "burner" => {
                    tell = Some((e.t, e.f(3)));
                    flying = false;
                    seen = true;
                    rip = e.t;
                }
                "burner_go" => {
                    flying = true;
                    seen = true;
                    rip = e.t;
                }
                "burner_off" => {
                    flying = false;
                    tell = None;
                    seen = true;
                    rip = e.t;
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
        for e in recent(p, k, t, 2.6).filter(|e| e.kind == "patch") {
            let (age, keep) = (t - e.t, e.f(5));
            if age > keep {
                continue;
            }
            let left = 1.0 - age / keep;
            let strength = ss(0.0, 0.1, age) * (left / 0.22).min(1.0);
            let c = [e.f(3), e.f(4)];
            standing_fire(&mut fld, Some(&mut sm), cam, c, t, seed_of(e, 0), 1.55, strength, None);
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
        let depth_r: &Img<f32> = depth;
        fire::smoke(arr, depth_r, &sm, t);
        fire::cel(arr, depth_r, &fld, (0.0, -30.0), t, 1.0, fire::Pal::Fire);
        let b = back_now.unwrap_or_else(|| unit(sub(me, foe)));
        let (a0, a1) = (
            vfx::at(cam, me[0], me[1], 0.6),
            vfx::at(cam, me[0] + b[0], me[1] + b[1], 0.6),
        );
        let flow = (a1.s.0 - a0.s.0, a1.s.1 - a0.s.1);
        fire::cel(arr, depth_r, &jet, flow, t, 1.0, fire::Pal::Jet);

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
                fire::line_px(arr, depth, s1.s, s0.s, s0.z, [238.0, 240.0, 255.0], 0.45 * (1.0 - ph));
            }
        }
        // ---- what it rams
        let i0 = p.ev_t.partition_point(|&te| te < t - 0.5);
        let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
        for e in &p.rec.events[i0..i1] {
            if e.kind == "hit" && e.who() == Some(k) && super::how(e) == "ram" {
                let c = [e.f(5), e.f(6)];
                let age = t - e.t;
                fire::sparks(arr, depth, cam, c, 0.6, age, seed_of(e, 3), 26, 7.0, None, 0.5);
                if age < 0.1 {
                    let a = vfx::at(cam, c[0], c[1], 0.6);
                    fire::star(arr, depth, a.s, a.z - 0.7, 8.0 + 12.0 * age / 0.1);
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
        if rip < lit {
            return;
        }
        let tip = fire::bell_on(arr, depth, cam, me, th, hot, 0.0, big);
        if let Some((t0, d)) = tell.filter(|(t0, d)| !flying && t - t0 < *d) {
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
            let depth: &Img<f32> = depth;
            fire::cel(arr, depth, &pf, (0.0, -10.0), t, 1.3, fire::Pal::Jet);
            fire::sparks(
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
                0.3,
            );
        }
        let _ = tip;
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
                    let w = (n / 24.0f64).min(1.0) * fl * fire::LAMP_K;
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
                    l.point(
                        scene::to_world(q[0], q[1], 0.7),
                        [1.3, 1.5, 2.4].map(|c| c * fl * 0.35),
                        1.2,
                    );
                }
                "patch" if age < e.f(5) => {
                    n_patch += 1;
                    if n_patch % 4 == 0 {
                        let left = (1.0 - age / e.f(5)).min(0.3) / 0.3;
                        l.point(
                            scene::to_world(e.f(3), e.f(4), 0.45),
                            [1.7, 0.7, 0.18].map(|c| c * fl * left * 0.4),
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
        for e in recent(p, k, t, 7.0) {
            let age = t - e.t;
            match e.kind.as_str() {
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
                // burnt floor in two hard steps, its edge broken by the noise
                let n = vfx::fbm3(x * 6.0, z * 6.0, 0.0);
                let v = s * (0.6 + 0.8 * n);
                let d = if v > 0.62 {
                    0.7
                } else if v > 0.3 {
                    0.84
                } else {
                    continue;
                };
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
                        let n = vfx::fbm3(c.sxp[j] * 7.0, c.szp[j] * 7.0, (t * 12.0).floor() / 4.0);
                        let v = s * (0.5 + n);
                        let v = if v > 0.7 {
                            0.8
                        } else if v > 0.35 {
                            0.4
                        } else {
                            continue;
                        };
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
}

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
