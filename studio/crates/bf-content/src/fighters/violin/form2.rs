//! VIOLIN's second form in the picture (`bf_sim::brain::violin`, design `docs/studio/2026-12-09-violin-rework-design.md`):
//! the ring is the violin. Every effect comes from the violin itself: the bow (its pernambuco stick, white hair and
//! ebony frog), ropes that shiver when bowed, rosin dust, and the sound itself as rippling wavefronts. The bowed
//! stretch shivers on all three ropes, rosin smokes off the bow, and the note peels off as a wavefront that crosses
//! the ring. Drawn only for a fighter whose recording has `vl_pose` events (form 2); older fights draw as they did.
//! The three specials are drawn in `form2_sp.rs`.

#![allow(
    clippy::needless_range_loop,
    clippy::collapsible_if,
    clippy::manual_is_multiple_of,
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::collapsible_match
)]

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::{Event, Value};
use bf_picture::bold::floor;
use bf_picture::bold::{self as bd};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, FrameCtx, Payload};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{self, A, R_BALL as R, ROPE_Y};

use super::{FROG, HAIR, STICK_HI, TIP, ViolinLook};

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;

use vfx::{Field, P2};

#[path = "form2_sp.rs"]
mod form2_sp;

type W2 = [f64; 2];

const WHITE: V3 = [255.0, 252.0, 246.0];
const ROSIN: V3 = [255.0, 236.0, 200.0];
const GOLD: V3 = [255.0, 214.0, 120.0];

// the engine's numbers (bf_sim::brain::violin)
const WAVE_SPEED: f64 = 5.0;

/// The events of fighter `k` from `back` seconds ago up to `t`.
fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

/// The last event of `kind` at or before `t` (within `back`), and the first after it (within `ahead`).
fn around<'a>(
    p: &'a PictureCtx,
    k: usize,
    kind: &str,
    t: f64,
    back: f64,
    ahead: f64,
) -> (Option<&'a Event>, Option<&'a Event>) {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let im = p.ev_t.partition_point(|&te| te <= t).max(i0);
    let i1 = p.ev_t.partition_point(|&te| te <= t + ahead).max(im);
    let ev = &p.rec.events;
    let prev = ev[i0..im].iter().rev().find(|e| e.kind == kind && e.who() == Some(k));
    let next = ev[im..i1].iter().find(|e| e.kind == kind && e.who() == Some(k));
    (prev, next)
}

fn seed_of(e: &Event, n: u64) -> u64 {
    ((e.t * 1000.0).round() as u64).wrapping_mul(977).wrapping_add(n)
}

fn rnd(seed: u64, n: u64) -> f64 {
    vfx::rnd(seed, n)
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

fn add(a: W2, u: W2, s: f64) -> W2 {
    [a[0] + u[0] * s, a[1] + u[1] * s]
}

fn lerp(a: W2, b: W2, s: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]
}

fn perp(u: W2) -> W2 {
    [-u[1], u[0]]
}

