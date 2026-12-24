//! The enormous star of EVERYBODY'S TURN: out of the roof on its rope, twice the wrecking ball, up again and after the
//! enemy; it bursts, pours its sweets out, and is hoisted away.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::scene::AP;

use super::act::Scene;
use super::can::{Can, PLAIN, Paper};
use super::cones;
use super::heap;
use super::kids::rim;
use super::kit::{P2, W2, deep, dirv, lerp, lerp2, pop, ppu, rnd, spring, ss};
use super::marks::{self, SQUINT};
use super::pot::{self, Pot};
use super::sprites::{EDGE, ink};

/// Pixels a unit where the pot has its drawn size.
const DRAWN: f64 = 39.0;
/// How far it reaches as a wrecking ball, and how near is under it when it bursts (the engine's).
const REACH: f64 = 1.7;
const UNDER: f64 = 1.9;
/// How high it hangs when it has burst, and how high its rope begins.
const POURS: f64 = 3.7;
const ROOF: f64 = 12.0;

/// What the fight says of it, thirty times a second.
#[derive(Clone, Copy, Debug)]
struct Said {
    t: f64,
    at: W2,
    z: f64,
    state: i64,
}

/// A whack sends it on its way.
#[derive(Clone, Copy, Debug)]
struct Sent {
    t: f64,
    from: W2,
    to: W2,
    lands: f64,
}

/// Where it is now.
#[derive(Clone, Copy, Debug)]
struct Now {
    at: W2,
    z: f64,
    state: Pot,
}

/// The star of one fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Wrecker {
    beat: f64,
    /// When it sets off, and when it is down.
    down: Option<(f64, f64)>,
    said: Vec<Said>,
    sent: Vec<Sent>,
    /// Where it is locked: since when, where, when it bursts.
    lock: Option<(f64, W2, f64)>,
    crack: Option<(f64, W2)>,
    /// When somebody pulls it up again.
    hoist: f64,
    hunts: f64,
    over: f64,
}

impl Wrecker {
    pub(super) fn down(&mut self, t: f64, down: f64) {
        self.down = Some((t, down));
    }

    pub(super) fn says(&mut self, t: f64, at: W2, z: f64, state: i64) {
        self.said.push(Said { t, at, z, state });
    }

    pub(super) fn sent(&mut self, t: f64, from: W2, to: W2, lands: f64) {
        self.sent.push(Sent { t, from, to, lands });
    }

    pub(super) fn locks(&mut self, t: f64, at: W2, lands: f64) {
        self.lock = Some((t, at, lands));
    }

    pub(super) fn cracks(&mut self, t: f64, at: W2) {
        self.crack = Some((t, at));
    }

    pub(super) fn hush(&mut self, t: f64) {
        self.hoist = t;
    }

    /// `over`: when the fight is over, whatever it was at.
    pub(super) fn finish(&mut self, beat: f64, t0: Option<f64>, over: f64) {
        self.beat = beat;
        self.over = over;
        let ends = self.said.last().map_or(over, |s| s.t + 0.04);
        self.hoist = match (self.crack, self.hoist > 0.0) {
            // (the last sweet falls out of it first)
            (Some(_), true) => self.hoist + 0.62 * beat,
            (Some(_), false) => over + 0.05,
            (None, _) => ends,
        };
        self.hunts = t0.map_or(f64::MAX, |t| t + 6.5 * beat);
    }

    /// When it was whacked, and where it hung then.
    pub(super) fn sends(&self) -> impl Iterator<Item = (f64, W2)> {
        self.sent.iter().map(|s| (s.t, s.from))
    }

    /// How high the sweets fall from.
    pub(super) fn pours(&self) -> f64 {
        POURS - 0.4
    }

    fn now(&self, t: f64) -> Option<Now> {
        let first = self.said.first()?;
        if t < first.t - 0.02 {
            return None;
        }
        let gone = (t - self.hoist).max(0.0);
        let up = 15.0 * gone * gone - 0.35 * dmath::sin(PI * (gone / 0.16).min(1.0));
        let mut now = if let Some((t1, at)) = self.crack.filter(|c| t >= c.0) {
            // the jolt throws it up, and it swings over what falls out of it
            let age = t - t1;
            Now {
                at,
                z: lerp(1.0, POURS, pop(age / 0.34)) + 0.12 * dmath::sin(TAU * age / 0.9),
                state: Pot::Broken,
            }
        } else {
            let i = self.said.partition_point(|s| s.t <= t + 1e-9).max(1);
            let a = self.said[i - 1];
            match self.said.get(i).filter(|b| b.t - a.t < 0.08) {
                Some(b) => {
                    let u = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
                    Now {
                        at: lerp2(a.at, b.at, u),
                        z: lerp(a.z, b.z, u),
                        state: Pot::of(a.state),
                    }
                }
                None => Now {
                    at: a.at,
                    z: a.z,
                    state: Pot::of(a.state),
                },
            }
        };
        if t > self.hoist {
            now.z += up;
        }
        (now.z < ROOF - 0.5).then_some(now)
    }

