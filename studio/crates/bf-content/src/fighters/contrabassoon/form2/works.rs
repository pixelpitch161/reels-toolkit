//! LEFTY LOOSEY and what it leaves behind, in the picture: the flange the enemy sits on like a nut, the columns of water,
//! up to five leaking stubs with their puddles, their jets, and the duck, which is wherever the newest water is.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::look::DrawnBall;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene, is, turn, was};
use super::finale;
use super::kit::{
    self, FOAM, INK, MOUTH, P2, Pix, STEEL, W2, WATER, WHITE, column, column_head, crown, deep, drops, duck, edge,
    fill, flange, gleam, jet, leak, lerp, lerp2, line, oval, pop, ppu, puddle, px, quack, ss, star, step_from, strokes,
    thread,
};

/// How long the glint on a job that is done lasts, and how long it starts when it sees what it has done.
const GLEAMS: f64 = 0.5;
const STARTS: f64 = 0.42;
/// A column: how thick (pixels), how long it takes up and down (seconds).
const THICK: f64 = 26.0;
const SPRINGS: f64 = 0.13;
const SINKS: f64 = 0.34;
/// A jet: how long it takes to get there, stands there, runs out (seconds).
const THERE: f64 = 0.07;
const STAYS: [f64; 2] = [0.1, 0.24];
const RUNS: f64 = 0.12;

/// A leak.
#[derive(Clone, Copy, Debug)]
struct Leak {
    id: i64,
    t0: f64,
    at: W2,
    /// When it is shut, and whether the bowl took it.
    t1: f64,
    drained: bool,
    /// When its stub is to be seen (it stands under a column at first).
    shows: f64,
}

/// A jet out of a leak.
#[derive(Clone, Copy, Debug)]
struct Shot {
    id: i64,
    t: f64,
    from: W2,
    to: W2,
    hit: bool,
    big: bool,
}

/// A column of water.
#[derive(Clone, Copy, Debug)]
struct Col {
    t0: f64,
    at: W2,
    high: f64,
    card: i64,
    /// Who is on it: 0 nobody, 1 the enemy, 2 the plumber.
    rides: u32,
    /// When it sinks, and whether that is because the tap was shut.
    t1: f64,
    shut: bool,
    leak: i64,
}

/// The enemy, or the floor, in the jaws.
#[derive(Clone, Copy, Debug)]
struct Clank {
    t: f64,
    /// Until when.
    t1: f64,
    at: W2,
    foe: bool,
    creaks: usize,
}

/// The enemy stuck in a leak.
#[derive(Clone, Copy, Debug)]
struct Cork {
    t: f64,
    t1: f64,
    at: W2,
}

/// The standard attack's part of the picture.
#[derive(Default)]
pub(super) struct Works {
    beat: f64,
    k: usize,
    leaks: Vec<Leak>,
    shots: Vec<Shot>,
    cols: Vec<Col>,
    clanks: Vec<Clank>,
    creaks: Vec<(f64, i64, W2)>,
    /// Done, it thinks: a glint. Not done at all: it starts.
    dones: Vec<(f64, W2)>,
    oopses: Vec<f64>,
    /// PLUG IT: from, until, which leak.
    lines: Vec<(f64, f64, i64)>,
    corks: Vec<Cork>,
    /// Splashes: when, where, how big (1 a column's), which way.
    splashes: Vec<(f64, W2, f64, Option<f64>)>,
    splats: Vec<f64>,
    stomps: Vec<(f64, W2, bool)>,
    /// LATE: nothing comes.
    nones: Vec<(f64, W2)>,
    throws: Vec<f64>,
    taps: Vec<(f64, i64)>,
    rides: Vec<(f64, f64)>,
    /// The jaws let go.
    drops: Vec<f64>,
    /// When the specials have the duck.
    away: Vec<(f64, f64)>,
    /// The end: whether the duck keeps its puddle, which leak's that is, and how long this goes on.
    keeps: bool,
    dry: Option<i64>,
    quacks: f64,
    lasts: f64,
}

/// How deep something is screwed into the floor before it has a collar.
const SCREWED: f64 = 0.05;

/// A layer's kinds; each has room for 1000 things.
mod kind {
    pub(super) const FLOOR: u32 = 0;
    pub(super) const LEAK: u32 = 1;
    pub(super) const SHOT: u32 = 2;
    pub(super) const COLUMN: u32 = 3;
    pub(super) const LIP: u32 = 4;
    pub(super) const THREAD: u32 = 5;
    pub(super) const CORK: u32 = 6;
    pub(super) const DUCK: u32 = 7;
    pub(super) const SPLASH: u32 = 8;
    pub(super) const TURN: u32 = 9;
    pub(super) const GRIP: u32 = 10;
    pub(super) const COLLAR: u32 = 11;
}

