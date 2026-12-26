//! What the Bass Recorder's pictures are made of: shiny brown tape with cream edges, on the floor, in curls and in coils; copies of the
//! fighters wound out of it; its reel, a cassette and a pencil.

use bf_picture::dive::tricks::*;

use super::super::prelude::*;

/// The tape, its light, its edges, and the light it is played in.
pub const TAPE: V3 = [112.0, 56.0, 34.0];
pub const DARK: V3 = [62.0, 30.0, 24.0];
pub const SHINE: V3 = [255.0, 190.0, 128.0];
/// The tape on the floor, where the lamps of the stage make everything brighter.
const LAID: V3 = [44.0, 22.0, 13.0];
const LAID_SHINE: V3 = [176.0, 124.0, 78.0];
pub const CREAM: V3 = [255.0, 236.0, 204.0];
pub const AQUA: V3 = [63.0, 208.0, 192.0];

/// Tape that lies flat on the floor along `pts`, from its start up to `u` of its way, `wide` across. Lights run along it to its end, as
/// `b` goes on; `lit` (0 to 1) of it glows.
pub fn strip(fx: &mut Fx, pts: &[(f64, f64)], u: f64, wide: f64, b: f64, lit: f64) {
    if u <= 0.0 || pts.len() < 2 {
        return;
    }
    let long: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    let n = (long / 22.0).ceil().max(2.0) as usize;
    let line: Vec<(f64, f64)> = (0..=n)
        .map(|i| along_path(pts, u.min(1.0) * i as f64 / n as f64).0)
        .collect();
    {
        let mut pen = fx.floor();
        for (w, col) in [(1.0, INK), (0.84, CREAM), (0.62, LAID)] {
            for l in line.windows(2) {
                pen.line(l[0], l[1], w * wide, col, 1.0);
            }
        }
        // the light on it, a slanting gleam every square, running on
        for (i, l) in line.windows(2).enumerate() {
            let at = (i as f64 + 0.5) / n as f64 * u.min(1.0) * long;
            if (at / 100.0 - 1.4 * b).rem_euclid(1.0) < 0.24 {
                pen.line(l[0], l[1], 0.42 * wide, LAID_SHINE, 0.9);
            }
        }
    }
    if lit > 0.0 {
        // (light beside it only: on it, it would bleach)
        for (i, l) in line.windows(2).enumerate().step_by(3) {
            let way = angle(l[0], l[1]) + dmath::PI / 2.0;
            let side = if i % 2 == 0 { 0.8 } else { -0.8 };
            fx.light()
                .disc(polar(l[0], way, side * wide), 0.34 * wide, AQUA, 0.16 * lit);
        }
    }
}

/// A copy of fighter `who`, wound out of tape: its own ball and its own instrument, all in brown, with a pale rim and two bands of
/// tape round it. Its middle is at `at`, it is `size` of a ball, leaning by `roll` and pressed by `squash`.
#[derive(Clone, Copy)]
pub struct Copied {
    pub who: usize,
    pub at: P3,
    pub size: f64,
    pub roll: f64,
    pub squash: (f64, f64),
    /// How far its bands have gone round, turns.
    pub winds: f64,
}

impl Copied {
    pub fn new(who: usize, at: P3) -> Copied {
        Copied {
            who,
            at,
            size: 1.0,
            roll: 0.0,
            squash: (1.0, 1.0),
            winds: 0.0,
        }
    }

