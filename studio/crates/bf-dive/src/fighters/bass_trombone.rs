//! Bass Trombone, the stone guest: a marble statue with perfect manners, arranging your funeral while you are still fighting.

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "BASS TROMBONE",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Condolences",
            "Hangs a funeral wreath round an enemy up to 4 squares away. It wobbles round it like a dropped coin, lower and faster, knock, knock, and claps down flat. Climbing out costs it one step of its next walk.",
        ),
        Move::new(
            "PAPER BEATS ROCK",
            "Plays rock, paper, scissors with an enemy up to 5 squares away, but only has a stone fist. The enemy shows paper, wins and hops for joy. The fist, 2 by 2 squares big, falls on it anyway, and on whoever is beside it.",
        ),
        Move::new(
            "FUNERAL MARCH",
            "Four little pallbearers in top hats lift an enemy up to 4 squares away into a coffin and dance off with it: two squares now, three more instead of its next walk, bumping into its friends. Then they drop it. It may still hit.",
        ),
        Move::new(
            "STONE GUEST",
            "A hooded statue stands at the edge farthest from one enemy. Nobody sees it move, but after every big beat it is half as far away. Behind its guest it closes its arms. It comes even if the Bass Trombone is out.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Foe(within_four, condolences),
    Act::Foe(within_five, paper_beats_rock),
    Act::Own(ways_to_march, funeral_march),
    Act::Foe(anybody, stone_guest),
]);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The wreath of Condolences lies round this one, until it has climbed out.
    Wreath { on: u8, empty: bool },
    /// The coffin of FUNERAL MARCH with this one in it, and whom it has bumped into (a bit for each).
    Coffin { on: u8, bumped: u8 },
    /// The statue of STONE GUEST.
    Guest(Guest),
}

/// The hooded statue: whom it comes for, where it stands, and how many big beats it has heard.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Guest {
    on: u8,
    at: u8,
    nearer: u8,
}

impl Lasts for Own {
    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, how: How) {
        let Own::Wreath { on, empty } = *self else { return };
        if who != usize::from(on) || empty {
            return;
        }
        if how == How::Step {
            fight.does(it, say("climbs").on(who).at(to));
            fight.becomes(it, Own::Wreath { on, empty: true });
        } else {
            // (thrown out of it, it leaves it behind)
            fight.end(it);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Wreath { on, .. } | Own::Coffin { on, .. } = *self
            && who == usize::from(on)
        {
            fight.end(it);
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, _: usize, beat: u8) {
        if let Own::Guest(guest) = *self {
            guest.hears(fight, it, beat);
        }
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        match *self {
            Own::Coffin { on, .. } if usize::from(on) == who => Takes::Walk,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Coffin { bumped, .. } = *self {
            three_more(fight, it, who, bumped);
        }
    }

    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        match *self {
            Own::Wreath { on, .. } if usize::from(on) == who => limits.steps = limits.steps.saturating_sub(1),
            Own::Coffin { on, .. } if usize::from(on) == who => limits.steps = 0,
            // (it is in its arms)
            Own::Guest(guest) if usize::from(guest.on) == who && guest.nearer == ARRIVES => limits.steps = 0,
            _ => {}
        }
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Wreath { on, .. } | Own::Coffin { on, .. } => Some(on.into()),
            Own::Guest(_) => None,
        }
    }

    fn out(&self, fight: &mut Fight, it: It, who: usize) {
        // (it has come for a guest, and doesn't go without one)
        if let Own::Guest(guest) = *self
            && who == usize::from(guest.on)
        {
            let Some(next) = fight.near_to(it.by, guest.at.into(), 99).first() else {
                return fight.end(it);
            };
            let nearer = guest.nearer.min(ARRIVES - 1);
            let on = next as u8;
            fight.becomes(it, Own::Guest(Guest { on, nearer, ..guest }));
            fight.does(it, say("looks").on(next));
        }
    }

    fn outlives(&self) -> bool {
        matches!(self, Own::Guest(_))
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Guest(guest) = *self else { return None };
        let at = to(guest.at.into()) as u8;
        (at != guest.at).then_some(Own::Guest(Guest { at, ..guest }).into())
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Wreath { .. } => 0.2,
            Own::Coffin { on, bumped } => {
                let new = fight.near_to(it.by, fight.at(on.into()), 4);
                let new = new.only(|v| v != usize::from(on) && bumped & 1 << v == 0);
                0.75 + 0.2 * new.len().min(2) as f64
            }
            Own::Guest(guest) => 1.6 + 0.1 * f64::from(guest.nearer),
        }
    }
}

