//! LOOK DOWN: a hole painted on the floor, dragged like a rug under an enemy that does not notice, until it looks down. The
//! hole is a canyon: a pale rim, strata in orange and brown, a river at the bottom of it.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene};
use super::gear::Brush;
use super::kit::{P2, W2, dust_ring, lerp, lerp2, line, pop, puff, px, rnd, ss, star, word};
use super::masterpiece::seen;
use super::paint::INK;
use super::standard::write_back;

const RIM: V3 = [255.0, 246.0, 226.0];
/// The strata from the top down, and how light the ledge between them is.
const ROCK: [V3; 6] = [
    [240.0, 158.0, 88.0],
    [214.0, 118.0, 62.0],
    [186.0, 88.0, 52.0],
    [146.0, 62.0, 50.0],
    [104.0, 42.0, 50.0],
    [66.0, 26.0, 50.0],
];
const DEEP: V3 = [36.0, 16.0, 44.0];
const RIVER: V3 = [84.0, 220.0, 255.0];
const ASKS: [V3; 2] = [[255.0, 248.0, 176.0], [255.0, 214.0, 64.0]];
const SHOUTS: [V3; 2] = [[255.0, 226.0, 200.0], [255.0, 96.0, 70.0]];
/// How far down the picture the bottom of the hole is from its middle, in its own radii.
const DOWN: f64 = 0.6;
/// How high over the ring somebody appears who comes down again.
const SKY: f64 = 11.0;
/// Seconds the beret is behind, when its owner falls.
const HAT: f64 = 0.28;

/// One of them.
#[derive(Clone, Debug, Default)]
struct One {
    t0: f64,
    r: f64,
    round: f64,
    /// Where it is, when.
    at: Vec<(f64, W2)>,
    /// Somebody looks down: when, where, whether it is the artist.
    oh: Option<(f64, W2, bool)>,
    /// (from, to, where)
    falls: Vec<(f64, f64, W2)>,
    drops: Vec<(f64, f64, W2)>,
    /// It is dragged aside: from when to when.
    pull: Option<(f64, f64)>,
    thud: Option<(f64, W2)>,
    end: Option<f64>,
}

impl One {
    fn own(&self) -> bool {
        self.oh.is_some_and(|o| o.2)
    }

    /// Where its middle is at `t`, and how big it is (0 to 1).
    fn place(&self, t: f64) -> Option<(W2, f64)> {
        // it closes: when it was broken off right away, else once everybody has seen what it was for
        let stays = if self.thud.is_some() { 0.45 } else { 0.0 };
        if let Some(e) = self.end.map(|e| e + stays).filter(|e| t >= *e) {
            let u = (t - e) / 0.3;
            return (u < 1.0).then(|| (self.at.last().map_or([0.0; 2], |q| q.1), 1.0 - u));
        }
        let i = self.at.partition_point(|q| q.0 <= t + 1e-9);
        let a = i.checked_sub(1).map(|i| self.at[i])?;
        let c = match self.at.get(i) {
            Some(b) if b.0 - a.0 < 0.1 => lerp2(a.1, b.1, (t - a.0) / (b.0 - a.0)),
            _ => a.1,
        };
        Some((c, 1.0))
    }
}

/// LOOK DOWN.
#[derive(Clone, Debug, Default)]
pub(super) struct Hole {
    all: Vec<One>,
    beat: f64,
}

/// How big somebody is who has been falling for `u` of the way (1: a dot far below).
fn small(u: f64) -> f64 {
    1.0 / (1.0 + 15.0 * u * u)
}

impl Hole {
    /// The shadow of whoever comes down beside the hole: it grows.
    fn shadow(&self, o: &One, col: &mut [V3], c: &CanvasCtx<'_>) {
        let (Some((a, z)), Some((_, at, _))) = (o.pull, o.oh) else {
            return;
        };
        let from = a + 0.45 * (z - a);
        let till = o
            .drops
            .last()
            .filter(|d| d.0 >= z - 0.05)
            .map_or(z + self.beat, |d| d.1);
        if c.t < from || c.t >= till {
            return;
        }
        let u = (c.t - from) / (till - from);
        let (r, dark) = (lerp(0.16, 0.66, u * u), lerp(0.3, 0.62, u));
        for (j, out) in col.iter_mut().enumerate() {
            if dmath::hypot(c.sxp[j] - at[0], c.szp[j] - at[1]) < r {
                *out = out.map(|v| v * (1.0 - dark));
            }
        }
    }

