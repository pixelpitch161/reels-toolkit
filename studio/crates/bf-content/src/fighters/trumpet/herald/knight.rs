//! KNIGHTY KNIGHT: the cushion that slides under the enemy, the sword that is far too long, a polite *ting* on either side of it,
//! and then the thing goes up and is too heavy. Down it comes with its flat: BONK. Out of the cushion fly the feathers.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Glove, Hands, Pose, Scene, Solids, doing, way, world};
use super::kit::{P2, W2, dim, dist, dust_ring, lerp, lerp2, oval, polar, px, rnd, spans, ss};
use super::mesh::{Mesh, add, mul, unit};
use super::rugs::{burst, notes};
use super::solid;
use super::tints::*;

/// Beats (the engine's): the first two tings, the third; how long the enemy is flat.
const TINGS: [f64; 3] = [2.0, 3.0, 5.0];
const FLAT: f64 = 1.0;
/// Beats the blow takes, and those before it in which nothing moves.
const FALLS: f64 = 0.24;
const STILL: f64 = 1.0;
/// How long the sword is, from the pommel to the tip, and where the hands hold it (from the herald's middle; over the floor).
const LONG: f64 = 3.7;
const HAND: f64 = 0.66;
const HIGH: f64 = 1.12;
/// How big the cushion is.
const CUSHION: f64 = 0.86;

/// One of them.
#[derive(Clone, Debug, Default)]
struct Rite {
    t0: f64,
    bonk: f64,
    all: usize,
    /// Where the cushion was: when, where, whether somebody sat on it.
    cushion: Vec<(f64, W2, bool)>,
    tings: Vec<(f64, W2, f64, bool)>,
    hit: Option<(f64, W2, bool)>,
    up: Option<f64>,
    end: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Knight {
    all: Vec<Rite>,
    beat: f64,
}

/// The sword at one moment: how far it points up (radians), which way on the floor, where its flat looks, how far it is drawn.
#[derive(Clone, Copy, Debug)]
struct Blade {
    pitch: f64,
    th: f64,
    out: f64,
    hand: V3,
}

impl Blade {
    fn dir(&self) -> V3 {
        let d = way([dmath::cos(self.th), dmath::sin(self.th)]);
        add(mul(d, dmath::cos(self.pitch)), [0.0, dmath::sin(self.pitch), 0.0])
    }

    fn tip(&self) -> V3 {
        add(self.hand, mul(self.dir(), LONG * self.out))
    }

    /// Its flat looks up when it lies, and to us when it stands.
    fn flat(&self) -> V3 {
        let k = dmath::sin(self.pitch).abs();
        unit(add(mul([0.0, 1.0, 0.0], 1.0 - k), mul([0.12, 0.35, 1.0], k)))
    }
}

impl Knight {
    /// The one that is on at `t` (until its end is put away).
    fn on(&self, t: f64) -> Option<&Rite> {
        self.all
            .iter()
            .rev()
            .find(|r| t >= r.t0)
            .filter(|r| t < r.end.unwrap_or(f64::MAX) + 0.3 && t < r.bonk + 3.0 * self.beat)
    }