    pub fn draw(self, fx: &mut Fx, s: &Scene) {
        if self.size < 0.06 {
            return;
        }
        let r = MID * self.size;
        let (wide, high) = (r * self.squash.0, r * self.squash.1);
        // a ball wound of tape, and its instrument in the brown of an old picture before it
        fx.card(
            Card::glass(self.who, Place::facing(self.at, 0.0))
                .size(self.size)
                .squash(self.squash.0, self.squash.1)
                .roll(self.roll.to_degrees())
                .tint(dyed(s.color(self.who), DARK, 1.0))
                .edge(CREAM, 3.6 * self.size),
        );
        let mut t = Tool::new(Place::facing(behind(self.at, -0.06 * r), self.roll));
        windings(&mut t, (0.98 * wide, 0.98 * high), 0.0, self.winds);
        fx.tool(t);
        // (pale all round, so that a dark one is seen, too)
        let shown = |at: P3, tint: V3| {
            Card::instrument(self.who, Place::facing(at, 0.0))
                .size(1.16 * self.size)
                .squash(self.squash.0, self.squash.1)
                .roll(self.roll.to_degrees())
                .tint(tint)
        };
        let near = behind(self.at, -0.5 * r);
        let off = 3.2 * self.size;
        for (x, h) in [(-off, 0.0), (off, 0.0), (0.0, -off), (0.0, off)] {
            fx.card(shown(moved(near, (x, 0.0, h)), [9.0, 8.0, 6.6]));
        }
        fx.card(shown(behind(self.at, -0.6 * r), [1.25, 0.98, 0.68]));
    }
}

/// Tape wound round and round a ball on the page of `t`, `(wide, high)` its radii, the turns leaning by `lean`: dark bands with a cream edge
/// between them, and a light on each that goes round as `winds` goes on.
fn windings(t: &mut Tool, (wide, high): (f64, f64), lean: f64, winds: f64) {
    const N: i32 = 5;
    let (c, s) = (dmath::cos(lean), dmath::sin(lean));
    // a point of the ball, `x` along a turn and `y` across it: the turns sag, as we look at them from above
    let point = |x: f64, y: f64| {
        let half = (1.0 - y * y).max(0.0).sqrt();
        let (x, y) = (half * x, y - 0.2 * half * (1.0 - x * x));
        (wide * (c * x - s * y), high * (s * x + c * y))
    };
    let band = |lo: f64, hi: f64, from: f64, to: f64| -> Vec<(f64, f64)> {
        let x = |i: i32| lerp(from, to, f64::from(i) / 8.0);
        let up = (0..=8).map(|i| point(x(i), hi));
        up.chain((0..=8).rev().map(|i| point(x(i), lo))).collect()
    };
    t.oval((0.0, 0.0), wide, high, DARK);
    let one = 2.0 / f64::from(N);
    for i in 0..N {
        let lo = -1.0 + one * f64::from(i);
        let hi = lo + one;
        t.slab(&band(lo, hi, -1.0, 1.0), if i % 2 == 0 { TAPE } else { DARK })
            .flat();
        // the light goes round with the winding
        let g = (2.0 * (winds + 0.23 * f64::from(i))).rem_euclid(2.4) - 1.2;
        let (from, to) = ((g - 0.13).max(-0.97), (g + 0.13).min(0.97));
        if to - from > 0.05 {
            t.slab(&band(lo + 0.07, hi - 0.07, from, to), SHINE).flat();
        }
        if i > 0 {
            t.slab(&band(lo - 0.028, lo + 0.028, -1.0, 1.0), CREAM).flat();
        }
    }
}

/// The way of a curly band on a page: from `-long / 2` to `long / 2`, in `n` loops `r` in radius.
fn curly(long: f64, r: f64, n: f64) -> Vec<(f64, f64)> {
    let steps = (9.0 * n) as i32;
    let point = |i: i32| {
        let u = f64::from(i) / f64::from(steps);
        let a = dmath::TAU * n * u;
        (long * (u - 0.5) + 0.62 * r * dmath::sin(a), -r * dmath::cos(a))
    };
    (0..=steps).map(point).collect()
}

/// A torn-off piece of tape round `at`, as curly as a pig's tail, `r` its size, turned by `turn` and seen `flat` (0 from the side, 1 full on).
pub fn curl(fx: &mut Fx, at: P3, r: f64, turn: f64, flat: f64) {
    if r < 2.0 {
        return;
    }
    let page = Place::facing(at, turn);
    let pts: Vec<P3> = curly(2.6 * r, 0.62 * r * lerp(0.5, 1.0, flat), 2.4)
        .into_iter()
        .map(|p| page.point(p))
        .collect();
    let mut t = Tool::new(page);
    lay(&mut t, &pts, (0.2 * r).max(3.6), turn);
    fx.tool(t);
}

