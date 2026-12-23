//! What a viewer remembers of a match, counted off its record ([`Moments::of`]): the turns that did nothing, the shots
//! that hurt two balls or popped two, a side that was behind and came back, how big the last blow was. The search picks
//! the best story by these counts (bf-story's Bar Fight verdict) and `examples/tune.rs` prints them over many matches, so
//! both mean the same thing by them.
//!
//! What a shot did counts in its own turn, wherever and whenever it landed: damage left on a ball counts in the turn of
//! the shot that left it.

use crate::Side;
use crate::kit::Level;
use crate::record::{Match, Play};

/// What one turn's shot did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// Its turn's place in [`Match::turns`].
    pub turn: usize,
    /// Whose it was.
    pub side: Side,
    /// The level of the special it was, `None` for the fighter's normal attack.
    pub special: Option<Level>,
    /// The HP it took off the other side, what it left to go off later included.
    pub dealt: f64,
    /// How many balls of the other side it hurt in its own turn.
    pub balls: usize,
    /// How many balls of the other side it popped in its own turn.
    pub pops: usize,
    /// How many balls of the other side were in when it was fired.
    pub standing: usize,
    /// The eighth of its hit bar its last blow landed on, 0 to 7; 0 where it hit nobody.
    pub last_slot: u8,
    /// Whether the first enemy ball it hit was the one the side's last shot that hit hit first: asked only where that
    /// ball was still in and not the only one.
    pub stayed: Option<bool>,
}

impl Shot {
    /// Whether it did no damage at all.
    pub fn empty(&self) -> bool {
        self.dealt <= 0.0
    }

    /// Whether it hurt two balls or more, where two or more were in.
    pub fn wide(&self) -> bool {
        self.standing > 1 && self.balls > 1
    }
}

/// What a viewer remembers of a match: see the module's notes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moments {
    /// Every turn's shot, in order: a turn nobody shot in has none.
    pub shots: Vec<Shot>,
    /// When the first ball popped.
    pub first_pop: Option<f64>,
    /// By how many balls the winner was once behind; 0 where nobody won.
    pub behind: usize,
    /// How often the lead in balls went from one side to the other: taking it first is no change, and an even count
    /// leaves it where it was.
    pub ball_leads: usize,
    /// What the blow that made the K.O. was worth ([`crate::Hit::full`]); 0 with no K.O.
    pub ko_number: f64,
    /// Whether that blow was a special's.
    pub ko_by_special: bool,
    /// The most often a side fired the same special.
    pub same_special: usize,
}

impl Moments {
    /// The moments of the match `m`.
    pub fn of(m: &Match) -> Moments {
        let mut out = Moments::default();
        let mut hp: Vec<f64> = m.balls.iter().map(|b| b.hp0).collect();
        let standing = |hp: &[f64], side: Side| {
            (m.balls.iter().zip(hp))
                .filter(|(b, h)| b.side == side && **h > 0.0)
                .count()
        };
        // the shot of each turn, as far as it is known: damage left on a ball is added when it goes off
        let mut shots: Vec<Option<Shot>> = vec![None; m.turns.len()];
        let mut fired = [[0; 3]; 2];
        let mut hunted: [Option<usize>; 2] = [None; 2];
        let mut most: Option<Side> = None;
        let mut worst = [0; 2];
        for (k, turn) in m.turns.iter().enumerate() {
            let mut now = Shot {
                turn: k,
                side: turn.side,
                special: match &turn.play {
                    Play::Special { level, .. } => Some(*level),
                    _ => None,
                },
                dealt: 0.0,
                balls: 0,
                pops: 0,
                standing: standing(&hp, turn.side.other()),
                last_slot: 0,
                stayed: None,
            };
            let mut hurt: Vec<usize> = Vec::new();
            for h in &turn.hits {
                let own = h.from_turn == turn.n;
                hp[h.ball] -= h.damage;
                if h.popped {
                    hp[h.ball] = 0.0;
                    out.first_pop = out.first_pop.or(Some(h.t));
                }
                if own {
                    now.last_slot = now.last_slot.max(slot_of(m, turn.t_one, h.t));
                    if !h.friendly {
                        now.dealt += h.damage;
                        now.pops += usize::from(h.popped);
                        if h.damage > 0.0 && !hurt.contains(&h.ball) {
                            hurt.push(h.ball);
                        }
                    }
                } else {
                    // (it goes off before anybody shoots)
                    if let Some(left) = &mut shots[h.from_turn as usize - 1]
                        && !h.friendly
                    {
                        left.dealt += h.damage;
                    }
                    now.standing = standing(&hp, turn.side.other());
                }
                let sides = [Side::A, Side::B].map(|s| standing(&hp, s));
                for s in [Side::A, Side::B] {
                    let (mine, theirs) = (sides[s.index()], sides[s.other().index()]);
                    worst[s.index()] = worst[s.index()].max(theirs.saturating_sub(mine));
                    if mine > theirs && most != Some(s) {
                        out.ball_leads += usize::from(most.is_some());
                        most = Some(s);
                    }
                }
            }
            now.balls = hurt.len();
            let mine = turn.side.index();
            if let (Some(&first), true) = (hurt.first(), now.standing > 1) {
                now.stayed = hunted[mine].map(|b| b == first);
            }
            hunted[mine] = hurt.first().copied().or(hunted[mine]);
            // what the turn gave back counts from its end
            if turn.hp.len() == hp.len() {
                hp.copy_from_slice(&turn.hp);
            }
            for hunt in &mut hunted {
                *hunt = hunt.filter(|&b| hp[b] > 0.0);
            }
            if turn.ball.is_some() {
                shots[k] = Some(now);
            }
            if let Some(level) = now.special {
                fired[mine][level as usize] += 1;
            }
        }
        out.same_special = fired.iter().flatten().copied().max().unwrap_or(0);
        if let (Some(winner), Some(last)) = (m.winner, m.turns.last()) {
            out.behind = worst[winner.index()];
            if let Some(ko) = last.hits.iter().rfind(|h| h.popped && m.balls[h.ball].side != winner) {
                out.ko_number = ko.full;
                out.ko_by_special = shots[ko.from_turn as usize - 1].is_some_and(|s| s.special.is_some());
            }
        }
        out.shots = shots.into_iter().flatten().collect();
        out
    }