    /// Its clock, in beats until the BONK (negative before it). The engine moves it when somebody has hold of the herald: the
    /// tings and the BONK are when they were.
    fn blade(&self, s: &Scene<'_>, r: &Rite) -> Option<Blade> {
        let (t, beat) = (s.t, self.beat);
        let gap = [s.foe[0] - s.me[0], s.foe[1] - s.me[1]];
        let far = dist((0.0, 0.0), (gap[0], gap[1])).max(1e-6);
        let mut d = [gap[0] / far, gap[1] / far];
        let to_foe = dmath::atan2(d[1], d[0]);
        let bonk = r.hit.map_or(r.bonk, |h| h.0);
        if let Some((_, at, _)) = r.hit
            && t > bonk - 0.4 * beat
        {
            let g = [at[0] - s.me[0], at[1] - s.me[1]];
            let l = dist((0.0, 0.0), (g[0], g[1])).max(1e-6);
            d = [g[0] / l, g[1] / l];
        }
        let hand = |a: f64, h: f64| world([s.me[0] + d[0] * a, s.me[1] + d[1] * a], h + s.me_z);
        let out = ss(r.t0 + 0.25 * beat, r.t0 + 0.8 * beat, t);
        let end = r.end.unwrap_or(f64::MAX).min(bonk + 1.75 * beat);
        let out = out * (1.0 - ss(end - 0.1, end + 0.2, t));
        if out <= 0.02 {
            return None;
        }
        // upright in front of it: a salute
        let mut b = Blade {
            pitch: 1.45,
            th: to_foe,
            out,
            hand: hand(HAND, HIGH),
        };
        // the tings: the flat on this shoulder, and on that
        let shoulder = |side: f64| {
            let q = [s.foe[0] - d[1] * 0.4 * side, s.foe[1] + d[0] * 0.4 * side];
            let g = [q[0] - (s.me[0] + d[0] * HAND), q[1] - (s.me[1] + d[1] * HAND)];
            let l = dist((0.0, 0.0), (g[0], g[1])).max(0.3);
            (dmath::atan2(g[1], g[0]), dmath::atan2(R + 0.62 + s.foe_z - HIGH, l))
        };
        let turn = |a: f64, b: f64, u: f64| a + bf_core::py::wrap_pi(b - a) * u;
        for (i, ting) in r.tings.iter().enumerate() {
            let (th, low) = shoulder(ting.2);
            let from = if i == 2 {
                ting.0 - 0.75 * beat
            } else {
                ting.0 - 0.5 * beat
            };
            let u = ss(from, ting.0, t);
            let u = u * u;
            b.pitch = lerp(b.pitch, low, u);
            b.th = turn(b.th, th, u);
            // up a little, and over its head to the other side
            let rest = ss(ting.0 + 0.14 * beat, ting.0 + 0.5 * beat, t);
            b.pitch = lerp(b.pitch, 0.62, rest);
        }
        // up it goes
        let last = r.tings.get(1).map_or(r.t0 + TINGS[1] * beat, |q| q.0);
        let heave = |from: f64, b: &mut Blade| {
            let u = ss(from, from + 0.85 * beat, t);
            if u <= 0.0 {
                return;
            }
            // it is too heavy: it leans this way and that, and takes the herald with it
            let age = t - from;
            let still = ss(bonk - (STILL + 0.15) * beat, bonk - STILL * beat, t);
            let sway = (1.0 - still) * u;
            let lean = 0.42 * dmath::sin(PI * age / beat) * sway;
            let nod = 0.3 * dmath::sin(0.5 * PI * age / beat + 0.8) * sway;
            b.pitch = lerp(b.pitch, 1.72 + nod, u);
            b.th = turn(b.th, to_foe, u) + 0.9 * lean;
            b.hand = super::mesh::lerp(b.hand, hand(0.3, 1.5), u);
        };
        if r.all > 2 {
            let third = r.tings.get(2).map_or(r.t0 + TINGS[2] * beat, |q| q.0);
            if t < third - 0.75 * beat {
                heave(last + 0.35 * beat, &mut b);
            } else if t > third + 0.14 * beat {
                heave(third + 0.2 * beat, &mut b);
            }
        } else {
            heave(last + 0.35 * beat, &mut b);
        }
        // a beat of nothing, back a little further, and down
        let back = ss(bonk - 0.5 * beat, bonk - FALLS * beat, t);
        b.pitch += 0.16 * back;
        let u = ((t - bonk) / (FALLS * beat) + 1.0).clamp(0.0, 1.0);
        if u > 0.0 {
            let u = u * u;
            let q = r.hit.map_or(s.foe, |h| h.1);
            let l = dist((0.0, 0.0), (q[0] - s.me[0], q[1] - s.me[1]));
            b.hand = super::mesh::lerp(b.hand, hand((l - LONG + 0.75).clamp(0.3, HAND), 0.6), u);
            b.th = turn(b.th, dmath::atan2(d[1], d[0]), u);
            let down = dmath::atan2(0.32 - 0.6, LONG - 0.75);
            b.pitch = lerp(b.pitch, down, u);
            // it stays there, trembling, and is lifted when what is under it comes up
            let age = t - bonk;
            if age > 0.0 {
                b.pitch += 0.05 * dmath::exp(-7.0 * age) * dmath::sin(50.0 * age).abs();
                b.pitch = lerp(
                    b.pitch,
                    1.2,
                    ss(bonk + (FLAT - 0.1) * beat, bonk + (FLAT + 0.45) * beat, t),
                );
            }
        }
        Some(b)
    }

