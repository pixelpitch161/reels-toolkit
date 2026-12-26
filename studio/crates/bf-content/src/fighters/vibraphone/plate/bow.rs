//! What the Vibraphone does with the plate: it throws the sand, and draws a long bow along the plate's edge, three strokes,
//! each from the frog's end to the tip's, lifted off between two.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;

use super::super::act::Scene;
use super::super::draw::{
    CREAM, DUST, INK, P2, WHITE, along, fill, lerp, lerp_p, line, oval, polar, pop, puff, px, rnd, ss,
};
use super::figure::SIDE;
use super::metal::{GRAIN, SAND};
use super::run::{Run, THROW, TOUCH};
use super::sand::GRAINS;

/// The bow: its length, and how thick it is with its hair, its gap and its stick (pixels).
const LONG: f64 = 128.0;
const HAIR: f64 = 3.0;
const GAP: f64 = 4.0;
const STICK: f64 = 5.0;
const WOOD: [V3; 3] = [[214.0, 118.0, 70.0], [158.0, 66.0, 40.0], [92.0, 34.0, 28.0]];
/// How far from the frog the plate's edge is under the bow when a stroke begins, and when it ends.
const FROM: f64 = 26.0;
const TO: f64 = 102.0;

/// The bow as it is held: its frog's end, which way it points from there, and how much of it is out (0 to 1).
#[derive(Clone, Copy, Debug)]
pub(super) struct Bow {
    frog: P2,
    th: f64,
    out: f64,
    /// It lies on the plate's edge and moves.
    pub(super) sounds: bool,
}

impl Run {
    /// Where the bow is at `t`.
    pub(super) fn bow(&self, s: &Scene<'_>, t: f64) -> Option<Bow> {
        let beat = self.beat;
        let me = s.me_px();
        let edge = px(s.cam(), TOUCH, 0.06);
        // the line it is drawn along: nearly upright, its hair on the edge
        let lean = PI / 2.0 + 0.07;
        let on = |from: f64| {
            let p = polar((edge.0 - 2.0, edge.1), lean, -from);
            (p.0, p.1)
        };
        // behind its ball, where it comes from and goes back to
        let away = Bow {
            frog: (me.0 + 4.0, me.1 + 6.0),
            th: -PI / 2.0 + 0.35,
            out: 0.0,
            sounds: false,
        };
        let first = self.bows.first().map_or(self.b(1.5), |b| b.t);
        let last = self.heaves.last().map_or(first, |h| h.t);
        let put_away = if self.heaves.len() == 3 {
            last + 0.75 * beat
        } else {
            self.out
        };
        if t < self.b(0.95) || t >= put_away + 0.6 * beat {
            return None;
        }
        let ready = |from: f64, off: f64| Bow {
            frog: (on(from).0 - off, on(from).1),
            th: lean,
            out: 1.0,
            sounds: false,
        };
        let turn = |a: Bow, b: Bow, u: f64| Bow {
            frog: lerp_p(a.frog, b.frog, u),
            th: lerp(a.th, b.th, u),
            out: lerp(a.out, b.out, u.min(1.0)),
            sounds: false,
        };
        if t >= put_away {
            let u = ss(put_away, put_away + 0.6 * beat, t);
            return Some(turn(self.resting(&ready, put_away), away, u));
        }
        if t < first {
            let u = ((t - self.b(0.95)) / (first - self.b(0.95)).max(1e-6)).clamp(0.0, 1.0);
            return Some(turn(away, ready(FROM, 0.0), pop(u)));
        }
        Some(self.resting(&ready, t))
    }

