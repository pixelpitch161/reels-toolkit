//! A real piece of cloth: a cape cut like a half circle, 19 points across and 11 down, held by its top edge. It is worked out once
//! for a whole fight ([`Sheet::step`], in the look's setup) and drawn from what it was at that moment ([`draw`]): five flat tones
//! of wine, gold lining, a cream-gold hem, ink round it and where it turns over.
//!
//! Its own frame is the picture's: `x` to the right, `y` away from whoever looks, `z` up, in ring units.

use bf_core::dmath::{self, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::scene::to_world;

use super::draw::{GOLD, INK, P2, W2, WHITE, WINE, WINE_EDGE, lerp, put, rnd, round, spans, ss};

/// Points across and down.
pub(super) const NU: usize = 19;
pub(super) const NV: usize = 11;
const N: usize = NU * NV;
/// How long it is, how wide at the top and at the hem.
const LONG: f64 = 1.75;
const TOP: f64 = 0.95;
const HEM: f64 = 3.6;

pub(super) type Points = [V3; N];

/// A place on the ring's floor in the cloth's frame, and back.
pub(super) fn from_ring(q: W2) -> P2 {
    let r = std::f64::consts::FRAC_1_SQRT_2;
    ((q[0] - q[1]) * r, -(q[0] + q[1]) * r)
}

pub(super) fn to_ring(p: P2) -> W2 {
    let r = std::f64::consts::FRAC_1_SQRT_2;
    [(p.0 - p.1) * r, (-p.0 - p.1) * r]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-9);
    a.map(|v| v / l)
}

pub(super) fn mix3(a: V3, b: V3, u: f64) -> V3 {
    std::array::from_fn(|c| lerp(a[c], b[c], u))
}

/// Who holds it, and how.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hold {
    /// The two hands at the ends of its top edge.
    pub(super) a: V3,
    pub(super) b: V3,
    /// How far it is let out: 1 all of it, less when it is gathered over an arm.
    pub(super) open: f64,
    /// How wide its top edge is let out (0 as it is cut, 1 as wide as the hem: over a rope, over a fence).
    pub(super) wide: f64,
    /// Nobody holds it.
    pub(super) free: bool,
    /// The way it is meant to fall from the hands to the hem, how wide it opens on the way (radians), and how firmly it is led there
    /// (a share a second; 0: it hangs as it hangs).
    pub(super) fall: V3,
    pub(super) spread: f64,
    pub(super) lead: f64,
    /// How deep its long folds are led (1: as it hangs).
    pub(super) folds: f64,
    /// A sling round a ball: its middle and how far the cloth is off it.
    pub(super) sling: Option<(V3, f64)>,
}

impl Hold {
    /// Where the point `u` across and `v` down (0 to 1) is meant to be.
    fn goal(&self, u: f64, v: f64) -> V3 {
        let e = sub(self.b, self.a);
        let m = mix3(self.a, self.b, 0.5);
        let f = self.fall;
        let side = if f[0] * e[1] - f[1] * e[0] >= 0.0 { 1.0 } else { -1.0 };
        let th = (u - 0.5) * self.spread * side;
        let (co, si) = (dmath::cos(th), dmath::sin(th));
        let l = LONG * lerp(0.62, 0.96, self.open) * v;
        // (long folds from the hands to the hem)
        let wave = dmath::cos(u * TAU * 3.5);
        let fold = 0.075 * self.folds * v * wave;
        // (deep ones draw the hem in)
        let l = l * (1.0 + 0.05 * (self.folds - 1.0) * wave * v);
        let hung = [
            m[0] + e[0] * (u - 0.5) + (f[0] * co - f[1] * si) * l,
            m[1] + e[1] * (u - 0.5) + (f[0] * si + f[1] * co) * l,
            (m[2] + f[2] * l + fold).max(0.04),
        ];
        let Some((c, r)) = self.sling else { return hung };
        // laid round the ball from below: so far round it along the run and across it, no further than its shoulders
        let back = unit([f[0], f[1], 0.0]);
        let (along, over) = (lerp(-0.80, 1.95, v), (u - 0.5) * 2.0 * 2.05);
        let far = (along * along + over * over).sqrt().max(1e-6);
        let round = far.min(2.08);
        let ruffle = 1.0 + 0.05 * dmath::cos(u * TAU * 4.5) * ss(1.2, 2.0, round);
        let k = dmath::sin(round) * r * ruffle / far;
        let laid = [
            c[0] + (back[0] * along - back[1] * over * side) * k,
            c[1] + (back[1] * along + back[0] * over * side) * k,
            (c[2] - dmath::cos(round) * r).max(0.04),
        ];
        mix3(hung, laid, ss(0.0, 0.35, v))
    }
}

