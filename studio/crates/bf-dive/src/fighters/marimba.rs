//! Marimba, the piñata party: A children's party out of control: blindfold, sweets, a grandmother, and it is quite sure that you are the piñata.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "MARIMBA",
    size: Size::Heavy,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "No peeking",
            "Blindfolded, it whacks a fighter up to 2 squares away with its party stick. Sweets fall out onto the squares beside it: a part of its health. Whoever walks over one, friend or foe, gets that health.",
        ),
        Move::new(
            "YOUR TURN",
            "Ties its blindfold on an enemy up to 3 squares away and spins it round. On its next turn that enemy sees nothing: it can only find, and hit, somebody right next to it.",
        ),
        Move::new(
            "GRANDMA'S TURN",
            "A tiny grandmother takes an enemy by the ear, wherever it stands, and marches it into the nearest corner, one smack with her slipper on every beat. In the corner it gets the big one.",
        ),
        Move::new(
            "CONGA LINE",
            "All enemies have to join a conga line behind the Marimba and hop after it for three squares, wherever it leads. On the big beat everybody in the line kicks out backwards and hits the one behind.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(|fight, me| fight.near(me, 2), no_peeking),
        Act::Foe(|fight, me| fight.near(me, 3), your_turn),
        Act::Foe(|fight, me| fight.near(me, FAR), grandmas_turn),
        Act::Own(ways_to_lead, conga_line),
    ])
    // (it leads the line instead of walking first)
    .walk(Slot::Low, Walk::STILL),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// One of the sweets of No peeking.
    Sweet {
        /// Where it lies.
        at: u8,
    },
    /// The cloth of YOUR TURN.
    Blindfold {
        /// Whose eyes it is tied over.
        on: u8,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Blindfold { on } => Some(on.into()),
            Own::Sweet { .. } => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::Sweet { at } if to(at.into()) != usize::from(at) => {
                let at = to(at.into()) as u8;
                Some(Own::Sweet { at }.into())
            }
            _ => None,
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        if let Own::Sweet { at } = *self
            && to == usize::from(at)
        {
            fight.does(it, say("eaten").on(who).at(to));
            // (on its own way nobody loses the LOW over one that it may be about to play)
            let left = f64::from(LOW_AT) - f64::from(fight.hp(who));
            let keeps = left >= 0.0 && fight.now.walks == Some(who as u8);
            let most = if keeps { left / fight.field.average } else { SWEET };
            fight.heal(who, SWEET.min(most), it.by);
            fight.end(it);
        }
    }

    fn floor(&self, fight: &Fight, _: It, _: usize, floor: &mut Floor) {
        if let Own::Sweet { at } = *self {
            floor.cost[usize::from(at)] -= SWEET * fight.field.average;
        }
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        match *self {
            Own::Blindfold { on } if usize::from(on) == who => Takes::Turn,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        gropes(fight, it, who);
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        // (that turn was missed, or something else had it)
        if self.on() == Some(who) {
            fight.end(it);
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Sweet { at } => {
                let far = |some: Heads| some.into_iter().map(|v| fight.far(at.into(), v)).min();
                let ours = far(fight.mates(it.by)).unwrap_or(FAR) < far(fight.foes(it.by)).unwrap_or(FAR);
                if ours { 0.08 } else { -0.08 }
            }
            // (it only finds who stands next to it)
            Own::Blindfold { on } => match touched(fight, on.into(), fight.at(on.into())) {
                Some(v) if !fight.against(it.by, v) => 0.1,
                Some(_) => 1.2,
                None => 0.75,
            },
        }
    }
}

// ---- No peeking

/// The health in a sweet, as a share of an average hit.
const SWEET: f64 = 0.15;
/// At this health, and below, a LOW is ready.
const LOW_AT: u16 = 300;

