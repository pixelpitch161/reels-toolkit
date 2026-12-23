//! The bass oboe itself, drawn in pixels: whole ([`oboe`], [`shut`]), or taken apart at the joint into a clock's two
//! hands: the blued body with its silver keys and its bulb bell ([`minute`]), and the silver question mark of its crook
//! with the reed on its end ([`hour`]). The ball it came out of is the clock's centre ([`hub`]).
//!
//! Along the instrument everything is measured in ring units from the hinge, across it in pixels, so its keys and rings
//! keep their size at every angle. Midnight blue is black on a dark floor and a hole in a white one, so all of it wears
//! a one-pixel pale edge and an ink line outside that.
//!
//! Points here are `[x, z, y]`: across the screen, down it toward the camera, and up.

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::scene::{AP, to_ring};

use super::kit::{P2, Win, mix, px, ramp, ss};

/// A hand of the clock.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hand {
    /// Its hinge.
    pub hinge: V3,
    /// Where it points: 0 right, more of it turning toward the camera.
    pub bearing: f64,
    /// How much higher its tip is than its hinge.
    pub lift: f64,
    /// Since it jumped, 0 to 1: a glint runs out along it and flashes at its tip.
    pub glint: Option<f64>,
    /// The bearing it came from, while it jumps.
    pub smear: Option<f64>,
}

/// How far the two hands and the whole instrument reach, in units.
pub(super) const MINUTE: f64 = 3.20;
pub(super) const HOUR: f64 = 2.30;
pub(super) const WHOLE: f64 = 3.38;

/// The blued wood, the silver, the cane of the reed, each dark to bright; the red thread that ties the reed.
const BLUE: [V3; 5] = [
    [13.0, 15.0, 50.0],
    [22.0, 31.0, 86.0],
    [35.0, 51.0, 128.0],
    [58.0, 82.0, 176.0],
    [136.0, 166.0, 240.0],
];
const SILVER: [V3; 5] = [
    [34.0, 40.0, 70.0],
    [82.0, 98.0, 142.0],
    [146.0, 166.0, 208.0],
    [208.0, 221.0, 247.0],
    [255.0, 255.0, 255.0],
];
const CANE: [V3; 4] = [
    [96.0, 60.0, 40.0],
    [150.0, 106.0, 62.0],
    [208.0, 168.0, 104.0],
    [240.0, 212.0, 150.0],
];
const THREAD: [V3; 2] = [[126.0, 62.0, 196.0], [172.0, 116.0, 232.0]];
const EDGE: V3 = [198.0, 214.0, 248.0];
const INK: V3 = [12.0, 11.0, 30.0];
const MOUTH: V3 = [8.0, 7.0, 20.0];
const WHITE: V3 = [255.0, 255.0, 255.0];
/// The hours round the empty ball, and the ink round its hub.
const HOURS: V3 = [250.0, 226.0, 150.0];
const RING: V3 = [14.0, 13.0, 46.0];

/// The way to the light: up on the left of the screen, and out of it.
const LIGHT: V3 = [-0.502, -0.623, 0.600];
/// How much of the light is left in its shadow on the canvas.
const SHADE: f64 = 0.55;

/// The crook as the hour hand: points along it and across it, from its socket round the curl to the reed.
const CROOK: [(f64, f64); 13] = [
    (1.02, 0.0),
    (1.18, 0.0),
    (1.34, 0.03),
    (1.50, 0.13),
    (1.64, 0.25),
    (1.80, 0.325),
    (1.97, 0.315),
    (2.11, 0.225),
    (2.19, 0.08),
    (2.19, -0.09),
    (2.11, -0.225),
    (1.98, -0.305),
    (1.84, -0.33),
];
/// Points the crook's curve is drawn through.
const CURVE: usize = 40;
/// Whole, the crook sits on the body's thin end the other way round: `SEAT` less its distance along the hour hand.
const SEAT: f64 = 2.02;
/// How far the whole instrument is drawn back through the ball that carries it, so that it sticks out on both sides.
const CARRY: f64 = -1.35;
/// The far end of the crook on the whole instrument, on the body's own scale.
const TOP: f64 = MINUTE - WHOLE;

