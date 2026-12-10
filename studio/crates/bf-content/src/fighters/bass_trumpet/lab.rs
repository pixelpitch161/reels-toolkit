//! BASS TRUMPET's try-out SW22, the chain blade (`bf_sim::brain::btrumpet`), in the picture. A chain runs out of
//! the bell to a sword's grip, and the blade on its end whirls round the horn at mid height, leaving a smear of
//! its own colour behind it; the chain pays out on the motif's three notes and reels in at the bar's end. Where it
//! cuts, a slash and sparks. Four themes, from `bt_note`:
//!
//! - 0 polished steel: a mirror-bright sword, a white streak behind it, a glint as it turns to the light.
//! - 1 storm: a gunmetal blade with an electric edge, sparks crackling along the chain, lightning on every cut.
//! - 2 bronze age: a leaf-shaped bronze blade on a bronze chain, a gold streak, a gong ring on the floor per cut.
//! - 3 ember: a red-hot blade on an iron chain, a fire ribbon shedding embers, scorch marks where it cut.
//!
//! The blade's angle is the last `bt_note`/`bt_reel`'s angle plus the engine's turning speed times the time since;
//! the chain's length eases between the events' lengths as the engine's does.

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
const BLADE: f64 = 0.95;
const TURN_BEATS: f64 = 1.5;

/// Heights: the chain leaves the bell a little above the middle of the ball, the blade turns at mid height.
const Y_BELL: f64 = 0.62;
const Y_BLADE: f64 = 0.55;
/// The bell, from the horn's centre.
const BELL: f64 = 0.5;
/// From the pommel to the guard.
const GRIP: f64 = 0.12;
/// Radians of smear behind the blade.
const TRAIL: f64 = 1.7;
/// Seconds a cut's slash and sparks last, and its floor mark.
const CUT_LIFE: f64 = 0.5;
const MARK_LIFE: f64 = 2.5;
const WHITE: V3 = [255.0, 255.0, 255.0];

// ------------------------------------------------------------------ small maths