    /// The bow from the first stroke on.
    fn resting(&self, ready: &dyn Fn(f64, f64) -> Bow, t: f64) -> Bow {
        let Some(i) = self.bows.partition_point(|b| b.t <= t).checked_sub(1) else {
            return ready(FROM, 0.0);
        };
        let b = &self.bows[i];
        let u = ((t - b.t) / (b.heave - b.t).max(1e-6)).clamp(0.0, 1.0);
        // it bites, then it is drawn evenly
        let from = |u: f64| lerp(FROM, TO, 0.85 * u + 0.15 * u * u);
        if let Some(slip) = self.slip(i).filter(|&sl| t >= sl) {
            // it skids off the edge: down, out, and it trembles there
            let at = ((slip - b.t) / (b.heave - b.t).max(1e-6)).clamp(0.0, 1.0);
            let age = t - slip;
            let v = 1.0 - dmath::exp(-14.0 * age);
            let mut r = ready(lerp(from(at), 70.0, v), 5.0 * v);
            r.th += 0.42 * v + 0.16 * dmath::exp(-5.0 * age) * dmath::sin(TAU * 6.0 * age);
            return self.back(ready, r, i, t);
        }
        if u < 1.0 {
            let mut r = ready(from(u), 0.0);
            r.sounds = true;
            return r;
        }
        self.back(ready, ready(TO, 0.0), i, t)
    }

    /// Lifted off after stroke `i` and carried back to where the next one begins.
    fn back(&self, ready: &dyn Fn(f64, f64) -> Bow, from: Bow, i: usize, t: f64) -> Bow {
        let b = &self.bows[i];
        let next = self.bows.get(i + 1).map_or(b.heave + 0.7 * self.beat, |n| n.t);
        let t0 = b.heave + 0.1 * self.beat;
        let u = ss(t0, next, t);
        let to = ready(FROM, 0.0);
        let p = lerp_p(from.frog, to.frog, u);
        Bow {
            frog: (p.0 - 13.0 * dmath::sin(PI * u), p.1),
            th: lerp(from.th, to.th, u) + 0.1 * dmath::sin(PI * u),
            out: 1.0,
            sounds: false,
        }
    }

    /// The dust along the ropes where the sheet has knocked against them.
    pub(super) fn draw_knock(&self, s: &Scene<'_>, arr: &mut Img<f32>, t: f64) {
        const LIFE: f64 = 0.42;
        let u = (t - self.here) / LIFE;
        if !(0.0..1.0).contains(&u) || t >= self.out {
            return;
        }
        for i in 0..11u64 {
            let x = -2.9 + 0.58 * i as f64 + 0.3 * (rnd(i, 71) - 0.5);
            let go = 1.0 - (1.0 - u) * (1.0 - u);
            let c = px(
                s.cam(),
                [x, SIDE - 0.05 + 0.35 * go],
                0.12 + 0.55 * go * (0.5 + rnd(i, 72)),
            );
            puff(
                arr,
                c,
                (3.4 + 3.0 * rnd(i, 73)) * (1.0 - 0.75 * u * u),
                DUST,
                1.0 - u * u,
            );
        }
    }

    /// The dust that the hair leaves on the plate's edge.
    pub(super) fn draw_rosin(&self, s: &Scene<'_>, arr: &mut Img<f32>, t: f64) {
        let Some((i, u)) = self.bowing(t) else { return };
        let c = px(s.cam(), TOUCH, 0.06);
        let age = t - self.bows[i].t;
        for j in 0..7u64 {
            let life = 0.32;
            let n = (age / life - j as f64 / 7.0).floor();
            let v = age / life - j as f64 / 7.0 - n;
            if n < 0.0 {
                continue;
            }
            let r = 40 * n as u64 + 7 * j + 300 * i as u64;
            let p = (
                c.0 + 3.0 + (4.0 + 15.0 * rnd(r, 1)) * v,
                c.1 - 2.0 - (6.0 + 16.0 * rnd(r, 2)) * v + 9.0 * v * v,
            );
            puff(
                arr,
                p,
                (1.6 + 1.8 * rnd(r, 3)) * (1.0 - 0.6 * v),
                SAND[0],
                (1.0 - v) * u.min(0.2) * 5.0,
            );
        }
    }

