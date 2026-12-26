//! RED CARPET, its standard attack: the roll that drops, is kicked off and bowls the enemy over; the carpets that lie; the one that is
//! pulled in with the enemy on it; the sleeve the enemy is rolled up in; and the three gloves: ta, ta, TAAA.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_core::py::wrap_pi;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Glove, Hands, Pose, Scene, Solids, way, world};
use super::gear;
use super::kit::{P2, W2, dirv, dist, dust_ring, lerp, lerp2, oval, px, rnd, ss, star};
use super::mesh::{Mesh, add, mul};
use super::solid;
use super::stamp::Stamp;
use super::tints::*;
use super::weave::{Strip, tongue};

/// Half the width of a carpet, and how thick its roll is (the engine's `HALF` and `THICK`).
pub(super) const HALF: f64 = 0.62;
pub(super) const THICK: f64 = 0.42;
/// Seconds the roll takes to fall in front of it.
const FALLS: f64 = 0.2;
/// The gloves: how big, how far to the side of its way each comes out.
pub(super) const SIZE: [f64; 3] = [0.25, 0.25, 0.4];
const ASIDE: [f64; 3] = [-0.98, 0.98, 0.0];
/// Seconds a glove takes out, stays, and takes home (the two small ones, the big one).
const OUT: f64 = 0.1;
const STAYS: [f64; 2] = [0.05, 0.1];
const HOME: [f64; 2] = [0.17, 0.3];
/// Seconds a carpet takes to wind itself up when it is taken away, and to be wound round somebody.
const WINDS: f64 = 0.45;
const WRAPS: f64 = 0.22;
/// Half the width of the hand towel.
const TOWEL: f64 = 0.3;

/// A blow of one of the gloves.
#[derive(Clone, Copy, Debug)]
struct Blow {
    t: f64,
    which: usize,
    /// Where the enemy was, and which way it went.
    at: W2,
    u: W2,
    hit: bool,
}

/// A carpet, from the thump to the end of it.
#[derive(Clone, Debug, Default)]
struct Rug {
    id: i64,
    towel: bool,
    t_drop: f64,
    drop: (W2, W2),
    t_aim: Option<f64>,
    from: (W2, W2),
    t_kick: Option<f64>,
    /// Where its roll was: when, where, which way it went.
    path: Vec<(f64, W2, W2)>,
    /// When it has found the enemy, and whether that was on its way back; when it met the ropes.
    bowl: Option<(f64, bool)>,
    rope: Option<f64>,
    t_laid: Option<f64>,
    /// When and how it went.
    gone: Option<(f64, i64)>,
    /// The way it went, for the floor (and the way back, if it was only unrolled then).
    line: Strip,
    /// How far along its line it was found by whoever is rolled up in it.
    wraps: Option<f64>,
}

/// An old carpet is pulled in.
#[derive(Clone, Copy, Debug)]
struct Pull {
    id: i64,
    t0: f64,
    at: W2,
    t1: f64,
    t2: f64,
    /// From where to where the enemy rides.
    foe: Option<(W2, W2)>,
    hit: bool,
}

/// The enemy is rolled up.
#[derive(Clone, Copy, Debug)]
struct Wrap {
    t0: f64,
    t1: f64,
    at: W2,
    /// When it was kicked open, and which way.
    open: Option<(f64, W2)>,
}

/// The standard attack.
#[derive(Clone, Debug, Default)]
pub(super) struct Rugs {
    rugs: Vec<Rug>,
    blows: Vec<Blow>,
    pulls: Vec<Pull>,
    wraps: Vec<Wrap>,
    /// Bows: when, until when, how deep.
    bows: Vec<(f64, f64, f64)>,
    flights: Vec<(f64, f64, W2)>,
    slams: Vec<(f64, W2)>,
    logs: Vec<(f64, f64)>,
    offs: Vec<f64>,
    holds: Vec<f64>,
    /// The groups of blows: when the gloves are out.
    rounds: Vec<(f64, f64)>,
    beat: f64,
}

/// The last of `all` that began before `t`, and how long ago.
pub(super) fn last<T: Copy>(all: &[T], when: impl Fn(&T) -> f64, t: f64) -> Option<(T, f64)> {
    let i = all.partition_point(|b| when(b) <= t + 1e-9);
    i.checked_sub(1).map(|i| (all[i], t - when(&all[i])))
}

/// How far a glove is out that lands at `t0`: 0 at home, 1 on its target.
pub(super) fn reach(t: f64, t0: f64, big: bool) -> f64 {
    let b = usize::from(big);
    if t < t0 {
        let u = ((t - t0 + OUT) / OUT).clamp(0.0, 1.0);
        u * u
    } else {
        1.0 - ss(t0 + STAYS[b], t0 + STAYS[b] + HOME[b], t)
    }
}