fn dirw(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn add(a: W2, u: W2, s: f64) -> W2 {
    [a[0] + u[0] * s, a[1] + u[1] * s]
}

fn mix(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

fn scale(a: V3, s: f64) -> V3 {
    a.map(|c| (c * s).clamp(0.0, 255.0))
}

/// `a` wrapped into -pi..pi.
fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

/// The engine's ease of the chain's length.
fn chain_at(from: f64, to: f64, t0: f64, secs: f64, t: f64) -> f64 {
    let u = ((t - t0) / secs.max(1e-6)).clamp(0.0, 1.0);
    from + (to - from) * u * u * (3.0 - 2.0 * u)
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
fn star(arr: &mut Img<f32>, depth: &Img<f32>, c: P2, r: f64, z: f64, col: V3, k: f64) {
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

#[derive(Clone, Copy, Debug)]
struct Move {
    t: f64,
    from: f64,
    to: f64,
    secs: f64,
    phi: f64,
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

/// The chain blade as the fight's events tell it.
#[derive(Clone, Debug, Default)]
pub(super) struct Lab {
    on: bool,
    theme: usize,
    /// Radians a second the blade turns.
    w: f64,
    moves: Vec<Move>,
    cuts: Vec<Cut>,
    t_ko: f64,
    lost: bool,
}

/// The chain blade at one time: the horn's centre, the chain's length (to the pommel) and the blade's angle.
#[derive(Clone, Copy, Debug)]
struct Pose {
    me: W2,
    l: f64,
    phi: f64,
}

impl Lab {
    /// Reads fighter `k`'s chain blade off the fight's events.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Lab {
        let mut lab = Lab {
            w: TAU / (TURN_BEATS * p.show.grid.beat.max(1e-6)),
            t_ko: p.t_ko,
            lost: p.lose == k,
            ..Lab::default()
        };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            match e.kind.as_str() {
                "bt_note" => {
                    lab.on = true;
                    lab.theme = e.i(7).clamp(0, 3) as usize;
                    lab.moves.push(Move {
                        t: e.t,
                        from: e.f(4),
                        to: e.f(5),
                        secs: e.f(6),
                        phi: e.f(8),
                    });
                }
                "bt_reel" => lab.moves.push(Move {
                    t: e.t,
                    from: e.f(3),
                    to: e.f(4),
                    secs: e.f(5),
                    phi: e.f(7),
                }),
                "bt_hit" => lab.cuts.push(Cut {
                    t: e.t,
                    at: [e.f(3), e.f(4)],
                    phi: e.f(5),
                }),
                _ => {}
            }
        }
        lab
    }

    fn chain_phi(&self, t: f64) -> Option<(f64, f64)> {
        let j = self.moves.partition_point(|m| m.t <= t);
        let m = self.moves.get(j.checked_sub(1)?)?;
        Some((chain_at(m.from, m.to, m.t, m.secs, t), m.phi + self.w * (t - m.t)))
    }

    /// The pose at `t` with the horn at `me`; after the K.O. a winner's blade slows to a stop and a loser's is
    /// gone with it.
    fn pose(&self, t: f64, me: W2) -> Option<Pose> {
        if !self.on {
            return None;
        }
        if t <= self.t_ko {
            let (l, phi) = self.chain_phi(t)?;
            return Some(Pose { me, l, phi });
        }
        if self.lost {
            return None;
        }
        let (l, phi) = self.chain_phi(self.t_ko)?;
        let slow = 0.6;
        let phi = phi + self.w * slow * (1.0 - dmath::exp(-(t - self.t_ko) / slow));
        Some(Pose { me, l, phi })
    }

    /// The cuts of the last `life` seconds, with their ages.
    fn recent(&self, t: f64, life: f64) -> impl Iterator<Item = (&Cut, f64)> {
        let t_end = if self.lost { self.t_ko + 0.01 } else { f64::INFINITY };
        self.cuts
            .iter()
            .filter(move |c| c.t <= t && t - c.t < life && c.t <= t_end)
            .map(move |c| (c, t - c.t))
    }
}

// ------------------------------------------------------------------ the floor

/// `v` (0 to 1) in three dithered steps at canvas pixel `j`, as the floor's own marks are.
fn steps(c: &CanvasCtx<'_>, j: usize, v: f64) -> f64 {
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
        let (r_lo, r_hi) = (ps.l + GRIP, ps.l + BLADE);
        let marks: Vec<(W2, f64)> = lab.recent(c.t, MARK_LIFE).map(|(cut, age)| (cut.at, age)).collect();
        let theme = lab.theme;
        let hot = light([255.0, 150.0, 50.0]);
        let gold = light([255.0, 210.0, 110.0]);
        let flash = light(pl.glow);
        for (j, li) in ic.iter_mut().enumerate() {
            let (x, z) = (c.sxp[j], c.szp[j]);
            let (dx, dz) = (x - ps.me[0], z - ps.me[1]);
            let rr = dmath::hypot(dx, dz);
            if rr >= r_lo - 0.05 && rr <= r_hi + 0.05 {
                let a = dmath::atan2(dz, dx);
                let off = wrap(a - ps.phi) * rr;
                let back = (ps.phi - a).rem_euclid(TAU);
                if off.abs() < 0.1 {
                    let m = 1.0 - 0.5 * steps(c, j, 1.0 - off.abs() / 0.1);
                    for ch in li.iter_mut() {
                        *ch *= m;
                    }
                } else if back < TRAIL {
                    let u = 1.0 - back / TRAIL;
                    let edge = 1.0 - ((rr - (r_lo + r_hi) * 0.5).abs() / ((r_hi - r_lo) * 0.5)).min(1.0);
                    let v = steps(c, j, u * u * (0.4 + 0.6 * edge)) * 0.22;
                    for ch in 0..3 {
                        li[ch] += v * tint[ch];
                    }
                }
            }
            // the reach: a faint circle where the point goes round
            let ring = 1.0 - (rr - r_hi).abs() / 0.05;
            if ring > 0.0 {
                let v = steps(c, j, ring) * 0.14;
                for ch in 0..3 {
                    li[ch] += v * tint[ch];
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
            smear(arr, depth, f.cam, &ps, &pl, lab.theme, lab.w, t, f.f);
            chain(arr, depth, f.cam, &ps, &pl, lab.theme, f.f);
            blade(arr, depth, f.cam, &ps, &pl, lab.theme, f.f);
        }
        for (cut, age) in lab.recent(t, CUT_LIFE) {
            slash(arr, depth, f.cam, cut, age, &pl, lab.theme, f.f);
        }
    }
}

/// The smear behind the blade: a fading fan of its colour and a bright streak where its point went.
fn smear(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    ps: &Pose,
    pl: &Pal,
    theme: usize,
    w: f64,
    t: f64,
    fr: usize,
) {
    let (r_in, r_out) = (ps.l + GRIP + 0.04, ps.l + BLADE);
    let n = 16;
    for j in 0..n {
        let (s0, s1) = (j as f64 / n as f64, (j + 1) as f64 / n as f64);
        let (a0, a1) = (ps.phi - TRAIL * s0, ps.phi - TRAIL * s1);
        let qs = [
            add(ps.me, dirw(a0), r_in),
            add(ps.me, dirw(a0), r_out),
            add(ps.me, dirw(a1), r_out),
            add(ps.me, dirw(a1), r_in),
        ];
        let ats: Vec<vfx::At> = qs.iter().map(|q| vfx::at(cam, q[0], q[1], Y_BLADE)).collect();
        let z = ats.iter().map(|a| a.z).fold(f64::MAX, f64::min) - 0.01;
        let pts: Vec<P2> = ats.iter().map(|a| a.s).collect();
        let u = 1.0 - s0;
        vfx::poly(arr, depth, &pts, z, pl.trail, pl.smear * u * u);
    }
    // the point's streak
    let m = 22;
    let tip = r_out - 0.03;
    for j in 0..m {
        let (s0, s1) = (j as f64 / m as f64, (j + 1) as f64 / m as f64);
        let a = vfx::at(
            cam,
            ps.me[0] + dmath::cos(ps.phi - TRAIL * s0) * tip,
            ps.me[1] + dmath::sin(ps.phi - TRAIL * s0) * tip,
            Y_BLADE,
        );
        let b = vfx::at(
            cam,
            ps.me[0] + dmath::cos(ps.phi - TRAIL * s1) * tip,
            ps.me[1] + dmath::sin(ps.phi - TRAIL * s1) * tip,
            Y_BLADE,
        );
        let u = 1.0 - s0;
        beam(arr, depth, a.s, b.s, a.z.min(b.z) - 0.02, 3.4, pl.glow, 1.2 * u * u);
        beam(arr, depth, a.s, b.s, a.z.min(b.z) - 0.025, 1.2, WHITE, 0.8 * u * u * u);
    }
    match theme {
        // embers shed off the point, left behind where it was, rising and fading
        3 => {
            for i in 0..18u64 {
                let life = 0.7 + 0.3 * rnd(i, 1);
                let age = (t / life + rnd(i, 2)).fract() * life;
                let u = age / life;
                let a = ps.phi - w * age;
                let r = ps.l + BLADE * (0.45 + 0.55 * rnd(i, 3)) + 0.25 * u;
                let y = Y_BLADE + 0.6 * u + 0.1 * dmath::sin(9.0 * age + 6.0 * rnd(i, 4));
                let q = vfx::at(cam, ps.me[0] + dmath::cos(a) * r, ps.me[1] + dmath::sin(a) * r, y);
                let col = mix([255.0, 220.0, 120.0], [255.0, 70.0, 10.0], u);
                glow(arr, depth, q.s, 2.2, q.z - 0.02, col, 0.9 * (1.0 - u));
            }
        }
        // sparks crackle off the point
        1 => {
            for i in 0..2u64 {
                if rnd(fr as u64 * 31 + i, 7) < 0.55 {
                    let a = ps.phi - TRAIL * 0.5 * rnd(fr as u64 * 31 + i, 8);
                    let r = ps.l + BLADE * (0.5 + 0.5 * rnd(fr as u64 * 31 + i, 9));
                    let q0 = vfx::at(cam, ps.me[0] + dmath::cos(a) * r, ps.me[1] + dmath::sin(a) * r, Y_BLADE);
                    let a1 = a - 0.25;
                    let r1 = r + 0.25 * (rnd(fr as u64 * 31 + i, 10) - 0.5);
                    let q1 = vfx::at(
                        cam,
                        ps.me[0] + dmath::cos(a1) * r1,
                        ps.me[1] + dmath::sin(a1) * r1,
                        Y_BLADE + 0.15,
                    );
                    let pts = vfx::bolt_path(q0.s, q1.s, fr as u64 * 13 + i, 0.35, 2);
                    vfx::bolt(arr, depth, &pts, q0.z.min(q1.z) - 0.02, 1.0, pl.glow, 0.7);
                }
            }
        }
        _ => {}
    }
}

/// The chain from the bell to the pommel, trailing a little behind the turn.
fn chain(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, ps: &Pose, pl: &Pal, theme: usize, fr: usize) {
    let span = (ps.l - BELL).max(0.05);
    let n = ((span / 0.085).ceil() as usize).max(2);
    let pts: Vec<vfx::At> = (0..=n)
        .map(|j| {
            let s = j as f64 / n as f64;
            let a = ps.phi - 0.1 * dmath::sin(PI * s);
            let r = BELL + span * s;
            let q = add(ps.me, dirw(a), r);
            vfx::at(cam, q[0], q[1], Y_BELL + (Y_BLADE - Y_BELL) * s)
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
    let u = dirw(ps.phi);
    let nl = dirw(ps.phi + PI * 0.5);
    let pommel = add(ps.me, u, ps.l);
    let guard = add(ps.me, u, ps.l + GRIP);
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
        let g = p16(dmath::cos(2.0 * (ps.phi + PI * 0.25)).max(0.0));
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
