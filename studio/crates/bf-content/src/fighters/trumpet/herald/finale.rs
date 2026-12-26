//! The end of a fight, without a word.
//!
//! It has won: a last carpet rolls out toward the viewer, over whoever lies there. The herald blows its fanfare. A very small bald
//! king comes down the carpet, while it bows; he takes his crown back (or has brought it), puts it on, and is gone in it. A crown
//! on two feet walks blindly over the edge of the ring, and then round it, and the herald bows whenever it thinks of it.
//!
//! It has lost: its trumpet lies on its last carpet, which goes to the winner's feet. Two cracked notes fall out of it; the winner
//! plays the third, and two gloves set the crown on the winner's head. The feather comes down last.

use bf_core::dmath::{self, PI, TAU};
use bf_core::py::wrap_pi;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{FLOOR_Y, to_ring};

use super::super::when::{DROPS, TO, When};
use super::act::{Glove, Hands, Scene, Solids, way, world};
use super::gear::{self, Feather};
use super::kit::{P2, W2, dist, dust_ring, lerp, lerp2, pop, ss};
use super::mesh::Mesh;
use super::rugs::notes;
use super::solid;
use super::stamp::Stamp;
use super::tints::*;
use super::weave::Strip;
use super::worn::Wears;

/// The carpet runs from the back corner of the ring to the front one, as the camera sees it: from where to where (world, z), and
/// half how wide it is. The loser lies on its way.
const FROM: f64 = -3.75;
const TILL: f64 = 3.45;
const HALF: f64 = 0.68;
const LIES: f64 = -0.35;
/// The bump it makes over the loser: half how long, how high.
const LONG: f64 = 0.95;
const HIGH: f64 = 0.86;
/// Where the winner stands: beside it.
const POST: P2 = (1.95, 0.5);
/// Pixels a unit, as big as the little king was drawn for.
const UNIT: f64 = 39.0;
/// Seconds the crown sits on the floor beside the ring.
const SITS: f64 = 0.9;
/// How far from the ring's middle it goes round it, and how fast (units a second).
const ROUND: f64 = 5.25;
const TODDLES: f64 = 1.75;

/// A place on the floor as the camera sees it (`x` to the right, `z` toward the viewer), in the ring's own frame.
fn floor(x: f64, z: f64) -> W2 {
    let q = to_ring(x, z);
    [q.0, q.1]
}

/// The crown when nobody wears it: where its foot is (world), how it leans, and what is under it.
struct Loose {
    at: V3,
    /// How many pixels over that somebody holds it.
    held: f64,
    lean: f64,
    /// How wide and how tall it is squashed.
    sq: (f64, f64),
    /// How far the feet are out, and where they are in their step.
    out: f64,
    step: f64,
}

/// The end, from the moment the picture moves again after the K.O.
pub(super) struct Finale<'a> {
    p: &'a PictureCtx,
    k: usize,
    pub(super) won: bool,
    w: When,
    /// On which side of the carpet the winner stands (-1 left, 1 right).
    side: f64,
}

