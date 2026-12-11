//! BASS TRUMPET's try-out CH13, the hammer throw (`bf_sim::brain::btrumpet`), in the picture. A chain runs out of
//! the bell to a sword's grip; the blade spins round the horn at mid height, faster on each of the motif's notes,
//! leaving a smear of its own colour behind it; at full spin the chain runs out and the blade flies straight at the
//! enemy, cuts, bounces off them tumbling (or off a rope, with a clang of sparks), and is reeled back in. Where it
//! cuts, a slash and sparks. Four themes, from `bt_spin`:
//!
//! - 0 polished steel: a mirror-bright sword, a white streak behind it, a glint as it turns to the light.
//! - 1 storm: a gunmetal blade with an electric edge, sparks crackling along the chain, lightning on every cut.
//! - 2 bronze age: a leaf-shaped bronze blade on a bronze chain, a gold streak, a gong ring on the floor per cut.
//! - 3 ember: a red-hot blade on an iron chain, a fire ribbon shedding embers, scorch marks where it cut.
//!
//! Where the blade is comes from the engine's pieces (`bt_spin`, `bt_throw`, `bt_bounce`, `bt_reel`) worked out the
//! engine's way (`bf_sim::brain::btrumpet::{turned, flown, reeled}`, copied here).

#![allow(clippy::too_many_arguments, clippy::too_many_lines)]

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold::light;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::BAYER;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::ring::PictureCtx;

use super::look::BassTrumpetLook;

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;

use vfx::P2;

type W2 = [f64; 2];

// the engine's numbers (bf_sim::brain::btrumpet)
const CHAIN: f64 = 0.9;
const BLADE: f64 = 0.95;
const SPIN_R: f64 = CHAIN + 0.5 * BLADE;
const DRAG: f64 = 0.6;
const CHAIN_OUT: f64 = 4.4;
const SPIN_IDLE: f64 = 3.0;
const SPIN_FULL: f64 = 7.4;

/// Heights: the chain leaves the bell a little above the middle of the ball, the blade turns at mid height.
const Y_BELL: f64 = 0.62;
const Y_BLADE: f64 = 0.55;
/// The bell, from the horn's centre.
const BELL: f64 = 0.5;
/// From the pommel to the guard.
const GRIP: f64 = 0.12;
/// Seconds of smear behind the blade.
const TRAIL_T: f64 = 0.16;
/// How fast a blade knocked off the enemy tumbles, radians a second.
const TUMBLE: f64 = 16.0;
/// Seconds the reel takes to swing the blade from its flight to pointing out from the horn.
const SWING: f64 = 0.15;
/// Seconds a cut's slash and sparks last, and its floor mark; a throw's burst; a rope's clang.
const CUT_LIFE: f64 = 0.5;
const MARK_LIFE: f64 = 2.5;
const THROW_LIFE: f64 = 0.3;
const CLANG_LIFE: f64 = 0.35;
const WHITE: V3 = [255.0, 255.0, 255.0];

// ------------------------------------------------------------------ small maths