    /// Where its rope comes from: over the ring's middle, and over the enemy when it hunts that.
    fn roof(&self, t: f64, now: &Now) -> W2 {
        lerp2([0.0; 2], now.at, ss(self.hunts, self.hunts + 0.8 * self.beat, t))
    }

    /// Its middle on the picture, its size, how far it hangs askew, and how far its tassels hang after it.
    fn hangs(&self, s: &Scene<'_>, t: f64) -> Option<(P2, f64, f64, f64, P2, Pot)> {
        let now = self.now(t)?;
        let c = s.px(now.at, now.z);
        let k = (ppu(s.cam(), now.at, now.z) / DRAWN).min(1.7);
        let nail = s.px(self.roof(t, &now), ROOF);
        let mut th = -(dmath::atan2(c.0 - nail.0, (c.1 - nail.1).max(30.0))).clamp(-0.7, 0.7);
        if let Some((t1, _)) = self.crack.filter(|c| t >= c.0) {
            th += 0.24 * dmath::sin(TAU * (t - t1) / 0.86) * dmath::exp(-1.4 * (t - t1));
        }
        for x in self.sent.iter().filter(|x| t >= x.t) {
            th += 0.3 * spring(t - x.t - 0.05, 2.2, 5.0) * ss(0.0, 0.05, t - x.t);
        }
        let was = self.now(t - 0.05).map_or(c, |w| s.px(w.at, w.z));
        let sway = ((was.0 - c.0) * 0.7).clamp(-16.0, 16.0);
        Some((c, k, th, sway, nail, now.state))
    }

    pub(super) fn deep(&self, s: &Scene<'_>) -> Option<f64> {
        self.now(s.t).map(|n| deep(s.cam(), n.at, n.z))
    }

    pub(super) fn draw(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let Some((c, k, th, sway, nail, state)) = self.hangs(s, s.t) else {
            return;
        };
        // (the rope is tied to the pot's top)
        let tie = (c.0 + 30.0 * k * dmath::sin(th), c.1 - 30.0 * k * dmath::cos(th));
        let mut line = Can::over(&[tie, nail], 8.0);
        pot::rope(&mut line, nail, tie, 5.0 * k, 0.0);
        line.outline();
        line.lay(on);
        let mut paper = pot::paper(c, k);
        pot::star(&mut paper, c, k, th, sway, state);
        paper.outline();
        paper.lay(on);
    }

    /// Its shadow, as big as the ring when it comes; where it will come down; and where it is whacked to.
    pub(super) fn floor(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let cam = s.cam();
        let beat = self.beat;
        let fight = s.t < self.over;
        if let Some((t0, lands)) = self.down
            && s.t >= t0
            && s.t < lands
            && fight
        {
            // the light goes out under it, before one sees why
            let u = ((s.t - t0) / (lands - t0)).clamp(0.0, 1.0);
            let come = ss(t0, t0 + 0.12, s.t);
            star_shade(
                s,
                on,
                [0.0; 2],
                lerp(3.9, 1.75, u * u) * (0.6 + 0.4 * come),
                lerp(0.5, 0.62, u) * come,
                0.3 * u,
            );
            marks::dashes(
                on,
                cam,
                [0.0; 2],
                lerp(2.9, REACH, ss(0.2, 1.0, u)),
                16,
                0.55,
                2.0,
                1.5 * s.t,
                b'c',
            );
        } else if let Some(n) = self.now(s.t) {
            let high = ((n.z - 1.0) / 6.0).clamp(0.0, 1.0);
            let k = lerp(0.6, 0.45, high) * (1.0 - ss(self.hoist, self.hoist + 0.4, s.t));
            star_shade(s, on, n.at, lerp(1.6, 1.95, high), k, 0.6 * s.t);
        }
        for x in self.sent.iter().filter(|x| s.t < x.lands && s.t >= x.t && fight) {
            let u = ss(x.t, x.t + 0.08, s.t);
            marks::dashes(on, cam, x.to, REACH * pop(u), 16, 0.6, 3.0, 0.4, b'y');
        }
        if self.crack.is_some_and(|c| s.t >= c.0) || !fight {
            return;
        }
        match self.lock {
            Some((t1, at, lands)) if s.t >= t1 => {
                // locked: the ring snaps shut, and pulls together when it falls
                let v = ((s.t - t1) / 0.14).clamp(0.0, 1.0);
                let r = lerp(UNDER + 0.35, UNDER, pop(v)) - 0.25 * ss(lands - 0.12, lands, s.t);
                marks::dashes(on, cam, at, r, 16, lerp(0.55, 1.0, v), 3.0, 0.0, b'y');
            }
            _ if s.t >= self.hunts => {
                if let Some(n) = self.now(s.t) {
                    let come = pop((s.t - self.hunts) / 0.2);
                    let r = (UNDER + 0.35) * come * (1.0 + 0.03 * dmath::sin(TAU * 3.0 * s.t / beat));
                    marks::dashes(on, cam, n.at, r, 16, 0.55, 3.0, 1.6 * s.t, b'c');
                }
            }
            _ => {}
        }
    }

