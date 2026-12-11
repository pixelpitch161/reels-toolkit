//! BASS TRUMPET's low special SPLITTING THE ANVIL (try-out AV1, `bf_sim::brain::btrumpet::anvil`) in the picture:
//! a giant anvil falls in front of it (its shadow growing on the floor), lands with a puff of dust and a ring on the
//! floor; the spinning blade comes round and one blow splits it (a flash on its face, a fountain of sparks, a white-hot
//! seam), and the two halves lean apart, red-hot inside. Three cracks of fire race out over the floor from the split,
//! fanned toward the enemy, each with a couple of short forks; where each ends the floor bursts in a geyser of fire
//! and broken floor (the middle one first and biggest), with a shock ring and a scorch; an enemy caught in the middle
//! burst is thrown up into the air. Then the cracks cool, the halves fade.
//!
//! Four themes, from `ba_drop` (the engine's `AV1E`, `AV1B`, `AV1G`, `AV1I`): 0 ember (an iron anvil glowing
//! orange, cracks of fire), 1 black iron (a black anvil with red-hot edges, cracks of lava and black smoke), 2 gold
//! (a gilded anvil, cracks of golden light), 3 ice (an anvil of ice, cracks of frost light and bursts of ice shards).

#![allow(clippy::too_many_arguments)]

use bf_core::dmath::{self, PI};
use bf_picture::bold::light;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::lab::{beam, glow, star, steps};

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;

use vfx::P2;

type W2 = [f64; 2];

/// Seconds the halves lean apart after the blow; seconds they stay after the last burst, and fade.
const PART: f64 = 0.25;
const STAY: f64 = 1.1;
const FADE: f64 = 0.35;
/// Seconds a burst, its shock ring, the blow's flash and the landing's ring last; how long a crack glows after its
/// burst, and its scorch stays.
const BURST: f64 = 0.7;
const SHOCK: f64 = 0.5;
const FLASH: f64 = 0.2;
const LAND: f64 = 0.35;
const COOL: f64 = 1.4;
const CHAR: f64 = 2.6;
/// How high the anvil starts its fall, and how big it is drawn (its pieces below are at 1).
const FALL_H: f64 = 3.6;
const SIZE: f64 = 1.35;
/// How high, and for how long, a burst throws the enemy: the middle one, a side one.
const LIFT: [(f64, f64); 2] = [(1.0, 0.6), (0.4, 0.4)];
/// Points along a crack, how far it wanders from its line, and its forks (where along it, which side, how long).
const N: usize = 16;
const WANDER: f64 = 0.13;
const FORKS: [(usize, f64, f64); 3] = [(4, 1.0, 0.4), (8, -1.0, 0.34), (12, 1.0, 0.26)];
const WHITE: V3 = [255.0, 255.0, 255.0];

/// One theme's colours.
#[derive(Clone, Copy, Debug)]
struct Sc {
    /// The anvil: its iron, its shadow side, its ink, its lit edge, and inside it where it split.
    body: V3,
    shade: V3,
    ink: V3,
    edge: V3,
    top: V3,
    hot: V3,
    /// The cracks and bursts: outer, middle, core; and the glow round them.
    fire: [V3; 3],
    glow: V3,
    /// Broken floor flung up by a burst, and the crack's dark lips.
    chunk: V3,
    crev: V3,
}