/// Where the instrument lies on the screen: the pixel at the start of its scale, a unit along it and a unit across it in
/// pixels, and how its shadow on the canvas is moved off it at the start and a unit further.
struct Rule {
    o: P2,
    e: P2,
    n: P2,
    fall: [P2; 2],
}

impl Rule {
    /// The rule through `a`, with `b` at `len` units along it; `side` turns what is across it over.
    fn new(cam: &Cam, a: V3, b: V3, len: f64, side: f64) -> Rule {
        let at = |q: V3| px(cam, q[0], q[1], q[2]).0;
        let (o, p) = (at(a), at(b));
        let e = ((p.0 - o.0) / len, (p.1 - o.1) / len);
        let unit = dmath::hypot(e.0, e.1).max(1e-6);
        // seen end on it keeps its width
        let wide = side * unit.max(30.0) / unit;
        // the shadow lies under it, a little to the right
        let fall = |q: V3, s: P2| {
            let g = px(cam, q[0] + 0.19 * q[2], q[1] + 0.12 * q[2], 0.0).0;
            (g.0 - s.0, g.1 - s.1)
        };
        let (f0, f1) = (fall(a, o), fall(b, p));
        Rule {
            o,
            e,
            n: (-e.1 * wide, e.0 * wide),
            fall: [f0, ((f1.0 - f0.0) / len, (f1.1 - f0.1) / len)],
        }
    }

    fn at(&self, along: f64, across: f64) -> P2 {
        (
            self.o.0 + self.e.0 * along + self.n.0 * across,
            self.o.1 + self.e.1 * along + self.n.1 * across,
        )
    }

    /// `along` units along it and `w` pixels off its middle toward the light.
    fn off(&self, along: f64, w: f64) -> P2 {
        let unit = dmath::hypot(self.e.0, self.e.1).max(1e-6);
        let n = (-self.e.1 / unit, self.e.0 / unit);
        let lit = if n.0 * LIGHT[0] + n.1 * LIGHT[1] > 0.0 { w } else { -w };
        let p = self.at(along, 0.0);
        (p.0 + n.0 * lit, p.1 + n.1 * lit)
    }

    /// How far along it a pixel is, and how far across it, in pixels.
    fn of(&self, x: f64, y: f64) -> (f64, f64) {
        let l2 = (self.e.0 * self.e.0 + self.e.1 * self.e.1).max(1e-9);
        let d = (x - self.o.0, y - self.o.1);
        (
            (d.0 * self.e.0 + d.1 * self.e.1) / l2,
            (d.1 * self.e.0 - d.0 * self.e.1) / l2.sqrt(),
        )
    }
}

/// What a pixel of the layer holds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Cel {
    #[default]
    Empty,
    /// The pale edge.
    Edge,
    Paint(V3),
}

/// The instrument before it is laid on the picture, in a window of the screen.
struct Layer {
    x0: i64,
    y0: i64,
    w: usize,
    h: usize,
    cels: Vec<Cel>,
}

impl Layer {
    /// An empty one round these points, with room for the widest part.
    fn round(pts: &[P2]) -> Layer {
        const ROOM: f64 = 24.0;
        let lo = |f: fn(&P2) -> f64, top: usize| {
            let v = pts.iter().map(f).fold(f64::MAX, f64::min) - ROOM;
            v.clamp(0.0, top as f64) as i64
        };
        let hi = |f: fn(&P2) -> f64, top: usize| {
            let v = pts.iter().map(f).fold(f64::MIN, f64::max) + ROOM;
            v.clamp(0.0, top as f64) as i64
        };
        let (x0, y0) = (lo(|p| p.0, W), lo(|p| p.1, H));
        let (w, h) = ((hi(|p| p.0, W) - x0) as usize, (hi(|p| p.1, H) - y0) as usize);
        Layer {
            x0,
            y0,
            w,
            h,
            cels: vec![Cel::Empty; w * h],
        }
    }