// ---- Condolences

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// The wreath claps down flat round it, and stays there until it has climbed out.
fn condolences(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| {
        by == me && matches!(own, All::BassTrombone(Own::Wreath { on, .. }) if usize::from(*on) == foe)
    });
    fight.hit(me, foe, 0.9);
    if fight.alive(foe) {
        fight.comes_to_stay(
            me,
            Own::Wreath {
                on: foe as u8,
                empty: false,
            },
            Span::Open,
            say("wreath").at(fight.at(foe)).on(foe),
        );
    }
}

// ---- PAPER BEATS ROCK

fn within_five(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5)
}

/// Where the fist falls on `foe`, 2 by 2 squares big: the column and the row of its square at the back on the left. It takes
/// as many others along as it can, but none of its own side.
fn under_the_fist(fight: &Fight, me: usize, foe: usize) -> (Sq, Squares) {
    let s = fight.field.sq(fight.at(foe));
    let under = |from: Sq| -> Squares {
        let four = [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter();
        four.filter_map(|(c, r)| fight.field.stage.find(Sq::new(from.c + c, from.r + r)))
            .collect()
    };
    let places = [(0, 0), (-1, 0), (0, -1), (-1, -1)].map(|(c, r)| Sq::new(s.c + c, s.r + r));
    let mates = fight.mates(me);
    let good = |i: usize| {
        let squares = under(places[i]);
        let friends = mates.into_iter().filter(|&v| squares.has(fight.at(v))).count();
        let on_boards = squares.into_iter().count();
        fight.foes_on(me, squares).len() as f64 - 4.0 * friends as f64 + 0.2 * on_boards as f64
    };
    let place = places[best_of(0..4, good).unwrap_or(0)];
    (place, under(place))
}

/// The fist falls on the winner and on whoever is beside it. Tells of the `fist`: whom it is about, and where it falls (its
/// column, and 100 for every row).
fn paper_beats_rock(fight: &mut Fight, me: usize, foe: usize) {
    let (place, squares) = under_the_fist(fight, me, foe);
    let there = fight.foes_on(me, squares);
    let n = 100.0 * f64::from(place.r) + f64::from(place.c);
    fight.tell(me, say("fist").on(foe).n(n));
    for v in there {
        fight.hit(me, v, if v == foe { 1.4 } else { 0.7 });
    }
}

// ---- FUNERAL MARCH

/// A way of the coffin: its steps, where it ends, and whom it bumps into with which of them.
struct March {
    steps: Vec<Dir>,
    ends: At,
    bumps: Vec<(usize, usize)>,
    /// How often it comes over somebody whom it must not bump into, or right on top of somebody else.
    over: usize,
}

/// The coffin with `foe` in it goes these `steps` over boards and gaps, 2 squares wide on either side of its middle: none if
/// it cannot be put down there. It bumps into nobody of the side of `me`, nor twice into anybody.
fn march(fight: &Fight, me: usize, foe: usize, steps: &[Dir], mut bumped: u8) -> Option<March> {
    let map = &fight.field.stage.map;
    let start = fight.at(foe);
    let mut s = fight.field.sq(start);
    let (mut bumps, mut over) = (Vec::new(), 0);
    let others: Vec<(usize, Sq)> = (fight.there().into_iter())
        .filter(|&v| v != foe)
        .map(|v| (v, fight.field.sq(fight.at(v))))
        .collect();
    for (k, dir) in steps.iter().enumerate() {
        s = s + *dir;
        if !(0..map.w() as i8).contains(&s.c) || !(0..map.h() as i8).contains(&s.r) {
            return None;
        }
        for &(v, at) in &others {
            if at.r != s.r || (at.c - s.c).abs() > 1 {
                continue;
            }
            let foe = fight.against(me, v);
            over += usize::from(at == s || !foe);
            if foe && bumped & 1 << v == 0 {
                bumped |= 1 << v;
                bumps.push((k, v));
            }
        }
    }
    let ends = fight.field.stage.find(s)?;
    let room = (ends == start || fight.free(ends)) && !fight.parted(start, ends);
    room.then_some(March {
        steps: steps.to_vec(),
        ends,
        bumps,
        over,
    })
}

impl March {
    /// Its steps as one number: a digit for each, the first one last, and 9 for none.
    fn n(&self) -> f64 {
        let digit = |i: usize| self.steps.get(i).map_or(9, |d| u32::from(d.0));
        f64::from(digit(0) + 10 * digit(1) + 100 * digit(2))
    }
}

/// The marches it can begin with `foe`: two squares in a line, or one where there is no room for two.
fn first_march(fight: &Fight, me: usize, foe: usize, dir: Dir) -> Option<March> {
    march(fight, me, foe, &[dir, dir], 0).or_else(|| march(fight, me, foe, &[dir], 0))
}

/// Every enemy up to 4 squares away that nobody carries, and all the ways it can go.
fn ways_to_march(fight: &Fight, me: usize) -> Vec<Aim> {
    let carried = |v: usize| {
        let mut all = fight.stays.iter();
        all.any(|s| matches!(s.own, All::BassTrombone(Own::Coffin { on, .. }) if usize::from(on) == v))
    };
    let mut all = Vec::new();
    for foe in fight.near(me, 4).only(|v| !carried(v)) {
        // (not over their own side, if there is any other way)
        let ways: Vec<(Dir, usize)> = (Dir::ALL.into_iter())
            .filter_map(|dir| Some((dir, first_march(fight, me, foe, dir)?.over)))
            .collect();
        let least = ways.iter().map(|w| w.1).min().unwrap_or(0);
        all.extend(ways.iter().filter(|w| w.1 == least).map(|w| Aim::Dance(foe, w.0)));
        if ways.is_empty() {
            // (no room at all: they dance on the spot)
            all.push(Aim::Foe(foe));
        }
    }
    all
}

/// They lift it into the coffin and go two squares with it. Tells of the `march`: whom they carry, from where to where, and its
/// steps ([`March::n`]), and of everybody they `bump` into, with which step.
fn funeral_march(fight: &mut Fight, me: usize, aim: Aim) {
    let (foe, march) = match aim {
        Aim::Dance(foe, dir) => (foe, first_march(fight, me, foe, dir)),
        Aim::Foe(foe) => (foe, None),
        _ => return,
    };
    let from = fight.at(foe);
    let (ends, n) = march.as_ref().map_or((from, 999.0), |m| (m.ends, m.n()));
    fight.tell(me, say("march").on(foe).at(from).at(ends).n(n));
    if ends != from {
        fight.later(-0.1, |fight| fight.send(foe, ends, Way::AT_ONCE));
    }
    fight.hit(me, foe, 1.3);
    let mut bumped = 0;
    let (bumps, steps) = march.map_or((Vec::new(), 1), |m| (m.bumps, m.steps.len()));
    for (k, v) in bumps {
        bumped |= 1 << v;
        // (the last step ends with the big beat, and one before it a beat and a half sooner)
        let when = if k + 1 == steps { 0.0 } else { -1.5 };
        fight.later(when, |fight| {
            fight.tell(me, say("bump").on(v).n(k as f64));
            fight.hit(me, v, 0.4);
        });
    }
    if fight.alive(foe) {
        fight.comes_to_stay(
            me,
            Own::Coffin { on: foe as u8, bumped },
            Span::Open,
            say("coffin").at(ends).on(foe),
        );
    }
}

/// Its next walk is three squares in the coffin, where the Bass Trombone wants it to go: into its friends, and then away from
/// the others. (For the rules it is where it gets by then from the start, so that it can do there whatever takes a while.) Tells
/// of the `march` as above.
fn three_more(fight: &mut Fight, it: It, who: usize, bumped: u8) {
    let hit = fight.now.hit;
    let from = fight.at(who);
    let mates = fight.mates(it.by);
    let good = |m: &March| {
        let near = |v: usize| fight.straight(m.ends, fight.at(v));
        let away = mates.into_iter().map(near).fold(9.0, f64::min);
        // (at the wall one sees less of it)
        let back = if fight.field.sq(m.ends).r == 0 { 1.2 } else { 0.0 };
        10.0 * m.bumps.len() as f64 + away - 0.7 * m.over as f64 - back
    };
    // (it goes on in one direction, or turns by a little)
    let turns = |first: Dir| (-2..=2).flat_map(move |k| (-2..=2).map(move |j| (first, k, j)));
    let all = Dir::ALL.into_iter().flat_map(turns).filter_map(|(first, k, j)| {
        let second = first.turned(k);
        march(fight, it.by, who, &[first, second, second.turned(j)], bumped)
    });
    let mut best: Option<(f64, March)> = None;
    for m in all {
        let k = good(&m);
        if best.as_ref().is_none_or(|b| k > b.0) {
            best = Some((k, m));
        }
    }
    let (ends, n, bumps) = best.map_or((from, 999.0, Vec::new()), |(_, m)| (m.ends, m.n(), m.bumps));
    fight.does(it, say("march").on(who).at(from).at(ends).n(n));
    if ends != from {
        fight.send(who, ends, Way::AT_ONCE);
    }
    for (k, back) in [(0, 3.0), (1, 2.0), (2, 1.5)] {
        fight.beats(who, k as u8 + 1);
        fight.set_time(hit - back);
        for &(_, v) in bumps.iter().filter(|b| b.0 == k) {
            fight.does(it, say("bump").on(v).n(k as f64));
            fight.bites(it, v, 0.4);
        }
    }
    fight.set_time(hit - 1.0);
    if fight.stays_on(it) {
        fight.does(it, say("drops").on(who).at(fight.at(who)));
        fight.bites(it, who, 0.6);
        fight.end(it);
    }
}

// ---- STONE GUEST

/// It is there with the big beat that brings it, and after so many more it is behind its guest.
const ARRIVES: u8 = 3;

fn anybody(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

/// A stone slab falls on the enemy, and a statue stands at the edge farthest from it. Tells of the `guest`.
fn stone_guest(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::BassTrombone(Own::Guest(_))));
    // (the fight is often over before the statue has arrived)
    fight.hit(me, foe, 1.7);
    if !fight.alive(foe) {
        return;
    }
    let its = fight.at(foe);
    let all = (0..fight.field.stage.n()).filter(|&q| fight.free(q));
    // (at the wall there is little room over its head)
    let far = |q: At| fight.straight(q, its) - if fight.field.sq(q).r == 0 { 0.8 } else { 0.0 };
    let at = best_of(all, far).unwrap_or(its);
    let guest = Guest {
        on: foe as u8,
        at: at as u8,
        nearer: 0,
    };
    fight.comes_to_stay(me, Own::Guest(guest), Span::Open, say("guest").at(at).on(foe));
}

