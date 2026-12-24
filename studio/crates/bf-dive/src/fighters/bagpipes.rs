//! Bagpipes, the Highland games: Half sports day, half farmyard, and always too much air.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BAGPIPES",
    size: Size::Medium,
    reach: 5,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Hot air",
            "Pumps its bag full and lets go: it whizzes off like a balloon, zigzag over up to 5 squares, over gaps and heads, and bumps every enemy on the way. It flops down on the last square.",
        ),
        Move::new(
            "COUNTING SHEEP",
            "Three sheep jump over an enemy up to 4 squares away. The third one doesn't make it and lands on its head. The enemy is asleep: it misses its next turn, unless somebody hits it awake first.",
        ),
        Move::new(
            "HIGHLAND FLING",
            "Stands a tree trunk up with an enemy from next to it on the tip, then lets it fall along a row: the enemy comes down 4 squares away, and whoever is under the trunk gets it too.",
        ),
        Move::new(
            "BAG BURST",
            "Swells until it fills 3 by 3 squares and squeezes everyone out. The first enemy to hit it does no harm: the bag bursts in its face. If nobody dares, it rolls after them next turn and bursts.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Own(flights, hot_air),
        Act::Foe(within_four, counting_sheep),
        Act::Own(rows_to_fall_on, highland_fling),
        Act::All(always, bag_burst),
    ])
    .walk(Slot::Lv3, Walk::far(1))
    .walk(Slot::Low, Walk::STILL)
    .lead(|slot, _| if slot == Slot::Lv3 { HEAVES } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The third sheep of COUNTING SHEEP, on whoever sleeps under it.
    Sheep {
        /// On whom it lies.
        on: u8,
        /// Whether that one has missed its turn.
        missed: bool,
    },
    /// The tree trunk of HIGHLAND FLING.
    Trunk {
        /// The squares it lies on.
        lies: Squares,
        /// Where its foot is, and the square past its tip.
        ends: (u8, u8),
        /// Whether there is a gap under it.
        bridges: bool,
    },
    /// Its own bag, as big as nine squares.
    Bag {
        /// Who has hit it, once it has burst.
        burst: Option<u8>,
    },
}

impl Lasts for Own {
    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            // (a missed turn takes no time, so it sleeps on while somebody else plays the next one)
            Own::Sheep { on, .. } if usize::from(on) == who => fight.becomes(it, Own::Sheep { on, missed: true }),
            Own::Sheep { missed: true, .. } | Own::Bag { burst: Some(_) } => fight.end(it),
            _ => {}
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        if let Own::Bag { burst: None } = self
            && who == it.by
            && fight.now.walks != Some(who as u8)
        {
            let nine = fight.round_about(to, 1);
            fight.spread(who, nine);
        }
    }

    fn blow(&self, _: &mut Fight, it: It, blow: &mut Blow) {
        // (the whole attack that burst it does no harm, even if that has ten hits)
        if let Own::Bag { burst } = *self
            && blow.foe == it.by
            && burst.is_none_or(|by| usize::from(by) == blow.me)
        {
            blow.d = 0.0;
        }
    }

    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, took: u16) {
        match *self {
            // hit awake
            Own::Sheep { on, .. } if usize::from(on) == blow.foe && took > 0 => fight.end(it),
            // (nobody sees that coming: a brain only finds that its hits do no harm)
            Own::Bag { burst: None } if blow.foe == it.by && fight.is_real() => {
                fight.becomes(
                    it,
                    Own::Bag {
                        burst: Some(blow.me as u8),
                    },
                );
                bursts(fight, it, blow.me);
            }
            _ => {}
        }
    }

    fn ends(&self, fight: &mut Fight, _: It) {
        if let Own::Sheep { on, missed: false } = *self {
            fight.of_mut(on.into()).freeze = false;
            fight.off(on.into(), Sign::Freeze);
        }
    }

    fn takes(&self, _: &Fight, it: It, who: usize) -> Takes {
        match self {
            Own::Bag { burst: None } if who == it.by => Takes::Turn,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, _: usize) {
        rolls(fight, it);
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Sheep { on, .. } => Some(on.into()),
            _ => None,
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Trunk { lies, .. } => lies,
            _ => Squares::NONE,
        }
    }

    fn way(&self, _: &Fight, _: It) -> Option<(At, At)> {
        match *self {
            Own::Trunk {
                ends, bridges: true, ..
            } => Some((ends.0.into(), ends.1.into())),
            _ => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Trunk { lies, ends, bridges } = *self else {
            return None;
        };
        let new: Squares = lies.map(to).collect();
        let far = (to(ends.0.into()) as u8, to(ends.1.into()) as u8);
        let own = Own::Trunk {
            lies: new,
            ends: far,
            bridges,
        };
        ((new, far) != (lies, ends)).then(|| own.into())
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match self {
            Own::Sheep { .. } => 0.0,
            Own::Trunk { .. } => 0.1,
            Own::Bag { .. } => 0.9 + 0.3 * fight.near(it.by, 2).len() as f64,
        }
    }
}

