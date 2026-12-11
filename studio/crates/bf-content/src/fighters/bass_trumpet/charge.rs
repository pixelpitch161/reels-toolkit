//! BASS TRUMPET's level 3 special SHIELD CHARGE (try-out SL2, `bf_sim::brain::btrumpet::charge`) in the picture:
//! four round shields rise round the horn and whirl up, faster and faster, into a glowing blur with a ring of light
//! under it on the floor; then they swing round and lock in a wall in front of it (a flash on each boss) and it
//! charges, the shields glowing hot, speed streaks and embers behind it and its track burning on the floor. Where it
//! meets them, a big burst of sparks flung on along its way and a shock ring on the floor; where they hit the rope
//! after it (the slam), another burst; a charge that misses ends against the rope in a shower of sparks.
//!
//! Four themes, from `bs_wind` (the engine's `SL2E`, `SL2G`, `SL2S`, `SL2I`): 0 ember (red-hot shields with gold
//! rims), 1 gold (gilded shields, white light), 2 storm (slate shields with lightning crackling between them), 3
//! black iron (black shields with glowing red rims).

#![allow(clippy::too_many_arguments)]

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

/// How far from the horn's centre the shields whirl, and stand once locked; how far apart (radians) they stand in
/// the wall; their middle's height and their radius.
const ORBIT: f64 = 1.35;
const FAN: f64 = 1.15;
const GAP: f64 = 0.6;
const Y: f64 = 0.62;
const R: f64 = 0.46;
/// How far the shields lean toward the camera's view (radians): one facing the camera leans its top back, one
/// facing away leans its top out, so the camera above sees each as a disc, not edge on.
const TILT: f64 = 0.5;
/// The whirl: radians a second as it starts and once wound up.
const W0: f64 = 3.0;
const W1: f64 = 18.0;
/// Seconds the shields take to rise, stay locked after the charge, and fade.
const RISE: f64 = 0.2;
const HOLD: f64 = 0.3;
const FADE: f64 = 0.35;
/// Seconds a burst, a shock ring, a lock flash and the burning track last.
const BURST: f64 = 0.55;
const SHOCK: f64 = 0.55;
const FLASH: f64 = 0.22;
const TRACK: f64 = 1.4;
/// How long after the hit a rope they reach is the slam.
const SLAM_AFTER: f64 = 1.2;
const WHITE: V3 = [255.0, 255.0, 255.0];

/// One theme's colours.
#[derive(Clone, Copy, Debug)]
struct Sc {
    face: V3,
    rim: V3,
    boss: V3,
    dark: V3,
    glow: V3,
    fire: [V3; 3],
}

fn sc(theme: usize) -> Sc {
    match theme {
        1 => Sc {
            face: [214.0, 158.0, 36.0],
            rim: [255.0, 242.0, 190.0],
            boss: [255.0, 250.0, 226.0],
            dark: [110.0, 72.0, 14.0],
            glow: [255.0, 214.0, 110.0],
            fire: [[201.0, 138.0, 28.0], [255.0, 214.0, 90.0], [255.0, 248.0, 210.0]],
        },
        2 => Sc {
            face: [70.0, 78.0, 112.0],
            rim: [207.0, 224.0, 255.0],
            boss: [255.0, 255.0, 255.0],
            dark: [22.0, 24.0, 38.0],
            glow: [160.0, 196.0, 255.0],
            fire: [[90.0, 110.0, 190.0], [170.0, 200.0, 255.0], [255.0, 255.0, 255.0]],
        },
        3 => Sc {
            face: [44.0, 42.0, 46.0],
            rim: [255.0, 96.0, 40.0],
            boss: [210.0, 206.0, 214.0],
            dark: [14.0, 12.0, 14.0],
            glow: [255.0, 84.0, 30.0],
            fire: [[150.0, 24.0, 12.0], [255.0, 84.0, 30.0], [255.0, 196.0, 120.0]],
        },
        _ => Sc {
            face: [184.0, 48.0, 26.0],
            rim: [255.0, 224.0, 122.0],
            boss: [255.0, 243.0, 200.0],
            dark: [92.0, 20.0, 10.0],
            glow: [255.0, 120.0, 30.0],
            fire: [[184.0, 38.0, 26.0], [255.0, 122.0, 30.0], [255.0, 224.0, 122.0]],
        },
    }
}