/// Glove `i` of the herald: `out` of its ball by so much (0 to 1), `ext` of the way to whoever stands at `to` (ring frame, `z` high);
/// the big one swings back over its head by `back` before it strikes.
#[allow(clippy::too_many_arguments)]
pub(super) fn glove(me: W2, me_z: f64, i: usize, to: W2, z: f64, out: f64, ext: f64, back: f64) -> Glove {
    let gap = [to[0] - me[0], to[1] - me[1]];
    let d0 = dist((0.0, 0.0), (gap[0], gap[1])).max(1e-6);
    let d = [gap[0] / d0, gap[1] / d0];
    let n = [-d[1], d[0]];
    let side = ASIDE[i];
    let at = |a: f64, b: f64, h: f64| world([me[0] + d[0] * a + n[0] * b, me[1] + d[1] * a + n[1] * b], h + me_z);
    let size = SIZE[i] * (0.35 + 0.65 * out);
    let root = at(0.3, 0.45 * side, if i == 2 { 1.1 } else { 0.68 });
    // the small ones on either side of it, the big one over its head: there is room for the enemy in between
    let rest = if i == 2 {
        super::mesh::lerp(at(0.22, 0.0, 1.95), at(-0.5, 0.0, 2.15), back)
    } else {
        at(0.42, side, 0.74)
    };
    let home = super::mesh::lerp(root, rest, out);
    let there = {
        let q = [
            to[0] - d[0] * (R + 0.55 * SIZE[i]) + n[0] * 0.24 * side,
            to[1] - d[1] * (R + 0.55 * SIZE[i]) + n[1] * 0.24 * side,
        ];
        world(q, 0.74 + z)
    };
    Glove {
        at: super::mesh::lerp(home, there, ext),
        root,
        r: size * (1.0 + 0.12 * back),
        holds: None,
    }
}

impl Rug {
    fn half(&self) -> f64 {
        if self.towel { TOWEL } else { HALF }
    }

    /// Its roll at `t`: where, which way it goes, how high it is, how thick, how far it has rolled.
    fn roll(&self, t: f64) -> Option<(W2, W2, f64, f64, f64)> {
        let thick = if self.towel { 0.2 } else { THICK };
        if t < self.t_drop - FALLS {
            return None;
        }
        let end = self.t_kick.unwrap_or(f64::MAX);
        if t < end {
            if let Some((g, _)) = self.gone
                && t > g + 0.14
            {
                return None;
            }
            // it falls, bounces once, and turns to where it will go
            let u = (t - self.t_drop + FALLS) / FALLS;
            let h = if u < 1.0 {
                2.6 * (1.0 - u * u)
            } else {
                let a = t - self.t_drop;
                0.16 * dmath::exp(-9.0 * a) * dmath::sin(20.0 * a).abs()
            };
            let t1 = self.t_aim.unwrap_or(self.t_drop + 0.25);
            let v = ss(self.t_drop, t1, t);
            let (a, b) = (self.drop, if self.t_aim.is_some() { self.from } else { self.drop });
            let (p, q) = (dmath::atan2(a.1[1], a.1[0]), dmath::atan2(b.1[1], b.1[0]));
            return Some((lerp2(a.0, b.0, v), dirv(p + wrap_pi(q - p) * v), h, thick, 0.0));
        }
        let i = self.path.partition_point(|p| p.0 <= t + 1e-9);
        let a = i
            .checked_sub(1)
            .map_or((end, self.from.0, self.from.1), |i| self.path[i]);
        let last = self.path.last().map_or(end, |p| p.0);
        if t > last + 0.02 || self.gone.is_some_and(|g| t > g.0) {
            return None;
        }
        let at = match self.path.get(i) {
            Some(b) if b.0 - a.0 < 0.1 => lerp2(a.1, b.1, ((t - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0)),
            _ => a.1,
        };
        // it gets thinner as it runs out under the enemy
        let left = match self.bowl {
            Some((b, _)) if t > b => 1.0 - 0.82 * ss(b, last, t),
            _ => 1.0,
        };
        let r = thick * left;
        // how far it has come
        let mut far = 0.0;
        let mut p = self.from.0;
        for q in &self.path[..i] {
            far += dist((p[0], p[1]), (q.1[0], q.1[1]));
            p = q.1;
        }
        Some((at, a.2, 0.0, r, far / thick))
    }

    /// What of it lies on the floor at `t`.
    fn lies(&self, t: f64) -> Option<Strip> {
        let kick = self.t_kick?;
        if t < kick {
            return None;
        }
        let whole = self.line.len();
        let mut s = match self.t_laid {
            Some(l) if t >= l => self.line.cut(0.0, whole),
            _ => {
                let (at, ..) = self.roll(t)?;
                if self.bowl.is_some_and(|b| b.1) && self.rope.is_some_and(|r| t < r) {
                    // (it finds the enemy on its way back only: what it lays before that it winds up again)
                    Strip::new([self.from.0, at], self.half())
                } else {
                    let far = self.along(at);
                    self.line.cut(0.0, far)
                }
            }
        };
        if let Some((g, how)) = self.gone
            && t >= g
        {
            let l = s.len();
            match how {
                0 => {
                    let u = (t - g) / WINDS;
                    if u >= 1.0 {
                        return None;
                    }
                    s = s.cut(l * u * u, l);
                    s.fringe.0 = false;
                }
                2 => {
                    let u = (t - g) / WRAPS;
                    if u >= 1.0 {
                        return None;
                    }
                    let m = self.wraps.unwrap_or(l);
                    s = s.cut(m * u, l - (l - m) * u);
                }
                _ => return None,
            }
        }
        (s.len() > 0.05).then_some(s)
    }

    /// How far along its line `q` is.
    fn along(&self, q: W2) -> f64 {
        let n = 60;
        let l = self.line.len();
        (0..=n)
            .map(|i| l * f64::from(i) / f64::from(n))
            .map(|s| {
                let p = self.line.at(s).0;
                (dist((p[0], p[1]), (q[0], q[1])), s)
            })
            .fold((f64::MAX, 0.0), |a, b| if b.0 < a.0 { b } else { a })
            .1
    }
}

impl Rugs {
    /// How deep it bows at `t` (0 to 1).
    pub(super) fn bow(&self, t: f64) -> f64 {
        self.bows
            .iter()
            .filter(|b| t > b.0 && t < b.1 + 0.3)
            .map(|&(a, b, k)| k * ss(a, a + 0.16, t) * (1.0 - ss(b - 0.05, b + 0.22, t)))
            .fold(0.0, f64::max)
    }

