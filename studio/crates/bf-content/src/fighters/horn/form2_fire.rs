//! The FRENCH HORN's fire in its second form, drawn as flat-coloured pixel art: the comic-book flame (picked as
//! RV1, 2026-12-10). The fire is cut into four flat colours (white, yellow, orange, red) with a dark red outline and
//! moves in steps, 12 a second. A low-poly brass bell on the Horn's side points where it fires, heats and kicks
//! back; a star when it lights, a blue pilot light while it breathes, a smoke ring when it stops, square sparks,
//! the floor lit in hard steps (no white wash, no lens glow) and flames above an enemy that burns.
//!
//! The specials draw with the same helpers (`cel`, `smoke`, `sparks`, `star`, `bell_on`), so the whole Horn
//! shares one look.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop, clippy::type_complexity)]

use bf_core::dmath::{self, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{self, H, W};
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::vfx::{self, At, Field, P2, dirw, rnd};
use super::{Jet, PUFF_DRAG, PUFF_LIFE, PUFF_SPEED, Puff, W2, add, perp, ss};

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

/// A colour of the ladder by heat (0 to 1), `shift` steps hotter or cooler.
fn ladder(heat: f64, shift: i64) -> V3 {
    let base = 2 + (heat.clamp(0.0, 1.0) * 3.6).floor() as i64;
    LADDER[(base + shift).clamp(0, 5) as usize]
}

// ------------------------------------------------------------------------------------------------------------
// Fire and smoke cut into flat colours.

/// How a field is coloured: the fire's own ladder, or the rocket's, with a blue-white core.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Pal {
    Fire,
    Jet,
}

/// The flamethrower's puffs as one field; each puff older than a third of its life is smeared back toward the
/// bell, so the tip stays one flame and does not break into blobs.
fn cel_fire(lay: &mut Layer, fire: &[Puff], cam: &Cam, flow: P2, t: f64) {
    let mut fld = Field::new();
    let fl = dmath::hypot(flow.0, flow.1).max(1e-6);
    let back = (-flow.0 / fl, -flow.1 / fl);
    for q in fire {
        let a = vfx::at(cam, q.p[0], q.p[1], q.y);
        let r = q.rad * a.ppu * 1.05;
        fld.splat(a.s, r, q.heat, a.z);
        if q.s > 0.3 {
            for (d, k) in [(0.7, 0.8), (1.3, 0.62)] {
                let c = (a.s.0 + back.0 * r * d, a.s.1 + back.1 * r * d);
                fld.splat(c, r * k, q.heat * 0.7, a.z);
            }
        }
    }
    cut(lay, &fld, flow, t, 1.0, Pal::Fire);
}

/// A heat field cut into the flat colours: tongues stretched along `flow` (screen pixels, any length) and licking
/// up, the noise cutting only the edge so the bands stay nested. `gain` scales the heat first.
fn cut(lay: &mut Layer, fld: &Field, flow: P2, t: f64, gain: f64, pal: Pal) {
    if fld.is_empty() {
        return;
    }
    let tt = tq(t);
    let fl = dmath::hypot(flow.0, flow.1).max(1e-6);
    let (fx, fy) = (flow.0 / fl, flow.1 / fl);
    let cols: [V3; 4] = match pal {
        Pal::Fire => [P_WHITE, P_YEL, P_ORA, P_RED],
        Pal::Jet => [BLUE_HI, P_YEL, P_ORA, P_RED],
    };
    for y in fld.y0..fld.y1 {
        for x in fld.x0..fld.x1 {
            let i = y * W + x;
            let h = f64::from(fld.heat[i]) * gain;
            if h < 0.05 {
                continue;
            }
            let z = f64::from(fld.zs[i]) / (h / gain);
            let (xf, yf) = (x as f64, y as f64);
            let along = xf * fx + yf * fy;
            let across = -xf * fy + yf * fx;
            let n1 = vfx::fbm3((along - tt * 110.0) / 15.0, across / 5.5, tt * 1.3);
            let n2 = vfx::fbm3(xf / 7.0, (yf + tt * 60.0) / 7.0, tt * 2.0 + 5.0);
            let n = 0.6 * n1 + 0.4 * n2;
            let hc = h / (0.55 + 0.45 * h);
            let amp = 0.62 - 0.42 * ss(0.7, 1.4, hc);
            let n = n * n * (3.0 - 2.0 * n);
            let v = hc + (n - 0.5) * 2.0 * amp;
            let c = if v >= 1.5 {
                cols[0]
            } else if v >= 1.12 {
                cols[1]
            } else if v >= 0.76 {
                cols[2]
            } else if v >= 0.46 {
                cols[3]
            } else {
                continue;
            };
            lay.put(x as i64, y as i64, z, c);
        }
    }
}