    fn get(&self, x: i64, y: i64) -> Cel {
        let (x, y) = (x - self.x0, y - self.y0);
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return Cel::Empty;
        }
        self.cels[y as usize * self.w + x as usize]
    }

    /// Calls `f` for every pixel within `r` of the box round `pts` (its middle, its number, and what it holds).
    fn each(&mut self, pts: &[P2], r: f64, mut f: impl FnMut(f64, f64, usize, &mut Cel)) {
        let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for p in pts {
            lo = (lo.0.min(p.0), lo.1.min(p.1));
            hi = (hi.0.max(p.0), hi.1.max(p.1));
        }
        let cut = |v: f64, from: i64, n: usize| ((v - from as f64).clamp(0.0, n as f64)) as usize;
        let (xa, xb) = (cut(lo.0 - r, self.x0, self.w), cut(hi.0 + r + 2.0, self.x0, self.w));
        let (ya, yb) = (cut(lo.1 - r, self.y0, self.h), cut(hi.1 + r + 2.0, self.y0, self.h));
        for y in ya..yb {
            for x in xa..xb {
                let at = (x as f64 + self.x0 as f64, y as f64 + self.y0 as f64);
                let n = y * self.w + x;
                f(at.0, at.1, n, &mut self.cels[n]);
            }
        }
    }

    /// A round tube through `pts`, `r` pixels to each side at each of them, lit from the upper left; `ends` rounds its
    /// two ends and closes its pale edge round them.
    fn tube(&mut self, pts: &[P2], r: &[f64], tones: &[V3], ends: bool) {
        let last = pts.len() - 1;
        let most = r.iter().copied().fold(0.0, f64::max);
        // the nearest point of the line to every pixel near it: how far, which way, how far along
        let mut near = vec![(f64::MAX, (0.0, 0.0), 0.0); self.cels.len()];
        for (i, q) in pts.windows(2).enumerate() {
            let d = (q[1].0 - q[0].0, q[1].1 - q[0].1);
            let l2 = d.0 * d.0 + d.1 * d.1 + 1e-9;
            self.each(q, most + 1.5, |x, y, n, _| {
                let (rx, ry) = (x - q[0].0, y - q[0].1);
                let u = ((rx * d.0 + ry * d.1) / l2).clamp(0.0, 1.0);
                let o = (rx - u * d.0, ry - u * d.1);
                let l = o.0 * o.0 + o.1 * o.1;
                if l < near[n].0 {
                    near[n] = (l, o, i as f64 + u);
                }
            });
        }
        self.each(pts, most + 1.5, |x, y, n, cel| {
            let (d, o, s) = near[n];
            if d == f64::MAX || (!ends && (s < 1e-6 || s > last as f64 - 1e-6)) {
                return;
            }
            let d = d.sqrt();
            let i = (s.floor() as usize).min(last - 1);
            let r = r[i] + (r[i + 1] - r[i]) * (s - i as f64);
            if d < r {
                let nz = (1.0 - d * d / (r * r)).sqrt();
                let lit = (o.0 * LIGHT[0] + o.1 * LIGHT[1]) / r + nz * LIGHT[2];
                *cel = Cel::Paint(ramp(tones, lit * 0.98 + 0.02, x as usize, y as usize, 0.3));
            } else if d < r + 1.05 && *cel == Cel::Empty {
                *cel = Cel::Edge;
            }
        });
    }

    /// A silver key: a little round cup in its own ink.
    fn key(&mut self, c: P2, r: f64) {
        self.each(&[c], r + 1.5, |x, y, _, cel| {
            let (dx, dy) = (x - c.0, y - c.1);
            let d = dmath::hypot(dx, dy);
            if d < r {
                let lit = (dx * LIGHT[0] + dy * LIGHT[1]) / r * 0.55 + 0.62;
                *cel = Cel::Paint(ramp(&SILVER, lit, x as usize, y as usize, 0.0));
            } else if d < r + 0.9 {
                *cel = Cel::Paint(INK);
            }
        });
    }

    /// A line one pixel wide.
    fn wire(&mut self, a: P2, b: P2, col: V3) {
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0);
        for i in 0..=n as i64 {
            let u = i as f64 / n;
            let (x, y) = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
            let (x, y) = (x.round() as i64 - self.x0, y.round() as i64 - self.y0);
            if x >= 0 && y >= 0 && x < self.w as i64 && y < self.h as i64 {
                self.cels[y as usize * self.w + x as usize] = Cel::Paint(col);
            }
        }
    }

    /// Lays it on the picture: its shadow on the canvas, the ink round it, itself. `glint` is where the light running
    /// along it is, on the rule's scale; `dim` how bright it is (1 as it is).
    fn lay(&self, fr: &mut Img<f32>, cam: &Cam, rule: &Rule, glint: Option<f64>, dim: f64) {
        self.shadow(fr, cam, rule);
        let n4 = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        for y in self.y0..self.y0 + self.h as i64 {
            for x in self.x0..self.x0 + self.w as i64 {
                let col = match self.get(x, y) {
                    Cel::Empty if n4.iter().any(|d| self.get(x + d.0, y + d.1) != Cel::Empty) => INK,
                    Cel::Empty => continue,
                    Cel::Edge => EDGE.map(|c| c * dim),
                    Cel::Paint(c) => {
                        let mut c = c.map(|c| c * dim);
                        if let Some(g) = glint {
                            let (s, w) = rule.of(x as f64, y as f64);
                            let d = s + w * 0.012 - g;
                            if d.abs() < 0.045 {
                                c = WHITE;
                            } else if (d + 0.11).abs() < 0.02 {
                                c = mix(c, WHITE, 0.5);
                            }
                        }
                        c
                    }
                };
                put(fr, x, y, col);
            }
        }
    }

    /// Where it is not empty.
    fn each_cel(&self) -> impl Iterator<Item = (i64, i64)> {
        let at = |i: usize| (self.x0 + (i % self.w) as i64, self.y0 + (i / self.w) as i64);
        let full = self.cels.iter().enumerate().filter(|c| *c.1 != Cel::Empty);
        full.map(move |c| at(c.0))
    }

    /// Its shadow, where the canvas is under it.
    fn shadow(&self, fr: &mut Img<f32>, cam: &Cam, rule: &Rule) {
        let [f0, f1] = rule.fall;
        let down = f0.1.max(f0.1 + f1.1 * 4.0).max(0.0);
        let left = f0.0.max(f0.0 + f1.0 * 4.0).max(0.0);
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        // how far it goes to each side of the rule, and the line its shadow lies along
        let wide = self
            .each_cel()
            .map(|(x, y)| rule.of(x as f64, y as f64).1.abs())
            .fold(0.0, f64::max)
            + 3.0;
        let way = (rule.e.0 + f1.0, rule.e.1 + f1.1);
        let long = dmath::hypot(way.0, way.1).max(1e-6);
        for y in self.y0..(self.y0 + self.h as i64 + down as i64).min(H as i64) {
            for x in self.x0..(self.x0 + self.w as i64 + left as i64).min(W as i64) {
                let off = (x as f64 - rule.o.0 - f0.0, y as f64 - rule.o.1 - f0.1);
                if (off.1 * way.0 - off.0 * way.1).abs() > wide * long || self.get(x, y) != Cel::Empty {
                    continue;
                }
                // what throws its shadow here: the fall changes slowly along the rule, so two steps find it
                let (mut sx, mut sy) = (x as f64 - f0.0, y as f64 - f0.1);
                for _ in 0..3 {
                    let s = rule.of(sx, sy).0;
                    (sx, sy) = (x as f64 - f0.0 - f1.0 * s, y as f64 - f0.1 - f1.1 * s);
                }
                if self.get(sx.round() as i64, sy.round() as i64) != Cel::Empty {
                    xs.push(x as f64);
                    ys.push(y as f64);
                }
            }
        }
        if xs.is_empty() {
            return;
        }
        let (gx, gz, _) = cam.ground_hit(&xs, &ys, 0.0);
        for i in 0..xs.len() {
            let (a, b) = to_ring(gx[i], gz[i]);
            if a.abs() < AP && b.abs() < AP {
                let at = fr.at(xs[i] as usize, ys[i] as usize);
                for v in &mut fr.data[at..at + 3] {
                    *v *= SHADE as f32;
                }
            }
        }
    }

    /// The body: a cone, thin at the joint, with its silver rings, the rod and its posts on the lit side, the six key
    /// cups, a lever out to the side, the low key, and the bulb bell with its lip and its dark mouth. `s0` is where on
    /// the rule its scale starts, `from` where it begins.
    fn body(&mut self, rule: &Rule, s0: f64, from: f64) {
        let at = |s: f64| rule.at(s + s0, 0.0);
        let run = |a: f64, b: f64, n: usize| (0..n).map(move |i| a + (b - a) * i as f64 / (n - 1) as f64);
        let s: Vec<f64> = run(from, 2.64, 8).collect();
        let r: Vec<f64> = s
            .iter()
            .map(|s| 3.1 + 1.1 * ((s - 0.8) / 1.84).clamp(0.0, 1.0))
            .collect();
        self.tube(&s.iter().map(|&s| at(s)).collect::<Vec<_>>(), &r, &BLUE, false);
        // the bulb: a pear
        let s: Vec<f64> = run(2.60, 3.13, 15).collect();
        let r: Vec<f64> = s
            .iter()
            .map(|s| {
                let u = ((s - 2.60) / 0.53).clamp(0.0, 1.0);
                let round = dmath::sin(PI * dmath::pow(u, 1.12)).max(0.0);
                4.3 + 5.1 * dmath::pow(round, 0.85) * (1.0 - 0.12 * u)
            })
            .collect();
        self.tube(&s.iter().map(|&s| at(s)).collect::<Vec<_>>(), &r, &BLUE, false);
        self.tube(&[at(3.11), at(3.195)], &[5.8, 6.2], &SILVER, false);
        // the dark mouth, seen edge on
        let m = at(3.20);
        self.each(&[m], 6.0, |x, y, _, cel| {
            let (s, w) = rule.of(x, y);
            let along = (s - s0 - 3.20) * dmath::hypot(rule.e.0, rule.e.1);
            if (along / 1.6) * (along / 1.6) + (w / 4.4) * (w / 4.4) < 1.0 {
                *cel = Cel::Paint(MOUTH);
            }
        });
        for (s, r, long) in [(0.84, 4.6, 0.10), (1.72, 4.8, 0.075), (2.60, 5.6, 0.075)] {
            if s >= from - 0.05 {
                self.tube(&[at(s - long / 2.0), at(s + long / 2.0)], &[r, r], &SILVER, false);
            }
        }
        for i in 0..6 {
            let c = rule.off(1.06 + 0.27 * f64::from(i) + s0, 2.4);
            self.each(&[c], 1.2, |x, y, _, cel| {
                if dmath::hypot(x - c.0, y - c.1) < 1.1 {
                    *cel = Cel::Paint(SILVER[1]);
                }
            });
        }
        self.wire(rule.off(1.02 + s0, 2.4), rule.off(2.54 + s0, 2.4), SILVER[3]);
        for s in [1.17, 1.35, 1.53, 1.92, 2.10, 2.28] {
            self.key(rule.off(s + s0, -0.5), 2.35);
        }
        let lever = rule.off(1.80 + s0, -6.2);
        self.wire(rule.off(1.74 + s0, -3.0), lever, SILVER[2]);
        self.key(lever, 1.9);
        self.key(rule.off(2.47 + s0, -4.4), 2.9);
    }

    /// The crook: `place` puts a point of the hour hand's scale on the rule's. `socket` draws the wood it plugs into.
    fn crook(&mut self, rule: &Rule, place: impl Fn(f64) -> f64, socket: bool) {
        let q: Vec<P2> = (0..CURVE)
            .map(|i| {
                let (s, w) = curl(i as f64 / (CURVE - 1) as f64);
                rule.at(place(s), w)
            })
            .collect();
        let r: Vec<f64> = (0..CURVE).map(|i| 4.0 - i as f64 / (CURVE - 1) as f64).collect();
        // the reed hangs from the end of the curl
        let (a, b) = (q[CURVE - 1], q[CURVE - 4]);
        let l = dmath::hypot(a.0 - b.0, a.1 - b.1).max(1e-6);
        let d = ((a.0 - b.0) / l, (a.1 - b.1) / l);
        let past = |k: f64| (a.0 + d.0 * k, a.1 + d.1 * k);
        self.tube(&[past(-1.0), past(4.0)], &[2.3, 2.0], &THREAD, false);
        self.tube(&[past(3.6), past(8.0), past(11.5)], &[1.8, 2.4, 3.0], &CANE, false);
        self.tube(&q, &r, &SILVER, true);
        let at = |s: f64| rule.at(place(s), 0.0);
        if socket {
            self.tube(&[at(0.80), at(1.0)], &[4.6, 4.4], &BLUE, false);
        }
        self.tube(&[at(1.0), at(1.075)], &[5.4, 5.4], &SILVER, false);
    }
}