    /// Whether a carpet or a sleeve of its has just been where `t` is.
    fn wrapped(&self, t: f64) -> Option<(&Wrap, f64)> {
        self.wraps
            .iter()
            .rev()
            .find(|w| t >= w.t0)
            .map(|w| (w, t - w.t0))
            .filter(|(w, _)| t < w.open.map_or(w.t1, |o| o.0))
    }

    /// The gloves while they box.
    fn boxes(&self, s: &Scene<'_>) -> Option<Hands> {
        let t = s.t;
        let &(a, b) = self.rounds.iter().find(|r| t > r.0 && t < r.1)?;
        let out = ss(a, a + 0.18, t) * (1.0 - ss(b - 0.2, b, t));
        let mut gloves = Vec::new();
        for i in 0..3 {
            let mine = self
                .blows
                .iter()
                .filter(|q| q.which == i && q.t > a - 0.1 && q.t < b + 0.1);
            let near = mine
                .clone()
                .min_by(|p, q| (p.t - t).abs().total_cmp(&(q.t - t).abs()))
                .copied();
            // the big one goes back before it strikes, as long as it has to
            let next = mine.clone().find(|q| q.t > t).copied();
            let mut back = 0.0;
            if i == 2
                && let Some(n) = next
            {
                let was = self
                    .blows
                    .iter()
                    .filter(|q| q.t < n.t - 1e-6 && q.t > a - 0.1)
                    .map(|q| q.t + 0.04)
                    .fold(f64::MIN, f64::max)
                    .max(n.t - 1.4);
                back = ss(was, (was + 0.2).min(n.t - OUT - 0.02), t) * (1.0 - ss(n.t - OUT, n.t - 0.3 * OUT, t));
                if self.holds.iter().any(|h| *h <= t && n.t - h < 1.6) {
                    // (it trembles: it is waiting)
                    back += 0.05 * dmath::sin(46.0 * t);
                }
            }
            let ext = near.map_or(0.0, |q| reach(t, q.t, i == 2));
            let to = match near {
                Some(q) if ext > 0.0 => {
                    if q.hit {
                        q.at
                    } else {
                        let l = if i == 2 { 2.7 } else { 2.2 };
                        [s.me[0] + q.u[0] * l, s.me[1] + q.u[1] * l]
                    }
                }
                _ => {
                    let d = dirv(s.pose.th);
                    [s.me[0] + 2.0 * d[0], s.me[1] + 2.0 * d[1]]
                }
            };
            let z = if ext > 0.0 { 0.0 } else { s.foe_z };
            gloves.push(glove(s.me, s.me_z, i, to, z, out, ext, back));
        }
        Some(Hands { gloves, away: out })
    }

    /// The glove that kicks the roll off.
    fn kicks(&self, s: &Scene<'_>) -> Option<Hands> {
        let t = s.t;
        let r = self
            .rugs
            .iter()
            .find(|r| r.t_kick.is_some_and(|k| t > k - 0.34 && t < k + 0.3))?;
        let k = r.t_kick?;
        let out = ss(k - 0.34, k - 0.16, t) * (1.0 - ss(k + 0.14, k + 0.3, t));
        let ext = reach(t, k, false);
        let (at, u) = r.from;
        let to = [at[0] + 0.25 * u[0], at[1] + 0.25 * u[1]];
        let mut g = glove(s.me, s.me_z, 1, to, -0.36, out, 0.0, 0.0);
        let there = world([at[0] - 0.4 * u[0], at[1] - 0.4 * u[1]], 0.42);
        // (it draws back first)
        let d = way(u);
        let wind = ss(k - 0.3, k - 0.12, t) * (1.0 - ss(k - OUT, k, t));
        g.at = add(super::mesh::lerp(g.at, there, ext), mul(d, -0.55 * wind));
        g.r *= 1.15;
        Some(Hands {
            gloves: vec![g],
            away: 0.55 * out,
        })
    }

