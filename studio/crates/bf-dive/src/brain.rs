//! What a fighter does with its turn: in its head it goes to every square it can walk to and plays every move at every
//! aim from there, and takes what leaves its side best off.

use crate::kit::Slot;
use crate::list::{List, Squares};
use crate::moves::{Aim, Walk};
use crate::stage::{At, Dir};
use crate::state::{FAR, Fight, Row, SQUARES};

/// What it is worth to a side that a fighter still stands, whatever its health, in average hits.
const STANDING: f64 = 0.9;
/// What it costs a side that one of its fighters is going to miss a turn.
const MISSED: f64 = 0.85;
/// What it minds of every foe that can get at the square where it ends up.
const FEAR: f64 = 0.3;
/// What it minds of every step that the nearest foe is out of reach.
const LEAD: f64 = 0.1;
/// How much rather it plays a special than its ability, and how much rather still LOW.
const KEEN: f64 = 0.3;
/// How much luck there is in what it likes.
const MOOD: f64 = 0.05;

/// What a fighter is going to do.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plan {
    /// The squares it walks over.
    pub path: Row,
    /// What it plays and at what (`None`: nobody is in reach).
    pub play: Option<(Slot, Aim)>,
}

impl Plan {
    /// It stands there.
    pub const NOTHING: Plan = Plan {
        path: Row::new(),
        play: None,
    };
}

/// The best plan so far, and the copies of the fight it is tried on.
struct Search {
    there: Fight,
    tried: Fight,
    best: Plan,
    most: f64,
}

/// Where a fighter can walk.
pub(crate) struct Walks {
    /// The squares where it can stop, the nearest first, its own one too.
    pub ends: List<SQUARES>,
    /// The steps to every square (`FAR`: it doesn't get there).
    pub steps: [u8; SQUARES],
    /// What the way there costs it in health.
    pub cost: [f64; SQUARES],
    /// The square before every square on the way.
    before: [u8; SQUARES],
}

impl Walks {
    /// The way to `end`.
    pub fn path(&self, end: At) -> Row {
        let mut back = Row::new();
        let mut q = end;
        while self.steps[q] > 0 {
            back.push(q);
            q = usize::from(self.before[q]);
        }
        back.reversed()
    }
}

impl Fight {
    /// Where `me` can walk with at most `most` steps: round everybody, or right past them, as `walk` has it and its kit.
    pub fn walks(&self, me: usize, most: u8, walk: Walk) -> Walks {
        let limits = self.limits(me, most);
        let from = self.at(me);
        let ghost = self.field.kit[me].ghost || walk.through || limits.through;
        let over = walk.over || limits.over;
        let mut walks = Walks {
            ends: List::new(),
            steps: [FAR; SQUARES],
            cost: [0.0; SQUARES],
            before: [0; SQUARES],
        };
        let floor = self.floor(me);
        let mut line = List::<SQUARES>::new();
        line.push(from);
        walks.steps[from] = 0;
        let mut stops = floor.stops;
        stops.remove(from);
        let mut i = 0;
        while let Some(s) = line.get(i) {
            i += 1;
            if walks.steps[s] >= most || stops.has(s) {
                continue;
            }
            let next = Dir::ALL.into_iter().filter_map(|dir| self.next_on(s, dir, over));
            let side = self.field.side[me];
            let way = self
                .stood
                .ways
                .iter()
                .flatten()
                .find(|w| w.0 == side && usize::from(w.1) == s);
            for t in next.chain(way.map(|w| usize::from(w.2))) {
                let taken = !ghost && !self.stood.over.has(t) && self.who(t).is_some_and(|v| v != me);
                // (of two ways as long the one that costs less)
                let steps = walks.steps[s] + 1;
                if walks.steps[t] < steps || self.shut_to(t, me) || taken {
                    continue;
                }
                let cost = walks.cost[s] + floor.step + floor.cost[t];
                let new = walks.steps[t] == FAR;
                if new || cost < walks.cost[t] {
                    walks.steps[t] = steps;
                    walks.cost[t] = cost;
                    walks.before[t] = s as u8;
                }
                if new {
                    line.push(t);
                }
            }
        }
        walks.ends = line.only(|q| self.who(q).is_none_or(|v| v == me));
        walks
    }

    /// The square after `q` towards `dir`, for who gets `over` gaps the first one on the other side, too.
    fn next_on(&self, q: At, dir: Dir, over: bool) -> Option<At> {
        let next = self.step(q, dir);
        if next.is_some() || !over {
            return next;
        }
        let across = self.field.stage.ray(q, dir).first().map(|&(t, _)| t);
        across.filter(|&t| !self.parted(q, t))
    }

    /// How many steps `v` can walk on its next turn.
    pub fn most_steps(&self, v: usize) -> u8 {
        self.limits(v, self.field.kit[v].walk).steps
    }

