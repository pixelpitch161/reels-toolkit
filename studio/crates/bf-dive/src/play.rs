//! Playing a whole fight from a set-up and a seed.
//!
//! One at a time, side by side in turns: a fighter makes up its mind, walks, and hits on the big beat. The seed decides
//! who starts, how hard every hit lands (up to 8 % either way), and a little of what everybody likes to do.

use std::collections::VecDeque;
use std::rc::Rc;

use bf_core::rng::Generator;

use crate::brain::Plan;
use crate::clock::{LV2_AT, LV3_AT, VIDEO};
use crate::kit::Slot;
use crate::lasting::Takes;
use crate::luck::Luck;
use crate::moves::Act;
use crate::record::{Event, FighterInfo, Match, Out, Play, Turn, What};
use crate::setup::Setup;
use crate::stage::Sq;
use crate::state::{Fight, HEADS, Past, Snapshot};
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
    started_by(setup, side).play()
}

/// What a fighter is told to do with one of its turns in a [`staged`] fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Given {
    /// Nothing at all.
    Nothing,
    /// To walk to this square, or as near to it as it gets, and to do nothing there.
    Walk(Sq),
    /// This one of its moves, from where it likes, or from this square.
    Move(Slot, Option<Sq>),
    /// Whatever it likes.
    Free,
}

/// What a fighter does with its turns in a [`staged`] fight, one after the other. After that it does what it likes.
pub type Part = Vec<Given>;

/// Plays a fight in which the first turns of some fighters are given (`parts`, in line-up order), to look at one move at a
/// time. A move that reaches nobody is tried again on the next turn. Side 0 starts.
pub fn staged(setup: &Setup, parts: &[Part]) -> Match {
    let mut game = started_by(setup, 0);
    for (part, given) in game.parts.iter_mut().zip(parts) {
        *part = given.iter().copied().collect();
    }
    game.play()
}

/// A fight before its first turn, which is one of `side`.
fn started_by(setup: &Setup, side: u8) -> Game<'_> {
    let mut game = begin(setup);
    let first = game.order.iter().position(|&s| s == side).unwrap_or(0);
    game.order.rotate_left(first);
    game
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
    Game::new(setup, order, times, Box::new(rng))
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
    /// What everybody is told to do with its next turns.
    parts: [VecDeque<Given>; HEADS],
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
            n: 1,
            place: 0,
            last: vec![None; order.len()],
            rests: vec![false; order.len()],
            order,
            bold: [false; HEADS],
            played: Vec::new(),
            parts: Default::default(),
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
        let mut past = None;
        let mut turn = Turn {
            sn: fight.now.sn.into(),
            n: self.n,
            who: me,
            side,
            play: Play::Missed,
            steps: 0,
        };
        // Nobody waits for a missed turn: the next fighter hits on the same beat.
        if (fight.of(me).freeze || fight.of(me).away) && fight.alive(me) {
            fight.skip_turn(me);
            self.rests[usize::from(side)] = false;
        } else if fight.alive(me) {
            let sn = fight.now.sn;
            let walked = self.act(me, &mut turn);
            past = self.stood.last().map(|&before| Past {
                sn,
                who: me as u8,
                before,
                walked,
                after: self.fight.snapshot(),
            });
            self.n += 1;
        }
        self.fight.last = past.map(Rc::new);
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
        fight.now.hit = hit_time(self.n);
        fight.set_time(fight.now.hit - 3.0);
        for (slot, first) in [(Slot::Lv2, self.times.lv2), (Slot::Lv3, self.times.lv3)] {
            if self.n == first {
                fight.open(slot);
            }
        }
        fight.start_turn(me);
    }

    /// `me` makes up its mind, walks and hits, unless something that stays on the stage does some of it for it. How
    /// everybody stood after its walk.
    fn act(&mut self, me: usize, turn: &mut Turn) -> Snapshot {
        let hit = hit_time(self.n);
        let fight = &mut self.fight;
        let rests = &mut self.rests[usize::from(turn.side)];
        let taken = fight.taken(me);
        if let Some((it, Takes::Turn)) = taken {
            let before = fight.snapshot();
            fight.note(|_| What::Turn { who: me, slot: None });
            fight.let_play(it, me);
            (turn.play, turn.steps, *rests) = (Play::Taken, fight.now.steps, false);
            fight.beats(me, 4);
            fight.end_turn(me);
            return before;
        }
        // The last special of another side that is more than a help for its own.
        let heard = self.played.iter().rev().find(|&&(v, slot)| {
            let act = fight.act(v, slot);
            fight.against(me, v) && !matches!(act, Act::Copy | Act::Guard(_))
        });
        fight.now.heard = heard.copied();
        let mut slots = fight.specials(me, *rests);
        slots.insert(0, Slot::Ability);
        let told = self.parts[me].pop_front().unwrap_or(Given::Free);
        match told {
            Given::Nothing | Given::Walk(_) => slots.clear(),
            Given::Move(slot, _) => slots = vec![slot],
            Given::Free => {}
        }
        if let Given::Walk(to) | Given::Move(_, Some(to)) = told {
            fight.now.wish = fight.field.stage.sq.iter().position(|&q| q == to).map(|q| q as u8);
        }
        let most = (told == Given::Nothing).then_some(0);
        let bold = self.bold[me];
        let mut plan = Plan::NOTHING;
        let so_far = fight.written_so_far();
        if let Some((it, _)) = taken {
            // (it walks by itself, and then the fighter does what it can from there)
            fight.let_play(it, me);
            if fight.alive(me) {
                plan = fight.choose(me, &slots, bold, Some(0));
            }
            fight.set_time(hit - 3.0);
        }
        let mut planned = plan.play;
        if taken.is_none() {
            plan = fight.choose(me, &slots, bold, most);
            planned = plan.play;
        }
        let slot = planned.map(|(slot, _)| slot);
        fight.note_before(so_far, What::Turn { who: me, slot });
        if taken.is_none() {
            fight.go(me, &plan);
            // What it met on its way may have changed what it can do.
            if fight.alive(me) && !fight.can_still(me, planned) {
                planned = fight.choose(me, &slots, bold, Some(0)).play;
            }
        }
        fight.now.wish = None;
        if let (Given::Move(..), None) = (told, planned) {
            self.parts[me].push_front(told);
        }
        turn.steps = fight.now.steps;
        fight.beats(me, 3);
        let before = fight.snapshot();
        if !fight.alive(me) {
            fight.beats(me, 4);
            fight.end_turn(me);
            return before;
        }
        fight.set_time(hit);
        turn.play = Play::Walk;
        if let Some((slot, aim)) = planned {
            fight.strike(me, slot);
            if fight.spoilt(me, slot, aim) {
                turn.play = Play::Spoilt(slot);
            } else {
                turn.play = Play::Move(slot);
                fight.play(me, slot, aim);
                if slot == Slot::Ability {
                    fight.run_on(me, hit);
                }
            }
            if slot.special() {
                self.played.push((me, slot));
            }
        }
        let slot = planned.map(|(slot, _)| slot);
        *rests = matches!(slot, Some(Slot::Lv2 | Slot::Lv3));
        let hurt = |v: usize| fight.against(me, v) && fight.hp(v) < before.hp[v];
        let harmless = !(0..fight.field.heads).any(hurt);
        self.bold[me] = harmless && !slot.is_some_and(Slot::special);
        fight.now.steps = 0;
        fight.beats(me, 4);
        fight.set_time(hit);
        fight.end_turn(me);
        before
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
mod random;
