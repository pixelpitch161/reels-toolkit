//! Ophicleide, the snake game: The old computer game come alive: it winds round you, grows, and fills the stage.

use std::iter::once;

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "OPHICLEIDE",
    size: Size::Medium,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Coil",
            "Its body lies on the last three squares it walked, in the enemies' way. On the big beat it tightens: an enemy is squeezed harder for every piece of snake next to it. Each squeeze makes it a square longer.",
        ),
        Move::new(
            "SHED SKIN",
            "Slips out of its skin: the new head strikes an enemy up to 3 squares away. The old body stays for two rounds as a pale, hollow fence, and its keys clap shut on every enemy beside it, now and whenever one steps next to it.",
        ),
        Move::new(
            "SNAKE",
            "The stage becomes the old computer game. The snake races straight ahead, out over one edge and in again at the opposite one, may turn once, and bites every enemy on its 12 squares. Each bite makes it longer.",
        ),
        Move::new(
            "BAD HAIR DAY",
            "Snakes sprout from its head like Medusa's and look down all eight lines at once. The first enemy in each line turns to stone: it is hit hard and misses its next turn. Whoever stands off the lines is safe.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::All(can_squeeze, coil),
        Act::Foe(within_three, shed_skin),
        Act::Own(races, snake),
        Act::All(somebody_in_line, bad_hair_day),
    ])
    .walk(Slot::Ability, Walk::far(3))
    .ways(Slot::Ability, winds)
    .walk(Slot::Lv3, Walk::STILL)
    // (it takes a beat to slip out of a skin)
    .lead(|slot, _| if slot == Slot::Lv2 { 1.0 } else { 0.0 }),
);

/// How many squares its body lies on at first, and at most.
const SHORT: usize = 3;
const LONG: usize = 7;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// Its body.
    Snake(Snake),
    /// The skin of SHED SKIN.
    Skin(Skin),
    /// The stone that BAD HAIR DAY makes of an enemy.
    Stone {
        /// Of whom.
        on: u8,
    },
}

