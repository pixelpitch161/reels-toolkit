//! The honours the enemy wears, from the moment it gets them to the end of the fight: the feather, the medals, the helmet, the sash,
//! the crown. The grander it looks, the nearer it is to the K.O.

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::act::Scene;
use super::gear::{self, Feather, Head};
use super::kit::{lerp, pop, px, ss};
use super::stamp::Stamp;

/// What is worn, by the engine's numbers.
const PLUME: i64 = 0;
const MEDAL: i64 = 1;
const HELMET: i64 = 2;
const SASH: i64 = 3;
const CROWN: i64 = 4;
/// What of it is there to be seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Wears {
    AsGiven,
    Nothing,
    /// With the crown this many pixels over its head, whether it has been given one or not.
    Crown(f64),
    /// All of it flies up, this many pixels.
    Flies(f64),
}

/// How many medals fit on it.
const MEDALS: usize = 5;

#[derive(Clone, Debug, Default)]
pub(super) struct Worn {
    /// When each was given: which, when.
    all: Vec<(i64, f64)>,
}

impl Worn {
    pub(super) fn read(&mut self, e: &Event) {
        if e.kind == "tp_honour" {
            self.all.push((e.i(3), e.t));
        }
    }

    /// When the first of these was given, if it has been by `t`.
    fn since(&self, what: i64, t: f64) -> Option<f64> {
        self.all.iter().find(|a| a.0 == what && a.1 <= t).map(|a| a.1)
    }

    /// Whether the crown is on its head at `t`.
    pub(super) fn crowned(&self, t: f64) -> bool {
        self.since(CROWN, t).is_some()
    }

    /// All of it on the ball `st`, as of `t`.
    pub(super) fn draw(&self, s: &Scene<'_>, st: &BallState, t: f64, turn: f64, wears: Wears) -> Option<Stamp> {
        let (over, off) = match wears {
            Wears::Nothing => return None,
            Wears::AsGiven => (None, 0.0),
            Wears::Crown(up) => (Some(up), 0.0),
            Wears::Flies(up) => (None, up),
        };
        if !st.vis || st.scale < 0.3 || over.is_none() && self.all.iter().all(|a| a.1 > t) {
            return None;
        }
        let cam = s.cam();
        let r = s.ball_r(st.p) * st.scale;
        let (sx, sy) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        // (a ball is squashed about its foot)
        let c = px(cam, st.p, R + st.lift);
        let c = (c.0, c.1 + r * (1.0 - sy) - off);
        // what it wears turns with it a little, not all the way round: it stays readable
        let lean = 0.35 * dmath::sin(turn);
        let h = Head {
            c,
            rx: r * sx,
            ry: r * sy,
            th: lean,
        };
        let mut out = Stamp::new(c, 2.6 * r + 24.0 + over.unwrap_or(0.0));
        if let Some(t0) = self.since(SASH, t) {
            if t - t0 > 0.02 {
                gear::sash(&mut out, &h);
            }
        }
        // (one that still hangs over its head does not hide what is on it)
        let crowned = self
            .since(CROWN, t)
            .or_else(|| over.filter(|up| *up < 6.0).map(|_| t - 1.0));
        let helmet = self.since(HELMET, t);
        let swing = 0.12 * dmath::sin(5.0 * t) + 0.5 * lean;
        let medals: Vec<f64> = self
            .all
            .iter()
            .filter(|a| a.0 == MEDAL && a.1 <= t)
            .map(|a| a.1)
            .collect();
        for (i, t0) in medals.iter().take(MEDALS).enumerate() {
            gear::medal(&mut out, &h, i, t - t0, swing);
        }
        let top = |up: f64| {
            let (co, si) = (dmath::cos(lean), dmath::sin(lean));
            (c.0 + up * r * sy * si, c.1 - up * r * sy * co)
        };
        if let (Some(t0), None) = (self.since(PLUME, t), crowned) {
            let age = t - t0;
            let k = 0.78 * pop(age / 0.22);
            let f = Feather {
                at: top(if helmet.is_some() { 1.08 } else { 0.98 }),
                k,
                side: 1.0,
                th: lean + 0.1 * dmath::sin(3.1 * t),
                blown: 0.16 * dmath::sin(4.3 * t) + 0.9 * dmath::exp(-4.0 * age) * dmath::sin(13.0 * age),
                clasp: true,
            };
            f.draw(&mut out);
        }
        if let (Some(t0), None) = (helmet, crowned) {
            // it falls on its head, and the visor falls shut after it
            let age = t - t0;
            let drop = 34.0 * (1.0 - ss(0.0, 0.14, age));
            let open = 1.0
                - ss(0.32, 0.4, age)
                    * (1.0 - 0.25 * dmath::exp(-9.0 * (age - 0.4).max(0.0)) * dmath::cos(30.0 * age).abs());
            let up = Head {
                c: (h.c.0, h.c.1 - drop),
                ..h
            };
            gear::helmet(&mut out, &up, open.clamp(0.0, 1.0));
        }
        if let Some(age) = over.map(|_| 1.0).or_else(|| crowned.map(|t0| t - t0)) {
            // (it is as wide as the ball, and sits a little deep)
            let k = lerp(1.35, 1.0, ss(0.0, 0.12, age)) + 0.12 * dmath::exp(-8.0 * age) * dmath::sin(30.0 * age);
            let foot = top(0.42);
            let foot = (foot.0, foot.1 - over.unwrap_or(0.0));
            gear::crown(
                &mut out,
                foot,
                1.02 * r * sx * k,
                1.12 * r * lerp(1.0, sy, 0.5) / k,
                lean,
            );
        }
        Some(out)
    }
}
