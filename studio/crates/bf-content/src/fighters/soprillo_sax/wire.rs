//! RUN RINGS and YOUR OWN SIZE drawn as a live wire (QR1 and QY1, Aedan's picks of the 2026-12-11 restyle): a
//! canary wire with a dark ink edge and a white bolt jumping along it in hard pixel steps.
//!
//! RUN RINGS: the lap's line starts where it joins its circle, a dashed ring crawls round where it will close, the
//! snap closes a clean circle (the fence the game checks), and a catch jerks the ring tight round the enemy and
//! shocks them on top of the hit flash.
//!
//! YOUR OWN SIZE is a lasso of the same wire: the dashed ring crawls round the enemy as the bell crackles, a wire
//! is thrown from the bell and the loop cinches them down to size under a white star; a live collar rides at their
//! feet with eight pips, one going dark each beat, and at the end the collar bursts into falling pieces with a
//! shock ring on the floor. A miss breaks the loop and the bell coughs soot.
//!
//! Only the picture: the fight and its sound are the same as before. The picture is 360 x 640 here (it is shown
//! three times as large), so a line 3 pixels wide is 9 on the video.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold::px::{self, Surface};
use bf_picture::bold::{self, floor};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;

use super::attacks::{Cx, INK, P2, WHITE, recent, walk};
use super::look::CANARY;

const SOOT: V3 = [30.0, 22.0, 42.0];
const SOOT_RIM: V3 = [128.0, 114.0, 156.0];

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
    told(recent(p, k, t, 9.0))
}

/// The same, told by the fighter's own `events` up to then.
fn told<'a>(events: impl Iterator<Item = &'a Event>) -> Runs {
    let mut out = Runs {
        lap: None,
        gone: None,
        snap: None,
    };
    for e in events {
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
            // (COMES RIGHT BACK ends the lap too, without a `ring_break`: the fight just says `spring`)
            "ring_break" | "spring" => {
                if let Some(l) = out.lap.take() {
                    out.gone = Some((e.t, l));
                }
            }
            _ => {}
        }
    }
    out
}

/// What the drawing needs: the frame, the enemy (ring point, radius in ring units, its floor row on the
/// screen) and the flicker clocks.
pub(super) struct Rx<'a, 'b> {
    pub c: &'a Cx<'b>,
    pub cam: &'a Cam,
    pub t: f64,
    pub foe_at: [f64; 2],
    pub foe_r: f64,
    /// The enemy as drawn (centre, radius), or where it stands.
    pub foe: (P2, f64),
    /// 15 steps a second: pixel flicker.
    pub f15: u64,
}

pub(super) fn rx<'a, 'b>(k: usize, c: &'a Cx<'b>, f: &FrameCtx<'_>) -> Rx<'a, 'b> {
    let o = &f.fs[1 - k];
    let foe_at = o.p;
    let at = bold::at(c.cam, foe_at[0], foe_at[1], 0.5);
    Rx {
        c,
        cam: c.cam,
        t: c.t,
        foe_at,
        foe_r: BALL * o.scale,
        foe: c.foe.unwrap_or((at, 20.0)),
        f15: (c.t * 15.0) as u64,
    }
}

impl Rx<'_, '_> {
    /// The Soprillo's bell, near enough: up and to the right of its ball.
    fn bell(&self) -> Option<P2> {
        self.c.me.map(|(m, r)| (m.0 + 0.55 * r, m.1 - 0.6 * r))
    }

    /// A loop on the floor round the enemy, `r` ring units across, from its front (the point nearest the camera)
    /// round and back to it.
    fn foe_loop(&self, r: f64) -> Vec<P2> {
        let ring = scr(self.cam, &circle(self.foe_at, r, 72), 0.02);
        let front = (0..72).fold(0, |b, i| if ring[i].1 > ring[b].1 { i } else { b });
        (0..=72).map(|i| ring[(front + i) % 72]).collect()
    }

    /// The enemy's floor row on the screen: what of a floor ring round it is above this row is behind it.
    pub(super) fn foe_floor(&self) -> f64 {
        bold::at(self.cam, self.foe_at[0], self.foe_at[1], 0.0).1
    }

