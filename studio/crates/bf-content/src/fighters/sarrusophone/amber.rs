//! STUCK IN AMBER (`bf_sim::brain::sarrus::amber`) in the picture: the drop that swells on its jaw and is slung, the
//! SPLAT that sets into a cut block with the enemy (and a mosquito) inside, the slide to the ropes, the cracks, the way
//! back, and the burst.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::layer_blend;
use bf_picture::scene::R_BALL as R;

use super::canvas::{Canvas, Rgb, mix};
use super::props::{Prop, ease, floor_disc, floor_poly, lerp, lerp2, rig_scale, rnd, seed, slam, star, vfx};
use super::rig::OUT;
use super::track::W2;

/// Amber: a glint, lit, itself, in shade, its far side.
const AMBER: [Rgb; 5] = [
    [255, 250, 214],
    [255, 206, 96],
    [255, 158, 36],
    [206, 104, 14],
    [150, 70, 16],
];
/// The block's outline (half its width and height are 1), and half its size in pixels at the rig's own size.
const CUT: [(f64, f64); 8] = [
    (-0.70, -1.0),
    (0.56, -1.0),
    (0.96, -0.58),
    (1.0, 0.38),
    (0.70, 0.95),
    (-0.58, 1.0),
    (-1.0, 0.55),
    (-0.96, -0.52),
];
const HALF: (f64, f64) = (39.0, 34.0);
/// How big the flat front is against the outline.
const FACE: f64 = 0.76;
/// Seconds: the splat, the pieces' flight.
const SPLAT: f64 = 0.20;
const PIECES: f64 = 0.75;

/// A way the block slides: when, from where, to where.
#[derive(Clone, Copy, Debug)]
struct Slide {
    t0: f64,
    t1: f64,
    from: W2,
    to: W2,
}

/// One STUCK IN AMBER.
#[derive(Clone, Debug)]
pub(super) struct Block {
    t0: f64,
    /// When it is slung, to where, when it lands.
    sling: Option<(f64, W2, f64)>,
    /// When it set, where, whether the enemy is in it.
    set: Option<(f64, W2, bool)>,
    slides: Vec<Slide>,
    /// Its WHACKs: when, where, tail bones.
    whacks: Vec<(f64, W2)>,
    /// When it cracked on a rope; when and where it burst (or broke off).
    cracks: Vec<f64>,
    burst: Option<(f64, W2)>,
}

/// Reads fighter `k`'s blocks.
pub(super) fn read(p: &PictureCtx, k: usize) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let mine = |e: &&Event| e.who() == Some(k) && e.t <= p.t_ko;
    for e in p.rec.events.iter().filter(mine) {
        let t = e.t;
        if e.kind == "sx_drool" {
            out.push(Block {
                t0: t,
                sling: None,
                set: None,
                slides: Vec::new(),
                whacks: Vec::new(),
                cracks: Vec::new(),
                burst: None,
            });
            continue;
        }
        let Some(b) = out.last_mut().filter(|b| b.burst.is_none()) else {
            continue;
        };
        let slide = |t1: f64| Slide {
            t0: t,
            t1,
            from: [e.f(3), e.f(4)],
            to: [e.f(5), e.f(6)],
        };
        match e.kind.as_str() {
            "sx_sling" => b.sling = Some((t, [e.f(3), e.f(4)], e.f(5))),
            "sx_amber" => b.set = Some((t, [e.f(3), e.f(4)], e.i(5) != 0)),
            "sx_whack" => {
                b.whacks.push((t, [e.f(3), e.f(4)]));
                b.slides.push(slide(e.f(7)));
            }
            "sx_rebound" => {
                b.cracks.push(t);
                b.slides.push(slide(e.f(7)));
            }
            "sx_scoop" => {
                b.cracks.push(t);
                b.slides.push(slide(e.f(7)));
            }
            "sx_burst" | "sx_unstuck" => b.burst = Some((t, [e.f(3), e.f(4)])),
            _ => {}
        }
    }
    out
}

