//! French Horn, the fire-breather: It only ever lights one little fire; the enemies carry it round the stage themselves.

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "HORN",
    size: Size::Medium,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Flamethrower",
            "Breathes fire on a fighter up to 3 squares away and sets it alight. On its next turn every square it walks across catches fire as well and burns for one round. Any enemy who steps in gets burnt.",
        ),
        Move::new(
            "STOPPED HORN",
            "Plugs its bell with its hand and blows. The fire comes out of the bell of an enemy up to 5 squares away: that enemy is scorched, and so is every other one within 3 squares in front of it.",
        ),
        Move::new(
            "STOP DROP ROLL",
            "Sets a fighter up to 3 squares away ablaze: on beat 1 it stops, on 2 it drops, on 3 it rolls, as far as it goes, wherever the Horn wants. Every other enemy it bowls over catches fire.",
        ),
        Move::new(
            "FLASHOVER",
            "Lights one square up to 4 away. On every beat the fire doubles: 2 squares, 4, 8, then 16, always towards the enemies, over gaps too. Every enemy it reaches is hit. The squares burn on for one round.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(within_three, flamethrower),
        Act::Own(out_of_whose_bell, stopped_horn),
        Act::Own(whom_to_roll, stop_drop_roll),
        Act::Square(where_to_light_it, flashover),
    ])
    .walk(Slot::Lv3, Walk::STILL),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// Somebody is alight and lights every square it walks on.
    Alight {
        /// Who.
        on: u8,
    },
    /// Squares that burn.
    Fire(Squares),
    /// Somebody was bowled over by a burning one and burns, too.
    Singed {
        /// Who.
        on: u8,
    },
}

/// What a step onto a burning square costs.
const STEP_IN: f64 = 0.3;

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Alight { on } | Own::Singed { on } => Some(on.into()),
            Own::Fire(_) => None,
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(*self, Own::Singed { on } if usize::from(on) == who) {
            fight.end(it);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(*self, Own::Alight { on } if usize::from(on) == who) {
            fight.end(it);
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At, how: How) {
        match *self {
            Own::Alight { on } if usize::from(on) == who && how == How::Step => lights_behind_it(fight, it.by, from),
            Own::Fire(squares) if squares.has(to) && fight.against(it.by, who) => {
                fight.does(it, say("burns").on(who).at(to));
                fight.bites(it, who, STEP_IN);
            }
            _ => {}
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Fire(old) = *self else { return None };
        let new: Squares = old.map(to).collect();
        (new != old).then_some(Own::Fire(new).into())
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        let Own::Fire(squares) = *self else { return };
        if fight.against(it.by, who) {
            for q in squares {
                floor.cost[q] += STEP_IN * fight.field.average * fight.field.strength[it.by];
            }
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Alight { .. } => 0.25,
            Own::Singed { .. } => 0.0,
            Own::Fire(squares) => {
                let foes = fight.foes(it.by);
                let beside = foes.only(|v| !fight.round_about(fight.at(v), 1).both(squares).none());
                0.02 * squares.many() as f64 + 0.08 * beside.len() as f64
            }
        }
    }
}

/// What burns on `squares` of its own fire already goes out: a new one takes its place. It tells of what is `out`.
fn takes_its_place(fight: &mut Fight, me: usize, squares: Squares) {
    for stay in fight.stays.clone() {
        let (it, All::FrenchHorn(Own::Fire(old))) = (stay.it(), stay.own) else {
            continue;
        };
        let (gone, left) = (old.both(squares), old.without(squares));
        if it.by != me || gone.none() {
            continue;
        }
        fight.does(it, say("out").all(gone));
        fight.becomes(it, Own::Fire(left));
        if left.none() {
            fight.end(it);
        }
    }
}

// ---- Flamethrower

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

/// Tells of the `flame` (from where, to where, and whom). Whoever it hits is `alight` until its next turn is over.
fn flamethrower(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("flame").at(from).at(on).on(foe));
    fight.hit(me, foe, 0.8);
    let on = foe as u8;
    fight.end_all(|by, own| by == me && matches!(*own, All::FrenchHorn(Own::Alight { on: v }) if v == on));
    fight.comes_to_stay(me, Own::Alight { on }, Span::Open, say("alight").on(foe));
}

