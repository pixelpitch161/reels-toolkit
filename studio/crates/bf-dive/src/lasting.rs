//! What stays on the stage after a move and acts in everybody's turns: a marcher, a cobra in its basket, a cloud of
//! fog, a brick on somebody's head.
//!
//! What such a thing does stands with its fighter's moves ([`crate::fighters`]), as answers to the questions of
//! [`Lasts`]. This file keeps them all and asks them, the oldest first, whenever something happens that they may have a
//! say in. A thing is not asked while it is answering, so two of them can't send each other round in circles.

use crate::fighters::Own;
use crate::kit::Slot;
use crate::list::{List, Squares};
use crate::moves::Aim;
use crate::record::{CARRIED, Cause, How, What};
use crate::stage::At;
use crate::state::{Fight, HEADS, Heads, SQUARES};

/// The turn that never comes.
const NEVER: u16 = u16::MAX;

/// The most of them that are asked at once.
const MOST: usize = 48;

/// Something that stays on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stay {
    /// Its number in this fight.
    pub id: u32,
    /// Whose it is.
    pub by: u8,
    /// The turn it came in.
    pub born: u16,
    /// The turn that ends it when it starts.
    pub until: u16,
    /// Whether it is answering just now.
    busy: bool,
    /// What it is.
    pub own: Own,
}

impl Stay {
    /// What names it.
    pub fn it(&self) -> It {
        It {
            id: self.id,
            by: self.by.into(),
            born: self.born,
        }
    }
}

/// The name of a [`Stay`]: what its answers work with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct It {
    /// Its number in this fight.
    pub id: u32,
    /// Whose it is.
    pub by: usize,
    /// The turn it came in.
    pub born: u16,
}

/// How long something stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Span {
    /// So many rounds, a round being one turn of everybody still in the fight.
    Rounds(u16),
    /// So many turns after this one, whoever's they are.
    Turns(u16),
    /// Until it ends itself, or its fighter goes out, or the one it sits on.
    Open,
}

/// What something that stays plays for a fighter whose turn it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Takes {
    /// Nothing.
    Nothing,
    /// Its walk: then that fighter plays its move from where it is.
    Walk,
    /// Its walk as well, before anything else can take that or its turn: it has to climb out of somewhere first.
    Climb,
    /// Its whole turn.
    Turn,
}

/// What a fighter can do with its turn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
    /// How many squares it can walk.
    pub steps: u8,
    /// Whether it walks right through everybody.
    pub through: bool,
    /// Whether it gets over gaps.
    pub over: bool,
    /// Whether it can play a move at all.
    pub hits: bool,
    /// Whether it can play its specials.
    pub specials: bool,
    /// Whether it can only do one of the two: walk, or play a move.
    pub either: bool,
}

/// What the floor means to somebody who looks for its way.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Floor {
    /// What it costs in health to step onto a square.
    pub cost: [f64; SQUARES],
    /// What every step costs, wherever it goes.
    pub step: f64,
    /// Where its walk ends.
    pub stops: Squares,
}

/// A hit that is about to land.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Blow {
    /// Who hits.
    pub me: usize,
    /// Whom.
    pub foe: usize,
    /// The health it is going to take: changing it makes the hit weaker or harder, and with 0 it does nothing.
    pub d: f64,
    /// What it comes from: [`Cause::Hit`] for the move of the one whose turn it is.
    pub from: Cause,
}

/// What something that stays on the stage does when something happens. All of these do nothing unless a fighter's own
/// file says otherwise. `who` is any fighter, on either side; `it.by` is the one whose move it was. To remember
/// something, a thing puts a changed copy of itself in its place ([`Fight::becomes`]).
#[allow(unused_variables)]
pub(crate) trait Lasts {
    // ---- when

    /// The turn of `who` starts, a missed one too.
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {}

    /// A beat goes by in the turn of `who`: 1 to 3 while it walks, and 4 is the big one, right after its move. (Not in
    /// a brain, and not in a missed turn, which takes no time.)
    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {}

    /// The turn of `who` is over, a missed one too.
    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {}