    fn now(&self, t: f64) -> Option<&One> {
        let i = self.all.partition_point(|o| o.t0 <= t + 1e-9);
        i.checked_sub(1)
            .map(|i| &self.all[i])
            .filter(|o| t < o.end.map_or(f64::MAX, |e| e + 0.8))
    }

    /// The ball that falls, at `t`.
    fn falling(&self, o: &One, t: f64) -> Option<Ball> {
        let (t_oh, at, _) = o.oh?;
        if t < t_oh {
            return None;
        }
        if let Some(&(a, z, c)) = o.falls.iter().rev().find(|f| t >= f.0 && t < f.1) {
            let u = (t - a) / (z - a);
            let k = small(u);
            let down = (DOWN * o.r + 0.55) * (1.0 - k);
            let d = seen(0.0, down);
            let mut b = Ball::up(0.0);
            b.at = Some([c[0] + d[0], c[1] + d[1]]);
            b.scale = k;
            b.turn = 5.0 * u;
            b.near = 0.4;
            return Some(b);
        }
        if let Some(&(a, z, c)) = o.drops.iter().rev().find(|f| t >= f.0 && t < f.1) {
            let u = (t - a) / (z - a);
            let mut b = Ball::up(SKY * (1.0 - u * (0.55 + 0.45 * u))).squash(0.84, 1.24);
            b.at = Some(c);
            b.near = 1.2;
            return Some(b);
        }
        if o.thud.is_none_or(|q| t < q.0) && o.falls.first().is_some_and(|f| t >= f.1) {
            // the hole is dragged aside; whoever fell through it is still on the way
            return Some(Ball::hidden());
        }
        if let Some((t1, _)) = o.thud.filter(|q| t >= q.0) {
            let age = t - t1;
            if age > 0.7 {
                return None;
            }
            let w = dmath::exp(-5.0 * age) * dmath::cos(TAU * 3.4 * age);
            return Some(Ball::up(0.0).squash(1.0 + 0.42 * w, 1.0 - 0.5 * w));
        }
        if o.falls.is_empty() {
            // it hangs there, and has a look: its head goes down
            let mut b = Ball::up(0.05 + 0.04 * dmath::sin(TAU * 2.0 * (t - t_oh)));
            b.at = Some(at);
            b.near = 0.0;
            let u = ss(0.45, 0.62, (t - t_oh) / self.beat);
            b.turn = PI * u;
            return Some(b);
        }
        None
    }
}

const BACK: u32 = 0;
const FRONT: u32 = 1;

/// Where a "?" goes: over the head at `c`, or beside it where the names and the banners are.
pub(super) fn beside(c: P2, up: f64) -> P2 {
    if c.1 - up > 150.0 {
        return (c.0, c.1 - up);
    }
    let side = if c.0 > 0.5 * W as f64 { -1.0 } else { 1.0 };
    (c.0 + 46.0 * side, c.1 - 12.0)
}

impl Act for Hole {
    fn read(&mut self, e: &Event) {
        if e.kind == "tbb_start" {
            let (t0, c) = (e.f(3), [e.f(4), e.f(5)]);
            self.all.push(One {
                t0,
                r: e.f(6),
                round: e.f(7),
                at: vec![(t0, c)],
                ..One::default()
            });
            return;
        }
        let Some(o) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "tbb_at" => o.at.push((e.t, [e.f(3), e.f(4)])),
            "tbb_oh" => {
                let q = [e.f(3), e.f(4)];
                o.at.push((e.t, q));
                o.oh = Some((e.t, q, e.i(5) == 1));
            }
            "tbb_fall" => o.falls.push((e.f(3), e.f(4), [e.f(5), e.f(6)])),
            "tbb_drop" => o.drops.push((e.f(3), e.f(4), [e.f(5), e.f(6)])),
            "tbb_pull" => {
                o.at.push((e.t, [e.f(5), e.f(6)]));
                o.pull = Some((e.f(3), e.f(4)));
            }
            "tbb_thud" => o.thud = Some((e.t, [e.f(3), e.f(4)])),
            "tbb_end" => o.end = Some(e.t),
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        self.beat = p.show.grid.beat;
        // (what the K.O. broke off closes after it)
        if let Some(o) = self.all.last_mut().filter(|o| o.end.is_none()) {
            o.end = Some(p.t_ko + 1e-3);
        }
    }

    fn lasts(&self) -> f64 {
        0.75
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, _q: &Pose) -> Option<Ball> {
        let o = self.now(t)?;
        if own != o.own() || o.oh.is_none() {
            return None;
        }
        if o.end.is_some_and(|e| t >= e) && o.thud.is_none() {
            return None;
        }
        self.falling(o, t)
    }