impl Guest {
    /// With every big beat it is half as far away, and nobody has seen it move: `stands`, with how often that was. Then it is
    /// `behind` its guest, and with the second beat after that it closes its arms: `crunch`.
    fn hears(self, fight: &mut Fight, it: It, beat: u8) {
        let on = usize::from(self.on);
        if self.nearer == ARRIVES {
            if beat == 2 {
                fight.does(it, say("crunch").at(fight.at(on)).on(on));
                fight.bites(it, on, 2.0);
                fight.end(it);
            }
            return;
        }
        if beat != 4 || it.born == fight.now.sn || fight.of(on).away {
            return;
        }
        let nearer = self.nearer + 1;
        let its = fight.at(on);
        let at = if nearer == ARRIVES {
            its
        } else {
            self.half_way(fight, its)
        };
        let next = Guest {
            at: at as u8,
            nearer,
            ..self
        };
        fight.becomes(it, Own::Guest(next));
        let name = if nearer == ARRIVES { "behind" } else { "stands" };
        fight.does(it, say(name).at(at).on(on).n(nearer.into()));
    }

    /// The free square nearest to the middle between it and `its`.
    fn half_way(self, fight: &Fight, its: At) -> At {
        let (a, z) = (fight.field.sq(self.at.into()), fight.field.sq(its));
        let off = |q: At| {
            let s = fight.field.sq(q);
            let (x, y) = (2 * s.c - a.c - z.c, 2 * s.r - a.r - z.r);
            f64::from(x) * f64::from(x) + f64::from(y) * f64::from(y)
        };
        let all = (0..fight.field.stage.n()).filter(|&q| fight.free(q) || q == usize::from(self.at));
        best_of(all, |q| -off(q)).unwrap_or(self.at.into())
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    fn four(at: [(i8, i8); 4]) -> Fight {
        on_stage(&[
            ("BASS TROMBONE", at[0]),
            ("HARP", at[1]),
            ("TUBA", at[2]),
            ("FLUTE", at[3]),
        ])
    }

    fn hits(fight: &Fight) -> [usize; 4] {
        [0, 1, 2, 3].map(|v| losses(fight, v).len())
    }

    #[test]
    fn the_wreath_costs_a_step_and_crumbles_when_it_has_walked() {
        let mut fight = four([(1, 3), (0, 6), (4, 3), (6, 6)]);
        let steps = fight.limits(2, 3).steps;
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!((hits(&fight), fight.limits(2, 3).steps), ([0, 0, 1, 0], steps - 1));
        walks(&mut fight, 1, &[]);
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 2, &[(4, 4), (4, 5)]);
        assert!(fight.stays.is_empty() && fight.limits(2, 3).steps == steps);
    }