    /// The turns whose shot did no damage.
    pub fn empty(&self) -> usize {
        self.shots.iter().filter(|s| s.empty()).count()
    }

    /// The specials that hurt nobody.
    pub fn wasted(&self) -> usize {
        self.shots.iter().filter(|s| s.empty() && s.special.is_some()).count()
    }

    /// The turns that hurt two balls or more.
    pub fn wide(&self) -> usize {
        self.shots.iter().filter(|s| s.wide()).count()
    }

    /// Whether one shot popped two balls.
    pub fn double_pop(&self) -> bool {
        self.shots.iter().any(|s| s.pops > 1)
    }
}

/// The eighth of the hit bar whose one is `t_one` that `t` lies on.
fn slot_of(m: &Match, t_one: f64, t: f64) -> u8 {
    ((t - t_one) / (m.clock.bar / 8.0)).round().clamp(0.0, 7.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::kit;
    use crate::setup::Setup;
    use crate::time::clock_at;
    use bf_core::fightfile::BarSettings;

    /// The moments of the engine's own matches add up: every shot that landed has its damage once, a match with a K.O.
    /// has a number for it no smaller than what the last ball had, and the shots are the turns somebody shot in.
    #[test]
    fn moments_add_up() {
        for (k, (a, b)) in [("TRUMPET", "TUBA"), ("OBOE", "DRUMS"), ("BASS CLARINET", "HORN")]
            .into_iter()
            .enumerate()
        {
            for seed in 0..20 {
                let setup = Setup {
                    names: [a.to_string(), b.to_string()],
                    kits: [kit(a).expect(a), kit(b).expect(b)],
                    bar: BarSettings::DEFAULT,
                    clock: clock_at(118.0),
                    handicap: [1.0, 1.0],
                    dmg_scale: 1.0,
                    seed: 100 * k as u64 + seed,
                };
                let m = crate::run(&setup, false);
                let got = Moments::of(&m);
                assert_eq!(got.shots.len(), m.turns.iter().filter(|t| t.ball.is_some()).count());
                let dealt: f64 = got.shots.iter().map(|s| s.dealt).sum();
                let hits = m.turns.iter().flat_map(|t| &t.hits);
                let all: f64 = hits.clone().filter(|h| !h.friendly).map(|h| h.damage).sum();
                assert!((dealt - all).abs() < 1e-6, "{dealt} of {all}");
                let last = hits.last().expect("a hit");
                assert_eq!(got.ko_number, if m.winner.is_some() { last.full } else { 0.0 });
                assert!(got.ko_number >= if m.winner.is_some() { last.damage } else { 0.0 });
                assert!(got.wasted() <= got.empty() && got.empty() <= got.shots.len());
                assert_eq!(got.double_pop(), got.shots.iter().any(|s| s.pops == 2 || s.pops == 3));
            }
        }
    }
}