/// A ball it cannot get into: its middle, its radius, how far it moved in this step.
#[derive(Clone, Copy, Debug)]
pub(super) struct Solid {
    pub(super) c: V3,
    pub(super) r: f64,
    pub(super) by: V3,
}

/// The cloth: where its points are and were one step ago.
#[derive(Clone)]
pub(super) struct Sheet {
    pub(super) p: Points,
    q: Points,
}

impl Sheet {
    /// Hanging from two hands.
    pub(super) fn new(h: &Hold) -> Sheet {
        let mut p = [[0.0; 3]; N];
        for (i, q) in p.iter_mut().enumerate() {
            let (u, v) = ((i % NU) as f64 / (NU - 1) as f64, (i / NU) as f64 / (NV - 1) as f64);
            let top = mix3(h.a, h.b, 0.5 + (u - 0.5) * (1.0 + 0.8 * v));
            // (a little to one side, so that the first fold knows where to go)
            *q = [top[0], top[1] - 0.12 * v, (top[2] * (1.0 - v)).max(0.05)];
        }
        Sheet { p, q: p }
    }

    /// Two points held `l` apart, `wa` and `wb` how far each gives.
    fn tie(p: &mut Points, a: usize, b: usize, l: f64, wa: f64, wb: f64) {
        let d = sub(p[b], p[a]);
        let n = dot(d, d).sqrt() + 1e-9;
        let w = wa + wb;
        if w <= 0.0 {
            return;
        }
        let g = (1.0 - l / n) / w;
        for c in 0..3 {
            p[a][c] += d[c] * g * wa;
            p[b][c] -= d[c] * g * wb;
        }
    }

    /// Two points further along the cloth pushed apart when it folds too sharply (never pulled).
    fn stiff(p: &mut Points, a: usize, b: usize, l: f64, k: f64) {
        let d = sub(p[b], p[a]);
        let n2 = dot(d, d);
        let l = l * 0.93;
        if n2 >= l * l {
            return;
        }
        let n = n2.sqrt() + 1e-9;
        let g = (n - l) / n * k * 0.5;
        for c in 0..3 {
            p[a][c] += d[c] * g;
            p[b][c] -= d[c] * g;
        }
    }

