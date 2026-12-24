//! IF THE CROWN FITS: a carpet as wide as the ring comes over the ropes with the herald running on top of it, and what it leaves
//! behind is red from rope to rope. A shadow with points; CLANG; the great moment, with light and paper rain. It is four times
//! too big. Two giant gloves come from above and hammer it smaller: mi, re, a rest, DO. It fits.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;

use super::act::{Act, Ball, Glove, Hands, Pose, Scene, Solids, doing, way, world};
use super::kit::{P2, W2, dist, dust_ring, lerp, lerp2, mix, oval, px, rnd, spans, ss};
use super::knight::gleam;
use super::mesh::{Mesh, add, mul, unit};
use super::rugs::{burst, notes};
use super::solid;
use super::tints::*;
use super::weave::{lit, whole};

/// Beats (the engine's).
const OVER: f64 = 1.0;
const CRUSH: f64 = 4.0;
const LOCK: f64 = 7.0;
/// Half the ring, and how thick the great roll is.
const RING: f64 = 3.0;
const THICK: f64 = 0.7;
/// How wide the crown is inside, and how tall: as it lands, and after each knock.
const WIDE: [f64; 4] = [1.85, 1.35, 1.0, 0.72];
const TALL: [f64; 4] = [1.62, 1.4, 1.2, 1.05];
/// How big the gloves from above are, and how high they wait.
const FIST: f64 = 0.78;
const WAITS: f64 = 4.1;

