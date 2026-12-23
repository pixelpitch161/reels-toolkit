//! Playing a whole fight from a set-up and a seed.
//!
//! One at a time, side by side in turns: a fighter makes up its mind, walks, and hits on the big beat. The seed decides
//! who starts, how hard every hit lands (up to 8 % either way), and a little of what everybody likes to do.

use bf_core::rng::Generator;

use crate::clock::{LV2_AT, LV3_AT, VIDEO};
use crate::kit::Slot;
use crate::luck::Luck;
use crate::moves::Act;
use crate::record::{Cause, Event, FighterInfo, Match, Out, Play, Turn, What};
use crate::setup::Setup;
use crate::state::{Fight, HEADS, Snapshot};
use crate::tape::Tape;

/// The numbers of the turns that matter to a whole fight ([`Turn::n`]).
#[derive(Clone, Copy, Debug)]
struct Times {
    /// The first one that may play an LV2.
    lv2: u32,
    /// The first one that may play an LV3.
    lv3: u32,
    /// The last one there is time for.
    last: u32,
}

/// Plays a whole fight. The same set-up always gives the same match.
pub fn run(setup: &Setup) -> Match {
    let mut rng = Generator::new(setup.seed);
    let order = rng.permutation(setup.sides.len());
    let clock = &setup.clock;
    let times = Times {
        lv2: clock.first_turn(LV2_AT),
        lv3: clock.first_turn(LV3_AT),
        last: (1..)
            .take_while(|&n| clock.t_hit(n) <= VIDEO + 1e-9)
            .last()
            .unwrap_or(1),
    };
    let order = order.into_iter().map(|side| side as u8).collect();
    Game::new(setup, order, times, Box::new(rng)).play()
}

/// A fight, and what is remembered from turn to turn.
struct Game<'a> {
    setup: &'a Setup,
    fight: Fight,
    times: Times,
    /// The sides in the order they take turns.
    order: Vec<u8>,
    /// Who of every side had the last turn.
    last: Vec<Option<usize>>,
    /// Whether the last turn of every side was an LV2 or LV3: then the next one is a normal hit, or LOW.
    special: Vec<bool>,
    /// Who did nobody any harm on its last turn.
    bold: [bool; HEADS],
    /// Every special played, in order.
    played: Vec<(usize, Slot)>,
    /// How everybody stood before every turn.
    stood: Vec<Snapshot>,
    turns: Vec<Turn>,
}