    /// `dt` seconds on, in `rounds` rounds of putting every thread back to its length.
    pub(super) fn step(&mut self, dt: f64, h: &Hold, solids: &[Solid], rounds: usize) {
        let was = self.p;
        for j in 0..NV {
            for i in 0..NU {
                let k = j * NU + i;
                let v = sub(self.p[k], self.q[k]);
                let (l, r) = (j * NU + i.saturating_sub(1), j * NU + (i + 1).min(NU - 1));
                let (o, u) = (j.saturating_sub(1) * NU + i, (j + 1).min(NV - 1) * NU + i);
                let n = unit(cross(sub(was[r], was[l]), sub(was[u], was[o])));
                // the air holds it back across its face, not along it
                let push = (dot(v, n) / dt * 3.2).clamp(-120.0, 120.0);
                for c in 0..3 {
                    let g = if c == 2 { -13.0 } else { 0.0 };
                    self.p[k][c] += v[c] * 0.994 + (g - push * n[c]) * dt * dt;
                }
            }
        }
        self.q = was;
        if h.lead > 0.0 {
            let k = 1.0 - dmath::exp(-h.lead * dt);
            for (i, (p, q)) in self.p.iter_mut().zip(self.q.iter_mut()).enumerate() {
                let (u, v) = ((i % NU) as f64 / (NU - 1) as f64, (i / NU) as f64 / (NV - 1) as f64);
                let g = h.goal(u, v);
                for c in 0..3 {
                    let by = (g[c] - p[c]) * k;
                    p[c] += by;
                    q[c] += by * 0.6;
                }
            }
        }
        let pins: &[usize] = if h.free { &[] } else { &[0, NU / 2, NU - 1] };
        let give = |i: usize, j: usize| if j == 0 && pins.contains(&i) { 0.0 } else { 1.0 };
        let let_out = lerp(0.62, 1.0, h.open);
        let gather = lerp(0.36, 1.0, h.open.min(1.0));
        let down = LONG / (NV - 1) as f64 * let_out;
        let across: [f64; NV] = std::array::from_fn(|j| {
            let top = lerp(TOP, HEM * 0.92, h.wide);
            lerp(top, HEM, j as f64 / (NV - 1) as f64) / (NU - 1) as f64 * gather
        });
        for round in 0..rounds {
            for &i in pins {
                self.p[i] = mix3(h.a, h.b, i as f64 / (NU - 1) as f64);
            }
            let p = &mut self.p;
            for (j, &wide) in across.iter().enumerate() {
                for from in 0..2 {
                    for i in (from..NU - 1).step_by(2) {
                        Self::tie(p, j * NU + i, j * NU + i + 1, wide, give(i, j), give(i + 1, j));
                    }
                }
            }
            for i in 0..NU {
                for from in 0..2 {
                    for j in (from..NV - 1).step_by(2) {
                        Self::tie(p, j * NU + i, (j + 1) * NU + i, down, give(i, j), 1.0);
                    }
                }
            }
            if round % 2 == 0 {
                for (j, &wide) in across.iter().enumerate() {
                    for skip in [2, 4] {
                        for i in 0..NU - skip {
                            Self::stiff(p, j * NU + i, j * NU + i + skip, wide * skip as f64, 0.5);
                        }
                    }
                }
                for i in 0..NU {
                    for j in 0..NV - 2 {
                        Self::stiff(p, j * NU + i, (j + 2) * NU + i, down * 2.0, 0.5);
                    }
                }
            }
            for s in solids {
                for q in p.iter_mut() {
                    let d = sub(*q, s.c);
                    let l2 = dot(d, d);
                    if l2 < s.r * s.r {
                        let k = s.r / (l2.sqrt() + 1e-9);
                        for c in 0..3 {
                            q[c] = s.c[c] + d[c] * k;
                        }
                    }
                }
            }
            for q in p.iter_mut() {
                q[2] = q[2].max(0.03);
            }
        }
        for (p, q) in self.p.iter().zip(self.q.iter_mut()) {
            // what lies on the floor drags; what lies on a ball goes along with it
            if p[2] <= 0.035 {
                *q = mix3(*q, *p, 0.15);
            }
            for s in solids {
                let d = sub(*p, s.c);
                if dot(d, d) < (s.r + 0.02) * (s.r + 0.02) {
                    *q = mix3(*q, sub(*p, s.by), 0.25);
                }
            }
        }
        // (whatever happens, it stays a cloth near its fight)
        if self.p.iter().flatten().any(|v| !v.is_finite() || v.abs() > 40.0) {
            *self = Sheet::new(h);
        }
    }
}

// ------------------------------------------------------------------ the picture of it

/// How much finer it is drawn than it is worked out.
const FINE: usize = 3;
const FU: usize = (NU - 1) * FINE + 1;
const FV: usize = (NV - 1) * FINE + 1;

