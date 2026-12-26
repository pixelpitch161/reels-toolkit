//! What the Bass Recorder's pictures are made of: shiny brown tape with cream edges, on the floor, in curls and in coils; copies of the
//! fighters wound out of it; its reel, a cassette and a pencil.

use bf_picture::dive::air::Band;
use bf_picture::dive::tricks::*;

use super::super::prelude::*;

/// The tape, its light, its edges, and the light it is played in.
pub const TAPE: V3 = [154.0, 90.0, 46.0];
pub const DARK: V3 = [92.0, 48.0, 28.0];
pub const SHINE: V3 = [238.0, 176.0, 112.0];
/// A ball of it.
pub const WOUND: V3 = [122.0, 66.0, 36.0];
/// The tape on the floor, where the lamps of the stage make everything brighter.
const LAID: V3 = [82.0, 54.0, 32.0];
const LAID_SHINE: V3 = [186.0, 140.0, 88.0];
/// A coil of it in the air.
const ROLLED: V3 = [176.0, 102.0, 52.0];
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
        // a glass of brown, the windings on it, and its instrument in the brown of an old picture before them
        let of = s.color(self.who);
        fx.card(
            Card::glass(self.who, Place::facing(self.at, 0.0))
                .size(self.size)
                .squash(self.squash.0, self.squash.1)
                .roll(self.roll.to_degrees())
                .tint(dyed(of, [150.0, 84.0, 42.0], 1.0))
                .edge(CREAM, 6.0 * self.size),
        );
        let mut t = Tool::new(Place::facing(behind(self.at, -0.06 * r), self.roll));
        t.oval((0.0, 0.0), 0.88 * wide, 0.88 * high, WOUND);
        for i in 0..5 {
            let y = -0.64 + 0.32 * f64::from(i);
            let edge = |y: f64, x: f64| {
                let half = (0.88 * 0.88 - y * y).max(0.0).sqrt();
                (0.99 * wide * half * x, high * (y - 0.1 * (1.0 - x * x)))
            };
            let band = |lo: f64, hi: f64, from: f64, to: f64| -> Vec<(f64, f64)> {
                let x = |i: i32| from + (to - from) * f64::from(i) / 6.0;
                let up = (0..=6).map(|i| edge(y + hi, x(i)));
                up.chain((0..=6).rev().map(|i| edge(y + lo, x(i)))).collect()
            };
            t.slab(&band(-0.035, 0.035, -1.0, 1.0), DARK).flat();
            // a gleam that goes round with the winding
            let g = (2.0 * (self.winds + 0.27 * f64::from(i))).rem_euclid(2.0) - 1.0;
            let (from, to) = ((g - 0.16).max(-1.0), (g + 0.16).min(1.0));
            if to - from > 0.1 {
                t.slab(&band(0.07, 0.24, from, to), TAPE).flat();
            }
        }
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

