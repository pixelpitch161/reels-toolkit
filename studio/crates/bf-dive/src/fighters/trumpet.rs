//! Trumpet, the king: A very small king who never sets foot on bare floor and has people for everything.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "TRUMPET",
    size: Size::Light,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Red carpet",
            "A red carpet rolls out up to 4 squares in any direction, over gaps too, under everybody there. Then it yanks it away: every enemy on it flips over and needs its first step next turn to get up.",
        ),
        Move::new(
            "FANFARE",
            "Two heralds blast a fighter up to 3 squares away. Then a palace guard stands beside the king for two rounds. The first enemy who hits the king is picked up, carried to the farthest free square and dumped there.",
        ),
        Move::new(
            "EXCALIBUR",
            "Drops a stone with a sword in it up to 3 squares away. Every enemy who comes next to it has to pull, slips and falls over. The king walks up, gets it out, and sweeps all squares round him.",
        ),
        Move::new(
            "KNIGHT SCHOOL",
            "Knights line both sides of a row up to 5 squares long in front of the king. Every enemy in it has to march all the way to him, and at every square two swords come down on its head.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Way(on_the_carpet, red_carpet),
        Act::Foe(within_three, fanfare),
        Act::Square(for_the_stone, excalibur),
        Act::Way(in_the_lane, knight_school),
    ])
    // (the first one marches in two beats before the big one, and by then the king stands at the end of the row)
    .walk(Slot::Low, Walk::far(2))
    .lead(|slot, _| if slot == Slot::Low { 2.5 } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// Somebody who lies upside down after a Red carpet, until its own turn.
    Flipped {
        /// Who.
        on: u8,
    },
    /// The palace guard of FANFARE.
    Guard {
        /// Who has hit the king: that one is carried out when its turn is over.
        seized: Option<u8>,
    },
    /// The stone of EXCALIBUR with the sword in it.
    Stone(Stone),
}

impl Lasts for Own {
    fn stands(&self, _: &Fight, _: It) -> Squares {
        match self {
            Own::Stone(s) => Squares::just(s.at.into()),
            _ => Squares::NONE,
        }
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Flipped { on } => Some(on.into()),
            _ => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Stone(s) = *self else { return None };
        let at = to(s.at.into()) as u8;
        (at != s.at).then_some(Own::Stone(Stone { at, ..s }).into())
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if self.on() == Some(who) {
            fight.does(it, say("up").on(who));
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Flipped { on } if usize::from(on) == who => fight.end(it),
            Own::Guard { seized: Some(v) } => carries_out(fight, it, v.into()),
            _ => {}
        }
    }

    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        if self.on() == Some(who) {
            limits.steps = limits.steps.saturating_sub(1);
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        if let Own::Stone(s) = *self
            && fight.against(it.by, who)
            && fight.dist(s.at.into(), to) == 1
            && !s.had(fight, who)
        {
            s.is_pulled(fight, it, who);
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        if let Own::Stone(s) = *self
            && fight.against(it.by, who)
            && !s.had(fight, who)
        {
            for q in fight.round_about(s.at.into(), 1) {
                floor.cost[q] += PULLS * fight.field.average * fight.field.strength[it.by];
                floor.stops.add(q);
            }
        }
    }

    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, _: u16) {
        let hits_the_king = blow.foe == it.by && blow.from == Cause::Hit && fight.against(it.by, blow.me);
        if let Own::Guard { seized: None } = self
            && hits_the_king
        {
            let seized = Some(blow.me as u8);
            fight.becomes(it, Own::Guard { seized });
        }
    }