fn sc(theme: usize) -> Sc {
    match theme {
        1 => Sc {
            body: [50.0, 48.0, 54.0],
            shade: [22.0, 20.0, 24.0],
            ink: [4.0, 4.0, 6.0],
            edge: [255.0, 84.0, 40.0],
            top: [118.0, 114.0, 124.0],
            hot: [255.0, 60.0, 20.0],
            fire: [[140.0, 20.0, 10.0], [255.0, 64.0, 20.0], [255.0, 180.0, 110.0]],
            glow: [255.0, 56.0, 18.0],
            chunk: [30.0, 26.0, 28.0],
            crev: [14.0, 6.0, 6.0],
        },
        2 => Sc {
            body: [222.0, 168.0, 44.0],
            shade: [150.0, 98.0, 20.0],
            ink: [84.0, 52.0, 8.0],
            edge: [255.0, 246.0, 200.0],
            top: [255.0, 236.0, 160.0],
            hot: [255.0, 236.0, 150.0],
            fire: [[214.0, 150.0, 30.0], [255.0, 218.0, 96.0], [255.0, 250.0, 220.0]],
            glow: [255.0, 214.0, 110.0],
            chunk: [190.0, 140.0, 40.0],
            crev: [70.0, 40.0, 6.0],
        },
        3 => Sc {
            body: [168.0, 214.0, 240.0],
            shade: [96.0, 150.0, 196.0],
            ink: [30.0, 60.0, 104.0],
            edge: [245.0, 252.0, 255.0],
            top: [232.0, 248.0, 255.0],
            hot: [210.0, 244.0, 255.0],
            fire: [[70.0, 150.0, 224.0], [150.0, 222.0, 255.0], [240.0, 252.0, 255.0]],
            glow: [150.0, 214.0, 255.0],
            chunk: [200.0, 236.0, 255.0],
            crev: [20.0, 44.0, 86.0],
        },
        _ => Sc {
            body: [74.0, 68.0, 74.0],
            shade: [34.0, 28.0, 32.0],
            ink: [16.0, 8.0, 6.0],
            edge: [255.0, 150.0, 60.0],
            top: [170.0, 160.0, 156.0],
            hot: [255.0, 120.0, 30.0],
            fire: [[184.0, 38.0, 26.0], [255.0, 122.0, 30.0], [255.0, 224.0, 122.0]],
            glow: [255.0, 120.0, 30.0],
            chunk: [60.0, 40.0, 36.0],
            crev: [26.0, 10.0, 6.0],
        },
    }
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

fn sub(a: W2, b: W2) -> W2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn len(v: W2) -> f64 {
    dmath::hypot(v[0], v[1])
}

/// The distance from `q` to the segment `a`-`b`, and how far along it (0 to 1) the closest point is.
fn to_seg(q: W2, a: W2, b: W2) -> (f64, f64) {
    let ab = sub(b, a);
    let l2 = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-9);
    let x = (((q[0] - a[0]) * ab[0] + (q[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0);
    (dmath::hypot(q[0] - a[0] - ab[0] * x, q[1] - a[1] - ab[1] * x), x)
}

/// One crack: its points from the anvil out, and its forks (each from a point of the crack).
#[derive(Clone, Debug, Default)]
struct Crack {
    pts: Vec<W2>,
    forks: Vec<(usize, W2)>,
    /// When its burst comes, and whether that burst landed.
    t_burst: Option<f64>,
    landed: bool,
}

impl Crack {
    fn new(at: W2, end: W2, seed: u64) -> Crack {
        let d = sub(end, at);
        let l = len(d).max(1e-6);
        let u = [d[0] / l, d[1] / l];
        let side = [-u[1], u[0]];
        let pts: Vec<W2> = (0..=N)
            .map(|j| {
                let s = j as f64 / N as f64;
                // it wanders, less near its ends
                // it zigzags, and wanders a little, less near its ends
                let w = if j == 0 || j == N {
                    0.0
                } else {
                    let zig = if j % 2 == 0 { 1.0 } else { -1.0 } * (0.03 + 0.06 * vfx::rnd(seed, j as u64));
                    let drift = (vfx::rnd(seed, 30 + j as u64 / 4) - 0.5) * 2.0 * WANDER;
                    (zig + drift)
                        * (1.0 - {
                            let m = (2.0 * s - 1.0) * (2.0 * s - 1.0);
                            m * m
                        })
                };
                add(add(at, u, l * s), side, w)
            })
            .collect();
        let forks = FORKS
            .iter()
            .map(|&(j, sgn, fl)| {
                let a = dmath::atan2(u[1], u[0]) + sgn * (0.55 + 0.3 * vfx::rnd(seed, 50 + j as u64));
                (j, add(pts[j], dirw(a), fl))
            })
            .collect();
        Crack {
            pts,
            forks,
            t_burst: None,
            landed: false,
        }
    }
}

/// One anvil, from its events.
#[derive(Clone, Debug, Default)]
struct One {
    theme: usize,
    /// Where it lands, the way it faces (toward them), when it began to fall and for how long.
    at: W2,
    way: W2,
    t_drop: f64,
    drop: f64,
    /// The blow, and how long the cracks run.
    t_split: Option<f64>,
    crack: f64,
    cracks: Vec<Crack>,
}

impl One {
    /// When the last burst came (or would have).
    fn t_last(&self) -> f64 {
        match self.t_split {
            Some(ts) => self
                .cracks
                .iter()
                .filter_map(|c| c.t_burst)
                .fold(ts + self.crack, f64::max),
            None => self.t_drop + self.drop + 2.0,
        }
    }

    /// When it is all over (the halves gone, the scorch cooled).
    fn t_end(&self) -> f64 {
        self.t_last() + CHAR + 0.6
    }

    /// The halves' fade (1 whole, 0 gone).
    fn there(&self, t: f64) -> f64 {
        1.0 - ramp((t - self.t_last() - STAY) / FADE)
    }

    /// How far the anvil still has to fall (0 landed).
    fn height(&self, t: f64) -> f64 {
        let s = ramp((t - self.t_drop) / self.drop.max(1e-6));
        FALL_H * (1.0 - s * s)
    }

    /// How far crack `i`'s tip has run at `t` (0 to 1).
    fn run(&self, t: f64) -> f64 {
        self.t_split
            .map_or(0.0, |ts| bf_picture::bold::ease_out((t - ts) / self.crack.max(1e-6)))
    }
}

/// The anvils, read off the fight's events.
#[derive(Clone, Debug, Default)]
pub(super) struct Anvil {
    ones: Vec<One>,
}

/// The anvil's solid pieces, each a box tapered at its top: in its own frame, `x` across the way (the horn at
/// minus, the heel at plus), `y` along the way, `h` up. Each is (x0, x1, y half-width at the bottom, at the top,
/// h0, h1, x inset at the top).
const PIECES: [(f64, f64, f64, f64, f64, f64, f64); 5] = [
    // the foot
    (-0.55, 0.55, 0.32, 0.26, 0.0, 0.16, 0.06),
    // the waist
    (-0.3, 0.34, 0.2, 0.18, 0.16, 0.44, 0.0),
    // flaring out under the face
    (-0.3, 0.34, 0.18, 0.27, 0.44, 0.56, -0.12),
    // the face
    (-0.42, 0.66, 0.27, 0.27, 0.56, 0.84, 0.0),
    // the horn, tapering to a point
    (-0.98, -0.42, 0.03, 0.22, 0.62, 0.84, 0.0),
];

/// A solid's eight corners in the anvil's frame: bottom four, then top four, each x0-y0, x1-y0, x1-y1, x0-y1.
fn corners(i: usize) -> [[f64; 3]; 8] {
    let (x0, x1, yb, yt, h0, h1, ins) = PIECES[i];
    if i == 4 {
        // the horn: thin at its tip (x0), full where it meets the face (x1); its underside curves up to the tip
        return [
            [x0, -yb, h1 - 0.1],
            [x1, -yt, h0],
            [x1, yt, h0],
            [x0, yb, h1 - 0.1],
            [x0, -yb, h1],
            [x1, -yt, h1],
            [x1, yt, h1],
            [x0, yb, h1],
        ];
    }
    [
        [x0, -yb, h0],
        [x1, -yb, h0],
        [x1, yb, h0],
        [x0, yb, h0],
        [x0 + ins, -yt, h1],
        [x1 - ins, -yt, h1],
        [x1 - ins, yt, h1],
        [x0 + ins, yt, h1],
    ]
}

/// Faces of a box by corner index, wound the same way seen from outside: bottom, top, the four sides.
const FACES: [[usize; 4]; 6] = [
    [0, 3, 2, 1],
    [4, 5, 6, 7],
    [0, 1, 5, 4],
    [1, 2, 6, 5],
    [2, 3, 7, 6],
    [3, 0, 4, 7],
];

impl Anvil {
    /// Reads fighter `k`'s anvils off the fight's events.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Anvil {
        let mut ones: Vec<One> = Vec::new();
        for e in &p.rec.events {
            if e.who() != Some(k) {
                continue;
            }
            match e.kind.as_str() {
                "ba_drop" => ones.push(One {
                    theme: e.i(8).clamp(0, 3) as usize,
                    at: [e.f(3), e.f(4)],
                    way: [e.f(5), e.f(6)],
                    t_drop: e.t,
                    drop: e.f(7),
                    ..One::default()
                }),
                "ba_split" => {
                    if let Some(o) = ones.last_mut() {
                        o.t_split = Some(e.t);
                        o.at = [e.f(3), e.f(4)];
                        o.crack = e.f(11);
                        let seed = (e.t * 1000.0) as u64;
                        o.cracks = (0..3)
                            .map(|i| Crack::new(o.at, [e.f(5 + 2 * i), e.f(6 + 2 * i)], seed + 97 * i as u64))
                            .collect();
                    }
                }
                "ba_burst" => {
                    if let Some(o) = ones.last_mut() {
                        let i = e.i(5).clamp(0, 2) as usize;
                        if let Some(c) = o.cracks.get_mut(i) {
                            c.t_burst = Some(e.t);
                            c.landed = e.i(6) == 1;
                        }
                    }
                }
                _ => {}
            }
        }
        Anvil { ones }
    }

    fn live(&self, t: f64) -> impl Iterator<Item = &One> {
        self.ones.iter().filter(move |o| t >= o.t_drop && t <= o.t_end())
    }

    /// An enemy caught in a burst is thrown up into the air.
    pub(super) fn lift(&self, t: f64, st: &mut BallState) {
        for o in &self.ones {
            for (i, c) in o.cracks.iter().enumerate() {
                let Some(tb) = c.t_burst else {
                    continue;
                };
                let age = t - tb;
                let (h, secs) = LIFT[usize::from(i > 0)];
                if c.landed && (0.0..secs).contains(&age) {
                    let u = age / secs;
                    // up fast, down under gravity
                    let y = h * 4.0 * u * (1.0 - u);
                    st.lift = st.lift.max(y);
                    st.air_bias = st.air_bias.max(0.6 * ramp(y / 0.2));
                }
            }
        }
    }

    /// On the floor: the falling anvil's shadow, the ring where it lands, the cracks' charred edges and glow, and
    /// each burst's scorch and shock ring.
    pub(super) fn canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        for o in self.live(t) {
            let pl = sc(o.theme);
            let (glo, hot) = (light(pl.glow), light(pl.fire[1]));
            let land = o.t_drop + o.drop;
            let falling = t < land;
            let fall_s = ramp((t - o.t_drop) / o.drop.max(1e-6));
            let there = o.there(t);
            let run = o.run(t);
            let ts = o.t_split.unwrap_or(f64::MAX);
            // the cracks drawn so far, with the time each point was reached
            let mut segs: Vec<(W2, W2, f64, f64, usize)> = Vec::new();
            for (i, cr) in o.cracks.iter().enumerate() {
                let tip = run * N as f64;
                for j in 0..N {
                    if (j as f64) >= tip {
                        break;
                    }
                    let f = (tip - j as f64).clamp(0.0, 1.0);
                    let b = add(cr.pts[j], sub(cr.pts[j + 1], cr.pts[j]), f);
                    let tq = ts + o.crack * (j as f64 / N as f64).sqrt();
                    segs.push((cr.pts[j], b, tq, 1.0, i));
                }
                for &(j, end) in &cr.forks {
                    let f = ramp(tip - j as f64 - 0.5);
                    if f > 0.0 {
                        let b = add(cr.pts[j], sub(end, cr.pts[j]), f);
                        segs.push((cr.pts[j], b, ts + o.crack * 0.6, 0.6, i));
                    }
                }
            }
            let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
            for s in &segs {
                for q in [s.0, s.1] {
                    for ax in 0..2 {
                        lo[ax] = lo[ax].min(q[ax] - 0.5);
                        hi[ax] = hi[ax].max(q[ax] + 0.5);
                    }
                }
            }
            let mut shocks: Vec<(W2, f64, f64)> = Vec::new();
            if t >= land {
                shocks.push((o.at, t - land, 0.5));
            }
            let mut scorch: Vec<(W2, f64, f64)> = Vec::new();
            for (i, cr) in o.cracks.iter().enumerate() {
                if let Some(tb) = cr.t_burst {
                    let big = if i == 0 { 1.0 } else { 0.75 };
                    shocks.push((cr.pts[N], t - tb, big));
                    scorch.push((cr.pts[N], t - tb, big));
                }
            }
            for (j, li) in ic.iter_mut().enumerate() {
                let q = [c.sxp[j], c.szp[j]];
                // the anvil's shadow: small and faint high up, full and dark as it lands; under it after
                // (a round blot: the floor here does not know which way the camera looks)
                let grow = if falling { 0.35 + 0.65 * fall_s * fall_s } else { 1.0 };
                let r = 0.72 * SIZE * grow;
                let e = {
                    let rel = sub(q, o.at);
                    (rel[0] * rel[0] + rel[1] * rel[1]) / (r * r)
                };
                if e < 1.0 && there > 0.0 {
                    let dark = if falling { 0.15 + 0.4 * fall_s } else { 0.5 * there };
                    let m = 1.0 - dark * steps(c, j, 1.2 - e);
                    for ch in li.iter_mut() {
                        *ch *= m;
                    }
                }
                // the cracks: a charred edge, and the glow of the fire in them
                if !segs.is_empty() && q[0] > lo[0] && q[0] < hi[0] && q[1] > lo[1] && q[1] < hi[1] {
                    let mut best = (f64::MAX, 0.0, 1.0, 0);
                    for s in &segs {
                        let (d, _) = to_seg(q, s.0, s.1);
                        let d = d / s.3;
                        if d < best.0 {
                            best = (d, s.2, s.3, s.4);
                        }
                    }
                    let (d, tq, wd, i) = best;
                    let tb = o.cracks[i].t_burst;
                    let age_b = tb.map_or(-1.0, |tb| t - tb);
                    let cool = if age_b > 0.0 { 1.0 - ramp(age_b / COOL) } else { 1.0 };
                    let gone = if age_b > 0.0 {
                        1.0 - ramp((age_b - CHAR) / 0.6)
                    } else {
                        1.0
                    };
                    if d < 0.26 * wd && gone > 0.0 {
                        let w = 1.0 - d / (0.26 * wd);
                        let m = 1.0 - 0.5 * steps(c, j, w * 1.6) * gone;
                        for ch in li.iter_mut() {
                            *ch *= m;
                        }
                    }
                    if d < 0.5 && cool > 0.0 && t >= tq {
                        let flare = if (0.0..0.25).contains(&age_b) {
                            1.0 + 0.5 * (1.0 - age_b / 0.25)
                        } else {
                            1.0
                        };
                        let v = steps(c, j, (1.0 - d / 0.5) * cool * flare) * 0.55;
                        for ch in 0..3 {
                            li[ch] += v * glo[ch];
                        }
                    }
                }
                for &(at, age, big) in &shocks {
                    if !(0.0..SHOCK).contains(&age) {
                        continue;
                    }
                    let d = dmath::hypot(q[0] - at[0], q[1] - at[1]);
                    let r = 0.5 + 4.0 * big * age;
                    let band = 1.0 - (d - r).abs() / (0.14 * big.max(0.6));
                    if band > 0.0 {
                        let v = steps(c, j, band) * (1.0 - age / SHOCK);
                        for ch in 0..3 {
                            li[ch] += v * hot[ch];
                        }
                    }
                }
                for &(at, age, big) in &scorch {
                    if age < 0.0 || age > CHAR + 0.6 {
                        continue;
                    }
                    let d = dmath::hypot(q[0] - at[0], q[1] - at[1]);
                    let r = 0.85 * big;
                    if d < r {
                        let w = 1.0 - d / r;
                        let gone = 1.0 - ramp((age - CHAR) / 0.6);
                        let m = 1.0 - 0.55 * steps(c, j, w * 1.5) * gone * ramp(age / 0.1);
                        for ch in li.iter_mut() {
                            *ch *= m;
                        }
                        let heat = 1.0 - ramp(age / COOL);
                        let v = steps(c, j, w * heat) * 0.8;
                        for ch in 0..3 {
                            li[ch] += v * glo[ch];
                        }
                    }
                }
            }
        }
    }

    /// Over the ring: the anvil (falling, standing, split in two), the blow, the cracks' fire, and the bursts.
    pub(super) fn over(&self, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let t = f.t;
        for o in self.live(t) {
            let pl = sc(o.theme);
            let there = o.there(t);
            if there > 0.0 {
                anvil(arr, depth, f.cam, o, &pl, t, there);
            }
            // the landing: a puff of dust round its foot
            let land = o.t_drop + o.drop;
            let age = t - land;
            if (0.0..LAND).contains(&age) {
                dust(arr, depth, f.cam, o, &pl, age / LAND);
            }
            if let Some(ts) = o.t_split {
                let age = t - ts;
                if (0.0..0.45).contains(&age) {
                    blow(arr, depth, f.cam, o, &pl, age);
                }
                cracks(arr, depth, f.cam, o, &pl, t);
                for (i, cr) in o.cracks.iter().enumerate() {
                    if let Some(tb) = cr.t_burst {
                        let age = t - tb;
                        if (0.0..BURST).contains(&age) {
                            let big = if i == 0 { 1.0 } else { 0.72 };
                            burst(arr, depth, f.cam, cr.pts[N], age / BURST, &pl, o.theme, tb, big);
                        }
                    }
                }
            }
        }
    }
}

/// The anvil: falling, standing, or its two halves leaning apart once split (red-hot where it split).
/// The floor's ways at `at` that look, on screen, straight across (to the right) and straight back.
fn screen_axes(cam: &Cam, at: W2) -> (W2, W2) {
    let a = vfx::at(cam, at[0], at[1], 0.0);
    let bx = vfx::at(cam, at[0] + 0.1, at[1], 0.0);
    let bz = vfx::at(cam, at[0], at[1] + 0.1, 0.0);
    let (da, db) = ((bx.s.0 - a.s.0, bx.s.1 - a.s.1), (bz.s.0 - a.s.0, bz.s.1 - a.s.1));
    let mut u = [db.1, -da.1];
    let n = len(u).max(1e-9);
    u = [u[0] / n, u[1] / n];
    if u[0] * da.0 + u[1] * db.0 < 0.0 {
        u = [-u[0], -u[1]];
    }
    let mut v = [-u[1], u[0]];
    if v[0] * da.1 + v[1] * db.1 > 0.0 {
        v = [-v[0], -v[1]];
    }
    (u, v)
}

/// The anvil, turned to show the camera its side (the horn to the left), as an anvil is known by its outline.
fn anvil(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, o: &One, pl: &Sc, t: f64, a: f64) {
    let h_fall = o.height(t);
    let (side, back) = screen_axes(cam, o.at);
    let part = o.t_split.map_or(0.0, |ts| smooth((t - ts) / PART));
    let heat = o.t_split.map_or(0.0, |ts| {
        let age = t - ts;
        if age < 0.0 {
            0.0
        } else {
            1.0 - 0.6 * ramp((age - 0.3) / 1.2)
        }
    });
    // a solid's faces, each with its depth: (z, points on screen, colour, whether it is the split face)
    let mut faces: Vec<(f64, Vec<P2>, V3, bool)> = Vec::new();
    // which winding faces the camera: the top of the face always does
    let world = |q: [f64; 3], sgn: f64| -> [f64; 3] {
        // the halves lean out over their outer foot and slide apart
        let (lean, slide) = (0.2 * part, 0.16 * part);
        let (mut x, mut h) = (q[0], q[2]);
        if sgn != 0.0 {
            let xp = sgn * 0.55;
            let dx = x - xp;
            let (cs, sn) = (dmath::cos(lean), dmath::sin(lean));
            x = xp + dx * cs + sgn * h * sn;
            h = h * cs - sgn * dx * sn;
            x += sgn * slide;
        }
        let p = add(add(o.at, side, x * SIZE), back, q[1] * SIZE);
        [p[0], p[1], h * SIZE + h_fall]
    };
    let split = o.t_split.is_some_and(|ts| t >= ts);
    let halves: &[f64] = if split { &[-1.0, 1.0] } else { &[0.0] };
    let mut sign_front = 0.0;
    for &sgn in halves {
        for (i, piece) in PIECES.iter().enumerate() {
            let mut cs = corners(i);
            if sgn != 0.0 {
                // keep the half on this side of the split
                let (x0, x1) = (piece.0, piece.1);
                if (sgn < 0.0 && x0 >= 0.0) || (sgn > 0.0 && x1 <= 0.0) {
                    continue;
                }
                for c in &mut cs {
                    if sgn < 0.0 {
                        c[0] = c[0].min(0.0);
                    } else {
                        c[0] = c[0].max(0.0);
                    }
                }
            }
            let ws: Vec<[f64; 3]> = cs.iter().map(|&q| world(q, sgn)).collect();
            let ats: Vec<vfx::At> = ws.iter().map(|w| vfx::at(cam, w[0], w[1], w[2])).collect();
            if ats.iter().any(|q| q.ppu <= 0.0) {
                continue;
            }
            for (fi, fc) in FACES.iter().enumerate() {
                let pts: Vec<P2> = fc.iter().map(|&n| ats[n].s).collect();
                let area: f64 = (0..4)
                    .map(|j| {
                        let (p, q) = (pts[j], pts[(j + 1) % 4]);
                        p.0 * q.1 - q.0 * p.1
                    })
                    .sum();
                if fi == 1 && i == 3 && sign_front == 0.0 {
                    sign_front = area.signum();
                }
                let z = fc.iter().map(|&n| ats[n].z).sum::<f64>() / 4.0;
                // the face's normal on the floor, from its corners: which way it looks
                let cen: [f64; 3] = fc.iter().map(|&n| ws[n]).fold([0.0; 3], |s, w| {
                    [s[0] + w[0] / 4.0, s[1] + w[1] / 4.0, s[2] + w[2] / 4.0]
                });
                let mid = ws.iter().fold([0.0; 3], |s, w| {
                    [s[0] + w[0] / 8.0, s[1] + w[1] / 8.0, s[2] + w[2] / 8.0]
                });
                let n = [cen[0] - mid[0], cen[1] - mid[1], cen[2] - mid[2]];
                let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-9);
                // light from above and a little from the left and front
                let lit = (n[2] * 0.8 - n[0] * 0.35 + n[1] * 0.3) / nl;
                let is_split = sgn != 0.0 && {
                    let xs: Vec<f64> = fc.iter().map(|&n| cs[n][0]).collect();
                    xs.iter().all(|x| x.abs() < 1e-9)
                };
                let polished = fi == 1 && (i == 3 || i == 4);
                let col = if polished {
                    pl.top
                } else if is_split {
                    let k = heat;
                    [
                        pl.shade[0] + (pl.hot[0] - pl.shade[0]) * k,
                        pl.shade[1] + (pl.hot[1] - pl.shade[1]) * k,
                        pl.shade[2] + (pl.hot[2] - pl.shade[2]) * k,
                    ]
                } else {
                    let s = ramp(0.5 + 0.6 * lit);
                    [
                        pl.shade[0] + (pl.body[0] - pl.shade[0]) * s,
                        pl.shade[1] + (pl.body[1] - pl.shade[1]) * s,
                        pl.shade[2] + (pl.body[2] - pl.shade[2]) * s,
                    ]
                };
                faces.push((z, pts, col, is_split));
            }
        }
    }
    if sign_front == 0.0 {
        sign_front = 1.0;
    }
    // far faces first, then nearer ones over them; only those that face the camera
    faces.retain(|(_, pts, _, _)| {
        let area: f64 = (0..pts.len())
            .map(|j| {
                let (p, q) = (pts[j], pts[(j + 1) % pts.len()]);
                p.0 * q.1 - q.0 * p.1
            })
            .sum();
        area * sign_front > 0.0
    });
    faces.sort_by(|x, y| y.0.total_cmp(&x.0));
    let zc = vfx::at(cam, o.at[0], o.at[1], 0.5 * SIZE + h_fall).z;
    let ppu = vfx::at(cam, o.at[0], o.at[1], 0.5 * SIZE).ppu;
    let ink_w = (0.035 * ppu).max(1.5);
    for (z, pts, col, is_split) in &faces {
        // all its faces share one depth with the balls: the anvil stands where its middle is
        let zz = zc.min(*z) - 0.05;
        vfx::poly(arr, depth, pts, zz, *col, a);
        vfx::outline(arr, depth, pts, zz - 0.001, ink_w, pl.ink, a);
        if *is_split && heat > 0.0 {
            let c = pts.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0 / 4.0, s.1 + p.1 / 4.0));
            glow(arr, depth, c, 0.5 * ppu, zz - 0.002, pl.glow, 0.5 * heat * a);
        }
    }
    // its lit top edge (the face's near rim) and, once split, the seam glowing white-hot
    let top = |x: f64, y: f64, sgn: f64| {
        let w = world([x, y, 0.84], sgn);
        vfx::at(cam, w[0], w[1], w[2]).s
    };
    for &sgn in halves {
        let (x0, x1) = match sgn {
            s if s < 0.0 => (-0.42, 0.0),
            s if s > 0.0 => (0.0, 0.66),
            _ => (-0.42, 0.66),
        };
        let (a0, b0) = (top(x0, -0.27, sgn), top(x1, -0.27, sgn));
        let (a1, b1) = (top(x0, 0.27, sgn), top(x1, 0.27, sgn));
        // the near rim is the one lower on screen
        let (p, q) = if a0.1 + b0.1 > a1.1 + b1.1 { (a0, b0) } else { (a1, b1) };
        vfx::seg(arr, depth, p, q, zc - 0.06, 1.0, pl.edge, 0.85 * a);
    }
}