impl Lasts for Own {
    fn stands(&self, _: &Fight, _: It) -> Squares {
        match self {
            Own::Skin(skin) => skin.at.into_iter().collect(),
            _ => Squares::NONE,
        }
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Stone { on } => Some(on.into()),
            _ => None,
        }
    }

    fn outlives(&self) -> bool {
        matches!(self, Own::Stone { .. })
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Snake(s) => s.holds_together(fight, it),
            Own::Stone { on } if usize::from(on) == who => fight.does(it, say("pigeon").on(who)),
            _ => {}
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, _: usize, _: u8) {
        if let Own::Snake(s) = *self {
            s.holds_together(fight, it);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Snake(s) => s.holds_together(fight, it),
            // (the turn it misses takes no time: the pigeon gets some)
            Own::Stone { on } if usize::from(on) == who => fight.later(2.0, |fight| fight.end(it)),
            _ => {}
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At, how: How) {
        match *self {
            Own::Snake(s) if it.by == who => s.crawls(fight, it, from, how),
            Own::Snake(s) => s.holds_together(fight, it),
            Own::Skin(skin) if fight.against(it.by, who) && skin.beside(fight, to) && !skin.had(fight, who) => {
                skin.claps(fight, it, who);
                fight.bites(it, who, 0.35);
            }
            _ => {}
        }
    }

    fn ends(&self, fight: &mut Fight, it: It) {
        if let Own::Snake(s) = *self
            && !s.swollen(fight, it.by)
        {
            fight.spread(it.by, Squares::NONE);
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let gone = |row: Row| row.into_iter().map(to).collect::<Row>();
        match *self {
            Own::Snake(s) if gone(s.at) != s.at => Some(Own::Snake(Snake { at: gone(s.at), ..s }).into()),
            Own::Skin(s) if gone(s.at) != s.at => Some(Own::Skin(Skin { at: gone(s.at), ..s }).into()),
            _ => None,
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        let average = fight.field.average;
        match *self {
            // (it would bite off its own tail there)
            Own::Snake(s) if it.by == who => s.at.into_iter().for_each(|q| floor.cost[q] += 0.2 * average),
            Own::Skin(skin) if fight.against(it.by, who) && !skin.had(fight, who) => {
                let beside = (0..fight.field.stage.n()).filter(|&q| skin.beside(fight, q));
                beside.for_each(|q| floor.cost[q] += 0.35 * average * fight.field.strength[it.by]);
            }
            _ => {}
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Snake(s) => 0.05 * f64::from(s.long) + 0.02 * s.at.len() as f64,
            Own::Skin(skin) => {
                let near = |v: &usize| skin.at.into_iter().any(|q| fight.far(q, *v) <= 2);
                0.1 + 0.15 * fight.foes(it.by).into_iter().filter(near).count() as f64
            }
            Own::Stone { .. } => 0.0,
        }
    }
}

// ---- its body

/// The body of the snake, behind the ball.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Snake {
    /// The squares it lies on, from the one behind the head to the tail.
    at: Row,
    /// How many squares long it is, once it has crawled that far and nobody is in its way.
    long: u8,
}

impl Snake {
    const NEW: Snake = Snake {
        at: Row::new(),
        long: SHORT as u8,
    };

    /// The same snake with its body on `squares`, one after the other behind `head`: as far as each is next to the one
    /// before and nobody else is there, and no longer than leaves the others room to walk.
    fn on(self, fight: &Fight, me: usize, head: At, squares: impl IntoIterator<Item = At>) -> Snake {
        let there = |q: At| fight.free(q) || fight.who(q) == Some(me) && !fight.shut(q);
        let room = (0..fight.field.stage.n()).filter(|&q| there(q)).count();
        let most = usize::from(self.long).min(room.saturating_sub(fight.living().len() + 2));
        let (mut at, mut last) = (Row::new(), head);
        for q in squares {
            let next = fight.dist(last, q) == 1 && !fight.parted(last, q);
            if at.len() == most || !next || !there(q) || q == head || at.has(q) {
                break;
            }
            at.push(q);
            last = q;
        }
        Snake { at, ..self }
    }

    /// It lies like this from now on; `old` is every square it was on. Tells how it `lies`: the square of its head, those it is
    /// on, and those it has left; n is how many it is on.
    fn lies(self, fight: &mut Fight, it: It, old: impl IntoIterator<Item = At>) {
        let (me, head) = (it.by, fight.at(it.by));
        // (who is gone from the stage, or swollen by a hornet, has no room for a body)
        let bare = fight.of(me).away || self.swollen(fight, me);
        let at = if bare { Row::new() } else { self.at };
        fight.becomes(it, Own::Snake(Snake { at, ..self }));
        if !bare {
            fight.spread(me, at.into_iter().collect());
        }
        let left = old.into_iter().filter(|&q| q != head && !at.has(q));
        fight.does(it, say("lies").at(head).all(at).all(left).n(at.len() as f64));
    }

    /// Whether something else has made its fighter as wide as it is now.
    fn swollen(&self, fight: &Fight, me: usize) -> bool {
        let its = |s: Snake| s.at.into_iter().collect::<Squares>();
        let there = snake_of(fight, me).map_or(Squares::NONE, |(_, s)| its(s));
        !fight.of(me).also.without(there.and(its(*self))).none()
    }

    /// Its head has got from `from` to where it is, and the body comes after it over the same squares. Where its head was
    /// thrown to it can't follow: it is drawn in, and grows out again on the next steps.
    fn crawls(self, fight: &mut Fight, it: It, from: At, how: How) {
        let head = fight.at(it.by);
        let mut over = Row::new();
        if how == How::Step || self.at.first().is_none_or(|q| fight.dist(q, head) != 1) {
            let back = fight.row(head, fight.field.stage.dir_to(head, from), Line::runs(3));
            if let Some(i) = back.into_iter().position(|q| q == from) {
                over = back.at_most(i + 1);
            }
        }
        let now = self.on(fight, it.by, head, over.into_iter().chain(self.at));
        now.lies(fight, it, once(from).chain(self.at));
    }

    /// Where somebody has got onto a piece of it, the rest behind that is gone.
    fn holds_together(self, fight: &mut Fight, it: It) {
        let also = fight.of(it.by).also;
        let there = self.at.into_iter().take_while(|&q| also.has(q)).count();
        if there < self.at.len() || !self.at.is_empty() && self.swollen(fight, it.by) {
            let at = self.at.at_most(there);
            Snake { at, ..self }.lies(fight, it, self.at);
        }
    }

    /// It gets `n` squares longer, and they pop on at its tail where there is room.
    fn grows(self, fight: &mut Fight, it: It, n: usize) {
        let (me, head) = (it.by, fight.at(it.by));
        let long = (usize::from(self.long) + n).min(LONG);
        let mut squares = self.at;
        for _ in 0..n {
            let tail = squares.last().unwrap_or(head);
            let before = match squares.len() {
                0 => fight.nearest(me).map_or(tail, |v| fight.at(v)),
                1 => head,
                len => squares.get(len - 2).unwrap_or(head),
            };
            let on = fight.field.stage.dir_to(before, tail);
            match fight.beside_towards(tail, on).filter(|&q| !squares.has(q)) {
                Some(q) if squares.len() < long => squares.push(q),
                _ => break,
            }
        }
        let now = Snake {
            long: long as u8,
            ..self
        };
        now.on(fight, me, head, squares).lies(fight, it, self.at);
    }
}

/// The snake of `me`, if its body lies on the stage.
fn snake_of(fight: &Fight, me: usize) -> Option<(It, Snake)> {
    fight.stays_of(me).find_map(|(it, own)| match own {
        All::Ophicleide(Own::Snake(s)) => Some((it, s)),
        _ => None,
    })
}

/// The squares it has just walked over, the last one first.
fn came_over(fight: &Fight) -> Row {
    let way = once(fight.now.start.into()).chain(fight.now.path);
    let mut way: Vec<At> = way.collect();
    way.pop();
    way.into_iter().rev().take(LONG).collect()
}

/// Its body after its walk: the one on the stage, or a new one on the squares it has just walked over.
fn snake_now(fight: &Fight, me: usize) -> Snake {
    match snake_of(fight, me) {
        Some((_, s)) => s,
        None => Snake::NEW.on(fight, me, fight.at(me), came_over(fight)),
    }
}

/// The same, on the stage from now on: a new one has come out of the ball on its way, step by step.
fn its_snake(fight: &mut Fight, me: usize) -> (It, Snake) {
    if let Some(there) = snake_of(fight, me) {
        return there;
    }
    let (now, steps) = (snake_now(fight, me), fight.stepped(me));
    let way: Vec<At> = once(fight.now.start.into()).chain(fight.now.path).collect();
    let mut it = None;
    fight.later(-3.0, |fight| {
        it = Some(fight.comes_to_stay(me, Own::Snake(Snake::NEW), Span::Open, say("snake").at(way[0])));
    });
    let it = it.expect("it has just come");
    let on = way.len() - 1;
    for i in 1..on {
        let time = steps.get(i - 1).copied().unwrap_or(0.0);
        let behind = way[..i].iter().rev().copied();
        fight.later(time, |fight| {
            let lies = say("lies").at(way[i]).all(behind.clone());
            fight.does(it, lies.n(i.min(SHORT) as f64));
        });
    }
    if on > 0 {
        let time = steps.last().copied().unwrap_or(0.0);
        fight.later(time, |fight| now.lies(fight, it, came_over(fight)));
    }
    (it, now)
}

// ---- Coil

/// What every piece of it next to an enemy is worth.
const SQUEEZE: f64 = 0.3;

/// How many pieces of a snake on `squares` are next to `foe`, its head on `head` too. More than five don't count.
fn round_it(fight: &Fight, head: At, squares: Row, foe: usize) -> usize {
    let on = fight.at(foe);
    let there = |&q: &At| fight.far(q, foe) <= 1 && !fight.parted(q, on);
    once(head).chain(squares).filter(there).count().min(5)
}

fn can_squeeze(fight: &Fight, me: usize) -> bool {
    let (head, s) = (fight.at(me), snake_now(fight, me));
    let foes = fight.foes(me).into_iter();
    foes.map(|v| round_it(fight, head, s.at, v)).sum::<usize>() > 0
}

/// Every way of up to three steps that brings its body next to somebody: to each square the one with the most of it there.
fn winds(fight: &Fight, me: usize, most: u8) -> Vec<Row> {
    let (from, foes, floor) = (fight.at(me), fight.foes(me), fight.floor(me));
    let s = snake_of(fight, me).map_or(Snake::NEW, |(_, s)| s);
    let cost = |q: At| (floor.cost[q] + fight.trap(me, q).map_or(0.0, |t| t.0)) / fight.field.average;
    let mut best: Vec<(f64, Row)> = Vec::new();
    let mut ways = vec![(Row::new(), 0.0)];
    let mut i = 0;
    while let Some(&(way, price)) = ways.get(i) {
        i += 1;
        let at = way.last().unwrap_or(from);
        let behind = way
            .reversed()
            .into_iter()
            .skip(1)
            .chain((!way.is_empty()).then_some(from));
        let lies = s.on(fight, me, at, behind.chain(s.at));
        let round: usize = foes.into_iter().map(|v| round_it(fight, at, lies.at, v)).sum();
        let worth = SQUEEZE * round as f64 - price - 0.01 * way.len() as f64;
        if round > 0 {
            match best.iter_mut().find(|b| b.1.last().unwrap_or(from) == at) {
                Some(old) if old.0 < worth => *old = (worth, way),
                Some(_) => {}
                None => best.push((worth, way)),
            }
        }
        if way.len() >= usize::from(most) || floor.stops.has(at) && !way.is_empty() {
            continue;
        }
        for q in Dir::ALL.into_iter().filter_map(|dir| fight.step(at, dir)) {
            let nobody = fight.who(q).is_none_or(|v| v == me);
            if nobody && q != from && !way.has(q) && !fight.shut_to(q, me) {
                let mut on = way;
                on.push(q);
                ways.push((on, price + cost(q)));
            }
        }
    }
    best.sort_by(|a, b| b.0.total_cmp(&a.0));
    best.into_iter().take(12).map(|b| b.1).collect()
}

/// Tells whom it `squeezes`, and with how many pieces.
fn coil(fight: &mut Fight, me: usize) {
    let (it, s) = its_snake(fight, me);
    let head = fight.at(me);
    let round = |v: usize| round_it(fight, head, s.at, v);
    let round: Vec<(usize, usize)> = fight.foes(me).into_iter().map(|v| (v, round(v))).collect();
    for &(foe, n) in round.iter().filter(|r| r.1 > 0) {
        fight.does(it, say("squeezes").on(foe).at(fight.at(foe)).n(n as f64));
    }
    for &(foe, n) in round.iter().filter(|r| r.1 > 0) {
        fight.hit(me, foe, SQUEEZE * n as f64);
    }
    fight.later(0.5, |fight| {
        if let Some((it, s)) = snake_of(fight, me) {
            s.grows(fight, it, 1);
        }
    });
}

// ---- SHED SKIN

/// The skin it has slipped out of.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Skin {
    /// The squares it lies on, from its open front end to the tail.
    at: Row,
    /// On whom its keys have clapped shut in turn `sn`, a bit each.
    bitten: u8,
    sn: u16,
}