/// One of them (there is one a fight).
#[derive(Clone, Debug, Default)]
struct Rite {
    t0: f64,
    ax: usize,
    /// Where the roll's middle was.
    roll: Vec<(f64, f64)>,
    crush: Option<(f64, W2)>,
    shadow: Vec<(f64, W2, bool)>,
    clang: Option<(f64, W2, bool)>,
    wheel: Vec<(f64, W2)>,
    falls: Option<(f64, W2)>,
    /// Each knock: when, where the crown is, when the next one is due.
    knocks: Vec<(f64, W2, f64)>,
    fits: Option<f64>,
    end: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Crowning {
    all: Vec<Rite>,
    beat: f64,
    t_hs: f64,
}

/// The value at `t` of what was noted often.
fn at_time<const N: usize>(all: &[(f64, [f64; N])], t: f64) -> Option<[f64; N]> {
    let i = all.partition_point(|a| a.0 <= t + 1e-9);
    let a = i.checked_sub(1).map(|i| all[i])?;
    Some(match all.get(i) {
        Some(b) if b.0 - a.0 < 0.1 => {
            let u = ((t - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0);
            std::array::from_fn(|j| lerp(a.1[j], b.1[j], u))
        }
        _ => a.1,
    })
}

impl Rite {
    /// Where the roll is at `t`, if it is in the ring.
    fn rolls(&self, t: f64, beat: f64) -> Option<f64> {
        let b = (t - self.t0) / beat;
        if !(0.15..CRUSH + 0.3).contains(&b) || self.end.is_some_and(|e| t > e) {
            return None;
        }
        if b < OVER {
            return Some(-RING - lerp(2.4, 0.2, ss(0.15, OVER, b)));
        }
        let i = self.roll.partition_point(|a| a.0 <= t);
        let a = i.checked_sub(1).map(|i| self.roll[i])?;
        Some(match self.roll.get(i) {
            Some(b) => lerp(a.1, b.1, ((t - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0)),
            None => a.1,
        })
    }

    /// Whether the floor is red from rope to rope.
    fn red(&self, t: f64, beat: f64) -> bool {
        let t1 = self.t0 + CRUSH * beat;
        t >= t1 && self.end.is_none_or(|e| e >= t1 - 1e-6)
    }

    /// The crown in the ring at `t`: until it is on somebody's head.
    fn stands(&self, t: f64, beat: f64) -> Option<solid::Crown> {
        let (clang, c, _) = self.clang?;
        if self.fits.is_some_and(|f| t >= f) || self.end.is_some_and(|e| t >= e) {
            return None;
        }
        let up = [0.0, 1.0, 0.0];
        let whole = |at: V3, up: V3, turn: f64| solid::Crown {
            at,
            up,
            turn,
            r: WIDE[0],
            tall: TALL[0],
        };
        if t < clang {
            // out of the lights
            let u = (t - clang) / (0.62 * beat) + 1.0;
            if u < 0.0 {
                return None;
            }
            return Some(whole(world(c, 11.0 * (1.0 - u * u)), up, 0.0));
        }
        if let Some(&(t0, q, _)) = self.knocks.iter().rfind(|n| n.0 <= t) {
            let i = self.knocks.iter().filter(|n| n.0 <= t).count().min(3);
            let age = t - t0;
            let u = ss(0.0, 0.07, age);
            let w = dmath::exp(-9.0 * age) * dmath::cos(30.0 * age);
            return Some(solid::Crown {
                at: world(q, 0.0),
                up,
                turn: 0.0,
                r: lerp(WIDE[i - 1], WIDE[i], u) * (1.0 + 0.1 * w * u),
                tall: lerp(TALL[i - 1], TALL[i], u) * (1.0 - 0.34 * w * u),
            });
        }
        if let Some((f, q)) = self.falls.filter(|f| f.0 <= t) {
            let u = ((t - f) / 0.2).min(1.0);
            let age = (t - f - 0.2).max(0.0);
            let way = self.way(f);
            return Some(tips(
                q,
                way,
                1.0 - u * u,
                self.run(f),
                0.1 * dmath::exp(-7.0 * age) * dmath::sin(24.0 * age).abs(),
            ));
        }
        if let Some(first) = self.wheel.first()
            && t >= first.0
        {
            let q = self.wheel_at(t)?;
            return Some(tips(
                q,
                self.way(t),
                ss(first.0, first.0 + 0.35 * beat, t),
                self.run(t),
                0.0,
            ));
        }
        // it has landed: it rocks a little
        let age = t - clang;
        let v = dmath::exp(-6.0 * age);
        let tilt = 0.12 * v * dmath::sin(22.0 * age);
        let mut a = whole(
            world(c, 0.16 * v * dmath::sin(20.0 * age).abs()),
            unit([tilt, 1.0, 0.6 * tilt]),
            0.0,
        );
        a.tall *= 1.0 - 0.18 * v * dmath::cos(26.0 * age);
        Some(a)
    }

    fn wheel_at(&self, t: f64) -> Option<W2> {
        at_time(&self.wheel, t)
    }

    /// Which way it rolls at `t` (ring frame).
    fn way(&self, t: f64) -> W2 {
        let i = self.wheel.partition_point(|w| w.0 <= t);
        // (the last stretch it really moved on)
        for j in (1..i.min(self.wheel.len())).rev() {
            let (a, b) = (self.wheel[j.saturating_sub(4)].1, self.wheel[j].1);
            let l = dist((a[0], a[1]), (b[0], b[1]));
            if l > 0.05 {
                return [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
            }
        }
        let s2 = std::f64::consts::FRAC_1_SQRT_2;
        [s2, -s2]
    }

    /// How far it has rolled by then.
    fn run(&self, t: f64) -> f64 {
        self.wheel
            .windows(2)
            .take_while(|w| w[1].0 <= t)
            .map(|w| dist((w[0].1[0], w[0].1[1]), (w[1].1[0], w[1].1[1])))
            .sum()
    }
}

/// The crown at `q` on its edge (`k` 1) or on its foot (0), rolling along `u` after `run`; `hop` over the floor.
fn tips(q: W2, u: W2, k: f64, run: f64, hop: f64) -> solid::Crown {
    let a = 0.5 * PI * k;
    let axle = way([-u[1], u[0]]);
    let up = add(mul([0.0, 1.0, 0.0], dmath::cos(a)), mul(axle, dmath::sin(a)));
    let out = WIDE[0] * 1.1;
    let mid = add(
        world(q, out * dmath::sin(a) + hop),
        mul(axle, -0.5 * TALL[0] * dmath::sin(a)),
    );
    solid::Crown {
        at: mid,
        up,
        turn: run / out * k,
        r: WIDE[0],
        tall: TALL[0],
    }
}

impl Crowning {
    fn on(&self, t: f64) -> Option<(&Rite, f64)> {
        let r = self.all.iter().rev().find(|r| t >= r.t0)?;
        Some((r, (t - r.t0) / self.beat))
    }

    /// The great moment: from the CLANG over somebody until the first knock. How much of it there is.
    fn moment(&self, r: &Rite, t: f64) -> Option<(W2, f64)> {
        let (from, c) = match (r.falls, r.clang) {
            (Some(f), _) => (f.0 + 0.2, f.1),
            (None, Some((t, c, true))) => (t, c),
            _ => return None,
        };
        let to = r.knocks.first().map_or(from + 2.0 * self.beat, |k| k.0);
        let k = ss(from + 0.1, from + 0.35, t) * (1.0 - ss(to - 0.1, to + 0.05, t));
        (k > 0.01).then_some((c, k))
    }
}

impl Act for Crowning {
    fn read(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "tpc_start" {
            self.all.push(Rite {
                t0: e.f(3),
                ax: usize::from(e.i(4) == 1),
                ..Rite::default()
            });
            return;
        }
        let Some(r) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "tpc_roll" => r.roll.push((e.t, e.f(3))),
            "tpc_crush" => r.crush = Some((e.t, at(3))),
            "tpc_shadow" => r.shadow.push((e.t, at(3), e.i(5) == 1)),
            "tpc_clang" => r.clang = Some((e.t, at(3), e.i(5) == 1)),
            "tpc_wheel" => r.wheel.push((e.t, at(3))),
            "tpc_in" => r.falls = Some((e.t, at(3))),
            "tpc_knock" => r.knocks.push((e.t, at(4), e.f(7))),
            "tpc_fits" => r.fits = Some(e.t),
            "tpc_end" => r.end = Some(e.t),
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        self.beat = p.show.grid.beat;
        self.t_hs = p.t_hs;
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, q: &Pose) -> Option<Ball> {
        let (r, b) = self.on(t)?;
        if own {
            if q.mode != doing::CROWN || b > CRUSH + 1.4 {
                return None;
            }
            let mut a = Ball::up(q.me_z);
            if (OVER..CRUSH).contains(&b) {
                // it runs as fast as it can
                let w = dmath::sin(TAU * 1.5 * b).abs();
                a.lift += 0.16 * w;
                a = a.squash(1.0 - 0.05 * w, 1.0 + 0.05 * w);
                a.turn = 0.2 * dmath::sin(TAU * 0.75 * b);
            }
            a.near = 0.8;
            return Some(a);
        }
        let mut a = Ball::up(q.foe_z);
        match q.does {
            8 => {
                // rolled along in front of it
                let run = r.rolls(t, self.beat).unwrap_or(0.0);
                a = a.squash(0.94, 1.03);
                a.lift += 0.07 * dmath::sin(9.0 * run).abs();
                a.turn = 2.2 * run;
                a.near = 0.0;
                return Some(a);
            }
            2 if (CRUSH..CRUSH + 1.6).contains(&b) => {
                let age = (b - CRUSH) * self.beat;
                let w = dmath::exp(-7.0 * age) * dmath::cos(18.0 * age);
                a = a.squash(1.0 - 0.36 * w, 1.0 + 0.24 * w);
                a.turn = -9.0 * age;
                a.near = 0.6;
                return Some(a);
            }
            _ => {}
        }
        if let Some(f) = r.fits
            && (0.0..0.9).contains(&(t - f))
        {
            // DO: it goes flat under it, and comes up again a king
            let age = t - f;
            let w = dmath::exp(-5.0 * age) * dmath::cos(17.0 * age);
            return Some(a.squash(1.0 + 0.45 * w, 1.0 - 0.45 * w));
        }
        if q.does == 9 {
            if let Some(&(k, ..)) = r.knocks.iter().rfind(|k| k.0 <= t) {
                let age = t - k;
                let w = dmath::exp(-7.0 * age) * dmath::cos(22.0 * age);
                a = a.squash(1.0 + 0.24 * w, 1.0 - 0.24 * w);
                a.turn = 0.12 * dmath::exp(-3.0 * age) * dmath::sin(30.0 * age);
                return Some(a);
            }
            // this is its moment
            let w = dmath::sin(PI * (t - r.t0) / self.beat).abs();
            a.lift += 0.2 * w;
            a = a.squash(1.0 - 0.05 * w, 1.0 + 0.05 * w);
            return Some(a);
        }
        None
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        let t = s.t;
        let (r, _) = self.on(t)?;
        let (first, due) = match (r.knocks.first(), r.falls, r.clang) {
            (Some(k), ..) => (k.0, k.1),
            (None, Some(f), _) => (f.0 + 2.0 * self.beat, f.1),
            (None, None, Some((c, q, true))) => (c + 2.0 * self.beat, q),
            _ => return None,
        };
        let from = first - 0.9 * self.beat;
        let last = r.knocks.get(2).map_or(f64::MAX, |k| k.0);
        if t < from || t > last + 0.8 || r.end.is_some_and(|e| t > e) {
            return None;
        }
        let n = r.knocks.iter().filter(|k| k.0 <= t).count();
        let c = r.knocks.iter().rfind(|k| k.0 <= t).map_or(due, |k| k.1);
        let down = ss(from, from + 0.4 * self.beat, t) * (1.0 - ss(last + 0.25, last + 0.8, t));
        let rim = |i: usize| TALL[i.min(3)] + 0.62 * FIST;
        let gloves = [(0usize, -1.0), (1, 1.0)]
            .into_iter()
            .map(|(g, side)| {
                // the left one, the right one, and both
                let mut h = WAITS + 0.12 * dmath::sin(3.0 * t + 2.0 * side);
                let mut x = 0.86 * WIDE[n.min(3)] * side;
                let blow = |i: usize| i == g || i == 2;
                for i in 0..3 {
                    if !blow(i) {
                        continue;
                    }
                    let due = r
                        .knocks
                        .get(i)
                        .map(|k| k.0)
                        .or_else(|| (i == n).then(|| r.knocks.last().map_or(first, |k| k.2)));
                    let Some(at) = due else { continue };
                    if t < at {
                        // up a little further, and down
                        let wind = ss(at - 0.42 * self.beat, at - 0.16, t);
                        let u = ((t - at) / 0.11 + 1.0).clamp(0.0, 1.0);
                        if i == n {
                            h = lerp(h + 0.7 * wind, rim(i + 1), u * u);
                            x = lerp(x, 0.55 * WIDE[i + 1] * side, u);
                        }
                    } else if i + 1 >= n {
                        let u = ss(at + 0.12, at + 0.4, t);
                        h = h.min(lerp(rim(i + 1), WAITS, u));
                        x = 0.55 * WIDE[i + 1] * side;
                    }
                }
                if n < 3 && r.knocks.len() <= n && t > first + 9.0 * self.beat {
                    h = WAITS;
                }
                let m = world(c, 0.0);
                let at = [m[0] + x, h + 7.0 * (1.0 - down), m[2] + 0.12];
                Glove {
                    at,
                    root: [at[0] + 0.4 * side, at[1] + 7.0, at[2] - 0.3],
                    r: FIST,
                    holds: None,
                }
            })
            .collect();
        Some(Hands { gloves, away: 0.0 })
    }

    fn paint(&self, _p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        let Some((r, b)) = self.on(t) else { return };
        // the carpet as wide as the ring: behind its roll; from then on everywhere, until the fight is over
        let edge = if r.red(t, self.beat) {
            f64::MAX
        } else if b >= OVER * 0.8 {
            r.rolls(t, self.beat).unwrap_or(-9.0)
        } else {
            -9.0
        };
        // (it is drawn off again over the side it came from)
        let edge = if t > self.t_hs {
            lerp(4.0, -4.2, ss(self.t_hs, self.t_hs + 0.55, t))
        } else {
            edge
        };
        if edge > -RING - 0.7 {
            for (j, out) in col.iter_mut().enumerate() {
                let q = [c.sxp[j], c.szp[j]];
                if q[r.ax] < edge {
                    *out = lit(whole(q), ic[j]);
                }
            }
        }
        // the shadow with the points
        let landed = r.clang.is_some_and(|k| t >= k.0);
        if !landed && let Some((at, locked)) = shadow(r, t) {
            let lb = (t - r.t0) / self.beat - LOCK;
            let come = ss(CRUSH + 0.5, CRUSH + 1.6, b);
            let size = lerp(2.9, 2.1, ss(CRUSH + 0.5, LOCK, b))
                * if locked {
                    1.0 - 0.06 * dmath::sin(PI * (lb * 2.0).clamp(0.0, 1.0))
                } else {
                    1.0
                };
            let k = 1.0 - lerp(0.3, if locked { 0.66 } else { 0.5 }, come) * come;
            for (j, out) in col.iter_mut().enumerate() {
                let (x, y) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
                let d = dist((0.0, 0.0), (x, y));
                if d > 1.3 * size {
                    continue;
                }
                let a = dmath::atan2(y, x) * solid::POINTS as f64 / TAU;
                let tri = 1.0 - 2.0 * (a.rem_euclid(1.0) - 0.5).abs();
                if d < size * (0.8 + 0.48 * tri) {
                    *out = out.map(|v| v * k);
                }
            }
        }
        // the light of the great moment
        if let Some((at, k)) = self.moment(r, t) {
            for (j, out) in col.iter_mut().enumerate() {
                let d = dist((c.sxp[j], c.szp[j]), (at[0], at[1]));
                if d < 2.05 {
                    let a = k * if d < 1.8 { 0.34 } else { 0.2 };
                    *out = mix(*out, [255.0, 224.0, 140.0], a);
                }
            }
        }
    }

    fn under(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.t);
        let Some((r, _)) = self.on(t) else { return };
        if let Some((c, at)) = r.crush {
            dust_ring(arr, cam, at, t - c, 0.5, 16, 1.6, 121);
        }
        if let Some((c, at, _)) = r.clang {
            let age = t - c;
            if (0.0..0.7).contains(&age) {
                dust_ring(arr, cam, at, age, 0.7, 26, 3.0, 122);
                dust_ring(arr, cam, at, age, 0.5, 18, 2.3, 123);
            }
        }
        if let Some((c, at)) = r.falls {
            dust_ring(arr, cam, at, t - c - 0.2, 0.6, 22, 2.8, 124);
        }
        for (i, k) in r.knocks.iter().enumerate() {
            dust_ring(arr, cam, k.1, t - k.0, 0.45, 14, WIDE[i + 1] + 0.7, 125 + i as u64);
        }
    }

    fn solids(&self, s: &Scene<'_>, out: &mut Solids<'_>) {
        let t = s.t;
        let Some((r, b)) = self.on(t) else { return };
        if t < self.t_hs
            && let Some(at) = r.rolls(t, self.beat)
        {
            // it comes over the ropes, and gets thinner as it lays itself down
            let gone = ss(CRUSH, CRUSH + 0.3, b);
            let u = ((at + RING) / (2.0 * RING)).clamp(0.0, 1.0);
            let thick = THICK * (1.0 - 0.3 * u) * (1.0 - gone);
            let h = if b < OVER {
                1.7 * dmath::sin(PI * ss(0.15, OVER, b))
            } else {
                0.0
            };
            if thick > 0.05 {
                let mut q = [0.0; 2];
                q[r.ax] = at;
                let mut axis = [0.0; 2];
                axis[1 - r.ax] = 1.0;
                let mut m = Mesh::new();
                solid::roll(
                    &mut m,
                    world(q, thick + h),
                    way(axis),
                    thick,
                    RING + 0.42,
                    -(at + RING) / thick,
                );
                out.put(&m);
            }
        }
        if t < self.t_hs
            && let Some(c) = r.stands(t, self.beat)
        {
            let mut m = Mesh::new();
            solid::crown(&mut m, &c);
            out.put(&m);
        }
    }

    fn over(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.t);
        let Some((r, b)) = self.on(t) else { return };
        if let Some((at, k)) = self.moment(r, t) {
            // a shaft of light, and paper rain
            let (o, side) = (px(cam, at, 0.0), 1.9 * super::kit::ppu(cam, at, 0.0));
            let mut top = px(cam, at, 9.0);
            let mut half = 0.45 * side;
            if top.1 > 0.0 && s.p.is_main_event() {
                // (the Main Event's hall goes on up there, and so does the light)
                let on = o.1 / (o.1 - top.1);
                top = (lerp(o.0, top.0, on), 0.0);
                half = lerp(side, half, on).max(0.2 * side);
            }
            let shaft = [
                (top.0 - half, top.1),
                (top.0 + half, top.1),
                (o.0 + side, o.1),
                (o.0 - side, o.1),
            ];
            spans(&shaft, |x, y| {
                if (x + y) % 2 == 0 {
                    super::kit::put(arr, x, y, [255.0, 236.0, 170.0], 0.3 * k);
                }
            });
            for i in 0..72u64 {
                let v = 46.0 + 30.0 * rnd(131, i);
                let y = (rnd(132, i) * 150.0 + v * t).rem_euclid(150.0);
                let x = (rnd(133, i) - 0.5) * 2.1 * side + 5.0 * dmath::sin(4.0 * t + 7.0 * rnd(134, i));
                let c = (o.0 + x, o.1 - 128.0 + y);
                let flat = dmath::sin(9.0 * t + 6.0 * rnd(135, i)).abs();
                let col = [GOLD, WHITE, RED, GLINT][(i % 4) as usize];
                let a = k * ss(0.0, 20.0, y) * (1.0 - ss(130.0, 150.0, y));
                if a > 0.1 {
                    oval(arr, c, 3.2, 1.4 + 2.2 * flat, INK, 0.7 * a);
                    oval(arr, c, 2.3, 0.7 + 2.0 * flat, col, a);
                }
            }
        }
        if (OVER..CRUSH).contains(&b) && s.pose.does == 8 {
            // it squeezes the sweat out of whoever is in front of it
            let c = s.on(s.foe, 1.2);
            for i in 0..5u64 {
                let age = (2.4 * t + 0.2 * i as f64).rem_euclid(1.0);
                let a = -PI * (0.15 + 0.7 * rnd(140, i));
                let q = (
                    c.0 + (10.0 + 20.0 * age) * dmath::cos(a),
                    c.1 + (8.0 + 18.0 * age) * dmath::sin(a) + 24.0 * age * age,
                );
                oval(arr, q, 2.4, 2.9, INK, 0.6 * (1.0 - age));
                oval(arr, q, 1.5, 2.0, [170.0, 214.0, 255.0], 1.0 - age);
            }
        }
        if let Some((c, at)) = r.crush {
            let age = t - c;
            if (0.0..0.3).contains(&age) {
                burst(arr, px(cam, at, 0.6), 12.0, 60.0, 11, age / 0.3, 141, WHITE);
            }
        }
        if let Some((c, at, _)) = r.clang {
            let age = t - c;
            if (0.0..0.5).contains(&age) {
                rays(arr, s, at, WIDE[0] + 0.1, age, 142);
            }
            notes(arr, px(cam, at, 1.4), age, 5, 1.6, 143);
        }
        if let Some((c, at)) = r.falls {
            let age = t - c - 0.2;
            if (0.0..0.5).contains(&age) {
                rays(arr, s, at, WIDE[0] + 0.1, age, 144);
            }
        }
        for (i, k) in r.knocks.iter().enumerate() {
            let age = t - k.0;
            if !(0.0..0.9).contains(&age) {
                continue;
            }
            let last = i == 2;
            for side in [-1.0, 1.0] {
                if !last && (side < 0.0) != (i == 0) {
                    continue;
                }
                let m = world(k.1, 0.0);
                let (c, _) = s.see([m[0] + 0.55 * WIDE[i + 1] * side, TALL[i + 1] + 0.1, m[2]]);
                if age < 0.26 {
                    burst(
                        arr,
                        c,
                        7.0,
                        if last { 56.0 } else { 40.0 },
                        10,
                        age / 0.26,
                        150 + i as u64,
                        WHITE,
                    );
                }
                notes(arr, c, age, 2, 1.4, 160 + 2 * i as u64 + u64::from(side > 0.0));
            }
            if last && age < 0.5 {
                let c = px(cam, k.1, 1.3);
                gleam(
                    arr,
                    (c.0 + 8.0, c.1 - 12.0),
                    15.0 * dmath::sin(PI * (age / 0.5).sqrt()),
                    age,
                );
            }
        }
    }

    fn lasts(&self) -> f64 {
        0.6
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "tpc_crush" => Some(3.0),
            "tpc_clang" => Some(4.0),
            "tpc_in" => Some(2.5),
            "tpc_knock" => Some(if e.i(3) == 2 { 4.0 } else { 2.0 }),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "tpc_crush").then_some(2.0)
    }
}

/// Where the shadow is, and whether it has stopped.
fn shadow(r: &Rite, t: f64) -> Option<(W2, bool)> {
    let i = r.shadow.partition_point(|a| a.0 <= t + 1e-9);
    let a = i.checked_sub(1).map(|i| r.shadow[i])?;
    Some(match r.shadow.get(i) {
        Some(b) if b.0 - a.0 < 0.1 => (
            lerp2(a.1, b.1, ((t - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0)),
            a.2,
        ),
        _ => (a.1, a.2),
    })
}

/// Strokes that fly out all round something that has landed, `r` wide.
fn rays(arr: &mut Img<f32>, s: &Scene<'_>, at: W2, r: f64, age: f64, seed: u64) {
    let u = age / 0.5;
    for i in 0..18u64 {
        let a = TAU * (i as f64 + 0.6 * rnd(seed, i)) / 18.0;
        let (d0, d1) = (r + 1.5 * ss(0.0, 1.0, u), r + 1.6 * ss(0.0, 0.5, u) + 0.12);
        if d1 <= d0 {
            continue;
        }
        let on = |d: f64| -> P2 { px(s.cam(), [at[0] + d * dmath::cos(a), at[1] + d * dmath::sin(a)], 0.05) };
        let w = 3.2 * (1.0 - u) + 0.8;
        super::kit::line(arr, on(d0), on(d1), w + 2.0, INK, 0.8);
        super::kit::line(arr, on(d0), on(d1), w, if i % 3 == 0 { WHITE } else { GOLD }, 1.0);
    }
}