/// A puff of dust and a ring of sparks round the anvil's foot as it lands (`x` 0 to 1).
fn dust(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, o: &One, pl: &Sc, x: f64) {
    let seed = (o.t_drop * 1000.0) as u64 + 5;
    for i in 0..16u64 {
        let a = dmath::TAU * (i as f64 + vfx::rnd(seed, i)) / 16.0;
        let r = 0.6 * SIZE + 0.9 * bf_picture::bold::ease_out(x) * (0.7 + 0.5 * vfx::rnd(seed, i + 20));
        let p = add(o.at, dirw(a), r);
        let h = 0.05 + 0.35 * x * (1.0 - x) * 4.0 * vfx::rnd(seed, i + 40);
        let c = vfx::at(cam, p[0], p[1], h);
        let col = if i % 3 == 0 { pl.fire[1] } else { pl.edge };
        vfx::dot(arr, depth, c.s, c.z - 0.1, col, 0.8 * (1.0 - x));
        vfx::dot(arr, depth, (c.s.0 + 1.0, c.s.1), c.z - 0.1, col, 0.5 * (1.0 - x));
    }
}

/// The blow, `age` seconds after it: a flash on the anvil's face, a fountain of sparks, a white-hot seam.
fn blow(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, o: &One, pl: &Sc, age: f64) {
    let c = vfx::at(cam, o.at[0], o.at[1], 0.86 * SIZE);
    if age < FLASH {
        let k = 1.0 - age / FLASH;
        star(arr, depth, c.s, 30.0 * k + 6.0, c.z - 0.6, WHITE, k);
        glow(arr, depth, c.s, 1.2 * c.ppu, c.z - 0.6, pl.glow, 0.8 * k);
        // the seam, across the face along the way
        let (a, b) = (add(o.at, o.way, -0.3 * SIZE), add(o.at, o.way, 0.3 * SIZE));
        let (sa, sb) = (
            vfx::at(cam, a[0], a[1], 0.86 * SIZE),
            vfx::at(cam, b[0], b[1], 0.86 * SIZE),
        );
        beam(arr, depth, sa.s, sb.s, c.z - 0.6, 3.0, pl.fire[2], 1.2 * k);
    }
    let seed = (o.t_drop * 1000.0) as u64 + 11;
    for i in 0..26u64 {
        let a = dmath::TAU * vfx::rnd(seed, i);
        let sp = 1.2 + 2.4 * vfx::rnd(seed, i + 30);
        let vy = 2.0 + 3.0 * vfx::rnd(seed, i + 60);
        let pos = |s: f64| {
            let p = add(o.at, dirw(a), sp * s);
            vfx::at(cam, p[0], p[1], (0.86 * SIZE + vy * s - 6.0 * s * s).max(0.02))
        };
        let (p0, p1) = (pos((age - 0.04).max(0.0)), pos(age));
        let k = 1.0 - age / 0.45;
        vfx::streak(arr, depth, p0.s, p1.s, p1.z - 0.3, pl.fire[(i % 3) as usize], 1.4 * k);
    }
}