/// The crook's curve at `u`, 0 its socket, 1 the reed's end: along the hour hand and across it.
fn curl(u: f64) -> (f64, f64) {
    let last = CROOK.len() as i64 - 1;
    let s = u.clamp(0.0, 1.0) * (last as f64 - 1e-4);
    let (i, f) = (s.floor() as i64, s - s.floor());
    let g = |k: i64| CROOK[(i + k).clamp(0, last) as usize];
    let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
    let spline = |a: f64, b: f64, c: f64, d: f64| {
        0.5 * (2.0 * b
            + (c - a) * f
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
            + (3.0 * b - a - 3.0 * c + d) * f * f * f)
    };
    (spline(a.0, b.0, c.0, d.0), spline(a.1, b.1, c.1, d.1))
}

fn put(fr: &mut Img<f32>, x: i64, y: i64, col: V3) {
    if x >= 0 && y >= 0 && x < W as i64 && y < H as i64 {
        let at = fr.at(x as usize, y as usize);
        fr.data[at..at + 3].copy_from_slice(&col.map(|v| v as f32));
    }
}

/// A four-pointed flash, `r` pixels long.
fn flash(fr: &mut Img<f32>, c: P2, r: f64) {
    let (cx, cy, n) = (c.0.round() as i64, c.1.round() as i64, r.round() as i64);
    for i in -n..=n {
        let fat = i64::from((i.abs() as f64) < r * 0.35);
        for j in -fat..=fat {
            put(fr, cx + i, cy + j, WHITE);
            put(fr, cx + j, cy + i, WHITE);
        }
    }
}

