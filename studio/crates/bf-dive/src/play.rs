//! Playing a whole fight from a set-up and a seed.
//!
//! One at a time, side by side in turns: a fighter makes up its mind, walks, and hits on the big beat. The seed decides
//! who starts, how hard every hit lands (up to 8 % either way), and a little of what everybody likes to do.

use bf_core::rng::Generator;

use crate::clock::{LV2_AT, LV3_AT, VIDEO};
use crate::kit::Slot;
use crate::luck::Luck;
use crate::moves::Act;
use crate::record::{Event, FighterInfo, Match, Out, Play, Turn, What};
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
    begin(setup).play()
}

/// The same, but `side` starts, whatever the seed says.
pub(crate) fn run_started_by(setup: &Setup, side: u8) -> Match {
    let mut game = begin(setup);
    let first = game.order.iter().position(|&s| s == side).unwrap_or(0);
    game.order.rotate_left(first);
    game.play()
}

/// A fight before its first turn: the seed says who starts, and is all of its luck.
fn begin(setup: &Setup) -> Game<'_> {
    let mut rng = Generator::new(setup.seed);
    let order = rng.permutation(setup.sides.len());
    let order = order.into_iter().map(|side| side as u8).collect();
    let clock = &setup.clock;
    let in_time = |n: &u32| clock.t_hit(*n) <= VIDEO + 1e-9;
    let times = Times {
        lv2: clock.first_turn(LV2_AT),
        lv3: clock.first_turn(LV3_AT),
        last: (1..).take_while(in_time).last().unwrap_or(1),
    };
    Game::new(setup, order, times, Box::new(rng), false)
}

/// A fight, and what is remembered from turn to turn.
struct Game<'a> {
    setup: &'a Setup,
    fight: Fight,
    times: Times,
    /// The number of the next hit.
    n: u32,
    /// The sides in the order they take turns.
    order: Vec<u8>,
    /// How many turns the sides have had, those of a side that is out counted.
    place: usize,
    /// Who of every side had the last turn.
    last: Vec<Option<usize>>,
    /// Whether the last turn of every side was an LV2 or LV3: then the next one is a normal hit, or LOW.
    rests: Vec<bool>,
    /// Who did nobody any harm on its last turn.
    bold: [bool; HEADS],
    /// Every special played, in order.
    played: Vec<(usize, Slot)>,
    /// How everybody stood before every turn.
    stood: Vec<Snapshot>,
    turns: Vec<Turn>,
}

impl<'a> Game<'a> {
    /// `slips`: like the test game, slips and all.
    fn new(setup: &'a Setup, order: Vec<u8>, times: Times, luck: Box<dyn Luck>, slips: bool) -> Game<'a> {
        Game {
            setup,
            fight: Fight::new(setup, Tape::new(luck), slips),
            times,
            n: 1,
            place: 0,
            last: vec![None; order.len()],
            rests: vec![false; order.len()],
            order,
            bold: [false; HEADS],
            played: Vec::new(),
            stood: Vec::new(),
            turns: Vec::new(),
        }
    }

    /// Plays all of it.
    fn play(mut self) -> Match {
        while self.next_turn() {}
        self.record()
    }

    /// The last side standing.
    fn winner(&self) -> Option<u8> {
        let living = self.fight.living();
        let first = living.first()?;
        let alone = living.into_iter().all(|v| !self.fight.against(first, v));
        alone.then(|| self.fight.field.side[first])
    }

    /// Whose turn it is: the next side's next one after who had its last turn.
    fn whose_turn(&mut self) -> Option<usize> {
        for _ in 0..self.order.len() {
            let side = self.order[self.place % self.order.len()];
            self.place += 1;
            let its = self.fight.living().only(|v| self.fight.field.side[v] == side);
            let last = &mut self.last[usize::from(side)];
            let next = its.into_iter().find(|&v| last.is_some_and(|l| v > l));
            if let Some(me) = next.or(its.first()) {
                *last = Some(me);
                return Some(me);
            }
        }
        None
    }

    /// Plays one turn; `false` when the fight is over.
    fn next_turn(&mut self) -> bool {
        if self.n > self.times.last || self.winner().is_some() {
            return false;
        }
        let Some(me) = self.whose_turn() else { return false };
        self.start(me);
        let fight = &mut self.fight;
        let side = fight.field.side[me];
        let mut turn = Turn {
            sn: fight.now.sn.into(),
            n: self.n,
            who: me,
            side,
            play: Play::Missed,
            steps: 0,
        };
        // Nobody waits for a missed turn: the next fighter hits on the same beat.
        if fight.of(me).freeze && fight.alive(me) {
            fight.skip_turn(me);
            self.rests[usize::from(side)] = false;
        } else if fight.alive(me) {
            self.act(me, &mut turn);
            self.n += 1;
        }
        self.turns.push(turn);
        true
    }

    /// The turn of `me` starts, three beats before its hit.
    fn start(&mut self, me: usize) {
        let fight = &mut self.fight;
        fight.now.sn += 1;
        self.stood.push(fight.snapshot());
        let a_round_ago = self.stood.len().saturating_sub(1 + fight.living().len());
        fight.now.before = self.stood[a_round_ago];
        fight.set_time(hit_time(self.n) - 3.0);
        for (slot, first) in [(Slot::Lv2, self.times.lv2), (Slot::Lv3, self.times.lv3)] {
            if self.n == first {
                fight.open(slot);
            }
        }
        fight.start_turn(me);
    }

    /// `me` makes up its mind, walks and hits.
    fn act(&mut self, me: usize, turn: &mut Turn) {
        let hit = hit_time(self.n);
        let fight = &mut self.fight;
        let rests = &mut self.rests[usize::from(turn.side)];
        // The last special of another side that is more than a help for its own.
        let heard = self.played.iter().rev().find(|&&(v, slot)| {
            let act = fight.act(v, slot);
            fight.against(me, v) && !matches!(act, Act::Copy | Act::Guard(_))
        });
        fight.now.heard = heard.copied();
        let plan = fight.choose(me, &fight.specials(me, *rests), self.bold[me]);
        let slot = plan.play.map(|(slot, _)| slot);
        fight.note(|_| What::Turn { who: me, slot });
        let lead = slot.map_or(0.0, |slot| fight.lead(me, slot, plan.path.len() as u8));
        turn.steps = fight.walk(me, plan.path, hit, lead);
        if !fight.alive(me) {
            fight.end_turn(me);
            return;
        }
        fight.set_time(hit);
        fight.now.steps = turn.steps;
        let before = fight.snapshot();
        if let Some((slot, aim)) = plan.play {
            fight.strike(me, slot);
            fight.play(me, slot, aim);
            if slot.special() {
                self.played.push((me, slot));
            } else {
                fight.run_on(me, hit);
            }
        }
        turn.play = slot.map_or(Play::Walk, Play::Move);
        *rests = matches!(slot, Some(Slot::Lv2 | Slot::Lv3));
        let hurt = |v: usize| fight.against(me, v) && fight.hp(v) < before.hp[v];
        let harmless = !(0..fight.field.heads).any(hurt);
        self.bold[me] = harmless && !slot.is_some_and(Slot::special);
        fight.now.steps = 0;
        fight.end_turn(me);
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

/// The fight's own time turn `n` hits at, in beats ([`crate::tape`]).
fn hit_time(n: u32) -> f64 {
    4.0 * f64::from(n)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod random;