/// A closed shape through `pts` scaled by `k` about `c`, `half` px big, each corner pushed out by `w(i)`.
fn shape(c: (f64, f64), half: (f64, f64), k: f64, w: &dyn Fn(usize) -> f64) -> Vec<(f64, f64)> {
    CUT.iter()
        .enumerate()
        .map(|(i, q)| (c.0 + q.0 * half.0 * k * w(i), c.1 + q.1 * half.1 * k * w(i)))
        .collect()
}

impl Block {
    /// Until when there is anything of it to draw.
    fn end(&self) -> f64 {
        self.burst.map_or(f64::INFINITY, |b| b.0)
    }

    /// The middle of the block at `t`, the enemy at `foe`.
    fn at(&self, t: f64, foe: W2) -> Option<W2> {
        let (ts, q, caught) = self.set?;
        if t < ts || t >= self.end() {
            return None;
        }
        if caught {
            return Some(foe);
        }
        Some(self.slides.iter().rev().find(|s| s.t0 <= t).map_or(q, |s| {
            let u = ((t - s.t0) / (s.t1 - s.t0)).clamp(0.0, 1.0);
            lerp2(s.from, s.to, 1.0 - (1.0 - u) * (1.0 - 0.6 * u))
        }))
    }

    pub fn floor(&self, cam: &Cam, t: f64, foe: W2, t_hs: f64, arr: &mut Img<f32>) {
        if t < self.t0 || t >= t_hs.max(self.t0) + 1.0 {
            return;
        }
        let dark = [10.0, 6.0, 16.0];
        if let Some((ts, q, t1)) = self.sling
            && t >= ts
            && t < t1
        {
            let u = (t - ts) / (t1 - ts);
            layer_blend(arr, &[floor_disc(cam, q, 0.35 + 0.65 * u)], dark, 0.16 + 0.26 * u, None);
        }
        // what it scratched into the floor
        for s in self.slides.iter().filter(|s| t >= s.t0 && t < s.t1 + 0.9) {
            let head = self.at(t.min(s.t1 - 1e-3), foe).unwrap_or(s.to);
            let l = [head[0] - s.from[0], head[1] - s.from[1]];
            let n = (l[0] * l[0] + l[1] * l[1]).sqrt();
            if n < 0.05 {
                continue;
            }
            let (f, w) = ([l[0] / n, l[1] / n], [-l[1] / n, l[0] / n]);
            let a = 0.34 * (1.0 - ((t - s.t1) / 0.9).max(0.0));
            for off in [-0.55, 0.0, 0.55] {
                let side = |x: W2, e: f64| [x[0] + w[0] * (off + e), x[1] + w[1] * (off + e)];
                let lead = [s.from[0] + f[0] * 0.3 * off.abs(), s.from[1] + f[1] * 0.3 * off.abs()];
                let q = [side(lead, -0.05), side(lead, 0.05), side(head, 0.05), side(head, -0.05)];
                layer_blend(arr, &[floor_poly(cam, &q)], dark, a, None);
            }
        }
        if let Some(q) = self.at(t, foe) {
            layer_blend(
                arr,
                &[floor_disc(cam, [q[0] + 0.05, q[1] + 0.05], 1.0)],
                dark,
                0.4,
                None,
            );
        }
    }

    /// Its light on the floor.
    pub fn light(&self, ic: &mut [[f64; 3]], c: &CanvasCtx<'_>, foe: W2) {
        use bf_picture::bold::floor;
        let warm = [1.0, 0.62, 0.16];
        if let Some(q) = self.at(c.t, foe) {
            floor::disc(ic, c, q[0], q[1], 1.5, warm, 0.45);
        }
        if let Some((tb, q)) = self.burst {
            let u = (c.t - tb) / 0.4;
            if (0.0..1.0).contains(&u) {
                floor::disc(ic, c, q[0], q[1], 2.0, warm, 1.0 - u);
                floor::ring(ic, c, q[0], q[1], 0.5 + 2.0 * u, 0.10, [1.0, 0.8, 0.4], 0.9 * (1.0 - u));
            }
        }
    }