    fn hat(&self, t: f64) -> (f64, f64) {
        match self.now(t).filter(|o| o.own()) {
            Some(o) if o.falls.first().is_some_and(|f| t >= f.0) => {
                let done = o.thud.map_or(0.0, |(t1, _)| ss(t1 + HAT, t1 + HAT + 0.05, t));
                (HAT * (1.0 - done), 0.0)
            }
            _ => (0.0, 0.0),
        }
    }

    fn brush(&self, s: &Scene<'_>, q: Brush) -> Option<Option<Brush>> {
        if s.pose.mode != 5 {
            return None;
        }
        let o = self.now(s.t)?;
        let quiet = o.oh.map_or(0.0, |(t, ..)| ss(t, t + 0.25, s.t));
        let drags = o
            .pull
            .map_or(0.0, |(a, z)| ss(a - 0.1, a, s.t) * (1.0 - ss(z, z + 0.2, s.t)));
        let quiet = quiet * (1.0 - drags);
        // its bristles are on the floor, at the hole's rim; and out of the picture's middle while somebody hangs there
        let under = if s.pose.does == 4 { 0.42 } else { 0.0 };
        let tip = s.pose.len + 0.15;
        let dip = (q.h - 0.14) / tip.max(0.8);
        Some(Some(Brush {
            tip: lerp(tip, q.tip, quiet) - under,
            dip: lerp(dip, q.dip, quiet),
            head: 1.12,
            ..q
        }))
    }