/// The near half of a steel collar round something stuck in the floor, its middle at `m`.
fn collar(arr: &mut Pix, m: P2, rx: f64, ry: f64) {
    let arc = |k: f64, dy: f64| -> Vec<P2> {
        (0..=16)
            .map(|i| {
                let a = PI * f64::from(i) / 16.0;
                (m.0 + rx * k * dmath::cos(a), m.1 + dy + ry * k * dmath::sin(a))
            })
            .collect()
    };
    let mut ps = arc(1.0, 0.0);
    ps.extend(arc(0.66, -0.1 * ry).into_iter().rev());
    edge(arr, &ps, 3.4, INK, 1.0);
    fill(arr, &ps, STEEL[1], 1.0);
    let mut lit = arc(0.8, -0.05 * ry);
    lit.extend(arc(0.66, -0.1 * ry).into_iter().rev());
    fill(arr, &lit, STEEL[2], 1.0);
}

impl Works {
    /// How many leaks are open at `t`.
    pub(super) fn open(&self, t: f64) -> usize {
        self.leaks.iter().filter(|l| t >= l.t0 && t < l.t1).count()
    }

    /// How many it made.
    pub(super) fn made(&self) -> usize {
        self.leaks.len()
    }

    /// Whether the duck still has a puddle after the last hit.
    pub(super) fn keeps_duck(&self) -> bool {
        self.keeps
    }

    /// After the last hit: whatever stands sinks, whoever is held is let go. If it won, the leaks go on; if it lost, they
    /// stop one by one ([`finale::Lost`]), and only the duck's puddle stays.
    fn close(&mut self, p: &PictureCtx, k: usize) {
        if !p.t_ko.is_finite() {
            return;
        }
        // (the moves' clock is behind the video's by the K.O.'s freeze)
        let late = p.t_hs - p.t_ko;
        let (ko, end) = (p.t_ko, p.show.grid.t_reassemble - late);
        for t in self.cols.iter_mut().map(|c| &mut c.t1) {
            *t = t.min(ko);
        }
        for t in self.clanks.iter_mut().map(|c| &mut c.t1) {
            *t = t.min(ko);
        }
        for t in self.corks.iter_mut().map(|c| &mut c.t1) {
            *t = t.min(ko);
        }
        for q in &mut self.lines {
            q.1 = q.1.min(ko);
        }
        let duck = self.leaks.iter().rposition(|l| l.t0 <= ko);
        self.keeps = duck.is_some_and(|i| self.leaks[i].t1 > ko) && self.away.last().is_none_or(|w| w.1 <= ko);
        self.lasts = end + 0.4 - ko;
        if k == p.win {
            for l in self.leaks.iter_mut().filter(|l| l.t1 > ko) {
                l.t1 = end;
            }
            self.away.push((end - 0.1, f64::INFINITY));
            if self.keeps {
                self.away.push((finale::won(ko, end).glug, f64::INFINITY));
            }
            return;
        }
        let l = finale::lost(ko, end, self.open(ko), self.beat);
        self.quacks = l.quack;
        for (n, q) in self.leaks.iter_mut().filter(|q| q.t1 > ko).enumerate() {
            q.t1 = l.stops + l.step * n as f64;
        }
        if self.keeps {
            self.dry = self.leaks.last().map(|l| l.id);
            self.away.push((end, f64::INFINITY));
        }
    }

    /// Which way the head of leak `l` looks at `t`: after the enemy, a little late; at its own jet while that is there.
    fn head(&self, p: &PictureCtx, l: &Leak, t: f64) -> f64 {
        let foe = was(p, 1 - self.k, t - 0.1);
        let q = [foe[0] - l.at[0], foe[1] - l.at[1]];
        let a = dmath::atan2(q[1], q[0]);
        let i = self.shots.partition_point(|s| s.t + 0.35 < t);
        let near = self.shots[i..].iter().take(4).find(|s| s.id == l.id && t > s.t - 0.25);
        let Some(s) = near else { return a };
        let b = dmath::atan2(s.to[1] - s.from[1], s.to[0] - s.from[0]);
        let u = ss(s.t - 0.25, s.t - 0.1, t) * (1.0 - ss(s.t + 0.2, s.t + 0.35, t));
        a + turn(a, b) * u
    }

    /// How a column stands at `t`: the top of it (units), or nothing.
    fn top(&self, c: &Col, s: &Scene<'_>) -> Option<f64> {
        let t = s.t;
        if t < c.t0 {
            return None;
        }
        let left = |t: f64| 1.0 - ((t - c.t0) / SPRINGS).min(1.0);
        let up = |t: f64| c.high * (1.0 - left(t) * left(t));
        if t < c.t1 {
            return Some(match c.rides {
                1 => s.pose.foe_up.max(0.2) + 0.12,
                2 => s.pose.up.max(0.2) + 0.05,
                _ => up(t) + 0.08 * dmath::sin(23.0 * t),
            });
        }
        let u = (t - c.t1) / if c.shut { 0.14 } else { SINKS };
        (u < 1.0).then(|| up(c.t1) * (1.0 - u * u))
    }

