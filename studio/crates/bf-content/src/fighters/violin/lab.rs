//! VIOLIN's rework, round 1, in the picture: the six standard attacks of `bf_sim::brain::violin`, each drawn as it
//! would look in the app. Every effect comes from the violin itself: the bow (its pernambuco stick, white hair and
//! ebony frog), strings that shiver when bowed, rosin dust, and the sound itself as rippling wavefronts.
//!
//! - BA1: the ring's ropes are strings. The bowed stretch shivers on all three ropes, rosin smokes off the bow,
//!   and the note peels off as a wavefront that crosses the ring.
//! - BA2: a string shot from the bow's tip, a loop round the enemy, the bow sawing across it, the snap.
//! - BA3: a held note as rings of sound down a narrow beam; the enemy rings like glass, cracks, and shatters.
//! - BA4: the bow bent into an archer's bow, a glowing arrow, the twang, an arrow quivering in the rope.
//! - BA5: the bow thrown spinning, skipping on the floor with a ripple at each touch, and curving home.
//! - BA6: the bow as a foil: en garde, the lunge's flash, the parry's clash.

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
use bf_picture::bold::{self as bd, INK};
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

#[path = "lab2.rs"]
mod lab2;

type W2 = [f64; 2];

const WHITE: V3 = [255.0, 252.0, 246.0];
const ROSIN: V3 = [255.0, 236.0, 200.0];
const GLASS: V3 = [196.0, 238.0, 255.0];
const GLASS_DK: V3 = [70.0, 120.0, 168.0];
const GOLD: V3 = [255.0, 214.0, 120.0];

// the engine's numbers (bf_sim::brain::violin)
const WAVE_SPEED: f64 = 5.0;
const SKIP_R: f64 = 0.55;
const LUNGE_REACH: f64 = 2.9;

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

/// A strip along `pts` (world points with heights), `hw` wide either side, outlined.
fn strip(fr: &mut Frame, cam: &Cam, pts: &[(W2, f64)], hw: &dyn Fn(f64) -> f64, col: V3) {
    if pts.len() < 2 {
        return;
    }
    let n = pts.len();
    let mut l = Vec::with_capacity(2 * n);
    let mut r = Vec::with_capacity(n);
    for j in 0..n {
        let (q, y) = pts[j];
        let tg = unit(sub(pts[(j + 1).min(n - 1)].0, pts[j.saturating_sub(1)].0));
        let nn = perp(tg);
        let w = hw(j as f64 / (n - 1) as f64);
        l.push(scene::to_world(q[0] + nn[0] * w, q[1] + nn[1] * w, y));
        r.push(scene::to_world(q[0] - nn[0] * w, q[1] - nn[1] * w, y));
    }
    r.reverse();
    l.extend(r);
    bd::outlined_poly(fr, cam, &l, col);
}

/// The bow bent into an archer's bow in front of the ball at `me`, aiming along `u`, drawn `q` (0 to 1): its
/// limbs, its hair pulled back as the bowstring, and the arrow on it.
fn longbow(fr: &mut Frame, cam: &Cam, me: W2, u: W2, q: f64, arrow: bool, col: V3) {
    let n = perp(u);
    let c = add(me, u, R + 0.62);
    let y = R + 0.05;
    let half = 0.9;
    let bend = 0.12 + 0.3 * q;
    let limb = |s: f64| -> W2 { add(add(c, n, half * s), u, -bend * s * s) };
    let pts: Vec<(W2, f64)> = (0..=16).map(|j| (limb(-1.0 + 2.0 * j as f64 / 16.0), y)).collect();
    let nock = add(c, u, -(0.12 + 0.5 * q));
    let (t1, t2) = (limb(-1.0), limb(1.0));
    // the bowstring: the bow's own hair
    let w = |q: W2| scene::to_world(q[0], q[1], y);
    fr.line(cam, &[w(t1), w(nock), w(t2)], INK, 3);
    fr.line(cam, &[w(t1), w(nock), w(t2)], HAIR, 1);
    strip(
        fr,
        cam,
        &pts,
        &|s| 0.06 * (1.0 - 0.45 * (2.0 * s - 1.0).abs()),
        STICK_HI,
    );
    // the grip: the frog wrapped at the middle
    let g = [add(c, n, -0.12), add(c, n, 0.12)];
    strip(fr, cam, &[(g[0], y + 0.01), (g[1], y + 0.01)], &|_| 0.08, FROG);
    // the tips
    for s in [-1.0, 1.0] {
        bd::blob(fr, cam, w(limb(s)), 0.05, TIP);
    }
    if arrow {
        arrow_solid(fr, cam, nock, u, y + 0.02, col, 1.25);
    }
}

/// An arrow from its nock at `a` along `u`.
fn arrow_solid(fr: &mut Frame, cam: &Cam, a: W2, u: W2, y: f64, col: V3, l: f64) {
    let n = perp(u);
    let w = |q: W2, dy: f64| scene::to_world(q[0], q[1], y + dy);
    let tip = add(a, u, l);
    // shaft
    strip(
        fr,
        cam,
        &[(a, y), (add(a, u, l - 0.2), y)],
        &|_| 0.028,
        [232.0, 214.0, 178.0],
    );
    // head: a bright, faceted point
    let hb = add(a, u, l - 0.24);
    bd::outlined_poly(
        fr,
        cam,
        &[
            w(add(hb, n, 0.1), 0.0),
            w(tip, 0.02),
            w(add(hb, n, -0.1), 0.0),
            w(add(hb, u, 0.06), 0.03),
        ],
        mix(col, WHITE, 0.55),
    );
    // fletching: three tufts of bow hair
    for (s, off) in [(1.0, 0.0), (-1.0, 0.0)] {
        let f0 = add(a, u, 0.04 + off);
        bd::outlined_poly(
            fr,
            cam,
            &[
                w(f0, 0.0),
                w(add(f0, u, 0.28), 0.0),
                w(add(add(f0, u, 0.06), n, 0.11 * s), 0.0),
            ],
            HAIR,
        );
    }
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

/// The bow skipping over the floor: where it is, and how high, at `t`.
fn thrown(p: &PictureCtx, k: usize, t: f64) -> Option<(W2, f64, f64)> {
    let (a, b) = around(p, k, "vl_fx_bow", t, 0.08, 0.06);
    let a = a?;
    let (mut q, mut ph) = ([a.f(3), a.f(4)], a.f(5));
    if let Some(b) = b {
        let s = ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0);
        if (b.f(5) >= 0.0) == (ph >= 0.0) {
            q = lerp(q, [b.f(3), b.f(4)], s);
            ph += (b.f(5) - ph) * s;
        }
    }
    let y = if ph >= 0.0 {
        // four low hops: it touches the floor at each whole number
        let fr = ph - ph.floor();
        0.12 + 0.62 * dmath::sin(PI * fr) * (1.0 - 0.12 * ph.floor())
    } else {
        0.55 + 0.25 * dmath::sin(PI * (-ph))
    };
    Some((q, y, ph))
}