impl<'a> Finale<'a> {
    /// It, if it is on at `t` (the picture's own time).
    pub(super) fn at(p: &'a PictureCtx, k: usize, t: f64) -> Option<Finale<'a>> {
        if !p.t_ko.is_finite() || t < p.t_hs {
            return None;
        }
        let q = p.p_ko[p.win];
        Some(Finale {
            p,
            k,
            won: p.win == k,
            w: When::new(&p.show.grid, p.t_ko, p.t_hs, p.t_solo),
            side: if q[0] - q[1] >= 0.0 { 1.0 } else { -1.0 },
        })
    }

    /// Half a beat, as fast as the end goes.
    fn tick(&self) -> f64 {
        0.5 * self.w.beat / self.w.hurry
    }

    // ------------------------------------------------------------ the carpet over the loser

    /// When the roll goes over the loser.
    fn pass(&self) -> f64 {
        let (a, b) = (self.w.rolls(), self.w.lies());
        lerp(a, b, (LIES - FROM) / (TILL - FROM))
    }

    /// When the loser has landed there.
    fn lands(&self) -> f64 {
        lerp(self.w.t_hs, self.pass(), 0.78)
    }

    /// When it is rolled up again, and is over the loser.
    fn back(&self) -> (f64, f64) {
        (self.w.away - 0.1, self.w.away + 0.4)
    }

    fn free(&self) -> f64 {
        let (a, b) = self.back();
        lerp(a, b, (TILL - LIES) / (TILL - FROM))
    }

    /// How far down it goes at `t` (world, z), and whether there is still a roll at its end.
    fn end(&self, t: f64) -> Option<(f64, bool)> {
        let (a, b) = (self.w.rolls(), self.w.lies());
        let (c, d) = self.back();
        if t < a || t > d {
            None
        } else if t < b {
            Some((lerp(FROM, TILL, (t - a) / (b - a)), true))
        } else if t < c {
            Some((TILL, false))
        } else {
            Some((lerp(TILL, FROM, (t - c) / (d - c)), true))
        }
    }

    /// How high the carpet lies at `z`: over the loser it has a bump, which breathes.
    fn bump(&self, z: f64, t: f64) -> f64 {
        let w = (z - LIES).abs() / LONG;
        if w >= 1.0 || !self.won {
            return 0.0;
        }
        let (a, b) = (self.pass(), self.free());
        let up = ss(a - 0.1, a + 0.1, t) * (1.0 - ss(b - 0.1, b, t));
        let age = (t - a).max(0.0);
        // (whoever stands on it presses it down)
        let load = 0.2
            * ss(self.w.there() - self.tick(), self.w.there(), t)
            * (1.0 - ss(self.w.leaves(1), self.w.leaves(3), t));
        let breath =
            0.05 * dmath::sin(TAU * t / (4.0 * self.w.beat)) + 0.3 * dmath::exp(-6.0 * age) * dmath::cos(24.0 * age);
        let c = dmath::cos(0.5 * PI * w);
        HIGH * (1.0 + breath - load) * up * c * c
    }

    // ------------------------------------------------------------ the king and his crown

    /// Where the king is (world), and where he is in his step, from his first step until he is lost.
    fn king(&self, t: f64) -> Option<(V3, f64)> {
        let (w, tick) = (&self.w, self.tick());
        let first = w.step(0) - tick;
        if t < first || t >= w.crowned() {
            return None;
        }
        let u = ((t - first) / (w.there() - first)).min(1.0);
        let z = lerp(-4.15, LIES - 0.45, u);
        let z = lerp(z, LIES - 0.1, ss(w.there() + 0.1, w.crowned(), t));
        let step = if u < 1.0 { PI * TO as f64 * u } else { 0.0 };
        Some(([0.0, self.bump(z, t), z], step))
    }

    /// The way of the crown out of the ring: down the carpet, off it, under the ropes, on the side where the herald is not.
    fn way_out(&self) -> Strip {
        let s = -self.side;
        let line = [
            (0.0, LIES - 0.1),
            (0.0, 0.6),
            (0.06, 1.05),
            (0.28, 1.45),
            (0.7, 1.75),
            (1.3, 1.95),
            (2.62, 2.5),
        ];
        // (as a round line)
        let round = line.windows(2).flat_map(|w| {
            (0..6).map(move |i| {
                let u = f64::from(i) / 6.0;
                floor(s * lerp(w[0].0, w[1].0, u), lerp(w[0].1, w[1].1, u))
            })
        });
        Strip::new(round.chain([floor(s * 2.62, 2.5)]), HALF)
    }

    /// The crown while nobody's head is in it, or only a very small one: `had`: the loser wore it.
    fn crown(&self, t: f64, had: bool) -> Option<Loose> {
        let w = &self.w;
        let still = |at: V3| Loose {
            at,
            held: 0.0,
            lean: 0.0,
            sq: (1.0, 1.0),
            out: 0.0,
            step: 0.0,
        };
        if t >= w.away {
            return None;
        }
        let top = self.bump(LIES, t);
        if t < w.crowned() {
            let take = w.there() + 0.2 / w.hurry;
            let u = ((t - take) / (w.crowned() - take)).clamp(0.0, 1.0);
            // up over his head, and down over all of him
            const HANDS: f64 = 31.0;
            if had {
                let hop = self.pass();
                if t < hop {
                    return None;
                }
                let v = ((t - hop) / (0.46 / w.hurry)).min(1.0);
                let age = (t - hop - 0.46 / w.hurry).max(0.0);
                let mut c = still([0.0, top + 1.15 * (1.0 - v) + 1.5 * 4.0 * v * (1.0 - v), LIES + 0.05]);
                c.lean = 0.7 * dmath::sin(PI * v) + 0.22 * dmath::exp(-5.0 * age) * dmath::sin(20.0 * age);
                if u > 0.0 {
                    let (foot, _) = self.king(t)?;
                    let up = ss(0.0, 0.4, u);
                    let down = ss(0.8, 1.0, u);
                    c.at = std::array::from_fn(|i| lerp(c.at[i], foot[i], up));
                    c.held = (HANDS * up + 5.0 * dmath::sin(PI * up)) * (1.0 - down * down);
                    c.lean = 0.1 * dmath::sin(30.0 * t) * up * (1.0 - down);
                }
                return Some(c);
            }
            let (foot, step) = self.king(t)?;
            let mut c = still(foot);
            c.lean = 0.12 * dmath::cos(step);
            let (up, down) = (ss(0.1, 0.5, u), ss(0.8, 1.0, u));
            c.held = (HANDS + 7.0 * up) * (1.0 - down * down);
            return Some(c);
        }
        let tick = self.tick();
        let first = w.leaves(0) - tick;
        let route = self.way_out();
        if t < first {
            // it is dark in here: to the left, to the right
            let age = t - w.crowned();
            let u = (age / (first - w.crowned())).clamp(0.0, 1.0);
            let v = dmath::exp(-9.0 * age) * dmath::cos(28.0 * age);
            let mut c = still([0.0, self.bump(LIES - 0.1, t), LIES - 0.1]);
            c.sq = (1.0 + 0.16 * v, 1.0 - 0.3 * v);
            c.lean = 0.2 * dmath::sin(TAU * 1.5 * u) * dmath::sin(PI * u);
            c.out = ss(0.62, 0.95, u);
            c.step = 0.5 * PI;
            return Some(c);
        }
        if t < w.gone() {
            let u = (t - first) / (w.gone() - first);
            let (q, _) = route.at(u * route.len());
            let m = world(q, 0.0);
            let mut c = still(m);
            // (over the bump, and over the lowest rope)
            c.at[1] = if m[0].abs() < 0.4 { self.bump(m[2], t) } else { 0.0 };
            let rope = q[0].abs().max(q[1].abs());
            c.at[1] += 0.5 * (1.0 - ss(0.0, 0.42, (rope - 3.12).abs()));
            c.out = 1.0;
            c.step = PI * (t - first) / tick;
            return Some(c);
        }
        // over the edge
        let (q, d) = route.at(route.len());
        let age = t - w.gone();
        let u = (age / DROPS).min(1.0);
        let land = [q[0] + 0.62 * d[0], q[1] + 0.62 * d[1]];
        if age < DROPS + SITS {
            let mut c = still(world(lerp2(q, land, u), 0.0));
            c.at[1] = FLOOR_Y * u * u + 0.25 * dmath::sin(PI * u);
            let v = age - DROPS;
            if v > 0.0 {
                let k = dmath::exp(-7.0 * v) * dmath::cos(26.0 * v);
                c.sq = (1.0 + 0.3 * k, 1.0 - 0.42 * k);
                c.lean = 0.16 * dmath::exp(-3.0 * v) * dmath::sin(17.0 * v);
                c.out = ss(0.5, 0.8, v / SITS);
            } else {
                c.lean = -0.5 * u * self.side;
                c.out = 1.0;
                c.step = 6.0 * PI * u;
            }
            return Some(c);
        }
        // and round the ring, all the way
        let v = age - DROPS - SITS;
        let m = world(land, 0.0);
        let (r0, a0) = (dist((0.0, 0.0), (m[0], m[2])), dmath::atan2(m[2], m[0]));
        let turn = if m[0] < 0.0 { 1.0 } else { -1.0 };
        let a = a0 + turn * TODDLES * v / ROUND;
        let r = lerp(r0, ROUND, ss(0.0, 1.2, v));
        let mut c = still([r * dmath::cos(a), FLOOR_Y, r * dmath::sin(a)]);
        c.out = 1.0;
        c.step = PI * v / tick;
        Some(c)
    }

    // ------------------------------------------------------------ the herald's manners

    /// Its bows: from when to when, and how deep.
    fn bows(&self) -> Vec<(f64, f64, f64)> {
        let w = &self.w;
        // it bows as soon as somebody comes, and does not see what he does
        let mut out = vec![(w.step(TO - 2), w.crowned() + 0.75 / w.hurry, 1.0)];
        let every = 8.0 * w.beat;
        let mut t = w.gone() + DROPS + SITS;
        while t + 2.0 * w.beat < w.away - 0.4 {
            out.push((t, t + 2.0 * w.beat, 1.0));
            t += every;
        }
        out
    }

    /// How deep it bows.
    pub(super) fn bow(&self, t: f64) -> f64 {
        if !self.won {
            return 0.0;
        }
        self.bows()
            .iter()
            .map(|&(a, b, k)| k * ss(a, a + 0.22, t) * (1.0 - ss(b, b + 0.3, t)))
            .fold(0.0, f64::max)
    }

    /// How much it has turned to whoever it bows to (the rest of the time it blows its trumpet, away from the carpet).
    fn minds(&self, t: f64) -> f64 {
        self.bows()
            .iter()
            .map(|&(a, b, _)| ss(a - 0.4, a - 0.02, t) * (1.0 - ss(b + 0.15, b + 0.55, t)))
            .fold(0.0, f64::max)
    }

    /// Which way it looks (ring frame, radians), `was` when the fight stopped.
    pub(super) fn looks(&self, was: f64, t: f64, had: bool) -> f64 {
        if !self.won {
            return was;
        }
        let me = floor(POST.0 * self.side, POST.1);
        let to = |q: W2| dmath::atan2(q[1], q[0]);
        let out = to(floor(0.86 * self.side, 0.5));
        let foe = self.crown(t, had).map_or(floor(0.0, LIES), |c| floor(c.at[0], c.at[2]));
        let inward = to([foe[0] - me[0], foe[1] - me[1]]);
        let a = was + wrap_pi(out - was) * ss(self.w.t_hs, self.w.t_hs + 0.6, t);
        a + wrap_pi(inward - a) * self.minds(t)
    }

    /// Where its trumpet is.
    pub(super) fn hands(&self, t: f64) -> Hands {
        Hands {
            gloves: Vec::new(),
            away: if self.won { self.minds(t) } else { 0.0 },
        }
    }

    // ------------------------------------------------------------ the balls

    pub(super) fn state(&self, kk: usize, st: &mut BallState, t: f64, gl: f64) {
        if !self.won {
            return;
        }
        let (p, w) = (self.p, &self.w);
        if kk == p.win {
            // it goes beside the carpet, not to the middle
            let u = ss(p.t_hs, p.t_hs + 0.75, t) * (1.0 - ss(w.away + 0.2, w.away + 1.2, t)) * (1.0 - gl);
            st.p = lerp2(st.p, floor(POST.0 * self.side, POST.1), u);
            let hop = ((t - p.t_hs) / 0.75).clamp(0.0, 1.0);
            st.lift = st.lift.max(0.34 * dmath::sin(PI * hop));
            let bow = self.bow(t);
            // (while it blows it swings with the beat)
            let blows = (1.0 - self.minds(t)) * ss(p.t_hs + 0.8, p.t_hs + 1.2, t) * (1.0 - ss(w.away - 0.2, w.away, t));
            st.lift += 0.09 * blows * dmath::sin(PI * t / w.beat).abs();
            st.sx = Some(st.sx.unwrap_or(1.0) * (1.0 + 0.1 * bow));
            st.sy = Some(st.sy.unwrap_or(1.0) * (1.0 - 0.17 * bow));
            return;
        }
        let free = self.free();
        if t >= free + 0.8 {
            return;
        }
        // the loser: up and over, and flat on the floor, until somebody rolls the carpet up again
        st.vis = true;
        st.shattered = false;
        st.scale = 1.0;
        st.glow *= ss(free, free + 0.5, t);
        let th = p.run.f("TH", p.run.last(), kk).unwrap_or(st.th);
        let back = ss(free + 0.1, free + 0.8, t);
        st.th = th + wrap_pi(st.th - th) * back;
        let lands = self.lands();
        let u = ((t - p.t_hs) / (lands - p.t_hs)).clamp(0.0, 1.0);
        let there = lerp2(p.p_ko[kk], floor(0.0, LIES), u);
        st.p = lerp2(there, st.p, back);
        let flat = ss(lands, lands + 0.06, t) * (1.0 - ss(free, free + 0.2, t));
        let hop = ((t - free) / 0.55).clamp(0.0, 1.0);
        st.lift = 1.9 * 4.0 * u * (1.0 - u) + 0.9 * 4.0 * hop * (1.0 - hop);
        let age = (t - lands).max(0.0);
        let v = 0.16 * dmath::exp(-7.0 * age) * dmath::cos(26.0 * age) * flat;
        let under = ss(self.pass() - 0.1, self.pass(), t) * (1.0 - ss(free - 0.05, free, t));
        st.sx = Some(1.0 + (0.3 + 0.24 * under + v) * flat);
        st.sy = Some((1.0 - (0.42 + v) * flat).min(1.0 - 0.45 * under));
        st.air_bias = if under > 0.5 { -1.1 } else { 0.6 * (1.0 - flat) };
    }

    /// How far a ball has turned over (radians).
    pub(super) fn turn(&self, kk: usize, t: f64) -> f64 {
        if !self.won {
            return 0.0;
        }
        if kk == self.k {
            return -0.75 * self.bow(t) * self.side;
        }
        let (a, b) = (self.p.t_hs, self.lands());
        TAU * 2.0 * ((t - a) / (b - a)).clamp(0.0, 1.0)
    }

    /// What the enemy still wears.
    pub(super) fn wears(&self, t: f64, had: bool) -> Wears {
        if self.won {
            // (under the carpet nobody sees it)
            return if t < self.pass() {
                Wears::AsGiven
            } else {
                Wears::Nothing
            };
        }
        let (w, a) = (&self.w, self.w.falls());
        // two gloves bring it, or lift it once more, and set it down on the winner's own note
        let u = ((t - a) / (w.note(2) - a)).clamp(0.0, 1.0);
        if t > w.away {
            // everything goes up again
            let v = t - w.away;
            return if v < 0.5 {
                Wears::Flies(900.0 * v * v)
            } else {
                Wears::Nothing
            };
        }
        if had {
            return Wears::Crown(20.0 * dmath::sin(PI * u.min(0.999)));
        }
        if t < a {
            Wears::AsGiven
        } else {
            Wears::Crown(150.0 * (1.0 - u) * (1.0 - u * u))
        }
    }

    pub(super) fn hides_hp(&self, kk: usize, t: f64) -> bool {
        self.won && kk == self.p.lose && t < self.free() + 0.8
    }

    // ------------------------------------------------------------ what lies on the floor

    pub(super) fn paint(&self, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        if self.won {
            if let Some((z, _)) = self.end(c.t) {
                let long = TILL - FROM;
                let all = Strip::new([floor(0.0, FROM), floor(0.0, TILL)], HALF);
                all.cut(0.0, long * (z - FROM) / (TILL - FROM)).paint(col, ic, c);
            }
            return;
        }
        if let Some((line, end, _)) = self.last(c.t) {
            line.cut(0.0, end).paint(col, ic, c);
        }
    }

    pub(super) fn under(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.f.t);
        if !self.won {
            dust_ring(arr, cam, self.from(), t - self.p.t_hs - 0.3, 0.45, 9, 1.0, 211);
            return;
        }
        dust_ring(arr, cam, floor(0.0, LIES), t - self.lands(), 0.45, 14, 1.4, 212);
        dust_ring(arr, cam, floor(0.0, TILL), t - self.w.lies(), 0.4, 8, 0.8, 213);
    }