    /// Where the duck is at `t`: on the picture, how deep, whether it looks left, how it leans, its size.
    fn duck(&self, s: &Scene<'_>) -> Option<(P2, f64, bool, f64, f64)> {
        let t = s.t;
        if self.away.iter().any(|w| t >= w.0 && t < w.1) {
            return None;
        }
        let i = self.leaks.partition_point(|l| l.t0 <= t).checked_sub(1)?;
        let l = &self.leaks[i];
        if t >= l.t1 && l.drained {
            return None;
        }
        let cam = s.cam();
        let left = s.foe_px().0 < px(cam, l.at, 0.0).0;
        // the puddle's edge that is nearer to us
        let home = step_from(l.at, PI / 4.0 + if l.id % 2 == 0 { 0.75 } else { -0.75 }, 0.62, 0.0);
        let bob = |t: f64| 1.4 * dmath::sin(TAU * (t - l.t0) / s.beat / 2.0);
        let sits = px(cam, home, 0.0);
        let d = deep(cam, home, 0.3);
        // on its way out: the next hole will have it
        if let Some(n) = self.leaks.get(i + 1)
            && t > n.t0 - 0.35
        {
            let u = ((t - n.t0 + 0.35) / 0.3).min(1.0);
            let k = 1.0 - u * u;
            return (k > 0.1).then_some(((sits.0, sits.1 + 6.0 * u), d, left, 9.0 * u * u, k));
        }
        let col = self.cols.iter().find(|c| c.leak == l.id);
        let (from, t0, z0) = match col {
            Some(c) => {
                if t < c.t1 + if c.shut { 0.5 * s.beat } else { 0.0 } {
                    let z = if t < c.t1 { self.top(c, s)? } else { c.high };
                    let side = step_from(c.at, -PI / 4.0, if left { 0.95 } else { -0.95 }, 0.0);
                    let e = ((t - c.t0) / 0.2).min(1.0);
                    let q = lerp2(c.at, side, e);
                    let c = px(cam, q, z + 0.25);
                    let lean = 0.18 * dmath::sin(17.0 * t);
                    return Some(((c.0, c.1 + bob(t)), deep(cam, q, z + 0.6) - 0.05, left, lean, 1.0));
                }
                let side = step_from(c.at, -PI / 4.0, if left { 0.95 } else { -0.95 }, 0.0);
                (side, c.t1 + if c.shut { 0.5 * s.beat } else { 0.0 }, c.high)
            }
            None => (l.at, l.t0 + 0.1, 0.4),
        };
        let u = (t - t0) / 0.42;
        if u < 0.0 {
            return None;
        }
        if u < 1.0 {
            let q = lerp2(from, home, u);
            let z = z0 * (1.0 - u * u) + 3.2 * u * (1.0 - u);
            let tilt = 5.5 * u * (1.0 - u) * if left { -1.0 } else { 1.0 };
            return Some((px(cam, q, z), deep(cam, q, 0.6) - 0.3, left, tilt, 1.0));
        }
        // it looks about, once every two bars the other way
        let away = ((t - l.t0) / s.beat / 4.0).floor() as i64 % 3 == 2;
        Some((
            (sits.0, sits.1 + bob(t)),
            d,
            left != away,
            0.07 * dmath::sin(TAU * (t - l.t0) / s.beat / 2.0 + 1.0),
            1.0,
        ))
    }