    fn takes(&self, fight: &Fight, it: It, who: usize) -> Takes {
        match *self {
            Own::Stone(s) if who == it.by && to_the_sword(fight, who, s.at.into()).is_some() => Takes::Turn,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Stone(s) = *self {
            swings(fight, it, who, s.at.into());
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Flipped { .. } => 0.2,
            Own::Guard { seized: None } => 0.35,
            Own::Guard { seized: Some(_) } => 1.0,
            Own::Stone(s) => {
                let near = fight.near_to(it.by, s.at.into(), 2).len() as f64;
                let gets_there = fight.far(s.at.into(), it.by) <= 4;
                0.1 + near * if gets_there { 0.3 } else { 0.1 }
            }
        }
    }
}

// ---- Red carpet

/// The row it rolls along.
fn carpet(fight: &Fight, me: usize, dir: Dir) -> Row {
    fight.row(fight.at(me), dir, Line::flies(4))
}

fn on_the_carpet(fight: &Fight, me: usize, dir: Dir) -> bool {
    !fight.in_row(me, dir, Line::flies(4)).is_empty()
}

/// Tells of the `carpet`: from where to where it lies, and who is on it. Whoever it is pulled from under lies upside down
/// until its own turn: `flipped`, which gets `up` then.
fn red_carpet(fight: &mut Fight, me: usize, dir: Dir) {
    let row = carpet(fight, me, dir);
    let foes = fight.in_row(me, dir, Line::flies(4));
    fight.tell(me, say("carpet").at(fight.at(me)).all(row).whom(foes));
    for foe in foes {
        // (it may lie there from the last time)
        let lies = |by: usize, own: &All| by == me && matches!(own, All::Trumpet(o) if o.on() == Some(foe));
        fight.end_all(lies);
        fight.hit(me, foe, 1.0);
        if fight.alive(foe) {
            let at = fight.at(foe);
            fight.comes_to_stay(
                me,
                Own::Flipped { on: foe as u8 },
                Span::Open,
                say("flipped").on(foe).at(at),
            );
        }
    }
}

// ---- FANFARE

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

/// Tells of the `heralds`: from where they blow and at whom. The `guard` comes with the square of the king.
fn fanfare(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("heralds").at(from).at(on).on(foe));
    fight.hit(me, foe, 0.8);
    // (one guard is enough)
    fight.end_all(|by, own| by == me && matches!(own, All::Trumpet(Own::Guard { .. })));
    let guard = Own::Guard { seized: None };
    fight.comes_to_stay(me, guard, Span::Rounds(2), say("guard").at(from));
}

/// When the guard has `v` under his arm, how long he carries it, in beats after its hit on the king.
const LIFTS: f64 = 0.75;
const CARRIES: f64 = 1.5;

/// He takes `v` to the free square that is farthest from the king, over gaps too, and drops it there. Tells that he
/// `carries` it, from where to where, and when it is `dumped`.
fn carries_out(fight: &mut Fight, it: It, v: usize) {
    if !fight.alive(v) || fight.of(v).away {
        fight.end(it);
        return;
    }
    let (king, from) = (fight.at(it.by), fight.at(v));
    // (of two as far away the one nearer to the front, and then the longer way there: it is a march)
    let far = |q: At| {
        let front = 0.01 * f64::from(fight.field.sq(q).r) + 0.001 * fight.straight(from, q);
        f64::from(fight.dist(king, q)) + 0.1 * fight.straight(king, q) + front
    };
    let to = best_of(fight.spots(from, FAR), far).filter(|&q| far(q) > far(from) && !fight.of(v).dug);
    // (where it is as far as it gets he only lifts it up and drops it)
    let to = to.unwrap_or(from);
    // (some moves send their own fighter on after the big beat)
    let moves = fight.still_moves(v);
    let lifts = if moves > 0.0 { LIFTS.max(moves + 0.4) } else { LIFTS };
    fight.later(lifts, |fight| {
        fight.does(it, say("carries").on(v).at(from).at(to).n(CARRIES));
        if to != from {
            fight.send(v, to, Way::flies(CARRIES, 0.01));
        }
    });
    fight.later(lifts + CARRIES, |fight| {
        fight.does(it, say("dumped").on(v).at(to));
        fight.bites(it, v, 0.6);
        fight.end(it);
    });
}

// ---- EXCALIBUR

/// What it costs to pull at the sword, as a share of an average hit.
const PULLS: f64 = 0.4;

/// A stone with a sword in it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stone {
    /// Where it lies.
    at: u8,
    /// Who has pulled at it in turn `sn`, a bit each.
    pulled: u8,
    sn: u16,
}

impl Stone {
    /// Whether `who` has pulled at it in this turn already.
    fn had(&self, fight: &Fight, who: usize) -> bool {
        self.sn == fight.now.sn && self.pulled >> who & 1 == 1
    }

    /// `who` can't resist, once a turn: its walk is over, it `pulls`, and half a beat later it slips and falls over.
    fn is_pulled(mut self, fight: &mut Fight, it: It, who: usize) {
        if self.sn != fight.now.sn {
            (self.sn, self.pulled) = (fight.now.sn, 0);
        }
        self.pulled |= 1 << who;
        fight.becomes(it, Own::Stone(self));
        fight.halt(who);
        fight.does(it, say("pulls").on(who).at(fight.at(who)));
        // (whoever a move pushes there is still being hit by it: that comes first)
        let slips = if fight.now.hitting { 0.0 } else { 0.5 };
        fight.later(slips, |fight| {
            fight.bites(it, who, PULLS);
        });
    }
}