    /// The sand on its way from its hand, over everybody's head.
    pub(super) fn draw_throw(&self, s: &Scene<'_>, arr: &mut Img<f32>, t: f64) {
        let Some(leg) = self.sand.legs.first() else { return };
        if !(self.b(THROW)..self.b(THROW) + 0.65).contains(&t) || self.sand.legs.get(1).is_some_and(|l| t >= l.t0) {
            return;
        }
        let eye = super::metal::Eye::new(s.cam());
        for i in 0..GRAINS {
            let g = leg.at(i, t);
            if g.there || g.h <= 0.12 {
                continue;
            }
            let q = eye.px(g.p, g.h);
            let (x, y) = (q.0.floor() as i64, q.1.floor() as i64);
            let col = if i.is_multiple_of(3) { SAND[1] } else { GRAIN };
            let wide = i64::from(i.is_multiple_of(2));
            for d in 0..=wide {
                super::super::draw::put(arr, x + d, y, col, 1.0);
                super::super::draw::put(arr, x + d, y + 1, SAND[2], 0.8);
            }
        }
    }
}

impl Bow {
    pub(super) fn draw(&self, arr: &mut Img<f32>) {
        if self.out < 0.05 {
            return;
        }
        let long = LONG * self.out.min(1.0);
        let (f, th) = (self.frog, self.th);
        let tip = polar(f, th, long);
        // its hair on the side of the plate (to the right as it hangs), its stick on the other
        let side = (dmath::sin(th), -dmath::cos(th));
        let at = |along: f64, out: f64| {
            let p = polar(f, th, along);
            (p.0 + side.0 * out, p.1 + side.1 * out)
        };
        let w = HAIR + GAP + STICK;
        let hair = w / 2.0 - HAIR / 2.0;
        let wood = -(w / 2.0 - STICK / 2.0);
        // the stick bends towards the hair in its middle
        const N: usize = 8;
        let bend = |u: f64| wood + 1.7 * dmath::sin(PI * u);
        let stick: Vec<P2> = (0..=N)
            .map(|i| {
                let u = i as f64 / N as f64;
                at(long * u, bend(u))
            })
            .collect();
        for q in stick.windows(2) {
            line(arr, q[0], q[1], STICK + 2.0, INK, 1.0);
        }
        line(arr, at(4.0, hair), at(long - 2.0, hair), HAIR + 2.0, INK, 1.0);
        // the tip's head and the frog, black, with a white eye
        let head = [
            at(long - 7.0, wood - 3.0),
            at(long + 4.0, wood - 2.0),
            at(long + 3.0, hair + 3.0),
            at(long - 3.0, hair + 3.0),
        ];
        fill(arr, &head, INK, 1.0);
        for q in stick.windows(2) {
            along(q[0], q[1], STICK, |x, y, _, s| {
                let col = if s > 0.3 {
                    WOOD[0]
                } else if s > -0.4 {
                    WOOD[1]
                } else {
                    WOOD[2]
                };
                super::super::draw::put(arr, x, y, col, 1.0);
            });
        }
        line(arr, at(5.0, hair), at(long - 3.0, hair), HAIR, CREAM, 1.0);
        let frog = [
            at(3.0, wood - 1.0),
            at(19.0, wood - 1.0),
            at(19.0, hair + 3.5),
            at(3.0, hair + 3.5),
        ];
        fill(arr, &frog, INK, 1.0);
        let inner = [
            at(5.0, wood + 1.0),
            at(17.0, wood + 1.0),
            at(17.0, hair + 1.5),
            at(5.0, hair + 1.5),
        ];
        fill(arr, &inner, [66.0, 52.0, 64.0], 1.0);
        oval(arr, at(11.0, 0.6), 2.4, 2.4, WHITE, 1.0);
        // its button
        line(arr, at(-3.0, wood), at(2.0, wood), 5.0, INK, 1.0);
        line(arr, at(-2.0, wood), at(1.0, wood), 3.0, [232.0, 196.0, 110.0], 1.0);
        oval(
            arr,
            (tip.0 + side.0 * hair, tip.1 + side.1 * hair),
            1.6,
            1.6,
            CREAM,
            1.0,
        );
    }
}