/// `n` curls thrown out of `at`, up to `far` away, `u` (0 to 1) of their way: up, down, and lying on the boards at the end, getting smaller.
/// All round, or in a half circle toward `way`.
pub fn curls(fx: &mut Fx, at: P3, way: Option<f64>, far: f64, n: u32, u: f64, seed: u32) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    for i in 0..n {
        let d = |k: u64| dice(seed, 20 * u64::from(i) + k);
        let step = (f64::from(i) + 0.2 + 0.6 * d(1)) / f64::from(n);
        let ang = way.map_or(dmath::TAU * step, |way| way + dmath::PI * (1.15 * step - 0.575));
        let out = far * (0.62 + 0.38 * d(2)) * eo(1.8 * u);
        let h = at.2 * (1.0 - u) + 95.0 * (0.6 + 0.8 * d(3)) * bump((1.25 * u).min(1.0));
        let foot = polar((at.0, at.1), ang, out);
        let size = 25.0 * (0.7 + 0.5 * d(4)) * (1.0 - ei(seg(u, 0.7, 1.0)));
        curl(
            fx,
            up(foot, h.max(0.5 * size)),
            size,
            dmath::TAU * (d(5) + (1.0 + d(6)) * u),
            0.5 + 0.5 * wave(d(7) + 1.5 * u).abs(),
        );
    }
}

/// A long curly band of tape through the air or over the floor from `p` to `q`, never a straight rope: loops `r` in radius, that slide
/// along as `turns` goes on.
pub fn coil(fx: &mut Fx, p: P3, q: P3, r: f64, turns: f64) {
    let long = dist((p.0, p.1), (q.0, q.1));
    if long < 12.0 || r < 2.0 {
        return;
    }
    let way = angle((p.0, p.1), (q.0, q.1));
    let loops = (long / (2.3 * r)).round().max(1.0);
    let n = (10.0 * loops) as u32;
    let pts: Vec<P3> = (0..=n)
        .map(|i| {
            let u = f64::from(i) / f64::from(n);
            let phase = dmath::TAU * (loops * u + turns);
            let ends = bump(u).min(0.35) / 0.35;
            let (x, y) = along((p.0, p.1), (q.0, q.1), u);
            let h = lerp(p.2, q.2, u) + ends * r * (1.0 + dmath::sin(phase));
            // (it lies over a little, so that its loops are open to the viewer)
            let on = ends * 0.8 * r * dmath::cos(phase);
            let aside = ends * 0.35 * r * dmath::sin(phase);
            let foot = polar(polar((x, y), way, on), way + dmath::PI / 2.0, aside);
            up(foot, h.max(4.0))
        })
        .collect();
    ribbon(fx, &pts, 7.0, 0.8 * turns);
}

/// A ribbon of tape through the air along `pts`, `w` half as wide as it is; light runs along it with `b`.
pub fn ribbon(fx: &mut Fx, pts: &[P3], w: f64, b: f64) {
    if pts.len() < 2 || w < 0.5 {
        return;
    }
    let mut t = Tool::new(Place::facing(pts[pts.len() / 2], 0.0));
    lay(&mut t, pts, w, b);
    fx.tool(t);
}