/// Square `q`, which the one that `me` has set alight has just left, burns until everybody has had a turn with it: the first
/// one of its walk comes as a `fire`, and that `spreads` with every other one.
fn lights_behind_it(fight: &mut Fight, me: usize, q: At) {
    let one = Squares::just(q);
    takes_its_place(fight, me, one);
    let lit_now = |(it, own): (It, All)| match own {
        All::FrenchHorn(Own::Fire(old)) if it.born == fight.now.sn => Some((it, old)),
        _ => None,
    };
    let trail = fight.stays_of(me).find_map(lit_now);
    match trail {
        Some((it, old)) => {
            fight.becomes(it, Own::Fire(old.and(one)));
            fight.does(it, say("spreads").at(q));
        }
        None => {
            let round = Span::Turns(fight.round());
            fight.comes_to_stay(me, Own::Fire(one), round, say("fire").at(q));
        }
    }
}

// ---- STOPPED HORN

/// How many squares the flame shoots out of somebody's bell.
const LONG: i8 = 3;

/// Out of whose bell, and over which square: one of its friends within reach of the flame, or without any the way with the
/// most floor, sideways if it can be, and not towards the Horn or over somebody of its side.
fn out_of_whose_bell(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 5) {
        let from = fight.at(foe);
        let friends = fight.near_to(me, from, LONG as u8).only(|v| v != foe);
        aims.extend(friends.into_iter().map(|v| Aim::At(foe, fight.at(v))));
        if !friends.is_empty() {
            continue;
        }
        let good = |&dir: &Dir| -> Option<(At, f64)> {
            let q = fight.ahead(foe, dir)?;
            let row = under_the_flame(fight, from, q);
            let own = |q: At| fight.who(q).is_some_and(|v| !fight.against(me, v));
            let bad = fight.toward(foe, me).apart(dir) <= 1 || row.into_iter().any(own);
            let sideways = 0.1 * f64::from(dir.dc().abs()) - 0.05 * f64::from(dir.dr().abs());
            Some((q, row.len() as f64 + sideways - if bad { 4.0 } else { 0.0 }))
        };
        let best = best_of(Dir::ALL.iter().filter_map(good), |way| way.1);
        aims.extend(best.map(|(q, _)| Aim::At(foe, q)));
    }
    aims
}

/// The squares under a flame out of `from` over `toward` and on, the nearest first: over gaps, and up to a wall.
fn under_the_flame(fight: &Fight, from: At, toward: At) -> Row {
    let (a, b) = (fight.field.sq(from), fight.field.sq(toward));
    let (x, y) = (f64::from(b.c - a.c), f64::from(b.r - a.r));
    let far = x.abs().max(y.abs()).max(1.0);
    let mut row = Row::new();
    for k in 1..=LONG {
        let part = |v: f64| (v * f64::from(k) / far).round() as i8;
        let q = fight.field.stage.find(Sq::new(a.c + part(x), a.r + part(y)));
        let Some(q) = q else { continue };
        if fight.walled(q) || fight.parted(from, q) {
            break;
        }
        row.push(q);
    }
    row
}

/// Tells of the `flame`: out of whose bell, its square, the one it points at, and then those under it. They catch `fire`.
fn stopped_horn(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, toward) = aim else { return };
    let from = fight.at(foe);
    let under = under_the_flame(fight, from, toward);
    fight.tell(me, say("flame").on(foe).at(from).at(toward).all(under));
    let under: Squares = under.into_iter().collect();
    let friends = fight.foes_on(me, under).only(|v| v != foe);
    fight.hit(me, foe, 1.2);
    for v in friends {
        fight.hit(me, v, 0.7);
    }
    if !under.none() {
        takes_its_place(fight, me, under);
        fight.comes_to_stay(me, Own::Fire(under), Span::Rounds(1), say("fire").all(under));
    }
}

// ---- STOP DROP ROLL

/// Where somebody rolls: the last free square of its way, and whom it bowls over on it.
struct Roll {
    end: Option<At>,
    over: Heads,
}

/// `foe` rolls over the floor towards `dir`, over its friends and as far as it goes: up to an edge, or to one of the side of
/// `me`.
fn roll(fight: &Fight, me: usize, foe: usize, dir: Dir) -> Roll {
    let mut roll = Roll {
        end: None,
        over: Heads::new(),
    };
    let mut q = fight.at(foe);
    while let Some(next) = fight.step(q, dir).filter(|&t| !fight.shut_to(t, foe)) {
        q = next;
        match fight.who(q) {
            None => roll.end = Some(q),
            Some(v) if v == foe => {}
            Some(v) if fight.against(me, v) => {
                if !roll.over.has(v) {
                    roll.over.push(v);
                }
            }
            Some(_) => break,
        }
    }
    roll
}