// ---- Hot air

/// Over how many squares it flies at most.
const FLIES: u8 = 5;
/// How many beats it takes for a square once it has bumped somebody.
const SQUARE: f64 = 0.25;

/// A flight like that of a balloon somebody has let go.
struct Flight {
    /// Whom it bumps, each with the number of squares it has flown by then.
    bumps: Vec<(usize, u8)>,
    /// The square it flops down on, and over how many squares it has got by then. (Less than to the last one it bumps: then
    /// it bounces off that one, back to there.)
    lands: (At, u8),
}

/// Where `me` flies when it goes one square after the other in the first and the second of these directions in turn: over
/// gaps and heads, up to a wall or the end of the stage.
fn flight(fight: &Fight, me: usize, ways: [Dir; 2]) -> Flight {
    let (from, stage) = (fight.at(me), &fight.field.stage);
    let (wide, deep) = (stage.map.w() as i8, stage.map.h() as i8);
    let mut at = fight.field.sq(from);
    let (mut bumps, mut lands) = (Vec::new(), (from, 0));
    for n in 1..=FLIES {
        at = at + ways[usize::from(n % 2 == 0)];
        if !(0..wide).contains(&at.c) || !(0..deep).contains(&at.r) {
            break;
        }
        let Some(q) = stage.find(at) else { continue };
        if fight.walled(q) || fight.parted(from, q) {
            break;
        }
        match fight.who(q) {
            Some(v) if fight.against(me, v) && !bumps.iter().any(|b: &(usize, u8)| b.0 == v) => bumps.push((v, n)),
            None if fight.free(q) => lands = (q, n),
            _ => {}
        }
    }
    Flight { bumps, lands }
}

/// Every zigzag that bumps somebody: a little to the left and a little to the right of each of the eight directions, or the
/// other way round.
fn flights(fight: &Fight, me: usize) -> Vec<Aim> {
    let ways = Dir::ALL
        .into_iter()
        .flat_map(|dir| [[-1, 1], [1, -1]].map(|k| k.map(|k| dir.turned(k))));
    let bumps = ways.filter(|&ways| !flight(fight, me, ways).bumps.is_empty());
    bumps.map(|[a, b]| Aim::Bounce(a, b)).collect()
}

/// It lets go a little before the big beat and bumps the first one on it. Tells of its `flight` as it starts (from where, to
/// where it flops down; n: over how many squares, a hundred for each of them, and its two directions, ten for the first), of
/// every `bump` (whom; n: how many squares it has flown), and of the `flop` when it lies there.
fn hot_air(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Bounce(a, b) = aim else { return };
    let Flight { bumps, lands } = flight(fight, me, [a, b]);
    let (Some(&(_, first)), Some(&(_, last))) = (bumps.first(), bumps.last()) else {
        return;
    };
    let (from, far) = (fight.at(me), last.max(lands.1));
    let goes = -(0.35 + 0.1 * f64::from(first));
    let bounces = if lands.1 < last { 1.5 * SQUARE } else { 0.0 };
    let ends = SQUARE * f64::from(far - first) + bounces;
    fight.later(goes, |fight| {
        let n = 100 * u16::from(far) + 10 * u16::from(a.0) + u16::from(b.0);
        fight.tell(me, say("flight").at(from).at(lands.0).n(n.into()));
        // (its drawing takes it round the bends)
        fight.send(me, lands.0, Way::flies(ends - goes, 0.02));
    });
    for (i, (foe, n)) in bumps.into_iter().enumerate() {
        fight.later(SQUARE * f64::from(n - first), |fight| {
            fight.tell(me, say("bump").on(foe).n(n.into()));
            fight.hit(me, foe, if i == 0 { 1.0 } else { 0.6 });
        });
    }
    fight.later(ends, |fight| fight.tell(me, say("flop").at(lands.0)));
}