    fn floor(&self, s: &Scene<'_>, arr: &mut Pix) {
        let (cam, t) = (s.cam(), s.t);
        let shut = |l: &Leak| {
            if self.dry == Some(l.id) {
                l.t1.max(self.away.last().map_or(0.0, |w| w.0))
            } else {
                l.t1
            }
        };
        for l in self.leaks.iter().filter(|l| t >= l.t0 && t < shut(l) + 0.35) {
            let shots = self.shots.iter().filter(|q| q.id == l.id && q.t < t).count() as f64;
            let grown = ss(l.t0, l.t0 + 0.7, t);
            let gone = ss(shut(l), shut(l) + 0.35, t);
            let r = (0.56 + 0.05 * shots.min(5.0)) * grown * (1.0 - gone);
            puddle(arr, cam, step_from(l.at, PI / 4.0, 0.1, 0.0), r, s.tick(), l.id as u64);
        }
        // the flange the nut sits on
        for c in self.clanks.iter().filter(|c| t >= c.t && t < c.t1 + 0.1) {
            let r = if c.foe { 0.86 } else { 0.5 };
            flange(arr, cam, c.at, r * pop(((t - c.t) / 0.12).min(1.0)), 0.0);
        }
        // PLUG IT: arrowheads run to the leak
        for &(t0, _, id) in self.lines.iter().filter(|q| t >= q.0 && t < q.1 + 0.05) {
            let Some(l) = self.leaks.iter().find(|l| l.id == id) else {
                continue;
            };
            let (a, b) = (px(cam, s.foe, 0.0), px(cam, l.at, 0.0));
            let far = kit::dist(a, b);
            if far < 12.0 {
                continue;
            }
            let u = ((b.0 - a.0) / far, (b.1 - a.1) / far);
            let grown = far * ss(t0, t0 + 0.25, t);
            let mut x = 26.0 + (t * 60.0).rem_euclid(17.0);
            while x < grown - 12.0 {
                let c = (a.0 + u.0 * x, a.1 + u.1 * x);
                let q = |f: f64, w: f64| (c.0 + u.0 * f - u.1 * w, c.1 + u.1 * f + u.0 * w);
                let head = [q(6.0, 0.0), q(-3.0, 6.0), q(-0.5, 0.0), q(-3.0, -6.0)];
                edge(arr, &head, 3.0, INK, 1.0);
                fill(arr, &head, FOAM, 1.0);
                x += 17.0;
            }
        }
        // where somebody will land
        for c in self.cols.iter().filter(|c| t >= c.t1 && t < c.t1 + 0.9 && c.shut) {
            let c = px(cam, c.at, 0.0);
            oval(arr, c, 15.0, 11.0, INK, 0.5);
        }
        for &(t0, at, big, _) in &self.splashes {
            // a ring of foam runs out over the floor
            let u = (t - t0) / 0.34;
            if (0.0..1.0).contains(&u) && big >= 0.7 {
                let c = px(cam, at, 0.0);
                let r = (0.5 + 1.5 * (1.0 - (1.0 - u) * (1.0 - u))) * big * ppu(cam, at, 0.0);
                ring(arr, c, r, 0.82 * r, 5.0 * (1.0 - u) + 1.0, FOAM);
            }
        }
    }

    /// The jet of shot `q`.
    fn shoot(&self, s: &Scene<'_>, q: &Shot, arr: &mut Pix) {
        let t = s.t;
        let (a, b) = Self::line_of(s, q);
        let stay = STAYS[usize::from(q.big)];
        let u = if t < q.t {
            (t - q.t + THERE) / THERE
        } else {
            1.0 + (t - q.t - stay).max(0.0) / RUNS
        };
        let w = if q.big { 19.0 } else { 11.0 };
        jet(arr, a, b, w, u, t);
        let age = t - q.t;
        if (0.0..0.16).contains(&age) && q.hit {
            star(
                arr,
                b,
                5.0,
                if q.big { 30.0 } else { 19.0 },
                7,
                age / 0.16,
                q.id as u64 + 5,
                FOAM,
            );
        }
    }

    /// From where to where a jet goes on the picture.
    fn line_of(s: &Scene<'_>, q: &Shot) -> (P2, P2) {
        let cam = s.cam();
        let th = dmath::atan2(q.to[1] - q.from[1], q.to[0] - q.from[0]);
        let a = px(cam, step_from(q.from, th, MOUTH.1 + 0.06, 0.0), MOUTH.0);
        if !q.hit {
            return (a, px(cam, q.to, 0.05));
        }
        let foe = s.was(1 - s.k, q.t);
        let far = dmath::hypot(foe[0] - q.from[0], foe[1] - q.from[1]);
        let to = step_from(q.from, th, (far - 0.45).max(0.45), 0.0);
        (a, px(cam, to, 0.55))
    }

    /// The floor swells round an enemy that is stuck in it.
    fn cork(s: &Scene<'_>, c: &Cork, arr: &mut Pix) {
        let (t, q) = (s.t, s.foe_px());
        let r = s.ball_r(s.foe);
        let press = ((t - c.t) / (c.t1 - c.t).max(0.1)).clamp(0.0, 1.0);
        let shiver = 1.3 * press * press * dmath::sin(70.0 * t);
        let m = (q.0 + shiver, q.1 + 0.62 * r);
        let (rx, ry) = (r * (1.25 + 0.5 * press), r * (0.62 + 0.3 * press));
        collar(arr, m, rx, ry);
        for a in [0.55, 1.6, 2.6] {
            // cracks, further and further out
            let from = (m.0 + 0.7 * rx * dmath::cos(a), m.1 + 0.62 * ry * dmath::sin(a));
            let k = 0.75 + 0.35 * press;
            line(
                arr,
                from,
                (m.0 + k * rx * dmath::cos(a), m.1 + k * ry * dmath::sin(a)),
                2.0,
                INK,
                1.0,
            );
        }
        // and the water looks for a way out
        for i in 0..4 {
            let a = PI * (0.12 + 0.25 * f64::from(i)) + 0.1;
            let n = press * (0.75 + 0.35 * dmath::sin(31.0 * t + 2.0 * f64::from(i)));
            if n < 0.25 {
                continue;
            }
            let from = (m.0 + 0.9 * rx * dmath::cos(a), m.1 + 0.8 * ry * dmath::sin(a));
            let way = if i % 2 == 0 { -0.5 } else { -0.9 };
            let to = (from.0 + 20.0 * n * dmath::cos(a), from.1 + 20.0 * n * way);
            line(arr, from, to, 6.4, INK, 1.0);
            line(arr, from, to, 3.6, WATER[2], 1.0);
            oval(arr, to, 2.6, 2.6, FOAM, 1.0);
        }
    }