/// A heat field drawn as comic-book fire on the frame, with its dark red outline.
pub(super) fn cel(arr: &mut Img<f32>, depth: &Img<f32>, fld: &Field, flow: P2, t: f64, gain: f64, pal: Pal) {
    let mut lay = Layer::new();
    cut(&mut lay, fld, flow, t, gain, pal);
    lay.blit(arr, depth, Some(P_OUT));
}

/// A smoke field as pale flat clouds with a soft-violet outline.
pub(super) fn smoke(arr: &mut Img<f32>, depth: &Img<f32>, fld: &Field, t: f64) {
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

/// The flamethrower's smoke puffs.
fn cel_smoke(arr: &mut Img<f32>, depth: &Img<f32>, puffs: &[Puff], cam: &Cam, t: f64) {
    let mut fld = Field::new();
    for q in puffs {
        let a = vfx::at(cam, q.p[0], q.p[1], q.y);
        fld.splat(a.s, q.rad * a.ppu * 0.8, q.heat.max(0.0) + 0.25 * (1.0 - q.s), a.z);
    }
    smoke(arr, depth, &fld, t);
}

/// Sparks thrown from `c` `age` seconds ago, as square pixels: `n` of them, in every direction or in a cone
/// `(aim, half)`. They fly, fall, hop off the floor, cool from white to orange and blink out.
pub(super) fn sparks(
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
    life: f64,
) {
    if age < 0.0 || age > life {
        return;
    }
    let mut lay = Layer::new();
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
        let d = sp * (1.0 - dmath::exp(-2.6 * age)) / 2.6;
        let q = super::inside(add(c, dirw(an), d));
        let mut y = y0 + vy * age - 6.5 * age * age;
        if y < 0.03 {
            y = 0.03 + (0.03 - y) * 0.35;
        }
        let a = vfx::at(cam, q[0], q[1], y);
        let s_ = age / lf;
        if s_ > 0.7 && ((tq(age) * 12.0) as u64 + sd) % 2 == 0 {
            continue;
        }
        let col = if s_ < 0.3 {
            P_WHITE
        } else if s_ < 0.65 {
            P_YEL
        } else {
            P_ORA
        };
        lay.square(a.s, if s_ < 0.4 { 2 } else { 1 }, a.z - 0.05, col);
    }
    lay.blit(arr, depth, None);
}

/// A four-armed star of flat pixels at `c` (the flash when something lights or bursts), `arm` pixels long.
pub(super) fn star(arr: &mut Img<f32>, depth: &Img<f32>, c: P2, z: f64, arm: f64) {
    let mut fx = Layer::new();
    star_in(&mut fx, c, z, arm);
    fx.blit(arr, depth, Some(P_ORA));
}

fn star_in(fx: &mut Layer, c: P2, z: f64, arm: f64) {
    let thick = if arm > 16.0 { 2 } else { 1 };
    for (dx, dy, w) in [(1.0, 0.0, 1.0), (0.0, 1.0, 1.0), (0.7, 0.7, 0.55), (0.7, -0.7, 0.55)] {
        let n = (arm * w).round() as i64;
        for i in -n..=n {
            let col = if i.abs() < n / 3 { P_WHITE } else { P_YEL };
            let (x, y) = (c.0 + dx * i as f64, c.1 + dy * i as f64);
            fx.put(x.floor() as i64, y.floor() as i64, z, col);
            if w > 0.9 && i.abs() < n / 2 {
                for m in 1..=thick {
                    let mf = f64::from(m);
                    fx.put((x + dy * mf).floor() as i64, (y + dx * mf).floor() as i64, z, P_YEL);
                }
            }
        }
    }
}

/// A one-pixel ring on the screen round `c`, `r` pixels out, dithered away as `k` falls from 1 to 0.
pub(super) fn ring_px(arr: &mut Img<f32>, depth: &Img<f32>, c: P2, r: f64, z: f64, col: V3, k: f64) {
    let mut lay = Layer::new();
    let n = (r * 6.5).ceil().max(12.0) as usize;
    for j in 0..n {
        let an = j as f64 / n as f64 * TAU;
        let (x, y) = (
            (c.0 + dmath::cos(an) * r).floor(),
            (c.1 + dmath::sin(an) * r * 0.62).floor(),
        );
        if x >= 0.0 && y >= 0.0 && (x as usize) < W && (y as usize) < H && bayer(x as usize, y as usize) < k {
            lay.put(x as i64, y as i64, z, col);
        }
    }
    lay.blit(arr, depth, None);
}

