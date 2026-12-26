//! The winners' show: from the K.O. until the line-up takes them back, the lamps cross on the winners, a pool of light in
//! their ring's colour lies round each, light and dust run out over the boards where a hop lands ([`super::life`]), and a
//! few sparkles rise in the beams. The rest of the stage goes dark ([`super::show::ShowNow::win`]).

use bf_core::dmath;
use bf_dive::record::Match;

use super::air::P3;
use super::fighters::Fighters;
use super::fx::{Fx, bump, up};
use super::pen::mix;
use crate::bold::px::rnd;
use crate::camera::V3;

/// How long a landing's ring of light runs, seconds, how far (floor units), and how long its dust hangs.
const RING: (f64, f64) = (0.42, 88.0);
const DUST_S: f64 = 0.5;
/// The sparkles in the air, and how long each rises, seconds.
const SPARKLES: u64 = 16;
const RISE: f64 = 2.6;

/// The winners' show over the match, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Victory {
    /// The floor points the winners stand on, from left to right.
    pub at: Vec<(f64, f64)>,
    /// Their ring's colour.
    pub rgb: V3,
    /// When the lights turn to them, from when until when, and back.
    turns: [f64; 4],
}

/// A sparkle of light in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glint {
    /// Where.
    pub at: P3,
    /// Its points' length, pixels.
    pub r: f64,
    /// Its colour and how bright it is, 0 to 1.
    pub col: V3,
    pub k: f64,
}

impl Victory {
    /// The show for the winners of `m` as `fighters` dance, in their `rings`' colour, from `ko` on, when the last knock-out is
    /// seen to land; none where nobody does.
    pub fn new(m: &Match, ko: Option<f64>, fighters: &Fighters, rings: &[V3]) -> Option<Victory> {
        let (who, _) = fighters.life().winners()?;
        let ko = ko.filter(|_| m.winner.is_some())?;
        let (bar, beat) = (m.clock.bar, m.clock.beat());
        let last = (f64::from(m.clock.bars) - 1.0) * bar;
        let full = f64::from(m.clock.victory(m.t_ko()?)) * bar;
        Some(Victory {
            at: who.iter().map(|w| w.1).collect(),
            rgb: rings.get(who.first()?.0).copied().unwrap_or([255.0, 214.0, 90.0]),
            turns: [ko + 0.3, full.max(ko + 1.0), last - 0.5 * beat, last + 1.2 * beat],
        })
    }

    /// How far the show has turned to the winners at `t`, 0 to 1.
    pub fn on(&self, t: f64) -> f64 {
        let soft = |a: f64, b: f64| {
            let u = ((t - a) / (b - a)).clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let [a, b, c, d] = self.turns;
        soft(a, b) * (1.0 - soft(c, d))
    }

    /// The light on the boards: a pool round each winner, and where one has just landed a ring of light and its dust.
    pub fn draw(&self, fx: &mut Fx, t: f64, fighters: &Fighters) {
        let k = self.on(t);
        if k <= 0.0 {
            return;
        }
        for &at in &self.at {
            fx.pool(at, 112.0, mix(self.rgb, [255.0, 244.0, 220.0], 0.4), 0.7 * k);
        }
        for (i, (at, age, hard)) in fighters.life().landings(t, DUST_S).into_iter().enumerate() {
            // (from under the ball's own ring outward)
            fx.shock(at, RING.1 * (0.6 + 0.4 * hard), 0.25 + 0.75 * age / RING.0, self.rgb);
            if hard > 0.8 {
                let seed = 0x7a + i as u64 + (at.0 + 3.0 * at.1) as u64 + ((t - age) * 8.0).round() as u64;
                fx.dust(at, 58.0, 0.12 + 0.88 * age / DUST_S, seed);
            }
        }
    }

    /// The sparkles that rise in the beams at `t`.
    pub fn glints(&self, t: f64) -> Vec<Glint> {
        let k = self.on(t);
        if k <= 0.0 || self.at.is_empty() {
            return Vec::new();
        }
        (0..SPARKLES)
            .map(|i| {
                let turn = t / RISE + rnd(901, i);
                let (n, u) = (turn.floor() as u64, turn - turn.floor());
                let r = |c: u64| rnd(911 + c, i + 31 * n);
                let by = self.at[(i as usize) % self.at.len()];
                let (an, far) = (dmath::TAU * r(0), 55.0 + 110.0 * r(1));
                let sway = 9.0 * dmath::sin(dmath::TAU * (1.5 * u + r(2)));
                let at = (by.0 + far * dmath::cos(an) + sway, by.1 + 0.7 * far * dmath::sin(an));
                let blink = 0.65 + 0.35 * dmath::sin(dmath::TAU * (4.0 * u + r(3)));
                Glint {
                    at: up(at, 6.0 + (130.0 + 60.0 * r(4)) * u),
                    r: 3.0 + (3.6 * r(5)).floor(),
                    col: mix(self.rgb, [255.0, 240.0, 206.0], 0.45),
                    k: k * bump(u) * blink,
                }
            })
            .collect()
    }
}