    pub(super) fn solids(&self, s: &Scene<'_>, out: &mut Solids<'_>) {
        let t = s.f.t;
        if !self.won {
            self.lost_solids(s, out);
            return;
        }
        let Some((z, rolls)) = self.end(t) else { return };
        // (once it is not flat it is a solid, all but its tassels)
        let (a, b) = (FROM + 0.05, z - 0.05);
        if b > a && self.bump(LIES, t) > 0.02 {
            let mut m = Mesh::new();
            solid::runner(&mut m, a, b, -FROM, 0.12, |z, v| {
                let h = self.bump(z, t);
                // (it is wider where it goes over somebody round)
                [HALF * v * (1.0 + 0.2 * h), h * (1.0 - 0.3 * v * v) + 0.015, z]
            });
            out.put(&m);
        }
        if rolls {
            let u = (z - FROM) / (TILL - FROM);
            let thick = lerp(0.46, 0.16, u);
            let mut m = Mesh::new();
            let h = self.bump(z, t) + thick;
            solid::roll(&mut m, [0.0, h, z], [1.0, 0.0, 0.0], thick, HALF, (z - FROM) / thick);
            out.put(&m);
        }
    }

    pub(super) fn stamps(&self, s: &Scene<'_>, had: bool, out: &mut Vec<(f64, Stamp)>) {
        if !self.won {
            self.lost_stamps(s, out);
            return;
        }
        let t = s.f.t;
        if let Some((foot, step)) = self.king(t) {
            let (c, z) = s.see(foot);
            let take = self.w.there() + 0.2 / self.w.hurry;
            // (he is a little smaller in it)
            let k = lerp(1.36, 1.0, ss(self.w.crowned() - 0.18, self.w.crowned(), t)) * s.unit(foot) / UNIT;
            let mut w = Stamp::new((c.0, c.1 - 14.0 * k), 34.0 * k);
            // (he takes it back, or has brought it himself)
            let arms = if had { ss(take - 0.15, take, t) } else { 1.0 };
            gear::king(&mut w, c, k, step, false, arms);
            out.push((z - 0.3, w));
        }
        if let Some(c) = self.crown(t, had)
            && !Self::outside(&c)
        {
            let (_, z) = s.see(c.at);
            out.push((z - 0.36, self.drawn(s, &c)));
        }
    }