/// A ball it hangs round: its middle and radius on the picture, how deep it lies, and how deep it is painted (a ball in the air
/// is painted over what it flies past).
#[derive(Clone, Copy, Debug)]
pub(super) struct Round {
    pub(super) c: P2,
    pub(super) r: f64,
    pub(super) z: f64,
    pub(super) painted: f64,
}

/// The cloth of one moment, ready to be drawn.
pub(super) struct Shape {
    /// The corners of its little squares on the picture.
    s: Vec<P2>,
    /// Each square: how deep it lies, its colour, whether its wine side shows; `None` where it is torn.
    quads: Vec<Option<(f64, V3, bool)>>,
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
}

/// Every value the mean of its neighbours and itself, `across` times over from side to side and `down` times from top to bottom.
fn smooth(q: &mut [V3], w: usize, h: usize, across: usize, down: usize) {
    for n in 0..across.max(down) {
        for j in (0..h).filter(|_| n < across) {
            let mut last = q[j * w];
            for i in 1..w - 1 {
                let here = q[j * w + i];
                let next = q[j * w + i + 1];
                q[j * w + i] = std::array::from_fn(|c| 0.25 * last[c] + 0.5 * here[c] + 0.25 * next[c]);
                last = here;
            }
        }
        for i in (0..w).filter(|_| n < down) {
            let mut last = q[i];
            for j in 1..h - 1 {
                let here = q[j * w + i];
                let next = q[(j + 1) * w + i];
                q[j * w + i] = std::array::from_fn(|c| 0.25 * last[c] + 0.5 * here[c] + 0.25 * next[c]);
                last = here;
            }
        }
    }
}

/// Where it is torn: `worn` 0 whole, 1 a few holes and a ragged hem, 2 more of them.
fn torn(i: usize, j: usize, worn: u32) -> bool {
    if worn == 0 {
        return false;
    }
    const HOLES: [(f64, f64, f64, u32); 6] = [
        (0.24, 0.62, 0.040, 1),
        (0.70, 0.44, 0.034, 1),
        (0.55, 0.80, 0.046, 2),
        (0.86, 0.74, 0.036, 2),
        (0.12, 0.86, 0.040, 2),
        (0.42, 0.34, 0.026, 2),
    ];
    let (u, v) = ((i as f64 + 0.5) / (FU - 1) as f64, (j as f64 + 0.5) / (FV - 1) as f64);
    for (hu, hv, r, from) in HOLES {
        // (a square is some twice as wide at the hem as it is tall)
        let (dx, dy) = ((u - hu) * 1.5, (v - hv) * 0.9);
        let rough = 0.75 + 0.5 * rnd(17, (i * 31 + j * 7) as u64);
        let more = if worn > from { 1.35 } else { 1.0 };
        if worn >= from && dx * dx + dy * dy < (r * more * rough) * (r * more * rough) {
            return true;
        }
    }
    // the hem: bites out of it
    let bite = rnd(23, (i / 3) as u64);
    let deep = match worn {
        1 if bite > 0.72 => 1.0 + 3.0 * rnd(29, (i / 3) as u64),
        2 if bite > 0.45 => 1.0 + 5.0 * rnd(29, (i / 3) as u64),
        _ => 0.0,
    };
    let edge = (i % 3 == 1) as usize as f64;
    ((FV - 2 - j) as f64) < deep + edge * (deep > 0.0) as usize as f64
}