    /// Its things at `f.t`; `mouth` is where the T. rex's mouth is on the screen.
    pub fn items(&self, f: &FrameCtx<'_>, k: usize, beat: f64, mouth: Option<(f64, f64)>) -> Vec<Prop> {
        let (t, cam) = (f.t, f.cam);
        let mut out = Vec::new();
        if t < self.t0 {
            return out;
        }
        let foe = &f.fs[1 - k];
        let me = f.fs[k].p;
        let z_at = |q: W2, h: f64| vfx::at(cam, q[0], q[1], h).z;
        // ---- the drop
        let slung = self.sling.map_or(f64::INFINITY, |s| s.0);
        if t < slung.min(self.end()) && t > self.t0 + 0.4 * beat {
            if let Some(m) = mouth {
                let u = ((t - self.t0 - 0.4 * beat) / (0.8 * beat)).min(1.0);
                let r = 1.5 + 5.0 * u;
                let mut cv = Canvas::round(m, 26, 30);
                drop(&mut cv, (m.0, m.1 + 4.0 + r), r, (0.0, 1.0), 1.0 + 0.5 * u);
                out.push(Prop::new(cv, z_at(me, R) - 0.4));
            }
            return out;
        }
        if let Some((ts, q, t1)) = self.sling
            && t >= ts
            && t < t1
            && t < self.end()
        {
            let u = (t - ts) / (t1 - ts);
            let l = [q[0] - me[0], q[1] - me[1]];
            let n = (l[0] * l[0] + l[1] * l[1]).sqrt().max(1e-6);
            let from = [me[0] + l[0] / n * 1.5, me[1] + l[1] / n * 1.5];
            let place = |u: f64| {
                let h = lerp(2.4, R, u) + 1.5 * 4.0 * u * (1.0 - u);
                let g = lerp2(from, q, u);
                vfx::at(cam, g[0], g[1], h)
            };
            let (a, b) = (place((u - 0.08).max(0.0)), place(u));
            let d = (b.s.0 - a.s.0, b.s.1 - a.s.1);
            let mut cv = Canvas::round(b.s, 56, 56);
            let r = lerp(7.0, 13.0, u);
            for (i, back) in [0.10, 0.18, 0.25].into_iter().enumerate() {
                let p = place((u - back).max(0.0));
                cv.disc(p.s, r * (0.42 - 0.1 * i as f64) + 1.0, OUT);
                cv.disc(p.s, r * (0.42 - 0.1 * i as f64), AMBER[2]);
            }
            drop(&mut cv, b.s, r, (-d.0, -d.1), 1.7);
            out.push(Prop::new(cv, b.z));
        }
        // ---- the block
        let set = self.set.map_or(f64::INFINITY, |s| s.0);
        if let Some(q) = self.at(t, foe.p) {
            let caught = self.set.is_some_and(|s| s.2);
            let sc = rig_scale(cam, q);
            let a = vfx::at(cam, q[0], q[1], R + if caught { foe.lift } else { 0.0 });
            let age = t - set;
            // it splats out wide and pulls itself together
            let grow = if age < SPLAT {
                let u = age / SPLAT;
                (1.0 + 0.45 * dmath::sin(PI * u) * (1.0 - 0.3 * u)) * ease(u * 3.0)
            } else {
                1.0
            };
            let k0 = if caught { 1.0 } else { 0.78 };
            let half = (HALF.0 * sc * k0, HALF.1 * sc * k0);
            // it squashes against the rope and off the tail
            let bump = self
                .whacks
                .iter()
                .map(|w| w.0)
                .chain(self.cracks.iter().copied())
                .filter(|x| t >= *x)
                .map(|x| dmath::exp(-(t - x) / 0.05))
                .fold(0.0, f64::max);
            let half = (half.0 * (1.0 - 0.16 * bump), half.1 * (1.0 + 0.10 * bump));
            let soft = (1.0 - age / SPLAT).max(0.0);
            let wob = |i: usize| grow * (1.0 + 0.34 * soft * dmath::sin(i as f64 * 2.6 + 1.0));
            let c = a.s;
            let outer = shape(c, half, 1.0, &wob);
            let inner: Vec<_> = shape((c.0 - 1.5, c.1 - 2.0), half, FACE, &wob);
            let ball = vfx::at(cam, q[0], q[1], foe.paint_h.unwrap_or(R + foe.lift)).z;
            let box_ = |c: (f64, f64)| Canvas::round(c, 68, 60);
            // the far side
            let mut back = box_(c);
            back.poly(&outer, AMBER[4], Some(OUT));
            back.poly(&inner, mix(AMBER[4], AMBER[3], 0.5), None);
            out.push(Prop {
                cv: back,
                z: ball + 0.06,
                a: 0.92,
            });
            // the stuff itself
            let mut glass = box_(c);
            glass.poly(&outer, AMBER[2], None);
            out.push(Prop {
                cv: glass,
                z: ball - 0.05,
                a: if caught { 0.34 } else { 0.8 },
            });
            // its cut edges
            let mut edge = box_(c);
            let n = CUT.len();
            for i in 0..n {
                let j = (i + 1) % n;
                let quad = [outer[i], outer[j], inner[j], inner[i]];
                let m = ((CUT[i].0 + CUT[j].0) / 2.0, (CUT[i].1 + CUT[j].1) / 2.0);
                let lit = -(m.0 * 0.45 + m.1 * 0.9);
                let col = if lit > 0.55 {
                    AMBER[1]
                } else if lit > -0.2 {
                    AMBER[2]
                } else {
                    AMBER[3]
                };
                edge.poly(&quad, col, None);
            }
            out.push(Prop {
                cv: edge,
                z: ball - 0.06,
                a: 0.72,
            });
            // lines, glints, a mosquito, cracks: solid
            let mut line = box_(c);
            for i in 0..n {
                let j = (i + 1) % n;
                line.rod(outer[i], outer[j], 0.35, 0.35, 0.0, [OUT; 3], OUT);
            }
            for i in 0..n {
                let j = (i + 1) % n;
                let m = ((CUT[i].0 + CUT[j].0) / 2.0, (CUT[i].1 + CUT[j].1) / 2.0);
                let col = if m.0 * 0.45 + m.1 * 0.9 < 0.0 {
                    AMBER[0]
                } else {
                    AMBER[3]
                };
                thin(&mut line, inner[i], inner[j], col);
            }
            if soft == 0.0 {
                let g = |x: f64, y: f64| (c.0 + x * half.0, c.1 + y * half.1);
                for (x, w) in [(-0.50, 1.6), (-0.34, 0.8)] {
                    line.poly(
                        &[
                            g(x, -0.66),
                            (g(x, -0.66).0 + w, g(x, -0.66).1),
                            (g(x - 0.16, 0.0).0 + w, g(x - 0.16, 0.0).1),
                            g(x - 0.16, 0.0),
                        ],
                        AMBER[0],
                        None,
                    );
                }
                mosquito(&mut line, g(0.56, -0.56), t);
                for (i, (x, y)) in [(0.52, 0.42), (-0.55, 0.52), (0.34, 0.62)].into_iter().enumerate() {
                    let q = g(x, y);
                    line.disc(q, 1.6 - 0.3 * i as f64, AMBER[1]);
                    line.put(q.0 as i32, q.1 as i32 - 1, AMBER[0]);
                }
                let hits = self.cracks.iter().filter(|x| **x <= t).count();
                for i in 0..hits * 3 {
                    crack(&mut line, c, half, i as u64);
                }
            }
            out.push(Prop::new(line, ball - 0.07));
        }
        // ---- SPLAT, WHACK
        if let Some((ts, q, _)) = self.set {
            let u = (t - ts) / 0.32;
            if (0.0..1.0).contains(&u) {
                let c = vfx::at(cam, q[0], q[1], 0.5);
                let mut cv = Canvas::round(c.s, 80, 70);
                for i in 0..11 {
                    let r = |n: u64| rnd(seed(ts) + i, n);
                    let a = TAU * (i as f64 + 0.7 * r(0)) / 11.0;
                    let d = 24.0 + (26.0 + 22.0 * r(1)) * ease(u);
                    let at = (
                        c.s.0 + d * dmath::cos(a),
                        c.s.1 + 0.6 * d * dmath::sin(a) - 26.0 * u * (1.0 - u) * 2.0,
                    );
                    let r = (4.2 - 3.0 * u) * (0.6 + 0.6 * r(2));
                    cv.disc(at, r + 1.0, OUT);
                    cv.disc(at, r, AMBER[(1 + i % 2) as usize]);
                }
                out.push(Prop::new(cv, c.z - 0.5));
            }
        }
        for &(tw, q) in &self.whacks {
            let u = (t - tw) / 0.14;
            let side = [(q[0] + me[0]) / 2.0, (q[1] + me[1]) / 2.0];
            let c = vfx::at(cam, side[0], side[1], R + 0.3);
            if (0.0..1.0).contains(&u) {
                let mut cv = Canvas::round(c.s, 50, 50);
                star(&mut cv, c.s, 20.0 + 14.0 * u, 9, tw * 7.0, [255, 255, 250]);
                out.push(Prop {
                    cv,
                    z: c.z - 0.6,
                    a: 1.0 - 0.5 * u,
                });
            }
            let c = vfx::at(cam, q[0], q[1], 0.0).s;
            out.extend(slam(
                (c.0, c.1 + 34.0),
                "WHACK!",
                5,
                [255, 250, 190],
                [255, 140, 24],
                t,
                tw,
                0.62,
            ));
        }
        // ---- the pieces
        if let Some((tb, q)) = self.burst
            && set.is_finite()
        {
            let a = t - tb;
            if (0.0..PIECES).contains(&a) {
                let c = vfx::at(cam, q[0], q[1], R);
                let sc = rig_scale(cam, q);
                let mut cv = Canvas::round(c.s, 150, 130);
                for i in 0..13u64 {
                    let r = |n: u64| rnd(seed(tb) + 7 * i, n);
                    let ang = TAU * (i as f64 + 0.5 * r(0)) / 13.0;
                    let v = 120.0 + 120.0 * r(1);
                    let at = (
                        c.s.0 + (18.0 * dmath::cos(ang) + v * a * dmath::cos(ang)) * sc,
                        c.s.1 + (14.0 * dmath::sin(ang) + (0.7 * v * dmath::sin(ang) - 70.0) * a + 300.0 * a * a) * sc,
                    );
                    let big = (if i < 9 { 8.5 } else { 4.0 }) * (0.75 + 0.5 * r(2)) * (1.0 - 0.5 * a / PIECES) * sc;
                    let turn = r(3) * TAU + a * (8.0 * r(4) - 4.0);
                    let sides = 3 + (i % 3) as usize;
                    let pts: Vec<(f64, f64)> = (0..sides)
                        .map(|j| {
                            let b = turn + TAU * j as f64 / sides as f64;
                            let w = big * (0.8 + 0.4 * r(5 + j as u64));
                            (at.0 + w * dmath::cos(b), at.1 + w * dmath::sin(b))
                        })
                        .collect();
                    cv.poly(&pts, AMBER[2], Some(OUT));
                    let small: Vec<_> = pts
                        .iter()
                        .map(|p| (at.0 - 0.6 + (p.0 - at.0) * 0.55, at.1 - 0.9 + (p.1 - at.1) * 0.55))
                        .collect();
                    cv.poly(&small, AMBER[(i % 2) as usize], None);
                }
                out.push(Prop::new(cv, c.z - 1.0));
            }
        }
        out
    }