    /// Whether the crown is before the front ropes: then it is drawn after them.
    fn outside(c: &Loose) -> bool {
        let q = floor(c.at[0], c.at[2]);
        q[0].max(q[1]) > 3.24
    }

    fn drawn(&self, s: &Scene<'_>, c: &Loose) -> Stamp {
        let (o, _) = s.see(c.at);
        let o = (o.0, o.1 - c.held);
        let r = 0.6 * s.unit(c.at);
        let (w, h) = (1.02 * r * c.sq.0, 1.12 * r * c.sq.1);
        let mut out = Stamp::new((o.0, o.1 - 0.7 * r), 2.6 * r);
        if c.out > 0.01 {
            gear::walks(&mut out, (o.0, o.1 - 2.0), w, h, c.step, c.out);
        } else {
            gear::crown(&mut out, (o.0, o.1 - 0.14 * h), w, h, c.lean);
        }
        out
    }

    /// After the front ropes.
    pub(super) fn over_ring(&self, s: &Scene<'_>, had: bool, arr: &mut Img<f32>) {
        if self.won
            && let Some(c) = self.crown(s.f.t, had)
            && Self::outside(&c)
        {
            self.drawn(s, &c).on(arr, 1.0);
        }
    }

    /// Over both balls. `bell`: where the trumpet's bell is on the picture.
    pub(super) fn over(&self, s: &Scene<'_>, bell: P2, arr: &mut Img<f32>) {
        let (t, beat) = (s.f.t, self.w.beat);
        if self.won {
            // whoever is under it sees stars
            let on = ss(self.w.leaves(3), self.w.leaves(4), t) * (1.0 - ss(self.w.away - 0.4, self.w.away - 0.1, t));
            if on > 0.05 {
                let c = s.see([0.0, self.bump(LIES, t) + 0.42, LIES]).0;
                for i in 0..3 {
                    let a = 2.4 * t + TAU * f64::from(i) / 3.0;
                    let q = (c.0 + 21.0 * dmath::cos(a), c.1 + 6.5 * dmath::sin(a));
                    let r = on * (6.0 + 1.2 * dmath::sin(a));
                    let star = |r: f64| -> Vec<P2> {
                        (0..10)
                            .map(|j| {
                                let b = PI * f64::from(j) / 5.0 - 0.5 * PI + 0.4 * dmath::sin(1.7 * t);
                                super::kit::polar(q, b, if j % 2 == 0 { r } else { 0.45 * r })
                            })
                            .collect()
                    };
                    super::kit::fill(arr, &star(r + 2.2), INK, 1.0);
                    super::kit::fill(arr, &star(r), if i == 0 { GLINT } else { GOLD }, 1.0);
                }
            }
            // its fanfare
            let from = self.w.t_solo.max(self.p.t_hs + 0.7);
            for i in 0..80u64 {
                let at = from + beat * i as f64;
                if at > t || at > self.w.away - 1.0 {
                    break;
                }
                if t - at < 0.9 && self.minds(at) < 0.1 {
                    notes(arr, bell, t - at, 2, 1.2, 220 + i);
                }
            }
            return;
        }
        let at = s.on(s.foe, 1.5 + s.foe_z);
        notes(arr, at, t - self.w.note(2), 5, 1.8, 219);
    }