impl Skin {
    fn beside(&self, fight: &Fight, q: At) -> bool {
        self.at.into_iter().any(|t| fight.dist(t, q) == 1)
    }

    /// Whether its keys have clapped shut on `who` in this turn already.
    fn had(&self, fight: &Fight, who: usize) -> bool {
        self.sn == fight.now.sn && self.bitten >> who & 1 == 1
    }

    /// Its keys clap shut on `who`, once a turn. Tells on whom it `claps`, and with which of its squares. As it is then.
    fn claps(mut self, fight: &mut Fight, it: It, who: usize) -> Skin {
        if self.sn != fight.now.sn {
            (self.sn, self.bitten) = (fight.now.sn, 0);
        }
        self.bitten |= 1 << who;
        fight.becomes(it, Own::Skin(self));
        let next_to_it = self.at.only(|q| fight.far(q, who) <= 1);
        fight.does(it, say("claps").on(who).all(next_to_it));
        self
    }
}

/// (Without a body there is no skin to slip out of.)
fn within_three(fight: &Fight, me: usize) -> Heads {
    match snake_now(fight, me).at.is_empty() {
        true => Heads::new(),
        false => fight.near(me, 3),
    }
}

/// Where it slips to: one or two free squares on, until it is next to `foe`. When it is there already, a square round it.
fn slips(fight: &Fight, me: usize, foe: usize) -> Row {
    let taken: Squares = (0..fight.field.stage.n()).filter(|&q| fight.who(q).is_some()).collect();
    let (tail, mut way, mut at) = (fight.of(me).also, Row::new(), fight.at(me));
    while way.len() < 2 {
        let next = if fight.far(at, foe) > 1 {
            fight.next_on_way(at, fight.body(foe), taken.without(fight.body(foe)))
        } else if way.is_empty() {
            let round = fight.spots(at, 1).filter(|&q| fight.far(q, foe) == 1);
            let off = |q: At| tail.map(|t| fight.straight(t, q)).fold(f64::INFINITY, f64::min);
            best_of(round, |q| off(q) - 0.5 * fight.straight(q, fight.at(foe)))
        } else {
            None
        };
        let Some(q) = next.filter(|&q| fight.free(q) && !way.has(q)) else {
            break;
        };
        way.push(q);
        at = q;
    }
    way
}

