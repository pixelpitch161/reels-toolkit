//! RUN RINGS, round 2 of the Soprillo restyle: four try-out looks for the same lap, from Aedan's round 1 picks
//! (QR1 live wire redrawn, QR9 sparkler, QR17 sax keys, QR21 afterimage whirl). A fight asks for one with its lab
//! code (`lab = ["QR9"]`); without one, today's live wire is drawn (`attacks::rings`) and nothing here runs. Only
//! the picture changes: the fight and its sound are the same. They go when the pick is built.
//!
//! The picture is 360 x 640 here (it is shown three times as large), so a line 3 pixels wide is 9 on the video.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Value;
use bf_picture::bold::px::{self, Surface};
use bf_picture::bold::{self, floor};
use bf_picture::camera::{Cam, V3};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;

use super::attacks::{Cx, INK, P2, WHITE, recent, sdir, walk};
use super::look::{CANARY, GOLD};

const HOT: V3 = [255.0, 138.0, 30.0];
const EMBER: V3 = [200.0, 84.0, 30.0];
const SMOKE: V3 = [150.0, 144.0, 164.0];
const BRASS: V3 = [243.0, 193.0, 58.0];
const BRASS_HI: V3 = [255.0, 243.0, 176.0];
const PEARL: V3 = [248.0, 243.0, 233.0];
const PEARL_SH: V3 = [222.0, 238.0, 255.0];
const PAD: V3 = [46.0, 31.0, 20.0];
const CREAM: V3 = [255.0, 251.0, 208.0];
const SOOT: V3 = [30.0, 22.0, 42.0];
const SOOT_RIM: V3 = [128.0, 114.0, 156.0];
const PUFF: V3 = [244.0, 241.0, 255.0];

/// The four looks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Run {
    /// QR1: a canary live wire with a white pixel bolt.
    Wire,
    /// QR9: a sparkler's crackling line, and a Catherine wheel for the catch.
    Sparkler,
    /// QR17: a brass rod of pearl sax keys that clack shut.
    Keys,
    /// QR21: canary afterimages of the Soprillo all the way round.
    Whirl,
}

/// The look this fight asks for, if any.
pub(super) fn run_look(p: &PictureCtx) -> Option<Run> {
    let Some(Value::List(codes)) = p.rec.rules.get("lab") else {
        return None;
    };
    codes.iter().find_map(|v| match v {
        Value::Str(c) => match c.as_str() {
            "QR1" => Some(Run::Wire),
            "QR9" => Some(Run::Sparkler),
            "QR17" => Some(Run::Keys),
            "QR21" => Some(Run::Whirl),
            _ => None,
        },
        _ => None,
    })
}

// ------------------------------------------------------------------------------------------ the laps

/// A lap as its events tell it: when it began, which way it turns (1 or -1), its radius and centre (ring units)
/// and the points it ran through, each with its time.
#[derive(Clone, Default)]
struct Lap {
    t0: f64,
    hand: f64,
    r: f64,
    c: [f64; 2],
    pts: Vec<(f64, [f64; 2])>,
}

/// A lap that closed: when, whether it caught the enemy and where (the hit's place).
struct Snap {
    t: f64,
    seed: u64,
    hit: bool,
    lap: Lap,
}

/// The fighter's RUN RINGS at `t`: the lap it is running, the last one it was knocked out of and the last one
/// that closed.
struct Runs {
    lap: Option<Lap>,
    gone: Option<(f64, Lap)>,
    snap: Option<Snap>,
}

fn runs(p: &PictureCtx, k: usize, t: f64) -> Runs {
    let mut out = Runs {
        lap: None,
        gone: None,
        snap: None,
    };
    for e in recent(p, k, t, 9.0) {
        match e.kind.as_str() {
            "fx_lap" => {
                out.lap = Some(Lap {
                    t0: e.t,
                    hand: if e.f(3) < 0.0 { -1.0 } else { 1.0 },
                    r: e.f(4),
                    c: [e.f(6), e.f(7)],
                    pts: Vec::new(),
                });
                out.gone = None;
            }
            "fx_lap_pt" => {
                if let Some(l) = &mut out.lap {
                    l.pts.push((e.t, [e.f(3), e.f(4)]));
                }
            }
            "ring_snap" => {
                let mut lap = out.lap.take().unwrap_or_default();
                lap.c = [e.f(3), e.f(4)];
                lap.r = e.f(5).max(0.2);
                out.snap = Some(Snap {
                    t: e.t,
                    seed: (e.t * 1000.0) as u64,
                    hit: e.i(6) == 1,
                    lap,
                });
            }
            "ring_break" => {
                if let Some(l) = out.lap.take() {
                    out.gone = Some((e.t, l));
                }
            }
            _ => {}
        }
    }
    out
}

/// What a look's drawing needs: the frame, the enemy (ring point, radius in ring units, its floor row on the
/// screen) and the flicker clocks.
struct Rx<'a, 'b> {
    c: &'a Cx<'b>,
    cam: &'a Cam,
    t: f64,
    foe_at: [f64; 2],
    foe_r: f64,
    /// The enemy as drawn (centre, radius), or where it stands.
    foe: (P2, f64),
    me_r: f64,
    /// 15 and 20 steps a second: pixel flicker.
    f15: u64,
    f20: u64,
}

fn rx<'a, 'b>(k: usize, c: &'a Cx<'b>, f: &FrameCtx<'_>) -> Rx<'a, 'b> {
    let o = &f.fs[1 - k];
    let foe_at = o.p;
    let at = bold::at(c.cam, foe_at[0], foe_at[1], 0.5);
    Rx {
        c,
        cam: c.cam,
        t: c.t,
        foe_at,
        foe_r: 0.6 * o.scale,
        foe: c.foe.unwrap_or((at, 20.0)),
        me_r: c.me.map_or(20.0, |b| b.1),
        f15: (c.t * 15.0) as u64,
        f20: (c.t * 20.0) as u64,
    }
}

impl Rx<'_, '_> {
    /// The enemy's floor row on the screen: what of a floor ring round it is above this row is behind it.
    fn foe_floor(&self) -> f64 {
        bold::at(self.cam, self.foe_at[0], self.foe_at[1], 0.0).1
    }

    /// A surface that keeps what is drawn behind the Soprillo, and behind the enemy above the row `cut` (`None`:
    /// all of it).
    fn behind<'s, S: Surface + ?Sized>(&self, s: &'s mut S, cut: Option<f64>) -> Behind<'s, S> {
        let mut holes = Vec::new();
        if let Some(m) = self.c.me {
            holes.push((m.0, m.1 * 1.04, f64::INFINITY));
        }
        if self.c.foe.is_some() {
            holes.push((self.foe.0, self.foe.1 * 1.02, cut.unwrap_or(f64::INFINITY)));
        }
        Behind { s, holes }
    }
}

/// A picture with holes: nothing is drawn inside a hole's disc above its row, so what is drawn through it sits
/// behind the balls (and a floor ring round one passes in front of it below its floor row).
struct Behind<'a, S: Surface + ?Sized> {
    s: &'a mut S,
    holes: Vec<(P2, f64, f64)>,
}

impl<S: Surface + ?Sized> Behind<'_, S> {
    fn open(&self, x: i32, y: i32) -> bool {
        let (cx, cy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
        self.holes
            .iter()
            .all(|(c, r, cut)| cy >= *cut || (cx - c.0) * (cx - c.0) + (cy - c.1) * (cy - c.1) > r * r)
    }
}

impl<S: Surface + ?Sized> Surface for Behind<'_, S> {
    fn size(&self) -> (usize, usize) {
        self.s.size()
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.open(x, y) {
            self.s.mix(x, y, col, a);
        }
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.open(x, y) {
            self.s.add(x, y, col, a);
        }
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        if self.open(x, y) {
            self.s.dim(x, y, k);
        }
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        if self.open(x, y) {
            self.s.grey(x, y, k);
        }
    }
}

// ------------------------------------------------------------------------------------------ geometry

fn scr(cam: &Cam, pts: &[[f64; 2]], y: f64) -> Vec<P2> {
    pts.iter().map(|q| bold::at(cam, q[0], q[1], y)).collect()
}