/// Tells of the `whack` (from where, to where, whom). Every `sweet` comes from the square of the one it falls out of onto
/// its own; n is 0, 1 or 2.
fn no_peeking(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on, out) = (fight.at(me), fight.at(foe), fight.toward(me, foe));
    fight.tell(me, say("whack").at(from).at(on).on(foe));
    fight.hit(me, foe, 1.2);
    // to its left, behind it and to its right, or wherever else there is room beside it
    let ways = [-2, 0, 2, -1, 1, -3, 3, 4].map(|k| out.turned(k));
    let there = ways.into_iter().filter_map(|dir| fight.step(on, dir));
    let there: Row = there.filter(|&q| fight.free(q) && !sweet_on(fight, q)).collect();
    for (q, n) in there.at_most(3).into_iter().zip(0..) {
        let sweet = say("sweet").at(on).at(q).n(f64::from(n));
        fight.comes_to_stay(me, Own::Sweet { at: q as u8 }, Span::Rounds(2), sweet);
    }
}

/// Whether a sweet lies on `q`, anybody's.
fn sweet_on(fight: &Fight, q: At) -> bool {
    let there = |own: &All| matches!(own, All::Marimba(Own::Sweet { at }) if usize::from(*at) == q);
    fight.stays.iter().any(|s| there(&s.own))
}

// ---- YOUR TURN

/// The `blindfold` flies over to that one (from where, to where) and is tied on the big beat.
fn your_turn(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on) = (fight.at(me), fight.at(foe));
    fight.end_all(|_, own| matches!(own, All::Marimba(b) if b.on() == Some(foe)));
    let cloth = say("blindfold").on(foe).at(from).at(on);
    fight.comes_to_stay(me, Own::Blindfold { on: foe as u8 }, Span::Open, cloth);
    fight.hit(me, foe, 0.9);
}

/// Whom `who` touches when it feels about on `q`: friend or foe, who can tell. Of several the first one in the line-up.
fn touched(fight: &Fight, who: usize, q: At) -> Option<usize> {
    fight.there().only(|v| v != who && fight.far(q, v) <= 1).first()
}

/// The turn of `who` under the blindfold: it feels its way with a stick, a square on every beat, and quite the wrong way,
/// until it touches somebody. On the big beat it whacks that one, or thin air, and the cloth drops off. Tells of the way it
/// `gropes` (from where, and over which squares) and of its `whack` (from where, and to where if it finds somebody).
fn gropes(fight: &mut Fight, it: It, who: usize) {
    let (mut q, mut way) = (fight.at(who), Row::new());
    let nearest = fight.nearest(who).map_or(Dir(2), |v| fight.toward(who, v));
    let mut dir = nearest.turned(4);
    for _ in 0..fight.most_steps(who).min(3) {
        if touched(fight, who, q).is_some() {
            break;
        }
        let veers = match fight.luck() {
            Some(r) if r < 0.3 => 1,
            Some(r) if r < 0.6 => -1,
            _ => 0,
        };
        // (at the edge it feels its way along it)
        let next = [veers, 0, 1, -1, 2, -2, 3, -3].into_iter().find_map(|k| {
            let t = fight.step(q, dir.turned(k))?;
            let open = !fight.shut_to(t, who) && fight.who(t).is_none() && !way.has(t);
            open.then_some((t, dir.turned(k)))
        });
        let Some((t, on)) = next else { break };
        way.push(t);
        (q, dir) = (t, on);
    }
    fight.does(it, say("gropes").on(who).at(fight.at(who)).all(way));
    fight.walk(who, way, 0.0, None);
    if !fight.alive(who) {
        return;
    }
    fight.beats(who, 3);
    if !fight.alive(who) {
        return;
    }
    fight.set_time(fight.now.hit);
    let q = fight.at(who);
    let found = touched(fight, who, q);
    let there = found.map(|v| fight.at(v));
    fight.does(it, say("whack").at(q).all(there).whom(found.into_iter().collect()));
    if let Some(v) = found {
        fight.hit(who, v, 1.0);
    }
    fight.later(0.75, |fight| fight.end(it));
}

// ---- GRANDMA'S TURN