    /// The cushion at `t`: where, how full.
    fn sits(r: &Rite, t: f64) -> Option<(W2, bool)> {
        let i = r.cushion.partition_point(|c| c.0 <= t + 1e-9);
        let a = i.checked_sub(1).map(|i| r.cushion[i])?;
        Some(match r.cushion.get(i) {
            Some(b) if b.0 - a.0 < 0.1 => (
                lerp2(a.1, b.1, ((t - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0)),
                a.2,
            ),
            _ => (a.1, a.2),
        })
    }
}

/// A down feather on its way to the floor: rocks from side to side.
fn down(arr: &mut Img<f32>, c: P2, r: f64, th: f64, a: f64) {
    let (p, q) = (polar(c, th, -r), polar(c, th, r));
    super::kit::line(arr, p, q, 0.95 * r + 1.6, INK, 0.7 * a);
    super::kit::line(arr, p, q, 0.95 * r, WHITE, a);
    super::kit::line(arr, c, q, 1.0, LILAC, a);
}

impl Act for Knight {
    fn read(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "tpa_start" {
            self.all.push(Rite {
                t0: e.f(3),
                bonk: e.f(4),
                all: e.i(5).max(0) as usize,
                ..Rite::default()
            });
            return;
        }
        let Some(r) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "tpa_cushion" => r.cushion.push((e.t, at(3), e.i(5) == 1)),
            "tpa_ting" => r.tings.push((e.t, at(4), e.f(6), e.i(7) == 1)),
            "tpa_bonk" => r.hit = Some((e.t, at(3), e.i(5) == 1)),
            "tpa_up" => r.up = Some(e.t),
            "tpa_end" => r.end = Some(e.t),
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        self.beat = p.show.grid.beat;
        for r in &mut self.all {
            if let Some(h) = r.hit {
                r.bonk = h.0;
            }
        }
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, q: &Pose) -> Option<Ball> {
        let r = self.on(t)?;
        let beat = self.beat;
        if own {
            if q.mode != doing::KNIGHT {
                return None;
            }
            let mut b = Ball::up(q.me_z);
            let bonk = r.bonk;
            // it goes down in its knees under it, and jumps into the blow
            let heavy =
                ss(r.t0 + 3.4 * beat, r.t0 + 4.2 * beat, t) * (1.0 - ss(bonk - 0.5 * beat, bonk - 0.3 * beat, t));
            let w = dmath::sin(2.0 * PI * t / beat);
            b = b.squash(1.0 + heavy * (0.08 + 0.04 * w), 1.0 - heavy * (0.12 + 0.05 * w));
            b.turn = 0.3 * heavy * dmath::sin(PI * (t - r.t0) / beat);
            let jump = (t - bonk + 0.42 * beat) / (0.42 * beat);
            if (0.0..1.0).contains(&jump) {
                b.lift += 1.1 * 4.0 * jump * (1.0 - jump);
                b = b.squash(0.94, 1.08);
            }
            let age = t - bonk;
            if (0.0..0.5).contains(&age) {
                let w = dmath::exp(-8.0 * age) * dmath::cos(26.0 * age);
                b = b.squash(1.0 + 0.2 * w, 1.0 - 0.2 * w);
            }
            b.near = if b.lift > 0.02 { 0.6 } else { 0.0 };
            return Some(b);
        }
        // the enemy: it sinks into the cushion; every ting makes it stand up straight; a pancake; and up again
        let mut b = Ball::up(q.foe_z);
        if let Some((h, _, true)) = r.hit
            && t >= h
        {
            let age = t - h;
            let up = r.up.unwrap_or(h + FLAT * beat);
            if q.does == 5 && t < up {
                let u = ss(0.0, 0.05, age);
                let w = 0.05 * dmath::exp(-5.0 * age) * dmath::sin(30.0 * age);
                // (flat on the cushion, not in it)
                return Some(Ball {
                    near: 1.0,
                    ..b.squash(lerp(1.0, 1.72, u) + w, lerp(1.0, 0.24, u) - w)
                });
            }
            let age = t - up;
            if (0.0..0.8).contains(&age) {
                let v = dmath::exp(-6.0 * age);
                let w = dmath::cos(20.0 * age) * v;
                let hop = (age / 0.34).min(1.0);
                b.lift += 0.55 * 4.0 * hop * (1.0 - hop);
                b = b.squash(1.0 - 0.3 * w * ss(0.0, 0.05, age), 1.0 + 0.34 * w * ss(0.0, 0.05, age));
                b.near = if b.lift > 0.02 { 0.6 } else { 0.0 };
                return Some(b);
            }
            return None;
        }
        if let Some((_, true)) = Self::sits(r, t) {
            let since = r.cushion.iter().find(|c| c.2).map_or(t, |c| c.0);
            let k = ss(since, since + 0.2, t);
            b = b.squash(1.0 + 0.06 * k, 1.0 - 0.1 * k);
            b.near = 0.45;
        }
        for g in &r.tings {
            let age = t - g.0;
            if (0.0..0.4).contains(&age) {
                let w = 0.13 * dmath::exp(-9.0 * age) * dmath::cos(24.0 * age);
                b = b.squash(1.0 + w, 1.0 - w);
                b.turn += -0.35 * g.2 * dmath::exp(-7.0 * age) * dmath::sin(18.0 * age);
            }
        }
        (b != Ball::up(0.0)).then_some(b)
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        let r = self.on(s.t)?;
        let b = self.blade(s, r)?;
        let d = b.dir();
        let g = [s.foe[0] - s.me[0], s.foe[1] - s.me[1]];
        let l = dist((0.0, 0.0), (g[0], g[1])).max(1e-6);
        let (u, n) = ([g[0] / l, g[1] / l], [-g[1] / l, g[0] / l]);
        let gloves = [(0.26, 0.4), (0.58, -0.4)]
            .into_iter()
            .map(|(a, side)| Glove {
                at: add(b.hand, mul(d, a)),
                root: world(
                    [s.me[0] + 0.35 * u[0] + n[0] * side, s.me[1] + 0.35 * u[1] + n[1] * side],
                    0.75 + s.me_z,
                ),
                r: 0.25 * (0.3 + 0.7 * b.out),
                holds: Some(d),
            })
            .collect();
        Some(Hands { gloves, away: b.out })
    }