    /// `who` got from one square to another: a step ([`How::Step`]), or any other way. [`Fight::halt`] ends its walk.
    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At, how: How) {}

    /// A hit is about to land, and can be changed.
    fn blow(&self, fight: &mut Fight, it: It, blow: &mut Blow) {}

    /// A hit has landed and took `took` health (0: it was stopped).
    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, took: u16) {}

    /// `who` would go out: the health it keeps instead, if this saves it.
    fn saves(&self, fight: &mut Fight, it: It, who: usize) -> Option<u16> {
        None
    }

    /// `who` is out.
    fn out(&self, fight: &mut Fight, it: It, who: usize) {}

    /// It is over, for whatever reason, and no longer on the stage: here it puts back what it took or changed.
    fn ends(&self, fight: &mut Fight, it: It) {}

    // ---- somebody else's turn

    /// What it plays for `who`, whose turn starts.
    fn takes(&self, fight: &Fight, it: It, who: usize) -> Takes {
        Takes::Nothing
    }

    /// It plays what it takes: with [`Fight::go`], or in its own way.
    fn plays(&self, fight: &mut Fight, it: It, who: usize) {}

    /// What `who` can do with its turn.
    fn limits(&self, fight: &Fight, it: It, who: usize, limits: &mut Limits) {}

    /// `who` strikes with its move in `slot`: whether something else happens instead, which it does here. (Nobody sees
    /// that coming: a brain doesn't ask.)
    fn spoils(&self, fight: &mut Fight, it: It, who: usize, slot: Slot, aim: Aim) -> bool {
        false
    }

    /// Whether `who` runs into it on its step from one square to the next, and gets no further: what that does to it, it does
    /// here. (Nobody sees that coming: a brain doesn't ask.)
    fn in_the_way(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At) -> bool {
        false
    }

    // ---- what it is

    /// The fighter it sits on: when that one goes out, it is over.
    fn on(&self) -> Option<usize> {
        None
    }

    /// Whether it stays when its own fighter goes out.
    fn outlives(&self) -> bool {
        false
    }

    /// How often `who` is hit by something that covers so many squares of its body at once ([`Fight::hit_on`]): once,
    /// unless this says more.
    fn times(&self, fight: &Fight, it: It, who: usize, covered: usize) -> usize {
        1
    }

    /// The squares it stands on: nobody gets onto them.
    fn stands(&self, fight: &Fight, it: It) -> Squares {
        Squares::NONE
    }

    /// The squares it keeps the other sides from: its own side walks over them, but nobody can be put there.
    fn bars(&self, fight: &Fight, it: It) -> Squares {
        Squares::NONE
    }

    /// The squares it has put a fence round: nobody and nothing gets in or out.
    fn fence(&self, fight: &Fight, it: It) -> Squares {
        Squares::NONE
    }

    /// Two squares that its own side gets from and to with one step, however far apart they are.
    fn way(&self, fight: &Fight, it: It) -> Option<(At, At)> {
        None
    }

    /// The squares on which everybody walks right over whoever is there: a bridge, for one. Nobody ends a walk on them.
    fn walked_over(&self, fight: &Fight, it: It) -> Squares {
        Squares::NONE
    }

    /// The same thing after pieces of the floor have changed places ([`Fight::carry`]), `to` being where every square is then
    /// (most of them where they were). For everything that has a square of its own; the picture gets to know it by itself.
    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<Own> {
        None
    }

    /// What `who` has to look out for on its way: what [`Lasts::moved`] would do to it.
    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {}

    /// What it is still worth to its side, in average hits.
    fn worth(&self, fight: &Fight, it: It) -> f64 {
        0.0
    }
}

/// What everything that stays does to the squares, worked out again whenever one of them changes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Stood {
    /// Nobody gets onto these.
    pub shut: Squares,
    /// Nobody of side so-and-so gets onto these.
    pub to: [Squares; HEADS],
    /// Nobody and nothing gets from the inside of one of these to its outside, or in.
    pub fences: [Squares; 4],
    /// One step leads side so-and-so from the first square to the second.
    pub ways: [Option<(u8, u8, u8)>; 4],
    /// Whoever is on one of these is walked over.
    pub over: Squares,
}

/// Something that is told to the drawing of a move: what it is called, on which squares it is, whom it is about, and a
/// number.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Say {
    name: &'static str,
    /// (room for every square of a stage and where it gets to)
    sq: List<{ 2 * SQUARES }>,
    who: Heads,
    n: f64,
}

/// Something called `name`, without anything else said about it.
pub(crate) fn say(name: &'static str) -> Say {
    Say {
        name,
        sq: List::new(),
        who: Heads::new(),
        n: 0.0,
    }
}