pub(super) enum LabItem {
    /// The bow in the Violin's hands.
    Held,
    /// The bow in the air.
    Thrown,
}

impl ViolinLook {
    /// Whether this fight's VIOLIN fights with a round-1 try-out.
    pub(super) fn lab_on(p: &PictureCtx, k: usize) -> bool {
        p.rec.events.iter().any(|e| e.kind == "vl_pose" && e.who() == Some(k))
    }

    pub(super) fn lab_items_ball(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let k = self.k;
        let st = &f.fs[k];
        if st.shattered {
            return Vec::new();
        }
        let d = f.cam.depth(&[scene::to_world(st.p[0], st.p[1], R)])[0] - 0.3;
        let mut out: Vec<(f64, Payload)> = vec![(d, Box::new(LabItem::Held))];
        if f.in_fight {
            if let Some((q, y, _)) = thrown(p, k, f.t) {
                let dd = f.cam.depth(&[scene::to_world(q[0], q[1], y)])[0];
                out.push((dd, Box::new(LabItem::Thrown)));
            }
        }
        out
    }

    pub(super) fn lab_draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, it: &LabItem) {
        let (k, t) = (self.k, f.t);
        let cam = f.cam;
        let st = &f.fs[k];
        let me = st.p;
        let blen = st.blen.max(1.3);
        let col = p.col[k];
        match it {
            LabItem::Thrown => {
                if let Some((q, y, ph)) = thrown(p, k, t) {
                    let spin = t * if ph >= 0.0 { 26.0 } else { -20.0 };
                    let d = dirw(spin);
                    bow(fr, cam, add(q, d, -blen * 0.5), d, blen, y, 1.0);
                }
            }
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
                    // the string: the bow saws across it close to the Violin
                    2 => {
                        if self.tied_at(p, t) {
                            let n = perp(u);
                            let c = add(me, u, R + 0.38);
                            let saw = 0.5 * dmath::sin(t * TAU * 2.4);
                            bow(fr, cam, add(c, n, -(blen * 0.5 + saw)), n, blen, R + 0.06, 1.0);
                        } else {
                            bow(fr, cam, add(me, u, R * 0.86), u, blen, R, 1.0);
                        }
                    }
                    3 => {
                        let arrow = !self.loosed_recently(p, t);
                        longbow(fr, cam, me, u, if arrow { ps.a } else { 0.0 }, arrow, col);
                    }
                    4 => {}
                    // the slingshot: the bow held back on the run, then out ahead like a lance
                    7 => {
                        let reach = if ps.a >= 2.0 { 0.25 } else { -0.15 };
                        bow(fr, cam, add(me, u, R * 0.7 + reach), u, blen, R + 0.05, 1.0);
                    }
                    // plucking: the bow tucked under the arm, along its side
                    8 => {
                        let n = perp(u);
                        let flick = 0.06 * dmath::sin(PI * (ps.a - ps.a.floor()));
                        bow(
                            fr,
                            cam,
                            add(add(me, n, -(R * 0.95 + flick)), u, -blen * 0.45),
                            u,
                            blen,
                            R + 0.02,
                            1.0,
                        );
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
                    // en garde: the foil
                    5 => {
                        let (pull, reach) = if ps.a < 0.0 {
                            (0.35 * (1.0 + ps.a).clamp(0.0, 1.0), 0.0)
                        } else if ps.a > 0.0 {
                            let e = 1.0 - (1.0 - ps.a) * (1.0 - ps.a);
                            (0.0, 0.75 * e)
                        } else {
                            (0.0, 0.0)
                        };
                        let a = add(me, u, R * 0.7 - pull + reach);
                        bow(fr, cam, a, u, blen + 0.25, R + 0.04, 1.0);
                        // the button on the tip catches the light
                        let tip = add(a, u, blen + 0.3);
                        bd::blob(fr, cam, scene::to_world(tip[0], tip[1], R + 0.06), 0.045, WHITE);
                    }
                    // the held note: the bow crosses in front, trembling
                    6 => {
                        let n = perp(u);
                        let c = add(me, u, R + 0.25);
                        let trem = 0.08 * dmath::sin(t * TAU * 9.0) + 0.35 * dmath::sin(t * TAU * 0.9);
                        bow(fr, cam, add(c, n, -(blen * 0.5 + trem)), n, blen, R + 0.05, 1.0);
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

    fn tied_at(&self, p: &PictureCtx, t: f64) -> bool {
        let (e, _) = around(p, self.k, "vl_tie", t, 2.0, 0.0);
        e.is_some_and(|e| t < e.t + e.f(4) + 0.02)
    }

    fn loosed_recently(&self, p: &PictureCtx, t: f64) -> bool {
        let (l, _) = around(p, self.k, "vl_loose", t, 0.35, 0.0);
        let (d, _) = around(p, self.k, "vl_draw", t, 0.35, 0.0);
        match (l, d) {
            (Some(l), Some(d)) => l.t >= d.t,
            (Some(_), None) => true,
            _ => false,
        }
    }

    // ------------------------------------------------------------ over the ring

    pub(super) fn lab_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if !f.in_fight {
            return;
        }
        self.ba1_over(p, f, arr, depth);
        self.ba2_over(p, f, arr, depth);
        self.ba3_over(p, f, arr, depth);
        self.ba4_over(p, f, arr, depth);
        self.ba5_over(p, f, arr, depth);
        self.ba6_over(p, f, arr, depth);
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
                        3 => (1.55, 1.0, 3, 0.0),
                        _ => (1.0, 1.0, 3, 0.35),
                    };
                    let jag = |along: f64| -> f64 {
                        if st == 3 {
                            // a crushed note: the front is torn into teeth that grind along
                            let x = along * 3.2 + t * 2.5;
                            0.16 * (2.0 * (x - x.floor()) - 1.0).abs()
                        } else {
                            0.0
                        }
                    };
                    // the front bulges ahead in the middle, as a wave from a bowed stretch does; a curtain of light
                    // from the floor up, brightest at its foot, and two fainter echoes behind it
                    let (mid, halfspan) = (0.5 * (lo + hi), 0.5 * (hi - lo) + 0.35);
                    let front = |along: f64, back: f64| -> f64 {
                        let r = ((along - mid) / halfspan).clamp(-1.0, 1.0);
                        let bulge = bulge_k * (1.0 - r * r) + jag(along);
                        side * A - side * (d - back + bulge).max(0.0)
                    };
                    let col_w = if st == 3 {
                        mix(col, [40.0, 10.0, 70.0], 0.35)
                    } else {
                        col
                    };
                    for (j, (back, kk)) in [(0.0, 1.0), (0.38, 0.5), (0.74, 0.25)]
                        .into_iter()
                        .take(echoes)
                        .enumerate()
                    {
                        if d - back < 0.0 {
                            continue;
                        }
                        let steps = if st == 3 { 90 } else { 44 };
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
                            if st == 3 {
                                // the crushing wave's dark body and its white-hot lip
                                path_solid(arr, depth, cam, &line(0.5, 0.0), 3.0, mix(col, INK, 0.55), 0.55 * fade);
                                path_solid(arr, depth, cam, &line(0.95, 0.02), 1.5, WHITE, 0.7 * fade);
                            }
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
                    vfx::haze(arr, &hz, t, if st == 3 { 4.0 } else { 2.5 });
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
                    if st == 3 {
                        // it crackles: short sparks thrown up off the teeth
                        let slot = (t * 24.0).floor();
                        for i in 0..6u64 {
                            let s = seed_of(e, 300 + i + 7 * slot as u64);
                            let along = lo + (hi - lo) * rnd(s, 1);
                            let mut q = [0.0; 2];
                            q[ax] = front(along, 0.0);
                            q[1 - ax] = along;
                            let age_s = t * 24.0 - slot;
                            sparks(
                                arr,
                                depth,
                                cam,
                                q,
                                0.5,
                                age_s / 24.0,
                                0.05,
                                3,
                                4.0,
                                s,
                                mix(col, WHITE, 0.7),
                                None,
                            );
                        }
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

    /// BA2: the string, its loop, the snap.
    fn ba2_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.5));
        let cam = f.cam;
        let o = 1 - k;
        let col = p.col[k];
        let sc = mix(col, WHITE, 0.2);
        let me = f.fs[k].p;
        let foe = f.fs[o].p;
        let mut shot: Option<&Event> = None;
        let mut tie: Option<&Event> = None;
        for e in recent(p, k, t, 2.5) {
            match e.kind.as_str() {
                "vl_shot" => shot = Some(e),
                "vl_tie" => {
                    shot = None;
                    tie = Some(e);
                }
                "vl_cut" => {
                    shot = None;
                    // the string goes slack and falls
                    let age = t - e.t;
                    if age < 0.45 {
                        let end = [e.f(3), e.f(4)];
                        let kk = 1.0 - age / 0.45;
                        let pts = shiver(me, R, end, 0.1, 3.0, 0.22 * kk, t * 20.0, 30)
                            .into_iter()
                            .enumerate()
                            .map(|(i, (q, y))| (q, (y - 1.6 * age * age * (i as f64 / 30.0)).max(0.02)))
                            .collect::<Vec<_>>();
                        path_light(arr, depth, cam, &pts, 1.6, sc, 0.5 * kk);
                    }
                }
                "vl_yank" => {
                    tie = None;
                    let age = t - e.t;
                    let c = [e.f(3), e.f(4)];
                    let th = e.f(5);
                    if age < 0.5 {
                        // the string snaps: both halves whip back, curling
                        let kk = 1.0 - age / 0.5;
                        let mid = lerp(me, c, 0.5);
                        for (from, to, sgn) in [(mid, me, 1.0), (mid, c, -1.0)] {
                            let rec = ss(0.0, 0.25, age);
                            let a = lerp(from, to, rec);
                            let pts = shiver(a, R, to, R, 2.5, 0.18 * sgn * kk, age * 60.0, 22);
                            path_light(arr, depth, cam, &pts, 2.0, sc, 0.7 * kk);
                        }
                    }
                    sparks(
                        arr,
                        depth,
                        cam,
                        c,
                        0.6,
                        age,
                        0.45,
                        22,
                        8.0,
                        seed_of(e, 5),
                        mix(col, WHITE, 0.4),
                        Some((th, 0.6)),
                    );
                    if age < 0.2 {
                        wglow(
                            arr,
                            depth,
                            cam,
                            c,
                            0.6,
                            1.4,
                            mix(col, WHITE, 0.7),
                            0.9 * (1.0 - age / 0.2),
                        );
                    }
                }
                _ => {}
            }
        }
        // the string in flight: taut from the bow's tip to its loop
        if let Some(e) = shot {
            if t - e.t < 0.6 {
                let (h, _) = around(p, k, "vl_fx_head", t, 0.06, 0.0);
                let head = h.map_or([e.f(3), e.f(4)], |h| [h.f(3), h.f(4)]);
                let u = unit(sub(head, me));
                let from = add(me, u, R + 0.3);
                string_lit(arr, depth, cam, from, R, head, R, 1.0, 0.03, t, 30.0, sc, 1.0);
                // the loop at its head, open, spinning
                let pts: Vec<(W2, f64)> = (0..=18)
                    .map(|i| {
                        let a = t * 30.0 + i as f64 / 18.0 * TAU;
                        (
                            add(add(head, u, 0.16), [dmath::cos(a), dmath::sin(a)], 0.16),
                            R + 0.05 * dmath::sin(a * 2.0),
                        )
                    })
                    .collect();
                path_light(arr, depth, cam, &pts, 2.0, sc, 0.7);
                wglow(arr, depth, cam, head, R, 0.25, WHITE, 0.7);
            }
        }
        // tied: the string from the bow to a loop round the enemy, sawn
        if let Some(e) = tie {
            let (len0, dur) = (e.f(3), e.f(4));
            let age = t - e.t;
            if age < dur {
                let q = age / dur;
                let u = unit(sub(foe, me));
                let from = add(me, u, R + 0.38);
                let to = add(foe, u, -0.94);
                let taut = ss(len0 - 0.2, len0 + 0.05, len(sub(foe, me)));
                let amp = 0.05 + 0.04 * q + 0.03 * (1.0 - taut);
                string_lit(
                    arr,
                    depth,
                    cam,
                    from,
                    R + 0.06,
                    to,
                    R,
                    2.0,
                    amp,
                    t,
                    26.0 + 12.0 * q,
                    sc,
                    0.8 + 0.4 * q,
                );
                // the loop round the enemy, cinched tighter as it goes
                let rr = 0.96 + 0.04 * dmath::sin(t * 40.0);
                let ang0 = PI + dmath::atan2(u[1], u[0]);
                let pts: Vec<(W2, f64)> = (0..=40)
                    .map(|i| {
                        let a = ang0 + i as f64 / 40.0 * TAU;
                        (
                            add(foe, [dmath::cos(a), dmath::sin(a)], rr),
                            0.55 + 0.04 * dmath::sin(a * 3.0 + t * 25.0),
                        )
                    })
                    .collect();
                path_light(arr, depth, cam, &pts, 2.2, sc, 0.55 + 0.35 * q);
                // the rosin off the sawing bow
                let src = |_tb: f64| (add(me, u, R + 0.38), R + 0.06);
                rosin(arr, depth, cam, t, e.t, e.t + dur, &src, perp(u), seed_of(e, 9), 50.0);
                // tension: the string brightens toward the yank
                if q > 0.7 {
                    let kk = (q - 0.7) / 0.3;
                    path_light(
                        arr,
                        depth,
                        cam,
                        &[(from, R + 0.06), (to, R)],
                        4.0,
                        mix(col, WHITE, 0.5),
                        0.35 * kk,
                    );
                }
            }
        }
    }

    /// BA3: the rings of the note down its beam; the enemy ringing like glass, cracking, shattering.
    fn ba3_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.6));
        let cam = f.cam;
        let o = 1 - k;
        let col = p.col[k];
        let foe = f.fs[o].p;
        let (b, _) = around(p, k, "vl_fx_beam", t, 0.08, 0.0);
        if let Some(b) = b.filter(|_| t <= p.t_ko) {
            let me = [b.f(3), b.f(4)];
            let th = pose(p, k, t).map_or(b.f(5), |ps| ps.th);
            let l = b.f(6);
            let res = b.f(7);
            if l > 0.0 {
                let u = dirw(th);
                let reach = wall_dist(me, u).min(l);
                // rings of sound travelling down the beam, opening out
                let spacing = 0.42;
                let ph = (t * 4.2 / spacing).rem_euclid(1.0);
                let tint = mix(mix(col, WHITE, 0.45), GLASS, ss(0.3, 1.0, res));
                let n = (reach / spacing).ceil() as i64;
                for i in 0..n {
                    let d = R + 0.3 + (i as f64 + ph) * spacing;
                    if d > reach {
                        continue;
                    }
                    let half = 0.16 + 0.12 * d / l;
                    let kk = (1.0 - d / (l + 0.4)) * (0.55 + 0.6 * res);
                    let pts: Vec<(W2, f64)> = (0..=10)
                        .map(|j| {
                            let a = th + (j as f64 / 10.0 - 0.5) * 2.0 * half;
                            (add(me, dirw(a), d), 0.6 + 0.1 * dmath::sin(d * 3.0 - t * 10.0))
                        })
                        .collect();
                    path_light(arr, depth, cam, &pts, 2.0 + 1.5 * res, tint, 0.75 * kk);
                }
                // the core of the note
                let a0 = add(me, u, R + 0.25);
                let a1 = add(me, u, reach);
                path_light(
                    arr,
                    depth,
                    cam,
                    &[(a0, 0.6), (a1, 0.6)],
                    1.4 + 2.0 * res,
                    tint,
                    0.2 + 0.25 * res,
                );
            }
            // the enemy rings: a trembling rim round them, and cracks reaching out
            if res > 0.02 {
                let lobes = 7.0;
                let amp = 0.03 + 0.07 * res;
                let rr = 0.86;
                let pts: Vec<(W2, f64)> = (0..=60)
                    .map(|i| {
                        let a = i as f64 / 60.0 * TAU;
                        let wob = amp * dmath::sin(lobes * a + t * (30.0 + 40.0 * res)) * dmath::sin(t * 70.0);
                        (add(foe, dirw(a), rr + wob), 0.55)
                    })
                    .collect();
                path_light(arr, depth, cam, &pts, 2.0, GLASS, 0.35 + 0.6 * res);
                let ncr = (res * 9.0) as u64;
                let seed = 4421 + (k as u64) * 31;
                for i in 0..ncr {
                    let a = rnd(seed, i * 3) * TAU;
                    let l = 0.12 + 0.35 * rnd(seed, i * 3 + 1) * res;
                    let mut pts = vec![(add(foe, dirw(a), 0.84), 0.55)];
                    let mut aa = a;
                    for j in 0..3u64 {
                        aa += (rnd(seed, i * 3 + 2 + j * 7) - 0.5) * 0.9;
                        let last = pts.last().map_or(foe, |q| q.0);
                        pts.push((add(last, dirw(aa), l / 3.0), 0.55));
                    }
                    path_solid(arr, depth, cam, &pts, 1.0, WHITE, 0.75);
                    path_light(arr, depth, cam, &pts, 2.0, GLASS, 0.4);
                }
            }
        }
        for e in recent(p, k, t, 1.2) {
            if e.kind != "vl_shatter" {
                continue;
            }
            let age = t - e.t;
            let c = [e.f(3), e.f(4)];
            if age < 0.25 {
                let kk = 1.0 - age / 0.25;
                wglow(arr, depth, cam, c, 0.6, 1.2, GLASS, 0.5 * kk);
                wglow(arr, depth, cam, c, 0.6, 0.5, WHITE, 0.6 * kk);
            }
            // shards of glass, flying out and spinning, falling to the floor and sliding
            let seed = seed_of(e, 11);
            for i in 0..30u64 {
                let a = rnd(seed, i * 6) * TAU;
                let v = 2.2 + 3.6 * rnd(seed, i * 6 + 1);
                let up = 1.0 + 2.2 * rnd(seed, i * 6 + 2);
                let life = 0.55 + 0.5 * rnd(seed, i * 6 + 3);
                if age > life {
                    continue;
                }
                let d = 0.7 + v * (1.0 - dmath::exp(-2.5 * age)) / 2.5;
                let y = (0.55 + up * age - 4.5 * age * age).max(0.03);
                let q = add(c, dirw(a), d);
                let size = 0.07 + 0.1 * rnd(seed, i * 6 + 4);
                let spin = age * (8.0 + 12.0 * rnd(seed, i * 6 + 5)) + a;
                let kk = 1.0 - ss(life * 0.6, life, age);
                let tri: Vec<P2> = (0..3)
                    .map(|j| {
                        let aa = spin + j as f64 * TAU / 3.0 + if j == 1 { 0.5 } else { 0.0 };
                        let r = size * if j == 0 { 1.4 } else { 0.8 };
                        vfx::at(cam, q[0] + dmath::cos(aa) * r, q[1] + dmath::sin(aa) * r, y).s
                    })
                    .collect();
                let z = vfx::at(cam, q[0], q[1], y).z - 0.05;
                let face = if (spin * 2.0).rem_euclid(TAU) < PI {
                    GLASS
                } else {
                    mix(GLASS_DK, GLASS, 0.4)
                };
                vfx::poly(arr, depth, &tri, z, face, 0.9 * kk);
                let mut closed = tri.clone();
                closed.push(tri[0]);
                for j in 0..3 {
                    vfx::seg(arr, depth, closed[j], closed[j + 1], z - 0.001, 1.0, WHITE, 0.8 * kk);
                }
                if (age * 20.0 + i as f64).rem_euclid(3.0) < 0.6 {
                    vfx::dot(arr, depth, tri[0], z - 0.002, WHITE, 1.2 * kk);
                }
            }
            sparks(arr, depth, cam, c, 0.6, age, 0.5, 26, 9.0, seed_of(e, 12), GLASS, None);
        }
    }

    /// BA4: the arrow, its trail, its hit, the arrow quivering in a rope.
    fn ba4_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko + 1.3));
        let cam = f.cam;
        let col = p.col[k];
        let me = f.fs[k].p;
        let hot = mix(col, WHITE, 0.55);
        // the draw: motes of light gather onto the arrowhead
        if let Some(ps) = pose(p, k, t).filter(|ps| ps.mode == 3 && !self.loosed_recently(p, t)) {
            let u = dirw(ps.th);
            let head = add(me, u, R + 0.62 - 0.12 - 0.5 * ps.a + 1.25);
            for i in 0..12u64 {
                let ph = (t * 2.2 + rnd(77, i)).rem_euclid(1.0);
                let a = rnd(78, i) * TAU;
                let r = 0.9 * (1.0 - ph);
                let q = add(head, dirw(a), r);
                let at = vfx::at(cam, q[0], q[1], R + 0.1 + 0.3 * (1.0 - ph) * rnd(79, i));
                vfx::dot(arr, depth, at.s, at.z - 0.05, hot, 0.9 * ph * ps.a);
            }
            wglow(
                arr,
                depth,
                cam,
                head,
                R + 0.07,
                0.2 + 0.25 * ps.a,
                hot,
                0.4 + 0.5 * ps.a,
            );
            let (lk, _) = around(p, k, "vl_lock", t, 0.4, 0.0);
            if let Some(lk) = lk {
                let age = t - lk.t;
                if age < 0.15 {
                    // the glint as it locks
                    let a = vfx::at(cam, head[0], head[1], R + 0.08);
                    let kk = 1.0 - age / 0.15;
                    for (dx, dy) in [(1.0, 0.0), (0.0, 1.0)] {
                        let l = 14.0 * kk;
                        vfx::streak(
                            arr,
                            depth,
                            (a.s.0 - dx * l, a.s.1 - dy * l),
                            (a.s.0 + dx * l, a.s.1 + dy * l),
                            a.z - 0.1,
                            WHITE,
                            1.0,
                        );
                    }
                }
            }
        }
        for e in recent(p, k, t, 1.6) {
            match e.kind.as_str() {
                "vl_loose" => {
                    let age = t - e.t;
                    // the twang: the bowstring shivers back
                    if age < 0.3 {
                        let u = dirw(e.f(6));
                        let n = perp(u);
                        let c = add([e.f(4), e.f(5)], u, R + 0.62);
                        let kk = 1.0 - age / 0.3;
                        let pts = shiver(
                            add(c, n, -0.9),
                            R + 0.05,
                            add(c, n, 0.9),
                            R + 0.05,
                            1.0,
                            0.12 * kk,
                            age * 90.0,
                            20,
                        );
                        path_light(arr, depth, cam, &pts, 2.0, hot, 0.8 * kk);
                    }
                }
                "vl_arrow_hit" => {
                    let age = t - e.t;
                    let c = [e.f(4), e.f(5)];
                    sparks(
                        arr,
                        depth,
                        cam,
                        c,
                        0.6,
                        age,
                        0.4,
                        20,
                        9.0,
                        seed_of(e, 2),
                        hot,
                        Some((e.f(6), 0.7)),
                    );
                    if age < 0.2 {
                        wglow(arr, depth, cam, c, 0.6, 1.3, hot, 0.9 * (1.0 - age / 0.2));
                    }
                }
                "vl_arrow_stuck" => {
                    // stuck in the rope, quivering
                    let age = t - e.t;
                    let life = 3.0 * p.show.grid.beat;
                    if age > life {
                        continue;
                    }
                    let u = dirw(e.f(6));
                    let q = [e.f(4), e.f(5)];
                    let kk = 1.0 - ss(life - 0.3, life, age);
                    let quiv = 0.13 * dmath::exp(-age * 3.0) * dmath::sin(age * 70.0);
                    let tail = add(add(q, u, -1.0), perp(u), quiv);
                    path_solid(
                        arr,
                        depth,
                        cam,
                        &[(add(q, u, -0.1), ROPE_Y[1]), (tail, ROPE_Y[1] - 0.05)],
                        2.0,
                        [232.0, 214.0, 178.0],
                        kk,
                    );
                    path_light(
                        arr,
                        depth,
                        cam,
                        &[(add(q, u, -0.1), ROPE_Y[1]), (tail, ROPE_Y[1] - 0.05)],
                        3.0,
                        hot,
                        0.35 * kk * dmath::exp(-age),
                    );
                    let f0 = add(tail, u, 0.05);
                    for s in [-1.0, 1.0] {
                        path_solid(
                            arr,
                            depth,
                            cam,
                            &[
                                (f0, ROPE_Y[1] - 0.05),
                                (add(add(f0, u, -0.12), perp(u), 0.1 * s), ROPE_Y[1] - 0.05),
                            ],
                            2.0,
                            HAIR,
                            kk,
                        );
                    }
                    if age < 0.25 {
                        sparks(
                            arr,
                            depth,
                            cam,
                            q,
                            ROPE_Y[1],
                            age,
                            0.25,
                            10,
                            5.0,
                            seed_of(e, 3),
                            hot,
                            Some((e.f(6) + PI, 0.9)),
                        );
                    }
                }
                _ => {}
            }
        }
        // arrows in flight: a bright head, the hair fletching, a long trail of light
        let mut seen: Vec<i64> = Vec::new();
        for e in recent(p, k, t, 0.06).collect::<Vec<_>>().into_iter().rev() {
            if e.kind != "vl_fx_arrow" || seen.contains(&e.i(3)) {
                continue;
            }
            seen.push(e.i(3));
            let gone = recent(p, k, t, 0.06)
                .any(|g| (g.kind == "vl_arrow_hit" || g.kind == "vl_arrow_stuck") && g.i(3) == e.i(3) && g.t > e.t);
            if gone {
                continue;
            }
            let u = dirw(e.f(6));
            let head = add([e.f(4), e.f(5)], u, (t - e.t) * 15.0);
            let tail = add(head, u, -1.0);
            let y = R + 0.07;
            path_light(arr, depth, cam, &[(add(tail, u, -1.6), y), (head, y)], 5.0, hot, 0.35);
            path_light(arr, depth, cam, &[(add(tail, u, -0.6), y), (head, y)], 2.0, WHITE, 0.5);
            path_solid(
                arr,
                depth,
                cam,
                &[(tail, y), (add(head, u, -0.22), y)],
                2.0,
                [232.0, 214.0, 178.0],
                1.0,
            );
            let hb = add(head, u, -0.24);
            let tri: Vec<P2> = [add(hb, perp(u), 0.1), head, add(hb, perp(u), -0.1)]
                .iter()
                .map(|q| vfx::at(cam, q[0], q[1], y).s)
                .collect();
            let z = vfx::at(cam, head[0], head[1], y).z - 0.05;
            vfx::poly(arr, depth, &tri, z, hot, 1.0);
            for s in [-1.0, 1.0] {
                path_solid(
                    arr,
                    depth,
                    cam,
                    &[(add(tail, u, 0.05), y), (add(add(tail, u, -0.1), perp(u), 0.11 * s), y)],
                    2.0,
                    HAIR,
                    1.0,
                );
            }
            wglow(arr, depth, cam, head, y, 0.35, hot, 0.7);
            // motes shed by the trail
            for i in 0..8u64 {
                let back = 0.2 + 1.4 * rnd(seed_of(e, i), 1);
                let q = add(add(head, u, -back), perp(u), 0.12 * (rnd(seed_of(e, i), 2) - 0.5));
                let a = vfx::at(cam, q[0], q[1], y + 0.1 * rnd(seed_of(e, i), 3));
                vfx::dot(arr, depth, a.s, a.z - 0.05, hot, 0.8 * (1.0 - back / 1.6));
            }
        }
    }

    /// BA5: the skipping bow's blur and after-images, the ripples and sparks where it touches.
    fn ba5_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.5));
        let cam = f.cam;
        let col = p.col[k];
        let blen = f.fs[k].blen.max(1.3);
        if let Some((_, _, ph)) = thrown(p, k, t) {
            // the spin's blur: a ring of light where the tips sweep, and fading copies behind
            for back in [0.0, 0.03, 0.06, 0.09] {
                if let Some((q, y, ph2)) = thrown(p, k, t - back) {
                    let spin = (t - back) * if ph2 >= 0.0 { 26.0 } else { -20.0 };
                    let kk = 1.0 - back / 0.12;
                    for i in 0..10 {
                        let a = spin - i as f64 * 0.09 * if ph2 >= 0.0 { 1.0 } else { -1.0 };
                        let d = dirw(a);
                        let r = blen * 0.5;
                        let a0 = vfx::at(cam, q[0] - d[0] * r, q[1] - d[1] * r, y);
                        let a1 = vfx::at(cam, q[0] + d[0] * r, q[1] + d[1] * r, y);
                        let w = 0.35 * kk * (1.0 - i as f64 / 10.0);
                        vfx::dot(arr, depth, a0.s, a0.z - 0.03, HAIR, w);
                        vfx::dot(arr, depth, a1.s, a1.z - 0.03, HAIR, w);
                        glow(arr, depth, a1.s, 2.5, a1.z - 0.03, mix(col, WHITE, 0.5), 0.25 * w);
                    }
                }
            }
            let _ = ph;
        }
        for e in recent(p, k, t, 1.0) {
            match e.kind.as_str() {
                "vl_bounce" => {
                    let age = t - e.t;
                    let c = [e.f(4), e.f(5)];
                    let i = e.i(3);
                    let landed = e.i(6) == 1;
                    // up the scale: each touch a little brighter and whiter
                    let tint = mix(col, WHITE, 0.25 + 0.15 * i as f64);
                    sparks(
                        arr,
                        depth,
                        cam,
                        c,
                        0.08,
                        age,
                        0.35,
                        if landed { 20 } else { 10 },
                        if landed { 7.0 } else { 4.5 },
                        seed_of(e, 4),
                        tint,
                        None,
                    );
                    if age < 0.16 {
                        let kk = 1.0 - age / 0.16;
                        wglow(arr, depth, cam, c, 0.1, if landed { 1.1 } else { 0.6 }, tint, 0.8 * kk);
                    }
                    // the dust kicked up
                    let src = |_tb: f64| (c, 0.05);
                    rosin(
                        arr,
                        depth,
                        cam,
                        t,
                        e.t,
                        e.t + 0.05,
                        &src,
                        [0.0, 0.0],
                        seed_of(e, 5),
                        240.0,
                    );
                }
                "vl_back_hit" => {
                    let age = t - e.t;
                    let c = [e.f(3), e.f(4)];
                    sparks(
                        arr,
                        depth,
                        cam,
                        c,
                        0.6,
                        age,
                        0.35,
                        16,
                        6.0,
                        seed_of(e, 6),
                        mix(col, WHITE, 0.5),
                        None,
                    );
                }
                "vl_catch" => {
                    let age = t - e.t;
                    if age < 0.15 {
                        let c = [e.f(3), e.f(4)];
                        wglow(
                            arr,
                            depth,
                            cam,
                            c,
                            R,
                            0.9,
                            mix(col, WHITE, 0.5),
                            0.4 * (1.0 - age / 0.15),
                        );
                    }
                }
                _ => {}
            }
        }
    }

    /// BA6: the foil's flashes: the lunge's streak, the hit's star, the parry's clash.
    fn ba6_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.5));
        let cam = f.cam;
        let col = p.col[k];
        let me = f.fs[k].p;
        let blen = f.fs[k].blen.max(1.3);
        // the button gleams while it waits to lunge
        if let Some(ps) = pose(p, k, t).filter(|ps| ps.mode == 5 && ps.a < 0.0) {
            let u = dirw(ps.th);
            let pull = 0.35 * (1.0 + ps.a).clamp(0.0, 1.0);
            let tip = add(me, u, R * 0.7 - pull + blen + 0.3);
            let q = (1.0 + ps.a).clamp(0.0, 1.0);
            wglow(arr, depth, cam, tip, R + 0.06, 0.2 + 0.2 * q, WHITE, 0.4 + 0.6 * q);
        }
        for e in recent(p, k, t, 0.8) {
            match e.kind.as_str() {
                "vl_lunge" => {
                    let age = t - e.t;
                    let u = dirw(e.f(5));
                    let from = [e.f(3), e.f(4)];
                    let landed = e.i(6) == 1;
                    let ripo = e.i(7) == 1;
                    let tint = if ripo {
                        mix(GOLD, WHITE, 0.3)
                    } else {
                        mix(col, WHITE, 0.6)
                    };
                    let tip = add(from, u, R * 0.7 + 0.75 + blen + 0.3 + 1.0);
                    // the thrust: speed lines along the blade
                    if age < 0.22 {
                        let kk = 1.0 - age / 0.22;
                        for i in 0..5 {
                            let off = (i as f64 - 2.0) * 0.09;
                            let a = add(add(from, perp(u), off), u, R);
                            let b = add(
                                add(from, perp(u), off),
                                u,
                                LUNGE_REACH + 0.6 - 0.25 * (i as f64 - 2.0).abs(),
                            );
                            path_light(arr, depth, cam, &[(a, R + 0.05), (b, R + 0.05)], 1.5, tint, 0.5 * kk);
                        }
                    }
                    if age < 0.3 {
                        let kk = 1.0 - age / 0.3;
                        // a four-point star on the tip
                        let a = vfx::at(cam, tip[0], tip[1], R + 0.06);
                        let l = (if landed { 26.0 } else { 14.0 }) * (0.6 + 0.4 * kk) * if ripo { 1.4 } else { 1.0 };
                        for (dx, dy) in [(1.0, 0.0), (0.0, 1.0), (0.7, 0.7), (0.7, -0.7)] {
                            let ll = if dx * dy != 0.0 { l * 0.5 } else { l };
                            vfx::streak(arr, depth, (a.s.0 - dx * ll, a.s.1 - dy * ll), a.s, a.z - 0.1, tint, kk);
                            vfx::streak(arr, depth, (a.s.0 + dx * ll, a.s.1 + dy * ll), a.s, a.z - 0.1, tint, kk);
                        }
                        glow(
                            arr,
                            depth,
                            a.s,
                            if landed { 16.0 } else { 8.0 },
                            a.z - 0.1,
                            tint,
                            0.8 * kk,
                        );
                    }
                    if landed {
                        sparks(
                            arr,
                            depth,
                            cam,
                            tip,
                            0.6,
                            age,
                            0.4,
                            if ripo { 28 } else { 18 },
                            8.0,
                            seed_of(e, 3),
                            tint,
                            Some((e.f(5), 0.8)),
                        );
                    }
                }
                "vl_parry" => {
                    let age = t - e.t;
                    let c = [e.f(3), e.f(4)];
                    sparks(arr, depth, cam, c, 0.6, age, 0.3, 16, 7.0, seed_of(e, 4), GOLD, None);
                    if age < 0.2 {
                        let kk = 1.0 - age / 0.2;
                        wglow(arr, depth, cam, c, 0.6, 0.7, WHITE, 0.9 * kk);
                        let pts: Vec<(W2, f64)> = (0..=24)
                            .map(|i| (add(c, dirw(i as f64 / 24.0 * TAU), 0.2 + 1.2 * age), 0.6))
                            .collect();
                        path_light(arr, depth, cam, &pts, 2.0, GOLD, 0.7 * kk);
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
        let glass = GLASS.map(|v| v / 255.0 * 1.5);
        let gold = GOLD.map(|v| v / 255.0 * 1.4);
        let o = 1 - k;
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
                // BA2: the leash: how far the string lets the enemy go, a dashed ring that turns
                "vl_tie" => {
                    let (l, dur) = (e.f(3), e.f(4));
                    if age < dur {
                        let me = c.fs[k].p;
                        let kk = ss(0.0, 0.15, age) * (1.0 - ss(dur - 0.1, dur, age));
                        for (j, light) in ic.iter_mut().enumerate() {
                            let dx = c.sxp[j] - me[0];
                            let dz = c.szp[j] - me[1];
                            let d = dmath::hypot(dx, dz);
                            let v = 1.0 - (d - l).abs() / 0.06;
                            if v > 0.0 {
                                let a = dmath::atan2(dz, dx);
                                if (a * 8.0 / PI + t * 3.0).rem_euclid(2.0) < 1.1 {
                                    for ch in 0..3 {
                                        light[ch] += v * kk * 0.5 * tint[ch];
                                    }
                                }
                            }
                        }
                    }
                }
                "vl_yank" => {
                    if age < 0.35 {
                        let q = [e.f(3), e.f(4)];
                        let u = dirw(e.f(5));
                        floor::lane(ic, c, q, add(q, u, 2.2), 0.35, white, 0.5 * (1.0 - age / 0.35));
                    }
                }
                // BA3: the shatter's shock ring
                "vl_shatter" => {
                    if age < 0.5 {
                        let q = [e.f(3), e.f(4)];
                        floor::ring(ic, c, q[0], q[1], 0.6 + 4.0 * age, 0.14, glass, 0.9 * (1.0 - age / 0.5));
                        floor::disc(ic, c, q[0], q[1], 1.0, glass, 0.35 * (1.0 - age / 0.25).max(0.0));
                    }
                }
                // BA5: a ripple where the bow touches the floor
                "vl_bounce" => {
                    if age < 0.45 {
                        let q = [e.f(4), e.f(5)];
                        let kk = 1.0 - age / 0.45;
                        let i = e.i(3) as f64;
                        let tt = mix(tint, white, 0.15 * i);
                        floor::ring(ic, c, q[0], q[1], SKIP_R * (0.5 + 2.2 * age / 0.45), 0.08, tt, 0.8 * kk);
                        floor::ring(ic, c, q[0], q[1], SKIP_R * (0.2 + 1.4 * age / 0.45), 0.05, tt, 0.5 * kk);
                        floor::disc(ic, c, q[0], q[1], 0.35, white, 0.6 * (1.0 - age / 0.12).max(0.0));
                    }
                }
                // BA6: the lunge's lane flashes; the parry rings
                "vl_lunge" => {
                    if age < 0.25 {
                        let q = [e.f(3), e.f(4)];
                        let u = dirw(e.f(5));
                        let tt = if e.i(7) == 1 { gold } else { tint };
                        floor::lane(
                            ic,
                            c,
                            add(q, u, R),
                            add(q, u, LUNGE_REACH + 1.0),
                            0.3,
                            tt,
                            0.6 * (1.0 - age / 0.25),
                        );
                    }
                }
                "vl_parry" => {
                    if age < 0.3 {
                        floor::ring(
                            ic,
                            c,
                            e.f(3),
                            e.f(4),
                            0.3 + 1.6 * age,
                            0.08,
                            gold,
                            0.8 * (1.0 - age / 0.3),
                        );
                    }
                }
                _ => {}
            }
        }
        // BA3: the note's beam lights the floor in a narrow wedge; the enemy's floor shivers with it
        let (b, _) = around(p, k, "vl_fx_beam", t, 0.08, 0.0);
        if let Some(b) = b.filter(|_| t <= p.t_ko) {
            let me = [b.f(3), b.f(4)];
            let th = pose(p, k, t).map_or(b.f(5), |ps| ps.th);
            let l = b.f(6);
            let res = b.f(7);
            if l > 0.0 {
                let reach = wall_dist(me, dirw(th)).min(l);
                for (j, light) in ic.iter_mut().enumerate() {
                    let dx = c.sxp[j] - me[0];
                    let dz = c.szp[j] - me[1];
                    let d = dmath::hypot(dx, dz);
                    if d < R || d > reach {
                        continue;
                    }
                    let a = dang(th, dmath::atan2(dz, dx)).abs();
                    let half = 0.1 + 0.1 * d / l;
                    if a > half {
                        continue;
                    }
                    let edge = 1.0 - a / half;
                    let bands = 0.5 + 0.5 * dmath::cos((d - t * 4.2) / 0.42 * TAU);
                    let v = edge * (0.12 + 0.3 * bands) * (0.5 + 0.7 * res) * (1.0 - d / (l + 0.6));
                    let tt = mix(tint, glass, res);
                    for ch in 0..3 {
                        light[ch] += v * tt[ch];
                    }
                }
            }
            if res > 0.05 {
                let foe = c.fs[o].p;
                floor::ring(
                    ic,
                    c,
                    foe[0],
                    foe[1],
                    0.95 + 0.05 * dmath::sin(t * 50.0),
                    0.06,
                    glass,
                    0.6 * res,
                );
            }
        }
        // BA4: the arrow's lane lights as it flies
        for e in recent(p, k, t, 0.06) {
            if e.kind == "vl_fx_arrow" {
                let u = dirw(e.f(6));
                let head = add([e.f(4), e.f(5)], u, (t - e.t) * 15.0);
                floor::lane(ic, c, add(head, u, -2.0), head, 0.2, tint, 0.35);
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
                "vl_shatter" if age < 0.3 => {
                    l.point(
                        scene::to_world(e.f(3), e.f(4), 0.8),
                        [
                            1.2 * (1.0 - age / 0.3),
                            1.5 * (1.0 - age / 0.3),
                            1.8 * (1.0 - age / 0.3),
                        ],
                        1.5,
                    );
                }
                "vl_bounce" if age < 0.15 => lamp(l, [e.f(4), e.f(5)], 0.2, 1.4 * (1.0 - age / 0.15), 1.0),
                "vl_lunge" if age < 0.2 => {
                    let u = dirw(e.f(5));
                    lamp(
                        l,
                        add([e.f(3), e.f(4)], u, LUNGE_REACH),
                        0.7,
                        1.6 * (1.0 - age / 0.2),
                        1.2,
                    );
                }
                _ => {}
            }
        }
        if let (Some(e), _) = around(p, k, "vl_fx_arrow", t, 0.06, 0.0) {
            let head = add([e.f(4), e.f(5)], dirw(e.f(6)), (t - e.t) * 15.0);
            lamp(l, head, 0.7, 1.3, 1.1);
        }
        if let (Some(b), _) = around(p, k, "vl_fx_beam", t, 0.08, 0.0) {
            if b.f(6) > 0.0 {
                let q = add([b.f(3), b.f(4)], dirw(b.f(5)), 1.6);
                lamp(l, q, 0.7, 0.5 + 1.0 * b.f(7), 1.5);
            }
        }
        if let Some((q, y, _)) = thrown(p, k, t) {
            lamp(l, q, y + 0.2, 0.9, 0.9);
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
                "vl_wave_hit" | "vl_yank" | "vl_arrow_hit" if age < 0.25 => {
                    let s = scr(
                        [
                            e.f(3 + usize::from(e.kind == "vl_arrow_hit")),
                            e.f(4 + usize::from(e.kind == "vl_arrow_hit")),
                        ],
                        0.6,
                    );
                    fr.glow(s.0, s.1, 40.0, mix(col, WHITE, 0.6), 0.8 * (1.0 - age / 0.25));
                }
                "vl_shatter" if age < 0.35 => {
                    let s = scr([e.f(3), e.f(4)], 0.6);
                    fr.glow(s.0, s.1, 34.0, GLASS, 0.55 * (1.0 - age / 0.35));
                }
                "vl_bounce" if age < 0.15 => {
                    let s = scr([e.f(4), e.f(5)], 0.15);
                    fr.glow(s.0, s.1, 22.0, mix(col, WHITE, 0.5), 0.5 * (1.0 - age / 0.15));
                }
                "vl_lunge" if age < 0.2 && e.i(6) == 1 => {
                    let u = dirw(e.f(5));
                    let s = scr(add([e.f(3), e.f(4)], u, LUNGE_REACH + 0.7), 0.6);
                    let tint = if e.i(7) == 1 { GOLD } else { mix(col, WHITE, 0.6) };
                    fr.glow(s.0, s.1, 36.0, tint, 0.8 * (1.0 - age / 0.2));
                }
                "vl_parry" if age < 0.2 => {
                    let s = scr([e.f(3), e.f(4)], 0.6);
                    fr.glow(s.0, s.1, 26.0, GOLD, 0.7 * (1.0 - age / 0.2));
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
        if let (Some(e), _) = around(p, k, "vl_fx_arrow", t, 0.06, 0.0) {
            let head = add([e.f(4), e.f(5)], dirw(e.f(6)), (t - e.t) * 15.0);
            let s = scr(head, R + 0.07);
            fr.glow(s.0, s.1, 20.0, mix(col, WHITE, 0.6), 0.45);
        }
        self.r2_glows(p, f, fr);
    }

    pub(super) fn lab_rope_events(&self, p: &PictureCtx) -> Vec<bf_picture::ring::ropes::RopeEv> {
        self.r2_rope_events(p)
    }

    pub(super) fn lab_rope_press(&self, p: &PictureCtx, s: usize, y: f64, t: f64, yy: &mut [f64]) {
        self.r2_rope_press(p, s, y, t, yy);
    }

    pub(super) fn lab_shake(e: &Event) -> Option<f64> {
        for (what, s) in [
            ("wave", 1.2),
            ("yank", 1.4),
            ("shatter", 2.2),
            ("arrow", 1.2),
            ("skip", 0.6),
            ("return", 0.6),
            ("lunge", 1.0),
            ("riposte", 1.7),
        ] {
            if is_hit(e, what) {
                return Some(s);
            }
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

/// How far it is from `p` along `u` to the ropes.
fn wall_dist(p: W2, u: W2) -> f64 {
    let mut best = f64::MAX;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            for side in [-A, A] {
                let s = (side - p[ax]) / u[ax];
                if s > 0.0 {
                    best = best.min(s);
                }
            }
        }
    }
    best
}

#[allow(dead_code)]
fn screen_ok(q: P2) -> bool {
    q.0 >= 0.0 && q.1 >= 0.0 && q.0 < W as f64 && q.1 < H as f64
}