    fn paint(&self, _p: &PictureCtx, _col: &mut [V3], _ic: &[V3], _c: &CanvasCtx<'_>) {}

    fn under(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.t);
        let Some(r) = self.on(t) else { return };
        if let Some(b) = self.blade(s, r) {
            // the shadow of the blade, thrown forward: it swings over the floor before the thing itself comes down
            let (g, q) = (b.hand, b.tip());
            let falls = |w: V3| -> V3 {
                let fwd = way([dmath::cos(b.th), dmath::sin(b.th)]);
                let k = 0.72 * (w[1] - 0.3).max(0.0) * dmath::sin(b.pitch).max(0.0);
                let q = add([w[0], 0.0, w[2]], mul(fwd, k));
                [q[0], 0.01, q[2]]
            };
            let (a, z) = (falls(add(g, mul(b.dir(), 0.6))), falls(q));
            let side = unit([z[2] - a[2], 0.0, a[0] - z[0]]);
            let see = |w: V3| s.see(w).0;
            let pts = [
                see(add(a, mul(side, 0.16))),
                see(add(z, mul(side, 0.26))),
                see(add(z, mul(side, -0.26))),
                see(add(a, mul(side, -0.16))),
            ];
            let k = 1.0 - 0.45 * b.out;
            spans(&pts, |x, y| dim(arr, x, y, k));
        }
        if let Some((h, at, hit)) = r.hit {
            let age = t - h;
            if (0.0..0.7).contains(&age) {
                dust_ring(arr, cam, at, age, 0.6, 18, if hit { 2.0 } else { 1.4 }, 91);
                dust_ring(arr, cam, at, age, 0.5, 12, 1.1, 92);
            }
        }
    }

    fn solids(&self, s: &Scene<'_>, out: &mut Solids<'_>) {
        let t = s.t;
        let Some(r) = self.on(t) else { return };
        if let Some((at, sat)) = Self::sits(r, t) {
            let here = ss(r.t0, r.t0 + 0.2, t);
            let gone = r.up.or(r.end).map_or(0.0, |u| ss(u + 0.25, u + 0.5, t));
            let k = CUSHION * here * (1.0 - gone);
            if k > 0.1 {
                let burst = r.hit.is_some_and(|h| h.2 && t >= h.0);
                // (it slides in with a hop, and dips under whoever sits down)
                let puff = if burst {
                    0.05
                } else if sat {
                    0.45
                } else {
                    1.0
                };
                let mut m = Mesh::new();
                solid::cushion(&mut m, world(at, 0.0), k * if burst { 1.16 } else { 1.0 }, puff);
                out.put(&m);
            }
        }
        if let Some(b) = self.blade(s, r) {
            let mut m = Mesh::new();
            solid::sword(&mut m, b.hand, b.tip(), b.flat());
            out.put(&m);
        }
    }