/// Tells of the old one that it `pales`. Then its skin comes with the squares it lies on, and out of that a new snake (n is 1),
/// which `strikes` (at whom, and on which square).
fn shed_skin(fight: &mut Fight, me: usize, foe: usize) {
    let (it, old) = its_snake(fight, me);
    let (from, way) = (fight.at(me), slips(fight, me, foe));
    fight.later(-3.0, |fight| fight.does(it, say("pales").on(foe)));
    let mut skin = Skin {
        at: old.at,
        bitten: 0,
        sn: 0,
    };
    let mut both = None;
    fight.later(-1.0, |fight| {
        // (it has one skin at a time)
        fight.end_all(|by, own| by == me && matches!(own, All::Ophicleide(Own::Snake(_) | Own::Skin(_))));
        let skin = fight.comes_to_stay(me, Own::Skin(skin), Span::Rounds(2), say("skin").at(from).all(old.at));
        let new = fight.comes_to_stay(me, Own::Snake(Snake::NEW), Span::Open, say("snake").at(from).n(1.0));
        both = Some((skin, new));
    });
    for (i, q) in way.into_iter().enumerate() {
        let beats = if way.len() == 1 { 0.0 } else { 0.5 * (1.0 - i as f64) };
        let slide = Way::slides(0.9 / way.len() as f64).landing();
        fight.later(-0.1 - beats, |fight| fight.send(me, q, slide));
    }
    let Some((its, new)) = both else { return };
    fight.does(new, say("strikes").on(foe).at(fight.at(foe)));
    fight.hit(me, foe, 1.0);
    // Its keys clap shut from the front end to the tail, one after the other.
    let first = |v: usize| skin.at.into_iter().position(|q| fight.far(q, v) <= 1);
    let beside: Vec<(usize, usize)> = fight
        .foes(me)
        .into_iter()
        .filter_map(|v| Some((first(v)?, v)))
        .collect();
    for (i, v) in beside {
        fight.later(0.2 + 0.12 * i as f64, |fight| {
            if fight.stays_on(its) {
                skin = skin.claps(fight, its, v);
                fight.hit(me, v, 0.4);
            }
        });
    }
}