// ---- COUNTING SHEEP

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Tells of the `sheep` (over whom) and leaves the third one on it.
fn counting_sheep(fight: &mut Fight, me: usize, foe: usize) {
    fight.tell(me, say("sheep").on(foe).at(fight.at(foe)));
    fight.hit(me, foe, 0.5);
    if fight.alive(foe) {
        fight.sign_unseen(foe, Sign::Freeze, 1, me);
        let own = Own::Sheep {
            on: foe as u8,
            missed: false,
        };
        fight.comes_to_stay(me, own, Span::Open, say("asleep").on(foe));
    }
}

// ---- HIGHLAND FLING

/// How many beats before the big one it heaves the trunk up.
const HEAVES: f64 = 2.0;
/// How many squares long the trunk is.
const TRUNK: u8 = 4;

/// Where the one on the tip comes down when the trunk falls towards `dir`: 4 squares away, or as near to that as there is
/// room.
fn tip(fight: &Fight, me: usize, dir: Dir) -> Option<At> {
    let from = fight.at(me);
    let row = fight.row(from, dir, Line::flies(TRUNK));
    let room = |&q: &At| fight.free(q) && fight.dist(from, q) > 1;
    row.reversed().into_iter().find(room)
}

/// Everybody next to it, along every row that has the most room.
fn rows_to_fall_on(fight: &Fight, me: usize) -> Vec<Aim> {
    let from = fight.at(me);
    let far = |dir| tip(fight, me, dir).map_or(0, |q| fight.dist(from, q));
    let most = Dir::ALL.map(far).into_iter().max().unwrap_or(0);
    let rows = || Dir::ALL.into_iter().filter(|&dir| most > 0 && far(dir) == most);
    let up = fight.near(me, 1).only(|v| !fight.of(v).dug);
    up.into_iter()
        .flat_map(|foe| rows().map(move |dir| Aim::Dance(foe, dir)))
        .collect()
}

/// Tells of the `trunk` as it is heaved up: from its foot to the square past its tip, whom it takes up, and then those who are
/// going to be under it.
fn highland_fling(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    let Some(tip) = tip(fight, me, dir) else { return };
    fight.end_all(|by, own| by == me && matches!(own, All::Bagpipes(Own::Trunk { .. })));
    let from = fight.at(me);
    let far = fight.dist(from, tip);
    let row = fight.row(from, dir, Line::flies(far - 1));
    let under: Squares = row.into_iter().collect();
    let stand = fight.there().only(|v| v != foe && under.has(fight.at(v)));
    fight.later(-HEAVES, |fight| {
        fight.tell(me, say("trunk").at(from).at(tip).on(foe));
    });
    fight.hit(me, foe, 1.6);
    for v in stand.only(|v| fight.against(me, v)) {
        fight.hit(me, v, 0.7);
    }
    // the one on the tip bounces off it, and the others get out from under it, to the nearest square beside it
    let (mut taken, mut go) = (
        Squares::just(tip).and(under),
        vec![(foe, tip, Way::flies(HEAVES, 1.0).landing())],
    );
    let lifted = fight.at(foe);
    let mut free = Squares::NONE;
    for q in 0..fight.field.stage.n() {
        if fight.free(q) || q == lifted {
            free.add(q);
        }
    }
    let mut lies = under;
    for v in stand {
        let at = fight.at(v);
        let beside = free.without(taken).filter(|&q| fight.dist(at, q) == 1);
        match best_of(beside, |q| -fight.straight(at, q)).filter(|_| !fight.of(v).dug) {
            Some(q) => {
                taken.add(q);
                go.push((v, q, Way::flies(0.5, 0.3)));
            }
            None => lies.remove(at),
        }
    }
    fight.send_all(&go);
    let own = Own::Trunk {
        lies,
        ends: (from as u8, tip as u8),
        bridges: under.many() < usize::from(far - 1),
    };
    fight.comes_to_stay(me, own, Span::Rounds(2), say("log").at(from).at(tip).all(lies));
}