    /// Where it glows at `t`: a point of the ring and how much.
    pub fn glow(&self, t: f64, foe: W2) -> Option<(W2, f64)> {
        if let Some((tb, q)) = self.burst {
            let u = (t - tb) / 0.35;
            if (0.0..1.0).contains(&u) {
                return Some((q, 0.8 * (1.0 - u)));
            }
        }
        self.at(t, foe).map(|q| (q, 0.22))
    }
}

/// A drop of `r` px round `c` with its tail toward `d`, `long` radii of it.
fn drop(cv: &mut Canvas, c: (f64, f64), r: f64, d: (f64, f64), long: f64) {
    let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
    // (a hanging drop's tail is up)
    let (dx, dy) = if d.1 > 0.0 && d.0 == 0.0 {
        (0.0, -1.0)
    } else {
        (d.0 / l, d.1 / l)
    };
    let tip = (c.0 + dx * r * (1.0 + long), c.1 + dy * r * (1.0 + long));
    cv.rod(c, tip, r, r * 0.12, 0.0, [AMBER[2]; 3], OUT);
    cv.disc(c, r, AMBER[2]);
    cv.disc((c.0 + r * 0.15, c.1 + r * 0.2), r * 0.72, AMBER[3]);
    cv.disc((c.0 - r * 0.05, c.1 - r * 0.05), r * 0.70, AMBER[2]);
    cv.disc((c.0 - r * 0.3, c.1 - r * 0.35), r * 0.32, AMBER[0]);
}

