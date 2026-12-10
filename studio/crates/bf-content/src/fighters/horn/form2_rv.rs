//! TRY-OUTS (never merged as they are): six pixel-art / low-poly looks for the flamethrower, picked with the
//! environment switch `BF_HORN_FL=RV1` .. `RV6` when a fight is drawn. Unset, the flamethrower looks as merged.
//! Looks only: the fight, its events and its sound do not change.
//!
//! Shared by all six: a low-poly brass bell (flat-shaded facets, a throat that heats in steps), a recoil and a
//! star when it lights, a smoke ring when it shuts off, a blue pilot light while it breathes, light on the floor
//! in hard steps (no white wash, no lens bloom, no dark scorch), and flames above the enemy's ring while it burns.
//!
//! - RV1 Cel fire: one flame cut into four flat colours with a dark outline, tongues stretched along the stream,
//!   animated at 12 frames a second.
//! - RV2 Low-poly shards: the fire as flat-shaded triangular shards round a faceted core cone.
//! - RV3 Voxel: the fire as little shaded cubes that cool from white to red and leave grey cubes of smoke.
//! - RV4 Ribbon jet: one clean tapered jet with tongues that run down its edge and a forked tip.
//! - RV5 Rolling fireballs: a chain of shaded fireballs that roll, grow and pop.
//! - RV6 Coiled flame: two strands of fire wound round each other like the horn's tubing, a hot core between.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop, clippy::type_complexity)]

use std::sync::OnceLock;