    // ------------------------------------------------------------ it has lost

    /// Whether there is room for its own things: not when the winner has made a picture of the loser's end.
    fn room(&self) -> bool {
        !self.p.looks[self.p.win].takes_ko()
    }

    /// Where it burst.
    fn from(&self) -> W2 {
        self.p.p_ko[self.k]
    }

    /// Its last carpet: where it goes, how far it has got, and whether it still rolls.
    fn last(&self, t: f64) -> Option<(Strip, f64, bool)> {
        let (a, b) = self.w.last();
        let (c, d) = self.back();
        if t < a || t > d || !self.room() {
            return None;
        }
        // to where the winner will be standing
        let to = self.p.fighter(self.p.win, (self.p.t_hs + 2.4).min(self.w.away)).p;
        let from = self.from();
        let l = dist((from[0], from[1]), (to[0], to[1]));
        let u = if l > 0.3 {
            [(to[0] - from[0]) / l, (to[1] - from[1]) / l]
        } else {
            floor(0.0, 1.0)
        };
        let end = [to[0] + 0.75 * u[0], to[1] + 0.75 * u[1]];
        let line = Strip::new([from, end], HALF);
        let long = line.len();
        let far = if t < c { ss(a, b, t) } else { 1.0 - (t - c) / (d - c) };
        Some((line, long * far, t < b || t >= c))
    }