    /// The steps from every square to the nearest foe of `me`.
    fn steps_to_foes(&self, me: usize) -> [u8; SQUARES] {
        // (as far as it gets, where no way leads)
        let mut steps = [60; SQUARES];
        let mut line = List::<SQUARES>::new();
        for foe in self.foes(me) {
            steps[self.at(foe)] = 0;
            line.push(self.at(foe));
        }
        let mut i = 0;
        while let Some(s) = line.get(i) {
            i += 1;
            for t in Dir::ALL.into_iter().filter_map(|dir| self.step(s, dir)) {
                if steps[t] == 60 && !self.shut_to(t, me) {
                    steps[t] = steps[s] + 1;
                    line.push(t);
                }
            }
        }
        steps
    }

    /// How many foes of `me` can get at every square on their next turn.
    pub fn danger(&self, me: usize) -> [u8; SQUARES] {
        let mut danger = [0; SQUARES];
        for foe in self.foes(me) {
            let steps = self.most_steps(foe);
            let limits = self.limits(foe, steps);
            if self.of(foe).freeze || !limits.hits {
                continue;
            }
            let steps = if limits.either { 0 } else { steps };
            let reach = self.reach(foe).min(4);
            let mut reached = Squares::default();
            for end in self.walks(foe, steps, Walk::USUAL).ends {
                reached.join(self.field.within(end, reach));
            }
            for q in reached {
                danger[q] += 1;
            }
        }
        danger
    }

    /// How well off the side of `me` is, in average hits.
    fn worth(&self, me: usize) -> f64 {
        let mut all = 0.0;
        for v in self.living() {
            let x = self.of(v);
            let mut worth = f64::from(x.hp) / self.field.average + STANDING;
            if x.freeze {
                worth -= MISSED;
            }
            all += if self.against(me, v) { -worth } else { worth };
        }
        all + self.worth_of_stays(me)
    }

    /// What `me` does with its turn, walking at most `most` squares (none: as many as it can). `moves` are the ones it may
    /// play now; a `bold` one doesn't mind danger, because it did nobody any harm last time.
    pub fn choose(&mut self, me: usize, moves: &[Slot], bold: bool, most: Option<u8>) -> Plan {
        let mut moods = Moods::new(self);
        let steps = self.most_steps(me).min(most.unwrap_or(FAR));
        let limits = self.limits(me, steps);
        let mut slots = List::<4>::new();
        // (who can only do one of the two plays nothing once it has walked)
        let may_play = |path: Row| !limits.either || path.len() == 0 && self.now.steps == 0;
        for &slot in moves
            .iter()
            .filter(|slot| limits.hits && (limits.specials || !slot.special()))
        {
            slots.push(slot as usize);
        }
        let (to_foes, danger, reach) = (self.steps_to_foes(me), self.danger(me), self.reach(me));
        // What it minds about a square to end up on.
        let fear = |q: At| if bold { 0.0 } else { FEAR * f64::from(danger[q]) };
        let base = |q: At| fear(q) + LEAD * f64::from(to_foes[q].saturating_sub(reach));
        let usual = self.walks(me, steps, Walk::USUAL);
        let mut search = Search {
            there: self.imagined(),
            tried: self.imagined(),
            best: Plan::NOTHING,
            most: f64::NEG_INFINITY,
        };
        // First everything that it plays after an ordinary walk, square by square, or nothing at all.
        let ordinary = |slot: Slot| self.walk_before(me, slot) == Walk::USUAL && self.goes_along(me, slot).is_none();
        let some = slots.only(|i| ordinary(Slot::ALL[i]));
        for q in self.where_to(&usual) {
            let path = usual.path(q);
            let there = &mut search.there;
            there.think_again(self);
            there.now.through = false;
            there.walk(me, path, 0.0, None);
            if !there.alive(me) {
                continue;
            }
            // (something may have stopped it, or sent it elsewhere)
            let q = there.at(me);
            let mut idle = true;
            let now = |i: usize| may_play(path) && self.in_time(me, Slot::ALL[i], path);
            for slot in some.only(now).into_iter().map(|i| Slot::ALL[i]) {
                let act = self.act(me, slot);
                for aim in act.aims(&search.there, me) {
                    idle = false;
                    search.tried.think_again(&search.there);
                    search.try_it(me, (slot, aim), path, base(q), &fear, moods.next());
                }
            }
            if idle {
                let worth = search.there.worth(me) - base(q) - 0.02 * path.len() as f64 + moods.next();
                if worth > search.most {
                    (search.best, search.most) = (Plan { path, play: None }, worth);
                }
            }
        }
        // Then what comes with a walk of its own.
        for slot in slots
            .only(|i| !ordinary(Slot::ALL[i]))
            .into_iter()
            .map(|i| Slot::ALL[i])
        {
            let (walk, along, act) = (
                self.walk_before(me, slot),
                self.goes_along(me, slot),
                self.act(me, slot),
            );
            // (who can't walk as far as usual can't do it now, either)
            let most = if steps < self.field.kit[me].walk { steps } else { FAR };
            let most = walk.most.unwrap_or(steps).min(most);
            let paths: Vec<Row> = match self.own_ways(me, slot) {
                Some(ways) => self.wished(ways(self, me, most)),
                None => {
                    let walks = self.walks(me, most, walk);
                    self.where_to(&walks).into_iter().map(|q| walks.path(q)).collect()
                }
            };
            let aimed = along.map(|_| act.aims(self, me));
            for path in paths {
                if !may_play(path) || !self.in_time(me, slot, path) {
                    continue;
                }
                let there = &mut search.there;
                there.think_again(self);
                there.now.through = walk.through;
                if along.is_none() {
                    there.walk(me, path, 0.0, None);
                    if !there.alive(me) {
                        continue;
                    }
                }
                let aims = aimed.clone().unwrap_or_else(|| act.aims(&search.there, me));
                for aim in aims {
                    search.tried.think_again(&search.there);
                    if let Some(along) = along {
                        search.tried.walk(me, path, 0.0, Some((along, aim)));
                    }
                    let tried = &search.tried;
                    if tried.alive(me) && tried.can_still(me, Some((slot, aim))) {
                        let q = tried.at(me);
                        search.try_it(me, (slot, aim), path, base(q), &fear, moods.next());
                    }
                }
            }
        }
        search.best
    }

