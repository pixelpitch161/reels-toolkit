//! Flugelhorn, the moth: A soft, clumsy moth in love with every light it sees; it only wants to cuddle, and everybody else gets hurt.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "FLUGELHORN",
    size: Size::Light,
    reach: 9,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Lamp",
            "Switches one enemy on like a lamp, anywhere on the stage, even across a gap. It cannot help itself: it flies there, whirls once round the lamp, bumping every enemy next to it, and stays on a square beside it.",
        ),
        Move::new(
            "LOOSE THREAD",
            "The floor is knitted, and it finds the loose end. It pulls: up to 6 squares in front of it unravel, one by one. Whoever stands there falls in, is hurt, and climbs out beside the gap.",
        ),
        Move::new(
            "BUTTERFLY EFFECT",
            "Beats its wings once, very gently. The puff of air grows with every square it crosses and always goes for the enemy farthest away. When it gets there it is a tornado: the longer the way, the harder it hits.",
        ),
        Move::new(
            "FAIRY LIGHTS",
            "Winds one string of little lights round up to three enemies, anywhere; one alone gets all of it. It only wants one bulb and pulls it out. One goes out, they all go out, with a bang.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(lamps, lamp),
        Act::Way(on_the_thread, loose_thread),
        Act::Foe(farthest, butterfly_effect),
        Act::All(anybody, fairy_lights),
    ])
    // (it flies to its lamp, it doesn't walk; the thread and the puff of air need their time after a short walk)
    .walk(Slot::Ability, Walk::STILL)
    .walk(Slot::Lv2, Walk::far(2))
    .walk(Slot::Lv3, Walk::far(1))
    .lead(|slot, _| match slot {
        Slot::Lv2 => 1.5,
        Slot::Lv3 => 2.5,
        _ => 0.0,
    }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The squares that a LOOSE THREAD has unravelled, until they have knitted themselves together again.
    Gap(Squares),
}

impl Lasts for Own {
    fn stands(&self, _: &Fight, _: It) -> Squares {
        let Own::Gap(squares) = *self;
        squares
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Gap(squares) = *self;
        let moves = squares.into_iter().any(|q| to(q) != q);
        moves.then(|| Own::Gap(squares.into_iter().map(to).collect()).into())
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        0.1
    }
}

// ---- Lamp

/// When it is off, in beats before the big one, how long it flies there, and how long it whirls round the lamp then.
const OFF: f64 = 1.5;
const FLIES: f64 = 0.5;
const WHIRLS: f64 = 0.5;

/// Where it stays beside its lamp `v`: where it is, if that is next to it.
fn beside_it(fight: &Fight, me: usize, v: usize) -> Option<At> {
    let (from, on) = (fight.at(me), fight.at(v));
    if fight.dist(from, on) == 1 {
        return Some(from);
    }
    fight.beside(on, from)
}

fn lamps(fight: &Fight, me: usize) -> Heads {
    fight.foes(me).only(|v| beside_it(fight, me, v).is_some())
}

/// Tells of the `lamp`: from which square it comes, where the lamp stands and where it stays then, and who is hit: the lamp,
/// then those next to it, the way it gets round to them.
fn lamp(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on) = (fight.at(me), fight.at(foe));
    let Some(to) = beside_it(fight, me, foe) else { return };
    let start = direction(fight, on, to);
    let round = |v: usize| (direction(fight, on, fight.at(v)) + 8 - start) % 8;
    let others = fight.near_to(me, on, 1).only(|v| v != foe).sorted_by(round);
    let whom: Heads = [foe].into_iter().chain(others).collect();
    fight.tell(me, say("lamp").at(from).at(on).at(to).whom(whom));
    if to != from {
        fight.later(-OFF, |fight| fight.send(me, to, Way::flies(FLIES, 0.7)));
    }
    for v in others {
        let late = f64::from((direction(fight, on, fight.at(v)) + 8 - start) % 8) / 8.0;
        fight.later(FLIES - OFF + WHIRLS * late, |fight| {
            fight.hit(me, v, 0.4);
        });
    }
    fight.hit(me, foe, 0.9);
}

/// Which of the eight directions leads from `a` to `b` next to it.
fn direction(fight: &Fight, a: At, b: At) -> u8 {
    let (a, b) = (fight.field.sq(a), fight.field.sq(b));
    let toward = |d: &Dir| (d.dc(), d.dr()) == ((b.c - a.c).signum(), (b.r - a.r).signum());
    Dir::ALL.into_iter().find(toward).map_or(0, |d| d.0)
}