// ---- SNAKE

/// How many squares it races over at most.
const RACE: usize = 12;

/// A way it can race.
struct Race {
    /// The squares it gets over, up to the last one with somebody to bite.
    way: Row,
    /// Whom it bites, and on which of them, from 0.
    bites: Vec<(usize, usize)>,
    /// How often it leaves the stage on one side and comes in on the other.
    round: usize,
    /// Whether it turns on its way.
    turns: bool,
}

/// Where it gets to towards `dir` when it turns after `turn` squares (0: not at all), to its right (`side` 0) or left. It races
/// over gaps, up to a wall or its own way, and in again at the opposite edge.
fn race(fight: &Fight, me: usize, mut dir: Dir, turn: u8, side: u8) -> Race {
    let (stage, from) = (&fight.field.stage, fight.at(me));
    let (w, h) = (stage.map.w() as i8, stage.map.h() as i8);
    let (mut s, mut way, mut round) = (fight.field.sq(from), Row::new(), 0);
    let mut rounds = List::<RACE>::new();
    let mut gaps = 0;
    while way.len() < RACE && gaps < 12 {
        if turn > 0 && way.len() == usize::from(turn) && gaps == 0 {
            dir = dir.turned(if side == 0 { 2 } else { -2 });
        }
        let next = (s.c + dir.dc(), s.r + dir.dr());
        s = Sq::new(next.0.rem_euclid(w), next.1.rem_euclid(h));
        round += usize::from((s.c, s.r) != next);
        let Some(q) = stage.find(s) else {
            gaps += 1;
            continue;
        };
        if q == from || way.has(q) || fight.shut(q) || fight.parted(from, q) {
            break;
        }
        gaps = 0;
        way.push(q);
        rounds.push(round);
    }
    let mut bites: Vec<(usize, usize)> = Vec::new();
    for (i, q) in way.into_iter().enumerate() {
        if let Some(v) = fight.who(q).filter(|&v| fight.foes(me).has(v))
            && !bites.iter().any(|b| b.1 == v)
        {
            bites.push((i, v));
        }
    }
    let long = bites.last().map_or(0, |b| b.0 + 1);
    Race {
        way: way.at_most(long),
        round: long.checked_sub(1).and_then(|i| rounds.get(i)).unwrap_or(0),
        turns: turn > 0 && usize::from(turn) < long,
        bites,
    }
}