    /// The gloves on the end of a carpet.
    fn pulls(&self, s: &Scene<'_>) -> Option<Hands> {
        let t = s.t;
        let q = self.pulls.iter().rev().find(|q| t >= q.t0 - 0.05 && t < q.t2 + 0.15)?;
        let out = ss(q.t0 - 0.05, q.t0 + 0.15, t) * (1.0 - ss(q.t2 - 0.06, q.t2 + 0.15, t));
        let gap = [q.at[0] - s.me[0], q.at[1] - s.me[1]];
        let l = dist((0.0, 0.0), (gap[0], gap[1])).max(1e-6);
        let d = if l > 0.2 {
            [gap[0] / l, gap[1] / l]
        } else {
            dirv(s.pose.th)
        };
        let n = [-d[1], d[0]];
        // (taut, it leans back before the yank)
        let taut = ss(q.t0 + 0.2, q.t1, t);
        let pulled = ss(q.t1, q.t1 + 0.16, t);
        let gloves = [-0.34, 0.34]
            .into_iter()
            .enumerate()
            .map(|(i, side)| {
                let hold = world(
                    [
                        q.at[0] + n[0] * side - 0.12 * taut * d[0],
                        q.at[1] + n[1] * side - 0.12 * taut * d[1],
                    ],
                    0.14 + 0.1 * taut,
                );
                let back = world(
                    [s.me[0] - 0.62 * d[0] + n[0] * side, s.me[1] - 0.62 * d[1] + n[1] * side],
                    1.15 + s.me_z,
                );
                let root = world(
                    [s.me[0] + 0.3 * d[0] + n[0] * side, s.me[1] + 0.3 * d[1] + n[1] * side],
                    0.7 + s.me_z,
                );
                Glove {
                    at: super::mesh::lerp(root, super::mesh::lerp(hold, back, pulled), out),
                    root,
                    r: SIZE[i] * (0.4 + 0.6 * out),
                    holds: Some(way(n)),
                }
            })
            .collect();
        Some(Hands { gloves, away: out })
    }