/// Lays a ribbon along `pts`, its broad side to the viewer: dark, with cream edges and a light on it that runs along with `b`. Piece after
/// piece, each over the ones before.
fn lay(t: &mut Tool, pts: &[P3], w: f64, b: f64) {
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    let last = pts.len() - 1;
    let across = |i: usize| {
        let (p, q) = (pts[i.saturating_sub(1)], pts[(i + 1).min(last)]);
        let (x, y) = (q.0 - p.0, H * (q.2 - p.2 - q.1 + p.1));
        let long = (x * x + y * y).sqrt().max(1e-6);
        (-y / long, x / long)
    };
    let edge = |i: usize, off: f64| {
        let n = across(i);
        moved(pts[i], (off * n.0, -off * n.1 * H, off * n.1 * H))
    };
    let piece = |i: usize, k: usize, w: f64| -> Vec<P3> {
        let there = (i..=k).map(|j| edge(j, w));
        there.chain((i..=k).rev().map(|j| edge(j, -w))).collect()
    };
    for i in (0..last).step_by(3) {
        let k = (i + 3).min(last);
        t.side(&piece(i, k, w), CREAM).flat();
        for (off, col) in [(1.0, INK), (0.62, TAPE)] {
            // (its edges are dark where it lies over itself)
            if col == INK {
                for side in [w, -w] {
                    let line: Vec<P3> = (i..=k)
                        .map(|j| edge(j, off * side))
                        .chain((i..=k).rev().map(|j| edge(j, off * side + 1.6 * side.signum())))
                        .collect();
                    t.side(&line, col).flat();
                }
            } else {
                t.side(&piece(i.saturating_sub(1), k, off * w), col).flat();
            }
        }
    }
    for i in 0..last {
        let k = (i as f64 / 9.0 - 1.2 * b).rem_euclid(1.0);
        if k < 0.16 {
            t.side(&piece(i, i + 1, 0.3 * w), SHINE).flat();
        }
    }
}

/// A reel of tape, `r` in radius, turned by `turn` on the page `place`, as they stand on every old tape recorder: `full` (0 to 1) of it is tape,
/// seen through its three big windows.
pub fn reel(fx: &mut Fx, place: Place, r: f64, turn: f64, full: f64) {
    const BEHIND: V3 = [40.0, 26.0, 52.0];
    let mut t = Tool::new(place);
    t.oval((0.0, 0.0), r, r, CREAM);
    t.oval((0.0, 0.0), 0.93 * r, 0.93 * r, AQUA).flat();
    let wound = lerp(0.42, 0.84, full);
    for i in 0..3 {
        let mid = turn + f64::from(i) * dmath::TAU / 3.0;
        // a window from `lo` to `hi`, a third of the way round but for the bar between two
        let window = |lo: f64, hi: f64| -> Vec<(f64, f64)> {
            let a = |j: i32, far: f64| mid + (0.86 - 0.12 / far) * f64::from(j) / 3.0;
            let out = (-3..=3).map(|j| polar((0.0, 0.0), a(j, hi), hi * r));
            out.chain((-3..=3).rev().map(|j| polar((0.0, 0.0), a(j, lo), lo * r)))
                .collect()
        };
        t.slab(&window(0.32, 0.86), CREAM).flat();
        t.slab(&window(0.36, 0.82), BEHIND).flat();
        if wound > 0.45 {
            let hi = wound.min(0.82);
            t.slab(&window(0.36, hi), TAPE).flat();
            t.slab(&window(lerp(0.36, hi, 0.4), lerp(0.36, hi, 0.55)), DARK).flat();
            t.slab(&window(lerp(0.36, hi, 0.78), lerp(0.36, hi, 0.9)), DARK).flat();
        }
    }
    t.oval((0.0, 0.0), 0.24 * r, 0.24 * r, CREAM).flat();
    for i in 0..3 {
        let a = turn + (f64::from(i) + 0.5) * dmath::TAU / 3.0;
        t.rod((0.0, 0.0), polar((0.0, 0.0), a, 0.13 * r), 0.055 * r, BEHIND)
            .flat();
    }
    fx.tool(t);
}