/// The cracks' fire: a bright line down each crack as far as it has run, its tip blazing, cooling after its burst.
fn cracks(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, o: &One, pl: &Sc, t: f64) {
    let run = o.run(t);
    let tip = run * N as f64;
    for cr in &o.cracks {
        let age_b = cr.t_burst.map_or(-1.0, |tb| t - tb);
        let cool = if age_b > 0.0 { 1.0 - ramp(age_b / COOL) } else { 1.0 };
        if cool <= 0.0 {
            continue;
        }
        let flare = if (0.0..0.2).contains(&age_b) { 1.4 } else { 1.0 };
        let line = |a: W2, b: W2, w: f64| {
            let (sa, sb) = (vfx::at(cam, a[0], a[1], 0.02), vfx::at(cam, b[0], b[1], 0.02));
            (sa, sb, w)
        };
        let mut parts: Vec<(vfx::At, vfx::At, f64)> = Vec::new();
        for j in 0..N {
            if (j as f64) >= tip {
                break;
            }
            let f = (tip - j as f64).min(1.0);
            let b = add(cr.pts[j], sub(cr.pts[j + 1], cr.pts[j]), f);
            // wider near the anvil, thinner out to the end
            parts.push(line(cr.pts[j], b, 1.0 - 0.4 * j as f64 / N as f64));
        }
        for &(j, end) in &cr.forks {
            let f = ramp(tip - j as f64 - 0.5);
            if f > 0.0 {
                parts.push(line(cr.pts[j], add(cr.pts[j], sub(end, cr.pts[j]), f), 0.5));
            }
        }
        for (sa, sb, w) in &parts {
            // just above the floor, behind whatever stands on it: the crevice's dark lips, the glow of the fire
            // down in it, its bright line
            let z = sa.z.max(sb.z) - 0.15;
            let ppu = sa.ppu;
            let gone = if age_b > 0.0 {
                1.0 - ramp((age_b - CHAR) / 0.6)
            } else {
                1.0
            };
            vfx::seg(
                arr,
                depth,
                sa.s,
                sb.s,
                z,
                (0.12 * ppu * w).max(2.5),
                pl.crev,
                0.8 * gone,
            );
            beam(
                arr,
                depth,
                sa.s,
                sb.s,
                z - 0.005,
                (0.22 * ppu * w).max(3.0),
                pl.fire[0],
                0.55 * cool * flare,
            );
            beam(
                arr,
                depth,
                sa.s,
                sb.s,
                z - 0.01,
                (0.07 * ppu * w).max(1.5),
                pl.fire[1],
                0.9 * cool * flare,
            );
            if flare > 1.0 || *w > 0.8 {
                vfx::seg(arr, depth, sa.s, sb.s, z - 0.012, 1.0, pl.fire[2], 0.6 * cool);
            }
        }
        // the tip, racing on: a blaze and a few sparks
        if run < 1.0 && tip > 0.0 {
            let j = (tip.floor() as usize).min(N - 1);
            let p = add(cr.pts[j], sub(cr.pts[j + 1], cr.pts[j]), tip - j as f64);
            let c = vfx::at(cam, p[0], p[1], 0.1);
            glow(arr, depth, c.s, 0.45 * c.ppu, c.z - 0.1, pl.fire[2], 0.9);
            let seed = (t * 30.0) as u64;
            for e in 0..5u64 {
                let q = vfx::at(
                    cam,
                    p[0] + (vfx::rnd(seed, e) - 0.5) * 0.4,
                    p[1] + (vfx::rnd(seed, e + 9) - 0.5) * 0.4,
                    0.1 + 0.5 * vfx::rnd(seed, e + 19),
                );
                vfx::pix(arr, depth, q.s, q.z - 0.1, pl.fire[(e % 3) as usize], 0.9);
            }
        }
    }
}