    fn paint(&self, _p: &PictureCtx, _k: usize, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        let Some(o) = self.now(t) else { return };
        let Some((at, size)) = o.place(t) else {
            self.shadow(o, col, c);
            return;
        };
        let b = (t - o.t0) / self.beat;
        let r = o.r * size;
        // first it is only black paint; then it is deep
        let open = ss(1.0, 1.35, b);
        let swept = TAU * ss(0.0, 1.0, b);
        let was = o.place(t - 0.06).map_or(at, |q| q.0);
        // dragged along, it flaps
        let pace = (dmath::hypot(at[0] - was[0], at[1] - was[1]) / 0.06).min(6.0) / 6.0;
        let rim = |a: f64| {
            r * (1.0
                + 0.055 * dmath::sin(3.0 * a + 0.8)
                + 0.035 * dmath::sin(5.0 * a + 2.1)
                + 0.05 * pace * dmath::sin(4.0 * a - 22.0 * t))
        };
        for (j, out) in col.iter_mut().enumerate() {
            let d = [c.sxp[j] - at[0], c.szp[j] - at[1]];
            let far = dmath::hypot(d[0], d[1]);
            if far > r * 1.2 + 0.2 {
                continue;
            }
            let a = dmath::atan2(d[1], d[0]);
            if b < 1.0 && (o.round * a).rem_euclid(TAU) > swept {
                continue;
            }
            let edge = rim(a);
            if far > edge + 0.15 {
                continue;
            }
            if far > edge + 0.115 {
                *out = INK;
                continue;
            }
            if far > edge + 0.03 {
                *out = if b < 1.0 { INK } else { RIM };
                continue;
            }
            if far > edge {
                *out = INK;
                continue;
            }
            if open <= 0.0 {
                *out = [38.0, 24.0, 58.0];
                continue;
            }
            // the picture's right and down, in its own radii
            let s = std::f64::consts::FRAC_1_SQRT_2 / r.max(1e-6);
            let (x, y) = ((d[0] - d[1]) * s, (d[0] + d[1]) * s);
            let mut now = ROCK[0];
            let n = ROCK.len();
            let mut inside = true;
            for (i, next) in ROCK.iter().copied().skip(1).chain([DEEP]).enumerate() {
                let i = i + 1;
                let u = i as f64 / n as f64 * open;
                let (rr, down) = (1.0 - 0.68 * u, DOWN * u);
                let (dx, dy) = (x, y - down);
                let q = dmath::hypot(dx, dy);
                let g = dmath::atan2(dy, dx);
                let i6 = i as f64;
                let lim = rr
                    * (1.0
                        + 0.05 * dmath::sin(4.0 * g + 1.7 * i6)
                        + 0.035 * dmath::sin(9.0 * g + 2.9 * i6)
                        + 0.05 * dmath::sin(3.0 * g + 0.8));
                if q > lim {
                    // the ledge catches the light
                    if q < lim + 0.035 {
                        now = now.map(|v| (v * 0.62).min(255.0));
                    }
                    inside = false;
                    break;
                }
                now = next;
            }
            if inside {
                // the river
                let (dx, dy) = (x, y - DOWN * open);
                let w = 0.055 * dmath::sin(13.0 * dx + 0.8) + 0.03 * dmath::sin(29.0 * dx);
                if (dy - w - 0.02).abs() < 0.03 {
                    now = if ((dx * 30.0 - 9.0 * t).rem_euclid(5.0)) < 0.9 {
                        [230.0, 252.0, 255.0]
                    } else {
                        RIVER
                    };
                }
            }
            *out = now;
        }
        self.shadow(o, col, c);
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        if self.now(s.t).is_none() {
            return Vec::new();
        }
        vec![(f64::MAX, BACK), (-1e6, FRONT)]
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {
        let t = s.t;
        let Some(o) = self.now(t) else { return };
        let mut arr = fr.array();
        if layer == BACK {
            // far below, a little puff: it has arrived
            for &(_, z, c) in &o.falls {
                let age = t - (z - 0.08);
                if (0.0..0.4).contains(&age) {
                    let d = seen(0.0, DOWN * o.r);
                    let q = px(s.cam(), [c[0] + d[0], c[1] + d[1]], 0.0);
                    let u = age / 0.4;
                    for i in 0..6 {
                        let a = TAU * i as f64 / 6.0;
                        puff(
                            &mut arr,
                            (q.0 + 7.0 * u * dmath::cos(a), q.1 + 4.0 * u * dmath::sin(a)),
                            2.8 * (1.0 - 0.6 * u),
                            [255.0, 244.0, 226.0],
                            1.0,
                        );
                    }
                }
            }
            if let Some((t1, at)) = o.thud {
                let age = t - t1;
                dust_ring(&mut arr, s.cam(), at, age, 0.6, 14, 1.5, 88);
                if (0.0..1.1).contains(&age) {
                    // the floor has cracked (not where the hole is)
                    let a = 1.0 - ss(0.8, 1.1, age);
                    let hole = o.at.last().map_or([99.0; 2], |q| q.1);
                    for i in 0..7 {
                        let w = TAU * (i as f64 + 0.5 * rnd(31, i)) / 7.0;
                        let long = 0.75 + 0.6 * rnd(32, i);
                        let end = [at[0] + dmath::cos(w) * long, at[1] + dmath::sin(w) * long];
                        if dmath::hypot(end[0] - hole[0], end[1] - hole[1]) < o.r + 0.2 {
                            continue;
                        }
                        let q = |u: f64, off: f64| {
                            let g = w + off;
                            px(
                                s.cam(),
                                [at[0] + dmath::cos(g) * long * u, at[1] + dmath::sin(g) * long * u],
                                0.0,
                            )
                        };
                        let bend = 0.3 * (rnd(33, i) - 0.5);
                        line(&mut arr, q(0.35, 0.0), q(0.7, bend), 2.6, INK, a);
                        line(&mut arr, q(0.7, bend), q(1.0, -0.4 * bend), 1.5, INK, a);
                    }
                }
            }
        } else if let Some((t1, at)) = o.thud {
            let u = (t - t1) / 0.2;
            if (0.0..1.0).contains(&u) {
                star(&mut arr, px(s.cam(), at, 0.3), 24.0, 58.0, 11, u, 55, [255.0; 3]);
            }
        }
        write_back(&arr, fr);
    }

    /// It looks down.
    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, _drawn: &[DrawnBall]) {
        let Some(o) = self.now(s.t) else { return };
        let Some((t1, at, _)) = o.oh else { return };
        let age = (s.t - t1) / self.beat;
        let end = o.falls.first().map_or(1.0, |f| (f.0 - t1) / self.beat).max(0.4);
        if !(0.0..end + 0.25).contains(&age) {
            return;
        }
        let c = px(s.cam(), at, R);
        let spot = beside(c, 48.0);
        let half = 0.55 * end;
        if age < half {
            word(arr, "?", spot, 4, pop(age / 0.25), ASKS, 1.0);
        } else {
            let u = age - half;
            let k = pop(u / 0.2) * (1.0 - ss(end + 0.1, end + 0.25, age));
            word(arr, "!", spot, 4, k, SHOUTS, 1.0);
        }
    }

    fn hides_hp(&self, t: f64, own: bool) -> bool {
        self.now(t)
            .is_some_and(|o| o.own() == own && o.falls.iter().any(|f| t >= f.0 + 0.15 && t < f.1 + self.beat))
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "tbb_thud" => Some(4.5),
            _ => None,
        }
    }
}