    /// How high the carpet that is pulled stands at `t`: its far end, and the wave in it.
    fn wave(&self, q: &Pull, t: f64, s: f64, l: f64) -> f64 {
        let u = (t - q.t1) / (q.t2 - q.t1).max(1e-6);
        if u <= 0.0 {
            // taut: its end is lifted
            let k = ss(q.t0 + 0.1, q.t1, t);
            return 0.16 * k * (1.0 - ss(0.0, 0.7, s)) + 0.03;
        }
        // a wave that runs from the hand to the far end, and small folds where it is gathered
        let at = l * (0.1 + 1.25 * u);
        let x = (s - at) / 0.42;
        let wave = 0.62 * (1.0 - 0.5 * u) * dmath::exp(-x * x);
        let folds = 0.2 * u * (1.0 - ss(0.0, 1.0, s)) * dmath::sin(9.0 * s).abs();
        wave + folds + 0.03
    }
}

/// Seconds the pieces of a blow stay in the air.
const RINGS: f64 = 0.22;

impl Act for Rugs {
    fn read(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        let find = |all: &mut Vec<Rug>, id: i64| all.iter().rposition(|r| r.id == id);
        match e.kind.as_str() {
            "tp_drop" => {
                self.bows.push((e.t + 0.02, e.f(8) - 0.16, 0.55));
                self.rugs.push(Rug {
                    id: e.i(3),
                    t_drop: e.t,
                    drop: (at(4), at(6)),
                    from: (at(4), at(6)),
                    towel: e.i(9) == 1,
                    ..Rug::default()
                });
            }
            "tp_aim" | "tp_kick" => {
                if let Some(i) = find(&mut self.rugs, e.i(3)) {
                    let r = &mut self.rugs[i];
                    r.from = (at(4), at(6));
                    if e.kind == "tp_aim" {
                        r.t_aim = Some(e.t);
                    } else {
                        r.t_kick = Some(e.t);
                    }
                }
            }
            "tp_at" => {
                if let Some(i) = find(&mut self.rugs, e.i(3)) {
                    self.rugs[i].path.push((e.t, at(4), at(6)));
                }
            }
            "tp_bowl" => {
                if let Some(i) = find(&mut self.rugs, e.i(3)) {
                    self.rugs[i].bowl = Some((e.t, e.i(8) == 1));
                }
            }
            "tp_rope" => {
                if let Some(i) = find(&mut self.rugs, e.i(3)) {
                    self.rugs[i].rope = Some(e.t);
                }
            }
            "tp_laid" => {
                if let Some(i) = find(&mut self.rugs, e.i(3)) {
                    self.rugs[i].t_laid = Some(e.t);
                }
            }
            "tp_gone" => {
                if let Some(i) = find(&mut self.rugs, e.i(3))
                    && self.rugs[i].gone.is_none()
                {
                    self.rugs[i].gone = Some((e.t, e.i(4)));
                }
            }
            "tp_log" => self.logs.push((e.f(4), e.f(5))),
            "tp_grip" => self.pulls.push(Pull {
                id: e.i(3),
                t0: e.t,
                at: at(4),
                t1: e.f(6),
                t2: e.f(6) + 0.3,
                foe: None,
                hit: false,
            }),
            "tp_yank" => {
                if let Some(q) = self.pulls.last_mut() {
                    q.at = at(4);
                    q.foe = Some((at(6), at(8)));
                    q.t1 = e.f(10);
                    q.t2 = e.f(11);
                    q.hit = e.i(12) == 1;
                }
            }
            "tp_ta" => self.blows.push(Blow {
                t: e.t,
                which: e.i(3).clamp(0, 2) as usize,
                at: at(4),
                u: at(6),
                hit: e.i(8) == 1,
            }),
            "tp_wrap" => {
                self.wraps.push(Wrap {
                    t0: e.t,
                    t1: e.f(6),
                    at: at(4),
                    open: None,
                });
                self.blows.push(Blow {
                    t: e.t,
                    which: 2,
                    at: at(4),
                    u: [1.0, 0.0],
                    hit: true,
                });
            }
            "tp_whap" => self.blows.push(Blow {
                t: e.t,
                which: (e.i(3) - 1).clamp(0, 1) as usize,
                at: at(4),
                u: [1.0, 0.0],
                hit: true,
            }),
            "tp_open" => {
                if let Some(w) = self.wraps.last_mut() {
                    w.open = Some((e.t, at(5)));
                }
                self.blows.push(Blow {
                    t: e.t,
                    which: 2,
                    at: at(3),
                    u: at(5),
                    hit: true,
                });
            }
            "tp_fly" => self.flights.push((e.t, e.f(7), at(5))),
            "tp_slam" => self.slams.push((e.t, at(3))),
            "tp_bow" => self.bows.push((e.f(3) + 0.12, e.f(4), 1.0)),
            "tp_off" => self.offs.push(e.t),
            "tp_hold" => self.holds.push(e.t),
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        self.beat = p.show.grid.beat;
        let wraps = self.wraps.clone();
        for r in &mut self.rugs {
            // its line: the way its roll went, a point every quarter of a unit
            let back = r.bowl.is_some_and(|b| b.1);
            let from = if back { r.rope.unwrap_or(0.0) } else { 0.0 };
            let until = match (r.bowl, r.rope) {
                (Some((_, true)), _) | (_, None) => f64::MAX,
                (_, Some(t)) => t,
            };
            let mut line: Vec<W2> = if back { Vec::new() } else { vec![r.from.0] };
            let way: Vec<W2> = r
                .path
                .iter()
                .filter(|q| q.0 >= from - 1e-6 && q.0 <= until + 1e-6)
                .map(|q| q.1)
                .collect();
            for (i, q) in way.iter().enumerate() {
                let far = line.last().is_none_or(|l| dist((l[0], l[1]), (q[0], q[1])) > 0.25);
                if far || i + 1 == way.len() {
                    line.push(*q);
                }
            }
            r.line = Strip::new(line, r.half());
            if let Some((g, 2)) = r.gone
                && let Some(w) = wraps.iter().find(|w| (w.t0 - g).abs() < 0.05)
            {
                r.wraps = Some(r.along(w.at));
            }
        }
        // the gloves stay out as long as the next blow is near
        self.blows.sort_by(|a, b| a.t.total_cmp(&b.t));
        let far = 2.6 * self.beat;
        for b in &self.blows {
            let (t0, t1) = (b.t - 0.36, b.t + if b.which == 2 { 0.44 } else { 0.32 });
            match self.rounds.last_mut() {
                Some(r) if t0 < r.1 + far - 0.3 => r.1 = r.1.max(t1),
                _ => self.rounds.push((t0, t1)),
            }
        }
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, q: &Pose) -> Option<Ball> {
        if own {
            let mut b = Ball::up(q.me_z);
            let bow = self.bow(t);
            b = b.squash(1.0 + 0.1 * bow, 1.0 - 0.17 * bow);
            // it leans into its blows
            let hits: f64 = self
                .blows
                .iter()
                .filter(|h| (h.t - t).abs() < 0.5)
                .map(|h| reach(t, h.t, h.which == 2) * if h.which == 2 { 0.12 } else { 0.06 })
                .fold(0.0, f64::max);
            b = b.squash(1.0 + hits, 1.0 - hits);
            if q.mode == 0 || q.mode == 4 && bow < 0.02 {
                // a stately walk: up and down with every beat
                let w = dmath::sin(PI * t / self.beat.max(1e-6)).abs();
                b.lift += 0.07 * w;
            }
            for l in self.logs.iter().filter(|l| t > l.0 - 0.1 && t < l.1 + 0.2) {
                // up on its own roll, and it runs
                let on = ss(l.0 - 0.1, l.0 + 0.06, t) * (1.0 - ss(l.1, l.1 + 0.18, t));
                b.lift += on * (2.0 * THICK + 0.1 * dmath::sin(TAU * 2.0 * t / self.beat.max(1e-6)).abs());
                b.turn = 0.25 * on * dmath::sin(TAU * 2.0 * t / self.beat.max(1e-6));
            }
            let side = if dmath::cos(q.th) - dmath::sin(q.th) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            b.turn += 0.75 * bow * side;
            b.near = if b.lift > 0.1 { 0.6 } else { 0.0 };
            return Some(b);
        }
        let mut b = Ball::up(q.foe_z);
        // the roll goes through under its feet
        let bowl = self.rugs.iter().filter_map(|r| r.bowl).map(|b| b.0);
        if let Some(age) = bowl
            .map(|t0| t - t0)
            .filter(|a| (0.0..0.6).contains(a))
            .reduce(f64::min)
        {
            let u = (age / 0.36).min(1.0);
            b.lift += 0.62 * 4.0 * u * (1.0 - u);
            b.turn = -0.9 * dmath::sin(PI * u);
            let w = dmath::exp(-7.0 * (age - 0.36).max(0.0)) * dmath::cos(TAU * 4.0 * age);
            if age > 0.36 {
                b = b.squash(1.0 + 0.14 * w, 1.0 - 0.14 * w);
            }
        }
        if let Some((h, age)) = last(&self.blows, |h| h.t, t).filter(|(h, a)| h.hit && *a < 0.4) {
            let k = if h.which == 2 { 0.26 } else { 0.15 };
            let w = k * dmath::exp(-9.0 * age) * dmath::cos(TAU * 4.5 * age);
            b = b.squash(1.0 - w, 1.0 + 0.8 * w);
        }
        if q.does == 2
            && let Some(((_, _, u), age)) = last(&self.flights, |f| f.0, t)
        {
            let way = if u[0] - u[1] > 0.0 { 1.0 } else { -1.0 };
            let k = 1.0 - ss(0.0, 0.5, age);
            b = b.squash(1.0 + 0.18 * k, 1.0 - 0.12 * k);
            b.turn += way * 8.0 * age;
        }
        if q.does == 3 {
            // it rides, and has no foot on the ground
            b.lift += 0.16;
            b.turn += 0.35 * dmath::sin(26.0 * t);
        }
        if let Some((_, age)) = last(&self.slams, |s| s.0, t).filter(|(_, a)| *a < 0.45) {
            let w = dmath::exp(-9.0 * age) * dmath::cos(TAU * 4.5 * age);
            b = b.squash(1.0 - 0.26 * w, 1.0 + 0.2 * w);
        }
        if let Some((w, age)) = self.wrapped(t) {
            // only its head looks out; every blow shakes it
            let hit = last(&self.blows, |h| h.t, t).filter(|(h, _)| h.t > w.t0 + 0.1);
            let shake = hit.map_or(0.0, |(_, a)| dmath::exp(-7.0 * a) * dmath::sin(34.0 * a));
            b = b.squash(1.0 + 0.1 * shake, 1.0 - 0.1 * shake);
            b.lift += 0.12 * ss(0.0, 0.2, age);
            b.turn += TAU * 1.5 * (1.0 - ss(0.0, 0.3, age)) + 0.3 * shake;
        }
        b.near = if b.lift > 0.02 { 0.6 } else { 0.0 };
        (b != Ball::up(0.0)).then_some(b)
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        self.pulls(s).or_else(|| self.boxes(s)).or_else(|| self.kicks(s))
    }

    fn paint(&self, _p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        for r in &self.rugs {
            if let Some(s) = r.lies(t) {
                // (one that is being pulled is not flat: it is a solid)
                if !self.pulls.iter().any(|q| q.id == r.id && t >= q.t0 && t < q.t2) {
                    s.paint(col, ic, c);
                }
            }
            if t >= r.t_drop && r.t_kick.is_none_or(|k| t < k) && r.gone.is_none_or(|g| t < g.0) {
                let to = r.t_kick.unwrap_or(r.t_drop + 0.5);
                if let Some((at, u, ..)) = r.roll(t) {
                    let k = ss(r.t_drop, r.t_drop + 0.1, t);
                    let l = 2.4 * ss(r.t_drop, to, t);
                    tongue(at, u, 0.8 * r.half(), l, k, t, col, ic, c);
                }
            }
        }
    }

    fn under(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.t);
        for r in &self.rugs {
            // the thump of a heavy thing
            let age = t - r.t_drop;
            if (0.0..0.5).contains(&age) && !r.towel {
                let (at, ..) = (r.drop.0, 0);
                dust_ring(arr, cam, at, age, 0.45, 12, 1.0, 11 + r.id as u64);
            }
            if let Some(age) = r.rope.map(|k| t - k).filter(|a| (0.0..0.4).contains(a)) {
                let q = r.path.iter().rfind(|q| q.0 <= t - age + 0.01).map_or(r.from.0, |q| q.1);
                dust_ring(arr, cam, q, age, 0.4, 7, 0.7, 31 + r.id as u64);
            }
            if let Some((g, how)) = r.gone
                && how != 2
            {
                let t0 = if how == 0 { g + WINDS } else { g + 0.3 };
                let age = t - t0;
                if (0.0..0.4).contains(&age) && r.line.len() > 0.1 {
                    let end = r.line.at(if how == 0 { r.line.len() } else { 0.0 }).0;
                    dust_ring(arr, cam, end, age, 0.35, 6, 0.6, 41 + r.id as u64);
                }
            }
        }
        for w in &self.wraps {
            if let Some((o, _)) = w.open {
                let age = t - o;
                if (0.0..0.55).contains(&age) {
                    dust_ring(arr, cam, w.at, age, 0.5, 14, 1.3, 61);
                }
            }
        }
        if let Some(((_, at), age)) = last(&self.slams, |s| s.0, t).filter(|(_, a)| *a < 0.45) {
            dust_ring(arr, cam, at, age, 0.45, 9, 0.9, 77);
        }
    }