    /// The trumpet it has left behind (world): from its mouthpiece to its bell. Its last two notes lift its bell.
    fn left(&self, t: f64) -> Option<(V3, V3)> {
        let w = &self.w;
        let age = t - self.p.t_hs;
        if !self.room() || age < 0.0 || t > w.away + 0.25 {
            return None;
        }
        let (line, ..) = self.last(self.w.last().1)?;
        let (q, u) = line.at(0.0);
        let v = (age / 0.34).min(1.0);
        let b = (age - 0.34).max(0.0);
        let hop = 1.3 * (1.0 - v * v) + 0.16 * dmath::exp(-6.0 * b) * dmath::sin(20.0 * b).abs();
        let blow = |i: usize| {
            let a = t - w.note(i);
            if (0.0..0.5).contains(&a) {
                dmath::sin(PI * a / 0.5) * (1.0 + 0.3 * dmath::sin(60.0 * a))
            } else {
                0.0
            }
        };
        let gone = 9.0 * (t - w.away).max(0.0);
        let up = 0.34 * (blow(0) + 0.6 * blow(1));
        let tail = world([q[0] - 0.35 * u[0], q[1] - 0.35 * u[1]], 0.13 + hop + gone);
        let bell = world([q[0] + 1.25 * u[0], q[1] + 1.25 * u[1]], 0.36 + hop + up + gone);
        Some((tail, bell))
    }