    fn over(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.t);
        let Some(r) = self.on(t) else { return };
        for (i, &(t0, at, side, hit)) in r.tings.iter().enumerate() {
            let age = t - t0;
            if !hit || !(0.0..0.9).contains(&age) {
                continue;
            }
            let g = [at[0] - s.me[0], at[1] - s.me[1]];
            let l = dist((0.0, 0.0), (g[0], g[1])).max(1e-6);
            let q = [at[0] - g[1] / l * 0.4 * side, at[1] + g[0] / l * 0.4 * side];
            let c = px(cam, q, 2.0 * R + 0.02);
            if age < 0.26 {
                gleam(arr, c, 16.0 * dmath::sin(PI * (age / 0.26).sqrt()), 0.6 * age);
            }
            notes(arr, c, age, 1, 1.0, 300 + i as u64);
        }
        // a light runs up the blade while nothing moves
        let u = (t - r.bonk + 0.85 * self.beat) / (0.4 * self.beat);
        if (0.0..1.0).contains(&u)
            && let Some(b) = self.blade(s, r)
        {
            let c = s.see(super::mesh::lerp(add(b.hand, mul(b.dir(), 0.8)), b.tip(), u)).0;
            gleam(arr, c, 7.0 + 9.0 * dmath::sin(PI * u), 0.0);
        }
        let Some((h, at, hit)) = r.hit else { return };
        let age = t - h;
        let c = px(cam, at, 0.5);
        if (0.0..0.3).contains(&age) {
            let u = age / 0.3;
            burst(arr, c, 16.0, if hit { 86.0 } else { 40.0 }, 13, u, 71, WHITE);
            burst(arr, c, 10.0, if hit { 56.0 } else { 26.0 }, 10, u, 72, GOLD);
            if hit && age < 0.07 {
                oval(arr, c, 40.0, 17.0, WHITE, 1.0);
            }
        }
        if hit && (0.0..2.4).contains(&age) {
            notes(arr, c, age, 4, 1.4, 73);
            for i in 0..26u64 {
                // out they shoot, and then they have all the time in the world
                let a = -PI * (0.08 + 0.84 * rnd(74, i));
                let far = (30.0 + 74.0 * rnd(75, i)) * (1.0 - dmath::exp(-4.5 * age));
                let sink = 26.0 * (age - 0.35).max(0.0) * (0.7 + 0.6 * rnd(76, i));
                let rock = 7.0 * dmath::sin(3.2 * age + 6.0 * rnd(77, i));
                let q = (c.0 + far * dmath::cos(a) + rock, c.1 + 0.8 * far * dmath::sin(a) + sink);
                let k = 1.0 - ss(1.5 + 0.8 * rnd(78, i), 1.9 + 0.5 * rnd(78, i), age);
                if k > 0.05 {
                    down(
                        arr,
                        q,
                        2.6 + 2.2 * rnd(79, i),
                        0.7 * dmath::sin(3.2 * age + 6.0 * rnd(77, i) + 1.2),
                        k,
                    );
                }
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "tpa_ting" => Some(0.3),
            "tpa_bonk" => Some(if e.i(5) == 1 { 4.0 } else { 2.0 }),
            _ => None,
        }
    }
}

/// A gleam: four long points, `r` pixels, turned by `th`.
pub(super) fn gleam(arr: &mut Img<f32>, c: P2, r: f64, th: f64) {
    if r < 1.5 {
        return;
    }
    let pts = |k: f64, thin: f64| -> Vec<P2> {
        (0..8)
            .map(|i| {
                let a = th + PI * f64::from(i) / 4.0;
                polar(c, a, if i % 2 == 0 { k } else { thin * k })
            })
            .collect()
    };
    super::kit::fill(arr, &pts(r + 2.0, 0.32), INK, 0.75);
    super::kit::fill(arr, &pts(r, 0.24), WHITE, 1.0);
}