// ---- LOOSE THREAD

/// The squares that unravel towards `dir`: up to 6, as far as there is floor and nobody but enemies stands there; and who
/// that is, the first of them first.
fn thread(fight: &Fight, me: usize, dir: Dir) -> (Row, Heads) {
    let (mut row, mut foes) = (Row::new(), Heads::new());
    for q in fight.row(fight.at(me), dir, Line::runs(6)) {
        let falls = |v: usize| fight.against(me, v) && fight.at(v) == q && !fight.of(v).dug;
        match fight.who(q) {
            Some(v) if falls(v) => foes.push(v),
            None if !fight.shut(q) => {}
            _ => break,
        }
        row.push(q);
    }
    (row, foes)
}

fn on_the_thread(fight: &Fight, me: usize, dir: Dir) -> bool {
    !thread(fight, me, dir).1.is_empty()
}

/// When whoever has fallen in climbs out, in beats after the big one, and how long that takes.
const CLIMBS: (f64, f64) = (0.48, 0.42);

/// When the square `i` of the row goes, in beats after the big one, if the first enemy stands on square `first`: that one goes
/// right then, those before it one by one in the beat before, and the others right after it.
fn goes(i: usize, first: usize) -> f64 {
    match i.checked_sub(first) {
        None => i as f64 / first as f64 - 1.0,
        Some(after) => 0.06 * after as f64,
    }
}

/// Tells of the `thread`: its own square and then those that unravel, n being which of them the first enemy stands on (0 is
/// the first square), and of everybody who `falls`: in where, out where, n being when. The `gap` stays, with its squares.
fn loose_thread(fight: &mut Fight, me: usize, dir: Dir) {
    let (row, foes) = thread(fight, me, dir);
    let place = |v: usize| row.into_iter().position(|q| q == fight.at(v)).unwrap_or(0);
    let falls: Vec<(usize, usize)> = foes.into_iter().map(|v| (v, place(v))).collect();
    let first = falls.first().map_or(0, |f| f.1);
    fight.tell(me, say("thread").at(fight.at(me)).all(row).whom(foes).n(first as f64));
    let mut gap: Squares = row.into_iter().collect();
    for (v, i) in falls {
        let from = fight.at(v);
        fight.later(goes(i, first), |fight| {
            fight.hit(me, v, 1.3);
        });
        if !fight.alive(v) {
            continue;
        }
        // out beside the gap, as near as there is room (without any, its square holds)
        let out = fight.spots(from, FAR).without(gap);
        let Some(to) = best_of(out, |q| -fight.straight(q, from)) else {
            gap = gap.without(Squares::just(from));
            continue;
        };
        fight.tell(me, say("falls").on(v).at(from).at(to).n(goes(i, first)));
        fight.later(CLIMBS.0, |fight| fight.send(v, to, Way::flies(CLIMBS.1, 0.5)));
    }
    let there = row.into_iter().filter(|&q| gap.has(q));
    let gone = say("gap").all(there).n(first as f64);
    fight.comes_to_stay(me, Own::Gap(gap), Span::Rounds(1), gone);
}

// ---- BUTTERFLY EFFECT

/// The enemy that is the farthest away, and any other who is just as far.
fn farthest(fight: &Fight, me: usize) -> Heads {
    let foes = fight.foes(me);
    let most = foes.into_iter().map(|v| fight.apart(me, v)).max();
    foes.only(|v| Some(fight.apart(me, v)) == most)
}

/// Tells of the `air`: from where to where it goes, on whom, and how many squares it has crossed.
fn butterfly_effect(fight: &mut Fight, me: usize, foe: usize) {
    let way = f64::from(fight.apart(me, foe));
    let air = say("air").at(fight.at(me)).at(fight.at(foe));
    fight.tell(me, air.on(foe).n(way));
    fight.hit(me, foe, (0.3 * way).min(2.1));
}

// ---- FAIRY LIGHTS

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