/// The two best looking ways to everybody it can bite, and to all it can bite with one: best of all once over an edge, neither
/// too short nor too long.
fn races(fight: &Fight, me: usize) -> Vec<Aim> {
    if fight.of(me).dug {
        return Vec::new();
    }
    let mut found: Vec<(u8, f64, Aim)> = Vec::new();
    for dir in [0, 2, 4, 6].map(Dir) {
        for n in (0..RACE as u8).chain(16..16 + RACE as u8) {
            let (turn, side) = (n % 16, n / 16);
            let r = race(fight, me, dir, turn, side);
            // (one that ends before it turns is the straight one)
            if r.bites.is_empty() || r.turns != (n > 0) || n == 16 {
                continue;
            }
            let whom = r.bites.iter().fold(0, |all, b| all | 1 << b.1);
            let edge = if r.round == 1 { 2.0 } else { 0.0 };
            let look = edge - 0.3 * (r.way.len() as f64 - 7.0).abs() - 0.2 * f64::from(u8::from(r.turns));
            found.push((whom, look, Aim::Far(dir, n)));
        }
    }
    found.sort_by(|a, b| (a.0, b.1).partial_cmp(&(b.0, a.1)).expect("numbers"));
    let nth = |i: usize| found[..i].iter().filter(|f| f.0 == found[i].0).count();
    (0..found.len()).filter(|&i| nth(i) < 2).map(|i| found[i].2).collect()
}

/// Tells of the `race`: the square it starts on and all it gets over (n is how many beats it takes for each, the last one being
/// reached on the big beat), of what `was` its body, of every `bite` (on whom, on which square), and where it is `back`.
fn snake(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Far(dir, n) = aim else { return };
    let r = race(fight, me, dir, n % 16, n / 16);
    let Some(last) = r.way.len().checked_sub(1) else { return };
    let (from, tick) = (
        fight.at(me),
        match last {
            0..=2 => 1.0,
            3..=5 => 0.5,
            _ => 0.25,
        },
    );
    fight.tell(me, say("race").at(from).all(r.way).n(tick));
    if let Some((it, s)) = snake_of(fight, me) {
        fight.later(-3.4, |fight| fight.does(it, say("plays")));
        fight.tell(me, say("was").all(s.at));
    }
    // (it ends in front of the last one it bites)
    let there = |q: &At| fight.free(*q) || fight.who(*q) == Some(me) && !fight.shut(*q);
    let end = r.way.at_most(last).reversed().into_iter().find(there);
    let bites = r.bites.len();
    for (i, &(on, foe)) in r.bites.iter().enumerate() {
        fight.later(-tick * (last - on) as f64, |fight| {
            if on == last
                && let Some(q) = end
            {
                fight.send(me, q, Way::AT_ONCE);
            }
            fight.tell(me, say("bite").on(foe).all(r.way.get(on)));
            fight.hit(me, foe, if i == 0 { 1.8 } else { 0.8 });
        });
    }
    fight.later(0.5, |fight| {
        if !fight.alive(me) || fight.of(me).away {
            return;
        }
        let head = fight.at(me);
        let behind = r
            .way
            .reversed()
            .into_iter()
            .skip_while(|&q| q != head)
            .skip(1)
            .chain(once(from));
        let (it, s) = snake_of(fight, me).unwrap_or_else(|| {
            let it = fight.comes_to_stay(me, Own::Snake(Snake::NEW), Span::Open, say("snake").at(head));
            (it, Snake::NEW)
        });
        let long = (usize::from(s.long) + bites).min(LONG) as u8;
        let now = Snake { long, ..s }.on(fight, me, head, behind);
        now.lies(fight, it, s.at);
        fight.does(it, say("back").at(head));
    });
}