impl Shape {
    /// The points `pts` as `cam` sees them; `worn` as [`torn`] has it.
    pub(super) fn new(pts: &[[f32; 3]; N], cam: &Cam, worn: u32) -> Shape {
        let mut q = vec![[0.0; 3]; FU * FV];
        for j in 0..FV {
            let (a, v) = ((j / FINE).min(NV - 2), j);
            let v = (v - a * FINE) as f64 / FINE as f64;
            for i in 0..FU {
                let b = (i / FINE).min(NU - 2);
                let u = (i - b * FINE) as f64 / FINE as f64;
                let at = |j: usize, i: usize| pts[j * NU + i].map(f64::from);
                q[j * FU + i] = mix3(
                    mix3(at(a, b), at(a, b + 1), u),
                    mix3(at(a + 1, b), at(a + 1, b + 1), u),
                    v,
                );
            }
        }
        smooth(&mut q, FU, FV, 3, 3);
        let (mu, mv) = (FU - 1, FV - 1);
        let look: V3 = [0.0, -0.6, 0.8];
        let mut wine = vec![false; mu * mv];
        let mut norm = vec![[0.0; 3]; mu * mv];
        for j in 0..mv {
            for i in 0..mu {
                let k = j * FU + i;
                let n = unit(cross(sub(q[k + FU + 1], q[k]), sub(q[k + FU], q[k + 1])));
                let front = dot(n, look) > 0.0;
                wine[j * mu + i] = !front;
                norm[j * mu + i] = if front { n } else { n.map(|v| -v) };
            }
        }
        // (its folds are long: they run from the hands to the hem)
        smooth(&mut norm, mu, mv, 1, 12);
        let light = unit([-0.45, -0.35, 0.82]);
        let world: Vec<V3> = q
            .iter()
            .map(|p| {
                let r = to_ring((p[0], p[1]));
                to_world(r[0], r[1], p[2])
            })
            .collect();
        let seen = cam.to_cam(&world);
        let s = cam.proj(&seen);
        let mut quads = vec![None; mu * mv];
        for j in 0..mv {
            for i in 0..mu {
                if torn(i, j, worn) {
                    continue;
                }
                let k = j * FU + i;
                let z = (seen[k][2] + seen[k + 1][2] + seen[k + FU][2] + seen[k + FU + 1][2]) / 4.0;
                if z < cam.near {
                    continue;
                }
                let lam = dot(unit(norm[j * mu + i]), light);
                let tone = ((lam - 0.30) / 0.145).clamp(0.0, 4.0) as usize;
                let w = wine[j * mu + i];
                let col = match (w, mv - j) {
                    // the hem: gold outside, wine inside
                    (true, 1..=3) => GOLD[(tone + 1).clamp(2, 4)],
                    (false, 1..=3) => WINE[2],
                    // a line of stitches over it
                    (true, 5) if i % 3 == 1 => GOLD[tone.clamp(1, 3)],
                    (true, _) => WINE[tone],
                    (false, _) => GOLD[tone],
                };
                quads[j * mu + i] = Some((z, col, w));
            }
        }
        let fin = s.iter().filter(|p| p.0.is_finite() && p.1.is_finite());
        let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for p in fin {
            lo = (lo.0.min(p.0), lo.1.min(p.1));
            hi = (hi.0.max(p.0), hi.1.max(p.1));
        }
        let (lo, hi) = ((lo.0.max(-80.0), lo.1.max(-80.0)), (hi.0.min(440.0), hi.1.min(720.0)));
        let (x0, y0) = (lo.0.floor() as i64 - 3, lo.1.floor() as i64 - 3);
        Shape {
            s,
            quads,
            x0,
            y0,
            w: (hi.0.ceil() as i64 + 4 - x0).max(1),
            h: (hi.1.ceil() as i64 + 4 - y0).max(1),
        }
    }

    fn i(&self, x: i64, y: i64) -> Option<usize> {
        let (x, y) = (x - self.x0, y - self.y0);
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }

    /// The part `slot` a square `z` deep is in: 0 behind all the balls (`rounds`, far to near), 1 before the first, and so on.
    fn slot(z: f64, rounds: &[Round]) -> usize {
        rounds.iter().filter(|b| z < b.z).count()
    }

    /// Whether there is anything of it in part `slot`.
    pub(super) fn has(&self, slot: usize, rounds: &[Round]) -> bool {
        self.quads.iter().flatten().any(|q| Self::slot(q.0, rounds) == slot)
    }