    fn solids(&self, s: &Scene<'_>, out: &mut Solids<'_>) {
        let t = s.t;
        for r in &self.rugs {
            if let Some((at, u, h, thick, far)) = r.roll(t) {
                let mut m = Mesh::new();
                let n = [-u[1], u[0]];
                solid::roll(&mut m, world(at, thick + h), way(n), thick, r.half(), -far);
                out.put(&m);
            }
            // one that is taken away winds itself up
            if let Some((g, 0)) = r.gone
                && r.t_laid.is_some()
            {
                let u = (t - g) / WINDS;
                if (0.0..1.0).contains(&u) {
                    let l = r.line.len();
                    let (at, d) = r.line.at(l * u * u);
                    let mut m = Mesh::new();
                    let thick = 0.08 + 0.26 * u;
                    solid::roll(
                        &mut m,
                        world(at, thick),
                        way([-d[1], d[0]]),
                        thick,
                        r.half(),
                        -l * u * u / 0.3,
                    );
                    out.put(&m);
                }
            }
        }
        for l in self.logs.iter().filter(|l| t >= l.0 && t < l.1 + 0.12) {
            // it runs on its own roll
            let k = 1.0 - ss(l.1, l.1 + 0.12, t);
            let d = dirv(s.pose.th);
            let mut m = Mesh::new();
            solid::roll(
                &mut m,
                world(s.me, THICK * k),
                way([-d[1], d[0]]),
                THICK * k,
                HALF,
                11.0 * t,
            );
            out.put(&m);
        }
        for q in self.pulls.iter().filter(|q| t >= q.t0 && t < q.t2) {
            let u = ((t - q.t1) / (q.t2 - q.t1).max(1e-6)).clamp(0.0, 1.0);
            // from the hand to the far end; it comes in from there
            let line = match self.rugs.iter().rfind(|r| r.id == q.id) {
                Some(r) => {
                    let l = r.line.len();
                    let (a, b) = (r.line.at(0.0).0, r.line.at(l).0);
                    let near = |p: W2| dist((p[0], p[1]), (q.at[0], q.at[1]));
                    if near(a) <= near(b) {
                        (r.line.clone(), false)
                    } else {
                        (r.line.clone(), true)
                    }
                }
                None => {
                    // the red floor itself, from the hand to a little beyond the enemy
                    let to = q.foe.map_or(s.foe, |f| f.0);
                    let d = [to[0] - q.at[0], to[1] - q.at[1]];
                    let l = dist((0.0, 0.0), (d[0], d[1])).max(1e-6);
                    let e = [q.at[0] + d[0] / l * (l + 0.8), q.at[1] + d[1] / l * (l + 0.8)];
                    (Strip::new([q.at, e], HALF), false)
                }
            };
            let (strip, flip) = line;
            let l = strip.len();
            if l < 0.2 {
                continue;
            }
            let whole = q.id < 0;
            let in_ = if whole { 0.0 } else { u * u * 0.9 };
            let hand = {
                // its end is in the gloves
                let gap = [s.me[0] - q.at[0], s.me[1] - q.at[1]];
                let k = ss(q.t1, q.t1 + 0.16, t) * if whole { 0.0 } else { 0.8 };
                [gap[0] * k, gap[1] * k]
            };
            let mut m = Mesh::new();
            solid::runner(&mut m, 0.0, l * (1.0 - in_), in_ * l, 0.17, |a, v| {
                // `a` from the hand; the carpet under it has come `in_ * l` nearer
                let from = a + in_ * l * (a / (l * (1.0 - in_)).max(0.1)).min(1.0);
                let pos = if flip { l - from } else { from };
                let (p, d) = strip.at(pos);
                let n = [-d[1], d[0]];
                let near = 1.0 - ss(0.0, 1.4, a);
                let back = in_ * l * (a / (l * (1.0 - in_)).max(0.1)).min(1.0);
                let dir = if flip { 1.0 } else { -1.0 };
                let c = [
                    p[0] + d[0] * dir * back + n[0] * v * strip.half + hand[0] * near,
                    p[1] + d[1] * dir * back + n[1] * v * strip.half + hand[1] * near,
                ];
                let end = if a < 0.35 {
                    0.9 * ss(q.t1, q.t1 + 0.16, t) * (1.0 - a / 0.35)
                } else {
                    0.0
                };
                world(c, self.wave(q, t, a, l) + if whole { 0.0 } else { end })
            });
            out.put(&m);
        }
        if let Some((w, age)) = self.wrapped(t) {
            let tall = 1.08 * ss(0.02, WRAPS, age);
            if tall > 0.05 {
                let hit = last(&self.blows, |h| h.t, t).filter(|(h, _)| h.t > w.t0 + 0.1);
                let shake = hit.map_or(0.0, |(_, a)| dmath::exp(-7.0 * a) * dmath::sin(34.0 * a));
                let from = [w.at[0] - s.me[0], w.at[1] - s.me[1]];
                let lean = mul(way(from), 0.12 * shake);
                let mut m = Mesh::new();
                let turn = -9.0 * (1.0 - ss(0.0, 0.32, age)) + 0.7;
                solid::sleeve(&mut m, world(w.at, 0.0), 0.8 + 0.05 * shake, tall, turn, lean);
                out.put(&m);
            }
        }
    }