/// Which corner of the floor `q` is, if it is one: there is nothing on two sides of it that lie next to each other.
fn corner(fight: &Fight, q: At) -> Option<Dir> {
    let nothing = |dir: Dir| fight.field.stage.step(q, dir).is_none();
    let slants = [Dir(5), Dir(7), Dir(1), Dir(3)];
    slants
        .into_iter()
        .find(|dir| nothing(dir.turned(-1)) && nothing(dir.turned(1)))
}

/// The way of `foe` over the floor into the nearest corner where nobody stands: none if it is in one already.
fn into_the_corner(fight: &Fight, foe: usize) -> Row {
    let mut way = Row::new();
    let mut q = fight.at(foe);
    if fight.of(foe).dug {
        return way;
    }
    let all = 0..fight.field.stage.n();
    let corners: Squares = all
        .filter(|&t| (t == q || fight.free(t)) && corner(fight, t).is_some())
        .collect();
    let others = fight.there().only(|v| v != foe);
    let others = others.into_iter().fold(Squares::NONE, |all, v| all.and(fight.body(v)));
    while !corners.has(q) && way.len() < 9 {
        let Some(next) = fight.next_on_way(q, corners, others) else {
            break;
        };
        way.push(next);
        q = next;
    }
    way
}

/// Tells of `grandma` (where she takes it by the ear, and over which squares they go), of every `smack`, and of the last
/// one in the `corner` (n is the way that points).
fn grandmas_turn(fight: &mut Fight, me: usize, foe: usize) {
    let (mut at, way) = (fight.at(foe), into_the_corner(fight, foe));
    fight.later(-3.0, |fight| fight.tell(me, say("grandma").on(foe).at(at).all(way)));
    for beat in 0..3 {
        let from = beat as f64 - 3.0;
        fight.later(from, |fight| {
            fight.tell(me, say("smack").on(foe));
            fight.hit(me, foe, 0.3);
        });
        // on they trot until the next beat
        let steps = |k: usize| k * way.len() / 3;
        let (first, last) = (steps(beat), steps(beat + 1));
        for i in first..last {
            let each = 0.6 / (last - first) as f64;
            let trot = Way {
                beats: each,
                ..Way::HOP
            };
            fight.later(from + 0.2 + each * (i - first + 1) as f64, |fight| {
                // (something may have taken it elsewhere on the way)
                if let Some(q) = way.get(i).filter(|_| fight.at(foe) == at) {
                    fight.send(foe, q, trot);
                    at = q;
                }
            });
        }
    }
    let q = fight.at(foe);
    let points = corner(fight, q).unwrap_or(Dir(6));
    fight.tell(me, say("corner").on(foe).at(q).n(points.0.into()));
    fight.hit(me, foe, 1.0);
}

// ---- CONGA LINE

/// How many squares it leads them.
const HOPS: usize = 3;

/// Who has to join, the nearest first.
fn dancers(fight: &Fight, me: usize) -> Heads {
    fight.near(me, FAR).only(|v| !fight.of(v).dug)
}

/// Whether the line gets onto `q`: nobody stands there who isn't in it.
fn for_the_line(fight: &Fight, me: usize, line: Heads, q: At) -> bool {
    !fight.shut_to(q, me) && fight.who(q).is_none_or(|v| v == me || line.has(v))
}

/// Up to `n` squares one after the other from `from` on towards `dir`: straight on, and round the bend where the floor
/// ends. Not over any of `taken`.
fn winds(fight: &Fight, me: usize, line: Heads, from: At, dir: Dir, n: usize, mut taken: Squares) -> Row {
    let (mut q, mut dir, mut way) = (from, dir, Row::new());
    taken.add(from);
    while way.len() < n {
        let bends: &[i8] = if way.is_empty() {
            &[0]
        } else {
            &[0, 1, -1, 2, -2, 3, -3]
        };
        let next = bends.iter().find_map(|&k| {
            let t = fight.step(q, dir.turned(k))?;
            (!taken.has(t) && for_the_line(fight, me, line, t)).then_some((t, dir.turned(k)))
        });
        let Some((t, on)) = next else { break };
        way.push(t);
        taken.add(t);
        (q, dir) = (t, on);
    }
    way
}