    /// Draws part `slot` of it. `dark` is how dark the floor is (0 to 1).
    pub(super) fn draw(&self, arr: &mut Img<f32>, slot: usize, rounds: &[Round], dark: f64) {
        let n = (self.w * self.h) as usize;
        // which side shows at each pixel (0 nothing, 1 lining, 2 wine), of this part and of all of it
        let mut mine = vec![0u8; n];
        let mut all = vec![false; n];
        let mut col = vec![[0.0; 3]; n];
        let mut order: Vec<(usize, f64, V3, bool)> = Vec::new();
        let mu = FU - 1;
        let corners = |k: usize| {
            let k = k / mu * FU + k % mu;
            [self.s[k], self.s[k + 1], self.s[k + FU + 1], self.s[k + FU]]
        };
        for (k, q) in self.quads.iter().enumerate() {
            let Some((z, c, w)) = *q else { continue };
            spans(&corners(k), |x, y| {
                if let Some(i) = self.i(x, y) {
                    all[i] = true;
                }
            });
            if Self::slot(z, rounds) == slot {
                order.push((k, z, c, w));
            }
        }
        order.sort_by(|a, b| b.1.total_cmp(&a.1));
        for &(k, _, c, w) in &order {
            spans(&corners(k), |x, y| {
                if let Some(i) = self.i(x, y) {
                    mine[i] = 1 + u8::from(w);
                    col[i] = c;
                }
            });
        }
        // ink: round all of it, where it lies on a ball, and where it turns over
        let on_ball = |x: i64, y: i64| {
            rounds.iter().take(slot).any(|b| {
                let (dx, dy) = (x as f64 + 0.5 - b.c.0, y as f64 + 0.5 - b.c.1);
                dx * dx + dy * dy < b.r * b.r
            })
        };
        let at = |x: i64, y: i64| self.i(x, y).map_or(0, |i| mine[i]);
        const NEXT: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let mut ink: Vec<(i64, i64)> = Vec::new();
        for y in self.y0..self.y0 + self.h {
            for x in self.x0..self.x0 + self.w {
                let Some(i) = self.i(x, y) else { continue };
                if mine[i] == 0 {
                    if NEXT.iter().any(|d| at(x + d.0, y + d.1) != 0) && (!all[i] || on_ball(x, y)) {
                        ink.push((x, y));
                    }
                } else {
                    let turns = [(-1, 0), (0, -1)].iter().any(|d| {
                        let o = at(x + d.0, y + d.1);
                        o != 0 && o != mine[i]
                    });
                    put(arr, x, y, if turns { INK } else { col[i] }, 1.0);
                }
            }
        }
        if dark > 0.0 {
            for &(x, y) in &ink {
                for d in NEXT {
                    let (x, y) = (x + d.0, y + d.1);
                    if self.i(x, y).is_none_or(|i| !all[i]) {
                        put(arr, x, y, WINE_EDGE, 0.9 * dark);
                    }
                }
            }
        }
        for &(x, y) in &ink {
            put(arr, x, y, INK, 1.0);
        }
    }
}

/// What throws its shadow: the cloth's points as polygons in the ring's world.
pub(super) fn casts(pts: &[[f32; 3]; N]) -> Vec<[V3; 4]> {
    let at = |j: usize, i: usize| {
        let p = pts[j * NU + i].map(f64::from);
        let r = to_ring((p[0], p[1]));
        to_world(r[0], r[1], p[2])
    };
    let mut out = Vec::with_capacity(45);
    for j in (0..NV - 1).step_by(2) {
        for i in (0..NU - 1).step_by(2) {
            let (k, l) = ((j + 2).min(NV - 1), (i + 2).min(NU - 1));
            out.push([at(j, i), at(j, l), at(k, l), at(k, i)]);
        }
    }
    out
}