use bf_core::dmath::{self, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{self, H, W};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::vfx::{self, At, Field, P2, dirw, rnd};
use super::{Jet, PUFF_DRAG, PUFF_LIFE, PUFF_SPEED, Puff, W2, add, perp, ss};

/// Which look: 0 the merged one, 1 to 6 the try-outs.
pub(super) fn style() -> u8 {
    static S: OnceLock<u8> = OnceLock::new();
    *S.get_or_init(|| {
        std::env::var("BF_HORN_FL")
            .ok()
            .and_then(|v| v.trim().trim_start_matches("RV").parse::<u8>().ok())
            .filter(|n| (1..=6).contains(n))
            .unwrap_or(0)
    })
}

// ---- the palette: few colours, hard steps
const P_OUT: V3 = [70.0, 14.0, 22.0];
const P_DRED: V3 = [150.0, 30.0, 26.0];
const P_RED: V3 = [226.0, 66.0, 24.0];
const P_ORA: V3 = [255.0, 142.0, 28.0];
const P_YEL: V3 = [255.0, 214.0, 60.0];
const P_WHITE: V3 = [255.0, 248.0, 206.0];
/// From cold to hot: outline, deep red, red, orange, yellow, white.
const LADDER: [V3; 6] = [P_OUT, P_DRED, P_RED, P_ORA, P_YEL, P_WHITE];
const S_HI: V3 = [214.0, 200.0, 216.0];
const S_LT: V3 = [176.0, 160.0, 184.0];
const S_MD: V3 = [134.0, 116.0, 146.0];
const BLUE_HI: V3 = [220.0, 240.0, 255.0];
const BLUE: V3 = [80.0, 150.0, 255.0];
const BLUE_DK: V3 = [44.0, 70.0, 200.0];

const BR_HI: V3 = [255.0, 230.0, 150.0];
const BR: V3 = [228.0, 178.0, 80.0];
const BR_MD: V3 = [184.0, 128.0, 52.0];
const BR_DK: V3 = [118.0, 74.0, 34.0];
const INK: V3 = [30.0, 18.0, 24.0];

fn fract(x: f64) -> f64 {
    x - x.floor()
}

fn bayer(x: usize, y: usize) -> f64 {
    config::bayer_full().px(x, y)[0]
}

/// The look's own clock: 12 steps a second, so shapes change like hand-drawn frames.
fn tq(t: f64) -> f64 {
    (t * 12.0).floor() / 12.0
}

/// A light that comes from the top left of the screen, in the ring's frame (x, z on the floor, y up).
fn light_dir() -> [f64; 3] {
    let l: [f64; 3] = [-0.5, 0.07, 0.8];
    let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
    [l[0] / n, l[1] / n, l[2] / n]
}

/// A ring-frame point at height `y` on the screen.
fn at3(cam: &Cam, q: [f64; 3]) -> At {
    vfx::at(cam, q[0], q[1], q[2])
}

// ------------------------------------------------------------------------------------------------------------
// A layer: pixels drawn with their own depth, then put on the frame at once, with an outline round them all.

struct Layer {
    col: Vec<V3>,
    z: Vec<f64>,
    on: Vec<bool>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

impl Layer {
    fn new() -> Layer {
        Layer {
            col: vec![[0.0; 3]; W * H],
            z: vec![f64::MAX; W * H],
            on: vec![false; W * H],
            x0: W,
            y0: H,
            x1: 0,
            y1: 0,
        }
    }

    fn put(&mut self, x: i64, y: i64, z: f64, c: V3) {
        if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
            return;
        }
        let (xu, yu) = (x as usize, y as usize);
        let i = yu * W + xu;
        if z <= self.z[i] {
            self.z[i] = z;
            self.col[i] = c;
            self.on[i] = true;
            self.x0 = self.x0.min(xu);
            self.y0 = self.y0.min(yu);
            self.x1 = self.x1.max(xu + 1);
            self.y1 = self.y1.max(yu + 1);
        }
    }

    fn poly(&mut self, pts: &[P2], z: f64, c: V3) {
        if pts.len() < 3 || pts.iter().any(|p| !p.0.is_finite() || !p.1.is_finite()) {
            return;
        }
        let ya = pts.iter().map(|p| p.1).fold(f64::MAX, f64::min).floor().max(0.0) as i64;
        let yb = (pts.iter().map(|p| p.1).fold(f64::MIN, f64::max).ceil() as i64).min(H as i64 - 1);
        for y in ya..=yb {
            let yc = y as f64 + 0.5;
            let mut xs: Vec<f64> = Vec::new();
            for j in 0..pts.len() {
                let (p, q) = (pts[j], pts[(j + 1) % pts.len()]);
                if (p.1 <= yc) != (q.1 <= yc) {
                    xs.push(p.0 + (q.0 - p.0) * (yc - p.1) / (q.1 - p.1));
                }
            }
            xs.sort_by(f64::total_cmp);
            for w in xs.chunks(2) {
                if w.len() == 2 {
                    let xa = (w[0] - 0.5).ceil().max(0.0) as i64;
                    let xb = ((w[1] - 0.5).floor() as i64).min(W as i64 - 1);
                    for x in xa..=xb {
                        self.put(x, y, z, c);
                    }
                }
            }
        }
    }

    /// A filled square `n` pixels wide round `c`.
    fn square(&mut self, c: P2, n: i64, z: f64, col: V3) {
        let (x0, y0) = (
            (c.0 - n as f64 / 2.0).round() as i64,
            (c.1 - n as f64 / 2.0).round() as i64,
        );
        for dy in 0..n {
            for dx in 0..n {
                self.put(x0 + dx, y0 + dy, z, col);
            }
        }
    }

    fn is_on(&self, x: i64, y: i64) -> Option<f64> {
        if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
            return None;
        }
        let i = y as usize * W + x as usize;
        if self.on[i] { Some(self.z[i]) } else { None }
    }

    /// Onto the frame, behind what stands in front; `outline`: a one-pixel line round everything drawn.
    fn blit(&self, arr: &mut Img<f32>, depth: &Img<f32>, outline: Option<V3>) {
        if self.x1 <= self.x0 {
            return;
        }
        for y in self.y0..self.y1 {
            for x in self.x0..self.x1 {
                let i = y * W + x;
                if self.on[i] && vfx::shows(depth, x, y, self.z[i]) {
                    arr.data[i * 3..i * 3 + 3].copy_from_slice(&self.col[i].map(|c| c as f32));
                }
            }
        }
        if let Some(oc) = outline {
            let xa = self.x0.saturating_sub(1);
            let ya = self.y0.saturating_sub(1);
            let xb = (self.x1 + 1).min(W);
            let yb = (self.y1 + 1).min(H);
            for y in ya..yb {
                for x in xa..xb {
                    let i = y * W + x;
                    if self.on[i] {
                        continue;
                    }
                    let (xi, yi) = (x as i64, y as i64);
                    let mut zn = f64::MAX;
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        if let Some(z) = self.is_on(xi + dx, yi + dy) {
                            zn = zn.min(z);
                        }
                    }
                    if zn < f64::MAX && vfx::shows(depth, x, y, zn) {
                        arr.data[i * 3..i * 3 + 3].copy_from_slice(&oc.map(|c| c as f32));
                    }
                }
            }
        }
    }

    /// Writes what was drawn into the depth, so later fire hides behind it.
    fn stamp(&self, depth: &mut Img<f32>) {
        for y in self.y0..self.y1 {
            for x in self.x0..self.x1 {
                let i = y * W + x;
                if self.on[i] && self.z[i] < f64::from(depth.data[i]) {
                    depth.data[i] = self.z[i] as f32;
                }
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------------------
// The bell: a low-poly brass flare.

/// The bell's points: `n` rings round its axis from the pipe to the mouth. Returns the rings (ring frame) and the
/// mouth's centre.
fn bell_rings(o: W2, th: f64, y: f64, kick: f64, big: f64) -> (Vec<Vec<[f64; 3]>>, [f64; 3], [f64; 3]) {
    let u = dirw(th);
    let pp = perp(u);
    let ss_ = [0.0, 0.42, 0.66, 0.82, 0.93, 1.0];
    let len = 0.58 * big;
    let prof = |s: f64| (0.072 + 0.29 * s * s * s * s) * big;
    let seg = 8;
    let mut rings = Vec::new();
    for &s in &ss_ {
        let c = add(o, u, R * 0.8 - kick + len * s);
        let r = prof(s);
        let ring: Vec<[f64; 3]> = (0..seg)
            .map(|j| {
                let a = j as f64 / seg as f64 * TAU + TAU / 16.0;
                let (ca, sa) = (dmath::cos(a), dmath::sin(a));
                [c[0] + pp[0] * ca * r, c[1] + pp[1] * ca * r, y + sa * r]
            })
            .collect();
        rings.push(ring);
    }
    let cm = add(o, u, R * 0.8 - kick + len);
    let cb = add(o, u, R * 0.8 - kick);
    (rings, [cm[0], cm[1], y], [cb[0], cb[1], y])
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm3(a: [f64; 3]) -> [f64; 3] {
    let n = dot3(a, a).sqrt().max(1e-12);
    [a[0] / n, a[1] / n, a[2] / n]
}

/// A facet's ring-frame normal (`(x, z, y)` order as the points), turned to face away from `centre`.
fn facet_normal(pts: &[[f64; 3]], centre: [f64; 3]) -> [f64; 3] {
    let n = norm3(cross(sub3(pts[1], pts[0]), sub3(pts[2], pts[0])));
    let mid = pts
        .iter()
        .fold([0.0; 3], |m, p| [m[0] + p[0], m[1] + p[1], m[2] + p[2]]);
    let mid = mid.map(|c| c / pts.len() as f64);
    if dot3(n, sub3(mid, centre)) < 0.0 {
        n.map(|c| -c)
    } else {
        n
    }
}

/// How lit a facet is: its normal against the light, with the ring frame's (x, z, y) order.
fn lit(n: [f64; 3]) -> f64 {
    let l = light_dir();
    // the light is given as (x, z, y)
    n[0] * l[0] + n[1] * l[1] + n[2] * l[2]
}

fn brass_tone(b: f64) -> V3 {
    if b > 0.62 {
        BR_HI
    } else if b > 0.22 {
        BR
    } else if b > -0.2 {
        BR_MD
    } else {
        BR_DK
    }
}

fn throat(hot: f64) -> V3 {
    if hot > 0.85 {
        P_WHITE
    } else if hot > 0.6 {
        P_YEL
    } else if hot > 0.38 {
        P_ORA
    } else if hot > 0.18 {
        P_RED
    } else {
        [58.0, 30.0, 28.0]
    }
}

/// Draws the bell into `lay`; returns the mouth on the screen.
fn bell(lay: &mut Layer, cam: &Cam, o: W2, th: f64, y: f64, hot: f64, kick: f64, big: f64) -> At {
    let (rings, cm, cb) = bell_rings(o, th, y, kick, big);
    let n = rings[0].len();
    let mouth = at3(cam, cm);
    let base = at3(cam, cb);
    let mut quads: Vec<(f64, Vec<P2>, V3)> = Vec::new();
    for i in 0..rings.len() - 1 {
        let s_hi = i as f64 / (rings.len() - 2) as f64;
        for j in 0..n {
            let q = [
                rings[i][j],
                rings[i][(j + 1) % n],
                rings[i + 1][(j + 1) % n],
                rings[i + 1][j],
            ];
            // the axis point level with this band
            let fa = (i as f64 + 0.5) / (rings.len() - 1) as f64;
            let axis_c = [cb[0] + (cm[0] - cb[0]) * fa, cb[1] + (cm[1] - cb[1]) * fa, y];
            let nrm = facet_normal(&q, axis_c);
            let mut col = brass_tone(lit(nrm));
            // the end of the flare heats with the fire, in steps
            if s_hi > 0.6 && hot > 0.5 {
                let k = if hot > 0.85 { 0.45 } else { 0.25 };
                col = [0, 1, 2].map(|c| col[c] + (P_ORA[c] - col[c]) * k);
            }
            let scr: Vec<At> = q.iter().map(|p| at3(cam, *p)).collect();
            let z = scr.iter().map(|a| a.z).sum::<f64>() / 4.0;
            quads.push((z, scr.iter().map(|a| a.s).collect(), col));
        }
    }
    quads.sort_by(|a, b| b.0.total_cmp(&a.0));
    let open = mouth.z < base.z - 0.02;
    let zf = mouth.z.min(base.z) - 0.03;
    for (z, pts, col) in &quads {
        lay.poly(pts, *z, *col);
    }
    if open {
        // the inside of the flare, and the throat that heats
        let rim: Vec<P2> = rings[rings.len() - 1].iter().map(|p| at3(cam, *p).s).collect();
        lay.poly(&rim, zf - 0.01, BR_DK);
        let inner: Vec<P2> = rim
            .iter()
            .map(|p| {
                (
                    mouth.s.0 + (p.0 - mouth.s.0) * 0.78,
                    mouth.s.1 + (p.1 - mouth.s.1) * 0.78,
                )
            })
            .collect();
        lay.poly(&inner, zf - 0.015, BR_MD);
        let th_: Vec<P2> = rim
            .iter()
            .map(|p| {
                (
                    mouth.s.0 + (p.0 - mouth.s.0) * 0.46,
                    mouth.s.1 + (p.1 - mouth.s.1) * 0.46,
                )
            })
            .collect();
        lay.poly(&th_, zf - 0.02, throat(hot));
        // the rim catches the light
        for j in 0..rim.len() {
            let (a, b) = (rim[j], rim[(j + 1) % rim.len()]);
            let steps = (dmath::hypot(b.0 - a.0, b.1 - a.1) * 1.5).ceil().max(1.0) as usize;
            for s in 0..=steps {
                let f = s as f64 / steps as f64;
                let p = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                let top = p.1 < mouth.s.1;
                lay.put(
                    p.0.floor() as i64,
                    p.1.floor() as i64,
                    zf - 0.025,
                    if top { BR_HI } else { BR },
                );
            }
        }
    } else if hot > 0.18 {
        // seen from behind: the hot lip shows as a rim of light round the edge
        let rim: Vec<P2> = rings[rings.len() - 1].iter().map(|p| at3(cam, *p).s).collect();
        for p in rim {
            lay.put(
                p.0.floor() as i64,
                p.1.floor() as i64,
                mouth.z - 0.04,
                throat(hot * 0.8),
            );
        }
    }
    mouth
}

// ------------------------------------------------------------------------------------------------------------
// The jet's spine: where each moment's fire is now, as one line from the bell out.

#[derive(Clone, Copy)]
struct Sp {
    /// On the screen, half its width in pixels, its depth.
    s: P2,
    w: f64,
    z: f64,
    /// How hot.
    heat: f64,
    /// Pixels from the head of its burst.
    u: f64,
}

fn spine_pt(j: &Jet, t: f64) -> Option<(W2, f64, f64, f64)> {
    let age = t - j.t;
    let life = PUFF_LIFE * 1.05;
    if age < 0.0 || age > life {
        return None;
    }
    let u = dirw(j.th);
    let spd = PUFF_SPEED * j.rk;
    let reach = |a: f64| spd * (1.0 - dmath::exp(-PUFF_DRAG * a)) / PUFF_DRAG;
    let s = age / life;
    let snake = (vfx::noise3(j.t * 5.5, 0.0, 0.0) - 0.5) * 0.9 * j.wide * s * s;
    let d = R + 0.04 + reach(age);
    let mut q = add(add(add(j.o, u, d), perp(u), snake), j.v, 0.35 * age);
    let lim = A - 0.06;
    let mut up = 0.0;
    for c in &mut q {
        if c.abs() > lim {
            up += (c.abs() - lim) * 0.8;
            *c = lim * c.signum();
        }
    }
    let y = 0.6 + 1.3 * age * age * 0.6 + up * 0.5;
    let rad = (0.08 + 0.78 * age) * j.wide;
    Some((q, y, rad, dmath::pow(1.0 - s, 1.1)))
}

/// The bursts now in the air, each from the bell out (newest first).
fn spines(js: &[Jet], t: f64, cam: &Cam, max_age: f64) -> Vec<Vec<Sp>> {
    let mut on: Vec<&Jet> = js.iter().filter(|j| j.on).collect();
    on.sort_by(|a, b| b.t.total_cmp(&a.t));
    let mut out: Vec<Vec<Sp>> = Vec::new();
    let mut cur: Vec<Sp> = Vec::new();
    let mut last_t = f64::MAX;
    for j in on {
        if last_t - j.t > 0.06 && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        last_t = j.t;
        if t - j.t > max_age {
            continue;
        }
        if let Some((q, y, rad, heat)) = spine_pt(j, t) {
            let a = vfx::at(cam, q[0], q[1], y);
            let u = cur
                .last()
                .map_or(0.0, |p: &Sp| p.u + dmath::hypot(a.s.0 - p.s.0, a.s.1 - p.s.1));
            cur.push(Sp {
                s: a.s,
                w: (rad * 1.22 * a.ppu).max(4.0),
                z: a.z,
                heat,
                u,
            });
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out.retain(|b| b.len() >= 2);
    out
}

/// What a pixel of a ribbon knows: how far along (pixels from the head), across (-1 to 1 at the edge, signed),
/// half the width there (pixels), how hot, how deep.
#[derive(Clone, Copy)]
struct Rib {
    u: f64,
    v: f64,
    w: f64,
    heat: f64,
    z: f64,
    /// The length of the whole burst in pixels.
    len: f64,
}

/// Fills a ribbon along `sp` pixel by pixel: `f` says each pixel's colour.
fn ribbon(lay: &mut Layer, sp: &[Sp], reach: f64, f: &dyn Fn(&Rib) -> Option<V3>) {
    if sp.len() < 2 {
        return;
    }
    let len = sp.last().map_or(1.0, |p| p.u).max(1.0);
    let xa = sp
        .iter()
        .map(|p| p.s.0 - p.w * reach)
        .fold(f64::MAX, f64::min)
        .floor()
        .max(0.0) as i64;
    let xb = (sp.iter().map(|p| p.s.0 + p.w * reach).fold(f64::MIN, f64::max).ceil() as i64).min(W as i64 - 1);
    let ya = sp
        .iter()
        .map(|p| p.s.1 - p.w * reach)
        .fold(f64::MAX, f64::min)
        .floor()
        .max(0.0) as i64;
    let yb = (sp.iter().map(|p| p.s.1 + p.w * reach).fold(f64::MIN, f64::max).ceil() as i64).min(H as i64 - 1);
    for y in ya..=yb {
        for x in xa..=xb {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let mut best: Option<(f64, Rib)> = None;
            for k in 0..sp.len() - 1 {
                let (a, b) = (&sp[k], &sp[k + 1]);
                let (dx, dy) = (b.s.0 - a.s.0, b.s.1 - a.s.1);
                let l2 = dx * dx + dy * dy;
                let raw = if l2 < 1e-9 {
                    0.0
                } else {
                    ((px - a.s.0) * dx + (py - a.s.1) * dy) / l2
                };
                // no round cap past the tail: the jet ends where its last fire is
                if k == sp.len() - 2 && raw > 1.0 {
                    continue;
                }
                let tt = raw.clamp(0.0, 1.0);
                let (cx, cy) = (a.s.0 + dx * tt, a.s.1 + dy * tt);
                let d = dmath::hypot(px - cx, py - cy);
                let w = a.w + (b.w - a.w) * tt;
                let vn = d / w;
                if vn > reach {
                    continue;
                }
                if best.as_ref().is_none_or(|(bv, _)| vn < *bv) {
                    let side = if dx * (py - a.s.1) - dy * (px - a.s.0) >= 0.0 {
                        1.0
                    } else {
                        -1.0
                    };
                    best = Some((
                        vn,
                        Rib {
                            u: a.u + (b.u - a.u) * tt,
                            v: vn * side,
                            w,
                            heat: a.heat + (b.heat - a.heat) * tt,
                            z: a.z + (b.z - a.z) * tt,
                            len,
                        },
                    ));
                }
            }
            if let Some((_, r)) = best {
                if let Some(c) = f(&r) {
                    lay.put(x, y, r.z, c);
                }
            }
        }
    }
}

/// A colour of the ladder by heat (0 to 1), `shift` steps hotter or cooler.
fn ladder(heat: f64, shift: i64) -> V3 {
    let base = 2 + (heat.clamp(0.0, 1.0) * 3.6).floor() as i64;
    LADDER[(base + shift).clamp(0, 5) as usize]
}

// ------------------------------------------------------------------------------------------------------------
// The styles' own fire.

/// RV1: the puffs' heat as one field, cut into four flat colours.
fn cel_fire(lay: &mut Layer, fire: &[Puff], cam: &Cam, flow: P2, t: f64) {
    let mut fld = Field::new();
    for q in fire {
        let a = vfx::at(cam, q.p[0], q.p[1], q.y);
        fld.splat(a.s, q.rad * a.ppu * 1.05, q.heat, a.z);
    }
    if fld.is_empty() {
        return;
    }
    let tt = tq(t);
    let fl = dmath::hypot(flow.0, flow.1).max(1e-6);
    let (fx, fy) = (flow.0 / fl, flow.1 / fl);
    for y in fld.y0..fld.y1 {
        for x in fld.x0..fld.x1 {
            let i = y * W + x;
            let h = f64::from(fld.heat[i]);
            if h < 0.05 {
                continue;
            }
            let z = f64::from(fld.zs[i]) / h;
            let (xf, yf) = (x as f64, y as f64);
            // tongues: stretched along the stream, and licking upward
            let along = xf * fx + yf * fy;
            let across = -xf * fy + yf * fx;
            let n1 = vfx::fbm3((along - tt * 110.0) / 15.0, across / 5.5, tt * 1.3);
            let n2 = vfx::fbm3(xf / 7.0, (yf + tt * 60.0) / 7.0, tt * 2.0 + 5.0);
            let n = 0.6 * n1 + 0.4 * n2;
            let hc = h / (0.55 + 0.45 * h);
            // the noise cuts the edge into tongues and only bends the bands inside, so they stay nested
            let amp = 0.62 - 0.42 * ss(0.7, 1.4, hc);
            let n = n * n * (3.0 - 2.0 * n);
            let v = hc + (n - 0.5) * 2.0 * amp;
            let c = if v >= 1.5 {
                P_WHITE
            } else if v >= 1.12 {
                P_YEL
            } else if v >= 0.76 {
                P_ORA
            } else if v >= 0.46 {
                P_RED
            } else {
                continue;
            };
            lay.put(x as i64, y as i64, z, c);
        }
    }
}

/// RV1's smoke: pale clouds with a soft outline.
fn cel_smoke(arr: &mut Img<f32>, depth: &Img<f32>, smoke: &[Puff], cam: &Cam, t: f64) {
    let mut fld = Field::new();
    for q in smoke {
        let a = vfx::at(cam, q.p[0], q.p[1], q.y);
        fld.splat(a.s, q.rad * a.ppu * 0.8, q.heat.max(0.0) + 0.25 * (1.0 - q.s), a.z);
    }
    if fld.is_empty() {
        return;
    }
    let tt = tq(t);
    let mut lay = Layer::new();
    for y in fld.y0..fld.y1 {
        for x in fld.x0..fld.x1 {
            let i = y * W + x;
            let h = f64::from(fld.heat[i]);
            if h < 0.05 {
                continue;
            }
            let n = vfx::fbm3(x as f64 / 8.0, (y as f64 + tt * 20.0) / 8.0, tt);
            let v = h * (0.35 + n);
            let c = if v > 0.7 {
                S_HI
            } else if v > 0.5 {
                S_LT
            } else {
                continue;
            };
            lay.put(x as i64, y as i64, f64::from(fld.zs[i]) / h, c);
        }
    }
    lay.blit(arr, depth, Some(S_MD));
}

/// RV2: a flame shard, a three-sided pyramid standing on the puff, flat-shaded.
fn shard(lay: &mut Layer, cam: &Cam, c: [f64; 3], rad: f64, heat: f64, seed: u64, t: f64, smoke: bool, dir: W2) {
    let spin = (rnd(seed, 7) - 0.5) * 6.0;
    let a0 = rnd(seed, 8) * TAU + tq(t) * spin;
    let wob = (rnd(seed, 9) - 0.5) * 0.6;
    let du = dirw(dmath::atan2(dir[1], dir[0]) + wob);
    let (hgt, fwd) = if smoke {
        (1.1 * rad, 0.0)
    } else {
        (0.7 * rad, 2.3 * rad)
    };
    let tip = [c[0] + du[0] * fwd, c[1] + du[1] * fwd, c[2] + hgt];
    // the base: a triangle across the stream, turning round it
    let pp = perp(du);
    let base: Vec<[f64; 3]> = (0..3)
        .map(|k| {
            let a = a0 + k as f64 * TAU / 3.0;
            let (ca, sa) = (dmath::cos(a) * rad, dmath::sin(a) * rad);
            if smoke {
                [
                    c[0] + dmath::cos(a) * rad,
                    c[1] + dmath::sin(a) * rad,
                    c[2] - 0.35 * rad,
                ]
            } else {
                [
                    c[0] + pp[0] * ca - du[0] * 0.3 * rad,
                    c[1] + pp[1] * ca - du[1] * 0.3 * rad,
                    c[2] + sa,
                ]
            }
        })
        .collect();
    let centre = [c[0] + du[0] * fwd * 0.25, c[1] + du[1] * fwd * 0.25, c[2] + 0.1 * rad];
    for k in 0..3 {
        let f = [tip, base[k], base[(k + 1) % 3]];
        let n = facet_normal(&f, centre);
        let b = lit(n);
        let col = if smoke {
            if b > 0.4 {
                S_HI
            } else if b > 0.0 {
                S_LT
            } else {
                S_MD
            }
        } else {
            ladder(
                heat,
                if b > 0.4 {
                    1
                } else if b > -0.15 {
                    0
                } else {
                    -1
                },
            )
        };
        let sc: Vec<At> = f.iter().map(|p| at3(cam, *p)).collect();
        let z = sc.iter().map(|a| a.z).sum::<f64>() / 3.0;
        lay.poly(&sc.iter().map(|a| a.s).collect::<Vec<_>>(), z, col);
    }
}

/// RV2: the core cone out of the bell, faceted.
fn core_cone(lay: &mut Layer, cam: &Cam, m: [f64; 3], th: f64, len: f64, r0: f64) {
    let u = dirw(th);
    let pp = perp(u);
    let tip = [m[0] + u[0] * len, m[1] + u[1] * len, m[2]];
    let seg = 6;
    let ring: Vec<[f64; 3]> = (0..seg)
        .map(|j| {
            let a = j as f64 / seg as f64 * TAU;
            [
                m[0] + pp[0] * dmath::cos(a) * r0,
                m[1] + pp[1] * dmath::cos(a) * r0,
                m[2] + dmath::sin(a) * r0,
            ]
        })
        .collect();
    let mid = [m[0] + u[0] * len * 0.3, m[1] + u[1] * len * 0.3, m[2]];
    for j in 0..seg {
        let f = [ring[j], ring[(j + 1) % seg], tip];
        let n = facet_normal(&f, mid);
        let b = lit(n);
        let col = if b > 0.3 {
            P_WHITE
        } else if b > -0.2 {
            P_YEL
        } else {
            P_ORA
        };
        let sc: Vec<At> = f.iter().map(|p| at3(cam, *p)).collect();
        let z = sc.iter().map(|a| a.z).sum::<f64>() / 3.0 - 0.01;
        lay.poly(&sc.iter().map(|a| a.s).collect::<Vec<_>>(), z, col);
    }
}

/// RV3: a cube, square to the ring, its three faces that look at the camera shaded.
fn cube(lay: &mut Layer, cam: &Cam, c: [f64; 3], a: f64, cols: [V3; 3]) {
    let h = a / 2.0;
    let p = |dx: f64, dz: f64, dy: f64| at3(cam, [c[0] + dx * h, c[1] + dz * h, c[2] + dy * h]);
    // top (+y), the +z face, the +x face: the three the camera sees
    let faces: [([(f64, f64, f64); 4], usize); 3] = [
        (
            [(-1.0, -1.0, 1.0), (1.0, -1.0, 1.0), (1.0, 1.0, 1.0), (-1.0, 1.0, 1.0)],
            0,
        ),
        (
            [(-1.0, 1.0, 1.0), (1.0, 1.0, 1.0), (1.0, 1.0, -1.0), (-1.0, 1.0, -1.0)],
            1,
        ),
        (
            [(1.0, -1.0, 1.0), (1.0, 1.0, 1.0), (1.0, 1.0, -1.0), (1.0, -1.0, -1.0)],
            2,
        ),
    ];
    let zc = p(0.0, 0.0, 0.0).z;
    for (f, k) in faces {
        let pts: Vec<P2> = f.iter().map(|&(x, z, y)| p(x, z, y).s).collect();
        lay.poly(&pts, zc - 0.002 * k as f64, cols[k]);
    }
}

/// RV5: a fireball, a pixel sphere lit from the top left with a curl that rolls round it.
fn fireball(lay: &mut Layer, c: P2, r: f64, z: f64, heat: f64, seed: u64, t: f64) {
    let ri = r.ceil() as i64 + 1;
    let l = norm3([-0.5, -0.6, 0.65]);
    let roll = tq(t) * 2.2 + rnd(seed, 3);
    for dy in -ri..=ri {
        for dx in -ri..=ri {
            let (px, py) = ((c.0 + dx as f64).floor() + 0.5, (c.1 + dy as f64).floor() + 0.5);
            let (nx, ny) = ((px - c.0) / r, (py - c.1) / r);
            let q = nx * nx + ny * ny;
            if q > 1.0 {
                continue;
            }
            let nz = (1.0 - q).sqrt();
            let lam = nx * l[0] + ny * l[1] + nz * l[2];
            let mut sh = if lam > 0.82 {
                1
            } else if lam > 0.42 {
                0
            } else if lam > 0.05 {
                -1
            } else {
                -2
            };
            // a curl line rolling round it
            let th = dmath::atan2(ny, nx);
            let sw = fract(th / TAU + q.sqrt() * 0.55 - roll);
            if sw < 0.14 && sh > -2 && q > 0.12 {
                sh -= 1;
            }
            lay.put(px.floor() as i64, py.floor() as i64, z - nz * 0.05, ladder(heat, sh));
        }
    }
}

/// A small cel tongue of fire on the screen (the flames above a burning enemy, the pilot light).
fn tongue(lay: &mut Layer, c: P2, r: f64, z: f64, sway: f64, outer: V3, inner: V3) {
    let mk = |k: f64| -> Vec<P2> {
        let mut pts: Vec<P2> = (0..=8)
            .map(|j| {
                let a = j as f64 / 8.0 * std::f64::consts::PI;
                (c.0 + dmath::cos(a) * r * k, c.1 + dmath::sin(a) * r * k * 0.9)
            })
            .collect();
        pts.push((c.0 + sway * k, c.1 - r * 2.3 * k));
        pts
    };
    lay.poly(&mk(1.0), z, outer);
    let inn: Vec<P2> = mk(0.55).iter().map(|p| (p.0, p.1 + r * 0.25)).collect();
    lay.poly(&inn, z - 0.001, inner);
}

/// The floor under the fire, tinted toward orange in three hard steps (the outer one in a checker), drawn on the
/// screen so its edges stay pixel-sharp. Balls in front hide it.
fn floor_glow(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, js: &[Jet], t: f64) {
    let mut lvl = vec![0u8; W * H];
    let mut zs = vec![0.0f64; W * H];
    let (mut x0, mut y0, mut x1, mut y1) = (W, H, 0usize, 0usize);
    let fl = rnd((tq(t) * 12.0) as u64, 21);
    for j in js.iter().filter(|j| j.on) {
        let Some((q, _, rad, heat)) = spine_pt(j, t) else {
            continue;
        };
        let rings = [
            (rad * 0.85 + 0.5 + 0.06 * fl, 1u8),
            (rad * 0.85 + 0.22, 2u8),
            (rad * 0.7, 3u8),
        ];
        for (r, l) in rings {
            if l == 3 && heat < 0.55 || l == 2 && heat < 0.25 {
                continue;
            }
            let pts: Vec<At> = (0..16)
                .map(|m| {
                    let a = m as f64 / 16.0 * TAU;
                    vfx::at(
                        cam,
                        (q[0] + dmath::cos(a) * r).clamp(-A, A),
                        (q[1] + dmath::sin(a) * r).clamp(-A, A),
                        0.0,
                    )
                })
                .collect();
            let zc = vfx::at(cam, q[0], q[1], 0.0).z;
            let ps: Vec<P2> = pts.iter().map(|a| a.s).collect();
            let ya = ps.iter().map(|p| p.1).fold(f64::MAX, f64::min).floor().max(0.0) as i64;
            let yb = (ps.iter().map(|p| p.1).fold(f64::MIN, f64::max).ceil() as i64).min(H as i64 - 1);
            for y in ya..=yb {
                let yc = y as f64 + 0.5;
                let mut xs: Vec<f64> = Vec::new();
                for m in 0..ps.len() {
                    let (a, b) = (ps[m], ps[(m + 1) % ps.len()]);
                    if (a.1 <= yc) != (b.1 <= yc) {
                        xs.push(a.0 + (b.0 - a.0) * (yc - a.1) / (b.1 - a.1));
                    }
                }
                xs.sort_by(f64::total_cmp);
                for w in xs.chunks(2) {
                    if w.len() == 2 {
                        let xa = (w[0] - 0.5).ceil().max(0.0) as i64;
                        let xb = ((w[1] - 0.5).floor() as i64).min(W as i64 - 1);
                        for x in xa..=xb {
                            let i = y as usize * W + x as usize;
                            if l > lvl[i] {
                                lvl[i] = l;
                                zs[i] = zc;
                            }
                            x0 = x0.min(x as usize);
                            x1 = x1.max(x as usize + 1);
                            y0 = y0.min(y as usize);
                            y1 = y1.max(y as usize + 1);
                        }
                    }
                }
            }
        }
    }
    for y in y0..y1 {
        for x in x0..x1 {
            let i = y * W + x;
            let a = match lvl[i] {
                1 if (x + y) % 2 == 0 => 0.2,
                2 => 0.24,
                3 => 0.36,
                _ => continue,
            };
            // only the floor: a ball in front stands nearer than the floor there
            if f64::from(depth.data[i]) < zs[i] - 0.6 {
                continue;
            }
            let px = &mut arr.data[i * 3..i * 3 + 3];
            for c in 0..3 {
                px[c] = (f64::from(px[c]) * (1.0 - a) + P_ORA[c] * a) as f32;
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------------------
// The whole flamethrower in one of the looks.

pub(super) struct State {
    pub burning: bool,
    pub breath: Option<f64>,
    pub on_t: Option<f64>,
    pub off_t: Option<f64>,
}

pub(super) fn draw(
    st: u8,
    p: &PictureCtx,
    f: &FrameCtx<'_>,
    k: usize,
    arr: &mut Img<f32>,
    depth: &mut Img<f32>,
    js: &[Jet],
    s: &State,
) {
    let t = f.t.min(p.t_ko);
    let cam = f.cam;
    let o = 1 - k;
    let me = f.fs[k].p;
    let th = js.last().map_or(0.0, |j| j.th);
    let (fire, smoke) = super::jet_puffs(js, t);
    let u = dirw(th);

    floor_glow(arr, depth, cam, js, t);

    // ---- the bell first: the fire hides behind it where it is nearer
    let hot = if s.burning {
        1.0
    } else if let Some(t0) = s.breath {
        0.9 - 0.65 * ss(0.0, 0.4, t - t0)
    } else {
        0.0
    };
    let swell = s
        .breath
        .map_or(0.0, |t0| ss(0.0, 0.3, t - t0) * (1.0 - ss(0.3, 0.43, t - t0)));
    let kick = s.on_t.map_or(0.0, |t0| {
        let a = t - t0;
        if (0.0..0.2).contains(&a) {
            0.09 * (1.0 - a / 0.2)
        } else {
            0.0
        }
    });
    let mut bl = Layer::new();
    let mouth = bell(&mut bl, cam, me, th, 0.6, hot, kick, 1.25 + 0.12 * swell);
    bl.blit(arr, depth, Some(INK));
    bl.stamp(depth);
    let depth: &Img<f32> = depth;

    // ---- the fire
    let a0 = vfx::at(cam, me[0], me[1], 0.6);
    let a1 = vfx::at(cam, me[0] + u[0], me[1] + u[1], 0.6);
    let flow = (a1.s.0 - a0.s.0, a1.s.1 - a0.s.1);
    match st {
        1 => {
            cel_smoke(arr, depth, &smoke, cam, t);
            let mut lay = Layer::new();
            cel_fire(&mut lay, &fire, cam, flow, t);
            lay.blit(arr, depth, Some(P_OUT));
        }
        2 => {
            let mut lay = Layer::new();
            for q in smoke.iter().filter(|q| q.seed % 2 == 0) {
                shard(
                    &mut lay,
                    cam,
                    [q.p[0], q.p[1], q.y],
                    q.rad * 0.42 * (1.0 - 0.6 * q.s),
                    0.0,
                    q.seed,
                    t,
                    true,
                    u,
                );
            }
            lay.blit(arr, depth, None);
            let mut lay = Layer::new();
            let mut fs: Vec<&Puff> = fire.iter().filter(|q| q.seed % 3 != 0).collect();
            fs.sort_by(|a, b| {
                let (za, zb) = (vfx::at(cam, a.p[0], a.p[1], a.y).z, vfx::at(cam, b.p[0], b.p[1], b.y).z);
                zb.total_cmp(&za)
            });
            for q in fs {
                let rad = (q.rad * 0.42).clamp(0.06, 0.26);
                shard(&mut lay, cam, [q.p[0], q.p[1], q.y], rad, q.heat, q.seed, t, false, u);
            }
            if s.burning {
                let fl = 0.85 + 0.15 * rnd((tq(t) * 12.0) as u64, 3);
                let mz = mouth_point(me, th, kick);
                core_cone(&mut lay, cam, mz, th, 1.05 * fl, 0.13);
            }
            lay.blit(arr, depth, Some(P_OUT));
        }
        3 => {
            let mut lay = Layer::new();
            let mut items: Vec<(f64, [f64; 3], f64, [V3; 3])> = Vec::new();
            const VOX: f64 = 0.09;
            let snap = |v: f64| (v / VOX).round() * VOX;
            for q in smoke.iter().filter(|q| q.seed % 3 == 0) {
                let a = if q.s < 0.5 { 2.0 * VOX } else { VOX };
                let c = [snap(q.p[0]), snap(q.p[1]), snap(q.y)];
                items.push((at3(cam, c).z, c, a, [S_HI, S_LT, S_MD]));
            }
            for q in fire.iter().filter(|q| q.seed % 2 == 0) {
                let a = ((q.rad * 0.6 / VOX).round().clamp(1.0, 4.0)) * VOX;
                let c = [snap(q.p[0]), snap(q.p[1]), snap(q.y)];
                let cols = [ladder(q.heat, 0), ladder(q.heat, -1), ladder(q.heat, -2)];
                items.push((at3(cam, c).z, c, a, cols));
            }
            items.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (_, c, a, cols) in items {
                cube(&mut lay, cam, c, a, cols);
            }
            lay.blit(arr, depth, Some(P_OUT));
        }
        4 => {
            let tt = tq(t);
            let mut lay = Layer::new();
            for b in spines(js, t, cam, 0.46) {
                ribbon(&mut lay, &b, 1.5, &|r: &Rib| {
                    let ph = r.u / 13.0 - tt * 7.0;
                    let notch = fract(ph);
                    let tail = (r.u / r.len).clamp(0.0, 1.0);
                    // licks: on one side then the other, each rising to a point and dropping
                    let side_on = (ph.floor() as i64).rem_euclid(2) == i64::from(r.v > 0.0);
                    let lick = if side_on {
                        0.48 * notch * ss(0.08, 0.3, tail)
                    } else {
                        0.0
                    };
                    let edge = (1.0 + lick - 0.12 * tail) * (1.0 - 0.55 * ss(0.8, 1.0, tail));
                    let av = r.v.abs();
                    // the tip splits in two
                    let fork = ss(0.72, 1.0, tail) * 0.55;
                    if av > edge || av < fork * edge {
                        return None;
                    }
                    let mid = (av - fork * edge) / (edge * (1.0 - fork)).max(1e-6);
                    let px_edge = (edge - av) * r.w;
                    let px_in = (av - fork * edge) * r.w;
                    if px_edge < 1.0 || (fork > 0.05 && px_in < 1.0) {
                        return Some(P_OUT);
                    }
                    let cool: i64 = if r.heat < 0.3 {
                        -2
                    } else if r.heat < 0.6 {
                        -1
                    } else {
                        0
                    };
                    let mid = mid * (1.0 + lick);
                    let band: i64 = if fork > 0.05 {
                        if (mid - 0.5).abs() < 0.22 { 4 } else { 3 }
                    } else if mid > 0.72 {
                        2
                    } else if mid > 0.44 {
                        3
                    } else if mid > 0.16 {
                        4
                    } else {
                        5
                    };
                    Some(LADDER[(band + cool).clamp(1, 5) as usize])
                });
            }
            lay.blit(arr, depth, None);
            ring_smoke(arr, depth, &smoke, cam, t);
        }
        5 => {
            let mut lay = Layer::new();
            let mut balls: Vec<(f64, &Puff)> = fire
                .iter()
                .filter(|q| q.seed % 4 == 0)
                .map(|q| (vfx::at(cam, q.p[0], q.p[1], q.y).z, q))
                .collect();
            balls.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (z, q) in balls {
                let a = vfx::at(cam, q.p[0], q.p[1], q.y);
                let r = (q.rad * a.ppu * 0.72).clamp(2.5, 9.0);
                if q.s > 0.84 {
                    // it pops
                    let ps = (q.s - 0.84) / 0.16;
                    for m in 0..6u64 {
                        let an = m as f64 / 6.0 * TAU + rnd(q.seed, m + 20);
                        let d = r * (0.6 + 1.6 * ps);
                        let c = (a.s.0 + dmath::cos(an) * d, a.s.1 + dmath::sin(an) * d - 4.0 * ps);
                        lay.square(
                            c,
                            if ps < 0.5 { 3 } else { 2 },
                            z,
                            if m % 2 == 0 { P_ORA } else { P_RED },
                        );
                    }
                } else {
                    let sway = (rnd(q.seed + (tq(t) * 12.0) as u64, 4) - 0.5) * r * 0.8;
                    let tip = (a.s.0 + sway, a.s.1 - r * 1.9);
                    let pts = [
                        (a.s.0 - r * 0.75, a.s.1 - r * 0.2),
                        tip,
                        (a.s.0 + r * 0.75, a.s.1 - r * 0.2),
                    ];
                    lay.poly(&pts, z + 0.002, ladder(q.heat, -1));
                    fireball(&mut lay, a.s, r, z, q.heat, q.seed, t);
                }
            }
            lay.blit(arr, depth, Some(P_OUT));
            ring_smoke(arr, depth, &smoke, cam, t);
        }
        _ => {
            let tt = tq(t);
            let mut lay = Layer::new();
            for b in spines(js, t, cam, 0.46) {
                ribbon(&mut lay, &b, 1.35, &|r0: &Rib| {
                    let r = Rib { v: r0.v / 1.3, ..*r0 };
                    let tail = (r.u / r.len).clamp(0.0, 1.0);
                    let ph = r.u / 40.0 * TAU - tt * 15.0;
                    let off = 0.52 * dmath::sin(ph);
                    let front_a = dmath::cos(ph) > 0.0;
                    let sw = 0.5 * (1.0 - 0.3 * tail);
                    let (da, db) = ((r.v - off).abs(), (r.v + off).abs());
                    let in_a = da < sw;
                    let in_b = db < sw;
                    let pick = match (in_a, in_b) {
                        (true, true) => Some(if front_a { (true, da) } else { (false, db) }),
                        (true, false) => Some((true, da)),
                        (false, true) => Some((false, db)),
                        _ => None,
                    };
                    let cool: i64 = if r.heat < 0.3 {
                        -2
                    } else if r.heat < 0.6 {
                        -1
                    } else {
                        0
                    };
                    match pick {
                        Some((is_a, d)) => {
                            if (sw - d) * r.w < 1.0 {
                                return Some(P_OUT);
                            }
                            let q = d / sw;
                            let front = is_a == front_a;
                            let mut band: i64 = if q < 0.3 {
                                5
                            } else if q < 0.62 {
                                4
                            } else {
                                3
                            };
                            if !front {
                                band -= 1;
                            }
                            if !is_a && q > 0.62 {
                                band -= 1;
                            }
                            Some(LADDER[(band + cool).clamp(1, 5) as usize])
                        }
                        None => {
                            // the hot core between the coils
                            if r.v.abs() < 0.22 && r.heat > 0.3 {
                                Some(if r.heat > 0.7 { P_WHITE } else { P_YEL })
                            } else {
                                None
                            }
                        }
                    }
                });
            }
            lay.blit(arr, depth, None);
            ring_smoke(arr, depth, &smoke, cam, t);
        }
    }

    // ---- sparks: square pixels thrown out with the fire, blinking as they cool
    let mut sp = Layer::new();
    for j in js.iter().filter(|j| j.on) {
        for m in 0..2u64 {
            let seed = ((j.t * 1000.0).round() as u64) * 131 + m;
            let age = t - (j.t + rnd(seed, 0) / 30.0);
            let life = 0.45 + 0.6 * rnd(seed, 1);
            if age < 0.0 || age > life || rnd(seed, 6) < 0.4 {
                continue;
            }
            let ue = dirw(j.th + (rnd(seed, 2) - 0.5) * 0.9);
            let spd = 3.4 + 4.4 * rnd(seed, 3);
            let vy = 0.6 + 1.6 * rnd(seed, 4);
            let d = R + spd * (1.0 - dmath::exp(-2.2 * age)) / 2.2;
            let q = add(j.o, ue, d);
            let a = vfx::at(
                cam,
                q[0].clamp(-A, A),
                q[1].clamp(-A, A),
                0.6 + vy * age + 0.9 * age * age,
            );
            let s_ = age / life;
            if s_ > 0.7 && ((tq(t) * 12.0) as u64 + seed) % 2 == 0 {
                continue;
            }
            let col = if s_ < 0.3 {
                P_WHITE
            } else if s_ < 0.65 {
                P_YEL
            } else {
                P_ORA
            };
            sp.square(a.s, if s_ < 0.4 { 2 } else { 1 }, a.z - 0.05, col);
        }
    }
    sp.blit(arr, depth, None);

    // ---- the enemy alight: tongues above its ring, where they show
    let mut lit_k = 0.0f64;
    let i0 = p.ev_t.partition_point(|&te| te < t - 0.5);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    for e in &p.rec.events[i0..i1] {
        if e.kind == "hit" && e.who() == Some(k) && matches!(hit_how(e), "flame" | "burn") {
            lit_k = lit_k.max(1.0 - (t - e.t) / 0.5);
        }
    }
    if lit_k > 0.0 {
        let foe = f.fs[o].p;
        let ac = vfx::at(cam, foe[0], foe[1], R);
        let ring_px = 0.8 * ac.ppu;
        let mut lay = Layer::new();
        let tt = tq(t);
        for j in 0..5u64 {
            let ph = fract(tt * 1.6 + rnd(j, 2));
            let xo = (rnd(j, 3) - 0.5) * 1.3 * ring_px;
            let c = (ac.s.0 + xo, ac.s.1 - ring_px * (0.55 + 0.1 * rnd(j, 4)) - ph * 14.0);
            let r = (4.5 - 2.5 * ph) * lit_k.clamp(0.4, 1.0);
            let z = ac.z - R * 2.0;
            match st {
                2 => {
                    let hp = c;
                    let pts = [
                        (hp.0 - r, hp.1 + r * 0.6),
                        (hp.0 + r * 0.9, hp.1 + r * 0.5),
                        (hp.0 + 0.3 * r, hp.1 - r * 2.0),
                    ];
                    lay.poly(&pts, z, ladder(1.0 - ph, 0));
                    let pts2 = [
                        (hp.0 - r, hp.1 + r * 0.6),
                        (hp.0 + 0.3 * r, hp.1 - r * 2.0),
                        (hp.0 - 0.2 * r, hp.1 + r * 0.6),
                    ];
                    lay.poly(&pts2, z - 0.001, ladder(1.0 - ph, 1));
                }
                3 => {
                    let n = (r * 1.4).round().max(2.0) as i64;
                    lay.square(c, n, z, ladder(1.0 - ph, 0));
                    lay.square((c.0 - 1.0, c.1 - 1.0), (n - 2).max(1), z - 0.001, ladder(1.0 - ph, 1));
                }
                5 => fireball(&mut lay, c, r * 0.9, z, 1.0 - ph, j, t),
                _ => {
                    let sway = (rnd(j + (tt * 12.0) as u64, 5) - 0.5) * r;
                    tongue(&mut lay, c, r, z, sway, ladder(1.0 - ph, 0), ladder(1.0 - ph, 1));
                }
            }
        }
        lay.blit(arr, depth, Some(P_OUT));
    }

    // ---- lighting up: a star at the bell
    let mut fx = Layer::new();
    if let Some(t0) = s.on_t {
        let a = t - t0;
        if (0.0..0.14).contains(&a) {
            let g = a / 0.14;
            let arm = 5.0 + 13.0 * g;
            let c = mouth.s;
            for (dx, dy, w) in [(1.0, 0.0, 1.0), (0.0, 1.0, 1.0), (0.7, 0.7, 0.55), (0.7, -0.7, 0.55)] {
                let n = (arm * w).round() as i64;
                for i in -n..=n {
                    let col = if i.abs() < n / 3 { P_WHITE } else { P_YEL };
                    fx.put(
                        (c.0 + dx * i as f64).floor() as i64,
                        (c.1 + dy * i as f64).floor() as i64,
                        mouth.z - 0.1,
                        col,
                    );
                    if w > 0.9 && i.abs() < n / 2 {
                        fx.put(
                            (c.0 + dx * i as f64 + dy).floor() as i64,
                            (c.1 + dy * i as f64 + dx).floor() as i64,
                            mouth.z - 0.1,
                            P_YEL,
                        );
                    }
                }
            }
        }
    }
    // ---- the pilot light while it breathes
    if !s.burning && s.breath.is_some() {
        let flick = rnd((tq(t) * 12.0) as u64, 11);
        let c = (mouth.s.0, mouth.s.1 - 1.0);
        tongue(
            &mut fx,
            c,
            2.4 + 0.6 * flick,
            mouth.z - 0.1,
            (flick - 0.5) * 2.0,
            BLUE,
            BLUE_HI,
        );
    }
    fx.blit(arr, depth, Some(BLUE_DK));

    // ---- shutting off: a smoke ring from the bell
    if let Some(t0) = s.off_t {
        let a = (t - t0) / 0.5;
        if (0.0..1.0).contains(&a) {
            let pp = perp(u);
            let mc = mouth_point(me, th, 0.0);
            let c = [
                mc[0] + u[0] * (0.15 + 0.8 * a),
                mc[1] + u[1] * (0.15 + 0.8 * a),
                mc[2] + 0.25 * a,
            ];
            let r = 0.2 + 0.28 * a;
            let pts: Vec<At> = (0..28)
                .map(|j| {
                    let an = j as f64 / 28.0 * TAU;
                    at3(
                        cam,
                        [
                            c[0] + pp[0] * dmath::cos(an) * r,
                            c[1] + pp[1] * dmath::cos(an) * r,
                            c[2] + dmath::sin(an) * r,
                        ],
                    )
                })
                .collect();
            let mut lay = Layer::new();
            for j in 0..pts.len() {
                let (pa, pb) = (pts[j], pts[(j + 1) % pts.len()]);
                let n = dmath::hypot(pb.s.0 - pa.s.0, pb.s.1 - pa.s.1).ceil().max(1.0) as usize;
                for s_ in 0..=n {
                    let g = s_ as f64 / n as f64;
                    let (x, y) = (pa.s.0 + (pb.s.0 - pa.s.0) * g, pa.s.1 + (pb.s.1 - pa.s.1) * g);
                    for (ox, oy, col) in [(0.0, 0.0, S_HI), (0.0, 1.0, S_LT)] {
                        let (xi, yi) = ((x + ox).floor() as i64, (y + oy).floor() as i64);
                        if xi >= 0
                            && yi >= 0
                            && (xi as usize) < W
                            && (yi as usize) < H
                            && bayer(xi as usize, yi as usize) < 1.0 - a
                        {
                            lay.put(xi, yi, pa.z - 0.05, col);
                        }
                    }
                }
            }
            lay.blit(arr, depth, None);
        }
    }
}

/// Where the bell's mouth is, in the ring frame, at height 0.6.
fn mouth_point(o: W2, th: f64, kick: f64) -> [f64; 3] {
    let u = dirw(th);
    let m = add(o, u, R * 0.8 - kick + 0.58 * 1.25);
    [m[0], m[1], 0.6]
}

/// Smoke as small pale rings that rise and thin out (the ribbon looks).
fn ring_smoke(arr: &mut Img<f32>, depth: &Img<f32>, smoke: &[Puff], cam: &Cam, t: f64) {
    let _ = t;
    let mut lay = Layer::new();
    for q in smoke.iter().filter(|q| q.seed % 4 == 0) {
        let a = vfx::at(cam, q.p[0], q.p[1], q.y);
        let r = (q.rad * a.ppu * 0.55).max(2.0);
        let n = (r * 6.0).ceil().max(8.0) as usize;
        for j in 0..n {
            let an = j as f64 / n as f64 * TAU;
            let (x, y) = (a.s.0 + dmath::cos(an) * r, a.s.1 + dmath::sin(an) * r * 0.7);
            let (xi, yi) = (x.floor() as i64, y.floor() as i64);
            if xi >= 0
                && yi >= 0
                && (xi as usize) < W
                && (yi as usize) < H
                && bayer(xi as usize, yi as usize) < 1.0 - q.s
            {
                lay.put(xi, yi, a.z, if dmath::sin(an) > 0.0 { S_LT } else { S_HI });
            }
        }
    }
    lay.blit(arr, depth, None);
}

fn hit_how(e: &bf_core::event::Event) -> &str {
    match (e.kind.as_str(), e.fields.get(5)) {
        ("hit", Some(bf_core::event::Value::Str(s))) => s,
        _ => "",
    }
}

// ------------------------------------------------------------------------------------------------------------
// The floor and the lights.

/// Light on the floor under the fire, in three hard steps.
pub(super) fn canvas(p: &PictureCtx, k: usize, ic: &mut [V3], c: &CanvasCtx<'_>) {
    // the floor light is drawn on the screen now (`floor_glow`); this pool only with BF_HORN_POOL=1
    if !std::env::var("BF_HORN_POOL").is_ok_and(|v| v == "1") {
        return;
    }
    let t = c.t.min(p.t_ko);
    let js = super::jets(p, k, t, 0.7);
    let mut pts: Vec<(W2, f64, f64)> = Vec::new();
    for j in js.iter().filter(|j| j.on) {
        if let Some((q, _, rad, heat)) = spine_pt(j, t) {
            pts.push((q, rad, heat));
        }
    }
    if pts.is_empty() {
        return;
    }
    let fl = 0.85 + 0.15 * rnd((tq(t) * 12.0) as u64, 21);
    let (mut xa, mut xb, mut za, mut zb) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for (q, rad, _) in &pts {
        xa = xa.min(q[0] - rad - 1.0);
        xb = xb.max(q[0] + rad + 1.0);
        za = za.min(q[1] - rad - 1.0);
        zb = zb.max(q[1] + rad + 1.0);
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let (x, z) = (c.sxp[j], c.szp[j]);
        if x < xa || x > xb || z < za || z > zb {
            continue;
        }
        let mut g: f64 = 0.0;
        for (q, rad, heat) in &pts {
            let d = dmath::hypot(x - q[0], z - q[1]) - rad * 0.9;
            let step = if d < 0.0 {
                0.62
            } else if d < 0.32 {
                0.36
            } else if d < 0.66 {
                0.16
            } else {
                0.0
            };
            g = g.max(step * (0.35 + 0.65 * heat));
        }
        if g > 0.0 {
            let g = g * fl;
            light[0] += 1.2 * g;
            light[1] += 0.48 * g;
            light[2] += 0.08 * g;
        }
    }
}

/// The ring's light with the try-outs: the same three lamps along the fire, at half strength.
pub(super) fn lamp_k() -> f64 {
    static K: OnceLock<f64> = OnceLock::new();
    *K.get_or_init(|| {
        std::env::var("BF_HORN_LAMP")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.25)
    })
}

/// `true` where the merged look's lens glows and scorch give way to the try-out's own.
pub(super) fn on() -> bool {
    style() > 0
}
