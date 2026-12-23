//! What a fighter does with its turn: in its head it goes to every square it can walk to and plays every move at every
//! aim from there, and takes what leaves its side best off.

use crate::kit::Slot;
use crate::list::{List, Squares};
use crate::moves::Aim;
use crate::record::{Guard, Lay};
use crate::stage::{At, Dir};
use crate::state::{FAR, Fight, Row, SQUARES, ThingKind};

/// What it is worth to a side that a fighter still stands, whatever its health, in average hits.
const STANDING: f64 = 0.9;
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
    /// Where `me` can walk with at most `most` steps: round everybody, but for the one who tiptoes right past them.
    pub fn walks(&self, me: usize, most: u8) -> Walks {
        let (from, ghost, shiver) = (self.at(me), self.field.kit[me].ghost, self.of(me).shiver);
        let mut walks = Walks {
            ends: List::new(),
            steps: [FAR; SQUARES],
            cost: [0.0; SQUARES],
            before: [0; SQUARES],
        };
        let mut line = List::<SQUARES>::new();
        line.push(from);
        walks.steps[from] = 0;
        let mut stops = Squares::default();
        let mut i = 0;
        while let Some(s) = line.get(i) {
            i += 1;
            if walks.steps[s] >= most || stops.has(s) {
                continue;
            }
            for t in Dir::ALL.into_iter().filter_map(|dir| self.field.stage.step(s, dir)) {
                let taken = !ghost && self.who(t).is_some_and(|v| v != me);
                if walks.steps[t] < FAR || self.shut(t) || taken {
                    continue;
                }
                let mut cost = walks.cost[s] + shiver;
                if let Some((d, there)) = self.trap(me, t) {
                    cost += d;
                    // (strings and wires don't let anybody through)
                    if matches!(there.what, Lay::String | Lay::Wire) {
                        stops.add(t);
                    }
                }
                walks.steps[t] = walks.steps[s] + 1;
                walks.cost[t] = cost;
                walks.before[t] = s as u8;
                line.push(t);
            }
        }
        walks.ends = line.only(|q| self.who(q).is_none_or(|v| v == me));
        walks
    }

    /// How many steps `v` can walk on its next turn.
    fn most_steps(&self, v: usize) -> u8 {
        let x = self.of(v);
        match () {
            _ if x.stuck > 0 => 0,
            _ if x.slow => 1,
            _ => self.field.kit[v].walk,
        }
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
            for t in Dir::ALL.into_iter().filter_map(|dir| self.field.stage.step(s, dir)) {
                if steps[t] == 60 && !self.shut(t) {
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
            let x = self.of(foe);
            if x.freeze || x.hat {
                continue;
            }
            let reach = self.field.kit[foe].reach.min(4);
            let mut reached = Squares::default();
            for end in self.walks(foe, self.most_steps(foe)).ends {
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
        let average = self.field.average;
        let mut all = 0.0;
        for v in self.living() {
            let x = self.of(v);
            let mine = !self.against(me, v);
            let hp = f64::from(x.hp);
            let mut w = hp / average + STANDING;
            if x.burn > 0 {
                w -= 0.9 * hp.min(f64::from(x.burn) * x.burn_cost) / average;
            }
            if x.poison > 0.0 {
                w -= 3.4 * x.poison / average;
            }
            if x.sat > 0 {
                w -= 0.85 * f64::from(x.sat) * x.sat_cost / average;
            }
            for by in self.living() {
                if self.of(by).queen == Some(v as u8) {
                    w -= 3.2 * self.of(by).queen_cost / average;
                }
            }
            for (on, less) in [
                (x.freeze, 0.85),
                (x.stuck > 0, 0.28 * f64::from(x.stuck.min(2))),
                (x.slow, 0.16),
                (x.hat, 0.75),
                (x.scared.is_some(), 0.4),
                (x.shiver > 0.0, 0.35),
            ] {
                if on {
                    w -= less;
                }
            }
            if x.weak < 1.0 {
                w -= 0.85 * (1.0 - x.weak) * if x.weak_for > 1 { 1.7 } else { 1.0 };
            }
            if x.strong > 1.0 {
                w += 0.8 * (x.strong - 1.0);
            }
            if x.next > 1.0 {
                w += 0.8 * (x.next - 1.0);
            }
            if x.small > 0 {
                w -= 0.45 * f64::from(x.small);
            }
            if x.hot > 1 {
                w += 0.4 * f64::from(x.hot);
            }
            if x.record > 1 {
                w += 0.4 * f64::from(x.record);
            }
            if x.mute > 0 {
                w -= 0.18;
            }
            for (on, more) in [
                (x.shield.is_some(), x.shield.map_or(0.0, shield_worth)),
                (x.shut, 1.1),
                (x.arch.is_some(), 0.5),
                (x.fog.is_some(), 0.35),
                (x.skank, 0.3),
                (x.dug, 0.05),
                (x.hug.is_some(), 0.3),
            ] {
                if on {
                    w += more;
                }
            }
            if mine && x.rings.is_some() {
                all += 0.55;
            }
            if mine && x.flam.is_some() {
                all += 0.55;
            }
            if x.mark.is_some() {
                w -= 0.38;
            }
            if x.cable.is_some() {
                w -= if mine { 0.1 } else { 0.22 };
            }
            all += if mine { w } else { -w };
        }
        self.worth_of_things(me, all)
    }

    /// `all` and what is set up and lies about for the side of `me`.
    fn worth_of_things(&self, me: usize, mut all: f64) -> f64 {
        let foes = self.foes(me);
        let near = |q: At, v: usize, r: u8| self.dist(q, self.at(v)) <= r;
        for thing in &self.things {
            let by = usize::from(thing.by);
            if self.against(me, by) || !self.alive(by) {
                continue;
            }
            let share = thing.share;
            // What it is good for by itself, and for every foe: where it reaches it, and elsewhere.
            match thing.kind {
                ThingKind::Pop { .. } => all += 0.85 * share,
                ThingKind::Chord { .. } => all += 0.9 * share,
                ThingKind::Coil { squeezed, .. } => all += 0.8 * (1.44 - 0.3 * f64::from(squeezed)),
                ThingKind::Spout { .. } => all += 1.0,
                ThingKind::Spring => all += 0.3,
                _ => {
                    for v in foes {
                        let at = self.at(v);
                        all += match thing.kind {
                            ThingKind::Echo { row, .. } if row.is_none_or(|r| r.has(at)) => 0.45 * share,
                            ThingKind::Echo { .. } => 0.12 * share,
                            ThingKind::Pool { at } if near(at.into(), v, 1) => 0.4 * share,
                            ThingKind::Years { squares } if squares.has(at) => 0.42 * share,
                            ThingKind::Kettle { at, .. } if near(at.into(), v, 1) => 0.55 * share,
                            ThingKind::Kettle { .. } => 0.04,
                            ThingKind::Hive { at, .. } if near(at.into(), v, 2) => 0.4,
                            ThingKind::Hive { .. } => 0.12,
                            ThingKind::Beam { row } if row.has(at) => 0.5,
                            ThingKind::Beam { .. } => 0.08,
                            ThingKind::Buzz if near(self.at(me), v, 2) => 0.55,
                            ThingKind::Buzz => 0.05,
                            _ => 0.0,
                        };
                    }
                }
            }
        }
        for q in 0..self.field.stage.n() {
            if self.walled(q) {
                all += 0.03;
            }
            if self.broken(q) {
                all += 0.03;
            }
            if let Some(there) = self.lies(q).filter(|l| !self.against(me, l.by.into())) {
                all += match there.what {
                    Lay::Bumper => 0.12,
                    Lay::Wet => 0.02,
                    _ => 0.035,
                };
            }
        }
        all
    }

    /// What `me` does with its turn. `specials` are the ones it may play now; a `bold` one doesn't mind danger, because
    /// it did nobody any harm last time.
    pub fn choose(&mut self, me: usize, specials: &[Slot], bold: bool) -> Plan {
        let (from, kit, average) = (self.at(me), self.field.kit[me], self.field.average);
        let walks = self.walks(me, self.most_steps(me));
        let (to_foes, danger) = (self.steps_to_foes(me), self.danger(me));
        let fear = |q: At| if bold { 0.0 } else { FEAR * f64::from(danger[q]) };
        let mut ends = walks.ends;
        if let Some(scarer) = self.of(me).scared {
            // It runs: only the squares furthest from it will do.
            let away = self.at(scarer.into());
            let far = |q: At| u32::from(self.dist(q, away)) * 10 + u32::from(walks.steps[q]);
            let furthest = ends.into_iter().map(far).max().unwrap_or(0);
            ends = ends.only(|q| far(q) + 4 >= furthest);
        }
        let mut moves = Vec::with_capacity(4);
        if !self.of(me).hat {
            moves.push(Slot::Ability);
            moves.extend(specials);
        }
        let (mut there, mut tried) = (self.imagined(), self.imagined());
        let (mut best, mut most) = ((from, None), f64::NEG_INFINITY);
        for q in ends {
            let lead = to_foes[q].saturating_sub(kit.reach);
            let base = -walks.cost[q] / average - fear(q) - LEAD * f64::from(lead);
            there.think_again(self);
            there.stand(from, None);
            there.of_mut(me).at = q as u8;
            there.stand(q, Some(me));
            there.now.steps = walks.steps[q];
            let mut idle = true;
            for &slot in &moves {
                if self.still(me, slot) && q != from {
                    continue;
                }
                let act = self.act(me, slot);
                for aim in act.aims(&there, me) {
                    idle = false;
                    tried.think_again(&there);
                    tried.now.hitting = true;
                    act.play(&mut tried, me, aim);
                    let mut worth = tried.worth(me) + base;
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
                    if slot == Slot::Ability && self.field.runs_on[me] > 0 {
                        worth += 0.15;
                    }
                    worth += self.mood();
                    if worth > most {
                        (best, most) = ((q, Some((slot, aim))), worth);
                    }
                }
            }
            if idle {
                let worth = there.worth(me) + base - 0.02 * f64::from(walks.steps[q]) + self.mood();
                if worth > most {
                    (best, most) = ((q, None), worth);
                }
            }
        }
        let (end, play) = best;
        let path = walks.path(end);
        Plan { path, play }
    }

    /// A little luck, up or down.
    fn mood(&mut self) -> f64 {
        MOOD * (self.luck().unwrap_or(0.5) - 0.5) * 2.0
    }
}

/// What a shield is worth, in average hits.
const fn shield_worth(guard: Guard) -> f64 {
    match guard {
        Guard::Block | Guard::Skin => 0.75,
        Guard::Bank => 1.0,
        Guard::Back => 1.35,
        Guard::Crash => 1.1,
        Guard::Fire => 0.6,
        Guard::Sting => 0.7,
        Guard::Half => 0.4,
    }
}