    /// Whether `me` can walk along `path` before its move in `slot` begins, with at most eight steps a beat. (Who has walked
    /// before it could choose only has the time after its last step, and no move that comes without a walk.)
    fn in_time(&self, me: usize, slot: Slot, path: Row) -> bool {
        let (so_far, steps) = (self.now.steps, path.len());
        let lead = self.lead(me, slot, so_far + steps as u8);
        if so_far == 0 {
            return steps as f64 * 0.125 <= 3.0 - lead;
        }
        let too_far = self.walk_before(me, slot).most.is_some_and(|most| so_far > most);
        !too_far && (steps + 1) as f64 * 0.125 <= self.now.stepped - lead
    }

    /// Those ends of `walks` that are nearest to where it has been told to walk, or all of them.
    fn where_to(&self, walks: &Walks) -> List<SQUARES> {
        let Some(wish) = self.now.wish else { return walks.ends };
        let left = |q: At| self.dist(q, wish.into());
        let least = walks.ends.into_iter().map(left).min();
        walks.ends.only(|q| Some(left(q)) == least)
    }

    /// Those of `ways` that end nearest to where it has been told to walk, or all of them.
    fn wished(&self, mut ways: Vec<Row>) -> Vec<Row> {
        if let Some(wish) = self.now.wish {
            let left = |way: &Row| way.last().map(|q| self.dist(q, wish.into()));
            let least = ways.iter().map(left).min();
            ways.retain(|way| Some(left(way)) == least);
        }
        ways
    }

    /// `me` walks as it has planned.
    pub fn go(&mut self, me: usize, plan: &Plan) {
        let slot = plan.play.map(|(slot, _)| slot);
        let lead = slot.map_or(0.0, |slot| self.lead(me, slot, plan.path.len() as u8));
        let along = plan
            .play
            .and_then(|(slot, aim)| Some((self.goes_along(me, slot)?, aim)));
        self.now.through = slot.is_some_and(|slot| self.walk_before(me, slot).through);
        self.walk(me, plan.path, lead, along);
        self.now.through = false;
    }

    /// Whether `me` can still do what it has planned from where it is now.
    pub fn can_still(&self, me: usize, play: Option<(Slot, Aim)>) -> bool {
        let Some((slot, aim)) = play else { return true };
        if self.goes_along(me, slot).is_none() {
            return self.act(me, slot).aims(self, me).contains(&aim);
        }
        match aim {
            Aim::Foe(v) => self.foes(me).has(v),
            _ => true,
        }
    }
}

impl Search {
    /// `me` plays `play` after walking along `path`, on the copy that is ready for it: the best so far if that leaves its side
    /// better off than everything before. `base` is what it minds about where it has walked to.
    fn try_it(&mut self, me: usize, play: (Slot, Aim), path: Row, base: f64, fear: &impl Fn(At) -> f64, mood: f64) {
        let (slot, aim) = play;
        let tried = &mut self.tried;
        let q = tried.at(me);
        tried.play(me, slot, aim);
        let mut worth = tried.worth(me) - base + mood;
        let end = tried.at(me);
        if tried.alive(me) && end != q {
            worth += fear(q) - fear(end);
        }
        if slot.special() {
            worth += KEEN;
        }
        if slot == Slot::Low {
            worth += KEEN;
        }
        if worth > self.most {
            (self.best, self.most) = (Plan { path, play: Some(play) }, worth);
        }
    }
}

/// A little luck, up or down, for one plan after the other: all of it comes from one throw.
struct Moods(Option<u64>);

impl Moods {
    /// The moods of a fighter that makes up its mind in `fight` (none in somebody's head).
    fn new(fight: &mut Fight) -> Moods {
        Moods(fight.luck().map(|r| (r * (1_u64 << 53) as f64) as u64))
    }

    /// How much more it likes the next plan.
    fn next(&mut self) -> f64 {
        let Some(state) = &mut self.0 else { return 0.0 };
        // (splitmix64)
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        let r = ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64;
        MOOD * (2.0 * r - 1.0)
    }
}