/// Where hand `h` is `s` units out.
fn reach(h: &Hand, s: f64) -> V3 {
    [
        h.hinge[0] + s * dmath::cos(h.bearing),
        h.hinge[1] + s * dmath::sin(h.bearing),
        h.hinge[2] + h.lift * s / MINUTE,
    ]
}

/// The jump: two hard slices of its pale edge over the outer half of the way it came.
fn smear(fr: &mut Img<f32>, cam: &Cam, h: &Hand, len: f64) {
    let Some(from) = h.smear else {
        return;
    };
    let turn = h.bearing - from;
    if turn.abs() < 0.03 {
        return;
    }
    for (k0, k1, solid) in [(0.0, 0.5, 0.20), (0.5, 1.0, 0.42)] {
        let back = |k: f64| Hand {
            bearing: from + turn * k,
            ..*h
        };
        let inner = len * (0.72 - 0.17 * k1);
        let ks = |i: i32| k0 + (k1 - k0) * f64::from(i) / 6.0;
        let mut pts: Vec<P2> = Vec::new();
        for (s, i) in (0..=6).map(|i| (len, i)).chain((0..=6).rev().map(|i| (inner, i))) {
            let q = reach(&back(ks(i)), s);
            pts.push(px(cam, q[0], q[1], q[2]).0);
        }
        fill(fr, &pts, EDGE, solid);
    }
}