/// The free squares up to 3 away, next to an enemy if there are any: else the one nearest to one.
fn for_the_stone(fight: &Fight, me: usize) -> Vec<At> {
    let free = fight.spots(fight.at(me), 3);
    let beside: Vec<At> = free.filter(|&q| !fight.near_to(me, q, 1).is_empty()).collect();
    if !beside.is_empty() {
        return beside;
    }
    let nearest = fight.nearest(me).map(|v| fight.at(v));
    let nearest = nearest.and_then(|to| best_of(free, |q| -fight.straight(q, to)));
    nearest.into_iter().collect()
}

/// It crashes down on the big beat, and whoever is beside it is hit. The `stone` stays.
fn excalibur(fight: &mut Fight, me: usize, q: At) {
    fight.end_all(|by, own| by == me && matches!(own, All::Trumpet(Own::Stone(_))));
    let own = Own::Stone(Stone {
        at: q as u8,
        pulled: 0,
        sn: 0,
    });
    // (two rounds, his own turn at the end of the second one included)
    let span = Span::Turns(2 * fight.round());
    let beside = fight.near_to(me, q, 1);
    fight.comes_to_stay(me, own, span, say("stone").at(q).whom(beside));
    for foe in beside {
        fight.hit(me, foe, 0.6);
    }
}

/// The way on which the king gets to the sword in this turn and has the most others round him there, if there are any.
fn to_the_sword(fight: &Fight, me: usize, stone: At) -> Option<Row> {
    let limits = fight.limits(me, 0);
    if !limits.hits || fight.of(me).hat {
        return None;
    }
    let steps = if limits.either { 0 } else { fight.most_steps(me) };
    let walks = fight.walks(me, steps, Walk::USUAL);
    // (what stays on the stage can't end a fight: the last blow has to be one of his own moves)
    let last = |v: usize| f64::from(fight.hp(v)) < 1.6 * fight.field.average && fight.over_without(v);
    let many = |q: At| {
        let round = fight.near_to(me, q, 1);
        let ends_it = round.into_iter().any(last);
        if ends_it { 0 } else { round.len() }
    };
    let ends = walks
        .ends
        .into_iter()
        .filter(|&q| fight.dist(q, stone) == 1 && many(q) > 0);
    let end = best_of(ends, |q| many(q) as f64 - 0.1 * f64::from(walks.steps[q]));
    end.map(|q| walks.path(q))
}

/// The king's own turn: he walks up to the stone, has the sword out by the big beat, and swings it all round: `swings`, from
/// which square and at whom.
fn swings(fight: &mut Fight, it: It, me: usize, stone: At) {
    let Some(path) = to_the_sword(fight, me, stone) else {
        return;
    };
    fight.walk(me, path, 0.0, None);
    fight.beats(me, 3);
    fight.set_time(fight.now.hit);
    if !fight.alive(me) || fight.dist(fight.at(me), stone) != 1 {
        return;
    }
    let round = fight.near(me, 1);
    fight.does(it, say("swings").at(fight.at(me)).whom(round));
    for foe in round {
        fight.bites(it, foe, 1.4);
    }
    fight.end(it);
}

// ---- KNIGHT SCHOOL

/// The row between the knights towards `dir`, up to 5 squares long and over gaps too, as far as nobody but enemies is in the
/// way, and who stands in it, the first of them first.
fn lane(fight: &Fight, me: usize, dir: Dir) -> (Row, Heads) {
    let (mut row, mut foes) = (Row::new(), Heads::new());
    for q in fight.row(fight.at(me), dir, Line::flies(5)) {
        let marches = |v: usize| fight.against(me, v) && fight.at(v) == q && !fight.of(v).dug;
        match fight.who(q) {
            Some(v) if marches(v) => foes.push(v),
            None if !fight.shut(q) => {}
            _ => break,
        }
        row.push(q);
    }
    (row, foes)
}

fn in_the_lane(fight: &Fight, me: usize, dir: Dir) -> bool {
    !lane(fight, me, dir).1.is_empty()
}