/// Every direction in which it can lead them as far as it gets.
fn ways_to_lead(fight: &Fight, me: usize) -> Vec<Aim> {
    let line = dancers(fight, me);
    if line.is_empty() {
        return Vec::new();
    }
    let far = |dir| winds(fight, me, line, fight.at(me), dir, HOPS, Squares::NONE).len();
    let most = Dir::ALL.into_iter().map(far).max().unwrap_or(0);
    let ways = Dir::ALL.into_iter().filter(|&dir| far(dir) == most);
    // (where it can't go anywhere they dance on the spot)
    ways.take(if most == 0 { 1 } else { 8 }).map(Aim::Way).collect()
}

/// On the first beat all of them shoot into the line behind it, and it takes them along square by square. Tells of the
/// `line` (who is in it, the first one behind the Marimba first), of every `hop` (where everybody is with it, the Marimba
/// first), and of the `kick`.
fn conga_line(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Way(dir) = aim else { return };
    let (start, mut line) = (fight.at(me), dancers(fight, me));
    let way = winds(fight, me, line, start, dir, HOPS, Squares::NONE);
    // the squares they dance over, from the last one behind it to the one it gets to
    let gone = way.into_iter().collect();
    let behind = [4, 3, 5, 2, 6].map(|k| winds(fight, me, line, start, dir.turned(k), line.len(), gone));
    let behind = best_of(behind, |row| row.len() as f64).unwrap_or(Row::new());
    let mut floor: Vec<At> = behind.reversed().into_iter().collect();
    let first = floor.len();
    floor.push(start);
    floor.extend(way);
    fight.later(-3.5, |fight| fight.tell(me, say("line").whom(line)));
    for hop in 0..HOPS {
        fight.later(hop as f64 - 3.0, |fight| {
            // (something it danced into may have put it out: then the line stops there)
            if !fight.alive(me) {
                return;
            }
            line = line.only(|v| fight.alive(v));
            let head = first + way.len().min(hop + 1);
            let joins = if hop == 0 { JOINS } else { Way::HOP };
            let mut all = vec![(me, floor[head], Way::HOP)];
            // (who has no room at its end gets as near as it can)
            all.extend(
                line.into_iter()
                    .zip(1..)
                    .map(|(v, k)| (v, floor[head.saturating_sub(k)], joins)),
            );
            fight.send_all(&all);
            if !fight.alive(me) {
                return;
            }
            line = line.only(|v| fight.alive(v));
            let places: Vec<At> = std::iter::once(me).chain(line).map(|v| fight.at(v)).collect();
            fight.tell(me, say("hop").whom(line).all(places).n(hop as f64));
        });
    }
    if !fight.alive(me) {
        return;
    }
    fight.tell(me, say("kick").whom(line));
    let share = match line.len() {
        1 => 2.5,
        2 => 1.6,
        _ => 1.3,
    };
    for v in line {
        fight.hit(me, v, share);
    }
}