    #[test]
    fn the_fist_falls_on_the_winner_and_on_who_is_beside_it_but_on_no_friend() {
        let mut fight = four([(1, 3), (4, 3), (5, 3), (6, 4)]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!(hits(&fight), [0, 0, 1, 1]);
        let [tuba, flute] = [2, 3].map(|v| losses(&fight, v)[0].1);
        assert!(tuba > flute, "{tuba} for the winner, {flute} beside it");
    }

    #[test]
    fn they_carry_it_off_and_bump_into_its_friend_once() {
        let mut fight = four([(1, 1), (0, 6), (3, 3), (6, 4)]);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Dance(2, Dir(0)));
        assert_eq!((sq(&fight, 2), hits(&fight)), ((5, 3), [0, 0, 1, 0]));
        // Three more instead of its walk: the friend is in the way, and it is put down far from the others.
        turn(&mut fight, 2, &[], Some((Slot::Ability, Aim::Foe(0))));
        assert_eq!(hits(&fight)[2..], [2, 1]);
        assert!(fight.stays.is_empty() && fight.apart(0, 2) >= 4);
    }

    #[test]
    fn the_guest_is_behind_it_after_three_more_big_beats() {
        let mut fight = on_stage(&[("BASS TROMBONE", (3, 3)), ("TUBA", (6, 6))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(1));
        let at = |fight: &Fight| match fight.stays.first().map(|s| s.own) {
            Some(All::BassTrombone(Own::Guest(guest))) => fight.field.sq(guest.at.into()),
            _ => panic!("no guest"),
        };
        assert_eq!((at(&fight), losses(&fight, 1).len()), (Sq::new(0, 1), 1));
        walks(&mut fight, 1, &[(6, 5)]);
        assert_eq!(at(&fight), Sq::new(3, 2));
        walks(&mut fight, 0, &[]);
        walks(&mut fight, 1, &[(5, 5)]);
        assert_eq!((at(&fight), losses(&fight, 1).len()), (Sq::new(5, 5), 1));
        walks(&mut fight, 0, &[]);
        assert_eq!((fight.stays.len(), losses(&fight, 1).len()), (0, 2));
    }

    #[test]
    fn the_guest_takes_another_one_if_the_first_is_out() {
        let mut fight = four([(1, 3), (0, 6), (4, 3), (6, 6)]);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        walks(&mut fight, 2, &[]);
        fight.hurt(2, 5000.0, 0, Cause::Hit);
        assert_eq!(fight.stays.len(), 1);
        for v in [1, 3, 0] {
            walks(&mut fight, v, &[]);
        }
        assert_eq!((fight.stays.len(), losses(&fight, 3).len()), (0, 1));
    }

    #[test]
    fn the_guest_comes_even_if_its_host_is_out() {
        let mut fight = four([(1, 3), (0, 6), (4, 3), (6, 6)]);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        fight.hurt(0, 5000.0, 2, Cause::Hit);
        assert!(!fight.alive(0) && fight.stays.len() == 1);
        for v in [2, 1, 3, 2] {
            walks(&mut fight, v, &[]);
        }
        assert_eq!((fight.stays.len(), losses(&fight, 2).len()), (0, 2));
    }
}