/// Tells of the `lane`: the king's square, those between the knights, and who is in it; of every `step` of one of them (from
/// where, to where; n says how many half beats before the big beat), and of the `sword` of the king himself, on whom.
fn knight_school(fight: &mut Fight, me: usize, dir: Dir) {
    let (row, foes) = lane(fight, me, dir);
    fight.tell(me, say("lane").at(fight.at(me)).all(row).whom(foes));
    // The first of them has to get to the first square, the next one behind it; all of them get there on the same half beat.
    for n in (1..row.len()).rev() {
        fight.later(-0.5 * n as f64, |fight| {
            for (i, foe) in foes.into_iter().enumerate() {
                let (Some(from), Some(to)) = (row.get(i + n), row.get(i + n - 1)) else {
                    continue;
                };
                if !fight.alive(foe) || fight.at(foe) != from || !fight.free(to) {
                    continue;
                }
                fight.tell(me, say("step").on(foe).at(from).at(to).n(n as f64));
                fight.send(foe, to, Way::HOP);
                fight.hit(me, foe, 0.4);
            }
        });
    }
    let there = foes.only(|v| fight.alive(v) && row.has(fight.at(v)));
    fight.tell(me, say("sword").whom(there));
    for foe in there {
        fight.hit(me, foe, 0.9);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    #[test]
    fn the_carpet_is_pulled_from_under_everybody_on_it() {
        let who = [
            ("TRUMPET", (0, 3)),
            ("OBOE", (6, 6)),
            ("TUBA", (2, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Way(Dir(0)));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        // It needs its first step to get up; on its next turn it walks as always.
        let steps = fight.field.kit[2].walk;
        assert_eq!(fight.most_steps(2), steps - 1);
        walks(&mut fight, 2, &[]);
        assert_eq!((fight.most_steps(2), fight.stays.len()), (steps, 1));
    }

    #[test]
    fn the_guard_carries_out_who_hits_the_king() {
        let mut fight = on_stage(&[("TRUMPET", (1, 1)), ("FLUTE", (3, 1))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(1));
        assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (1, 1));
        turn(&mut fight, 1, &[(3, 2)], Some((Slot::Low, Aim::Foe(0))));
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((6, 6), 2));
        let guards = fight.stays_of(0).count();
        assert_eq!(guards, 0, "he has done his duty");
        // A second hit is free.
        turn(&mut fight, 1, &[(5, 5)], None);
        fight.put(1, q(&fight, 3, 1), How::Push);
        turn(&mut fight, 1, &[], Some((Slot::Ability, Aim::Foe(0))));
        assert_eq!(sq(&fight, 1), (3, 1));
    }

    #[test]
    fn everybody_pulls_and_only_the_king_gets_it() {
        let mut fight = on_stage(&[("TRUMPET", (0, 3)), ("TUBA", (4, 3))]);
        let stone = q(&fight, 3, 3);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Square(stone));
        assert_eq!(losses(&fight, 1).len(), 1, "it stood beside it");
        // It comes along the stone and has to pull: its walk is over.
        walks(&mut fight, 1, &[(4, 4), (5, 4)]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (2, (4, 4)));
        // The king's next turn is that: he walks up, and out it comes.
        let play = turn(&mut fight, 0, &[], None);
        assert_eq!((play, fight.stays.len()), (Play::Taken, 0));
        assert!(fight.apart(0, 1) == 1 && fight.dist(fight.at(0), stone) == 1);
        let hits = losses(&fight, 1);
        assert!(hits.len() == 3 && hits[2].1 > 2 * hits[0].1);
    }

    #[test]
    fn he_leaves_the_sword_where_it_is_if_nobody_is_near() {
        let mut fight = on_stage(&[("TRUMPET", (0, 3)), ("TUBA", (4, 3))]);
        let stone = q(&fight, 3, 3);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Square(stone));
        walks(&mut fight, 1, &[(5, 3), (6, 3)]);
        assert_eq!(turn(&mut fight, 0, &[], None), Play::Walk);
        assert_eq!(fight.stays.len(), 1);
    }

    #[test]
    fn the_farther_away_the_worse() {
        let mut fight = on_stage(&[("TRUMPET", (0, 3)), ("TUBA", (5, 3))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Way(Dir(0)));
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((1, 3), 5));
        let who = [
            ("TRUMPET", (0, 3)),
            ("OBOE", (6, 6)),
            ("TUBA", (2, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Way(Dir(0)));
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((1, 3), (2, 3)), "one behind the other");
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 3));
    }
}