/// A band of tape round the belly of the ball in the middle of `at`, `r` in radius, leaning by `roll`; its end sticks out and waves with `b`.
pub fn belt(fx: &mut Fx, at: P3, r: f64, roll: f64, b: f64) {
    let mut t = Tool::new(Place::facing(behind(at, -0.5 * r), roll));
    let line = |y: f64, i: i32| {
        let x = f64::from(i) / 5.0;
        let half = (1.0 - y * y).max(0.0).sqrt() * 1.03;
        (r * half * x, r * (y - 0.2 * (1.0 - x * x)))
    };
    let band = |lo: f64, hi: f64| -> Vec<(f64, f64)> {
        let up = (-5..=5).map(|i| line(hi, i));
        up.chain((-5..=5).rev().map(|i| line(lo, i))).collect()
    };
    t.slab(&band(-0.52, -0.2), CREAM).slab(&band(-0.46, -0.26), TAPE).flat();
    let end = 0.12 * wave(b);
    t.taper(
        &[
            (0.8 * r, -0.42 * r),
            (1.15 * r, (end - 0.3) * r),
            (1.42 * r, (end - 0.62) * r),
        ],
        0.12 * r,
        0.08 * r,
        TAPE,
    );
    fx.tool(t);
}

/// A cassette on the page `place`, `size` of its size (1: as big as a ball), swollen by `fat` (0 to 1) because there is too much tape in it, its
/// wheels turned by `turn`. `half`: only its left one (-1) or its right one (1), as it bursts.
pub fn cassette(fx: &mut Fx, place: Place, size: f64, fat: f64, turn: f64, half: Option<f64>) {
    const CASE: V3 = [252.0, 240.0, 216.0];
    const EDGE: V3 = [206.0, 184.0, 156.0];
    const HOLE: V3 = [44.0, 28.0, 54.0];
    let mut t = Tool::sized(place, size);
    let fat = 9.0 * fat;
    let (w, h) = (66.0, 43.0);
    let clip = |p: (f64, f64)| match half {
        Some(side) if side * p.0 < 0.0 => (0.10 * p.1 * side.signum() * dmath::sin(0.5 * p.1), p.1),
        _ => p,
    };
    let put = |t: &mut Tool, pts: &[(f64, f64)], col: V3, flat: bool| {
        let pts: Vec<(f64, f64)> = pts.iter().map(|&p| clip(p)).collect();
        t.slab(&pts, col);
        if flat {
            t.flat();
        }
    };
    put(
        &mut t,
        &[
            (-w, -h + 7.0),
            (-w + 7.0, -h),
            (0.0, -h - fat),
            (w - 7.0, -h),
            (w, -h + 7.0),
            (w + fat, 0.0),
            (w, h - 7.0),
            (w - 7.0, h),
            (0.0, h + fat),
            (-w + 7.0, h),
            (-w, h - 7.0),
            (-w - fat, 0.0),
        ],
        CASE,
        false,
    );
    // the foot it stands on in every recorder, its label, and the window
    put(
        &mut t,
        &[(-40.0, -h), (40.0, -h), (33.0, -25.0), (-33.0, -25.0)],
        EDGE,
        true,
    );
    put(
        &mut t,
        &[(-55.0, -16.0), (55.0, -16.0), (55.0, 35.0), (-55.0, 35.0)],
        AQUA,
        true,
    );
    put(
        &mut t,
        &[(-55.0, 19.0), (55.0, 19.0), (55.0, 27.0), (-55.0, 27.0)],
        CASE,
        true,
    );
    put(
        &mut t,
        &[(-46.0, -12.0), (46.0, -12.0), (46.0, 14.0), (-46.0, 14.0)],
        TAPE,
        true,
    );
    for side in [-1.0, 1.0] {
        if half.is_some_and(|h| h != side) {
            continue;
        }
        let c = (27.0 * side, 1.0);
        t.oval(c, 15.0, 15.0, CASE).flat();
        t.oval(c, 10.5, 10.5, HOLE).flat();
        for i in 0..3 {
            let a = turn + f64::from(i) * dmath::TAU / 3.0;
            t.rod(polar(c, a, 10.0), polar(c, a, 5.0), 2.6, CASE).flat();
        }
    }
    fx.tool(t);
}