impl Say {
    /// On `q` (and on what it was on already).
    pub fn at(mut self, q: At) -> Say {
        self.sq.push(q);
        self
    }

    /// On all of these, in their order.
    pub fn all(mut self, squares: impl IntoIterator<Item = At>) -> Say {
        squares.into_iter().for_each(|q| self.sq.push(q));
        self
    }

    /// It is about `v` (and about those it was about already).
    pub fn on(mut self, v: usize) -> Say {
        self.who.push(v);
        self
    }

    /// It is about all of these, in their order.
    pub fn whom(mut self, some: Heads) -> Say {
        self.who = some;
        self
    }

    /// Its number.
    pub fn n(mut self, n: f64) -> Say {
        self.n = n;
        self
    }
}

impl Fight {
    // ---- coming and going

    /// Something of a move of `me` comes onto the stage and stays.
    pub fn comes_to_stay(&mut self, me: usize, own: impl Into<Own>, span: Span, say: Say) -> It {
        let sn = self.now.sn;
        let until = match span {
            Span::Rounds(n) => self.rounds(n),
            Span::Turns(n) => sn + n + 1,
            Span::Open => NEVER,
        };
        let stay = Stay {
            id: self.came,
            by: me as u8,
            born: sn,
            until,
            busy: false,
            own: own.into(),
        };
        self.came += 1;
        // (who went out in the middle of its own move leaves nothing there any more)
        if !self.alive(me) {
            return stay.it();
        }
        self.stays.push(stay);
        self.stand_again();
        self.note(|f| What::Comes {
            id: stay.id,
            by: me,
            name: say.name.into(),
            sq: f.sqs(say.sq),
            who: say.who.into_iter().collect(),
            n: say.n,
        });
        let it = stay.it();
        // (nobody is left in the middle of what it shuts: something may have sent one back there meanwhile)
        for v in self.living() {
            if !self.of(v).away && self.stood.shut.has(self.at(v)) {
                self.later(self.still_moves(v), |fight| fight.put(v, fight.at(v)));
            }
        }
        // (its fighter, or the one it sits on, may have gone out over the hit that came with it)
        if self.is_lost(&stay) {
            self.end(it);
        }
        it
    }

    /// Says something for the drawing of what stays on the stage as `it`.
    pub fn does(&mut self, it: It, say: Say) {
        // (what somebody met on its way may have ended it)
        if self.stays_on(it) {
            self.say(Some(it.id), it.by, say);
        }
    }

    /// Says something for the drawing of the move that `me` plays.
    pub fn tell(&mut self, me: usize, say: Say) {
        // (its own move may have brought something down on it)
        if self.alive(me) {
            self.say(None, me, say);
        }
    }

    fn say(&mut self, id: Option<u32>, by: usize, say: Say) {
        self.note(|f| What::Does {
            id,
            by,
            name: say.name.into(),
            sq: f.sqs(say.sq),
            who: say.who.into_iter().collect(),
            n: say.n,
        });
    }

    fn place_of(&self, it: It) -> Option<usize> {
        self.stays.iter().position(|s| s.id == it.id)
    }

    /// Whether `it` is still on the stage.
    pub fn stays_on(&self, it: It) -> bool {
        self.place_of(it).is_some()
    }

    /// What stays as `it` is something else from now on: it has moved, or it remembers something.
    pub fn becomes(&mut self, it: It, own: impl Into<Own>) {
        if let Some(i) = self.place_of(it) {
            self.stays[i].own = own.into();
            self.stand_again();
        }
    }

    /// `it` is over.
    pub fn end(&mut self, it: It) {
        let Some(i) = self.place_of(it) else { return };
        let stay = self.stays.remove(i);
        self.stand_again();
        self.note(|_| What::Goes { id: it.id, by: it.by });
        stay.own.lasts().ends(self, it);
    }

    /// Ends everything that `which` picks: whose it is, and what it is.
    pub fn end_all(&mut self, which: impl Fn(usize, &Own) -> bool) {
        for stay in self.stays.clone() {
            if which(stay.by.into(), &stay.own) {
                self.end(stay.it());
            }
        }
    }