// ---- BAD HAIR DAY

/// How far it looks towards `dir`: up to the first enemy there, if there is one, and who that is.
fn looks(fight: &Fight, me: usize, dir: Dir) -> (Row, Option<usize>) {
    let row = fight.row(fight.at(me), dir, Line::flies(FAR));
    let foe = |q: At| fight.who(q).filter(|&v| fight.foes(me).has(v));
    match row.into_iter().position(|q| foe(q).is_some()) {
        Some(i) => (row.at_most(i + 1), row.get(i).and_then(foe)),
        None => (row, None),
    }
}

fn somebody_in_line(fight: &Fight, me: usize) -> bool {
    Dir::ALL.into_iter().any(|dir| looks(fight, me, dir).1.is_some())
}

/// Tells of every `look`: from where, over which squares, n being the direction, and whom it turns to stone. The stone stays
/// until a pigeon has sat on it for the turn that is missed.
fn bad_hair_day(fight: &mut Fight, me: usize) {
    let from = fight.at(me);
    let mut there = Heads::new();
    for dir in Dir::ALL {
        let (row, foe) = looks(fight, me, dir);
        let look = say("look").at(from).all(row).n(f64::from(dir.0));
        fight.tell(me, foe.into_iter().fold(look, |look, v| look.on(v)));
        if let Some(v) = foe.filter(|&v| !there.has(v)) {
            there.push(v);
        }
    }
    let there = there.sorted_by(|v| (fight.apart(me, v), fight.hp(v)));
    for (i, foe) in there.into_iter().enumerate() {
        fight.hit(me, foe, if i == 0 { 1.6 } else { 0.7 });
        if fight.alive(foe) {
            fight.end_all(|_, own| matches!(own, All::Ophicleide(Own::Stone { on }) if usize::from(*on) == foe));
            fight.sign_unseen(foe, Sign::Freeze, 1, me);
            fight.comes_to_stay(
                me,
                Own::Stone { on: foe as u8 },
                Span::Open,
                say("stone").on(foe).at(fight.at(foe)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    /// The squares its body lies on, from the head to the tail.
    fn lies(fight: &Fight) -> Vec<(i8, i8)> {
        let s = snake_of(fight, 0).map_or(Snake::NEW, |s| s.1);
        let square = |q: At| (fight.field.sq(q).c, fight.field.sq(q).r);
        s.at.into_iter().map(square).collect()
    }

    #[test]
    fn its_body_lies_where_it_walked_and_squeezes_with_every_piece() {
        let mut fight = on_stage(&[("OPHICLEIDE", (0, 3)), ("TUBA", (3, 3))]);
        turn(
            &mut fight,
            0,
            &[(1, 2), (2, 2), (3, 2)],
            Some((Slot::Ability, Aim::All)),
        );
        let once = losses(&fight, 1);
        assert_eq!(once.len(), 1);
        assert_eq!(
            lies(&fight),
            [(2, 2), (1, 2), (0, 3), (0, 4)],
            "three squares, and one more for the squeeze"
        );
        // Next time it goes further round, and there is more of it.
        turn(&mut fight, 0, &[(4, 3), (4, 4)], Some((Slot::Ability, Aim::All)));
        assert_eq!(lies(&fight).len(), 5);
        let twice = losses(&fight, 1);
        assert!(twice[1].1 > once[0].1, "{twice:?}");
    }

    #[test]
    fn nobody_steps_over_its_body_and_every_piece_can_be_hit() {
        let mut fight = on_stage(&[("OPHICLEIDE", (0, 3)), ("TUBA", (2, 4))]);
        turn(
            &mut fight,
            0,
            &[(1, 3), (2, 3), (3, 3)],
            Some((Slot::Ability, Aim::All)),
        );
        assert_eq!(lies(&fight)[..3], [(2, 3), (1, 3), (0, 3)]);
        walks(&mut fight, 1, &[(1, 4), (1, 3)]);
        assert_eq!(sq(&fight, 1), (1, 4), "it stops in front of it");
        let on = q(&fight, 1, 3);
        assert_eq!(fight.foes_on(1, Squares::just(on)).first(), Some(0));
        assert_eq!(fight.apart(1, 0), 1);
    }

    #[test]
    fn it_is_never_longer_than_seven() {
        let mut fight = on_stage(&[("OPHICLEIDE", (1, 1)), ("DRUMS", (3, 3))]);
        for path in [
            [(2, 2), (3, 2), (4, 2)],
            [(5, 3), (4, 4), (3, 4)],
            [(2, 4), (2, 3), (2, 2)],
            [(3, 2), (4, 3), (4, 4)],
            [(3, 4), (2, 4), (2, 3)],
            [(2, 2), (3, 2), (4, 2)],
        ] {
            fight.of_mut(1).hp = 1000;
            turn(&mut fight, 0, &path, Some((Slot::Ability, Aim::All)));
        }
        assert!(lies(&fight).len() <= LONG);
        assert_eq!(snake_of(&fight, 0).unwrap().1.long, LONG as u8);
    }

    #[test]
    fn a_shed_skin_claps_shut_on_who_steps_next_to_it() {
        let mut fight = on_stage(&[("OPHICLEIDE", (0, 3)), ("TUBA", (5, 3))]);
        turn(&mut fight, 0, &[(1, 3), (2, 3)], Some((Slot::Lv2, Aim::Foe(1))));
        assert_eq!(sq(&fight, 0), (4, 3), "two squares out of its skin");
        assert_eq!((losses(&fight, 1).len(), lies(&fight)), (1, vec![(3, 3), (2, 3)]));
        walks(&mut fight, 1, &[(4, 2), (3, 1), (2, 2)]);
        assert_eq!(losses(&fight, 1).len(), 2, "the keys clap shut on it");
        assert!(fight.shut(q(&fight, 1, 3)));
        // Two rounds, and it is dust.
        walks(&mut fight, 0, &[]);
        walks(&mut fight, 1, &[]);
        assert!(fight.shut(q(&fight, 1, 3)));
        walks(&mut fight, 0, &[]);
        assert!(!fight.shut(q(&fight, 1, 3)));
    }

    #[test]
    fn it_leaves_the_stage_on_one_side_and_bites_from_the_other() {
        let mut fight = on_stage(&[("OPHICLEIDE", (4, 3)), ("TUBA", (2, 3))]);
        let way = race(&fight, 0, Dir(0), 0, 0);
        assert_eq!((way.way.len(), way.round), (5, 1));
        play_at(&mut fight, 0, Slot::Lv3, Aim::Far(Dir(0), 0));
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 0)), (1, (1, 3)));
        assert_eq!(lies(&fight), [(0, 3)], "the rest of it is still behind the edge");
        assert_eq!(snake_of(&fight, 0).unwrap().1.long, 4);
    }

    #[test]
    fn it_bites_everybody_on_its_way() {
        let who = [
            ("OPHICLEIDE", (3, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (5, 3)),
            ("HARP", (1, 4)),
        ];
        let mut fight = on_stage(&who);
        let aims = fight.act(0, Slot::Lv3).aims(&fight, 0);
        let both =
            |aim: &&Aim| matches!(**aim, Aim::Far(dir, n) if race(&fight, 0, dir, n % 16, n / 16).bites.len() == 2);
        let aim = *aims.iter().find(both).expect("a way to both");
        play_at(&mut fight, 0, Slot::Lv3, aim);
        let (one, other) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((one.len(), other.len()), (1, 1));
        assert_ne!(one[0].1, other[0].1);
    }

    #[test]
    fn who_stands_in_one_of_its_lines_turns_to_stone() {
        let who = [
            ("OPHICLEIDE", (3, 3)),
            ("FLUTE", (0, 6)),
            ("TUBA", (5, 5)),
            ("HARP", (5, 2)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(
            (losses(&fight, 2).len(), losses(&fight, 3).len()),
            (1, 0),
            "the Harp is off the lines"
        );
        assert_eq!(fight.stays.len(), 1);
        assert_eq!(turn(&mut fight, 2, &[(5, 4)], None), Play::Missed);
        assert!(fight.stays.is_empty(), "the stone has crumbled");
        walks(&mut fight, 2, &[(5, 4)]);
        assert_eq!(sq(&fight, 2), (5, 4));
    }
}