/// How they shoot into the line.
const JOINS: Way = Way::flies(0.5, 0.7).landing();

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    #[test]
    fn it_whacks_sweets_out_of_you_and_anybody_can_eat_them() {
        let who = [
            ("MARIMBA", (1, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        let (lost, sweet) = (1000 - fight.hp(2), (SWEET * fight.field.average + 0.5) as u16);
        let sweets: Vec<(i8, i8)> = fight.stays.iter().map(|s| lies(&fight, s.own)).collect();
        assert_eq!(
            sweets,
            [(3, 2), (4, 3), (3, 4)],
            "to its left, behind it and to its right"
        );
        // Walking over one gives back what is in it.
        walks(&mut fight, 2, &[(3, 4), (4, 4)]);
        assert_eq!((1000 - fight.hp(2), fight.stays.len()), (lost - sweet, 2));
        // A friend of the Marimba gets one, too.
        fight.of_mut(1).hp = 500;
        fight.put(1, q(&fight, 3, 1), How::Push);
        walks(&mut fight, 1, &[(3, 2)]);
        assert_eq!((fight.hp(1), fight.stays.len()), (500 + sweet, 1));
        for _ in 0..6 {
            walks(&mut fight, 3, &[]);
        }
        assert!(fight.stays.is_empty(), "two rounds are over");
    }

    fn lies(fight: &Fight, own: All) -> (i8, i8) {
        let All::Marimba(Own::Sweet { at }) = own else {
            panic!("{own:?}")
        };
        let s = fight.field.sq(at.into());
        (s.c, s.r)
    }

    #[test]
    fn blindfolded_it_only_finds_its_neighbours() {
        let who = [("MARIMBA", (1, 3)), ("TUBA", (3, 3))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(1));
        let play = turn(&mut fight, 1, &[(2, 2)], Some((Slot::Low, Aim::All)));
        assert_eq!(play, Play::Taken);
        assert!(
            sq(&fight, 1).0 > 4 && fight.hp(0) == 1000,
            "quite the wrong way, and thin air"
        );
        assert!(fight.stays.is_empty(), "the cloth has dropped off");
        // It would find somebody right next to it, and be it a friend.
        for beside in [0, 1] {
            let who = [
                ("MARIMBA", (0, 3)),
                ("OBOE", (0, 6)),
                ("TUBA", (3, 3)),
                ("HARP", (6, 0)),
            ];
            let mut fight = on_stage(&who);
            play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
            let beside = [0, 3][beside];
            fight.put(beside, q(&fight, 4, 4), How::Push);
            turn(&mut fight, 2, &[], None);
            assert_eq!((losses(&fight, beside).len(), sq(&fight, 2)), (1, (3, 3)));
        }
    }

    #[test]
    fn grandma_puts_it_in_the_corner() {
        let mut fight = on_stage(&[("MARIMBA", (0, 0)), ("TUBA", (4, 4))]);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!(sq(&fight, 1), (6, 6));
        let lost: Vec<u16> = losses(&fight, 1).iter().map(|l| l.1).collect();
        assert!(lost.len() == 4 && lost[3] > 2 * lost[2], "{lost:?}");
        // Somebody is in that one already: she takes it to the next, round everybody.
        let who = [
            ("MARIMBA", (5, 4)),
            ("OBOE", (6, 6)),
            ("TUBA", (5, 3)),
            ("HARP", (3, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert_eq!(sq(&fight, 2), (6, 0));
    }

    #[test]
    fn everybody_joins_the_line_and_kicks_the_one_behind() {
        let who = [
            ("MARIMBA", (3, 3)),
            ("OBOE", (6, 6)),
            ("TUBA", (4, 3)),
            ("HARP", (0, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Way(Dir(0)));
        assert_eq!([0, 2, 3].map(|v| sq(&fight, v)), [(6, 3), (5, 3), (4, 3)]);
        assert_eq!([2, 3].map(|v| losses(&fight, v).len()), [1, 1]);
        // In a corner it leads them out along the edge, and one alone gets it all.
        let mut fight = on_stage(&[("MARIMBA", (6, 0)), ("TUBA", (0, 6))]);
        let ways = fight.act(0, Slot::Low).aims(&fight, 0);
        assert_eq!(ways, [Aim::Way(Dir(2)), Aim::Way(Dir(3)), Aim::Way(Dir(4))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Way(Dir(2)));
        assert_eq!([0, 1].map(|v| sq(&fight, v)), [(6, 3), (6, 2)]);
        assert!(f64::from(losses(&fight, 1)[0].1) > 2.0 * fight.field.average);
    }

    #[test]
    fn there_is_room_for_a_long_line() {
        let who = [
            ("MARIMBA", (0, 0)),
            ("OBOE", (6, 6)),
            ("HARP", (6, 5)),
            ("FLUTE", (6, 4)),
            ("TUBA", (1, 0)),
            ("TUBA", (0, 1)),
            ("TUBA", (1, 1)),
            ("TUBA", (3, 0)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        for (a, b) in [(0, 4), (4, 5), (5, 6)] {
            assert_eq!(fight.apart(a, b), 1, "{:?}", [0, 4, 5, 6, 7].map(|v| sq(&fight, v)));
        }
        assert!((4..8).all(|v| losses(&fight, v).len() == 1));
    }
}