/// One charge, from its events.
#[derive(Clone, Debug, Default)]
struct One {
    theme: usize,
    /// When it began to wind up, and for how long.
    t_wind: f64,
    wind: f64,
    /// When the shields began to lock, for how long, and the way they face.
    t_lock: Option<f64>,
    lock: f64,
    u_lock: W2,
    /// When it set off, and its way then.
    t_go: Option<f64>,
    u_go: W2,
    /// When and where it stopped, and how (0 it hit them, 1 a rope, 2 out of time).
    t_stop: Option<f64>,
    how: i64,
    p_stop: W2,
    /// The hit: when, where, its way.
    hit: Option<(f64, W2, W2)>,
    /// Their rope slam after it: when and where.
    slam: Option<(f64, W2)>,
    /// Its run, one point a recording frame: when, where, which way.
    path: Vec<(f64, W2, W2)>,
}

impl One {
    /// When it is all over (the shields gone).
    fn t_end(&self) -> f64 {
        self.t_stop.unwrap_or(self.t_wind + self.wind + self.lock + 1.2) + HOLD + FADE
    }

    /// The way the shields face at `t` (once they lock).
    fn face(&self, t: f64) -> W2 {
        if let Some((th, _, u)) = self.hit
            && t >= th
        {
            return u;
        }
        let mut u = match (self.t_lock, self.t_go) {
            (_, Some(g)) if t >= g => self.u_go,
            (Some(tl), Some(_)) => {
                // the wall turns from where it first aimed to where it goes
                let (a0, a1) = (
                    dmath::atan2(self.u_lock[1], self.u_lock[0]),
                    dmath::atan2(self.u_go[1], self.u_go[0]),
                );
                dirw(a0 + ang_d(a0, a1) * smooth((t - tl) / self.lock.max(1e-6)))
            }
            _ => self.u_lock,
        };
        for &(tp, _, d) in &self.path {
            if tp > t {
                break;
            }
            u = d;
        }
        u
    }
}

/// The charges, read off the fight's events.
#[derive(Clone, Debug, Default)]
pub(super) struct Charge {
    ones: Vec<One>,
}