/// A line a pixel wide.
fn thin(cv: &mut Canvas, a: (f64, f64), b: (f64, f64), col: Rgb) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0);
    for i in 0..=n as i32 {
        let u = f64::from(i) / n;
        cv.put(lerp(a.0, b.0, u).floor() as i32, lerp(a.1, b.1, u).floor() as i32, col);
    }
}

/// Crack `i` of the block round `c`: jagged, from its edge inward.
fn crack(cv: &mut Canvas, c: (f64, f64), half: (f64, f64), i: u64) {
    let r = |n: u64| rnd(97 + i * 13, n);
    let a = TAU * (i as f64 * 0.37 + 0.12 * r(0)) + PI;
    let at = |k: f64, w: f64| {
        (
            c.0 + half.0 * k * dmath::cos(a) - half.1 * w * dmath::sin(a),
            c.1 + half.1 * k * dmath::sin(a) + half.1 * w * dmath::cos(a),
        )
    };
    let mut p = at(0.92, 0.0);
    for j in 1..=4u64 {
        let q = at(0.92 - 0.19 * j as f64, 0.24 * (r(j) - 0.5));
        thin(cv, p, q, OUT);
        thin(cv, (p.0, p.1 + 1.0), (q.0, q.1 + 1.0), AMBER[0]);
        if j == 2 {
            let b = at(0.40, 0.34 * (r(7) - 0.5) + 0.2);
            thin(cv, q, b, OUT);
        }
        p = q;
    }
}

/// The mosquito everyone looks for.
fn mosquito(cv: &mut Canvas, c: (f64, f64), _t: f64) {
    let (x, y) = (c.0.round() as i32, c.1.round() as i32);
    let ink = [74, 34, 20];
    for (dx, dy) in [
        (0, 0),
        (1, 0),
        (2, 1),
        (3, 1),
        (-1, 0),
        (-2, 1),
        (-1, 2),
        (0, 3),
        (2, 3),
        (1, 2),
        (3, 3),
    ] {
        cv.put(x + dx, y + dy, ink);
    }
    for (dx, dy) in [(1, -1), (2, -2), (3, -2), (0, -1), (0, -2)] {
        cv.put(x + dx, y + dy, [255, 236, 190]);
    }
}