/// A torn-off curl of tape round `at`, `r` in radius, turned by `turn` and seen `flat` (0 from the side, 1 full on).
pub fn curl(fx: &mut Fx, at: P3, r: f64, turn: f64, flat: f64) {
    if r < 2.0 {
        return;
    }
    const N: u32 = 9;
    let point = |i: u32| {
        let u = f64::from(i) / f64::from(N);
        let p = polar((0.0, 0.0), turn + 5.6 * u, r * (1.0 - 0.58 * u));
        (p.0, p.1 * lerp(0.45, 1.0, flat))
    };
    let pts: Vec<(f64, f64)> = (0..=N).map(point).collect();
    let mut t = Tool::new(Place::facing(at, 0.0));
    let w = (0.2 * r).max(3.6);
    for p in pts.windows(2) {
        t.rod(p[0], p[1], w, CREAM);
    }
    for (i, p) in pts.windows(2).enumerate() {
        t.rod(p[0], p[1], 0.66 * w, if i % 5 == 1 { SHINE } else { TAPE })
            .flat();
    }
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

/// A long coil of tape through the air or over the floor from `p` to `q`, curly like a phone's cord, never a straight rope: rings `r` in
/// radius, that slide along as `turns` goes on.
pub fn coil(fx: &mut Fx, p: P3, q: P3, r: f64, turns: f64, a: f64) {
    let long = dist((p.0, p.1), (q.0, q.1));
    if long < 12.0 || a <= 0.0 {
        return;
    }
    let way = angle((p.0, p.1), (q.0, q.1));
    let rings = (long / 46.0).round().max(1.0);
    let n = (9.0 * rings) as u32;
    let pts: Vec<(P3, f64)> = (0..=n)
        .map(|i| {
            let u = f64::from(i) / f64::from(n);
            let phase = dmath::TAU * (rings * u + turns);
            let ends = bump(u).min(0.35) / 0.35;
            let (x, y) = along((p.0, p.1), (q.0, q.1), u);
            let h = lerp(p.2, q.2, u) + ends * r * (1.0 + dmath::sin(phase));
            // (it lies over a little, so that its rings are open to the viewer)
            let on = ends * 0.9 * r * dmath::cos(phase);
            let aside = ends * 0.35 * r * dmath::sin(phase);
            let foot = polar(polar((x, y), way, on), way + dmath::PI / 2.0, aside);
            (up(foot, h.max(4.0)), 6.4)
        })
        .collect();
    fx.band(
        Band {
            pts: pts.into(),
            col: ROLLED,
            core: 0.0,
            ink: true,
            a,
        },
        3,
    );
}

/// A reel of tape, `r` in radius, turned by `turn` on the page `place`: `full` (0 to 1) of it is tape. Three round holes, as every reel has.
pub fn reel(fx: &mut Fx, place: Place, r: f64, turn: f64, full: f64) {
    let mut t = Tool::new(place);
    t.oval((0.0, 0.0), r, r, CREAM);
    t.oval((0.0, 0.0), 0.86 * r, 0.86 * r, mix(AQUA, WHITE, 0.1)).flat();
    if full > 0.0 {
        let w = lerp(0.42, 0.78, full) * r;
        t.oval((0.0, 0.0), w, w, TAPE).flat();
        t.oval((0.0, 0.0), 0.88 * w, 0.88 * w, DARK).flat();
        t.oval((0.0, 0.0), 0.72 * w, 0.72 * w, TAPE).flat();
    }
    for i in 0..3 {
        let at = polar((0.0, 0.0), turn + f64::from(i) * dmath::TAU / 3.0, 0.52 * r);
        t.oval(at, 0.21 * r, 0.21 * r, [40.0, 26.0, 52.0]).flat();
    }
    t.oval((0.0, 0.0), 0.2 * r, 0.2 * r, CREAM).flat();
    fx.tool(t);
}

/// Tape through the air along `pts`, as wide as a finger.
pub fn thread(fx: &mut Fx, pts: &[P3], w: f64) {
    let pts: Vec<(P3, f64)> = pts.iter().map(|&p| (p, w)).collect();
    fx.pipe(&pts, TAPE, 0.0);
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
        WOUND,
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

/// The loops of tape on the floor square round `mid`, drawn in toward `to`, `k` of the way (at 1 there are none).
pub fn loops(fx: &mut Fx, mid: (f64, f64), to: (f64, f64), k: f64, grown: f64, b: f64, seed: u32) {
    if k >= 1.0 || grown <= 0.0 {
        return;
    }
    for i in 0..3u32 {
        let d = |n: u64| dice(seed, 10 * u64::from(i) + n);
        let at = polar(mid, dmath::TAU * (f64::from(i) + 0.5 * d(0)) / 3.0, 20.0 + 9.0 * d(1));
        let spin = angle(to, at) + 5.0 * k * k;
        let at = polar(to, spin, dist(to, at) * (1.0 - k));
        let r = (23.0 + 9.0 * d(2)) * grown * (1.0 - 0.6 * k) * (1.0 + 0.03 * wave(b + d(3)));
        let mut pen = fx.floor();
        for (w, col) in [(16.0, INK), (13.0, CREAM), (8.6, LAID)] {
            pen.ring(at, r, w * (1.0 - 0.4 * k), col, 1.0);
        }
        let a = dmath::TAU * (d(4) + 0.25 * b);
        pen.arc(at, r, 5.0, a, a + 0.9, LAID_SHINE, 1.0);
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
    t.oval((0.0, 0.0), 0.96 * r, 0.96 * r, TAPE).flat();
    for i in 0..5 {
        let a = turn * dmath::TAU + f64::from(i) * dmath::PI / 5.0;
        let (bow, side) = (0.62 * r * if i % 2 == 0 { 1.0 } else { -1.0 }, a + dmath::PI / 2.0);
        let line: Vec<(f64, f64)> = (0..=6)
            .map(|j| {
                let x = f64::from(j) / 3.0 - 1.0;
                polar(polar((0.0, 0.0), a, 0.9 * r * x), side, bow * (1.0 - x * x))
            })
            .collect();
        for l in line.windows(2) {
            t.rod(l[0], l[1], 0.075 * r, DARK).flat();
        }
        for l in line.windows(2) {
            t.rod(l[0], l[1], 0.035 * r, if i == 1 { CREAM } else { SHINE }).flat();
        }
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
    for (i, out) in [0.88, 0.76, 0.64, 0.52].into_iter().enumerate() {
        t.oval((0.0, 0.0), out * r, out * r, if i % 2 == 0 { DEEP } else { GOLD })
            .flat();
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