fn dirw(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn add(a: W2, u: W2, s: f64) -> W2 {
    [a[0] + u[0] * s, a[1] + u[1] * s]
}

fn unitw(a: W2) -> W2 {
    let n = dmath::hypot(a[0], a[1]);
    if n > 1e-9 { [a[0] / n, a[1] / n] } else { [1.0, 0.0] }
}

/// How far `q` is from the segment `a` to `b`.
fn seg_dist(q: W2, a: W2, b: W2) -> f64 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dz * dz;
    let s = if l2 > 1e-12 {
        (((q[0] - a[0]) * dx + (q[1] - a[1]) * dz) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    dmath::hypot(q[0] - a[0] - dx * s, q[1] - a[1] - dz * s)
}

fn mix(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

fn scale(a: V3, s: f64) -> V3 {
    a.map(|c| (c * s).clamp(0.0, 255.0))
}

/// The engine's spin: turned after `tau` of a change from `w0` to `w1` over `secs`, and the spin then.
fn turned(w0: f64, w1: f64, secs: f64, tau: f64) -> f64 {
    let sc = secs.max(1e-6);
    let a = tau.clamp(0.0, sc);
    w0 * a + (w1 - w0) * a * a / (2.0 * sc) + w1 * (tau - sc).max(0.0)
}

fn spin_at(w0: f64, w1: f64, secs: f64, tau: f64) -> f64 {
    w0 + (w1 - w0) * (tau / secs.max(1e-6)).clamp(0.0, 1.0)
}

/// The engine's flight: where a blade thrown from `p` at `v` is after `tau`, and its velocity.
fn flown(p: W2, v: W2, tau: f64) -> (W2, W2) {
    let e = dmath::exp(-DRAG * tau);
    let sc = (1.0 - e) / DRAG;
    ([p[0] + v[0] * sc, p[1] + v[1] * sc], [v[0] * e, v[1] * e])
}

/// The engine's reel: how far out and how far round after `tau` of `secs`.
fn reeled(r0: f64, secs: f64, w: f64, tau: f64) -> (f64, f64) {
    let u = (tau / secs.max(1e-6)).clamp(0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    let a = tau.clamp(0.0, secs);
    (r0 + (SPIN_R - r0) * e, w * a * a / (2.0 * secs.max(1e-6)))
}

fn rnd(seed: u64, n: u64) -> f64 {
    vfx::rnd(seed, n)
}

/// `x` to the 16th, for glints.
fn p16(x: f64) -> f64 {
    let x2 = x * x;
    let x4 = x2 * x2;
    let x8 = x4 * x4;
    x8 * x8
}

// ------------------------------------------------------------------ drawing in light

/// Light in a soft disc, `r` pixels.
pub(super) fn glow(arr: &mut Img<f32>, depth: &Img<f32>, c: P2, r: f64, z: f64, col: V3, k: f64) {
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
pub(super) fn beam(arr: &mut Img<f32>, depth: &Img<f32>, a: P2, b: P2, z: f64, w: f64, col: V3, k: f64) {
    if !(a.0.is_finite() && a.1.is_finite() && b.0.is_finite() && b.1.is_finite()) || k <= 0.0 {
        return;
    }
    let n = (dmath::hypot(b.0 - a.0, b.1 - a.1)).ceil().clamp(1.0, 900.0);
    let hw = (w * 0.5).max(0.5);
    let ri = hw.ceil() as i64;
    let mut prev = (i64::MIN, i64::MIN);
    for j in 0..=(n as usize) {
        let s = j as f64 / n;
        let p = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
        let q = (p.0.floor() as i64, p.1.floor() as i64);
        if q == prev {
            continue;
        }
        prev = q;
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

/// A four-point glint of light, `r` pixels.
pub(super) fn star(arr: &mut Img<f32>, depth: &Img<f32>, c: P2, r: f64, z: f64, col: V3, k: f64) {
    for (dx, dy) in [(1.0, 0.0), (0.0, 1.0)] {
        beam(
            arr,
            depth,
            (c.0 - dx * r, c.1 - dy * r),
            (c.0 + dx * r, c.1 + dy * r),
            z,
            1.2,
            col,
            k,
        );
    }
    glow(arr, depth, c, r * 0.45, z, WHITE, k);
}

// ------------------------------------------------------------------ the events

/// A piece of the blade's way, from the event that starts it.
#[derive(Clone, Copy, Debug)]
enum Piece {
    /// Round the horn: angle at the start, which way round, spin from, spin to, seconds the change takes.
    Spin {
        t: f64,
        phi: f64,
        sgn: f64,
        w0: f64,
        w1: f64,
        secs: f64,
    },
    /// Flying straight: middle and velocity at the start; whether it tumbles (knocked off the enemy).
    Fly { t: f64, p: W2, v: W2, tumble: bool },
    /// Reeled in: distance and angle at the start, seconds, which way round, spin at the end, its way at the start.
    Reel {
        t: f64,
        r0: f64,
        th: f64,
        secs: f64,
        sgn: f64,
        w: f64,
        u0: W2,
    },
}

impl Piece {
    fn t(&self) -> f64 {
        match *self {
            Piece::Spin { t, .. } | Piece::Fly { t, .. } | Piece::Reel { t, .. } => t,
        }
    }
}

/// A moment that leaves a mark: a throw's burst, a rope's clang.
#[derive(Clone, Copy, Debug)]
struct Flash {
    t: f64,
    at: W2,
    way: W2,
}

#[derive(Clone, Copy, Debug)]
struct Cut {
    t: f64,
    at: W2,
    phi: f64,
}

/// A theme's colours.
#[derive(Clone, Copy, Debug)]
struct Pal {
    blade: V3,
    edge: V3,
    dark: V3,
    guard: V3,
    chain: V3,
    link: V3,
    trail: V3,
    glow: V3,
    spark: V3,
    /// How strong the smear is.
    smear: f64,
}

fn pal(theme: usize) -> Pal {
    match theme {
        1 => Pal {
            blade: [70.0, 80.0, 104.0],
            edge: [160.0, 236.0, 255.0],
            dark: [10.0, 12.0, 22.0],
            guard: [56.0, 62.0, 80.0],
            chain: [74.0, 80.0, 96.0],
            link: [150.0, 220.0, 255.0],
            trail: [60.0, 140.0, 255.0],
            glow: [120.0, 200.0, 255.0],
            spark: [190.0, 240.0, 255.0],
            smear: 0.46,
        },
        2 => Pal {
            blade: [214.0, 148.0, 58.0],
            edge: [255.0, 228.0, 150.0],
            dark: [46.0, 26.0, 8.0],
            guard: [176.0, 116.0, 44.0],
            chain: [160.0, 108.0, 48.0],
            link: [255.0, 212.0, 130.0],
            trail: [255.0, 186.0, 80.0],
            glow: [255.0, 210.0, 120.0],
            spark: [255.0, 220.0, 130.0],
            smear: 0.44,
        },
        3 => Pal {
            blade: [255.0, 140.0, 40.0],
            edge: [255.0, 236.0, 150.0],
            dark: [70.0, 16.0, 6.0],
            guard: [70.0, 52.0, 44.0],
            chain: [62.0, 52.0, 48.0],
            link: [255.0, 130.0, 40.0],
            trail: [255.0, 104.0, 16.0],
            glow: [255.0, 160.0, 50.0],
            spark: [255.0, 190.0, 80.0],
            smear: 0.5,
        },
        _ => Pal {
            blade: [198.0, 208.0, 224.0],
            edge: [255.0, 255.0, 255.0],
            dark: [24.0, 26.0, 34.0],
            guard: [222.0, 176.0, 84.0],
            chain: [116.0, 122.0, 134.0],
            link: [226.0, 232.0, 242.0],
            trail: [200.0, 226.0, 255.0],
            glow: [210.0, 232.0, 255.0],
            spark: [255.0, 250.0, 236.0],
            smear: 0.44,
        },
    }
}

/// The hammer throw as the fight's events tell it.
#[derive(Clone, Debug, Default)]
pub(super) struct Lab {
    on: bool,
    theme: usize,
    pieces: Vec<Piece>,
    cuts: Vec<Cut>,
    throws: Vec<Flash>,
    clangs: Vec<Flash>,
    t_ko: f64,
    lost: bool,
}

/// The blade at one time: the horn's centre, the blade's middle, its way (toward the point), how fast it is
/// going (units a second), whether the chain is running out (0 to 1) and whether it is spinning.
#[derive(Clone, Copy, Debug)]
struct Pose {
    me: W2,
    mid: W2,
    u: W2,
    speed: f64,
    slack: f64,
    spin: bool,
}

impl Pose {
    fn pommel(&self) -> W2 {
        add(self.mid, self.u, -0.5 * BLADE)
    }

    fn guard(&self) -> W2 {
        add(self.mid, self.u, -0.5 * BLADE + GRIP)
    }

    fn tip(&self) -> W2 {
        add(self.mid, self.u, 0.5 * BLADE)
    }

    fn phi(&self) -> f64 {
        dmath::atan2(self.u[1], self.u[0])
    }
}

impl Lab {
    /// Reads fighter `k`'s hammer throw off the fight's events.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Lab {
        let mut lab = Lab {
            t_ko: p.t_ko,
            lost: p.lose == k,
            ..Lab::default()
        };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            let t = e.t;
            match e.kind.as_str() {
                "bt_spin" => {
                    lab.on = true;
                    lab.theme = e.i(8).clamp(0, 3) as usize;
                    lab.pieces.push(Piece::Spin {
                        t,
                        phi: e.f(3),
                        sgn: e.f(4),
                        w0: e.f(5),
                        w1: e.f(6),
                        secs: e.f(7),
                    });
                }
                "bt_throw" | "bt_bounce" => {
                    let (at, v) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let bounce = e.kind == "bt_bounce";
                    let off_rope = bounce && e.i(7) == 1;
                    lab.pieces.push(Piece::Fly {
                        t,
                        p: at,
                        v,
                        tumble: bounce && !off_rope,
                    });
                    let f = Flash { t, at, way: unitw(v) };
                    if !bounce {
                        lab.throws.push(f);
                    } else if off_rope {
                        lab.clangs.push(f);
                    }
                }
                "bt_reel" => lab.pieces.push(Piece::Reel {
                    t,
                    r0: e.f(3),
                    th: e.f(4),
                    secs: e.f(5),
                    sgn: e.f(6),
                    w: e.f(7),
                    u0: [e.f(8), e.f(9)],
                }),
                "bt_hit" => lab.cuts.push(Cut {
                    t,
                    at: [e.f(3), e.f(4)],
                    phi: e.f(5),
                }),
                _ => {}
            }
        }
        lab
    }

    /// Where the blade is at `t` with the horn at `me`, by the piece under way then.
    fn at(&self, t: f64, me: W2) -> Option<Pose> {
        let j = self.pieces.partition_point(|m| m.t() <= t);
        let pc = self.pieces.get(j.checked_sub(1)?)?;
        Some(match *pc {
            Piece::Spin {
                t: t0,
                phi,
                sgn,
                w0,
                w1,
                secs,
            } => {
                let tau = t - t0;
                let a = phi + sgn * turned(w0, w1, secs, tau);
                Pose {
                    me,
                    mid: add(me, dirw(a), SPIN_R),
                    u: dirw(a),
                    speed: spin_at(w0, w1, secs, tau) * SPIN_R,
                    slack: 0.0,
                    spin: true,
                }
            }
            Piece::Fly { t: t0, p, v, tumble } => {
                let tau = t - t0;
                let (q, vv) = flown(p, v, tau);
                let u = if tumble {
                    dirw(dmath::atan2(v[1], v[0]) + TUMBLE * tau)
                } else {
                    unitw(v)
                };
                let out = dmath::hypot(q[0] - me[0], q[1] - me[1]);
                Pose {
                    me,
                    mid: q,
                    u,
                    speed: dmath::hypot(vv[0], vv[1]),
                    slack: (1.0 - out / CHAIN_OUT).clamp(0.0, 1.0),
                    spin: false,
                }
            }
            Piece::Reel {
                t: t0,
                r0,
                th,
                secs,
                sgn,
                w,
                u0,
            } => {
                let tau = t - t0;
                let (r, turn) = reeled(r0, secs, w, tau);
                let a = th + sgn * turn;
                let radial = dirw(a);
                let s = (tau / SWING).clamp(0.0, 1.0);
                let s = s * s * (3.0 - 2.0 * s);
                let u = unitw([u0[0] + (radial[0] - u0[0]) * s, u0[1] + (radial[1] - u0[1]) * s]);
                Pose {
                    me,
                    mid: add(me, radial, r),
                    u,
                    speed: (r0 - SPIN_R).max(0.0) / secs.max(1e-6),
                    slack: 0.0,
                    spin: false,
                }
            }
        })
    }

    /// The pose at `t` with the horn at `me`; after the K.O. a winner's blade stays where it was and a loser's is
    /// gone with it.
    fn pose(&self, t: f64, me: W2) -> Option<Pose> {
        if !self.on {
            return None;
        }
        if t <= self.t_ko {
            return self.at(t, me);
        }
        if self.lost {
            return None;
        }
        self.at(self.t_ko, me)
    }

    /// The blade over the last [`TRAIL_T`] seconds, newest first, `n` + 1 samples (the horn taken as where it is
    /// now).
    fn trail(&self, t: f64, me: W2, n: usize) -> Vec<Pose> {
        let first = self.pieces.first().map_or(t, Piece::t);
        (0..=n)
            .map(|j| t - TRAIL_T * j as f64 / n as f64)
            .take_while(|&tt| tt >= first)
            .filter_map(|tt| self.pose(tt, me))
            .collect()
    }

    /// The cuts of the last `life` seconds, with their ages.
    fn recent(&self, t: f64, life: f64) -> impl Iterator<Item = (&Cut, f64)> {
        let t_end = if self.lost { self.t_ko + 0.01 } else { f64::INFINITY };
        self.cuts
            .iter()
            .filter(move |c| c.t <= t && t - c.t < life && c.t <= t_end)
            .map(move |c| (c, t - c.t))
    }

    /// The throws or clangs of the last `life` seconds, with their ages.
    fn flashes(list: &[Flash], t: f64, life: f64) -> impl Iterator<Item = (&Flash, f64)> {
        list.iter()
            .filter(move |c| c.t <= t && t - c.t < life)
            .map(move |c| (c, t - c.t))
    }
}

// ------------------------------------------------------------------ the floor

/// `v` (0 to 1) in three dithered steps at canvas pixel `j`, as the floor's own marks are.
pub(super) fn steps(c: &CanvasCtx<'_>, j: usize, v: f64) -> f64 {
    (v.clamp(0.0, 1.0) * 3.0 + BAYER[c.ys[j] % 4][c.xs[j] % 4] * 0.9).floor() / 3.0
}

impl BassTrumpetLook {
    /// On the floor: the blade's shadow, the smear's glow behind it, and what each cut leaves.
    pub(super) fn lab_canvas(&self, _p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let lab = &self.lab;
        let st = &c.fs[self.k];
        let Some(ps) = lab.pose(c.t, st.p) else {
            return;
        };
        let pl = pal(lab.theme);
        let tint = light(pl.trail);
        let marks: Vec<(W2, f64)> = lab.recent(c.t, MARK_LIFE).map(|(cut, age)| (cut.at, age)).collect();
        let theme = lab.theme;
        let hot = light([255.0, 150.0, 50.0]);
        let gold = light([255.0, 210.0, 110.0]);
        let flash = light(pl.glow);
        // the blade's shadow, and the glow of the smear along where its point went
        let (g0, g1) = (ps.guard(), ps.tip());
        let tr = lab.trail(c.t, st.p, 8);
        let tips: Vec<W2> = tr.iter().map(Pose::tip).collect();
        let fast = ((ps.speed - 3.0) / 9.0).clamp(0.0, 1.0);
        // the reach: a faint circle where the spinning point goes round, brighter as it spins up
        let reach = CHAIN + BLADE;
        let ring_k = if ps.spin {
            0.08 + 0.12 * ((ps.speed / SPIN_R - SPIN_IDLE) / (SPIN_FULL - SPIN_IDLE)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        for (j, li) in ic.iter_mut().enumerate() {
            let (x, z) = (c.sxp[j], c.szp[j]);
            let q = [x, z];
            let ds = seg_dist(q, g0, g1);
            if ds < 0.1 {
                let m = 1.0 - 0.5 * steps(c, j, 1.0 - ds / 0.1);
                for ch in li.iter_mut() {
                    *ch *= m;
                }
            } else {
                let mut best = 0.0f64;
                for (n, w) in tips.windows(2).enumerate() {
                    let d = seg_dist(q, w[0], w[1]);
                    if d < 0.22 {
                        let u = 1.0 - n as f64 / tips.len().max(1) as f64;
                        best = best.max(u * u * (1.0 - d / 0.22));
                    }
                }
                if best > 0.0 {
                    let v = steps(c, j, best) * (0.12 + 0.14 * fast);
                    for ch in 0..3 {
                        li[ch] += v * tint[ch];
                    }
                }
            }
            if ring_k > 0.0 {
                let rr = dmath::hypot(x - ps.me[0], z - ps.me[1]);
                let ring = 1.0 - (rr - reach).abs() / 0.05;
                if ring > 0.0 {
                    let v = steps(c, j, ring) * ring_k;
                    for ch in 0..3 {
                        li[ch] += v * tint[ch];
                    }
                }
            }
            for &(at, age) in &marks {
                let d = dmath::hypot(x - at[0], z - at[1]);
                match theme {
                    // a scorch that glows, then cools
                    3 => {
                        if d < 0.42 {
                            let v = steps(c, j, (0.42 - d) / 0.2) * (1.0 - age / MARK_LIFE);
                            let m = 1.0 - 0.55 * v;
                            for ch in li.iter_mut() {
                                *ch *= m;
                            }
                            if age < 0.8 && d < 0.22 {
                                let g = steps(c, j, (0.22 - d) / 0.12) * (1.0 - age / 0.8) * 0.9;
                                for ch in 0..3 {
                                    li[ch] += g * hot[ch];
                                }
                            }
                        }
                    }
                    // the gong's ring runs out across the floor
                    2 => {
                        if age < 0.7 {
                            let r = 0.3 + 2.4 * age;
                            let band = 1.0 - (d - r).abs() / 0.09;
                            if band > 0.0 {
                                let v = steps(c, j, band) * (1.0 - age / 0.7) * 0.8;
                                for ch in 0..3 {
                                    li[ch] += v * gold[ch];
                                }
                            }
                        }
                    }
                    // the strike lights the floor
                    1 => {
                        if age < 0.16 && d < 1.0 {
                            let v = steps(c, j, (1.0 - d) / 0.5) * (1.0 - age / 0.16);
                            for ch in 0..3 {
                                li[ch] += v * flash[ch];
                            }
                        }
                    }
                    _ => {
                        if age < 0.12 && d < 0.6 {
                            let v = steps(c, j, (0.6 - d) / 0.3) * (1.0 - age / 0.12) * 0.7;
                            for ch in 0..3 {
                                li[ch] += v * flash[ch];
                            }
                        }
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------ over the ring

    /// The chain, the blade, its smear and its cuts, hidden behind whatever stands in front.
    pub(super) fn lab_over(&self, _p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let lab = &self.lab;
        let st = &f.fs[self.k];
        let t = f.t;
        let pl = pal(lab.theme);
        if let Some(ps) = lab.pose(t, st.p) {
            let tr = lab.trail(t, st.p, 14);
            smear(arr, depth, f.cam, &tr, &pl, lab.theme, lab, st.p, t, f.f);
            chain(arr, depth, f.cam, &ps, &pl, lab.theme, f.f);
            blade(arr, depth, f.cam, &ps, &pl, lab.theme, f.f);
        }
        for (th, age) in Lab::flashes(&lab.throws, t, THROW_LIFE) {
            burst(arr, depth, f.cam, th, age, &pl);
        }
        for (cl, age) in Lab::flashes(&lab.clangs, t, CLANG_LIFE) {
            clang(arr, depth, f.cam, cl, age, &pl);
        }
        for (cut, age) in lab.recent(t, CUT_LIFE) {
            slash(arr, depth, f.cam, cut, age, &pl, lab.theme, f.f);
        }
    }
}

/// The throw: a ring of light where the blade let go, and streaks along its way.
fn burst(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, th: &Flash, age: f64, pl: &Pal) {
    let u = age / THROW_LIFE;
    let c = vfx::at(cam, th.at[0], th.at[1], Y_BLADE);
    let k = (1.0 - u) * (1.0 - u);
    let r = 6.0 + 30.0 * u;
    let n = 32;
    for j in 0..n {
        let (a0, a1) = (TAU * j as f64 / n as f64, TAU * (j + 1) as f64 / n as f64);
        let p0 = (c.s.0 + dmath::cos(a0) * r, c.s.1 + dmath::sin(a0) * r * 0.55);
        let p1 = (c.s.0 + dmath::cos(a1) * r, c.s.1 + dmath::sin(a1) * r * 0.55);
        beam(arr, depth, p0, p1, c.z - 0.05, 2.0, pl.glow, 0.9 * k);
    }
    glow(arr, depth, c.s, 10.0 * (1.0 - u) + 3.0, c.z - 0.05, WHITE, 0.8 * k);
    // speed lines either side of its way
    let nn = [-th.way[1], th.way[0]];
    for (sd, off) in [(-1.0, 0.0), (1.0, 0.25), (-1.0, 0.5)] {
        let o = add(th.at, nn, sd * 0.22);
        let a = vfx::at(
            cam,
            o[0] + th.way[0] * (0.2 + off + 1.2 * u),
            o[1] + th.way[1] * (0.2 + off + 1.2 * u),
            Y_BLADE + 0.05,
        );
        let b = vfx::at(
            cam,
            o[0] + th.way[0] * (0.9 + off + 1.6 * u),
            o[1] + th.way[1] * (0.9 + off + 1.6 * u),
            Y_BLADE + 0.05,
        );
        beam(arr, depth, a.s, b.s, a.z.min(b.z) - 0.05, 1.5, WHITE, 0.7 * k);
    }
}

/// A rope's clang: a star of sparks where the blade hit it.
fn clang(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, cl: &Flash, age: f64, pl: &Pal) {
    let u = age / CLANG_LIFE;
    let c = vfx::at(cam, cl.at[0], cl.at[1], Y_BLADE);
    star(arr, depth, c.s, 9.0 * (1.0 - u) + 2.0, c.z - 0.1, pl.spark, 1.0 - u);
    let seed = (cl.t * 1000.0) as u64;
    for i in 0..8u64 {
        let a = TAU * rnd(seed, i);
        let sp = 0.8 + 1.2 * rnd(seed, i + 10);
        let vy = 0.4 + 1.2 * rnd(seed, i + 20);
        let pos = |x: f64| {
            vfx::at(
                cam,
                cl.at[0] + dmath::cos(a) * sp * x,
                cl.at[1] + dmath::sin(a) * sp * x,
                (Y_BLADE + vy * x - 3.0 * x * x).max(0.02),
            )
        };
        let (p0, p1) = (pos((age - 0.05).max(0.0)), pos(age));
        vfx::streak(arr, depth, p0.s, p1.s, p1.z - 0.1, pl.spark, 1.2 * (1.0 - u));
    }
}

/// The smear behind the blade: a fading ribbon of its colour where the blade was over the last moment (a fan while
/// it spins, a band while it flies) and a bright streak where its point went.
fn smear(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    tr: &[Pose],
    pl: &Pal,
    theme: usize,
    lab: &Lab,
    me: W2,
    t: f64,
    fr: usize,
) {
    if tr.len() < 2 {
        return;
    }
    let n = tr.len() - 1;
    let fast = ((tr[0].speed - 3.0) / 9.0).clamp(0.0, 1.0);
    let k_smear = pl.smear * (0.55 + 0.6 * fast);
    for j in 0..n {
        let (a, b) = (&tr[j], &tr[j + 1]);
        let qs = [add(a.guard(), a.u, 0.04), a.tip(), b.tip(), add(b.guard(), b.u, 0.04)];
        let ats: Vec<vfx::At> = qs.iter().map(|q| vfx::at(cam, q[0], q[1], Y_BLADE)).collect();
        let z = ats.iter().map(|a| a.z).fold(f64::MAX, f64::min) - 0.01;
        let pts: Vec<P2> = ats.iter().map(|a| a.s).collect();
        let u = 1.0 - j as f64 / n as f64;
        vfx::poly(arr, depth, &pts, z, pl.trail, k_smear * u * u);
    }
    // the point's streak
    for j in 0..n {
        let (p0, p1) = (
            add(tr[j].tip(), tr[j].u, -0.03),
            add(tr[j + 1].tip(), tr[j + 1].u, -0.03),
        );
        let a = vfx::at(cam, p0[0], p0[1], Y_BLADE);
        let b = vfx::at(cam, p1[0], p1[1], Y_BLADE);
        let u = 1.0 - j as f64 / n as f64;
        beam(
            arr,
            depth,
            a.s,
            b.s,
            a.z.min(b.z) - 0.02,
            3.4,
            pl.glow,
            (0.8 + 0.6 * fast) * u * u,
        );
        beam(arr, depth, a.s, b.s, a.z.min(b.z) - 0.025, 1.2, WHITE, 0.8 * u * u * u);
    }
    match theme {
        // embers shed off the point, left behind where it was, rising and fading
        3 => {
            for i in 0..18u64 {
                let life = 0.7 + 0.3 * rnd(i, 1);
                let age = (t / life + rnd(i, 2)).fract() * life;
                let u = age / life;
                let Some(was) = lab.pose(t - age.min(TRAIL_T * 2.0), me) else {
                    continue;
                };
                let along = 0.45 + 0.55 * rnd(i, 3);
                let q0 = add(was.guard(), was.u, (BLADE - GRIP) * along);
                let side = [-was.u[1], was.u[0]];
                let q = add(q0, side, 0.25 * u * (rnd(i, 5) - 0.5));
                let y = Y_BLADE + 0.6 * u + 0.1 * dmath::sin(9.0 * age + 6.0 * rnd(i, 4));
                let p = vfx::at(cam, q[0], q[1], y);
                let col = mix([255.0, 220.0, 120.0], [255.0, 70.0, 10.0], u);
                glow(arr, depth, p.s, 2.2, p.z - 0.02, col, 0.9 * (1.0 - u));
            }
        }
        // sparks crackle off the point
        1 => {
            for i in 0..2u64 {
                let sd = fr as u64 * 31 + i;
                if rnd(sd, 7) < 0.55 {
                    let pick = &tr[((rnd(sd, 8) * 0.5 * n as f64) as usize).min(n)];
                    let q0w = add(pick.guard(), pick.u, (BLADE - GRIP) * (0.5 + 0.5 * rnd(sd, 9)));
                    let q0 = vfx::at(cam, q0w[0], q0w[1], Y_BLADE);
                    let back = [-pick.u[1], pick.u[0]];
                    let q1w = add(q0w, back, 0.25 * (rnd(sd, 10) - 0.5) + 0.1);
                    let q1 = vfx::at(cam, q1w[0], q1w[1], Y_BLADE + 0.15);
                    let pts = vfx::bolt_path(q0.s, q1.s, fr as u64 * 13 + i, 0.35, 2);
                    vfx::bolt(arr, depth, &pts, q0.z.min(q1.z) - 0.02, 1.0, pl.glow, 0.7);
                }
            }
        }
        _ => {}
    }
}

/// The chain from the bell to the pommel: taut while it spins or reels, sagging toward the floor as it runs out.
fn chain(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, ps: &Pose, pl: &Pal, theme: usize, fr: usize) {
    let pom = ps.pommel();
    let to = unitw([pom[0] - ps.me[0], pom[1] - ps.me[1]]);
    let bell = add(ps.me, to, BELL);
    let span = dmath::hypot(pom[0] - bell[0], pom[1] - bell[1]).max(0.05);
    let n = ((span / 0.085).ceil() as usize).clamp(2, 80);
    let sag = 0.45 * ps.slack;
    let side = [-to[1], to[0]];
    let pts: Vec<vfx::At> = (0..=n)
        .map(|j| {
            let s = j as f64 / n as f64;
            let bow = dmath::sin(PI * s);
            // while it spins the chain lags a little behind the turn
            let lag = if ps.spin { -0.08 * span * bow } else { 0.0 };
            let q = add(add(bell, [pom[0] - bell[0], pom[1] - bell[1]], s), side, lag);
            vfx::at(cam, q[0], q[1], (Y_BELL + (Y_BLADE - Y_BELL) * s - sag * bow).max(0.03))
        })
        .collect();
    for w in pts.windows(2) {
        vfx::seg(arr, depth, w[0].s, w[1].s, w[0].z.min(w[1].z), 4.0, pl.dark, 1.0);
    }
    for w in pts.windows(2) {
        vfx::seg(
            arr,
            depth,
            w[0].s,
            w[1].s,
            w[0].z.min(w[1].z) - 0.005,
            2.0,
            pl.chain,
            1.0,
        );
    }
    for (j, a) in pts.iter().enumerate() {
        if j % 2 == 0 {
            vfx::pix(arr, depth, a.s, a.z - 0.01, pl.link, 1.0);
        }
        if theme == 3 && j % 2 == 1 {
            glow(arr, depth, a.s, 2.0, a.z - 0.01, pl.link, 0.35);
        }
    }
    // storm: an arc jumps between links now and then
    if theme == 1 && pts.len() > 3 {
        let i = (rnd(fr as u64, 21) * (pts.len() - 3) as f64) as usize;
        if rnd(fr as u64, 22) < 0.6 {
            let (a, b) = (pts[i], pts[i + 2]);
            let path = vfx::bolt_path(a.s, b.s, fr as u64 * 7 + 3, 0.6, 2);
            vfx::bolt(arr, depth, &path, a.z.min(b.z) - 0.02, 1.0, pl.glow, 0.6);
        }
    }
}

/// The sword on the chain's end: the grip and guard, then the blade, lit on its leading side.
fn blade(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, ps: &Pose, pl: &Pal, theme: usize, fr: usize) {
    let u = ps.u;
    let nl = [-u[1], u[0]];
    let pommel = ps.pommel();
    let guard = ps.guard();
    let len = BLADE - GRIP;
    let hw = |s: f64| -> f64 {
        match theme {
            // a leaf-shaped bronze blade
            2 => 0.16 * dmath::sin(PI * (0.16 + 0.84 * s)),
            3 => {
                if s < 0.6 {
                    0.14
                } else {
                    0.14 * (1.0 - s) / 0.4
                }
            }
            _ => {
                if s < 0.6 {
                    0.12
                } else {
                    0.12 * (1.0 - s) / 0.4
                }
            }
        }
    };
    let at = |q: W2| vfx::at(cam, q[0], q[1], Y_BLADE);
    // the grip and the guard
    let (gp, gg) = (at(pommel), at(guard));
    vfx::seg(arr, depth, gp.s, gg.s, gp.z.min(gg.z) - 0.01, 4.0, pl.dark, 1.0);
    let (ga, gb) = (at(add(guard, nl, 0.24)), at(add(guard, nl, -0.24)));
    vfx::seg(arr, depth, ga.s, gb.s, ga.z.min(gb.z) - 0.01, 5.0, pl.dark, 1.0);
    vfx::seg(arr, depth, ga.s, gb.s, ga.z.min(gb.z) - 0.015, 3.0, pl.guard, 1.0);
    // the pommel
    let pr = (0.06 * gp.ppu).max(1.5);
    vfx::seg(arr, depth, gp.s, gp.s, gp.z - 0.02, pr * 2.0 + 2.0, pl.dark, 1.0);
    vfx::seg(arr, depth, gp.s, gp.s, gp.z - 0.025, pr * 2.0, pl.guard, 1.0);
    // the blade, in sections so a ball in the way hides the right part of it
    let ns = 8;
    let side = |s: f64, k: f64| at(add(add(guard, u, len * s), nl, k * hw(s)));
    let mids: Vec<vfx::At> = (0..=ns)
        .map(|j| at(add(guard, u, len * j as f64 / ns as f64)))
        .collect();
    let lead: Vec<vfx::At> = (0..=ns).map(|j| side(j as f64 / ns as f64, 1.0)).collect();
    let back: Vec<vfx::At> = (0..=ns).map(|j| side(j as f64 / ns as f64, -1.0)).collect();
    let (hi, lo) = if theme == 3 {
        ([255.0, 232.0, 150.0], [255.0, 104.0, 26.0])
    } else {
        (scale(pl.blade, 1.18), scale(pl.blade, 0.72))
    };
    // the outline, a pixel round the body: the two long edges and the guard's end
    for j in 0..ns {
        let z = lead[j].z.min(lead[j + 1].z).min(back[j].z).min(back[j + 1].z) - 0.015;
        vfx::seg(arr, depth, lead[j].s, lead[j + 1].s, z, 3.0, pl.dark, 1.0);
        vfx::seg(arr, depth, back[j].s, back[j + 1].s, z, 3.0, pl.dark, 1.0);
    }
    vfx::seg(
        arr,
        depth,
        lead[0].s,
        back[0].s,
        lead[0].z.min(back[0].z) - 0.015,
        3.0,
        pl.dark,
        1.0,
    );
    for j in 0..ns {
        let z = [lead[j].z, lead[j + 1].z, back[j].z, back[j + 1].z]
            .into_iter()
            .fold(f64::MAX, f64::min)
            - 0.02;
        vfx::poly(
            arr,
            depth,
            &[mids[j].s, lead[j].s, lead[j + 1].s, mids[j + 1].s],
            z,
            hi,
            1.0,
        );
        vfx::poly(
            arr,
            depth,
            &[mids[j].s, mids[j + 1].s, back[j + 1].s, back[j].s],
            z,
            lo,
            1.0,
        );
        vfx::seg(arr, depth, lead[j].s, lead[j + 1].s, z - 0.005, 1.0, pl.edge, 0.9);
    }
    let tip = at(add(guard, u, len));
    let mid = at(add(guard, u, len * 0.55));
    match theme {
        // red-hot: a glow along the blade's middle
        3 => {
            for (j, m) in mids.iter().enumerate() {
                let flick = 0.8 + 0.2 * rnd(fr as u64, j as u64 + 40);
                glow(arr, depth, m.s, 5.0, m.z - 0.03, [255.0, 170.0, 70.0], 0.6 * flick);
            }
        }
        // an electric edge
        1 => {
            let path = vfx::bolt_path(lead[0].s, tip.s, fr as u64 * 5 + 1, 0.12, 2);
            vfx::bolt(arr, depth, &path, tip.z.min(lead[0].z) - 0.03, 1.0, pl.glow, 0.55);
        }
        _ => {}
    }
    // a glint as the flat of the blade turns to the light (screen right is the ring's (1, -1))
    if theme == 0 || theme == 2 {
        let g = p16(dmath::cos(2.0 * (ps.phi() + PI * 0.25)).max(0.0));
        if g > 0.02 {
            star(arr, depth, mid.s, 7.0 * g + 2.0, mid.z - 0.04, WHITE, 0.9 * g);
        }
        glow(arr, depth, tip.s, 2.0, tip.z - 0.03, pl.edge, 0.5);
    }
}

/// A cut: a slash across the enemy along the blade's way, sparks thrown off it, and the theme's own flourish.
fn slash(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, cut: &Cut, age: f64, pl: &Pal, theme: usize, fr: usize) {
    let tg = dirw(cut.phi + PI * 0.5);
    let u = age / CUT_LIFE;
    let c = vfx::at(cam, cut.at[0], cut.at[1], 0.6);
    // in front of the ball it cut
    let z = c.z - 0.75;
    if age < 0.22 {
        let k = 1.0 - age / 0.22;
        let a = vfx::at(cam, cut.at[0] - tg[0] * 0.8, cut.at[1] - tg[1] * 0.8, 0.75);
        let b = vfx::at(cam, cut.at[0] + tg[0] * 0.8, cut.at[1] + tg[1] * 0.8, 0.45);
        beam(arr, depth, a.s, b.s, z, 5.0, pl.glow, 1.1 * k);
        beam(arr, depth, a.s, b.s, z - 0.01, 1.6, WHITE, 1.4 * k);
    }
    // sparks along the blade's way
    let seed = (cut.t * 1000.0) as u64;
    for i in 0..12u64 {
        let spread = (rnd(seed, i) - 0.5) * 1.4;
        let d = dirw(cut.phi + PI * 0.5 + spread);
        let sp = 1.6 + 1.8 * rnd(seed, i + 20);
        let vy = 0.6 + 1.6 * rnd(seed, i + 40);
        let pos = |a: f64| {
            let q = [cut.at[0] + d[0] * sp * a, cut.at[1] + d[1] * sp * a];
            vfx::at(cam, q[0], q[1], (0.6 + vy * a - 3.2 * a * a).max(0.02))
        };
        let (p0, p1) = (pos((age - 0.05).max(0.0)), pos(age));
        vfx::streak(arr, depth, p0.s, p1.s, p1.z - 0.3, pl.spark, 1.3 * (1.0 - u));
    }
    match theme {
        // the strike: lightning from above onto the cut
        1 if age < 0.18 => {
            let top = vfx::at(cam, cut.at[0] - 0.4, cut.at[1] - 0.2, 4.5);
            let path = vfx::bolt_path(top.s, c.s, seed + fr as u64 % 2, 0.22, 4);
            let k = if fr.is_multiple_of(2) { 1.0 } else { 0.65 };
            vfx::bolt(arr, depth, &path, z, 1.6, pl.glow, k * (1.0 - age / 0.18));
            glow(arr, depth, c.s, 16.0, z, pl.glow, 0.5 * (1.0 - age / 0.18));
        }
        // the gong: a ring of gold round the cut
        2 if age < 0.4 => {
            let r = 10.0 + 60.0 * age;
            let n = 40;
            let k = 0.9 * (1.0 - age / 0.4);
            for j in 0..n {
                let (a0, a1) = (TAU * j as f64 / n as f64, TAU * (j + 1) as f64 / n as f64);
                let p0 = (c.s.0 + dmath::cos(a0) * r, c.s.1 + dmath::sin(a0) * r * 0.55);
                let p1 = (c.s.0 + dmath::cos(a1) * r, c.s.1 + dmath::sin(a1) * r * 0.55);
                beam(arr, depth, p0, p1, z, 2.0, pl.glow, k);
            }
        }
        // a burst of embers
        3 => {
            for i in 0..16u64 {
                let a = TAU * rnd(seed, i + 60);
                let sp = 0.6 + 1.2 * rnd(seed, i + 80);
                let vy = 0.8 + 1.4 * rnd(seed, i + 100);
                let q = [
                    cut.at[0] + dmath::cos(a) * sp * age,
                    cut.at[1] + dmath::sin(a) * sp * age,
                ];
                let p = vfx::at(cam, q[0], q[1], (0.6 + vy * age - 1.6 * age * age).max(0.02));
                let col = mix([255.0, 230.0, 140.0], [255.0, 60.0, 10.0], u);
                glow(arr, depth, p.s, 2.4, p.z - 0.3, col, 1.0 - u);
            }
        }
        // steel: a bright flash
        0 if age < 0.1 => {
            glow(arr, depth, c.s, 12.0, z, WHITE, 0.7 * (1.0 - age / 0.1));
        }
        _ => {}
    }
}