    /// Two arrows round what is being turned.
    fn arrows(s: &Scene<'_>, at: W2, z: f64, way: f64, age: f64, arr: &mut Pix) {
        let u = age / 0.3;
        if !(0.0..1.0).contains(&u) {
            return;
        }
        let c = px(s.cam(), at, z);
        let r = s.ball_r(at) + 9.0;
        let spin = way * (0.2 + 1.2 * (1.0 - (1.0 - u) * (1.0 - u)));
        for half in [0.0, PI] {
            let p = |a: f64, d: f64| (c.0 + (r + d) * dmath::cos(a), c.1 + 0.86 * (r + d) * dmath::sin(a));
            let a1 = half + spin + 0.5;
            let a0 = a1 - way * 0.95 * (1.0 - 0.7 * u);
            let pts: Vec<P2> = (0..=6).map(|i| p(lerp(a0, a1, f64::from(i) / 6.0), 0.0)).collect();
            let head = [p(a1 + way * 0.26, 0.0), p(a1, 6.0), p(a1, -6.0)];
            for q in pts.windows(2) {
                line(arr, q[0], q[1], 6.4, INK, 1.0);
            }
            edge(arr, &head, 3.0, INK, 1.0);
            for q in pts.windows(2) {
                line(arr, q[0], q[1], 3.2, WHITE, 1.0);
            }
            fill(arr, &head, WHITE, 1.0);
        }
    }
}

/// A ring on the floor.
fn ring(arr: &mut Pix, c: P2, rx: f64, ry: f64, w: f64, col: bf_picture::camera::V3) {
    let n = 28;
    let p = |i: usize| {
        let a = i as f64 / n as f64 * TAU;
        (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a))
    };
    for i in 0..n {
        line(arr, p(i), p(i + 1), w + 2.4, INK, 1.0);
    }
    for i in 0..n {
        line(arr, p(i), p(i + 1), w, col, 1.0);
    }
}