fn ramp(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

fn smooth(x: f64) -> f64 {
    let x = ramp(x);
    x * x * (3.0 - 2.0 * x)
}

fn dirw(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn add(p: W2, u: W2, s: f64) -> W2 {
    [p[0] + u[0] * s, p[1] + u[1] * s]
}

fn ang_d(a: f64, b: f64) -> f64 {
    let d = (b - a).rem_euclid(TAU);
    if d > dmath::PI { d - TAU } else { d }
}

/// The whirl `tau` seconds after it began to wind up over `wind`: how far it has turned and how fast it turns.
fn whirl(tau: f64, wind: f64) -> (f64, f64) {
    let wind = wind.max(1e-6);
    if tau <= wind {
        let s = ramp(tau / wind);
        (W0 * tau + (W1 - W0) * wind * s * s * s / 3.0, W0 + (W1 - W0) * s * s)
    } else {
        (W0 * wind + (W1 - W0) * wind / 3.0 + W1 * (tau - wind), W1)
    }
}

impl Charge {
    /// Reads fighter `k`'s charges off the fight's events, and each run's points off the recording.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Charge {
        let mut ones: Vec<One> = Vec::new();
        for e in &p.rec.events {
            let who = e.who();
            if who == Some(1 - k) && e.kind == "rope" {
                // their rope after the hit is the slam
                if let Some(o) = ones.last_mut()
                    && let Some((th, _, _)) = o.hit
                    && o.slam.is_none()
                    && e.t - th < SLAM_AFTER
                {
                    o.slam = Some((e.t, [e.f(5), e.f(6)]));
                }
                continue;
            }
            if who != Some(k) {
                continue;
            }
            match e.kind.as_str() {
                "bs_wind" => ones.push(One {
                    theme: e.i(3).clamp(0, 3) as usize,
                    t_wind: e.t,
                    wind: e.f(4),
                    u_lock: [1.0, 0.0],
                    u_go: [1.0, 0.0],
                    ..One::default()
                }),
                "bs_lock" => {
                    if let Some(o) = ones.last_mut() {
                        o.t_lock = Some(e.t);
                        o.u_lock = [e.f(5), e.f(6)];
                        o.lock = e.f(7);
                    }
                }
                "bs_go" => {
                    if let Some(o) = ones.last_mut() {
                        o.t_go = Some(e.t);
                        o.u_go = [e.f(5), e.f(6)];
                    }
                }
                "bs_hit" => {
                    if let Some(o) = ones.last_mut() {
                        o.hit = Some((e.t, [e.f(3), e.f(4)], [e.f(5), e.f(6)]));
                    }
                }
                "bs_stop" => {
                    if let Some(o) = ones.last_mut() {
                        o.t_stop = Some(e.t);
                        o.p_stop = [e.f(3), e.f(4)];
                        o.how = e.i(5);
                    }
                }
                _ => {}
            }
        }
        for o in &mut ones {
            let (Some(t0), Some(t1)) = (o.t_go, o.t_stop) else {
                continue;
            };
            let mut last: Option<W2> = None;
            let mut u = o.u_go;
            let n = ((t1 - t0) * 30.0).ceil().max(1.0) as usize;
            for j in 0..=n {
                let t = t0 + (t1 - t0) * j as f64 / n as f64;
                let q = p.run.p(p.sim_i(t), k);
                if let Some(l) = last {
                    let d = [q[0] - l[0], q[1] - l[1]];
                    let m = dmath::hypot(d[0], d[1]);
                    if m > 1e-4 {
                        u = [d[0] / m, d[1] / m];
                    }
                }
                o.path.push((t, q, u));
                last = Some(q);
            }
        }
        Charge { ones }
    }

    fn live(&self, t: f64) -> impl Iterator<Item = &One> {
        self.ones
            .iter()
            .filter(move |o| t >= o.t_wind && t <= o.t_end().max(o.t_wind + 2.0))
    }

    /// On the floor: a ring of light under the whirling shields, the charge's burning track, and shock rings where it
    /// hit them, where they hit the rope, and where it hit the rope.
    pub(super) fn canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>, k: usize) {
        let t = c.t;
        let ones: Vec<&One> = self.live(t).collect();
        if ones.is_empty() {
            return;
        }
        let me = c.fs[k].p;
        for o in ones {
            let pl = sc(o.theme);
            let (glo, hot, core) = (light(pl.glow), light(pl.fire[1]), light(pl.fire[2]));
            // the whirl's ring of light, brightest once wound up, gone as the shields lock
            let tau = t - o.t_wind;
            let (_, w) = whirl(tau, o.wind);
            let kl = o.t_lock.map_or(0.0, |tl| smooth((t - tl) / (0.8 * o.lock.max(1e-6))));
            let blur = ramp((w - 6.0) / 10.0) * (1.0 - kl) * ramp(tau / RISE);
            // the track: the run so far
            let run: Vec<&(f64, W2, W2)> = o.path.iter().filter(|q| q.0 <= t).collect();
            let gone = o.t_stop.map_or(0.0, |ts| ramp((t - ts) / TRACK));
            let mut shocks: Vec<(W2, f64, f64)> = Vec::new();
            if let Some((th, at, _)) = o.hit {
                shocks.push((at, t - th, 1.0));
            }
            if let Some((ts, at)) = o.slam {
                shocks.push((at, t - ts, 0.8));
            }
            if o.how == 1
                && let Some(ts) = o.t_stop
            {
                shocks.push((o.p_stop, t - ts, 0.6));
            }
            let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
            for q in &run {
                for ax in 0..2 {
                    lo[ax] = lo[ax].min(q.1[ax] - 0.5);
                    hi[ax] = hi[ax].max(q.1[ax] + 0.5);
                }
            }
            for (j, li) in ic.iter_mut().enumerate() {
                let q = [c.sxp[j], c.szp[j]];
                if blur > 0.0 {
                    let d = dmath::hypot(q[0] - me[0], q[1] - me[1]);
                    let band = 1.0 - (d - ORBIT).abs() / 0.28;
                    if band > 0.0 {
                        let v = steps(c, j, band * blur) * 0.55;
                        for ch in 0..3 {
                            li[ch] += v * glo[ch];
                        }
                    }
                }
                if run.len() > 1 && gone < 1.0 && q[0] > lo[0] && q[0] < hi[0] && q[1] > lo[1] && q[1] < hi[1] {
                    let mut best = (f64::MAX, 0.0);
                    for s in run.windows(2) {
                        let (a, b) = (s[0].1, s[1].1);
                        let ab = [b[0] - a[0], b[1] - a[1]];
                        let l2 = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-9);
                        let x = (((q[0] - a[0]) * ab[0] + (q[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0);
                        let d = dmath::hypot(q[0] - a[0] - ab[0] * x, q[1] - a[1] - ab[1] * x);
                        if d < best.0 {
                            best = (d, s[0].0 + (s[1].0 - s[0].0) * x);
                        }
                    }
                    let (d, tq) = best;
                    if d < 0.34 {
                        let w = 1.0 - d / 0.34;
                        let fade = 1.0 - gone;
                        let m = 1.0 - 0.4 * steps(c, j, w) * fade.sqrt();
                        for ch in li.iter_mut() {
                            *ch *= m;
                        }
                        let heat = (1.0 - ramp((t - tq) / 0.6)) * w * fade;
                        let v = steps(c, j, heat) * 0.9;
                        let col = if d < 0.1 { core } else { hot };
                        for ch in 0..3 {
                            li[ch] += v * col[ch];
                        }
                    }
                }
                for &(at, age, big) in &shocks {
                    if !(0.0..SHOCK).contains(&age) {
                        continue;
                    }
                    let d = dmath::hypot(q[0] - at[0], q[1] - at[1]);
                    let r = 0.4 + 4.2 * big * age;
                    let band = 1.0 - (d - r).abs() / (0.14 * big);
                    if band > 0.0 {
                        let v = steps(c, j, band) * (1.0 - age / SHOCK);
                        for ch in 0..3 {
                            li[ch] += v * hot[ch];
                        }
                    }
                    if age < 0.15 && d < 1.1 * big {
                        let v = steps(c, j, (1.1 * big - d) / (0.6 * big)) * (1.0 - age / 0.15);
                        for ch in 0..3 {
                            li[ch] += v * glo[ch];
                        }
                    }
                }
            }
        }
    }

    /// Over the ring: the shields (whirling with their blur, then locked in a wall), the charge's streaks and embers,
    /// and the bursts.
    pub(super) fn over(&self, f: &FrameCtx<'_>, k: usize, arr: &mut Img<f32>, depth: &Img<f32>) {
        let t = f.t;
        let me = f.fs[k].p;
        for o in self.live(t) {
            let pl = sc(o.theme);
            let tau = t - o.t_wind;
            let (phi, w) = whirl(tau, o.wind);
            let kl = o.t_lock.map_or(0.0, |tl| smooth((t - tl) / (0.8 * o.lock.max(1e-6))));
            let fade = o.t_stop.map_or(1.0, |ts| 1.0 - ramp((t - ts - HOLD) / FADE));
            let a = ramp(tau / RISE) * fade;
            let going = o.t_go.is_some_and(|g| t >= g) && o.t_stop.is_none_or(|s| t < s + 0.08);
            let hot = if going {
                1.0
            } else {
                ramp((w - 8.0) / 10.0) * (1.0 - kl)
            };
            let face = o.face(t);
            let fa = dmath::atan2(face[1], face[0]);
            let blur = ramp((w - 6.0) / 10.0) * (1.0 - kl);
            // the four shields, and the ghosts of their whirl
            let mut items: Vec<(f64, W2, f64, f64)> = Vec::new();
            for i in 0..4 {
                let a0 = phi + i as f64 * TAU / 4.0;
                let a1 = fa + (i as f64 - 1.5) * GAP;
                let th = a0 + ang_d(a0, a1) * kl;
                let r = ORBIT + (FAN - ORBIT) * kl;
                let p = add(me, dirw(th), r);
                let z = vfx::at(f.cam, p[0], p[1], Y).z;
                items.push((z, p, th, a));
                if blur > 0.05 {
                    for g in 1..=3 {
                        let tg = th - w * 0.012 * g as f64;
                        let pg = add(me, dirw(tg), r);
                        let zg = vfx::at(f.cam, pg[0], pg[1], Y).z;
                        items.push((zg, pg, tg, a * blur * (0.45 - 0.12 * g as f64)));
                    }
                }
            }
            // the blur: a band of light along the whirl behind each shield
            if blur > 0.05 {
                for i in 0..4 {
                    let a0 = phi + i as f64 * TAU / 4.0;
                    let len = (w * 0.07).min(1.5);
                    let n = 8;
                    for j in 0..n {
                        let (b0, b1) = (a0 - len * j as f64 / n as f64, a0 - len * (j + 1) as f64 / n as f64);
                        let (q0, q1) = (add(me, dirw(b0), ORBIT), add(me, dirw(b1), ORBIT));
                        let (s0, s1) = (vfx::at(f.cam, q0[0], q0[1], Y), vfx::at(f.cam, q1[0], q1[1], Y));
                        let fall = 1.0 - j as f64 / n as f64;
                        beam(
                            arr,
                            depth,
                            s0.s,
                            s1.s,
                            s0.z.min(s1.z) - 0.02,
                            1.6 * R * s0.ppu,
                            pl.glow,
                            0.5 * blur * a * fall,
                        );
                    }
                }
            }
            if o.theme == 2 && blur > 0.3 && !f.f.is_multiple_of(2) {
                // the storm: lightning jumps from shield to shield
                for i in 0..4 {
                    let (pa, pb) = (items[i * 4].1, items[((i + 1) % 4) * 4].1);
                    let (sa, sb) = (
                        vfx::at(f.cam, pa[0], pa[1], Y + 0.1),
                        vfx::at(f.cam, pb[0], pb[1], Y + 0.1),
                    );
                    let pts = vfx::bolt_path(sa.s, sb.s, f.f as u64 * 7 + i as u64, 0.3, 3);
                    vfx::bolt(arr, depth, &pts, sa.z.min(sb.z) - 0.1, 1.0, pl.glow, 1.1 * blur * a);
                }
            }
            if going {
                streaks(arr, depth, f.cam, me, face, &pl, o, t);
            }
            items.sort_by(|x, y| y.0.total_cmp(&x.0));
            for (_, p, th, al) in items {
                shield(arr, depth, f.cam, p, th, &pl, al, hot, o.theme);
            }
            // the lock: a flash on each boss
            if let Some(tl) = o.t_lock {
                let age = t - (tl + 0.8 * o.lock);
                if (0.0..FLASH).contains(&age) {
                    for i in 0..4 {
                        let p = add(me, dirw(fa + (i as f64 - 1.5) * GAP), FAN + 0.04);
                        let c = vfx::at(f.cam, p[0], p[1], Y);
                        star(
                            arr,
                            depth,
                            c.s,
                            9.0 * (1.0 - age / FLASH) + 2.0,
                            c.z - 0.3,
                            pl.boss,
                            1.0 - age / FLASH,
                        );
                    }
                }
            }
            if let Some((th, at, u)) = o.hit {
                let age = t - th;
                if (0.0..BURST).contains(&age) {
                    burst(arr, depth, f.cam, at, u, age / BURST, &pl, o.theme, th, 1.0);
                }
            }
            if let Some((ts, at)) = o.slam {
                let age = t - ts;
                if (0.0..BURST).contains(&age) {
                    // back off the rope they hit
                    let u = if at[0].abs() > at[1].abs() {
                        [-at[0].signum(), 0.0]
                    } else {
                        [0.0, -at[1].signum()]
                    };
                    burst(arr, depth, f.cam, at, u, age / BURST, &pl, o.theme, ts, 0.75);
                }
            }
            if o.how == 1
                && let Some(ts) = o.t_stop
            {
                let age = t - ts;
                if (0.0..BURST).contains(&age) {
                    let at = add(o.p_stop, face, 0.6);
                    burst(
                        arr,
                        depth,
                        f.cam,
                        at,
                        [-face[0], -face[1]],
                        age / BURST,
                        &pl,
                        o.theme,
                        ts,
                        0.55,
                    );
                }
            }
        }
    }
}

/// One round shield standing up at floor point `p`, its face turned to floor angle `th`: its face, a dark edge and
/// its rim, and on the side that faces the camera an inner ring and the boss; glowing when `hot`.
fn shield(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, p: W2, th: f64, pl: &Sc, a: f64, hot: f64, theme: usize) {
    if a <= 0.01 {
        return;
    }
    let c = vfx::at(cam, p[0], p[1], Y);
    if c.ppu <= 0.0 {
        return;
    }
    let n = dirw(th);
    let tg = [-n[1], n[0]];
    // which way on the floor is away from the camera
    let (gx, gz) = (
        vfx::at(cam, p[0] + 0.05, p[1], Y).z - c.z,
        vfx::at(cam, p[0], p[1] + 0.05, Y).z - c.z,
    );
    let gm = dmath::hypot(gx, gz).max(1e-9);
    let tilt = -TILT * (n[0] * gx + n[1] * gz) / gm;
    let (ct, st) = (dmath::cos(tilt), dmath::sin(tilt));
    let ring = |f: f64| -> Vec<P2> {
        (0..20)
            .map(|j| {
                let q = TAU * j as f64 / 20.0;
                let up = R * f * dmath::sin(q);
                let w = add(add(p, tg, R * f * dmath::cos(q)), n, -st * up);
                vfx::at(cam, w[0], w[1], Y + ct * up).s
            })
            .collect()
    };
    // the face's normal leans up as the shield leans back
    let out = add(p, n, 0.05 * ct);
    let front = vfx::at(cam, out[0], out[1], Y + 0.05 * st).z < c.z;
    let z = c.z - 0.02;
    if hot > 0.0 {
        glow(arr, depth, c.s, 1.9 * R * c.ppu, z, pl.glow, 0.45 * hot * a);
    }
    let pts = ring(1.0);
    let face = if front { pl.face } else { pl.face.map(|x| x * 0.72) };
    let face = if theme == 3 && hot > 0.0 {
        // black iron warms toward red as it whirls and charges
        [face[0] + 60.0 * hot, face[1] + 8.0 * hot, face[2]]
    } else {
        face
    };
    vfx::poly(arr, depth, &pts, z, face, a);
    vfx::outline(arr, depth, &pts, z, (0.07 * c.ppu).max(2.5), pl.dark, a);
    vfx::outline(arr, depth, &pts, z - 0.001, (0.04 * c.ppu).max(1.5), pl.rim, a);
    if front {
        vfx::outline(arr, depth, &ring(0.6), z - 0.002, 1.0, pl.rim, 0.55 * a);
        let boss = ring(0.2);
        vfx::poly(arr, depth, &boss, z - 0.003, pl.boss, a);
    } else {
        // its back: the grip across it
        let r = ring(0.72);
        vfx::seg(
            arr,
            depth,
            r[0],
            r[10],
            z - 0.002,
            (0.07 * c.ppu).max(2.0),
            pl.dark,
            0.85 * a,
        );
        vfx::seg(arr, depth, r[0], r[10], z - 0.003, 1.0, pl.rim, 0.5 * a);
    }
}

/// The charge under way: speed streaks and embers behind it.
fn streaks(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, me: W2, u: W2, pl: &Sc, o: &One, t: f64) {
    for i in 0..4 {
        let fi = i as f64;
        let side = [-u[1], u[0]];
        let off = (fi - 1.5) * 0.22;
        let q0 = add(add(me, u, -0.65 - 0.2 * fi), side, off);
        let q1 = add(add(me, u, -1.5 - 0.35 * fi), side, off);
        let h = 0.25 + 0.15 * fi;
        let (s0, s1) = (vfx::at(cam, q0[0], q0[1], h), vfx::at(cam, q1[0], q1[1], h));
        let z = s0.z.min(s1.z) + 0.05;
        beam(arr, depth, s1.s, s0.s, z, 3.0, pl.fire[1], 0.6);
        vfx::seg(arr, depth, s1.s, s0.s, z - 0.01, 1.0, pl.fire[2], 0.8);
    }
    let seed = (o.t_wind * 1000.0) as u64;
    let fr = (t * 30.0) as u64;
    for e in 0..10u64 {
        let r = |n: u64| vfx::rnd(seed + fr, e + n);
        let back = 0.5 + 1.2 * r(0);
        let side = (r(20) - 0.5) * 0.9;
        let up = 0.1 + 0.8 * r(40);
        let q = add(add(me, u, -back), [-u[1], u[0]], side);
        let at = vfx::at(cam, q[0], q[1], up);
        vfx::pix(arr, depth, at.s, at.z, pl.fire[(e % 3) as usize], 0.9);
    }
}

/// A burst of light where it hit them (or the rope): a star, a glow, sparks flung on along `u`; the storm's bolt
/// from above. `big` scales it.
fn burst(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    at: W2,
    u: W2,
    x: f64,
    pl: &Sc,
    theme: usize,
    t0: f64,
    big: f64,
) {
    let c = vfx::at(cam, at[0], at[1], 0.55);
    let k = 1.0 - x;
    star(arr, depth, c.s, (26.0 * k + 4.0) * big, c.z - 0.6, pl.boss, k);
    glow(
        arr,
        depth,
        c.s,
        1.1 * big * c.ppu * (0.6 + 0.6 * x),
        c.z - 0.6,
        pl.glow,
        0.75 * k,
    );
    let seed = (t0 * 1000.0) as u64;
    let age = x * BURST;
    let n = (22.0 * big) as u64;
    for i in 0..n {
        let a = dmath::atan2(u[1], u[0]) + (vfx::rnd(seed, i) - 0.5) * 2.6;
        let sp = (2.0 + 3.4 * vfx::rnd(seed, i + 40)) * big;
        let vy = 0.6 + 2.0 * vfx::rnd(seed, i + 80);
        let pos = |s: f64| {
            vfx::at(
                cam,
                at[0] + dmath::cos(a) * sp * s,
                at[1] + dmath::sin(a) * sp * s,
                (0.55 + vy * s - 4.0 * s * s).max(0.02),
            )
        };
        let (p0, p1) = (pos((age - 0.05).max(0.0)), pos(age));
        vfx::streak(arr, depth, p0.s, p1.s, p1.z - 0.3, pl.fire[(i % 3) as usize], 1.4 * k);
    }
    if theme == 2 && x < 0.5 {
        let top = (c.s.0 + 8.0, c.s.1 - 4.5 * c.ppu);
        let pts = vfx::bolt_path(top, c.s, seed, 0.3, 5);
        vfx::bolt(arr, depth, &pts, c.z - 0.6, 2.0, WHITE, 1.4 * (1.0 - 2.0 * x));
    }
}
