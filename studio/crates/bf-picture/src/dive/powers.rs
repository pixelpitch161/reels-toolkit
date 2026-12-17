//! The powers and the specials as they strike. For now one plain look stands in for every power shape and every
//! special form (Task 15's second part draws each fighter's own power, KA2, and each form's own picture): a burst
//! round the mover as it strikes, bigger and in its own colour for a special, and a streak to each fighter it
//! pushes, red when it pushes its own teammate (CO2). No words.

use bf_stagedive::power::What;
use bf_stagedive::record::{Match, TurnPlay};
use bf_stagedive::stage::Sq;

use super::fighters::{FRIENDLY, Fighters, flash};
use super::pen::Pen;
use super::stage::{Geo, mix};
use crate::camera::V3;

const WHITE: V3 = [255.0, 255.0, 255.0];

/// A strike: the mover, when, and whether it is a special.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Strike {
    who: usize,
    t: f64,
    special: bool,
}

/// A push from the mover to the square its target stood on as it was hit.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Streak {
    by: usize,
    to: Sq,
    t: f64,
    friendly: bool,
}

/// The powers' strikes over the whole match, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Powers {
    geo: Geo,
    strikes: Vec<Strike>,
    streaks: Vec<Streak>,
}

impl Powers {
    /// The strikes in the recorded match `m` on the stage `geo`.
    pub fn new(m: &Match, geo: &Geo) -> Powers {
        let mut strikes = Vec::new();
        let mut streaks = Vec::new();
        for turn in &m.turns {
            let Some(mover) = turn.mover else { continue };
            let special = matches!(turn.play, TurnPlay::Special { .. });
            if !matches!(turn.play, TurnPlay::Move | TurnPlay::Special { .. } | TurnPlay::Nobody) {
                continue;
            }
            let mut times: Vec<f64> = turn.events.iter().map(|e| e.t_strike).collect();
            times.sort_by(f64::total_cmp);
            times.dedup();
            if times.is_empty() {
                times.push(turn.t_one);
            }
            strikes.extend(times.into_iter().map(|t| Strike { who: mover, t, special }));
            let side = m.fighters[mover].side;
            for e in &turn.events {
                if let What::Moved(mv) | What::Thrown(mv) = &e.what {
                    if mv.who == mover {
                        continue;
                    }
                    if let Some(&to) = mv.path.first() {
                        streaks.push(Streak {
                            by: mover,
                            to,
                            t: e.t_strike,
                            friendly: m.fighters.get(mv.who).is_some_and(|f| f.side == side),
                        });
                    }
                }
            }
        }
        Powers {
            geo: *geo,
            strikes,
            streaks,
        }
    }

    /// The strikes at `t`, round the fighters in `fighters`; `colors` and `rings` by fighter.
    pub fn draw(&self, pen: &mut Pen, t: f64, fighters: &Fighters, colors: &[V3], rings: &[V3]) {
        let k = self.geo.k();
        let col = |f: usize, of: &[V3]| of.get(f).copied().unwrap_or([200.0; 3]);
        for s in &self.strikes {
            let f = flash(t, s.t, if s.special { 0.4 } else { 0.25 });
            if f <= 0.0 {
                continue;
            }
            let Some((c, r)) = fighters.ball(s.who, t) else {
                continue;
            };
            let (grow, c0) = if s.special {
                (22.0, col(s.who, colors))
            } else {
                (12.0, col(s.who, rings))
            };
            pen.ring(c, r + (6.0 + grow * (1.0 - f)) * k, 3.0 * k, mix(c0, WHITE, 0.3), f);
        }
        for s in &self.streaks {
            let f = flash(t, s.t, 0.25);
            if f <= 0.0 {
                continue;
            }
            let Some((from, _)) = fighters.ball(s.by, t) else {
                continue;
            };
            let to = self.geo.ball_at(f64::from(s.to.c), f64::from(s.to.r));
            let c = if s.friendly {
                FRIENDLY
            } else {
                mix(col(s.by, rings), WHITE, 0.4)
            };
            pen.line(from, to, 5.0 * k * f, c, 0.85 * f);
            pen.disc(to, 7.0 * k * (1.0 + (1.0 - f)), c, 0.5 * f);
        }
    }
}