impl<'a> Game<'a> {
    fn new(setup: &'a Setup, order: Vec<u8>, times: Times, luck: Box<dyn Luck>) -> Game<'a> {
        Game {
            setup,
            fight: Fight::new(setup, Tape::new(luck)),
            times,
            last: vec![None; order.len()],
            special: vec![false; order.len()],
            order,
            bold: [false; HEADS],
            played: Vec::new(),
            stood: Vec::new(),
            turns: Vec::new(),
        }
    }

    /// Plays all of it, turn by turn.
    fn play(mut self) -> Match {
        let (mut n, mut place) = (1, 0);
        while n <= self.times.last && self.winner().is_none() && self.fight.living().first().is_some() {
            let side = self.order[place % self.order.len()];
            place += 1;
            let Some(me) = self.whose_turn(side) else { continue };
            if self.turn(me, n) {
                n += 1;
            }
        }
        self.record()
    }

    /// The last side standing.
    fn winner(&self) -> Option<u8> {
        let living = self.fight.living();
        let first = living.first()?;
        let alone = living.into_iter().all(|v| !self.fight.against(first, v));
        alone.then(|| self.fight.field.side[first])
    }

    /// The next one of a side after the one who had its last turn.
    fn whose_turn(&mut self, side: u8) -> Option<usize> {
        let its = self.fight.living().only(|v| self.fight.field.side[v] == side);
        let last = &mut self.last[usize::from(side)];
        let next = its.into_iter().find(|&v| last.is_some_and(|l| v > l)).or(its.first())?;
        *last = Some(next);
        Some(next)
    }

    /// The turn of `me`, with the hit of number `n`; whether it took its bar.
    fn turn(&mut self, me: usize, n: u32) -> bool {
        let fight = &mut self.fight;
        let hit = 4.0 * f64::from(n);
        fight.now.sn += 1;
        // A round ago it was the same one's turn, or nearly.
        let round = fight.living().len();
        self.stood.push(fight.snapshot());
        fight.now.before = self.stood[self.stood.len().saturating_sub(1 + round)];
        fight.set_time(hit - 3.0);
        for (slot, first) in [(Slot::Lv2, self.times.lv2), (Slot::Lv3, self.times.lv3)] {
            if n == first {
                fight.open(slot);
            }
        }
        fight.start_turn(me);
        let play = if !fight.alive(me) {
            Play::Missed
        } else if fight.of(me).freeze {
            fight.skip_turn(me);
            self.special[usize::from(fight.field.side[me])] = false;
            Play::Missed
        } else {
            return self.act(me, n, hit);
        };
        self.write_turn(me, n, play, 0);
        false
    }

    /// `me` makes up its mind, walks and hits.
    fn act(&mut self, me: usize, n: u32, hit: f64) -> bool {
        let side = usize::from(self.fight.field.side[me]);
        let fight = &mut self.fight;
        // The last special of another side that says something without the rest of its fighter's kit.
        let heard = self.played.iter().rev().find(|&&(v, slot)| {
            let act = fight.act(v, slot);
            fight.against(me, v) && !matches!(act, Act::Copy | Act::Guard(_))
        });
        fight.now.heard = heard.copied();
        let specials = fight.specials(me, self.special[side]);
        let plan = fight.choose(me, &specials, self.bold[me]);
        let slot = plan.play.map(|(slot, _)| slot);
        fight.note(|_| What::Turn { who: me, slot });
        let steps = plan.path.len() as u8;
        fight.walk(me, plan.path, hit);
        if steps > 0 && fight.alive(me) {
            fight.set_time(hit - 0.5);
            for foe in fight.foes(me) {
                if fight.of(foe).skank && fight.apart(me, foe) <= 1 {
                    fight.hit_by(foe, me, 0.5, Cause::Skank);
                }
            }
        }
        if !fight.alive(me) {
            fight.end_turn(me);
            self.write_turn(me, n, Play::Missed, steps);
            return true;
        }
        fight.set_time(hit);
        fight.now.steps = steps;
        let before = fight.snapshot();
        if let Some((slot, aim)) = plan.play {
            fight.strike(me, slot);
            fight.now.hitting = true;
            fight.act(me, slot).play(fight, me, aim);
            fight.now.hitting = false;
            if slot.special() {
                self.played.push((me, slot));
            }
            if slot == Slot::Ability {
                fight.run_on(me, hit);
            }
        }
        self.special[side] = matches!(slot, Some(Slot::Lv2 | Slot::Lv3));
        let hurt = |v: usize| fight.against(me, v) && fight.hp(v) < before.hp[v];
        let harmless = !(0..fight.field.heads).any(hurt);
        self.bold[me] = harmless && !slot.is_some_and(Slot::special);
        fight.now.steps = 0;
        fight.end_turn(me);
        self.write_turn(me, n, slot.map_or(Play::Walk, Play::Move), steps);
        true
    }

    fn write_turn(&mut self, who: usize, n: u32, play: Play, steps: u8) {
        self.turns.push(Turn {
            sn: self.fight.now.sn.into(),
            n,
            who,
            side: self.fight.field.side[who],
            play,
            steps,
        });
    }

    /// The whole fight for the record.
    fn record(self) -> Match {
        let winner = self.winner();
        let Game {
            setup,
            fight,
            order,
            turns,
            ..
        } = self;
        let heads = fight.field.heads;
        let hp = (0..heads).map(|v| fight.hp(v)).collect();
        let fighter = |v: usize| FighterInfo {
            side: fight.field.side[v],
            name: fight.field.kit[v].key.to_string(),
            size: fight.field.kit[v].size,
            start: setup.squares[v],
        };
        let fighters = (0..heads).map(fighter).collect();
        let (log, lights) = fight.tape.map(|t| t.finished()).unwrap_or_default();
        let out = |e: &Event| match e.what {
            What::Out { who, by } => Some(Out {
                beat: e.beat,
                sn: e.sn,
                who,
                by,
            }),
            _ => None,
        };
        Match {
            kind: setup.kind,
            stage: setup.stage.map.clone(),
            seed: setup.seed,
            clock: setup.clock,
            fighters,
            order,
            turns,
            outs: log.iter().filter_map(out).collect(),
            log,
            lights,
            hp,
            winner,
        }
    }
}

#[cfg(test)]
mod tests;