/// A one-pixel line from `a` to `b`, dithered away as `k` falls from 1 to 0 (wind past a ball in flight).
pub(super) fn line_px(arr: &mut Img<f32>, depth: &Img<f32>, a: P2, b: P2, z: f64, col: V3, k: f64) {
    let mut lay = Layer::new();
    let n = dmath::hypot(b.0 - a.0, b.1 - a.1).ceil().max(1.0) as usize;
    for j in 0..=n {
        let g = j as f64 / n as f64;
        let (x, y) = ((a.0 + (b.0 - a.0) * g).floor(), (a.1 + (b.1 - a.1) * g).floor());
        if x >= 0.0 && y >= 0.0 && (x as usize) < W && (y as usize) < H && bayer(x as usize, y as usize) < k {
            lay.put(x as i64, y as i64, z, col);
        }
    }
    lay.blit(arr, depth, None);
}

/// The low-poly bell on the frame, pointing along `th`: `hot` heats its throat (0 cold to 1 white), `kick` pulls it
/// back, `big` scales it. Written into the depth, so fire behind it hides. Returns where its mouth is.
pub(super) fn bell_on(
    arr: &mut Img<f32>,
    depth: &mut Img<f32>,
    cam: &Cam,
    o: W2,
    th: f64,
    hot: f64,
    kick: f64,
    big: f64,
) -> At {
    let mut bl = Layer::new();
    let mouth = bell(&mut bl, cam, o, th, 0.6, hot, kick, big);
    bl.blit(arr, depth, Some(INK));
    bl.stamp(depth);
    mouth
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
// The whole flamethrower.

pub(super) struct State {
    pub burning: bool,
    pub breath: Option<f64>,
    pub on_t: Option<f64>,
    pub off_t: Option<f64>,
}

/// The flamethrower: its floor light, the bell (unless the rocket rip has it), the fire, sparks, the enemy alight,
/// and the star, pilot light and smoke ring of lighting, breathing and stopping.
pub(super) fn draw(
    p: &PictureCtx,
    f: &FrameCtx<'_>,
    k: usize,
    arr: &mut Img<f32>,
    depth: &mut Img<f32>,
    js: &[Jet],
    s: &State,
    with_bell: bool,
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
    let mouth = if with_bell {
        bell_on(arr, depth, cam, me, th, hot, kick, 1.25 + 0.12 * swell)
    } else {
        let m = mouth_point(me, th, kick);
        vfx::at(cam, m[0], m[1], m[2])
    };
    let depth: &Img<f32> = depth;

    // ---- the fire
    let a0 = vfx::at(cam, me[0], me[1], 0.6);
    let a1 = vfx::at(cam, me[0] + u[0], me[1] + u[1], 0.6);
    let flow = (a1.s.0 - a0.s.0, a1.s.1 - a0.s.1);
    cel_smoke(arr, depth, &smoke, cam, t);
    let mut lay = Layer::new();
    cel_fire(&mut lay, &fire, cam, flow, t);
    lay.blit(arr, depth, Some(P_OUT));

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
            let sway = (rnd(j + (tt * 12.0) as u64, 5) - 0.5) * r;
            tongue(&mut lay, c, r, z, sway, ladder(1.0 - ph, 0), ladder(1.0 - ph, 1));
        }
        lay.blit(arr, depth, Some(P_OUT));
    }

    // ---- lighting up: a star at the bell
    let mut fx = Layer::new();
    if let Some(t0) = s.on_t {
        let a = t - t0;
        if (0.0..0.14).contains(&a) {
            star_in(&mut fx, mouth.s, mouth.z - 0.1, 5.0 + 13.0 * a / 0.14);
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

fn hit_how(e: &bf_core::event::Event) -> &str {
    match (e.kind.as_str(), e.fields.get(5)) {
        ("hit", Some(bf_core::event::Value::Str(s))) => s,
        _ => "",
    }
}

/// How strong the fire's lamps are next to the merged look: low, so the floor is not washed pink.
pub(super) const LAMP_K: f64 = 0.25;