    fn lost_solids(&self, s: &Scene<'_>, out: &mut Solids<'_>) {
        let t = s.f.t;
        if let Some((line, end, true)) = self.last(t) {
            let (q, u) = line.at(end);
            let thick = lerp(0.42, 0.14, end / line.len().max(0.1));
            let mut m = Mesh::new();
            solid::roll(&mut m, world(q, thick), way([-u[1], u[0]]), thick, HALF, end / thick);
            out.put(&m);
        }
        if let Some((a, b)) = self.left(t) {
            let mut m = Mesh::new();
            solid::trumpet(&mut m, a, b, 0.95);
            out.put(&m);
            let along = |u: f64| super::mesh::lerp(a, b, u);
            let mut m = Mesh::new();
            solid::banner(&mut m, along(0.4), along(0.8), 0.7, [0.0, 0.0, 0.42], 1.0);
            out.put(&m);
        }
    }

    fn lost_stamps(&self, s: &Scene<'_>, out: &mut Vec<(f64, Stamp)>) {
        let (w, t) = (&self.w, s.f.t);
        if let Some((_, bell)) = self.left(t) {
            // two notes that do not get far
            let (c, z) = s.see(bell);
            for i in 0..2 {
                let age = t - w.note(i);
                if !(0.0..1.5).contains(&age) {
                    continue;
                }
                let x = c.0 + (10.0 + 26.0 * age) * if i == 0 { 1.0 } else { -0.7 };
                let y = c.1 - 60.0 * age + 74.0 * age * age;
                let mut q = Stamp::new((x, y - 6.0), 30.0);
                gear::note(
                    &mut q,
                    (x, y.min(c.1 + 20.0)),
                    1.3 * pop(age / 0.12),
                    0.5 * age * if i == 0 { 1.0 } else { -1.0 },
                    LILAC,
                );
                out.push((z - 0.5, q));
            }
        }
        // its feather comes down last, from side to side
        let end = w.feather();
        let from = self.p.t_hs + 0.1;
        if self.room() && t >= from && t < w.away + 0.3 {
            let u = ((t - from) / (end - from)).clamp(0.0, 1.0);
            let sway = dmath::sin(TAU * 2.25 * u) * (1.0 - u);
            let q = self.from();
            let base = world([q[0], q[1]], 0.0);
            let h = 2.5 * (1.0 - u) + 0.05 + 8.0 * (t - w.away).max(0.0);
            let at = [base[0] + 0.55 * sway - 0.35 * u, h, base[2] + 0.45 * u + 0.1];
            let (c, z) = s.see(at);
            let mut m = Stamp::new(c, 62.0);
            Feather {
                at: c,
                k: 1.0,
                side: 1.0,
                th: lerp(-0.4 - 0.7 * sway, 0.32, ss(0.85, 1.0, u)),
                blown: 0.35 * sway + 0.25 * u,
                clasp: true,
            }
            .draw(&mut m);
            out.push((z - 0.2, m));
        }
    }