/// The tape on the floor square round `mid`: it runs across it in fat loops, on into the next one, drawn in toward `to`, `k` of the way (at 1 there
/// is none). `grown`: how much of it lies there yet.
pub fn loops(fx: &mut Fx, mid: (f64, f64), to: (f64, f64), k: f64, grown: f64, b: f64) {
    if k >= 1.0 || grown <= 0.0 {
        return;
    }
    const N: i32 = 26;
    let point = |i: i32| {
        let u = f64::from(i) / f64::from(N);
        let x = mid.0 - 50.0 + 100.0 * u;
        // (what bends it goes by where it lies, so that it meets the piece on the next square)
        let bend = 19.0 * dmath::sin(0.034 * x + 1.7 * mid.1) + 8.0 * dmath::sin(0.083 * x - mid.1);
        let a = 2.0 * dmath::TAU * u;
        let r = grown * (28.0 + 9.0 * dmath::sin(0.057 * x + 2.3 * mid.1) + 1.2 * wave(b + 0.01 * x));
        let at = (x + 0.86 * r * dmath::sin(a), mid.1 + bend + r * (0.5 - dmath::cos(a)));
        let on = angle(to, at) + 5.0 * k * k;
        polar(to, on, dist(to, at) * (1.0 - k))
    };
    let pts: Vec<(f64, f64)> = (0..=N).map(point).collect();
    let thin = 1.0 - 0.4 * k;
    let mut pen = fx.floor();
    // piece after piece, each over the ones before, as tape lies
    for i in (0..N as usize).step_by(5) {
        let end = (i + 5).min(N as usize);
        let begin = if i == 0 { 0 } else { i + 1 };
        for l in pts[begin..=end].windows(2) {
            pen.line(l[0], l[1], 20.0 * thin, INK, 1.0);
        }
        for (w, col) in [(16.0, CREAM), (10.5, LAID)] {
            for l in pts[i.saturating_sub(1)..=end].windows(2) {
                pen.line(l[0], l[1], w * thin, col, 1.0);
            }
        }
    }
    // and light on it, that runs along
    for (i, l) in pts.windows(2).enumerate() {
        if (i as f64 / 13.0 - 0.5 * b).rem_euclid(1.0) < 0.2 {
            pen.line(l[0], l[1], 4.4 * thin, LAID_SHINE, 1.0);
        }
    }
}

/// A pencil as long as a house is high: its tip is at `tip`, its other end at `end`; `turn` is how far it has been turned.
pub fn pencil(fx: &mut Fx, tip: P3, end: P3, turn: f64) {
    const YELLOW: V3 = [255.0, 200.0, 44.0];
    const SHADE: V3 = [226.0, 150.0, 24.0];
    const PINK: V3 = [246.0, 128.0, 146.0];
    const RAW: V3 = [246.0, 208.0, 160.0];
    const TIN: V3 = [196.0, 204.0, 216.0];
    let way = (end.0 - tip.0, end.1 - tip.1, end.2 - tip.2);
    let long = (way.0 * way.0 + way.1 * way.1 + way.2 * way.2).sqrt();
    let mut t = Tool::new(Place::axis(between(tip, end, 0.5), way));
    let w = 19.0;
    let (from, to) = (-0.5 * long, 0.5 * long);
    let cone = from + 46.0;
    t.slab(&[(from, 0.0), (cone, w), (cone, -w)], RAW);
    t.slab(
        &[(from, 0.0), (from + 16.0, 0.35 * w), (from + 16.0, -0.35 * w)],
        [58.0, 52.0, 70.0],
    );
    t.slab(&[(cone, w), (to - 40.0, w), (to - 40.0, -w), (cone, -w)], YELLOW);
    // its six sides go by as it turns
    for i in 0..3 {
        let a = dmath::PI * (turn * 6.0 + f64::from(i)).rem_euclid(3.0) / 3.0;
        let y = -w * dmath::cos(a);
        let y1 = (y + 7.0 * dmath::sin(a)).min(w);
        t.slab(&[(cone, y), (to - 40.0, y), (to - 40.0, y1), (cone, y1)], SHADE)
            .flat();
    }
    t.slab(
        &[
            (to - 40.0, w + 2.0),
            (to - 22.0, w + 2.0),
            (to - 22.0, -w - 2.0),
            (to - 40.0, -w - 2.0),
        ],
        TIN,
    )
    .metal();
    t.slab(
        &[
            (to - 22.0, w),
            (to - 5.0, w),
            (to, 0.6 * w),
            (to, -0.6 * w),
            (to - 5.0, -w),
            (to - 22.0, -w),
        ],
        PINK,
    );
    fx.tool(t);
}