    fn over(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.t);
        for (r, b) in self.rugs.iter().filter_map(|r| r.bowl.map(|b| (r, b.0))) {
            let age = t - b;
            if (0.0..0.2).contains(&age) {
                let q = r.path.iter().rfind(|q| q.0 <= b + 0.01).map_or(r.from.0, |q| q.1);
                burst(arr, px(cam, q, 0.5), 7.0, 30.0, 8, age / 0.2, 5 + r.id as u64, WHITE);
            }
        }
        for h in self.blows.iter().filter(|h| h.hit && t >= h.t && t < h.t + 0.9) {
            let age = t - h.t;
            let me = s.was(s.k, h.t);
            let gap = [me[0] - h.at[0], me[1] - h.at[1]];
            let l = dist((0.0, 0.0), (gap[0], gap[1])).max(1e-6);
            let c = [h.at[0] + gap[0] / l * 0.72, h.at[1] + gap[1] / l * 0.72];
            let c = px(cam, c, 0.78);
            let big = h.which == 2;
            if age < RINGS {
                let u = age / RINGS;
                let seed = (h.t * 40.0) as u64;
                let (r0, r1) = if big { (10.0, 50.0) } else { (5.0, 25.0) };
                burst(arr, c, r0, r1, if big { 10 } else { 7 }, u, seed, WHITE);
                if big {
                    burst(arr, c, 6.0, 32.0, 8, u, seed + 3, GOLD);
                }
                if age < 0.06 {
                    let r = if big { 15.0 } else { 8.0 };
                    oval(arr, c, r, 0.9 * r, WHITE, 1.0);
                }
            }
            // each blow is a note: it flies off
            notes(
                arr,
                c,
                age,
                if big { 3 } else { 1 },
                if big { 1.35 } else { 1.0 },
                (h.t * 100.0) as u64,
            );
        }
        // dust out of the carpet that is beaten
        for w in &self.wraps {
            for h in self.blows.iter().filter(|h| h.t > w.t0 + 0.05 && h.t < w.t1 + 0.05) {
                let age = t - h.t;
                if (0.0..0.7).contains(&age) {
                    cloud(arr, px(cam, w.at, 0.9), age, 9, (h.t * 30.0) as u64);
                }
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "tp_drop" => Some(if e.i(9) == 1 { 0.3 } else { 1.0 }),
            "tp_bowl" => Some(1.3),
            "tp_yank" if e.i(12) == 1 => Some(1.2),
            "tp_ta" if e.i(8) == 1 => Some(if e.i(3) == 2 { 3.0 } else { 0.8 }),
            "tp_whap" => Some(1.0),
            "tp_open" => Some(2.6),
            "tp_slam" => Some(2.0),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "tp_slam" => Some(1.0),
            "tp_rope" => Some(0.6),
            _ => None,
        }
    }
}

/// A star of strokes that burst out of `c`: `u` 0 to 1, and it is gone.
#[allow(clippy::too_many_arguments)]
pub(super) fn burst(arr: &mut Img<f32>, c: P2, r0: f64, r1: f64, n: usize, u: f64, seed: u64, col: V3) {
    if (0.0..1.0).contains(&u) {
        star(arr, c, r0, r1, n, u, seed, col);
    }
}

/// `n` golden notes that fly off from `c`, `age` seconds on their way.
pub(super) fn notes(arr: &mut Img<f32>, c: P2, age: f64, n: usize, k: f64, seed: u64) {
    const LIFE: f64 = 0.8;
    if !(0.0..LIFE).contains(&age) {
        return;
    }
    for i in 0..n as u64 {
        let a = -0.5 * PI + (rnd(seed, 3 * i) - 0.5) * 2.2;
        let v = (46.0 + 34.0 * rnd(seed, 3 * i + 1)) * k;
        let at = (
            c.0 + v * dmath::cos(a) * age + 3.0 * dmath::sin(9.0 * age + i as f64),
            c.1 + v * dmath::sin(a) * age - 6.0,
        );
        let size = k * ss(0.0, 0.08, age) * (1.0 - ss(LIFE - 0.2, LIFE, age));
        if size > 0.25 {
            let mut s = Stamp::new(at, 20.0 * k);
            gear::note(&mut s, at, size, 0.2 * dmath::sin(8.0 * age + i as f64), GOLD);
            s.on(arr, 1.0);
        }
    }
}

/// Dust that is beaten out of something at `c`.
pub(super) fn cloud(arr: &mut Img<f32>, c: P2, age: f64, n: usize, seed: u64) {
    for i in 0..n as u64 {
        let a = TAU * (i as f64 + rnd(seed, i)) / n as f64;
        let far = (14.0 + 26.0 * rnd(seed, 40 + i)) * (1.0 - dmath::exp(-5.0 * age));
        let r = (4.0 + 5.0 * rnd(seed, 80 + i)) * (1.0 - ss(0.3, 0.7, age)) * (0.6 + age);
        let q = (c.0 + far * dmath::cos(a), c.1 + 0.7 * far * dmath::sin(a) - 26.0 * age);
        if r > 0.8 {
            oval(arr, q, r + 1.0, r + 1.0, mix_ink(DUST, 0.5), 0.8);
            oval(arr, q, r, r, DUST, 0.9);
        }
    }
}

fn mix_ink(c: V3, k: f64) -> V3 {
    std::array::from_fn(|i| lerp(c[i], INK[i], k))
}
