//! The road in the picture: a row of its keys comes off the rope as a roll, flies to its feet and rolls out through the ring in
//! front of it, bend after bend; and when the tune is over it is rolled up behind it, back to the rope. And the few keys that
//! come up out of the floor under it wherever it stamps.

use bf_core::dmath;
use bf_picture::camera::Cam;
use bf_picture::img::Img;

use super::super::keys;
use super::board::*;
use super::read::{Data, Road, Round, sour};
use super::rows::THICK;

/// The ring's axes on the screen: to the right, and toward the camera.
const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
const X: W2 = [S2, -S2];
const Z: W2 = [S2, S2];

/// Half as deep as a key is; a black one: half its width, how far it comes in from the one side, how much higher it is.
const HALF: f64 = 0.62;
const BW: f64 = 0.14;
const BD: f64 = 0.72;
const BH: f64 = 0.2;
/// A bend this sharp (one over its radius) has its black keys on the outside.
const SHARP: f64 = 0.8;
/// Seconds the roll takes from the rope to its feet, how many keys ahead of it the road lies, and seconds it takes to be
/// rolled up.
const COMES: f64 = 0.42;
const AHEAD: f64 = 8.0;
const GOES: f64 = 0.42;
/// Of a long road only this many keys lie there.
const KEPT: f64 = 21.0;

fn add(a: W2, b: W2, k: f64) -> W2 {
    [a[0] + k * b[0], a[1] + k * b[1]]
}