// ---- BAG BURST

/// How far it rolls after them, in squares.
const ROLLS: u8 = 3;

/// On the big beat it fills three by three squares. Tells of it as it `swells` (where, and whom it is going to squeeze out).
fn bag_burst(fight: &mut Fight, me: usize) {
    let at = fight.at(me);
    let nine = fight.round_about(at, 1);
    let inside = fight.there().only(|v| v != me && nine.has(fight.at(v)));
    fight.later(-3.0, |fight| fight.tell(me, say("swells").at(at).whom(inside)));
    for v in inside.only(|v| fight.against(me, v)) {
        fight.hit(me, v, 0.5);
    }
    let mut room: Squares = (0..fight.field.stage.n())
        .filter(|&q| fight.free(q))
        .collect::<Squares>()
        .without(nine);
    let mut go = Vec::new();
    for v in inside.only(|v| !fight.of(v).dug) {
        // (the way it is pressed, if there is room)
        let was = fight.at(v);
        let away = fight.toward(me, v);
        let near = |q: At| -fight.straight(was, q) - 0.2 * f64::from(fight.field.stage.dir_to(was, q).apart(away));
        if let Some(q) = best_of(room, near) {
            room.remove(q);
            go.push((v, q, Way::flies(0.5, 0.5).turning(1.0)));
        }
    }
    fight.send_all(&go);
    fight.spread(me, nine);
    fight.comes_to_stay(me, Own::Bag { burst: None }, Span::Open, say("bag").at(at));
}

/// How long one of its pipes flies to whoever has hit it from further away, in beats.
const PIPE: f64 = 0.35;

/// It bursts in the face of `foe`, and everybody else within two squares feels it, too. Tells of it: `bursts` (where, whom it
/// is in the face of, and for how many beats a pipe flies to that one).
fn bursts(fight: &mut Fight, it: It, foe: usize) {
    let (me, at) = (it.by, fight.at(it.by));
    fight.spread(me, Squares::NONE);
    let flies = if fight.far(at, foe) > 2 { PIPE } else { 0.0 };
    fight.does(it, say("bursts").at(at).on(foe).n(flies));
    for v in fight.near_to(me, at, 2).only(|v| v != foe) {
        fight.bites(it, v, 1.0);
    }
    fight.later(flies, |fight| {
        fight.bites(it, foe, 2.0);
    });
}