    /// A surface that keeps what is drawn behind the Soprillo, and behind the enemy above the row `cut` (`None`:
    /// all of it).
    pub(super) fn behind<'s, S: Surface + ?Sized>(&self, s: &'s mut S, cut: Option<f64>) -> Behind<'s, S> {
        let mut holes = Vec::new();
        if let Some(m) = self.c.me {
            holes.push((m.0, m.1 * 1.04, f64::INFINITY));
        }
        if self.c.foe.is_some() {
            holes.push((self.foe.0, self.foe.1 * 1.02, cut.unwrap_or(f64::INFINITY)));
        }
        Behind {
            s,
            holes,
            above: f64::NEG_INFINITY,
        }
    }

    /// A surface that keeps only what is below the enemy's floor row and off the Soprillo: the front of a floor
    /// ring round the enemy, drawn again over its HP ring.
    fn front<'s, S: Surface + ?Sized>(&self, s: &'s mut S) -> Behind<'s, S> {
        let mut b = self.behind(s, Some(self.foe_floor()));
        b.above = self.foe_floor();
        b
    }
}

/// A picture with holes: nothing is drawn inside a hole's disc above its row, so what is drawn through it sits
/// behind the balls (and a floor ring round one passes in front of it below its floor row).
pub(super) struct Behind<'a, S: Surface + ?Sized> {
    s: &'a mut S,
    holes: Vec<(P2, f64, f64)>,
    /// Nothing is drawn above this row.
    above: f64,
}