impl Act for Works {
    fn read(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        match e.kind.as_str() {
            "cf_leak" => self.leaks.push(Leak {
                id: e.i(3),
                t0: e.t,
                at: at(4),
                t1: f64::INFINITY,
                drained: false,
                shows: e.t + 0.1,
            }),
            "cf_shut" => {
                if let Some(l) = self.leaks.iter_mut().find(|l| l.id == e.i(3)) {
                    l.t1 = e.t;
                    l.drained = e.i(4) == 1;
                }
            }
            "cf_drip" => self.shots.push(Shot {
                id: e.i(3),
                t: e.t,
                from: at(5),
                to: at(7),
                hit: e.i(9) == 1,
                big: false,
            }),
            "cf_blast" => self.shots.push(Shot {
                id: e.i(3),
                t: e.t,
                from: at(4),
                to: at(6),
                hit: e.i(8) == 1,
                big: true,
            }),
            "cf_pop" => {
                let card = e.i(7);
                self.cols.push(Col {
                    t0: e.t,
                    at: at(4),
                    high: e.f(6),
                    card,
                    rides: match (e.i(8), card) {
                        (1, _) => 1,
                        (_, 4 | 7) => 2,
                        _ => 0,
                    },
                    t1: f64::INFINITY,
                    shut: false,
                    leak: e.i(3),
                });
                self.splashes.push((e.t, at(4), 1.0, None));
            }
            "cf_clank" => self.clanks.push(Clank {
                t: e.t,
                t1: f64::INFINITY,
                at: at(4),
                foe: e.i(3) == 1 && e.i(6) != 6,
                creaks: 0,
            }),
            "cf_creak" => {
                self.creaks.push((e.t, e.i(4), at(5)));
                if let Some(c) = self.clanks.last_mut() {
                    c.creaks += 1;
                }
            }
            "cf_done" => self.dones.push((e.t, at(3))),
            "cf_oops" => self.oopses.push(e.t),
            "cf_line" => self.lines.push((e.t, e.f(4), e.i(3))),
            "cf_cork" => self.corks.push(Cork {
                t: e.t,
                t1: f64::INFINITY,
                at: at(4),
            }),
            "cf_skip" => self.splashes.push((e.t, at(4), 0.75, None)),
            "cf_land" => self.splashes.push((e.t, at(3), 0.45, None)),
            "cf_splat" => {
                self.splats.push(e.t);
                self.splashes.push((e.t, at(3), 0.9, None));
            }
            "cf_stomp" => self.stomps.push((e.t, at(3), e.i(5) == 1)),
            "cf_none" => self.nones.push((e.t, at(3))),
            "cf_throw" => self.throws.push(e.t),
            "cf_tap" => self.taps.push((e.t, e.i(3))),
            "cf_ride" => self.rides.push((e.t, e.f(5))),
            "cf_drop" => self.drops.push(e.t),
            "cfa_start" | "cfb_start" | "cfc_start" => self.away.push((e.t, f64::INFINITY)),
            "cfa_end" | "cfb_end" | "cfc_end" => {
                if let Some(w) = self.away.last_mut() {
                    w.1 = e.t;
                }
            }
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        self.beat = p.show.grid.beat;
        let beat = self.beat;
        let after = |list: &[f64], t: f64| list.iter().copied().find(|&x| x >= t);
        for c in &mut self.cols {
            // a plain one stands as long as its rider is on it
            c.t1 = match (c.card, c.rides) {
                (3, 1) => {
                    c.shut = true;
                    self.taps.iter().find(|q| q.0 >= c.t0).map_or(c.t0 + beat, |q| q.0)
                }
                (_, 1) => after(&self.throws, c.t0 + 0.1).map_or(c.t0 + 0.6 * beat, |t| t + 0.35 * beat),
                (7, _) => self
                    .rides
                    .iter()
                    .find(|q| q.0 >= c.t0 - 0.01)
                    .map_or(c.t0 + beat, |q| q.1),
                (_, 2) => c.t0 + 1.08 * beat,
                _ => c.t0 + 0.8 * beat,
            }
            .min(c.t0 + 2.6 * beat);
        }
        for l in &mut self.leaks {
            if let Some(c) = self.cols.iter().find(|c| c.leak == l.id)
                && dmath::hypot(c.at[0] - l.at[0], c.at[1] - l.at[1]) < 0.3
            {
                l.shows = c.t1 + 0.05;
            }
        }
        let ends: Vec<f64> = self.cols.iter().map(|c| c.t0).collect();
        for c in &mut self.clanks {
            let late = self.nones.iter().map(|n| n.0).find(|&t| t >= c.t);
            let gone = [after(&ends, c.t), late, after(&self.drops, c.t)];
            c.t1 = gone.iter().flatten().copied().fold(c.t + 6.0 * beat, f64::min);
        }
        for c in &mut self.corks {
            let gone = [after(&ends, c.t), after(&self.drops, c.t)];
            c.t1 = gone.iter().flatten().copied().fold(c.t + 3.0 * beat, f64::min);
        }
        for q in &self.shots {
            // what misses splashes on the floor
            let big = if q.big { 0.8 } else { 0.5 };
            if !q.hit {
                self.splashes.push((q.t, q.to, big, None));
            } else {
                let th = dmath::atan2(q.to[1] - q.from[1], q.to[0] - q.from[0]);
                self.splashes.push((q.t, was(p, 1 - k, q.t), big, Some(th)));
            }
        }
        self.splashes.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.close(p, k);
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        if own {
            let mut b = Ball::up(pose.up);
            b.near = if pose.up > 0.02 { 0.6 } else { 0.0 };
            if let Some(&(t0, _)) = self.dones.iter().find(|q| t >= q.0 && t < q.0 + 0.3) {
                // proud
                let u = dmath::sin(PI * (t - t0) / 0.3);
                return Some(b.squash(1.0 + 0.1 * u, 1.0 + 0.16 * u));
            }
            if let Some(&t0) = self.oopses.iter().find(|&&t0| t >= t0 && t < t0 + 0.24) {
                let u = (t - t0) / 0.24;
                b.lift += 2.4 * u * (1.0 - u);
                return Some(b.squash(1.0 - 0.16 * (1.0 - u), 1.0 + 0.22 * (1.0 - u)));
            }
            return None;
        }
        let b = Ball::of_foe(pose);
        if let Some(&t0) = self.splats.iter().find(|&&t0| t >= t0 && t < t0 + 0.26) {
            // flat as a stamp, and round again
            let u = 1.0 - (t - t0) / 0.26;
            return Some(b.squash(1.0 + 0.45 * u, 1.0 - 0.42 * u));
        }
        if let Some(c) = self.cols.iter().find(|c| c.rides == 1 && t >= c.t0 && t < c.t0 + 0.24) {
            let u = 1.0 - (t - c.t0) / 0.24;
            return Some(b.squash(1.0 - 0.18 * u, 1.0 + 0.26 * u));
        }
        if let Some(c) = self.clanks.iter().find(|c| c.foe && t >= c.t && t < c.t + 0.16) {
            let u = 1.0 - (t - c.t) / 0.16;
            return Some(b.squash(1.0 - 0.14 * u, 1.0 + 0.1 * u));
        }
        if pose.foe_is == is::CORKS {
            let shake = 0.03 * dmath::sin(60.0 * t);
            return Some(b.squash(1.06 + shake, 0.94 - shake));
        }
        None
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let (cam, t) = (s.cam(), s.t);
        let mut all = vec![(f64::MAX, kind::FLOOR * 1000)];
        for (i, l) in self.leaks.iter().enumerate() {
            if t >= l.shows && t < l.t1 + 0.25 {
                all.push((deep(cam, l.at, 0.35), kind::LEAK * 1000 + i as u32));
            }
        }
        for (i, q) in self.shots.iter().enumerate() {
            if t > q.t - THERE && t < q.t + STAYS[usize::from(q.big)] + RUNS {
                let d = deep(cam, lerp2(q.from, q.to, 0.5), 0.5).min(deep(cam, q.from, 0.5));
                all.push((d - 0.05, kind::SHOT * 1000 + i as u32));
            }
        }
        for (i, c) in self.cols.iter().enumerate() {
            if let Some(z) = self.top(c, s) {
                let d = deep(cam, c.at, 0.0) + 0.05;
                all.push((d, kind::COLUMN * 1000 + i as u32));
                if c.rides > 0 && t < c.t1 {
                    all.push((deep(cam, c.at, R + z) - 0.7, kind::LIP * 1000 + i as u32));
                }
            }
        }
        for (i, c) in self.clanks.iter().enumerate() {
            if t >= c.t && t < c.t1 {
                if c.foe {
                    all.push((deep(cam, s.foe, 0.0) + 0.05, kind::THREAD * 1000 + i as u32));
                    if s.pose.foe_up < -SCREWED {
                        // OTHER WAY: it goes down into the floor
                        all.push((deep(cam, s.foe, 0.0) - 1.2, kind::COLLAR * 1000 + i as u32));
                    }
                }
                if t < c.t + 0.16 {
                    all.push((deep(cam, c.at, R) - 0.9, kind::GRIP * 1000 + i as u32));
                }
            }
        }
        for (i, c) in self.creaks.iter().enumerate() {
            if t >= c.0 && t < c.0 + 0.3 {
                all.push((deep(cam, c.2, 1.2) - 0.8, kind::TURN * 1000 + i as u32));
            }
        }
        for (i, c) in self.corks.iter().enumerate() {
            if t >= c.t && t < c.t1 {
                all.push((deep(cam, c.at, 0.0) - 0.75, kind::CORK * 1000 + i as u32));
            }
        }
        for (i, c) in self.splashes.iter().enumerate() {
            if t >= c.0 && t < c.0 + 0.62 {
                all.push((deep(cam, c.1, 0.8) - 0.5, kind::SPLASH * 1000 + i as u32));
            }
        }
        if let Some((_, d, ..)) = self.duck(s) {
            all.push((d, kind::DUCK * 1000));
        }
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        let (cam, t) = (s.cam(), s.t);
        let i = (layer % 1000) as usize;
        match layer / 1000 {
            kind::FLOOR => self.floor(s, arr),
            kind::LEAK => {
                let l = &self.leaks[i];
                let grown = pop(((t - l.shows) / 0.22).min(1.0)) * (1.0 - ss(l.t1, l.t1 + 0.22, t));
                let th = self.head(s.p, l, t);
                // half a beat before it shoots it holds its breath, and rattles
                let wait = self
                    .shots
                    .iter()
                    .filter(|q| q.id == l.id)
                    .map(|q| q.t - t)
                    .find(|&w| w > 0.0);
                let near = wait.filter(|&w| w < 0.5 * s.beat);
                let up = near.map_or(0.0, |w| 3.0 * dmath::sin(40.0 * w).abs());
                if near.is_none() && t < l.t1 && grown > 0.95 {
                    self::spit(s, l.at, th, t + 0.37 * l.id as f64, arr);
                }
                leak(arr, cam, l.at, th, grown.min(1.12), up);
            }
            kind::SHOT => self.shoot(s, &self.shots[i], arr),
            kind::COLUMN => {
                let c = &self.cols[i];
                if let Some(z) = self.top(c, s) {
                    let (foot, top) = (px(cam, c.at, 0.0), px(cam, c.at, z));
                    let thin = if t < c.t1 {
                        1.0
                    } else {
                        1.0 - 0.35 * ((t - c.t1) / SINKS).min(1.0)
                    };
                    let k = if c.card == 2 || c.card == 5 { 1.25 } else { 1.0 };
                    column(arr, foot, top.1, THICK * thin * k, t, true);
                }
            }
            kind::LIP => {
                let c = &self.cols[i];
                if let Some(z) = self.top(c, s) {
                    let p = px(cam, c.at, z);
                    let k = if c.card == 2 || c.card == 5 { 1.25 } else { 1.0 };
                    column_head(arr, (p.0, p.1 + 4.0), THICK * k, t, 1);
                }
            }
            kind::THREAD => {
                thread(arr, cam, s.foe, s.foe_z, 38.0, s.pose.foe_turn);
            }
            kind::CORK => Self::cork(s, &self.corks[i], arr),
            kind::COLLAR => {
                let (q, r) = (px(cam, s.foe, R + s.pose.foe_up), s.ball_r(s.foe));
                let u = (-s.pose.foe_up / 0.3).min(1.0);
                // (wider than its health ring, which lies over everything)
                collar(arr, (q.0, q.1 + 0.62 * r), 1.85 * r, (0.6 + 0.5 * u) * r);
            }
            kind::DUCK => {
                if let Some((c, _, left, th, k)) = self.duck(s) {
                    duck(arr, c, k, left, th);
                    if self.quacks > 0.0 {
                        quack(arr, c, k, left, t - self.quacks);
                    }
                }
            }
            kind::SPLASH => {
                let (t0, at, big, way) = self.splashes[i];
                let age = t - t0;
                let c = px(cam, at, 0.0);
                let r = ppu(cam, at, 0.0);
                let u = age / 0.3;
                if u < 1.0 && way.is_none() {
                    let g = big * r * (0.55 + 0.6 * u);
                    let h = 24.0 * big * (1.0 - u) * (0.4 + 1.6 * u).min(1.0);
                    crown(arr, c, g, 0.8 * g, h, if big > 0.7 { 9 } else { 6 }, false, 0.4);
                    crown(arr, c, g, 0.8 * g, h, if big > 0.7 { 9 } else { 6 }, true, 0.4);
                }
                let n = (15.0 * big) as usize;
                let z = if way.is_some() { 0.6 } else { 0.1 };
                drops(arr, cam, at, z, age, 0.6, n, 2.0 * big, 1.5 * big, way, i as u64 + 3);
            }
            kind::TURN => {
                let (t0, way, at) = self.creaks[i];
                Self::arrows(s, at, R + s.foe_z, way as f64, t - t0, arr);
            }
            kind::GRIP => {
                let c = &self.clanks[i];
                let u = (t - c.t) / 0.16;
                let q = px(cam, c.at, if c.foe { R } else { 0.1 });
                let r = if c.foe { s.ball_r(c.at) } else { 8.0 };
                star(arr, q, r + 3.0, r + 22.0, 8, u, 3 + i as u64, WHITE);
            }
            _ => {}
        }
    }

    fn after(&self, s: &Scene<'_>, arr: &mut Pix, _drawn: &[DrawnBall]) {
        let t = s.t;
        for &(t0, at, big) in &self.stomps {
            if (0.0..0.2).contains(&(t - t0)) {
                let c = px(s.cam(), at, 0.2);
                star(arr, c, 12.0, if big { 40.0 } else { 26.0 }, 8, (t - t0) / 0.2, 11, FOAM);
            }
        }
    }

    fn tops(&self, t: f64) -> bool {
        let on = |t0: f64, life: f64| (t0..t0 + life).contains(&t);
        self.dones.iter().any(|q| on(q.0, GLEAMS)) || self.oopses.iter().any(|&t0| on(t0, STARTS))
    }

    fn top(&self, s: &Scene<'_>, arr: &mut Pix) {
        let r = s.ball_r(s.me);
        for &(t0, at) in &self.dones {
            // on the glass of whoever is there, or on the pipe in the floor
            let on = |kk: usize| {
                let q = s.was(kk, t0);
                dmath::hypot(q[0] - at[0], q[1] - at[1]) < 0.6
            };
            let c = if on(1 - s.k) || on(s.k) {
                let c = px(s.cam(), at, R);
                (c.0 - 0.6 * r, c.1 - 0.7 * r)
            } else {
                px(s.cam(), at, 0.5)
            };
            gleam(arr, c, 1.25 * r, s.t - t0, GLEAMS);
        }
        let head = s.me_px();
        for &t0 in &self.oopses {
            strokes(arr, (head.0, head.1 - 1.3 * r), -0.5 * PI, 21.0, s.t - t0, STARTS);
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "cf_pop" => Some(if matches!(e.i(7), 2 | 5) { 1.1 } else { 0.75 }),
            "cf_clank" => Some(0.22),
            "cf_creak" => Some(0.12),
            "cf_splat" => Some(0.7),
            "cf_clang" if e.i(3) > 0 => Some(0.5),
            "cf_cork" => Some(0.3),
            "cf_stomp" => Some(0.5),
            "cf_blast" => Some(0.45),
            "cf_skip" => Some(0.25),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "cf_pop").then_some(0.3)
    }

    fn lasts(&self) -> f64 {
        self.lasts
    }
}

/// What a leak spits when it does nothing else: three drops on their way from its mouth to the floor.
pub(super) fn spit(s: &Scene<'_>, at: W2, th: f64, t: f64, arr: &mut Pix) {
    let cam = s.cam();
    for i in 0..3 {
        let u = (t * 2.6 + f64::from(i) / 3.0).rem_euclid(1.0);
        let far = MOUTH.1 + 0.05 + 0.38 * u;
        let h = MOUTH.0 * (1.0 - u * u) + 0.12 * u * (1.0 - u);
        kit::drop(arr, px(cam, step_from(at, th, far, 0.0), h), 2.6 - 0.6 * u);
    }
}