fn circle(c: [f64; 2], r: f64, n: usize) -> Vec<[f64; 2]> {
    (0..=n)
        .map(|i| {
            let a = TAU * i as f64 / n as f64;
            [c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a)]
        })
        .collect()
}

/// The first of the lap's points on its circle: it runs in from wherever it was, and the fence is the circle.
fn join(l: &Lap) -> Option<usize> {
    l.pts
        .iter()
        .position(|p| (dmath::hypot(p.1[0] - l.c[0], p.1[1] - l.c[1]) - l.r).abs() < 0.2)
}

/// The line a lap has drawn by `t`: from where it joined its circle (before that, only its last moment).
fn path(l: &Lap, t: f64) -> Vec<[f64; 2]> {
    let from = join(l).unwrap_or_else(|| l.pts.iter().position(|p| p.0 > t - 0.2).unwrap_or(l.pts.len()));
    l.pts[from..].iter().map(|p| p.1).collect()
}

/// The ring a lap closes: a clean circle of its radius from where its line began, the way it ran, closed.
fn closed(l: &Lap) -> Vec<[f64; 2]> {
    let first = join(l)
        .and_then(|j| l.pts.get(j))
        .or(l.pts.first())
        .map_or([l.c[0] + l.r, l.c[1]], |p| p.1);
    let a0 = dmath::atan2(first[1] - l.c[1], first[0] - l.c[0]);
    (0..=72)
        .map(|i| {
            let a = a0 + l.hand * TAU * f64::from(i) / 72.0;
            [l.c[0] + l.r * dmath::cos(a), l.c[1] + l.r * dmath::sin(a)]
        })
        .collect()
}

/// The closed lap pulled `k` of the way in, round `to` at radius `r_to` (ring units); `k` may overshoot 1.
fn pulled(l: &Lap, to: [f64; 2], r_to: f64, k: f64) -> Vec<[f64; 2]> {
    let kc = k.clamp(0.0, 1.0);
    let cc = [l.c[0] + (to[0] - l.c[0]) * kc, l.c[1] + (to[1] - l.c[1]) * kc];
    let s = 1.0 + (r_to / l.r.max(0.2) - 1.0) * k;
    closed(l)
        .iter()
        .map(|q| [cc[0] + (q[0] - l.c[0]) * s, cc[1] + (q[1] - l.c[1]) * s])
        .collect()
}

/// The line being drawn: its points and where the Soprillo is now.
fn line_now(x: &Rx, l: &Lap, y: f64) -> Vec<P2> {
    let mut v: Vec<P2> = scr(x.cam, &path(l, x.t), y);
    if !v.is_empty() {
        v.push(bold::at(x.cam, x.c.pos[0], x.c.pos[1], y));
    }
    v
}

/// Overshooting ease: past 1 and back, for a snap.
fn back(u: f64) -> f64 {
    let v = u.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.701_58 * v * v * v + 1.701_58 * v * v
}

fn len_of(pts: &[P2]) -> f64 {
    pts.windows(2)
        .map(|w| dmath::hypot(w[1].0 - w[0].0, w[1].1 - w[0].1))
        .sum()
}

/// `n` points spread evenly along `pts` by length, each with its direction.
fn even(pts: &[P2], n: usize) -> Vec<(P2, P2)> {
    let l = len_of(pts);
    if n == 0 || l < 1e-6 {
        return Vec::new();
    }
    let mut out = walk(pts, l / n as f64);
    out.truncate(n);
    out
}

/// The piece of `pts` from `u0` to `u1` of its length.
fn part(pts: &[P2], u0: f64, u1: f64) -> Vec<P2> {
    let l = len_of(pts);
    let (a, b) = (u0 * l, u1 * l);
    let mut out = Vec::new();
    let mut run = 0.0;
    for w in pts.windows(2) {
        let sl = dmath::hypot(w[1].0 - w[0].0, w[1].1 - w[0].1);
        if sl < 1e-9 {
            continue;
        }
        let at = |d: f64| {
            let u = ((d - run) / sl).clamp(0.0, 1.0);
            (w[0].0 + (w[1].0 - w[0].0) * u, w[0].1 + (w[1].1 - w[0].1) * u)
        };
        if run + sl >= a && run <= b {
            if out.is_empty() {
                out.push(at(a.max(run)));
            }
            out.push(at(b.min(run + sl)));
        }
        run += sl;
    }
    out
}

/// Whether the enemy is leaning on the drawn part of the lap (the fence holding it), and the ring point where.
fn pressed(x: &Rx, l: &Lap) -> Option<[f64; 2]> {
    let first = l.pts.first()?.1;
    let rel = [x.foe_at[0] - l.c[0], x.foe_at[1] - l.c[1]];
    let d = dmath::hypot(rel[0], rel[1]);
    if (d - (l.r - x.foe_r * 0.55)).abs() > 0.05 || d < 1e-6 {
        return None;
    }
    let ang = |q: [f64; 2]| dmath::atan2(q[1] - l.c[1], q[0] - l.c[0]);
    let a0 = ang(first);
    let mut swept = 0.0;
    let mut last = a0;
    for q in l.pts.iter().map(|p| p.1).chain(std::iter::once(x.c.pos)) {
        let a = ang(q);
        let mut da = a - last;
        while da > PI {
            da -= TAU;
        }
        while da < -PI {
            da += TAU;
        }
        swept += da;
        last = a;
    }
    let mut along = (dmath::atan2(rel[1], rel[0]) - a0) * swept.signum();
    while along < 0.0 {
        along += TAU;
    }
    while along >= TAU {
        along -= TAU;
    }
    (along < swept.abs() - 0.12).then(|| [l.c[0] + rel[0] / d * l.r, l.c[1] + rel[1] / d * l.r])
}

// ------------------------------------------------------------------------------------------ pixel kit

fn sq<S: Surface + ?Sized>(s: &mut S, c: P2, h: f64, col: V3, a: f64) {
    let (x0, y0) = ((c.0 - h).round(), (c.1 - h).round());
    let (x1, y1) = ((c.0 + h).round().max(x0 + 1.0), (c.1 + h).round().max(y0 + 1.0));
    px::poly(s, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col, a);
}

fn ink_sq<S: Surface + ?Sized>(s: &mut S, c: P2, h: f64, col: V3, edge: V3, a: f64) {
    sq(s, c, h + 1.0, edge, a);
    sq(s, c, h, col, a);
}

fn ell<S: Surface + ?Sized>(s: &mut S, c: P2, rx: f64, ry: f64, col: V3, a: f64) {
    if rx < 0.3 || ry < 0.3 {
        return;
    }
    let pts: Vec<P2> = (0..32)
        .map(|i| {
            let an = TAU * f64::from(i) / 32.0;
            (c.0 + rx * dmath::cos(an), c.1 + ry * dmath::sin(an))
        })
        .collect();
    px::poly(s, &pts, col, a);
}

/// A star with a thick dark edge.
#[allow(clippy::too_many_arguments)]
fn star<S: Surface + ?Sized>(s: &mut S, c: P2, ro: f64, ri: f64, n: usize, rot: f64, col: V3, a: f64, edge: f64) {
    if ro < 1.0 {
        return;
    }
    let pts = px::star_points(c, ro, ri, n, rot);
    let mut ring = pts.clone();
    ring.push(pts[0]);
    px::polyline(s, &ring, edge, INK, a);
    px::poly(s, &pts, col, a);
}