impl<S: Surface + ?Sized> Behind<'_, S> {
    fn open(&self, x: i32, y: i32) -> bool {
        let (cx, cy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
        cy >= self.above
            && self
                .holes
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
pub(super) fn back(u: f64) -> f64 {
    let v = u.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.701_58 * v * v * v + 1.701_58 * v * v
}

fn len_of(pts: &[P2]) -> f64 {
    pts.windows(2)
        .map(|w| dmath::hypot(w[1].0 - w[0].0, w[1].1 - w[0].1))
        .sum()
}

/// The piece of `pts` from `u0` to `u1` of its length.
pub(super) fn part(pts: &[P2], u0: f64, u1: f64) -> Vec<P2> {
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

pub(super) fn sq<S: Surface + ?Sized>(s: &mut S, c: P2, h: f64, col: V3, a: f64) {
    let (x0, y0) = ((c.0 - h).round(), (c.1 - h).round());
    let (x1, y1) = ((c.0 + h).round().max(x0 + 1.0), (c.1 + h).round().max(y0 + 1.0));
    px::poly(s, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col, a);
}

pub(super) fn ink_sq<S: Surface + ?Sized>(s: &mut S, c: P2, h: f64, col: V3, edge: V3, a: f64) {
    sq(s, c, h + 1.0, edge, a);
    sq(s, c, h, col, a);
}

/// A star with a thick dark edge.
#[allow(clippy::too_many_arguments)]
pub(super) fn star<S: Surface + ?Sized>(
    s: &mut S,
    c: P2,
    ro: f64,
    ri: f64,
    n: usize,
    rot: f64,
    col: V3,
    a: f64,
    edge: f64,
) {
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
pub(super) fn step_bolt(pts: &[P2], amp: f64, seed: u64, step: f64) -> Vec<P2> {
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
pub(super) fn bits<S: Surface + ?Sized>(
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

// ------------------------------------------------------------------------------------------ the hooks

/// Everything RUN RINGS and YOUR OWN SIZE draw over the picture (`after_grade`).
pub(super) fn ink(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx, f: &FrameCtx<'_>) {
    let x = rx(k, c, f);
    let rs = runs(p, k, x.t);
    if let Some((t0, l)) = &rs.gone {
        wire_broke(&x, img, l, x.t - t0);
    }
    if let Some(s) = &rs.snap {
        wire_snap(&x, img, s);
    }
    if let Some(l) = &rs.lap {
        let lean = pressed(&x, l);
        wire_lap(&x, img, l, lean);
    }
    lasso_ink(&x, img, &lasso(p, k, x.t));
}

/// The catch's burst and the cinch's star, on top of the hit flash, the HP ring and the numbers (`after_post`).
pub(super) fn post(k: usize, p: &PictureCtx, img: &mut Img<u8>, c: &Cx, f: &FrameCtx<'_>) {
    let x = rx(k, c, f);
    let rs = runs(p, k, x.t);
    if let Some(s) = &rs.snap
        && s.hit
    {
        wire_burst(&x, img, s, x.t - s.t);
    }
    lasso_post(&x, img, &lasso(p, k, x.t));
}

/// The marks RUN RINGS leaves on the floor (`canvas`): a canary flash and a scorch ring where the enemy was caught.
pub(super) fn canvas(k: usize, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
    let rs = runs(p, k, t);
    let Some(s) = &rs.snap else {
        return;
    };
    if !s.hit {
        return;
    }
    let age = t - s.t;
    // where the enemy was caught: the hit's place
    let at = recent(p, k, t, 9.0)
        .find(|e| e.kind == "hit" && bold::how(e) == "ring" && (e.t - s.t).abs() < 1e-6)
        .map_or(s.lap.c, |e| [e.f(5), e.f(6)]);
    if age < 0.3 {
        floor::disc(ic, c, at[0], at[1], 1.15, [1.5, 1.35, 0.15], 1.2 * (1.0 - age / 0.3));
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
}

// ------------------------------------------------------------------------------------------ the live wire

/// The wire: a canary core with a dark edge, a white bolt jumping along it in pixel steps and square sparks
/// hopping off it. `bare` draws the wire alone.
pub(super) fn wire<S: Surface + ?Sized>(s: &mut S, pts: &[P2], hot: f64, seed: u64, f15: u64, bare: bool) {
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

/// A wire along `line` broken `age` seconds ago: seven pieces that drop one after another and blink out.
fn pieces<S: Surface + ?Sized>(s: &mut S, line: &[P2], age: f64) {
    for j in 0..7usize {
        let drop = (age - j as f64 * 0.045).max(0.0);
        let on = drop < 0.18 || ((drop * 24.0) as usize + j).is_multiple_of(2);
        if drop < 0.42 && on {
            let piece: Vec<P2> = part(line, j as f64 / 7.0 + 0.012, (j + 1) as f64 / 7.0 - 0.012)
                .iter()
                .map(|q| (q.0, q.1 + 260.0 * drop * drop))
                .collect();
            px::polyline(s, &piece, 6.0, INK, 1.0);
            px::polyline(s, &piece, 4.0, CANARY, 1.0);
        }
    }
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
    pieces(&mut x.behind(img, None), &line, age);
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

// ------------------------------------------------------------------------------------------ YOUR OWN SIZE

/// A ball's radius in ring units at its own size.
const BALL: f64 = 0.6;
/// The lasso's room round the enemy at its own size, and round it once it is small (ring units).
const LOOSE: f64 = 0.42;
const SNUG: f64 = 0.2;
/// The loop waits this long after the throw lands, then takes `CINCH` to pull tight.
const CINCH_AT: f64 = 0.05;
const CINCH: f64 = 0.22;
/// A pip that has gone dark.
pub(super) const SPENT: V3 = [74.0, 68.0, 88.0];

/// How far the loop has cinched `age` seconds after the throw (0 loose, 1 tight; it overshoots a little): the
/// enemy is squeezed down with it (`look.rs`).
pub(super) fn cinch(age: f64) -> f64 {
    if age < CINCH_AT {
        0.0
    } else {
        back((age - CINCH_AT) / CINCH)
    }
}

/// YOUR OWN SIZE as its events tell it.
#[derive(Default)]
struct Lasso {
    /// The wind-up: when it began and how long it lasts.
    wind: Option<(f64, f64)>,
    /// The throw: when, and whether it caught the enemy.
    throw: Option<(f64, bool)>,
    /// The collar: when it went on, how long it holds and how small it holds them.
    on: Option<(f64, f64, f64)>,
    /// The collar's break: when, and how small it had held them.
    off: Option<(f64, f64)>,
}

fn lasso(p: &PictureCtx, k: usize, t: f64) -> Lasso {
    let mut out = Lasso::default();
    let mut held = BALL;
    for e in recent(p, k, t, 9.0) {
        match e.kind.as_str() {
            "fx_shrink" => out.wind = Some((e.t, e.f(3))),
            "shrink" => {
                let hit = e.i(3) == 1;
                held = e.f(5);
                out.wind = None;
                out.throw = Some((e.t, hit));
                out.on = hit.then_some((e.t, e.f(4), held));
            }
            "shrink_end" => {
                out.on = None;
                out.off = Some((e.t, held));
            }
            _ => {}
        }
    }
    out
}

/// The loop's radius (ring units) `age` seconds after a catch that holds them at `held`.
fn loop_r(x: &Rx, age: f64, held: f64) -> f64 {
    let r = BALL + LOOSE + (BALL * held + SNUG - BALL - LOOSE) * cinch(age);
    r.max(x.foe_r + 0.08)
}

/// Where the thrown wire lands on a loop: the point of its front half nearest the bell (with the bell).
fn knot(x: &Rx, ring: &[P2]) -> Option<(P2, P2)> {
    let b = x.bell()?;
    let row = x.foe_floor();
    let d = |q: &P2| dmath::hypot(q.0 - b.0, q.1 - b.1);
    let q = ring
        .iter()
        .copied()
        .filter(|q| q.1 >= row)
        .fold(*ring.first()?, |m, q| if d(&q) < d(&m) { q } else { m });
    Some((b, q))
}

/// Everything YOUR OWN SIZE lays on the floor round the enemy: the tell, the loop, the collar and its pips, the
/// break. Drawn twice: whole under the balls (`after_grade`, round them) and its front half again over the HP ring.
fn lasso_floor<S: Surface + ?Sized>(x: &Rx, s: &mut S, ls: &Lasso) {
    // ---- the wind-up: a dashed ring draws itself round them and crawls
    if let Some((t0, secs)) = ls.wind
        && x.t - t0 < secs
    {
        let round = x.foe_loop(x.foe_r + LOOSE);
        let drawn = part(&round, 0.0, ((x.t - t0) / (0.4 * secs)).min(1.0));
        dashes(s, &drawn, 6.0, 4.0, -x.t * 23.0, 4.0, INK, 0.85);
        dashes(s, &drawn, 6.0, 4.0, -x.t * 23.0, 2.2, CANARY, 1.0);
    }
    // ---- the collar bursts: pieces drop and blink out, and a shock ring runs over the floor
    if let Some((t0, held)) = ls.off {
        let age = x.t - t0;
        if age < 0.6 {
            pieces(s, &x.foe_loop((BALL * held + SNUG + 2.0 * age).max(x.foe_r + 0.1)), age);
        }
        if age < 0.4 {
            let u = age / 0.4;
            let shock = x.foe_loop(BALL + 0.1 + 1.3 * bold::ease_out(u));
            px::polyline(s, &shock, 3.4 * (1.0 - u) + 1.0, INK, 1.0);
            px::polyline(s, &shock, 1.7 * (1.0 - u) + 0.3, CANARY, 1.0);
        }
    }
    let Some((t0, hit)) = ls.throw else {
        return;
    };
    let (age, seed) = (x.t - t0, (t0 * 1000.0) as u64);
    // ---- out of reach: the loop breaks and drops
    if !hit {
        if age < 0.6 {
            pieces(s, &x.foe_loop(x.foe_r + LOOSE), age);
        }
        return;
    }
    let Some((_, secs, held)) = ls.on else {
        return;
    };
    if age >= secs {
        return;
    }
    // ---- caught: the loop cinches them down to size
    if age < CINCH_AT + CINCH {
        wire(s, &x.foe_loop(loop_r(x, age, held)), 1.0, seed, x.f15, false);
        return;
    }
    // ---- the collar: hot as it bites, calm, then fizzing again in the last beat; a pip goes dark each beat
    let per = secs / 8.0;
    let left = secs - age;
    let lit = ((left / per).ceil() as usize).clamp(1, 8);
    let hot = if age < CINCH_AT + CINCH + 0.3 {
        1.0 - (age - CINCH_AT - CINCH) / 0.3
    } else if lit == 1 {
        1.0 - left / per
    } else {
        0.0
    };
    let ring = x.foe_loop(x.foe_r + SNUG);
    wire(s, &ring, hot, seed, x.f15, hot <= 0.0);
    let blink = lit == 1 && (x.t * 12.0) as i64 % 2 == 1;
    for i in 0..8usize {
        let on = i < lit && !(blink && i == 0);
        ink_sq(s, ring[i * 9], 2.2, if on { CANARY } else { SPENT }, INK, 1.0);
    }
    // the pip that has just gone dark pops
    if lit < 8 {
        let since = age - (8 - lit) as f64 * per;
        bits(
            s,
            ring[lit * 9],
            since,
            0.25,
            6,
            90.0,
            seed + lit as u64,
            &[CANARY, WHITE],
            INK,
            0.8,
            300.0,
            -PI / 2.0,
            2.4,
        );
    }
}

/// YOUR OWN SIZE under the balls (`after_grade`): the floor part, the bell crackling as it winds up, the wire
/// thrown from the bell, and a cough of soot when it misses.
fn lasso_ink(x: &Rx, img: &mut Pic, ls: &Lasso) {
    lasso_floor(x, &mut x.behind(img, Some(x.foe_floor())), ls);
    let Some(b) = x.bell() else {
        return;
    };
    if let Some((t0, secs)) = ls.wind
        && x.t - t0 < secs
    {
        for j in 0..2u64 {
            let a = px::rnd(x.f15 * 5, j) * TAU;
            let q = (b.0 + 11.0 * dmath::cos(a), b.1 + 11.0 * dmath::sin(a));
            zap(
                img,
                b,
                q,
                2.5,
                x.f15 * 3 + j,
                1.0,
                if j == 0 { WHITE } else { CANARY },
                1.0,
            );
        }
    }
    let Some((t0, hit)) = ls.throw else {
        return;
    };
    let (age, seed) = (x.t - t0, (t0 * 1000.0) as u64);
    if hit {
        if let Some((_, held)) = ls.on.map(|o| (o.0, o.2))
            && age < 0.1
            && let Some((b, q)) = knot(x, &x.foe_loop(loop_r(x, age, held)))
        {
            let u = (age / 0.04).min(1.0);
            wire(
                img,
                &[b, (b.0 + (q.0 - b.0) * u, b.1 + (q.1 - b.1) * u)],
                1.0,
                seed + 5,
                x.f15,
                true,
            );
        }
    } else if age < 0.8 {
        if age < 0.08 {
            star(img, b, 10.0, 3.0, 6, 0.3, WHITE, 1.0, 2.0);
        }
        bits(
            img,
            (b.0, b.1 - 3.0),
            age,
            0.8,
            12,
            60.0,
            seed + 77,
            &[SOOT, SOOT, [60.0, 48.0, 80.0]],
            SOOT_RIM,
            2.0,
            -60.0,
            -PI / 2.0,
            PI * 1.4,
        );
    }
}

/// YOUR OWN SIZE over everything (`after_post`): the floor part's front half again, the throw's star on the hit,
/// the sparks off the knot as the loop pulls tight, and the star where the collar bursts.
fn lasso_post(x: &Rx, img: &mut Img<u8>, ls: &Lasso) {
    lasso_floor(x, &mut x.front(img), ls);
    if let Some((t0, _)) = ls.off {
        let age = x.t - t0;
        let front = x.foe_loop(x.foe_r + SNUG)[0];
        if age < 0.1 {
            star(img, front, 12.0, 3.0, 6, 0.5, WHITE, 1.0, 2.0);
        }
        bits(
            img,
            front,
            age,
            0.4,
            12,
            200.0,
            (t0 * 1000.0) as u64,
            &[WHITE, CANARY],
            INK,
            1.0,
            300.0,
            0.0,
            TAU,
        );
    }
    let Some((t0, true)) = ls.throw else {
        return;
    };
    let age = x.t - t0;
    if age > 1.0 {
        return;
    }
    let seed = (t0 * 1000.0) as u64;
    let (fc, fr) = x.foe;
    if age < 0.1 {
        let u = age / 0.1;
        star(
            img,
            fc,
            fr * (0.95 + 0.4 * u),
            fr * 0.42,
            8,
            seed as f64,
            WHITE,
            1.0,
            2.6,
        );
    }
    // the loop is tight when the cinch first comes to 1
    let tight = CINCH_AT + 0.37 * CINCH;
    if let Some((_, q)) = knot(x, &x.foe_loop(x.foe_r + SNUG)) {
        if age > tight && age < tight + 0.07 {
            star(img, q, 11.0, 3.0, 6, 0.4, WHITE, 1.0, 2.0);
        }
        bits(
            img,
            q,
            age - tight,
            0.45,
            14,
            200.0,
            seed,
            &[CANARY, WHITE],
            INK,
            1.2,
            300.0,
            0.0,
            TAU,
        );
    }
}

// ------------------------------------------------------------------------------------------ the banner (QC19)

/// Its move banners drawn by a live wire: the wire whips in round the ribbon's edge from the bottom, a bolt keeps
/// running along the bottom, and the dot is a little wire loop with a speck going round it (`bold_banner_over`).
pub(super) fn banner(img: &mut Img<u8>, at: &bf_picture::bold::BannerAt<'_>, t: f64) {
    let [top_in, top_out, bot_out, bot_in] = at.body;
    let f15 = (t * 15.0) as u64;
    let seed = at.name.len() as u64 * 31;
    // the edge, drawn on round the ribbon as it comes in: bottom, the slanted end, the top
    let edge = [bot_in, bot_out, top_out, top_in];
    let drawn = ((at.u - 0.05) / 0.22).clamp(0.0, 1.0);
    if drawn > 0.0 {
        let pts = part(&edge, 0.0, bold::ease_out(drawn));
        if pts.len() > 1 {
            px::polyline(img, &pts, 5.0, INK, 1.0);
            px::polyline(img, &pts, 3.0, CANARY, 1.0);
        }
        // the tip of the wire as it runs round: a spark
        if drawn < 1.0
            && let Some(&tip) = pts.last()
        {
            star(img, tip, 4.5, 1.9, 6, t * 9.0, WHITE, 1.0, 1.0);
        }
    }
    // a bolt along the bottom once the wire is round
    if drawn >= 1.0 {
        let a = (bot_in.0 + (bot_out.0 - bot_in.0) * 0.12, bot_in.1);
        let b = (bot_in.0 + (bot_out.0 - bot_in.0) * 0.96, bot_out.1);
        let bolt = step_bolt(&[a, b], 1.5, seed + f15 * 7, 5.0);
        px::polyline(img, &bolt, 2.2, INK, 1.0);
        px::polyline(img, &bolt, 1.0, WHITE, 1.0);
    }
    // the dot becomes a loop of wire with a speck going round
    let r = at.dot_r * 0.72;
    px::disc(img, at.dot, at.dot_r + 1.5, at.deep, 1.0);
    px::ring(img, at.dot, r, 3.4, INK, 1.0);
    px::ring(img, at.dot, r, 1.6, CANARY, 1.0);
    let a = t * 9.0 * if at.left { 1.0 } else { -1.0 };
    let q = (at.dot.0 + r * dmath::cos(a), at.dot.1 + r * dmath::sin(a));
    px::disc(img, q, 2.4, INK, 1.0);
    px::disc(img, q, 1.4, WHITE, 1.0);
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value;

    use super::*;

    /// A lap begun at 1.0 that has run through one point, and then `last` at 2.0.
    fn after(last: &str, fields: &[f64]) -> Runs {
        let ev = |t: f64, kind: &str, fields: &[f64]| Event {
            t,
            kind: kind.to_string(),
            fields: std::iter::once(Value::Int(0))
                .chain(fields.iter().map(|&x| Value::Float(x)))
                .collect(),
        };
        let events = [
            ev(1.0, "fx_lap", &[1.0, 1.5, 2.5, 0.2, 0.3]),
            ev(1.1, "fx_lap_pt", &[1.7, 0.3]),
            ev(2.0, last, fields),
        ];
        told(events.iter())
    }

    #[test]
    fn a_lap_is_over_when_it_breaks_and_when_the_soprillo_is_thrown_back_off_a_rope() {
        let running = after("fx_lap_pt", &[1.6, 0.5]);
        assert_eq!(running.lap.map(|l| l.pts.len()), Some(2));
        for (last, fields) in [("ring_break", &[][..]), ("spring", &[2.4, 0.1, -1.0, 0.0, 1.5][..])] {
            let over = after(last, fields);
            assert!(over.lap.is_none(), "{last}: the wire is still being drawn");
            let (t, l) = over
                .gone
                .unwrap_or_else(|| panic!("{last}: the wire does not fall apart"));
            assert_eq!((t, l.pts.len()), (2.0, 1), "{last}");
        }
    }
}