fn dirw(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn dang(a: f64, b: f64) -> f64 {
    (b - a + PI).rem_euclid(TAU) - PI
}

fn mix(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

/// A wave's speed and style (`bf_sim::brain::violin::launch`; the first waves had neither: 5 and 0).
fn wave_of(e: &Event) -> (f64, i64) {
    let sp = if e.fields.len() > 5 { e.f(7) } else { WAVE_SPEED };
    let st = if e.fields.len() > 6 { e.i(8) } else { 0 };
    (sp, st)
}

/// How far a wave of style `st` goes before it is spent (the four that close stop in the middle).
fn wave_end(st: i64) -> f64 {
    if st == 2 { A + 0.05 } else { 2.0 * A + 0.4 }
}

fn is_hit(e: &Event, what: &str) -> bool {
    e.kind == "hit" && matches!(e.fields.get(5), Some(Value::Str(s)) if s == what)
}

/// The rope point at `along` on rope `ax`/`side`.
fn rope_pt(ax: usize, side: f64, along: f64) -> W2 {
    let mut q = [0.0; 2];
    q[ax] = side * A;
    q[1 - ax] = along;
    q
}

// ------------------------------------------------------------------ drawing in light

/// Light in a soft disc, `r` pixels.
fn glow(arr: &mut Img<f32>, depth: &Img<f32>, c: P2, r: f64, z: f64, col: V3, k: f64) {
    if !(c.0.is_finite() && c.1.is_finite()) || k <= 0.0 {
        return;
    }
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

/// A line of light `w` pixels wide with a soft edge.
fn beam(arr: &mut Img<f32>, depth: &Img<f32>, a: P2, b: P2, z: f64, w: f64, col: V3, k: f64) {
    let n = (dmath::hypot(b.0 - a.0, b.1 - a.1)).ceil().clamp(1.0, 900.0);
    let hw = (w * 0.5).max(0.5);
    let ri = hw.ceil() as i64;
    let mut last = (i64::MIN, i64::MIN);
    for j in 0..=(n as usize) {
        let s = j as f64 / n;
        let p = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
        let q = (p.0.floor() as i64, p.1.floor() as i64);
        if q == last {
            continue;
        }
        last = q;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let d = dmath::hypot(dx as f64, dy as f64) / (hw + 0.5);
                if d < 1.0 {
                    vfx::dot(
                        arr,
                        depth,
                        (p.0 + dx as f64, p.1 + dy as f64),
                        z,
                        col,
                        k * (1.0 - d * d) * 0.6,
                    );
                }
            }
        }
    }
}

/// A polyline of world points, as light.
fn path_light(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, pts: &[(W2, f64)], w: f64, col: V3, k: f64) {
    let ats: Vec<vfx::At> = pts.iter().map(|(q, y)| vfx::at(cam, q[0], q[1], *y)).collect();
    for j in 1..ats.len() {
        let z = ats[j - 1].z.min(ats[j].z) - 0.02;
        beam(arr, depth, ats[j - 1].s, ats[j].s, z, w, col, k);
    }
}

/// A polyline of world points, solid.
fn path_solid(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, pts: &[(W2, f64)], w: f64, col: V3, a: f64) {
    let ats: Vec<vfx::At> = pts.iter().map(|(q, y)| vfx::at(cam, q[0], q[1], *y)).collect();
    for j in 1..ats.len() {
        let z = ats[j - 1].z.min(ats[j].z) - 0.02;
        vfx::seg(arr, depth, ats[j - 1].s, ats[j].s, z, w, col, a);
    }
}

/// A world point's glow.
fn wglow(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, q: W2, y: f64, r_units: f64, col: V3, k: f64) {
    let a = vfx::at(cam, q[0], q[1], y);
    glow(arr, depth, a.s, (r_units * a.ppu).max(2.0), a.z - 0.05, col, k);
}

/// A burst of sparks from `c`, `age` seconds old: each a streak flying out and slowing.
fn sparks(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    c: W2,
    y: f64,
    age: f64,
    life: f64,
    n: u64,
    speed: f64,
    seed: u64,
    col: V3,
    dir: Option<(f64, f64)>,
) {
    if age < 0.0 || age > life {
        return;
    }
    for i in 0..n {
        let a = match dir {
            Some((a0, spread)) => a0 + (rnd(seed, i * 5) - 0.5) * 2.0 * spread,
            None => rnd(seed, i * 5) * TAU,
        };
        let v = speed * (0.45 + 0.75 * rnd(seed, i * 5 + 1));
        let l = rnd(seed, i * 5 + 2) * 0.5 + 0.5;
        if age > life * l {
            continue;
        }
        let s = |tt: f64| v * (1.0 - dmath::exp(-3.0 * tt)) / 3.0;
        let u = dirw(a);
        let up = 0.5 * rnd(seed, i * 5 + 3);
        let d1 = s(age);
        let d0 = s((age - 0.05).max(0.0));
        let h = |d: f64| y + up * d - 1.2 * age * age;
        let p1 = vfx::at(cam, c[0] + u[0] * d1, c[1] + u[1] * d1, h(d1).max(0.02));
        let p0 = vfx::at(cam, c[0] + u[0] * d0, c[1] + u[1] * d0, h(d0).max(0.02));
        let k = 1.0 - age / (life * l);
        vfx::streak(arr, depth, p0.s, p1.s, p1.z - 0.05, col, 1.1 * k);
        vfx::dot(arr, depth, p1.s, p1.z - 0.05, WHITE, 0.6 * k);
    }
}

/// Rosin dust: pale motes that leave `src(t)` and drift up, out and away.
fn rosin(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    t: f64,
    t0: f64,
    t1: f64,
    src: &dyn Fn(f64) -> (W2, f64),
    drift: W2,
    seed: u64,
    rate: f64,
) {
    let life = 0.55;
    let i_a = ((t - life).max(t0) * rate).floor() as i64;
    let i_b = (t.min(t1) * rate).floor() as i64;
    for i in i_a..=i_b {
        let tb = i as f64 / rate;
        if tb < t0 || tb > t1 || tb > t {
            continue;
        }
        let age = t - tb;
        if age > life {
            continue;
        }
        let s = seed.wrapping_add(i as u64 * 31);
        let (q, y) = src(tb);
        let sp = 0.35 + 0.5 * rnd(s, 1);
        let a = rnd(s, 2) * TAU;
        let wob = [dmath::cos(a) * 0.25, dmath::sin(a) * 0.25];
        let d = age * sp;
        let p = [q[0] + (drift[0] + wob[0]) * d, q[1] + (drift[1] + wob[1]) * d];
        let at = vfx::at(cam, p[0], p[1], y + 0.55 * age + 0.1 * rnd(s, 3));
        let k = (1.0 - age / life) * (0.5 + 0.5 * rnd(s, 4));
        let r = if rnd(s, 5) > 0.7 { 1.6 } else { 1.0 };
        glow(arr, depth, at.s, r * 1.6, at.z - 0.05, ROSIN, 0.55 * k);
        vfx::pix(arr, depth, at.s, at.z - 0.05, ROSIN, 0.8 * k);
    }
}

/// A string of world points from `a` to `b` at heights `ya`, `yb`, shivering: `n` loops of a standing wave of
/// amplitude `amp` sideways (in the floor's plane), at `hz`.
fn shiver(a: W2, ya: f64, b: W2, yb: f64, n: f64, amp: f64, ph: f64, steps: usize) -> Vec<(W2, f64)> {
    let u = unit(sub(b, a));
    let nn = perp(u);
    (0..=steps)
        .map(|j| {
            let s = j as f64 / steps as f64;
            let d = amp * dmath::sin(PI * n * s) * dmath::cos(ph);
            (add(lerp(a, b, s), nn, d), ya + (yb - ya) * s)
        })
        .collect()
}

/// A shivering string drawn as it looks to the eye: the blur of its swing, faint, and the string itself, bright.
fn string_lit(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    a: W2,
    ya: f64,
    b: W2,
    yb: f64,
    n: f64,
    amp: f64,
    t: f64,
    hz: f64,
    col: V3,
    k: f64,
) {
    if amp > 0.004 {
        // the blur of the swing: a lens of light between the two extremes
        for j in 0..5 {
            let f = -1.0 + 0.5 * j as f64;
            let env = shiver(a, ya, b, yb, n, amp * f, 0.0, 28);
            path_light(arr, depth, cam, &env, 1.6, col, (0.16 + 0.1 * (1.0 - f.abs())) * k);
        }
        for sgn in [-1.0, 1.0] {
            let env = shiver(a, ya, b, yb, n, amp * sgn, 0.0, 28);
            path_solid(arr, depth, cam, &env, 1.0, col, 0.45 * k.min(1.0));
        }
    }
    let now = shiver(a, ya, b, yb, n, amp, t * hz * TAU, 36);
    path_light(arr, depth, cam, &now, 5.0, col, 0.45 * k);
    path_solid(arr, depth, cam, &now, 2.0, WHITE, (0.9 * k).min(1.0));
}

// ------------------------------------------------------------------ the bow, solid

/// The bow as a solid thing: the frog at `a`, pointing along `d`, `blen` long, at height `y`, its hair on side `sd`.
fn bow(fr: &mut Frame, cam: &Cam, a: W2, d: W2, blen: f64, y: f64, sd: f64) {
    let nrm = [-d[1] * sd, d[0] * sd];
    let wp = |r: f64, w: f64, lift: f64| {
        scene::to_world(a[0] + d[0] * r + nrm[0] * w, a[1] + d[1] * r + nrm[1] * w, y + lift)
    };
    let quad = |p: [(f64, f64); 4], lift: f64| p.map(|(r, w)| wp(r, w, lift));
    let r1 = blen;
    bd::outlined_poly(
        fr,
        cam,
        &quad([(0.2, 0.10), (r1 - 0.08, 0.07), (r1 - 0.08, 0.15), (0.2, 0.19)], 0.0),
        HAIR,
    );
    bd::outlined_poly(
        fr,
        cam,
        &quad([(0.0, -0.055), (r1, -0.04), (r1, 0.04), (0.0, 0.055)], 0.012),
        STICK_HI,
    );
    bd::outlined_poly(
        fr,
        cam,
        &quad([(0.02, -0.07), (0.28, -0.07), (0.26, 0.23), (0.05, 0.23)], 0.02),
        FROG,
    );
    bd::outlined_poly(
        fr,
        cam,
        &quad(
            [
                (r1 - 0.18, -0.06),
                (r1 + 0.04, -0.06),
                (r1 + 0.04, 0.17),
                (r1 - 0.11, 0.17),
            ],
            0.02,
        ),
        TIP,
    );
    bd::blob(fr, cam, wp(0.15, 0.08, 0.04), 0.04, [226.0, 236.0, 255.0]);
}

// ------------------------------------------------------------------ what the bow is doing

#[derive(Clone, Copy)]
struct Pose {
    th: f64,
    mode: i64,
    a: f64,
}

fn pose(p: &PictureCtx, k: usize, t: f64) -> Option<Pose> {
    let (a, b) = around(p, k, "vl_pose", t, 0.12, 0.06);
    let a = a?;
    let pa = Pose {
        th: a.f(3),
        mode: a.i(4),
        a: a.f(5),
    };
    if let Some(b) = b {
        if b.i(4) == pa.mode && b.t > a.t {
            let s = ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0);
            return Some(Pose {
                th: pa.th + dang(pa.th, b.f(3)) * s,
                mode: pa.mode,
                a: pa.a + (b.f(5) - pa.a) * s,
            });
        }
    }
    Some(pa)
}