/// Up to three enemies, the ones with the least health, in the order in which the string gets from one to the next.
fn on_the_string(fight: &Fight, me: usize) -> Heads {
    let weakest = fight.foes(me).sorted_by(|v| fight.hp(v));
    let mut left: Heads = weakest.into_iter().take(3).collect();
    let (mut string, mut at) = (Heads::new(), fight.at(me));
    while let Some(next) = best_of(left, |v| -fight.straight(at, fight.at(v))) {
        string.push(next);
        at = fight.at(next);
        left = left.only(|v| v != next);
    }
    string
}

/// Tells of the `string`: from where it comes, and whom it is wound round, with their squares.
fn fairy_lights(fight: &mut Fight, me: usize) {
    let foes = on_the_string(fight, me);
    let share = match foes.len() {
        0 | 1 => 2.4,
        2 => 1.4,
        _ => 1.1,
    };
    let squares: Vec<At> = foes.into_iter().map(|v| fight.at(v)).collect();
    fight.tell(me, say("string").at(fight.at(me)).all(squares).whom(foes));
    for foe in foes {
        fight.hit(me, foe, share);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_flies_to_its_lamp_and_bumps_whoever_is_beside_it() {
        let who = [
            ("FLUGELHORN", (0, 0)),
            ("OBOE", (0, 6)),
            ("TUBA", (4, 4)),
            ("HARP", (5, 4)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!(sq(&fight, 0), (3, 3));
        let (lamp, other) = (losses(&fight, 2), losses(&fight, 3));
        assert!(lamp.len() == 1 && other.len() == 1 && lamp[0].1 > other[0].1);
        // From right next to it it only whirls round.
        let mut fight = on_stage(&[("FLUGELHORN", (3, 3)), ("TUBA", (4, 4))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        assert_eq!((sq(&fight, 0), losses(&fight, 1).len()), ((3, 3), 1));
    }

    #[test]
    fn the_floor_unravels_and_knits_itself_together_again() {
        let mut fight = on_stage(&[("FLUGELHORN", (0, 3)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Way(Dir(0)));
        let (c, r) = sq(&fight, 1);
        assert!(r != 3 && (c - 3).abs() <= 1, "it has climbed out beside the gap");
        assert_eq!(losses(&fight, 1).len(), 1);
        assert!((1..=6).all(|c| fight.shut(q(&fight, c, 3))));
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 0, &[(1, 3)]);
        assert_eq!((sq(&fight, 0), fight.stays.len()), ((1, 3), 0));
    }

    #[test]
    fn it_leaves_its_own_side_on_the_floor() {
        let who = [
            ("FLUGELHORN", (0, 3)),
            ("OBOE", (3, 3)),
            ("TUBA", (2, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Way(Dir(0)));
        assert_eq!((losses(&fight, 1).len(), losses(&fight, 2).len()), (0, 1));
        assert!(losses(&fight, 3).is_empty() && !fight.shut(q(&fight, 5, 3)));
    }

    #[test]
    fn the_longer_the_way_the_harder_it_hits() {
        let took = |c: i8| {
            let mut fight = on_stage(&[("FLUGELHORN", (0, 3)), ("TUBA", (c, 3))]);
            play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(1));
            losses(&fight, 1)[0].1
        };
        assert!(took(6) > 2 * took(2));
        let who = [
            ("FLUGELHORN", (0, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (2, 3)),
            ("HARP", (5, 3)),
        ];
        let fight = on_stage(&who);
        let far: Vec<usize> = farthest(&fight, 0).into_iter().collect();
        assert_eq!(far, [3], "only the one farthest away");
    }

    #[test]
    fn one_alone_gets_the_whole_string() {
        // How much of a string each of them gets, compared with a lamp's hit (0.9 of an average one).
        let share = |who: &[(&str, (i8, i8))], foe: usize| {
            let mut lights = on_stage(who);
            play(&mut lights, 0, Slot::Low);
            let mut lamp = on_stage(who);
            play_at(&mut lamp, 0, Slot::Ability, Aim::Foe(foe));
            0.9 * f64::from(losses(&lights, foe)[0].1) / f64::from(losses(&lamp, foe)[0].1)
        };
        let alone = [("FLUGELHORN", (0, 3)), ("TUBA", (4, 3))];
        let two = [
            ("FLUGELHORN", (0, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (4, 3)),
            ("HARP", (6, 0)),
        ];
        assert!((2.3..2.5).contains(&share(&alone, 1)));
        assert!((1.3..1.5).contains(&share(&two, 2)) && (1.3..1.5).contains(&share(&two, 3)));
    }
}