    /// Everything of `me` that stays on the stage just now, the oldest first.
    pub fn stays_of(&self, me: usize) -> impl Iterator<Item = (It, Own)> + '_ {
        let its = move |s: &&Stay| usize::from(s.by) == me;
        self.stays.iter().filter(its).map(|s| (s.it(), s.own))
    }

    /// Whether its fighter is out, or the one it sits on.
    pub fn is_lost(&self, stay: &Stay) -> bool {
        let lasts = stay.own.lasts();
        !lasts.outlives() && !self.alive(stay.by.into()) || lasts.on().is_some_and(|v| !self.alive(v))
    }

    /// Pieces of the floor have changed places: everything that stays on one of `moved` (from where, to where) is where that is
    /// now, and says so when the ride is over, in `beats`.
    pub fn carry_stays(&mut self, moved: &[(At, At)], beats: f64) {
        let to = |q: At| moved.iter().find(|m| m.0 == q).map_or(q, |m| m.1);
        let mut went = Vec::new();
        for stay in &mut self.stays {
            if let Some(own) = stay.own.lasts().carried(&to) {
                stay.own = own;
                went.push(stay.it());
            }
        }
        if went.is_empty() {
            return;
        }
        self.stand_again();
        self.later(beats, |fight| {
            for it in went {
                fight.does(it, say(CARRIED).all(moved.iter().flat_map(|m| [m.0, m.1])).n(beats));
            }
        });
    }

    /// Works out again what all of them do to the squares.
    pub fn stand_again(&mut self) {
        let mut stood = Stood::default();
        let (mut fences, mut ways) = (0, 0);
        for stay in &self.stays {
            let (lasts, it) = (stay.own.lasts(), stay.it());
            let side = self.field.side[it.by];
            stood.shut.join(lasts.stands(self, it));
            stood.over.join(lasts.walked_over(self, it));
            let bars = lasts.bars(self, it);
            if !bars.none() {
                for (_, to) in stood.to.iter_mut().enumerate().filter(|t| t.0 != usize::from(side)) {
                    to.join(bars);
                }
            }
            let fence = lasts.fence(self, it);
            if !fence.none() && fences < stood.fences.len() {
                stood.fences[fences] = fence;
                fences += 1;
            }
            if let Some((a, b)) = lasts.way(self, it).filter(|_| ways < stood.ways.len()) {
                stood.ways[ways] = Some((side, a as u8, b as u8));
                ways += 1;
            }
        }
        self.stood = stood;
    }

    // ---- asking them

    /// Asks all of them that are on the stage now, the oldest first, but for those that are answering.
    fn ask(&mut self, mut what: impl FnMut(&dyn Lasts, &mut Fight, It)) {
        if self.stays.is_empty() || self.now.won {
            return;
        }
        let mut ids = [0; MOST];
        let n = self.stays.len().min(MOST);
        for (id, stay) in ids.iter_mut().zip(&self.stays) {
            *id = stay.id;
        }
        for id in &ids[..n] {
            // (one may have ended another one)
            let Some(stay) = self.stays.iter_mut().find(|s| s.id == *id && !s.busy) else {
                continue;
            };
            stay.busy = true;
            let stay = *stay;
            what(stay.own.lasts(), self, stay.it());
            if let Some(i) = self.place_of(stay.it()) {
                self.stays[i].busy = false;
            }
        }
    }

    /// The turn of `who` starts: what is over goes, and the others are asked.
    pub fn stays_start(&mut self, who: usize) {
        for stay in self.stays.clone() {
            if stay.until <= self.now.sn {
                self.end(stay.it());
            }
        }
        self.ask(|lasts, fight, it| lasts.turn_starts(fight, it, who));
    }

    /// The turn of `who` is over.
    pub fn stays_end(&mut self, who: usize) {
        self.ask(|lasts, fight, it| lasts.turn_ends(fight, it, who));
    }

    /// The beats of the turn of `who` up to number `beat` go by, for as many of them as haven't yet. (In a head no time
    /// goes by.)
    pub fn beats(&mut self, who: usize, beat: u8) {
        while self.is_real() && self.now.beats < beat {
            self.now.beats += 1;
            let k = self.now.beats;
            self.set_time(self.now.hit - 4.0 + f64::from(k));
            self.ask(|lasts, fight, it| lasts.beat(fight, it, who, k));
        }
    }

    /// `who` got from one square to another.
    pub fn has_moved(&mut self, who: usize, from: At, to: At, how: How) {
        self.ask(|lasts, fight, it| lasts.moved(fight, it, who, from, to, how));
    }

    /// The walk of `who` is over, if it is walking.
    pub fn halt(&mut self, who: usize) {
        if self.now.walks == Some(who as u8) {
            self.now.halted = true;
        }
    }

    /// A hit is about to land.
    pub fn about_to_land(&mut self, blow: &mut Blow) {
        self.ask(|lasts, fight, it| {
            if blow.d > 0.0 {
                lasts.blow(fight, it, blow);
            }
        });
    }

    /// A hit has landed, or was stopped.
    pub fn has_landed(&mut self, blow: &Blow, took: u16) {
        self.ask(|lasts, fight, it| lasts.landed(fight, it, blow, took));
    }

    /// The health that `who` keeps instead of going out, if something saves it.
    pub fn saved(&mut self, who: usize) -> Option<u16> {
        let mut left = None;
        self.ask(|lasts, fight, it| {
            if left.is_none() {
                left = lasts.saves(fight, it, who);
            }
        });
        left
    }

    /// `who` is out: what is its own or sits on it is over, and the others are asked.
    pub fn stays_without(&mut self, who: usize) {
        for stay in self.stays.clone() {
            if self.is_lost(&stay) {
                self.end(stay.it());
            }
        }
        self.ask(|lasts, fight, it| lasts.out(fight, it, who));
    }

    /// What plays the turn of `who`, or its walk: the first thing that takes it, unless it has to climb out of another one.
    pub fn taken(&self, who: usize) -> Option<(It, Takes)> {
        let takes = |s: &Stay| (s.it(), s.own.lasts().takes(self, s.it(), who));
        let all: Vec<(It, Takes)> = (self.stays.iter().map(takes))
            .filter(|t| t.1 != Takes::Nothing)
            .collect();
        let climbs = all.iter().find(|t| t.1 == Takes::Climb);
        climbs.or(all.first()).copied()
    }

    /// Lets `it` play that.
    pub fn let_play(&mut self, it: It, who: usize) {
        self.ask(|lasts, fight, other| {
            if other == it {
                lasts.plays(fight, it, who);
            }
        });
    }

    /// Whether something spoils the move of `who`, and does something else instead.
    pub fn spoilt(&mut self, who: usize, slot: Slot, aim: Aim) -> bool {
        let mut spoilt = false;
        self.ask(|lasts, fight, it| spoilt = spoilt || lasts.spoils(fight, it, who, slot, aim));
        spoilt
    }

    /// Whether `who` runs into something nobody sees on its step from one square to the next.
    pub fn runs_into(&mut self, who: usize, from: At, to: At) -> bool {
        let mut stopped = false;
        if self.is_real() {
            self.ask(|lasts, fight, it| stopped = stopped || lasts.in_the_way(fight, it, who, from, to));
        }
        stopped
    }

    /// What `who` can do with its turn, `steps` being how far it walks at most.
    pub fn limits(&self, who: usize, steps: u8) -> Limits {
        let mut limits = Limits {
            steps,
            through: false,
            over: false,
            hits: true,
            specials: true,
            either: false,
        };
        for stay in &self.stays {
            stay.own.lasts().limits(self, stay.it(), who, &mut limits);
        }
        limits
    }

    /// How often something that covers `squares` hits `who`.
    pub fn times(&self, who: usize, squares: Squares) -> usize {
        let covered = self.body(who).both(squares).many();
        let times = |s: &Stay| s.own.lasts().times(self, s.it(), who, covered);
        self.stays.iter().map(times).max().unwrap_or(1)
    }

    /// What the floor means to `who`.
    pub fn floor(&self, who: usize) -> Floor {
        let mut floor = Floor {
            cost: [0.0; SQUARES],
            step: 0.0,
            stops: Squares::NONE,
        };
        for stay in &self.stays {
            stay.own.lasts().floor(self, stay.it(), who, &mut floor);
        }
        floor
    }

    /// What all that stays on the stage is worth to the side of `me`, in average hits.
    pub fn worth_of_stays(&self, me: usize) -> f64 {
        let worth = |s: &Stay| {
            let w = s.own.lasts().worth(self, s.it());
            if self.against(me, s.by.into()) { -w } else { w }
        };
        self.stays.iter().map(worth).sum()
    }
}

#[cfg(test)]
mod tests;