    /// What falls off it: sweets that trickle out of the crack, and its lower half when it bursts.
    pub(super) fn loose(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        // (from the second whack until it bursts, one after the other)
        const FALLS: f64 = 0.5;
        if let Some(x) = self.sent.get(1) {
            let ends = self.crack.map_or(self.over, |c| c.0);
            let every = 0.075;
            for i in 0..40 {
                let t0 = x.lands + every * f64::from(i);
                let age = s.t - t0;
                if t0 > ends || !(0.0..FALLS).contains(&age) {
                    continue;
                }
                let Some(n) = self.now(t0) else {
                    continue;
                };
                let sd = 5000 + 3 * i as u64;
                let d = dirv(TAU * rnd(sd, 1));
                let v = age / FALLS;
                let q = [n.at[0] + 0.7 * d[0] * v, n.at[1] + 0.7 * d[1] * v];
                let h = (n.z - 0.9) * (1.0 - v * v);
                if h > 0.05 {
                    heap::lay(s, on, (rnd(sd, 2) * 10.0) as i64, q, h, 0.9, 7.0 * age);
                }
            }
        }
        let Some((t1, at)) = self.crack else {
            return;
        };
        let age = s.t - t1;
        if !(0.0..0.9).contains(&age) {
            return;
        }
        let c = s.px(at, 1.2);
        let go = (1.0 - dmath::exp(-2.0 * age)) / 2.0;
        for (i, col) in b"pybg".iter().enumerate() {
            let sd = 5200 + 5 * i as u64;
            let a = PI * (0.12 + 0.25 * i as f64);
            let v = 260.0 + 90.0 * rnd(sd, 1);
            let p = (
                c.0 + v * 1.1 * go * dmath::cos(a),
                c.1 + 0.6 * v * go * dmath::sin(a) - 130.0 * go + 420.0 * age * age * 0.5,
            );
            let spin = a + age * lerp(5.0, 9.0, rnd(sd, 2)) * if dmath::cos(a) > 0.0 { 1.0 } else { -1.0 };
            cones::loose(on, p, spin, *col, 1.35 * (1.0 - ss(0.65, 0.9, age)));
        }
        for i in 0..11u64 {
            // clay, paper on its outer side
            let sd = 5300 + 7 * i;
            let a = TAU * (i as f64 + 0.6 * rnd(sd, 1)) / 11.0;
            let v = 170.0 + 170.0 * rnd(sd, 2);
            let p = (
                c.0 + v * 1.2 * go * dmath::cos(a),
                c.1 + 0.75 * v * go * dmath::sin(a) - 110.0 * go + 420.0 * age * age * 0.5,
            );
            let r = (5.0 + 5.0 * rnd(sd, 3)) * (1.0 - ss(0.55, 0.85, age));
            if r < 1.5 {
                continue;
            }
            let spin = 9.0 * age * (rnd(sd, 4) - 0.5) + 6.0 * rnd(sd, 5);
            let at = |b: f64, k: f64| (p.0 + r * k * dmath::cos(spin + b), p.1 + r * k * dmath::sin(spin + b));
            let mut bit = Can::round(p, r + 4.0, r + 4.0);
            let m = bit.poly(&[at(0.0, 1.2), at(1.6, 0.9), at(3.0, 1.1), at(4.4, 0.8)]);
            bit.part(&m, b"wmpwy"[(i % 5) as usize], PLAIN);
            bit.outline();
            bit.lay(on);
        }
    }
}

/// The star's shadow on the canvas, seven points and all, `r` units big and `k` dark. It ends where the ring does.
fn star_shade(s: &Scene<'_>, on: &mut dyn Paper, at: W2, r: f64, k: f64, th: f64) {
    if r < 0.1 || k < 0.02 {
        return;
    }
    let (c, one) = (s.px(at, 0.0), ppu(s.cam(), at, 0.0));
    let ring = [rim(0, -AP, AP), rim(1, AP, AP), rim(2, AP, AP), rim(3, -AP, AP)].map(|q| s.px(q, 0.0));
    let inside = |x: f64, y: f64| {
        (0..4).all(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % 4]);
            (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0) >= 0.0
        })
    };
    let (rx, ry) = (r * one, r * one * SQUINT);
    for y in (c.1 - ry).max(0.0) as i64..=(c.1 + ry) as i64 {
        for x in (c.0 - rx).max(0.0) as i64..=(c.0 + rx) as i64 {
            let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
            let (u, v) = ((fx - c.0) / rx, (fy - c.1) / ry);
            let d = dmath::hypot(u, v);
            if d > 1.0 || !inside(fx, fy) {
                continue;
            }
            // (seven points: a saw round the pot)
            let a = (dmath::atan2(v, u) + th) / TAU * 7.0;
            let saw = 2.0 * (a - a.floor() - 0.5).abs();
            let edge = lerp(0.52, 1.0, 1.0 - saw);
            if d < edge - 2.6 / rx {
                on.put(x, y, ink(b'K'), k);
            } else if d < edge {
                // (a light line round it, for the dark floors)
                on.put(x, y, EDGE, (1.5 * k).min(0.8));
            }
        }
    }
}