    /// The two gloves that bring the winner its crown: over the picture's place of its head.
    pub(super) fn bring(&self, s: &Scene<'_>, had: bool) -> Vec<Glove> {
        if self.won {
            return Vec::new();
        }
        let (w, t) = (&self.w, s.f.t);
        let (a, b) = (w.falls(), w.note(2));
        let come = if had { a - 0.35 } else { a };
        if t < come || t > b + 0.75 {
            return Vec::new();
        }
        let st = &s.f.fs[self.p.win];
        let up = match self.wears(t, had) {
            Wears::Crown(px) => px,
            _ => 0.0,
        };
        // (they come with it, or to it, and go up without it)
        let far = if had { 5.0 * (1.0 - ss(come, a, t)) } else { 0.0 };
        let gone = ss(b + 0.12, b + 0.7, t);
        let m = world(st.p, 0.0);
        // (so many pixels a unit is on the picture, straight up)
        let tall = s.on(st.p, 0.0).1 - s.on(st.p, 1.0).1;
        let high = 0.6 + 0.75 + st.lift + up / tall.max(1.0) + far + 5.5 * gone * gone;
        [-1.0, 1.0]
            .into_iter()
            .map(|side| {
                let x = 0.74 + 0.22 * ss(b, b + 0.15, t);
                let at = [m[0] + x * side, high, m[2] + 0.1];
                Glove {
                    at,
                    root: [at[0] + 0.25 * side, at[1] + 6.0, at[2] - 0.2],
                    r: 0.3,
                    holds: None,
                }
            })
            .collect()
    }
}