/// Whom, and which way: over somebody, or else the ways that are about the longest.
fn whom_to_roll(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 3).only(|v| !fight.of(v).dug) {
        let from = fight.at(foe);
        let far = |dir: Dir| {
            let roll = roll(fight, me, foe, dir);
            let far = roll.end.map_or(0, |q| fight.dist(from, q));
            (dir, far, roll.over.len())
        };
        let ways = Dir::ALL.map(far);
        let longest = ways.iter().map(|w| w.1).max().unwrap_or(0);
        let good = |w: &&(Dir, u8, usize)| w.2 > 0 || w.1 > 0 && w.1 + 1 >= longest;
        aims.extend(ways.iter().filter(good).map(|w| Aim::Dance(foe, w.0)));
    }
    aims
}

/// Three beats of getting ready, and on the big beat it is there. Tells of the `roll`: who, from where, to where, and then the
/// square of everybody it bowls over, whom it names too. Those are `singed`.
fn stop_drop_roll(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    let Roll { end, over } = roll(fight, me, foe, dir);
    let from = fight.at(foe);
    let on = over.into_iter().map(|v| fight.at(v));
    let named = over.into_iter().fold(say("roll").on(foe), |say, v| say.on(v));
    fight.tell(me, named.at(from).at(end.unwrap_or(from)).all(on).n(f64::from(dir.0)));
    if let Some(end) = end {
        fight.send(foe, end, Way::AT_ONCE);
    }
    fight.hit(me, foe, 1.5);
    for (i, v) in over.into_iter().enumerate() {
        fight.later(0.25 * i as f64, |fight| {
            fight.hit(me, v, 0.7);
            let on = v as u8;
            fight.end_all(|by, own| by == me && matches!(*own, All::FrenchHorn(Own::Singed { on: w }) if w == on));
            fight.comes_to_stay(me, Own::Singed { on }, Span::Open, say("singed").on(v));
        });
    }
}

// ---- FLASHOVER

/// On how many beats it burns: twice as many squares on every one of them, 16 on the last.
const BEATS: usize = 5;

/// For every enemy the free square next to the Horn and the one within four squares of it that are nearest to that one.
fn where_to_light_it(fight: &Fight, me: usize) -> Vec<At> {
    let mut all = Vec::new();
    for foe in fight.foes(me) {
        for far in [1, 4] {
            let q = best_of(fight.spots(fight.at(me), far), |q| -fight.straight(q, fight.at(foe)));
            all.extend(q.filter(|q| !all.contains(q)));
        }
    }
    all
}

/// What catches fire on each beat when `start` is lit: as many squares as burn already, always the ones nearest to an enemy
/// that it hasn't reached yet, over gaps too. It gets to nobody before the big beat.
fn doubles(fight: &Fight, me: usize, start: At) -> [Squares; BEATS] {
    let mut beats = [Squares::NONE; BEATS];
    let (mut burns, mut beside) = (Squares::NONE, Squares::just(start));
    let foes = fight.foes(me);
    let all = foes.into_iter().fold(Squares::NONE, |all, v| all.and(fight.body(v)));
    for (i, new) in beats.iter_mut().enumerate() {
        let soon = if i < 3 { all } else { Squares::NONE };
        for _ in 0..burns.many().max(1) {
            let left = foes.only(|v| fight.body(v).both(burns).none());
            let far = |q: At| {
                let to = left.into_iter().map(|v| fight.straight(q, fight.at(v)));
                to.fold(f64::INFINITY, f64::min)
            };
            let good = |q: At| {
                let round = 0.01 * fight.straight(q, start);
                if left.is_empty() { -round } else { -far(q) - round }
            };
            let Some(q) = best_of(beside.without(soon), good) else {
                break;
            };
            new.add(q);
            burns.add(q);
            let next = Dir::ALL
                .into_iter()
                .filter_map(|dir| fight.field.stage.ray(q, dir).first());
            for &(t, _) in next {
                if !fight.shut(t) && !fight.parted(q, t) {
                    beside.add(t);
                }
            }
            beside = beside.without(burns);
        }
    }
    beats
}