/// A white glove.
pub(super) fn glove(arr: &mut Img<f32>, p: P2) {
    round(p, 4.6, 4.6, |x, y, _| put(arr, x, y, INK, 1.0));
    round(p, 3.6, 3.6, |x, y, _| put(arr, x, y, [214.0, 208.0, 222.0], 1.0));
    round((p.0 - 0.5, p.1 - 0.6), 2.9, 2.8, |x, y, _| put(arr, x, y, WHITE, 1.0));
}

/// A clothes peg on the rope.
pub(super) fn peg(arr: &mut Img<f32>, p: P2) {
    let (x0, y0) = (p.0.round() as i64, p.1.round() as i64);
    for y in -5..=5 {
        for x in -2..=2i64 {
            let edge = x.abs() == 2 || y == -5 || y == 5;
            // (its two legs, and the spring)
            let col = match (x, y) {
                _ if edge => INK,
                (0, 1..=4) => INK,
                (_, -1) => [150.0, 150.0, 170.0],
                (-1, _) => [236.0, 200.0, 140.0],
                _ => [196.0, 150.0, 92.0],
            };
            put(arr, x0 + x, y0 + y, col, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(x: f64) -> Hold {
        Hold {
            a: [x, 0.0, 1.3],
            b: [x + 0.9, 0.0, 1.3],
            open: 1.0,
            wide: 0.0,
            free: false,
            fall: [0.0, -0.5, -0.8],
            spread: 1.4,
            lead: 0.0,
            folds: 1.0,
            sling: None,
        }
    }

    /// The longest thread of it, against how long it is cut.
    fn stretch(s: &Sheet) -> f64 {
        let cut = LONG / (NV - 1) as f64;
        (0..(NV - 1) * NU)
            .map(|k| {
                let d = sub(s.p[k], s.p[k + NU]);
                dot(d, d).sqrt() / cut
            })
            .fold(0.0, f64::max)
    }

    #[test]
    fn it_hangs_still_on_the_floor_and_does_not_stretch() {
        let mut s = Sheet::new(&held(0.0));
        for _ in 0..720 {
            s.step(1.0 / 240.0, &held(0.0), &[], 8);
        }
        assert!(s.p.iter().all(|p| p[2] >= 0.03 && p[2] < 1.6), "{:?}", s.p);
        assert!(stretch(&s) < 1.12, "{}", stretch(&s));
        let was = s.p;
        s.step(1.0 / 240.0, &held(0.0), &[], 8);
        let fastest = was
            .iter()
            .zip(&s.p)
            .map(|(a, b)| dot(sub(*a, *b), sub(*a, *b)).sqrt() * 240.0)
            .fold(0.0, f64::max);
        assert!(fastest < 0.6, "it still moves at {fastest} units a second");
    }

    #[test]
    fn a_whip_and_a_ball_through_it_do_not_tear_it() {
        let mut s = Sheet::new(&held(0.0));
        for i in 0..480 {
            let t = f64::from(i) / 240.0;
            let x = if t < 1.0 { 0.0 } else { ((t - 1.0) * 14.0).min(3.0) };
            let ball = |t: f64| [4.0 - 9.0 * t, -0.4, 0.6];
            let by = sub(ball(t), ball(t - 1.0 / 240.0));
            s.step(
                1.0 / 240.0,
                &held(x),
                &[Solid {
                    c: ball(t),
                    r: 0.66,
                    by,
                }],
                8,
            );
            assert!(s.p.iter().flatten().all(|v| v.is_finite() && v.abs() < 8.0));
        }
        assert!(stretch(&s) < 1.6, "{}", stretch(&s));
    }

    #[test]
    fn the_ring_and_the_picture_agree_on_places() {
        let q = to_ring(from_ring([1.3, -0.4]));
        assert!((q[0] - 1.3).abs() < 1e-12 && (q[1] + 0.4).abs() < 1e-12);
        // near the camera is y down
        assert!(from_ring([1.0, 1.0]).1 < 0.0 && from_ring([1.0, -1.0]).0 > 0.0);
    }
}