/// A bolt along `pts` in hard pixel steps: points every `step` pixels thrown up to `amp` off the line (the ends
/// pinned), on whole pixels.
fn step_bolt(pts: &[P2], amp: f64, seed: u64, step: f64) -> Vec<P2> {
    let w = walk(pts, step);
    let n = w.len();
    let mut out: Vec<P2> = w
        .iter()
        .enumerate()
        .map(|(i, (q, d))| {
            let o = if i == 0 || i + 1 == n {
                0.0
            } else {
                (px::rnd(seed, i as u64) - 0.5) * 2.0 * amp
            };
            ((q.0 - d.1 * o).round(), (q.1 + d.0 * o).round())
        })
        .collect();
    if let Some(&l) = pts.last() {
        out.push((l.0.round(), l.1.round()));
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn zap<S: Surface + ?Sized>(s: &mut S, p: P2, q: P2, amp: f64, seed: u64, w: f64, col: V3, a: f64) {
    let b = step_bolt(&[p, q], amp, seed, 5.0);
    px::polyline(s, &b, w + 2.0, INK, a);
    px::polyline(s, &b, w, col, a);
}

/// A dashed line along `pts`: `on` pixels drawn, `off` skipped, sliding by `phase`.
#[allow(clippy::too_many_arguments)]
fn dashes<S: Surface + ?Sized>(s: &mut S, pts: &[P2], on: f64, off: f64, phase: f64, w: f64, col: V3, a: f64) {
    let l = len_of(pts);
    if l < 1.0 {
        return;
    }
    let per = on + off;
    let mut d = phase.rem_euclid(per) - per;
    while d < l {
        let (u0, u1) = (d.max(0.0) / l, ((d + on).min(l)) / l);
        if u1 > u0 {
            px::polyline(s, &part(pts, u0, u1), w, col, a);
        }
        d += per;
    }
}

/// `n` square bits thrown from `c` `age` seconds ago: they fly out round `a0` (within `spread`), slow, fall with
/// `grav` (negative rises) and shrink, each in its colour with an `edge` round it.
#[allow(clippy::too_many_arguments)]
fn bits<S: Surface + ?Sized>(
    s: &mut S,
    c: P2,
    age: f64,
    life: f64,
    n: u64,
    speed: f64,
    seed: u64,
    cols: &[V3],
    edge: V3,
    h: f64,
    grav: f64,
    a0: f64,
    spread: f64,
) {
    if age < 0.0 || age >= life || cols.is_empty() {
        return;
    }
    for i in 0..n {
        let own = life * (0.6 + 0.4 * px::rnd(seed, i * 3 + 2));
        if age > own {
            continue;
        }
        let ang = a0 + (px::rnd(seed, i * 3) - 0.5) * spread;
        let v = speed * (0.35 + 0.65 * px::rnd(seed, i * 3 + 1));
        let d = v * age * (1.0 - 0.5 * age / own);
        let q = (
            c.0 + dmath::cos(ang) * d,
            c.1 + dmath::sin(ang) * d * 0.8 + 0.5 * grav * age * age,
        );
        let hh = (h * (1.0 - 0.5 * age / own)).max(0.5);
        ink_sq(s, q, hh, cols[i as usize % cols.len()], edge, 1.0);
    }
}

/// A cartoon puff: a cluster of round lumps in `col` with a dark edge.
fn puff<S: Surface + ?Sized>(s: &mut S, c: P2, r: f64, col: V3, a: f64, seed: u64) {
    if r < 1.0 {
        return;
    }
    let lumps: Vec<(P2, f64)> = (0..6u64)
        .map(|i| {
            let an = TAU * i as f64 / 6.0 + px::rnd(seed, i);
            let q = (c.0 + dmath::cos(an) * r * 0.55, c.1 + dmath::sin(an) * r * 0.38);
            (q, r * (0.42 + 0.2 * px::rnd(seed, i + 9)))
        })
        .chain(std::iter::once((c, r * 0.6)))
        .collect();
    for (q, rr) in &lumps {
        px::disc(s, *q, rr + 1.2, INK, a);
    }
    for (q, rr) in &lumps {
        px::disc(s, *q, *rr, col, a);
    }
}

/// A word in the pixel font, `scale` pixels a font pixel, centred on `c`, in `col` inside a dark edge `edge`
/// pixels thick.
fn word<S: Surface + ?Sized>(s: &mut S, text: &str, scale: u32, c: P2, col: V3, a: f64, edge: u32) {
    let m = font::text_mask(text, scale.max(1));
    let o = font::dilate(&m, edge);
    let put = |s: &mut S, mask: &Img<u8>, off: f64, col: V3| {
        let (x0, y0) = (
            (c.0 - m.w as f64 / 2.0 - off).round(),
            (c.1 - m.h as f64 / 2.0 - off).round(),
        );
        for yy in 0..mask.h {
            for xx in 0..mask.w {
                if mask.px(xx, yy)[0] != 0 {
                    s.mix((x0 + xx as f64) as i32, (y0 + yy as f64) as i32, col, a);
                }
            }
        }
    };
    put(s, &o, f64::from(edge), INK);
    put(s, &m, 0.0, col);
}

// ------------------------------------------------------------------------------------------ the hooks

/// Everything RUN RINGS draws over the picture (`after_grade`), in the look `look`.
pub(super) fn ink(look: Run, k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx, f: &FrameCtx<'_>) {
    let x = rx(k, c, f);
    let rs = runs(p, k, x.t);
    if let Some((t0, l)) = &rs.gone {
        let age = x.t - t0;
        match look {
            Run::Wire => wire_broke(&x, img, l, age),
            Run::Sparkler => spark_broke(&x, img, l, age),
            Run::Keys => keys_broke(&x, img, l, age),
            Run::Whirl => whirl_broke(&x, img, l, age),
        }
    }
    if let Some(s) = &rs.snap {
        match look {
            Run::Wire => wire_snap(&x, img, s),
            Run::Sparkler => spark_snap(&x, img, s),
            Run::Keys => keys_snap(&x, img, s),
            Run::Whirl => whirl_snap(&x, img, s),
        }
    }
    if let Some(l) = &rs.lap {
        let lean = pressed(&x, l);
        match look {
            Run::Wire => wire_lap(&x, img, l, lean),
            Run::Sparkler => spark_lap(&x, img, l, lean),
            Run::Keys => keys_lap(&x, img, l, lean),
            Run::Whirl => whirl_lap(&x, img, l, lean),
        }
    }
}

/// The catch's burst, on top of the hit flash, the HP ring and the numbers (`after_post`).
pub(super) fn post(look: Run, k: usize, p: &PictureCtx, img: &mut Img<u8>, c: &Cx, f: &FrameCtx<'_>) {
    let x = rx(k, c, f);
    let rs = runs(p, k, x.t);
    if let Some(s) = &rs.snap
        && s.hit
    {
        let age = x.t - s.t;
        match look {
            Run::Wire => wire_burst(&x, img, s, age),
            Run::Sparkler => spark_burst(&x, img, s, age),
            Run::Keys => keys_burst(&x, img, s, age),
            Run::Whirl => whirl_burst(&x, img, s, age),
        }
    }
}

/// The marks RUN RINGS leaves on the floor (`canvas`).
pub(super) fn canvas(look: Run, k: usize, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
    let rs = runs(p, k, t);
    if look == Run::Sparkler
        && let Some(l) = &rs.lap
        && !l.pts.is_empty()
    {
        // the sparkler lights the floor under it
        let me = c.fs[k].p;
        floor::disc(ic, c, me[0], me[1], 0.9, [1.0, 0.62, 0.18], 0.55);
    }
    let Some(s) = &rs.snap else {
        return;
    };
    let age = t - s.t;
    if s.hit {
        // where the enemy was caught: the hit's place
        let at = recent(p, k, t, 9.0)
            .find(|e| e.kind == "hit" && bold::how(e) == "ring" && (e.t - s.t).abs() < 1e-6)
            .map_or(s.lap.c, |e| [e.f(5), e.f(6)]);
        let (flash, tint) = match look {
            Run::Wire => (0.3, [1.5, 1.35, 0.15]),
            Run::Sparkler => (0.4, [1.6, 0.95, 0.3]),
            Run::Keys => (0.2, [1.3, 1.05, 0.45]),
            Run::Whirl => (0.25, [1.5, 1.35, 0.15]),
        };
        if age < flash {
            floor::disc(ic, c, at[0], at[1], 1.15, tint, 1.2 * (1.0 - age / flash));
        }
        if age < 1.4 {
            floor::ring(
                ic,
                c,
                at[0],
                at[1],
                0.7,
                0.14,
                [-0.6, -0.6, -0.5],
                0.9 * (1.0 - age / 1.4),
            );
        }
    } else if look == Run::Sparkler && (0.4..1.6).contains(&age) {
        // the wheel burnt out on the bare floor
        floor::shade(ic, c, s.lap.c[0], s.lap.c[1], 0.4, 0.55 * (1.0 - (age - 0.4) / 1.2));
    }
}

// ------------------------------------------------------------------------------------------ QR1 live wire

/// The wire: a canary core with a dark edge, a white bolt jumping along it in pixel steps and square sparks
/// hopping off it. `bare` draws the wire alone.
fn wire<S: Surface + ?Sized>(s: &mut S, pts: &[P2], hot: f64, seed: u64, f15: u64, bare: bool) {
    if pts.len() < 2 {
        return;
    }
    px::polyline(s, pts, 6.0, INK, 1.0);
    px::polyline(s, pts, 4.0, CANARY, 1.0);
    let b = step_bolt(pts, 3.0 + 2.5 * hot, seed + f15 * 7, 6.0);
    px::polyline(s, &b, 3.6 + hot, INK, 1.0);
    px::polyline(s, &b, 1.6 + hot, WHITE, 1.0);
    if bare {
        return;
    }
    for (i, (q, _)) in walk(pts, 11.0).iter().enumerate() {
        let i = i as u64;
        if px::rnd(f15 * 13 + seed, i) < 0.25 {
            let at = (
                q.0 + (px::rnd(f15, i) - 0.5) * 10.0,
                q.1 - 3.0 - px::rnd(f15, i + 3) * 6.0,
            );
            ink_sq(s, at, 1.0, if i % 2 == 1 { WHITE } else { CANARY }, INK, 1.0);
        }
    }
}

fn wire_lap(x: &Rx, img: &mut Pic, l: &Lap, lean: Option<[f64; 2]>) {
    let seed = (l.t0 * 1000.0) as u64;
    // where it will close: a dashed ring crawling round
    let round = scr(x.cam, &circle(l.c, l.r, 96), 0.02);
    {
        let mut b = x.behind(img, None);
        dashes(&mut b, &round, 5.0, 5.0, -x.t * 23.0 * l.hand, 3.0, INK, 0.75);
        dashes(&mut b, &round, 5.0, 5.0, -x.t * 23.0 * l.hand, 1.5, CANARY, 0.95);
    }
    let line = line_now(x, l, 0.05);
    if line.len() < 2 {
        return;
    }
    wire(&mut x.behind(img, None), &line, 0.0, seed, x.f15, false);
    // the start, where it will close
    px::disc(img, line[0], 3.4, INK, 1.0);
    px::disc(img, line[0], 2.0, WHITE, 1.0);
    // chips kicked up at its feet
    let foot = line[line.len() - 1];
    let beat6 = (x.t * 6.0).floor();
    bits(
        &mut x.behind(img, None),
        foot,
        x.t - beat6 / 6.0,
        0.25,
        6,
        90.0,
        beat6 as u64 + seed,
        &[WHITE, CANARY],
        INK,
        0.8,
        300.0,
        -PI / 2.0,
        2.4,
    );
    // the fence holding the enemy: it crackles where they lean on it
    if let Some(q) = lean {
        let at = bold::at(x.cam, q[0], q[1], 0.08);
        let step = x.t * 6.0;
        bits(
            img,
            at,
            (step - step.floor()) / 6.0,
            0.17,
            8,
            170.0,
            step as u64,
            &[CANARY, WHITE],
            INK,
            1.0,
            300.0,
            -PI / 2.0,
            TAU,
        );
        if x.f15 % 3 != 2 {
            zap(img, at, x.foe.0, 4.0, x.f15 + 21, 1.2, WHITE, 1.0);
        }
    }
}

fn wire_snap(x: &Rx, img: &mut Pic, s: &Snap) {
    let age = x.t - s.t;
    if s.lap.pts.len() < 3 || age > 1.2 {
        return;
    }
    if s.hit {
        // the ring jerks tight round them
        if age < 0.45 && (age * 30.0) as i64 % 4 != 3 {
            let ring = scr(x.cam, &pulled(&s.lap, x.foe_at, x.foe_r + 0.07, back(age / 0.13)), 0.05);
            let cut = Some(x.foe_floor());
            wire(&mut x.behind(img, cut), &ring, 1.0 - age / 0.45, s.seed, x.f15, false);
        }
        if age > 0.08 && age < 0.45 {
            let u = (age - 0.08) / 0.37;
            let r = x.foe.1 + 8.0 + 47.0 * bold::ease_out(u);
            let at = (x.foe.0.0, x.foe.0.1 + 4.0);
            px::ring(img, at, r, 3.4 * (1.0 - u) + 1.0, INK, 1.0);
            px::ring(img, at, r, 1.7 * (1.0 - u) + 0.3, CANARY, 1.0);
        }
    } else {
        // closed on nothing: it shrinks to a spark and pops in black pixel smoke
        let c = bold::at(x.cam, s.lap.c[0], s.lap.c[1], 0.05);
        if age < 0.32 {
            let k = bold::ease_in((age / 0.3).min(1.0));
            let ring = scr(x.cam, &pulled(&s.lap, s.lap.c, s.lap.r * 0.12, k), 0.05);
            wire(&mut x.behind(img, None), &ring, 0.5, s.seed, x.f15, false);
        }
        if age > 0.26 && age < 0.36 {
            star(img, c, 14.0, 3.4, 6, 0.3, WHITE, 1.0, 2.0);
        }
        bits(
            img,
            (c.0, c.1 - 3.0),
            age - 0.28,
            0.8,
            16,
            70.0,
            s.seed + 77,
            &[SOOT, SOOT, [60.0, 48.0, 80.0]],
            SOOT_RIM,
            2.0,
            -60.0,
            -PI / 2.0,
            PI * 1.4,
        );
        bits(
            img,
            c,
            age - 0.28,
            0.3,
            8,
            110.0,
            s.seed + 13,
            &[CANARY],
            INK,
            1.0,
            200.0,
            0.0,
            TAU,
        );
    }
}

fn wire_burst(x: &Rx, img: &mut Img<u8>, s: &Snap, age: f64) {
    let (fc, fr) = x.foe;
    // eight bolts strike in from the ring
    if age < 0.26 && s.lap.pts.len() > 2 {
        let ring = scr(x.cam, &pulled(&s.lap, x.foe_at, x.foe_r + 0.07, 0.35), 0.05);
        let n = ring.len() - 1;
        for j in 0..8usize {
            let q = ring[j * n / 8];
            let col = if j % 2 == 1 { CANARY } else { WHITE };
            zap(img, q, fc, 5.0, s.seed + x.f15 * 7 + j as u64, 1.6, col, 1.0);
        }
    }
    // a hard white star on the hit
    if age < 0.16 {
        let u = age / 0.16;
        star(
            img,
            fc,
            fr * (1.05 + 1.5 * u * (1.0 - 0.6 * u)),
            fr * (0.42 + 0.35 * u),
            8,
            s.seed as f64,
            WHITE,
            1.0,
            2.6,
        );
    }
    // then arcs crawl over them
    if age > 0.16 && age < 0.8 {
        for j in 0..3u64 {
            let a0 = px::rnd(x.f15 * 3 + s.seed, j) * TAU;
            let a1 = a0 + 1.5;
            let from = (fc.0 + fr * dmath::cos(a0), fc.1 + fr * dmath::sin(a0));
            let to = (fc.0 + fr * dmath::cos(a1), fc.1 + fr * dmath::sin(a1));
            zap(
                img,
                from,
                to,
                3.5,
                x.f15 * 5 + j,
                1.0,
                if j == 0 { WHITE } else { CANARY },
                1.0,
            );
        }
    }
    bits(
        img,
        fc,
        age - 0.05,
        0.5,
        16,
        240.0,
        s.seed,
        &[CANARY, WHITE],
        INK,
        1.2,
        300.0,
        0.0,
        TAU,
    );
}

fn wire_broke(x: &Rx, img: &mut Pic, l: &Lap, age: f64) {
    if age > 0.6 || l.pts.len() < 2 {
        return;
    }
    // the line breaks into pieces that drop and blink out
    let line = scr(x.cam, &path(l, x.t - age), 0.05);
    if line.len() < 2 {
        return;
    }
    let mut b = x.behind(img, None);
    for j in 0..7usize {
        let drop = (age - j as f64 * 0.045).max(0.0);
        let on = drop < 0.18 || ((drop * 24.0) as usize + j).is_multiple_of(2);
        if drop < 0.42 && on {
            let piece: Vec<P2> = part(&line, j as f64 / 7.0 + 0.012, (j + 1) as f64 / 7.0 - 0.012)
                .iter()
                .map(|q| (q.0, q.1 + 260.0 * drop * drop))
                .collect();
            px::polyline(&mut b, &piece, 6.0, INK, 1.0);
            px::polyline(&mut b, &piece, 4.0, CANARY, 1.0);
        }
    }
    let end = line[line.len() - 1];
    if age < 0.1 {
        star(img, end, 15.0, 3.4, 6, 0.5, WHITE, 1.0, 2.0);
    }
    bits(
        img,
        end,
        age,
        0.4,
        14,
        210.0,
        (l.t0 * 1000.0) as u64,
        &[WHITE, CANARY],
        INK,
        1.0,
        300.0,
        0.0,
        TAU,
    );
}

// ------------------------------------------------------------------------------------------ QR9 sparkler

/// The colour of a spark line at heat `f` (0 cold to 1 just lit).
fn heat_col(f: f64) -> V3 {
    if f > 0.72 {
        WHITE
    } else if f > 0.48 {
        CANARY
    } else if f > 0.26 {
        HOT
    } else {
        EMBER
    }
}

/// The sparkler's line: short hot segments that cool along it and crackle with streaks every frame. `heat(u)`
/// is the heat `u` of the way along it.
fn sparkle<S: Surface + ?Sized>(s: &mut S, pts: &[P2], heat: &dyn Fn(f64) -> f64, seed: u64, f20: u64, bare: bool) {
    let w = walk(pts, 2.0);
    let n = w.len();
    if n < 2 {
        return;
    }
    let lift = |q: P2| (q.0, q.1 - 2.0);
    for pass in 0..2 {
        for i in (0..n - 1).step_by(4) {
            let f = heat(i as f64 / n as f64);
            if f <= 0.0 {
                continue;
            }
            let seg: Vec<P2> = w[i..(i + 5).min(n)].iter().map(|(q, _)| lift(*q)).collect();
            if pass == 0 {
                px::polyline(s, &seg, 3.6, INK, 1.0);
            } else {
                px::polyline(s, &seg, 1.6, heat_col(f), 1.0);
            }
        }
    }
    if bare {
        return;
    }
    for (i, (q, _)) in w.iter().enumerate() {
        let f = heat(i as f64 / n as f64);
        if f <= 0.15 {
            continue;
        }
        let iu = i as u64;
        let col = if f > 0.7 {
            if px::rnd(f20, iu) < 0.5 { WHITE } else { CANARY }
        } else if f > 0.4 {
            CANARY
        } else {
            HOT
        };
        let kk = if f > 0.65 {
            3
        } else if f > 0.35 {
            2
        } else {
            1
        };
        let p0 = lift(*q);
        for j in 0..kk {
            if px::rnd(f20 + 3, iu * 5 + j) > 0.5 + 0.4 * f {
                continue;
            }
            let ang = px::rnd(f20 + seed, iu * 3 + j) * TAU;
            let len = (3.5 + 8.5 * px::rnd(f20, iu + j * 7)) * f;
            let p1 = (p0.0 + dmath::cos(ang) * len, p0.1 + dmath::sin(ang) * len * 0.8);
            px::line(s, p0, p1, 2.6, INK, 0.55);
            px::line(s, p0, p1, if f > 0.6 { 1.3 } else { 1.0 }, col, 1.0);
        }
        if f < 0.4 && i % 6 == 0 {
            px::disc(s, (q.0 + 1.0, q.1 - 5.0 - 6.0 * (0.4 - f)), 1.5, SMOKE, 0.45);
        }
    }
}

/// Heat along a lap's line: it cools over 1.4 s after it was drawn.
fn lap_heat(l: &Lap, t: f64) -> impl Fn(f64) -> f64 {
    let span = (t - l.pts.first().map_or(t, |p| p.0)).max(0.05);
    move |u: f64| 0.2 + 0.8 * (1.0 - (1.0 - u) * span / 1.4).clamp(0.0, 1.0)
}

/// A Catherine wheel: six short comet arcs whirling round `c` at radius `r` (squashed a little), turned `rot`,
/// each throwing sparks off its head along the turn.
fn wheel<S: Surface + ?Sized>(s: &mut S, c: P2, r: f64, rot: f64, seed: u64, f20: u64) {
    for j in 0..6u64 {
        let a0 = rot + j as f64 * TAU / 6.0;
        let arc: Vec<P2> = (0..=6)
            .map(|m| {
                let an = a0 + f64::from(m) * 0.09;
                (c.0 + dmath::cos(an) * r, c.1 + dmath::sin(an) * r * 0.82)
            })
            .collect();
        let head = arc[6];
        let an = a0 + 0.54;
        // sparks fly off the head, out along the way it turns
        for i in 0..5u64 {
            let sp = an + PI / 2.0 + (px::rnd(f20 * 11 + j + seed, i) - 0.5) * 1.2;
            let l = 5.0 + 9.0 * px::rnd(f20 * 5 + j, i + 9);
            let q = (head.0 + dmath::cos(sp) * l, head.1 + dmath::sin(sp) * l * 0.82);
            px::line(s, head, q, 2.6, INK, 0.6);
            px::line(s, head, q, 1.0, if i % 2 == 0 { GOLD } else { WHITE }, 1.0);
        }
        px::polyline(s, &arc, 5.0, INK, 1.0);
        px::polyline(s, &arc, 2.4, if j % 2 == 1 { WHITE } else { CANARY }, 1.0);
        px::disc(s, head, 2.4, INK, 1.0);
        px::disc(s, head, 1.4, WHITE, 1.0);
    }
}

fn spark_lap(x: &Rx, img: &mut Pic, l: &Lap, lean: Option<[f64; 2]>) {
    let seed = (l.t0 * 1000.0) as u64;
    // the fuse: a dotted orange ring where it will close
    {
        let mut b = x.behind(img, None);
        for q in scr(x.cam, &circle(l.c, l.r, 48), 0.02).iter().skip(1) {
            px::disc(&mut b, *q, 1.6, INK, 0.8);
            px::disc(&mut b, *q, 0.9, HOT, 0.95);
        }
    }
    let line = line_now(x, l, 0.15);
    if line.len() < 2 {
        return;
    }
    sparkle(&mut x.behind(img, None), &line, &lap_heat(l, x.t), seed, x.f20, false);
    // the sparkler at its feet spits sparks
    let head = line[line.len() - 1];
    for ph in 0..3u64 {
        let cyc = x.t * 5.0 + ph as f64 / 3.0;
        bits(
            img,
            head,
            (cyc - cyc.floor()) * 0.2,
            0.2,
            6,
            150.0,
            cyc as u64 * 3 + ph,
            &[CANARY, WHITE, HOT],
            INK,
            0.6,
            200.0,
            -PI / 2.0,
            PI * 1.6,
        );
    }
    if let Some(q) = lean {
        let at = bold::at(x.cam, q[0], q[1], 0.15);
        let step = x.t * 5.0;
        bits(
            img,
            at,
            (step - step.floor()) / 5.0,
            0.2,
            12,
            170.0,
            step as u64 + 5,
            &[CANARY, WHITE],
            INK,
            0.7,
            250.0,
            -PI / 2.0,
            TAU,
        );
    }
}

fn spark_snap(x: &Rx, img: &mut Pic, s: &Snap) {
    let age = x.t - s.t;
    if s.lap.pts.len() < 3 || age > 1.2 {
        return;
    }
    let full = scr(x.cam, &closed(&s.lap), 0.15);
    if age < 0.08 {
        // the whole fuse flares
        sparkle(&mut x.behind(img, None), &full, &|_| 1.0, s.seed, x.f20, false);
    }
    let ring_px = {
        let c = bold::at(x.cam, s.lap.c[0], s.lap.c[1], 0.15);
        full.iter().map(|q| dmath::hypot(q.0 - c.0, q.1 - c.1)).sum::<f64>() / full.len() as f64
    };
    if s.hit {
        // the ring spins into a Catherine wheel and whirls in onto them
        if age < 0.16 {
            let k = bold::ease_in(age / 0.16);
            let from = ring_px.max(x.foe.1 * 2.0);
            let r = from + (x.foe.1 + 6.0 - from) * k;
            wheel(
                &mut x.behind(img, None),
                x.foe.0,
                r,
                age * 34.0 * s.lap.hand,
                s.seed,
                x.f20,
            );
        }
    } else {
        // the wheel spins on the bare floor and fizzles
        let c = bold::at(x.cam, s.lap.c[0], s.lap.c[1], 0.15);
        if age < 0.45 {
            let k = bold::ease_in(age / 0.45) * 0.9;
            wheel(
                &mut x.behind(img, None),
                c,
                ring_px * (1.0 - k) + 4.0,
                age * 24.0 * s.lap.hand,
                s.seed,
                x.f20,
            );
        }
        bits(
            img,
            c,
            age - 0.42,
            0.4,
            14,
            60.0,
            s.seed + 3,
            &[HOT, EMBER],
            INK,
            0.8,
            260.0,
            0.0,
            TAU,
        );
        if age > 0.5 && age < 1.0 {
            let u = (age - 0.5) / 0.5;
            puff(img, (c.0, c.1 - 4.0 - 12.0 * u), 9.0 + 4.0 * u, SMOKE, 1.0 - u, s.seed);
        }
    }
}

fn spark_burst(x: &Rx, img: &mut Img<u8>, s: &Snap, age: f64) {
    let (fc, fr) = x.foe;
    if age > 0.12 && age < 0.22 {
        let u = (age - 0.12) / 0.1;
        star(
            img,
            fc,
            fr * (1.2 + 0.8 * u),
            fr * 0.45,
            8,
            s.seed as f64,
            WHITE,
            1.0,
            2.6,
        );
    }
    // it pops in gold stars
    if age > 0.12 && age < 0.57 {
        let u = (age - 0.12) / 0.45;
        for j in 0..10 {
            let ang = f64::from(j) * TAU / 10.0 + 0.3;
            let d = fr * 0.7 + 50.0 * bold::ease_out(u);
            let q = (fc.0 + dmath::cos(ang) * d, fc.1 + dmath::sin(ang) * d * 0.8);
            let col = if j % 2 == 1 { CANARY } else { WHITE };
            star(
                img,
                q,
                8.0 * (1.0 - u) + 1.0,
                2.5 * (1.0 - u) + 0.5,
                5,
                f64::from(j),
                col,
                1.0,
                1.6,
            );
        }
    }
    bits(
        img,
        fc,
        age - 0.12,
        0.6,
        18,
        230.0,
        s.seed + 9,
        &[GOLD, CANARY, WHITE],
        INK,
        0.9,
        260.0,
        0.0,
        TAU,
    );
}

fn spark_broke(x: &Rx, img: &mut Pic, l: &Lap, age: f64) {
    if age > 0.85 || l.pts.len() < 2 {
        return;
    }
    // the sparks drop to the floor and fizzle out
    let line = scr(x.cam, &path(l, x.t - age), 0.15);
    let mut b = x.behind(img, None);
    for (i, (q, _)) in walk(&line, 5.0).iter().enumerate() {
        if age < 0.45 {
            let col = if age < 0.25 { CANARY } else { HOT };
            ink_sq(&mut b, (q.0, q.1 + 320.0 * age * age), 1.2, col, INK, 1.0);
        }
        if age > 0.3 && i % 3 == 0 {
            let u = (age - 0.3) / 0.55;
            px::disc(&mut b, (q.0, q.1 + 13.0 - 13.0 * u), 2.0, SMOKE, 0.5 * (1.0 - u));
        }
    }
}

// ------------------------------------------------------------------------------------------ QR17 sax keys

/// One sax key: a pearl touch in a brass cup with a dark edge (a dark pad when `shut`), lifted `lift` (0 to 1).
fn key<S: Surface + ?Sized>(s: &mut S, q: P2, r: f64, shut: bool, lift: f64) {
    let y = q.1 - 2.0 * lift;
    ell(
        s,
        (q.0 + 0.5, q.1 + 1.5),
        r + 0.8,
        (r + 0.8) * 0.6,
        [0.0, 0.0, 0.0],
        0.3,
    );
    ell(s, (q.0, y), r + 1.3, (r + 1.3) * 0.75, INK, 1.0);
    ell(s, (q.0, y), r + 0.3, (r + 0.3) * 0.75, BRASS, 1.0);
    // the cup's lit upper rim
    ell(s, (q.0, y - 0.8), r - 0.6, (r - 0.6) * 0.6, BRASS_HI, 1.0);
    ell(s, (q.0, y - 0.2), r - 1.1, (r - 1.1) * 0.66, BRASS, 1.0);
    if shut {
        // pressed down: the dark pad shows
        ell(s, (q.0, y), r - 1.0, (r - 1.0) * 0.7, PAD, 1.0);
    }
    let pr = r * 0.52;
    ell(s, (q.0, y - 0.3), pr + 0.8, (pr + 0.8) * 0.75, INK, 1.0);
    ell(s, (q.0, y - 0.3), pr, pr * 0.75, PEARL, 1.0);
    ell(
        s,
        (q.0 - pr * 0.25, y - 0.3 - pr * 0.25),
        pr * 0.5,
        pr * 0.3,
        PEARL_SH,
        1.0,
    );
}

/// The rod alone.
fn rod<S: Surface + ?Sized>(s: &mut S, pts: &[P2]) {
    px::polyline(s, pts, 4.0, INK, 1.0);
    px::polyline(s, pts, 2.0, BRASS, 1.0);
    let hi: Vec<P2> = pts.iter().map(|q| (q.0, q.1 - 0.7)).collect();
    px::polyline(s, &hi, 0.8, BRASS_HI, 1.0);
}

/// A key on its arm off the rod at `q` (the rod going `d`), on the side `side` (1 or -1).
#[allow(clippy::too_many_arguments)]
fn armed_key<S: Surface + ?Sized>(s: &mut S, q: P2, d: P2, side: f64, r: f64, shut: bool, lift: f64) {
    let (nx, ny) = (-d.1 * side, d.0 * side);
    let at = (q.0 + nx * r * 1.1, q.1 + ny * r * 0.9);
    px::line(s, q, at, 3.4, INK, 1.0);
    px::line(s, q, at, 1.5, BRASS, 1.0);
    key(s, at, r, shut, lift);
}

/// The rod and `n` keys along it on arms (on the side `side`); `shut(u)` says whether the key `u` of the way
/// along is shut, `lift(i, n)` how far the key `i` stands up.
#[allow(clippy::too_many_arguments)]
fn keys<S: Surface + ?Sized>(
    s: &mut S,
    pts: &[P2],
    n: usize,
    r: f64,
    side: f64,
    shut: &dyn Fn(f64) -> bool,
    lift: &dyn Fn(usize, usize) -> f64,
) {
    if pts.len() < 2 {
        return;
    }
    rod(s, pts);
    let ks = even(pts, n);
    let m = ks.len();
    for (i, (q, d)) in ks.iter().enumerate() {
        armed_key(s, *q, *d, side, r, shut(i as f64 / m.max(1) as f64), lift(i, m));
    }
}

/// Which side of the rod is the outside of the ring, on the screen, for a lap turning `hand`.
fn out_side(hand: f64) -> f64 {
    -hand
}

const KEY_GAP: f64 = 3.0;

fn key_r(x: &Rx) -> f64 {
    5.6 * (x.me_r / 22.0).clamp(0.85, 1.35)
}

fn keys_lap(x: &Rx, img: &mut Pic, l: &Lap, lean: Option<[f64; 2]>) {
    // brass posts stand where the rod will run
    {
        let mut b = x.behind(img, None);
        for q in scr(x.cam, &circle(l.c, l.r, 30), 0.02).iter().skip(1) {
            px::line(&mut b, *q, (q.0, q.1 - 4.0), 2.6, INK, 1.0);
            px::line(&mut b, *q, (q.0, q.1 - 4.0), 1.1, BRASS, 1.0);
            px::disc(&mut b, (q.0, q.1 - 4.0), 1.3, BRASS_HI, 1.0);
        }
    }
    let line = line_now(x, l, 0.06);
    if line.len() < 2 {
        return;
    }
    let r = key_r(x);
    let spacing = r * KEY_GAP;
    // keys stay where they were put: one every `spacing` pixels from the start
    let mut b = x.behind(img, None);
    rod(&mut b, &line);
    let w = walk(&line, spacing);
    let m = w.len();
    for (i, (q, d)) in w.iter().enumerate() {
        let lift = ((m - i) as f64 / 2.0).min(1.0);
        armed_key(&mut b, *q, *d, out_side(l.hand), r, false, lift);
    }
    if let Some(q) = lean {
        // a key rattles where they lean on the rod
        let at = bold::at(x.cam, q[0], q[1], 0.06);
        let j = if x.f15.is_multiple_of(2) { 1.0 } else { -1.0 };
        key(img, (at.0 + j, at.1), r, x.f15 % 4 < 2, 1.0);
    }
}

fn keys_snap(x: &Rx, img: &mut Pic, s: &Snap) {
    let age = x.t - s.t;
    if s.lap.pts.len() < 3 || age > 1.2 {
        return;
    }
    let r = key_r(x);
    let spacing = r * KEY_GAP;
    let side = out_side(s.lap.hand);
    let full = scr(x.cam, &closed(&s.lap), 0.06);
    let n = ((len_of(&full) / spacing).floor() as usize).max(6);
    if s.hit {
        // the keys clack shut in a racing ripple, then the ring snaps in round them
        if age < 0.6 && (age < 0.45 || (age * 30.0) as i64 % 2 == 0) {
            let k = back(((age - 0.06) / 0.1).max(0.0));
            let ring = scr(x.cam, &pulled(&s.lap, x.foe_at, x.foe_r + 0.1, k), 0.06);
            let nk = ((len_of(&ring) / spacing).floor() as usize).clamp(6, n);
            let cut = Some(x.foe_floor());
            keys(
                &mut x.behind(img, cut),
                &ring,
                nk,
                r,
                side,
                &|u| u < age / 0.08,
                &|_, _| 1.0,
            );
        }
    } else {
        let c = bold::at(x.cam, s.lap.c[0], s.lap.c[1], 0.06);
        if age < 0.3 {
            // they clack shut on nothing
            keys(
                &mut x.behind(img, None),
                &full,
                n,
                r,
                side,
                &|u| u < age / 0.14,
                &|_, _| 1.0,
            );
        } else if age < 0.65 {
            // and roll away off the floor
            let u = (age - 0.3) / 0.35;
            let mut b = x.behind(img, None);
            for (i, (q, _)) in even(&full, n).iter().enumerate() {
                if (i + (age * 20.0) as usize).is_multiple_of(5) && u > 0.6 {
                    continue;
                }
                let p = (q.0 + (q.0 - c.0) * u * 0.8, q.1 + (q.1 - c.1) * u * 0.8 + 14.0 * u * u);
                key(&mut b, p, r * (1.0 - 0.3 * u), true, 1.0);
            }
        }
    }
}

fn keys_burst(x: &Rx, img: &mut Img<u8>, s: &Snap, age: f64) {
    let (fc, fr) = x.foe;
    // a big key cup slams down on them
    if age > 0.07 && age < 0.42 {
        let u = ((age - 0.07) / 0.06).min(1.0);
        let squash = if age < 0.19 {
            0.62 + 0.1 * (age - 0.13).max(0.0) / 0.06
        } else {
            0.72
        };
        let y = fc.1 - 47.0 * (1.0 - u * u);
        if age > 0.12 && age < 0.22 {
            star(
                img,
                (fc.0, fc.1 + 4.0),
                fr * 1.9,
                fr * 0.6,
                10,
                s.seed as f64,
                WHITE,
                1.0,
                2.6,
            );
        }
        let on = age < 0.34 || (age * 30.0) as i64 % 2 == 0;
        if on {
            let rr = fr + 3.0;
            ell(img, (fc.0, y), rr + 2.0, (rr + 2.0) * squash, INK, 1.0);
            ell(img, (fc.0, y), rr, rr * squash, BRASS, 1.0);
            ell(
                img,
                (fc.0, y - rr * 0.12),
                rr - 2.0,
                (rr - 2.0) * squash * 0.8,
                BRASS_HI,
                1.0,
            );
            ell(
                img,
                (fc.0, y - rr * 0.04),
                rr - 4.0,
                (rr - 4.0) * squash * 0.86,
                BRASS,
                1.0,
            );
            let pr = rr * 0.5;
            ell(img, (fc.0, y), pr + 1.5, (pr + 1.5) * squash, INK, 1.0);
            ell(img, (fc.0, y), pr, pr * squash, PEARL, 1.0);
            ell(
                img,
                (fc.0 - pr * 0.3, y - pr * 0.3 * squash),
                pr * 0.45,
                pr * 0.22,
                PEARL_SH,
                1.0,
            );
            ell(
                img,
                (fc.0 - pr * 0.4, y - pr * 0.4 * squash),
                pr * 0.18,
                pr * 0.1,
                WHITE,
                1.0,
            );
        }
    }
    if age > 0.11 && age < 0.8 && (age < 0.65 || (age * 30.0) as i64 % 2 == 0) {
        let big = age < 0.16;
        word(
            img,
            "CLACK",
            if big { 3 } else { 2 },
            (fc.0, fc.1 - fr - 15.0),
            CANARY,
            1.0,
            2,
        );
    }
    bits(
        img,
        fc,
        age - 0.12,
        0.45,
        12,
        200.0,
        s.seed + 4,
        &[BRASS, PEARL],
        INK,
        1.1,
        400.0,
        -PI / 2.0,
        PI * 1.5,
    );
}

fn keys_broke(x: &Rx, img: &mut Pic, l: &Lap, age: f64) {
    if age > 0.75 || l.pts.len() < 2 {
        return;
    }
    // the keys pop off and bounce away like buttons
    let line = scr(x.cam, &path(l, x.t - age), 0.06);
    let r = key_r(x);
    let mut b = x.behind(img, None);
    if age < 0.25 && (age * 30.0) as i64 % 2 == 0 {
        rod(&mut b, &line);
    }
    let seed = (l.t0 * 1000.0) as u64;
    for (i, (q, _)) in walk(&line, r * KEY_GAP).iter().enumerate() {
        let iu = i as u64;
        let d = (age - i as f64 * 0.01).max(0.0);
        let vx = (px::rnd(seed, iu) - 0.5) * 160.0;
        let vy = -120.0 - 80.0 * px::rnd(seed, iu + 50);
        let p = (q.0 + vx * d, q.1 + vy * d + 900.0 * d * d);
        key(&mut b, p, r, false, 1.0);
    }
}

// ------------------------------------------------------------------------------------------ QR21 afterimages

/// Only every so many pixels of what is drawn through it: a dither pattern, the pixel-art way to show a thing
/// half there (`k`: the share of pixels kept, 0 to 1).
struct Dither<'a, S: Surface + ?Sized> {
    s: &'a mut S,
    k: f64,
}

const BAYER4: [[f64; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

impl<S: Surface + ?Sized> Dither<'_, S> {
    fn on(&self, x: i32, y: i32) -> bool {
        (BAYER4[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0 < self.k
    }
}

impl<S: Surface + ?Sized> Surface for Dither<'_, S> {
    fn size(&self) -> (usize, usize) {
        self.s.size()
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.on(x, y) {
            self.s.mix(x, y, col, a);
        }
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.on(x, y) {
            self.s.add(x, y, col, a);
        }
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        if self.on(x, y) {
            self.s.dim(x, y, k);
        }
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        if self.on(x, y) {
            self.s.grey(x, y, k);
        }
    }
}

/// A copy of the Soprillo: a canary rim with a dark edge round a dithered canary body (`solid`: how much of the
/// body is there, 0 to 1), a highlight, and a white speed streak behind it (`dir`: where it is going on the
/// screen).
fn copy<S: Surface + ?Sized>(s: &mut S, c: P2, r: f64, dir: Option<P2>, solid: f64) {
    if r < 1.5 {
        return;
    }
    if let Some(d) = dir {
        let (p0, p1) = (
            (c.0 - d.0 * r * 0.9, c.1 - d.1 * r * 0.9),
            (c.0 - d.0 * r * 2.0, c.1 - d.1 * r * 2.0),
        );
        px::line(s, p0, p1, 3.6, INK, 1.0);
        px::line(s, p0, p1, 1.8, WHITE, 1.0);
        for side in [-1.0, 1.0] {
            let o = (-d.1 * side * r * 0.55, d.0 * side * r * 0.55);
            let (q0, q1) = (
                (p0.0 + o.0, p0.1 + o.1),
                (p0.0 + o.0 - d.0 * r * 0.7, p0.1 + o.1 - d.1 * r * 0.7),
            );
            px::line(s, q0, q1, 3.0, INK, 1.0);
            px::line(s, q0, q1, 1.2, CANARY, 1.0);
        }
    }
    px::ring(s, c, r, 3.6, INK, 1.0);
    px::disc(&mut Dither { s: &mut *s, k: solid }, c, r - 1.0, CANARY, 1.0);
    px::ring(s, c, r - 0.6, 1.6, CANARY, 1.0);
    px::disc(s, (c.0 - r * 0.35, c.1 - r * 0.35), (r * 0.22).max(1.0), CREAM, 1.0);
}

/// The copies a lap leaves: one every `step` ring units along it, each with the time it was left and the way it
/// was going.
fn copies(l: &Lap, step: f64) -> Vec<(f64, [f64; 2], [f64; 2])> {
    let mut out = Vec::new();
    let mut need = 0.0;
    for w in l.pts.windows(2) {
        let ((t0, p), (t1, q)) = (w[0], w[1]);
        let (vx, vy) = (q[0] - p[0], q[1] - p[1]);
        let sl = dmath::hypot(vx, vy);
        if sl < 1e-9 {
            continue;
        }
        let d = [vx / sl, vy / sl];
        while need <= sl {
            let u = need / sl;
            out.push((t0 + (t1 - t0) * u, [p[0] + vx * u, p[1] + vy * u], d));
            need += step;
        }
        need -= sl;
    }
    out
}

fn whirl_lap(x: &Rx, img: &mut Pic, l: &Lap, lean: Option<[f64; 2]>) {
    // canary chevrons on the floor point the way round
    {
        let mut b = x.behind(img, None);
        let round = scr(x.cam, &circle(l.c, l.r, 18), 0.02);
        for i in (0..18).step_by(2) {
            let (p, q) = if l.hand > 0.0 {
                (round[i], round[i + 1])
            } else {
                (round[i + 1], round[i])
            };
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let ln = dmath::hypot(dx, dy).max(1e-6);
            let (ux, uy) = (dx / ln, dy / ln);
            let tip = (p.0 + ux * 3.0, p.1 + uy * 3.0);
            let wing = [
                (tip.0 - ux * 3.5 - uy * 3.0, tip.1 - uy * 3.5 + ux * 3.0),
                tip,
                (tip.0 - ux * 3.5 + uy * 3.0, tip.1 - uy * 3.5 - ux * 3.0),
            ];
            px::polyline(&mut b, &wing, 3.4, INK, 0.8);
            px::polyline(&mut b, &wing, 1.5, CANARY, 0.95);
        }
    }
    // the copies it leaves blink out in turn behind it
    let step = l.r * 0.5;
    let mut b = x.behind(img, None);
    for (born, q, d) in copies(l, step) {
        let since = x.t - born;
        if !(0.0..0.5).contains(&since) {
            continue;
        }
        let at = bold::at(x.cam, q[0], q[1], 0.5);
        let dir = sdir(x.cam, q, d, 0.5);
        copy(&mut b, at, x.me_r * (0.9 - 0.7 * since), Some(dir), 0.55 - 0.7 * since);
    }
    if let Some(q) = lean {
        let at = bold::at(x.cam, q[0], q[1], 0.3);
        if x.f15 % 4 < 2 {
            star(img, at, 7.0, 2.2, 5, x.t * 3.0, CANARY, 1.0, 1.6);
        }
    }
}

/// The copies all the way round a closed lap: their places and the screen points.
fn ring_copies(x: &Rx, l: &Lap) -> Vec<P2> {
    let ring = closed(l);
    let n = ring.len() - 1;
    let m = ((TAU / 0.5) as usize).max(1);
    (0..m)
        .map(|j| {
            let q = ring[j * n / m];
            bold::at(x.cam, q[0], q[1], 0.5)
        })
        .collect()
}

fn whirl_snap(x: &Rx, img: &mut Pic, s: &Snap) {
    let age = x.t - s.t;
    if s.lap.pts.len() < 3 || age > 1.0 {
        return;
    }
    let ring = ring_copies(x, &s.lap);
    if s.hit {
        // every copy dashes in at once
        if age < 0.12 {
            let u = bold::ease_in(age / 0.1);
            let fc = x.foe.0;
            let mut b = x.behind(img, None);
            for q in &ring {
                let (dx, dy) = (fc.0 - q.0, fc.1 - q.1);
                let l = dmath::hypot(dx, dy).max(1e-6);
                let at = (q.0 + dx * u * 0.8, q.1 + dy * u * 0.8);
                copy(&mut b, at, x.me_r * 0.7, Some((dx / l, dy / l)), 0.5 + 0.5 * u);
            }
        }
    } else {
        // they dash in on nothing and bonk into a puff
        let c = bold::at(x.cam, s.lap.c[0], s.lap.c[1], 0.5);
        if age < 0.22 {
            let u = bold::ease_in(age / 0.2);
            let mut b = x.behind(img, None);
            for q in &ring {
                let (dx, dy) = (c.0 - q.0, c.1 - q.1);
                let l = dmath::hypot(dx, dy).max(1e-6);
                copy(
                    &mut b,
                    (q.0 + dx * u, q.1 + dy * u),
                    x.me_r * 0.7,
                    Some((dx / l, dy / l)),
                    0.5,
                );
            }
        } else if age < 0.6 {
            let u = (age - 0.22) / 0.38;
            puff(img, (c.0, c.1 - 10.0 * u), 15.0 * (1.0 - 0.4 * u), PUFF, 1.0, s.seed);
            if u < 0.7 {
                star(
                    img,
                    (c.0 + 8.0 * u, c.1 - 20.0 - 6.0 * u),
                    6.0,
                    2.0,
                    5,
                    age * 6.0,
                    CANARY,
                    1.0,
                    1.6,
                );
            }
        }
    }
}

fn whirl_burst(x: &Rx, img: &mut Img<u8>, s: &Snap, age: f64) {
    let (fc, fr) = x.foe;
    if age > 0.07 && age < 0.19 {
        let u = (age - 0.07) / 0.12;
        star(
            img,
            fc,
            fr * (1.3 + 0.9 * u),
            fr * 0.45,
            9,
            s.seed as f64,
            WHITE,
            1.0,
            2.6,
        );
    }
    // eight hard little stars pop round them
    if age > 0.08 && age < 0.4 {
        let u = (age - 0.08) / 0.32;
        for j in 0..8 {
            let an = f64::from(j) * TAU / 8.0;
            let d = fr + 2.0 + 10.0 * bold::ease_out(u);
            let q = (fc.0 + dmath::cos(an) * d, fc.1 + dmath::sin(an) * d * 0.85);
            let col = if j % 2 == 1 { WHITE } else { CANARY };
            star(img, q, 10.0 * (1.0 - 0.6 * u), 2.8, 5, f64::from(j), col, 1.0, 1.6);
        }
    }
}

fn whirl_broke(x: &Rx, img: &mut Pic, l: &Lap, age: f64) {
    if age > 0.4 || l.pts.len() < 2 {
        return;
    }
    // the copies scatter and blink out
    let mut b = x.behind(img, None);
    for (i, (_, q, _)) in copies(l, l.r * 0.5).iter().enumerate() {
        if ((age * 20.0) as usize + i) % 2 == 1 {
            continue;
        }
        let at = bold::at(x.cam, q[0], q[1], 0.5);
        let an = px::rnd(i as u64, 3) * TAU;
        let p = (at.0 + dmath::cos(an) * 100.0 * age, at.1 + dmath::sin(an) * 67.0 * age);
        copy(&mut b, p, x.me_r * 0.8 * (1.0 - age / 0.4), None, 0.4);
    }
}