fn dot(a: W2, b: W2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

impl Road {
    /// The place `u` keys along it.
    fn at(&self, u: f64) -> W2 {
        let last = self.pts.len() - 1;
        let u = u.clamp(0.0, last as f64);
        let i = (u as usize).min(last - 1);
        let q = lerp2(
            (self.pts[i][0], self.pts[i][1]),
            (self.pts[i + 1][0], self.pts[i + 1][1]),
            u - i as f64,
        );
        [q.0, q.1]
    }

    /// Along it and across it at `u` (across: to the side of the black keys).
    fn axes(&self, u: f64) -> (W2, W2) {
        let (a, b) = (self.at(u - 0.5), self.at(u + 0.5));
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = dot(d, d).sqrt().max(1e-6);
        let t = [d[0] / l, d[1] / l];
        (t, [-t[1] * self.side, t[0] * self.side])
    }

    /// Which side of it the black keys are on: the far one, for most of the way, or the outside of a sharp bend.
    pub(super) fn sided(mut self) -> Road {
        self.side = 1.0;
        let n = self.pts.len();
        let far: f64 = (0..n).map(|i| dot(self.axes(i as f64).1, Z)).sum();
        // (in a sharp bend they have room only on its outside)
        let bend = (1..n - 1)
            .map(|i| {
                let ((a, _), (b, _)) = (self.axes(i as f64 - 0.5), self.axes(i as f64 + 0.5));
                let (p, q) = (self.pts[i - 1], self.pts[i + 1]);
                let long = 0.5 * dot([q[0] - p[0], q[1] - p[1]], [q[0] - p[0], q[1] - p[1]]).sqrt();
                (a[0] * b[1] - a[1] * b[0]) / long.max(1e-3)
            })
            .fold(0.0, |m: f64, x| if x.abs() > m.abs() { x } else { m });
        self.side = if bend.abs() > SHARP {
            -bend.signum()
        } else if far > 0.0 {
            -1.0
        } else {
            1.0
        };
        self
    }

    /// The middle of note `j`'s key, for foot `f` (0 the left one).
    pub(super) fn step(&self, j: usize, f: usize) -> W2 {
        let u = (j * self.per) as f64;
        let (_, n) = self.axes(u);
        // (the left one a little to the left, and both on the free end of the key)
        let q = add(self.at(u), n, -0.16);
        add(q, X, if f == 0 { -0.08 } else { 0.08 })
    }

    /// How far it is rolled out and rolled up at `t` (keys).
    fn lies(&self, d: &Data, t: f64) -> (f64, f64) {
        let n = self.pts.len() as f64 - 0.5;
        let on = self.per as f64 * d.poses.at(t.min(self.end - 0.02)).on.max(0.0);
        let to = lerp(-0.5, on + AHEAD, ss(self.t0 - 0.08, self.t0 + 0.12, t)).min(n);
        let from = (on - KEPT).max(-0.5);
        // (broken off before it lies there it is rolled up as far as it does)
        (lerp(from, to, ss(self.end, self.end + GOES, t)), to)
    }

    /// Whether any of it is to be seen.
    pub(super) fn seen(&self, t: f64) -> bool {
        t > self.t0 - COMES && t < self.end + GOES
    }

    /// How much of its row is not on the rope (0 to 1).
    pub(super) fn lent(&self, t: f64) -> f64 {
        ss(self.t0 - COMES - 0.05, self.t0 - COMES + 0.12, t) * (1.0 - ss(self.end + 0.1, self.end + GOES, t))
    }
}

/// A block on the floor over the ring's four points `q`, from `h[0]` to `h[1]` high. `cols`: top, front, side.
fn slab(b: &mut Board, cam: &Cam, q: &[W2; 4], h: [f64; 2], cols: [Rgb; 3]) {
    let mid = [
        q.iter().map(|p| p[0]).sum::<f64>() / 4.0,
        q.iter().map(|p| p[1]).sum::<f64>() / 4.0,
    ];
    for i in 0..4 {
        let (p, r) = (q[i], q[(i + 1) % 4]);
        let e = [r[0] - p[0], r[1] - p[1]];
        let mut n = [e[1], -e[0]];
        if dot(n, [p[0] - mid[0], p[1] - mid[1]]) < 0.0 {
            n = [-n[0], -n[1]];
        }
        let l = dot(n, n).sqrt().max(1e-9);
        let faces = dot(n, Z) / l;
        if faces > 0.02 {
            let col = if faces > 0.6 { cols[1] } else { cols[2] };
            b.poly_by(
                &[px(cam, p, h[0]), px(cam, r, h[0]), px(cam, r, h[1]), px(cam, p, h[1])],
                col,
                0.3,
            );
        }
    }
    b.poly_by(&q.map(|p| px(cam, p, h[1])), cols[0], 0.3);
}

fn ivory(lit: bool, soot: bool) -> [Rgb; 3] {
    if lit {
        [BLUE[1], BLUE[0], BLUE[2]]
    } else if soot {
        [[150, 146, 156], [104, 100, 114], [70, 66, 82]]
    } else {
        [IV[0], IV[2], [112, 124, 166]]
    }
}

fn ebony(lit: bool) -> [Rgb; 3] {
    if lit {
        [[60, 110, 210], [52, 58, 92], [14, 14, 24]]
    } else {
        [EB[0], [52, 58, 92], [14, 14, 24]]
    }
}

/// The quarter of a key's outline round `q`: `t` along, `n` across.
fn corners(q: W2, t: W2, n: W2, w: f64, d: [f64; 2]) -> [W2; 4] {
    let p = |a: f64, b: f64| add(add(q, t, a), n, b);
    [p(-w, d[0]), p(w, d[0]), p(w, d[1]), p(-w, d[1])]
}

/// All of the roads at `t`.
pub(super) fn draw(arr: &mut Img<f32>, cam: &Cam, d: &Data, t: f64) {
    for r in d.roads.iter().filter(|r| r.seen(t)) {
        one(arr, cam, d, r, t);
    }
}

fn one(arr: &mut Img<f32>, cam: &Cam, d: &Data, r: &Road, t: f64) {
    let (from, to) = r.lies(d, t);
    let soot = d.sooty(t);
    let n = r.pts.len();
    // how far each is pressed
    let mut down = vec![0.0_f64; n];
    for m in d.notes.iter().filter(|m| m.t > r.t0 - 0.01 && m.t < r.end + 0.05) {
        if let Some(at) = m.step.and_then(|j| down.get_mut(j * r.per)) {
            *at = at.max(ss(m.t - 0.04, m.t, t) * (1.0 - ss(m.t + 0.2, m.t + 0.3, t)));
        }
    }
    let edge = |u: f64| u.clamp(from, to);
    let whites: Vec<(usize, [W2; 4])> = (0..n)
        .filter_map(|i| {
            let (a, b) = (edge(i as f64 - 0.5), edge(i as f64 + 0.5));
            if b - a < 0.12 {
                return None;
            }
            let ((_, na), (_, nb)) = (r.axes(a), r.axes(b));
            let (p, q) = (r.at(a), r.at(b));
            Some((
                i,
                [add(p, na, -HALF), add(q, nb, -HALF), add(q, nb, HALF), add(p, na, HALF)],
            ))
        })
        .collect();
    if !whites.is_empty() {
        // its shadow
        let all: Vec<P2> = whites.iter().flat_map(|w| w.1.map(|q| px(cam, q, 0.0))).collect();
        let mut b = Board::over(&all, 8.0);
        for w in &whites {
            let q = w.1.map(|q| px(cam, q, 0.0));
            b.poly_by(&q.map(|p| (p.0, p.1 + 4.0)), [14, 8, 34], 1.5);
        }
        b.lay_thin(arr, 0.36);
    }
    // the farther ones first
    let mut order: Vec<(f64, bool, usize)> = Vec::new();
    for (k, (i, _)) in whites.iter().enumerate() {
        let y = px(cam, r.at(*i as f64), 0.0).1;
        order.push((y, false, k));
        let next = whites.get(k + 1).is_some_and(|w| w.0 == i + 1);
        if matches!(i % 7, 0 | 1 | 3 | 4 | 5) && next {
            let z = px(cam, r.at((i + 1) as f64), 0.0).1;
            order.push((y.max(z) + 0.5, true, k));
        }
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, black, k) in order {
        let (i, q) = &whites[k];
        if black {
            let u = *i as f64 + 0.5;
            let (t0, n0) = r.axes(u);
            let q = corners(r.at(u), t0, n0, BW, [HALF - BD, HALF]);
            let mut b = Board::over(&q.map(|p| px(cam, p, 0.2)), 16.0);
            slab(&mut b, cam, &q, [0.7 * THICK, THICK + BH], ebony(false));
            let (a, z) = (add(q[0], t0, 0.07), add(q[3], t0, 0.07));
            b.line(px(cam, a, THICK + BH), px(cam, z, THICK + BH), 1.4, EB[1]);
            b.outline(INK);
            b.lay(arr);
            continue;
        }
        let p = down[*i];
        let mut b = Board::over(&q.map(|p| px(cam, p, 0.1)), 14.0);
        let h = THICK * (1.0 - 0.72 * p);
        slab(&mut b, cam, q, [0.0, h], ivory(p > 0.3, soot));
        b.outline(INK);
        b.lay(arr);
    }
    // the roll at its head as it comes, and at its tail as it goes
    if t < r.end && to < n as f64 - 0.6 {
        let u = ((t - r.t0 + COMES) / (COMES - 0.08)).clamp(0.0, 1.0);
        let left = 1.0 - to / n as f64;
        if u < 1.0 {
            // from the rope to its feet
            let a = keys::place(super::rows::A, r.row, 3.0, 0.4);
            let q = lerp2((a[0], a[1]), (r.pts[0][0], r.pts[0][1]), u);
            let up = 0.35 + 1.5 * 4.0 * u * (1.0 - u);
            roll(arr, cam, [q.0, q.1], r.axes(0.0).1, up, 0.5, 9.0 * u, soot);
        } else {
            let q = r.at(to);
            roll(arr, cam, q, r.axes(to).1, 0.0, 0.17 + 0.33 * left, -1.4 * to, soot);
        }
    } else if t >= r.end {
        let u = from / n as f64;
        roll(
            arr,
            cam,
            r.at(from),
            r.axes(from).1,
            0.0,
            0.17 + 0.33 * u,
            1.4 * from,
            soot,
        );
    }
}

/// A roll of keys that lies across the road at `q` (`n`: across), `r` units thick, `up` over the floor, turned by `turn`.
#[allow(clippy::too_many_arguments)]
fn roll(arr: &mut Img<f32>, cam: &Cam, q: W2, n: W2, up: f64, r: f64, turn: f64, soot: bool) {
    let (a, z) = (px(cam, add(q, n, -HALF), up + r), px(cam, add(q, n, HALF), up + r));
    let rr = (px(cam, q, 0.0).1 - px(cam, q, r).1).abs().max(3.0);
    if up > 0.05 {
        shadow(arr, cam, q, 20.0, 8.0, 0.35);
    }
    let cols = ivory(false, soot);
    let mut b = Board::over(&[a, z], rr + 6.0);
    b.rod(a, z, rr, rr, cols[1]);
    b.rod(
        (a.0, a.1 - 0.25 * rr),
        (z.0, z.1 - 0.25 * rr),
        0.7 * rr,
        0.7 * rr,
        cols[0],
    );
    // the seams between its keys go round with it
    let (dx, dy) = (z.0 - a.0, z.1 - a.1);
    let l = (dx * dx + dy * dy).sqrt().max(1e-6);
    let m = (-dy / l, dx / l);
    for i in 0..5 {
        let x = turn + dmath::TAU * f64::from(i) / 5.0;
        if dmath::sin(x) > 0.0 {
            let o = rr * dmath::cos(x);
            b.line((a.0 + m.0 * o, a.1 + m.1 * o), (z.0 + m.0 * o, z.1 + m.1 * o), 1.2, INK);
        }
    }
    // its near end
    let end = if a.1 > z.1 { a } else { z };
    b.disc(end, 0.86 * rr, cols[1]);
    b.disc(end, 0.5 * rr, cols[0]);
    b.disc(end, 0.22 * rr, INK);
    b.outline2(INK);
    b.lay(arr);
}

// ------------------------------------------------------------------ the keys it stamps

/// How wide such a key is, half as deep as it is.
const PW: f64 = 0.84;
const PD: f64 = 0.72;

/// Which of the three white ones and the two black ones it stamps.
fn picks(key: i64) -> (usize, usize) {
    let [_, b] = sour(key);
    if keys::black(b) && key % 2 == 0 { (1, 1) } else { (1, 0) }
}

/// Where its two soles go as it stamps `key` over the ring point `c`.
pub(super) fn soles(cam: &Cam, c: W2, key: i64) -> [P2; 2] {
    let (_, b) = picks(key);
    let side = if b == 1 { 1.0 } else { -1.0 };
    let white = px(cam, add(add(c, X, -0.12 * side), Z, 0.34), 0.1);
    let black = px(cam, add(add(c, X, 0.5 * PW * side), Z, -0.3), THICK + 0.1);
    if side > 0.0 { [white, black] } else { [black, white] }
}

/// The keys that come up under it where it is going to stamp, and sink again.
pub(super) fn patch(arr: &mut Img<f32>, cam: &Cam, d: &Data, r: &Round, t: f64) {
    let (Some(key), Some((c, _))) = (r.stamped, r.aim) else {
        return;
    };
    let since = t - r.stamp;
    let k = ss(-0.3, -0.12, since) + 0.14 * hill(-0.16, 0.0, since) - ss(0.6, 0.78, since);
    if k < 0.08 {
        return;
    }
    let press = ss(-0.03, 0.02, since) * (1.0 - ss(0.42, 0.52, since));
    let soot = d.sooty(t);
    let (w, b) = picks(key);
    shadow(arr, cam, add(c, Z, 0.2), 60.0 * k, 26.0 * k, 0.34);
    for i in 0..3 {
        let p = if i == w { press } else { 0.0 };
        let q = add(c, X, (i as f64 - 1.0) * PW * k);
        let q = corners(q, X, Z, 0.5 * PW * k, [-PD * k, PD * k]);
        let mut s = Board::over(&q.map(|p| px(cam, p, 0.1)), 14.0);
        slab(&mut s, cam, &q, [0.0, THICK * (1.3 - p)], ivory(p > 0.3, soot));
        s.outline(INK);
        s.lay(arr);
    }
    for i in 0..2 {
        let p = if i == b { press } else { 0.0 };
        let q = add(c, X, (i as f64 - 0.5) * PW * k);
        let q = corners(q, X, Z, 0.21 * k, [-PD * k, 0.12 * k]);
        let mut s = Board::over(&q.map(|p| px(cam, p, 0.2)), 18.0);
        let h = THICK * 1.3 + 0.26 * (1.0 - 0.8 * p);
        slab(&mut s, cam, &q, [THICK, h], ebony(p > 0.3));
        s.outline(INK);
        s.lay(arr);
    }
}

/// The way of the wrong note's hammer from the ring point `c` along `way`, `u` of it: two hard red lines with ink under them,
/// and arrow heads that run down it (`run`: 0 to 1, from one to the next).
pub(super) fn aim(arr: &mut Img<f32>, cam: &Cam, c: W2, way: W2, u: f64, run: f64) {
    const WIDE: f64 = 0.52;
    let a = super::rows::A;
    let mut far = 12.0_f64;
    for i in 0..2 {
        if way[i].abs() > 1e-6 {
            far = far.min((a * way[i].signum() - c[i]) / way[i]);
        }
    }
    let near = 0.85;
    let far = near + (far - near).max(0.1) * u.clamp(0.0, 1.0);
    let n = [-way[1], way[0]];
    let p = |x: f64, y: f64| px(cam, add(add(c, way, x), n, y), 0.0);
    let mut b = Board::over(&[p(near, -WIDE), p(near, WIDE), p(far, -WIDE), p(far, WIDE)], 6.0);
    for s in [-WIDE, WIDE] {
        let (q, r) = (p(near, s), p(far, s));
        b.line((q.0, q.1 + 2.2), (r.0, r.1 + 2.2), 2.2, INK);
        b.line(q, r, 2.2, RED[0]);
    }
    for i in 0..5 {
        let x = near + 0.05 + (f64::from(i) + run) * 1.15;
        if x + 0.8 > far {
            break;
        }
        let mut f = b.sub();
        f.poly(&[p(x, -0.32), p(x, 0.32), p(x + 0.72, 0.0)], RED[0]);
        f.outline(WHITE);
        f.outline(INK);
        b.stamp(&f);
    }
    b.lay(arr);
}