/// A polygon's pixels, mixed `solid` toward `col`.
fn fill(fr: &mut Img<f32>, pts: &[P2], col: V3, solid: f64) {
    let ya = pts.iter().map(|p| p.1).fold(f64::MAX, f64::min).max(0.0).ceil() as usize;
    let yb = pts.iter().map(|p| p.1).fold(f64::MIN, f64::max).min(H as f64 - 1.0);
    if yb < 0.0 {
        return;
    }
    for y in ya..=yb as usize {
        let yy = y as f64;
        let mut cuts: Vec<f64> = (0..pts.len())
            .filter_map(|i| {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                ((a.1 <= yy) != (b.1 <= yy)).then(|| a.0 + (yy - a.1) * (b.0 - a.0) / (b.1 - a.1))
            })
            .collect();
        cuts.sort_by(f64::total_cmp);
        for c in cuts.as_chunks::<2>().0 {
            let (xa, xb) = (c[0].ceil().max(0.0) as usize, c[1].floor().min(W as f64 - 1.0));
            if xb < 0.0 {
                continue;
            }
            for x in xa..=xb as usize {
                let at = fr.at(x, y);
                for (v, c) in fr.data[at..at + 3].iter_mut().zip(col) {
                    *v = (f64::from(*v) * (1.0 - solid) + c * solid) as f32;
                }
            }
        }
    }
}