pub(super) enum LabItem {
    /// The bow in the Violin's hands.
    Held,
}

impl ViolinLook {
    /// Whether this fight's VIOLIN fights with a round-1 try-out.
    pub(super) fn lab_on(p: &PictureCtx, k: usize) -> bool {
        p.rec.events.iter().any(|e| e.kind == "vl_pose" && e.who() == Some(k))
    }

    pub(super) fn lab_items_ball(&self, _p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let k = self.k;
        let st = &f.fs[k];
        if st.shattered {
            return Vec::new();
        }
        let d = f.cam.depth(&[scene::to_world(st.p[0], st.p[1], R)])[0] - 0.3;
        vec![(d, Box::new(LabItem::Held))]
    }

    pub(super) fn lab_draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, it: &LabItem) {
        let (k, t) = (self.k, f.t);
        let cam = f.cam;
        let st = &f.fs[k];
        let me = st.p;
        let blen = st.blen.max(1.3);
        match it {
            LabItem::Held => {
                let Some(ps) = pose(p, k, t).filter(|_| f.in_fight) else {
                    let d = dirw(st.th);
                    bow(fr, cam, add(me, d, R * 0.86), d, blen, R, st.sd);
                    return;
                };
                let u = dirw(ps.th);
                match ps.mode {
                    // on a rope: the bow lies along it, its hair on the string, trailing the Violin
                    1 => {
                        if let Some(s) = self.stroke_at(p, t) {
                            let along = me[1 - s.ax];
                            let a = rope_pt(s.ax, s.side, along);
                            let back = if s.s1 > s.s0 { -1.0 } else { 1.0 };
                            let mut d = [0.0; 2];
                            d[1 - s.ax] = back;
                            let a = add(a, [0.0, 0.0], 0.0);
                            bow(fr, cam, add(a, d, -0.18), d, blen, ROPE_Y[1] + 0.03, -s.side);
                        }
                    }
                    // the slingshot: the bow held back on the run, then out ahead like a lance
                    7 => {
                        let reach = if ps.a >= 2.0 { 0.25 } else { -0.15 };
                        bow(fr, cam, add(me, u, R * 0.7 + reach), u, blen, R + 0.05, 1.0);
                    }
                    // the tremolo and the strain: the bow along the rope, sawing short and fast
                    9 => {
                        let ax = if me[0].abs() >= me[1].abs() { 0 } else { 1 };
                        let side = if me[ax] >= 0.0 { 1.0 } else { -1.0 };
                        let c = rope_pt(ax, side, me[1 - ax]);
                        let mut d = [0.0; 2];
                        d[1 - ax] = 1.0;
                        bow(
                            fr,
                            cam,
                            add(c, d, -blen * 0.5 + 0.18 * ps.a),
                            d,
                            blen,
                            ROPE_Y[1] + 0.03,
                            -side,
                        );
                    }
                    _ => bow(fr, cam, add(me, u, R * 0.86), u, blen, R, 1.0),
                }
            }
        }
    }

    // ------------------------------------------------------------ BA1 lookups

    fn stroke_at(&self, p: &PictureCtx, t: f64) -> Option<Stroke> {
        let (e, _) = around(p, self.k, "vl_stroke", t, 2.0, 0.0);
        let e = e?;
        let s = Stroke {
            ax: e.i(3) as usize,
            side: e.f(4),
            s0: e.f(5),
            s1: e.f(6),
            t0: e.t,
            dur: e.f(7),
        };
        (t < s.t0 + s.dur + 0.02).then_some(s)
    }

    // ------------------------------------------------------------ over the ring

    pub(super) fn lab_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if !f.in_fight {
            return;
        }
        self.ba1_over(p, f, arr, depth);
        self.r2_over(p, f, arr, depth);
    }

    /// BA1: the shivering ropes, the rosin, the wavefront.
    fn ba1_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.6));
        let cam = f.cam;
        let col = p.col[k];
        for e in recent(p, k, t, 3.0) {
            match e.kind.as_str() {
                "vl_stroke" => {
                    let (ax, side, s0, s1, dur) = (e.i(3) as usize, e.f(4), e.f(5), e.f(6), e.f(7));
                    let age = t - e.t;
                    let ring_out = 0.7;
                    if age > dur + ring_out {
                        continue;
                    }
                    let q = (age / dur).clamp(0.0, 1.0);
                    let cur = s0 + (s1 - s0) * q;
                    let (lo, hi) = (s0.min(cur), s0.max(cur));
                    if hi - lo < 0.05 {
                        continue;
                    }
                    // the bowed stretch shivers, louder as the stroke goes on, then rings out
                    let k_on = if age < dur {
                        0.45 + 0.55 * q
                    } else {
                        1.0 - (age - dur) / ring_out
                    };
                    for (j, &y) in ROPE_Y.iter().enumerate() {
                        let n = [3.0, 1.0, 2.0][j];
                        let amp = (0.09 + 0.07 * (hi - lo) / 3.0) * k_on;
                        let mut a = rope_pt(ax, side, lo);
                        let mut b = rope_pt(ax, side, hi);
                        a[ax] -= side * 0.01;
                        b[ax] -= side * 0.01;
                        string_lit(arr, depth, cam, a, y, b, y, n, amp, t, [29.0, 23.0, 26.0][j], col, k_on);
                    }
                    // rosin smoking off the hair where it bites
                    let src = move |tb: f64| {
                        let qq = ((tb - e.t) / dur).clamp(0.0, 1.0);
                        (rope_pt(ax, side, s0 + (s1 - s0) * qq), ROPE_Y[1])
                    };
                    let mut drift = [0.0; 2];
                    drift[ax] = -side * 0.6;
                    rosin(arr, depth, cam, t, e.t, e.t + dur, &src, drift, seed_of(e, 7), 70.0);
                    // the contact glows
                    if age < dur {
                        let c = rope_pt(ax, side, cur);
                        wglow(arr, depth, cam, c, ROPE_Y[1], 0.32, mix(col, WHITE, 0.6), 0.6);
                        wglow(arr, depth, cam, c, ROPE_Y[1], 0.12, WHITE, 0.8);
                    }
                }
                "vl_wave" => {
                    let (ax, side, lo, hi) = (e.i(3) as usize, e.f(4), e.f(5), e.f(6));
                    let (speed, st) = wave_of(e);
                    let age = t - e.t;
                    let d = age * speed;
                    let end = wave_end(st);
                    if d > end || age < 0.0 {
                        continue;
                    }
                    let fade = (1.0 - ss(end - 0.6, end, d)) * (0.55 + 0.45 * ss(0.0, 0.2, age));
                    // by style: how tall, how bright, how many echoes, how much it bulges
                    let (tall, bright, echoes, bulge_k) = match st {
                        1 => (0.45, 0.6, 1, 0.2),
                        2 => (1.25, 1.0, 3, 0.0),
                        _ => (1.0, 1.0, 3, 0.35),
                    };
                    // the front bulges ahead in the middle, as a wave from a bowed stretch does; a curtain of light
                    // from the floor up, brightest at its foot, and two fainter echoes behind it
                    let (mid, halfspan) = (0.5 * (lo + hi), 0.5 * (hi - lo) + 0.35);
                    let front = |along: f64, back: f64| -> f64 {
                        let r = ((along - mid) / halfspan).clamp(-1.0, 1.0);
                        let bulge = bulge_k * (1.0 - r * r);
                        side * A - side * (d - back + bulge).max(0.0)
                    };
                    let col_w = col;
                    for (j, (back, kk)) in [(0.0, 1.0), (0.38, 0.5), (0.74, 0.25)]
                        .into_iter()
                        .take(echoes)
                        .enumerate()
                    {
                        if d - back < 0.0 {
                            continue;
                        }
                        let steps = 44;
                        let (l0, l1) = if st >= 2 { (lo, hi) } else { (lo - 0.3, hi + 0.3) };
                        let line = |y: f64, shimmer: f64| -> Vec<(W2, f64)> {
                            (0..=steps)
                                .map(|i| {
                                    let s = i as f64 / steps as f64;
                                    let along = l0 + (l1 - l0) * s;
                                    let mut q = [0.0; 2];
                                    q[ax] = front(along, back);
                                    q[1 - ax] = along;
                                    (q, y * tall + shimmer * dmath::sin(along * 4.0 + t * 14.0))
                                })
                                .collect()
                        };
                        let rows: &[(f64, f64, f64)] = if j == 0 {
                            &[
                                (0.04, 6.0, 0.7),
                                (0.22, 4.0, 0.5),
                                (0.42, 3.0, 0.36),
                                (0.64, 2.5, 0.24),
                                (0.86, 2.0, 0.14),
                            ]
                        } else {
                            &[(0.04, 3.5, 0.6), (0.3, 2.0, 0.3)]
                        };
                        let nrow = if st == 1 { 3 } else { rows.len() };
                        for &(y, w, a) in &rows[..nrow] {
                            let w = if st == 1 { w * 0.6 } else { w };
                            path_light(
                                arr,
                                depth,
                                cam,
                                &line(y, 0.03),
                                w,
                                mix(col_w, WHITE, 0.35),
                                a * kk * fade * bright,
                            );
                        }
                        if j == 0 {
                            path_solid(arr, depth, cam, &line(0.04, 0.0), 2.0, WHITE, 0.85 * fade * bright);
                            path_solid(
                                arr,
                                depth,
                                cam,
                                &line(0.22, 0.03),
                                1.0,
                                mix(col, WHITE, 0.6),
                                0.6 * fade * bright,
                            );
                        }
                    }
                    // the air bends behind the front
                    let mut hz = Field::new();
                    let nh = if st == 1 { 4 } else { 10 };
                    for i in 0..nh {
                        let along = lo + (hi - lo) * (i as f64 + 0.5) / nh as f64;
                        let mut q = [0.0; 2];
                        q[ax] = side * A - side * (d - 0.25).max(0.0);
                        q[1 - ax] = along;
                        let a = vfx::at(cam, q[0], q[1], 0.4 * tall);
                        hz.oval(a.s, 0.4 * a.ppu, 0.5 * a.ppu * tall, 0.8 * fade, a.z);
                    }
                    vfx::haze(arr, &hz, t, 2.5);
                    // the motes it carries: rosin swept up by the sound
                    let motes = if st == 1 { 4 } else { 14 };
                    for i in 0..motes {
                        let s = seed_of(e, 100 + i);
                        let along = lo + (hi - lo) * rnd(s, 1);
                        let lag = 0.15 + 0.5 * rnd(s, 2);
                        let mut q = [0.0; 2];
                        q[ax] = side * A - side * (d - lag).max(0.0);
                        q[1 - ax] = along + 0.1 * dmath::sin(t * 9.0 + i as f64);
                        let a = vfx::at(cam, q[0], q[1], (0.15 + 0.6 * rnd(s, 3)) * tall);
                        vfx::dot(arr, depth, a.s, a.z - 0.05, ROSIN, 0.7 * fade * (1.0 - lag));
                    }
                }
                "vl_wave_hit" => {
                    let age = t - e.t;
                    let c = [e.f(3), e.f(4)];
                    sparks(
                        arr,
                        depth,
                        cam,
                        c,
                        0.6,
                        age,
                        0.4,
                        18,
                        7.0,
                        seed_of(e, 3),
                        mix(col, WHITE, 0.5),
                        None,
                    );
                    if age < 0.18 {
                        wglow(
                            arr,
                            depth,
                            cam,
                            c,
                            0.6,
                            1.3,
                            mix(col, WHITE, 0.6),
                            0.8 * (1.0 - age / 0.18),
                        );
                    }
                }
                _ => {}
            }
        }
    }

    // ------------------------------------------------------------ the floor's own light

    pub(super) fn lab_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko + 0.5));
        let col = p.col[k];
        let tint = col.map(|v| v / 255.0 * 1.3 + 0.4);
        let white = [1.6, 1.55, 1.7];
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                // BA1: the floor under the bowed stretch glows; the wave crosses as a band of light
                "vl_stroke" => {
                    let (ax, side, s0, s1, dur) = (e.i(3) as usize, e.f(4), e.f(5), e.f(6), e.f(7));
                    if age > dur + 0.5 {
                        continue;
                    }
                    let q = (age / dur).clamp(0.0, 1.0);
                    let cur = s0 + (s1 - s0) * q;
                    let k_on = if age < dur {
                        0.5 + 0.5 * q
                    } else {
                        1.0 - (age - dur) / 0.5
                    };
                    let a = rope_pt(ax, side, s0.min(cur));
                    let b = rope_pt(ax, side, s0.max(cur));
                    let mut ai = a;
                    let mut bi = b;
                    ai[ax] -= side * 0.2;
                    bi[ax] -= side * 0.2;
                    floor::lane(ic, c, ai, bi, 0.3, tint, 0.35 * k_on);
                }
                "vl_wave" => {
                    let (ax, side, lo, hi) = (e.i(3) as usize, e.f(4), e.f(5), e.f(6));
                    let (speed, st) = wave_of(e);
                    let d = age * speed;
                    let end = wave_end(st);
                    if d > end {
                        continue;
                    }
                    let fade = (1.0 - ss(end - 0.6, end, d)) * if st == 1 { 0.45 } else { 1.0 };
                    let bulge_k = match st {
                        1 => 0.2,
                        2 | 3 => 0.0,
                        _ => 0.35,
                    };
                    for (j, light) in ic.iter_mut().enumerate() {
                        let pos = [c.sxp[j], c.szp[j]];
                        let along = pos[1 - ax];
                        if along < lo - 0.4 || along > hi + 0.4 {
                            continue;
                        }
                        let edge = 1.0 - ss(0.0, 0.4, (lo - along).max(along - hi));
                        let dist_in = side * A - pos[ax];
                        let rr = ((along - 0.5 * (lo + hi)) / (0.5 * (hi - lo) + 0.35)).clamp(-1.0, 1.0);
                        let dd = (dist_in * side) - d - bulge_k * (1.0 - rr * rr);
                        // a bright crest, and the wake behind it rippling out
                        let crest = 1.4 * (1.0 - dd.abs() / 0.14).max(0.0);
                        let wake = if dd < 0.0 && dd > -0.9 {
                            0.35 * (1.0 + dd / 0.9) * (0.5 + 0.5 * dmath::cos(dd * 22.0))
                        } else {
                            0.0
                        };
                        let v = (crest + wake) * edge * fade;
                        if v > 0.01 {
                            for ch in 0..3 {
                                light[ch] += v * (tint[ch] * 0.6 + white[ch] * 0.4 * crest);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        self.r2_canvas(p, ic, c);
    }

    // ------------------------------------------------------------ lamps

    pub(super) fn lab_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        let k = self.k;
        let t = t.min(p.t_ko);
        let col = p.col[k].map(|v| v / 255.0);
        let lamp = |l: &mut Lights, q: W2, y: f64, s: f64, r: f64| {
            let s = 0.4 * s;
            l.point(
                scene::to_world(q[0], q[1], y),
                [col[0] * s + 0.3 * s, col[1] * s + 0.3 * s, col[2] * s + 0.4 * s],
                r * 0.8,
            );
        };
        for e in recent(p, k, t, 2.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "vl_stroke" if age < e.f(7) => {
                    let q = age / e.f(7);
                    let along = e.f(5) + (e.f(6) - e.f(5)) * q;
                    lamp(l, rope_pt(e.i(3) as usize, e.f(4), along), 0.9, 1.4, 1.2);
                }
                "vl_wave" if wave_of(e).1 != 1 => {
                    let d = age * wave_of(e).0;
                    if d < wave_end(wave_of(e).1) - 0.4 {
                        let (ax, side) = (e.i(3) as usize, e.f(4));
                        let mut q = [0.0; 2];
                        q[ax] = side * A - side * d;
                        q[1 - ax] = 0.5 * (e.f(5) + e.f(6));
                        lamp(l, q, 0.5, 1.6, 1.6);
                    }
                }
                _ => {}
            }
        }
        self.r2_light(p, l, t);
    }

    // ------------------------------------------------------------ bloom

    pub(super) fn lab_glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let col = p.col[k];
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        for e in recent(p, k, t, 0.5) {
            let age = t - e.t;
            match e.kind.as_str() {
                "vl_wave_hit" if age < 0.25 => {
                    let s = scr([e.f(3), e.f(4)], 0.6);
                    fr.glow(s.0, s.1, 40.0, mix(col, WHITE, 0.6), 0.8 * (1.0 - age / 0.25));
                }
                "vl_stroke" if age < e.f(7) => {
                    let q = age / e.f(7);
                    let along = e.f(5) + (e.f(6) - e.f(5)) * q;
                    let s = scr(rope_pt(e.i(3) as usize, e.f(4), along), ROPE_Y[1]);
                    fr.glow(s.0, s.1, 18.0, mix(col, WHITE, 0.5), 0.35);
                }
                _ => {}
            }
        }
        self.r2_glows(p, f, fr);
    }

    pub(super) fn lab_rope_events(&self, p: &PictureCtx) -> Vec<bf_picture::ring::ropes::RopeEv> {
        self.r2_rope_events(p)
    }

    pub(super) fn lab_shake(e: &Event) -> Option<f64> {
        if is_hit(e, "wave") {
            return Some(1.2);
        }
        Self::r2_shake(e)
    }
}

#[derive(Clone, Copy)]
struct Stroke {
    ax: usize,
    side: f64,
    s0: f64,
    s1: f64,
    #[allow(dead_code)]
    t0: f64,
    #[allow(dead_code)]
    dur: f64,
}

#[allow(dead_code)]
fn screen_ok(q: P2) -> bool {
    q.0 >= 0.0 && q.1 >= 0.0 && q.0 < W as f64 && q.1 < H as f64
}