/// Everything wound up into one fat ball of tape round `at`, `r` in radius, turned by `turn`; the instruments of `some` stick out of it.
pub fn fat_ball(fx: &mut Fx, at: P3, r: f64, turn: f64, some: &[usize]) {
    if r < 4.0 {
        return;
    }
    for (i, &who) in some.iter().enumerate() {
        let a = -dmath::PI / 2.0 + (i as f64 - 0.5 * (some.len() as f64 - 1.0)) * 1.5 + 0.5 * wave(turn);
        let out = polar((0.0, 0.0), a, 0.92 * r);
        let place = Place::facing(behind(moved(at, (out.0, 0.0, -out.1)), 6.0), 0.0);
        fx.card(
            Card::instrument(who, place)
                .size(0.95 * r / 62.0)
                .roll((a + dmath::PI / 2.0).to_degrees()),
        );
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.oval((0.0, 0.0), 1.05 * r, 1.05 * r, CREAM);
    windings(&mut t, (r, r), 0.5 + dmath::TAU * turn, 1.5 * turn);
    // the last of it goes round the other way
    let a = 2.1 + dmath::TAU * turn;
    let line: Vec<(f64, f64)> = (0..=8)
        .map(|j| {
            let x = f64::from(j) / 4.0 - 1.0;
            let p = polar((0.0, 0.0), a, 0.97 * r * x);
            polar(p, a + dmath::PI / 2.0, 0.3 * r * (1.0 - x * x))
        })
        .collect();
    for (w, col) in [(0.17, INK), (0.14, CREAM), (0.09, TAPE)] {
        t.taper(&line, w * r, w * r, col).flat();
    }
    fx.tool(t);
}

/// A golden record round `at`, `r` in radius, turned by `turn`, with rays round it like the sun's, `k` (0 to 1) of them out.
pub fn golden_record(fx: &mut Fx, at: P3, r: f64, turn: f64, k: f64) {
    if r < 4.0 {
        return;
    }
    const PALE: V3 = [255.0, 232.0, 142.0];
    const DEEP: V3 = [214.0, 146.0, 28.0];
    let mut rays = Tool::new(Place::facing(behind(at, 6.0), 0.0));
    for i in 0..12 {
        let a = 0.2 * turn + f64::from(i) * dmath::TAU / 12.0;
        let out = r * (1.0 + k * if i % 2 == 0 { 0.36 } else { 0.22 });
        rays.slab(
            &[
                polar((0.0, 0.0), a - 0.12, 0.9 * r),
                polar((0.0, 0.0), a, out),
                polar((0.0, 0.0), a + 0.12, 0.9 * r),
            ],
            PALE,
        );
    }
    fx.tool(rays);
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.oval((0.0, 0.0), r, r, GOLD);
    // its grooves, close together
    for i in 0..6 {
        let out = 0.93 - 0.088 * f64::from(i);
        t.oval((0.0, 0.0), out * r, out * r, DEEP).flat();
        t.oval((0.0, 0.0), (out - 0.026) * r, (out - 0.026) * r, GOLD).flat();
    }
    // two gleams, as on every record
    for side in [0.0, dmath::PI] {
        let a = 0.7 + side + 0.08 * wave(turn);
        let wedge = [
            polar((0.0, 0.0), a - 0.16, 0.95 * r),
            polar((0.0, 0.0), a + 0.16, 0.95 * r),
            polar((0.0, 0.0), a + 0.16, 0.4 * r),
            polar((0.0, 0.0), a - 0.16, 0.4 * r),
        ];
        t.slab(&wedge, PALE).flat();
    }
    t.oval((0.0, 0.0), 0.36 * r, 0.36 * r, AQUA).flat();
    t.oval((0.0, 0.0), 0.09 * r, 0.09 * r, CREAM).flat();
    fx.tool(t);
}