/// One hand: its smear, itself, and the glint's flash at its tip.
fn hand(fr: &mut Img<f32>, cam: &Cam, h: &Hand, len: f64, side: f64, paint: impl Fn(&mut Layer, &Rule)) {
    smear(fr, cam, h, len);
    let rule = Rule::new(cam, h.hinge, reach(h, len), len, side);
    let mut lay = Layer::round(&[rule.at(0.6, 0.0), rule.at(len, 0.0)]);
    paint(&mut lay, &rule);
    let glint = h.glint.filter(|g| (0.0..1.0).contains(g));
    lay.lay(fr, cam, &rule, glint.map(|g| 0.8 + (len - 0.8) * g / 0.6), 1.0);
    if let Some(g) = glint.filter(|&g| g > 0.5) {
        flash(fr, rule.at(len, 0.0), 9.0 * (1.0 - (g - 0.5) * 1.6).max(0.2));
    }
}

/// The box on the frame that what is drawn between these points may touch, with its shadow.
pub(super) fn room(cam: &Cam, pts: impl IntoIterator<Item = V3>) -> Win {
    let on = |q: V3| [q, [q[0] + 0.19 * q[2], q[1] + 0.12 * q[2], 0.0]].map(|q| px(cam, q[0], q[1], q[2]).0);
    Win::round(pts.into_iter().flat_map(on), 34.0)
}

/// [`room`] for the hand `h`, `len` long, and its smear.
pub(super) fn hand_room(cam: &Cam, h: &Hand, len: f64) -> Win {
    let from = h.smear.unwrap_or(h.bearing);
    let tip = |i: i32| Hand {
        bearing: from + (h.bearing - from) * f64::from(i) / 8.0,
        ..*h
    };
    room(cam, (0..=8).map(|i| reach(&tip(i), len)).chain([h.hinge]))
}

/// [`room`] for the hands as they are put together ([`shut`]), from any side.
pub(super) fn shut_room(cam: &Cam, hinge: V3) -> Win {
    let end = |i: i32| {
        let a = f64::from(i) * PI / 6.0;
        [
            hinge[0] + MINUTE * dmath::cos(a),
            hinge[1] + MINUTE * dmath::sin(a),
            hinge[2],
        ]
    };
    room(cam, (0..12).map(end))
}

/// The minute hand: the body and its bulb bell, [`MINUTE`] long.
pub(super) fn minute(fr: &mut Img<f32>, cam: &Cam, h: &Hand) {
    hand(fr, cam, h, MINUTE, 1.0, |lay, rule| lay.body(rule, 0.0, 0.80));
}

/// The hour hand: the crook, a silver question mark whose dot is the ball, [`HOUR`] long.
pub(super) fn hour(fr: &mut Img<f32>, cam: &Cam, h: &Hand) {
    hand(fr, cam, h, HOUR, -1.0, |lay, rule| lay.crook(rule, |s| s, true));
}