/// Tells of the `spark` that lights the first square. That comes as a `fire`, `spreads` on every beat, and hits whoever it gets
/// to.
fn flashover(fight: &mut Fight, me: usize, start: At) {
    let from = usize::from(fight.now.start);
    fight.tell(me, say("spark").at(from).at(start));
    let mut fire: Option<(It, Squares)> = None;
    for (i, new) in doubles(fight, me, start).into_iter().enumerate() {
        fight.later(i as f64 - 3.0, |fight| {
            takes_its_place(fight, me, if fire.is_none() { new } else { Squares::NONE });
            fire = match fire {
                None => {
                    let it = fight.comes_to_stay(me, Own::Fire(new), Span::Rounds(1), say("fire").all(new).n(1.0));
                    Some((it, new))
                }
                Some((it, old)) => {
                    let now = old.and(new);
                    fight.becomes(it, Own::Fire(now));
                    fight.does(it, say("spreads").all(new));
                    Some((it, now))
                }
            };
            fight.hit_on(me, new, 1.7);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// All the squares that burn, column and row.
    fn burning(fight: &Fight) -> Vec<(i8, i8)> {
        let fires = fight.stays.iter().filter_map(|s| match s.own {
            All::FrenchHorn(Own::Fire(squares)) => Some(squares),
            _ => None,
        });
        let all = fires.flatten().map(|q| fight.field.sq(q));
        all.map(|s| (s.c, s.r)).collect()
    }

    #[test]
    fn you_burn_and_light_every_square_you_walk_on() {
        let who = [("HORN", (0, 3)), ("OBOE", (0, 6)), ("TUBA", (2, 3)), ("HARP", (3, 0))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        walks(&mut fight, 1, &[]);
        assert_eq!((losses(&fight, 2).len(), burning(&fight).len()), (1, 0));
        walks(&mut fight, 2, &[(3, 3), (4, 3)]);
        assert_eq!(burning(&fight), [(2, 3), (3, 3)], "all but the one where it stands");
        // Its friend steps in, and its own flame is out.
        walks(&mut fight, 3, &[(3, 1), (3, 2), (3, 3)]);
        assert_eq!((losses(&fight, 3).len(), burning(&fight).len()), (1, 2));
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 2, &[(4, 4)]);
        assert_eq!(burning(&fight).len(), 2, "nothing new");
        walks(&mut fight, 0, &[]);
        assert_eq!(burning(&fight).len(), 2);
        walks(&mut fight, 3, &[(2, 3)]);
        assert!(burning(&fight).is_empty(), "everybody has had a turn with it");
        assert_eq!(losses(&fight, 3).len(), 1);
    }

    #[test]
    fn the_fire_comes_out_of_somebody_elses_bell() {
        let who = [("HORN", (0, 3)), ("OBOE", (0, 6)), ("TUBA", (5, 5)), ("HARP", (4, 3))];
        let mut fight = on_stage(&who);
        let friend = fight.at(3);
        play_at(&mut fight, 0, Slot::Lv2, Aim::At(2, friend));
        let (whose, roasted) = (losses(&fight, 2), losses(&fight, 3));
        assert!(whose.len() == 1 && roasted.len() == 1 && whose[0].1 > roasted[0].1);
        assert_eq!(burning(&fight), [(3, 2), (4, 3), (4, 4)]);
        // Alone it is only its own problem.
        let mut fight = on_stage(&[("HORN", (0, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        assert_eq!((losses(&fight, 1).len(), burning(&fight).len()), (1, 3));
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 0, &[]);
        assert!(burning(&fight).is_empty());
    }

    #[test]
    fn it_rolls_right_over_its_own_friend() {
        let who = [("HORN", (0, 3)), ("OBOE", (0, 6)), ("TUBA", (2, 3)), ("HARP", (4, 3))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Dance(2, Dir(0)));
        assert_eq!(sq(&fight, 2), (6, 3), "to the edge");
        let (rolls, over) = (losses(&fight, 2), losses(&fight, 3));
        assert!(rolls.len() == 1 && over.len() == 1 && rolls[0].1 > over[0].1);
        assert_eq!(fight.stays.len(), 1, "the other one burns now");
        walks(&mut fight, 1, &[]);
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 3, &[]);
        assert!(fight.stays.is_empty(), "until its turn");
    }

    #[test]
    fn nobody_is_rolled_over_a_friend_of_the_horn() {
        let who = [("HORN", (0, 3)), ("OBOE", (4, 3)), ("TUBA", (2, 3)), ("HARP", (6, 0))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Dance(2, Dir(2)));
        assert_eq!(sq(&fight, 2), (2, 6));
        fight.put(2, q(&fight, 3, 3), How::Push);
        assert!(roll(&fight, 0, 2, Dir(0)).end.is_none());
    }

    #[test]
    fn the_fire_doubles_on_every_beat() {
        let who = [("HORN", (0, 6)), ("OBOE", (0, 4)), ("TUBA", (3, 2)), ("HARP", (6, 6))];
        let mut fight = on_stage(&who);
        let start = q(&fight, 1, 5);
        let beats = doubles(&fight, 0, start).map(Squares::many);
        assert_eq!(beats, [1, 1, 2, 4, 8]);
        play_at(&mut fight, 0, Slot::Low, Aim::Square(start));
        assert_eq!(burning(&fight).len(), 16);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        walks(&mut fight, 2, &[]);
        assert_eq!(losses(&fight, 2).len(), 1, "who stands still isn't burnt again");
        for v in [1, 3, 0] {
            walks(&mut fight, v, &[]);
        }
        assert!(burning(&fight).is_empty());
    }
}