/// Nobody has dared: it rolls after the nearest one, and goes off on the big beat, in the face of whom it has got at.
fn rolls(fight: &mut Fight, it: It) {
    let me = it.by;
    fight.spread(me, Squares::NONE);
    let Some(foe) = fight.nearest(me) else {
        fight.end(it);
        return;
    };
    let others = fight.there().only(|v| v != me).into_iter();
    let bodies = others.fold(Squares::NONE, |all, v| all.and(fight.body(v)));
    let (mut path, mut q) = (Row::new(), fight.at(me));
    while path.len() < usize::from(ROLLS) && fight.far(q, foe) > 1 {
        let Some(next) = fight.next_on_way(q, fight.body(foe), bodies.without(fight.body(foe))) else {
            break;
        };
        path.push(next);
        q = next;
    }
    fight.does(it, say("rolls").at(fight.at(me)).all(path).on(foe));
    fight.walk(me, path, 0.0, None);
    fight.beats(me, 3);
    if !fight.alive(me) {
        return;
    }
    fight.set_time(fight.now.hit);
    // (this is its own turn: it can finish somebody off)
    fight.now.hitting = true;
    if let Some(foe) = fight.nearest(me) {
        fight.becomes(it, Own::Bag { burst: Some(foe as u8) });
        bursts(fight, it, foe);
    }
    fight.now.hitting = false;
    fight.take_back();
    fight.end(it);
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_flies_a_zigzag_and_bumps_everybody_on_it() {
        let who = [
            ("BAGPIPES", (0, 3)),
            ("FLUTE", (0, 6)),
            ("TUBA", (1, 2)),
            ("HARP", (3, 2)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Bounce(Dir(7), Dir(1)));
        let (first, further) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((first.len(), further.len()), (1, 1));
        assert!(first[0].1 > further[0].1);
        assert_eq!(sq(&fight, 0), (5, 2), "five squares");
    }

    #[test]
    fn at_the_end_of_the_stage_it_bounces_off() {
        let mut fight = on_stage(&[("BAGPIPES", (4, 0)), ("TUBA", (6, 0))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Bounce(Dir(1), Dir(7)));
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 0)), (1, (5, 1)));
    }

    #[test]
    fn whoever_sleeps_misses_its_turn() {
        let mut fight = on_stage(&[("BAGPIPES", (0, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        assert!(fight.of(1).freeze);
        walks(&mut fight, 1, &[(5, 3)]);
        assert_eq!(
            (sq(&fight, 1), fight.stays.len()),
            ((4, 3), 1),
            "it sleeps through that"
        );
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty());
        walks(&mut fight, 1, &[(5, 3)]);
        assert_eq!(sq(&fight, 1), (5, 3), "awake again");
    }

    #[test]
    fn a_hit_wakes_it() {
        let who = [
            ("BAGPIPES", (0, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        fight.now.sn += 1;
        fight.hit(1, 2, 1.0);
        assert!(!fight.of(2).freeze && fight.stays.is_empty());
        walks(&mut fight, 2, &[(4, 3)]);
        assert_eq!(sq(&fight, 2), (4, 3));
    }

    #[test]
    fn the_trunk_throws_one_and_falls_on_another() {
        let who = [
            ("BAGPIPES", (0, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (1, 2)),
            ("HARP", (2, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Dance(2, Dir(0)));
        assert_eq!(sq(&fight, 2), (4, 3), "four squares away");
        assert!(losses(&fight, 2)[0].1 > losses(&fight, 3)[0].1);
        assert_ne!(sq(&fight, 3), (2, 3), "it got out from under it");
        let shut = [(1, 3), (2, 3), (3, 3)].map(|(c, r)| fight.shut(q(&fight, c, r)));
        assert_eq!(shut, [true; 3], "a wall");
        walks(&mut fight, 2, &[(3, 3)]);
        assert_eq!(sq(&fight, 2), (4, 3));
        for me in [1, 3, 0, 2, 1, 3] {
            walks(&mut fight, me, &[]);
        }
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty(), "two rounds are over");
    }

    #[test]
    fn whoever_hits_the_bag_has_it_burst_in_its_face() {
        let who = [
            ("BAGPIPES", (3, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (4, 3)),
            ("HARP", (3, 5)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(losses(&fight, 2).len(), 1, "squeezed out");
        assert!(fight.dist(fight.at(0), fight.at(2)) > 1);
        assert_eq!((losses(&fight, 3).len(), fight.body(0).many()), (0, 9));
        fight.now.sn += 1;
        assert_eq!(fight.hit(2, 0, 1.0), 0);
        fight.hit(2, 0, 1.0);
        assert!(losses(&fight, 0).is_empty(), "the whole attack does no harm");
        let (own, other) = (losses(&fight, 2)[1].1, losses(&fight, 3)[0].1);
        assert!(own > other, "{own} {other}");
        assert_eq!(fight.body(0).many(), 1);
        fight.stays_end(2);
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn if_nobody_dares_it_rolls_after_them() {
        let mut fight = on_stage(&[("BAGPIPES", (0, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Low);
        walks(&mut fight, 1, &[(5, 3)]);
        assert!(losses(&fight, 1).is_empty());
        walks(&mut fight, 0, &[]);
        assert_eq!((sq(&fight, 0), losses(&fight, 1).len()), ((3, 3), 1));
        assert!(fight.stays.is_empty());
    }
}