/// The two hands shut along one `bearing` from the `hinge`, `lift` higher at the tip, and put together. At `seat` 0 the
/// crook lies under the body as at twelve o'clock; then it swings on round the hub to the other side, and at 1 it is
/// seated in the body's thin end: the whole bass oboe, held in the middle by the ball at the hinge, the crook out on one
/// side of it and the bell on the other.
pub(super) fn shut(fr: &mut Img<f32>, cam: &Cam, hinge: V3, bearing: f64, lift: f64, seat: f64) {
    let h = Hand {
        hinge,
        bearing,
        lift,
        glint: None,
        smear: None,
    };
    let (swing, slide) = (ss(0.0, 0.65, seat), ss(0.55, 1.0, seat));
    if slide >= 1.0 {
        let (a, b) = (reach(&h, CARRY + TOP), reach(&h, CARRY + MINUTE));
        oboe(fr, cam, a, b);
        return;
    }
    // the crook goes in as far as the body comes back
    let into = SEAT + CARRY;
    let q = Hand {
        bearing: bearing - PI * swing,
        smear: (swing > 0.0 && swing < 1.0).then_some(bearing - PI * (swing - 0.12).max(0.0)),
        lift: lift * (1.0 - 2.0 * swing),
        ..h
    };
    hand(fr, cam, &q, HOUR, -1.0, |lay, rule| {
        lay.crook(rule, |s| s - into * slide, true)
    });
    hand(fr, cam, &h, MINUTE, 1.0, |lay, rule| {
        lay.body(rule, CARRY * slide, 0.80);
    });
}

/// The whole instrument between any two points in the air, the top of its crook at `crook_end` and the mouth of its bell
/// at `bell_end`: [`WHOLE`] apart it has its true length. The crook curls over on the left of the way to the bell.
pub(super) fn oboe(fr: &mut Img<f32>, cam: &Cam, crook_end: V3, bell_end: V3) {
    oboe_in(fr, cam, crook_end, bell_end, 1.0, 1.0);
}

/// [`oboe`] with the crook curling to the left (`side` 1) or the right (-1), in a room `dim` of its brightness.
pub(super) fn oboe_in(fr: &mut Img<f32>, cam: &Cam, crook_end: V3, bell_end: V3, side: f64, dim: f64) {
    // the rule runs from the crook's end, on the body's scale less TOP
    let rule = Rule::new(cam, crook_end, bell_end, WHOLE, side);
    let mut lay = Layer::round(&[rule.at(0.0, 0.0), rule.at(WHOLE, 0.0)]);
    lay.crook(&rule, |s| SEAT - s - TOP, false);
    lay.body(&rule, -TOP, 1.0);
    lay.lay(fr, cam, &rule, None, dim);
}

/// The empty ball's face: a silver hub and twelve pale gold hours round the glass, the longest at noon.
pub(super) fn hub(fr: &mut Img<f32>, cam: &Cam, at: [f64; 2], y: f64, noon: f64) {
    let (c, _) = px(cam, at[0], at[1], y);
    let (rim, _) = px(cam, at[0] + 0.48, at[1], y);
    let r = rim.0 - c.0;
    for i in 0..12 {
        let a = noon + f64::from(i) * PI / 6.0;
        let long = if i == 0 {
            6
        } else if i % 3 == 0 {
            4
        } else {
            2
        };
        for j in 0..long {
            let r = r - f64::from(j);
            put(
                fr,
                (c.0 + r * dmath::cos(a)) as i64,
                (c.1 + r * dmath::sin(a)) as i64,
                HOURS,
            );
        }
    }
    for dy in -5..=5_i32 {
        for dx in -5..=5_i32 {
            let d = f64::from(dx * dx + dy * dy).sqrt();
            let col = if d > 5.2 {
                continue;
            } else if d > 4.2 {
                RING
            } else {
                // lit from the upper left
                let v = 0.5 - f64::from(dx + dy) / 11.0;
                if d < 1.2 {
                    SILVER[0]
                } else if v > 0.75 {
                    WHITE
                } else if v > 0.4 {
                    [214.0, 226.0, 250.0]
                } else {
                    [120.0, 138.0, 184.0]
                }
            };
            put(fr, (c.0 + f64::from(dx)) as i64, (c.1 + f64::from(dy)) as i64, col);
        }
    }
}