/// A burst where a crack ends (`x` 0 to 1 of its time): a flash, a geyser of fire, broken floor flung up, sparks;
/// black iron's smoke, ice's shards. `big` scales it.
fn burst(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, at: W2, x: f64, pl: &Sc, theme: usize, t0: f64, big: f64) {
    let base = vfx::at(cam, at[0], at[1], 0.3);
    let age = x * BURST;
    let k = 1.0 - x;
    if age < 0.16 {
        let q = 1.0 - age / 0.16;
        star(arr, depth, base.s, (34.0 * q + 6.0) * big, base.z - 0.8, WHITE, q);
    }
    // the geyser: discs of fire stacked up a column that shoots up and fades
    let rise = bf_picture::bold::ease_out(x / 0.3);
    let top = 2.4 * big * rise;
    for j in 0..8 {
        let s = j as f64 / 7.0;
        let h = 0.1 + top * s;
        let c = vfx::at(cam, at[0], at[1], h);
        let r = (0.62 - 0.4 * s) * big * c.ppu * (1.0 + 0.4 * x);
        let col = if s < 0.25 {
            pl.fire[2]
        } else if s < 0.6 {
            pl.fire[1]
        } else {
            pl.fire[0]
        };
        glow(
            arr,
            depth,
            c.s,
            r,
            c.z - 0.5,
            col,
            0.85 * dmath::pow(k, 1.3) * (1.0 - 0.4 * s),
        );
    }
    glow(arr, depth, base.s, 1.4 * big * base.ppu, base.z - 0.5, pl.glow, 0.6 * k);
    // tongues of flame licking up round the column
    let seed_t = (t0 * 1000.0) as u64 + 77;
    for i in 0..6u64 {
        let a = dmath::TAU * (i as f64 + vfx::rnd(seed_t, i)) / 6.0;
        let foot = add(at, dirw(a), 0.3 * big);
        let tall = top * (0.45 + 0.45 * vfx::rnd(seed_t, i + 10)) * (1.0 - 0.5 * x);
        let lean = add(foot, dirw(a), 0.25 * big * x);
        let n = 5;
        for j in 0..n {
            let (s0, s1) = (j as f64 / n as f64, (j + 1) as f64 / n as f64);
            let wob = |s: f64| 0.08 * big * dmath::sin(9.0 * s + 14.0 * age + i as f64);
            let q0 = add(add(foot, sub(lean, foot), s0), dirw(a + PI / 2.0), wob(s0));
            let q1 = add(add(foot, sub(lean, foot), s1), dirw(a + PI / 2.0), wob(s1));
            let (c0, c1) = (
                vfx::at(cam, q0[0], q0[1], 0.1 + tall * s0),
                vfx::at(cam, q1[0], q1[1], 0.1 + tall * s1),
            );
            let w = (0.2 * (1.0 - s0) * big * c0.ppu).max(1.5);
            let col = if s0 < 0.3 {
                pl.fire[2]
            } else if s0 < 0.6 {
                pl.fire[1]
            } else {
                pl.fire[0]
            };
            beam(arr, depth, c0.s, c1.s, c0.z.min(c1.z) - 0.45, w, col, 0.9 * k);
        }
    }
    let seed = (t0 * 1000.0) as u64 + 3;
    // broken floor (or ice) flung up and falling back
    let n = (12.0 * big) as u64;
    for i in 0..n {
        let a = dmath::TAU * vfx::rnd(seed, i);
        let sp = (0.6 + 1.4 * vfx::rnd(seed, i + 30)) * big;
        let vy = (2.4 + 2.6 * vfx::rnd(seed, i + 60)) * big;
        let h = (0.05 + vy * age - 7.0 * age * age).max(0.02);
        let p = add(at, dirw(a), sp * age * 1.6);
        let c = vfx::at(cam, p[0], p[1], h);
        let sz = (0.07 + 0.06 * vfx::rnd(seed, i + 90)) * c.ppu * big;
        let rot = a + 7.0 * age;
        let pts: Vec<P2> = (0..3)
            .map(|v| {
                let q = rot + 2.1 * v as f64;
                (c.s.0 + dmath::cos(q) * sz, c.s.1 + dmath::sin(q) * sz)
            })
            .collect();
        let al = 1.0 - ramp((x - 0.75) / 0.25);
        vfx::poly(arr, depth, &pts, c.z - 0.2, pl.chunk, al);
        vfx::outline(
            arr,
            depth,
            &pts,
            c.z - 0.21,
            1.0,
            if theme == 3 { WHITE } else { pl.fire[1] },
            0.8 * al,
        );
    }
    // sparks
    let n = (22.0 * big) as u64;
    for i in 0..n {
        let a = dmath::TAU * vfx::rnd(seed, i + 200);
        let sp = (1.5 + 3.0 * vfx::rnd(seed, i + 240)) * big;
        let vy = 2.0 + 4.0 * vfx::rnd(seed, i + 280);
        let pos = |s: f64| {
            vfx::at(
                cam,
                at[0] + dmath::cos(a) * sp * s,
                at[1] + dmath::sin(a) * sp * s,
                (0.2 + vy * s - 5.0 * s * s).max(0.02),
            )
        };
        let (p0, p1) = (pos((age - 0.05).max(0.0)), pos(age));
        vfx::streak(arr, depth, p0.s, p1.s, p1.z - 0.3, pl.fire[(i % 3) as usize], 1.3 * k);
    }
    if theme == 1 && x > 0.2 {
        // black iron: black smoke rolling up after the fire
        for i in 0..6u64 {
            let s = (x - 0.2) / 0.8;
            let h = 0.4 + 1.8 * s * big + 0.3 * vfx::rnd(seed, i + 300);
            let p = add(
                at,
                dirw(dmath::TAU * vfx::rnd(seed, i + 310)),
                0.3 * vfx::rnd(seed, i + 320),
            );
            let c = vfx::at(cam, p[0], p[1], h);
            let r = (0.25 + 0.35 * s) * big * c.ppu;
            let pts: Vec<P2> = (0..10)
                .map(|v| {
                    let q = PI * 2.0 * v as f64 / 10.0;
                    (c.s.0 + dmath::cos(q) * r, c.s.1 + dmath::sin(q) * r * 0.8)
                })
                .collect();
            vfx::poly(arr, depth, &pts, c.z - 0.3, [28.0, 22.0, 24.0], 0.55 * (1.0 - s));
        }
    }
}
