//! Tenor Sax, the goose: A goose with no manners: she takes things off the screen that are not hers and hits you with them.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "TENOR SAX",
    size: Size::Medium,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Finders keepers",
            "The number of the last hit, whoever made it, falls to the floor, white and solid. The goose picks it up and breaks it on an enemy up to 3 squares away. It costs exactly what the number says.",
        ),
        Move::new(
            "MY KIDS!",
            "Three goslings take an enemy up to 4 squares away for their mother and trot behind it. Now, and on her next two turns, the goose storms to it from anywhere, through everybody, and takes one gosling home.",
        ),
        Move::new(
            "DO NOT FEED",
            "Throws bread onto an enemy's head, up to 5 squares away. Geese storm in from all four edges, along its row and its column, trample every enemy on the way and heap up on the one with the bread.",
        ),
        Move::new(
            "MINE NOW",
            "Bites into the health bar of an enemy up to 2 squares away and walks backwards with it, up to 3 squares, while the enemy hangs on to the other end. It stretches like rubber. Then the goose lets go.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(in_reach, finders_keepers),
        Act::Foe(within_four, my_kids),
        Act::Foe(within_five, do_not_feed),
        Act::Own(ways_back, mine_now),
    ])
    // (she takes hold of the bar two beats early, and backs away with it)
    .lead(|slot, _| if slot == Slot::Low { 2.0 } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The number of the last hit, on the floor: what it took, and the square it lies on.
    Number { d: u16, at: u8 },
    /// The goslings of MY KIDS!: behind whom they trot, and how many are left.
    Kids { on: u8, left: u8 },
    /// The health bar that hangs crooked since MINE NOW.
    Crooked { on: u8 },
}

impl Lasts for Own {
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Kids { on, left } = *self else { return };
        if left > 0 && who == it.by && it.born != fight.now.sn && !fight.of(on.into()).away {
            fetches(fight, it, on.into(), left - 1);
        }
    }

    /// They are all home.
    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(self, Own::Kids { left: 0, .. }) && who == it.by {
            fight.end(it);
        }
    }

    /// The number of every hit falls to the floor, in the place of the one before.
    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, took: u16) {
        if matches!(self, Own::Number { .. }) && took > 0 {
            let at = fight.at(blow.foe);
            fight.becomes(it, Own::Number { d: took, at: at as u8 });
            fight.does(it, say("drops").at(at).n(f64::from(took)));
        }
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Number { .. } => None,
            Own::Kids { on, .. } | Own::Crooked { on } => Some(on.into()),
        }
    }

    fn outlives(&self) -> bool {
        matches!(self, Own::Crooked { .. })
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Number { d, at } = *self else { return None };
        let now = to(at.into()) as u8;
        (now != at).then_some(Own::Number { d, at: now }.into())
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match *self {
            Own::Kids { left, .. } => 0.3 * f64::from(left),
            _ => 0.0,
        }
    }
}

/// A move of hers starts: her goslings are told that she `plays`, so that the picture knows whether she stays a goose after she has
/// fetched one of them.
fn starts(fight: &mut Fight, me: usize) {
    let kids = fight
        .stays_of(me)
        .find(|(_, own)| matches!(own, All::TenorSax(Own::Kids { .. })));
    if let Some((it, _)) = kids {
        fight.does(it, say("plays"));
    }
}

// ---- Finders keepers

fn in_reach(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

/// The number that lies on the floor, whichever goose has put it there.
fn number_there(fight: &Fight) -> Option<It> {
    let all = (0..fight.field.heads).flat_map(|v| fight.stays_of(v));
    let mut numbers = all.filter(|(_, own)| matches!(own, All::TenorSax(Own::Number { .. })));
    numbers.next().map(|(it, _)| it)
}

/// Tells, a beat early, of the number she `takes` (n, and the square it lies on; none when she pulls it out of the enemy she
/// names), whether it `lay` there already, and of the `whack`. The number of that one lies there from then on: see
/// [`Own::Number`].
fn finders_keepers(fight: &mut Fight, me: usize, foe: usize) {
    starts(fight, me);
    let lies = number_there(fight);
    // (when nobody has hit anybody yet, it is what an average hit takes)
    let (d, at) = match fight.now.number {
        Some(n) => (f64::from(n.d), Some(usize::from(n.at))),
        None => ((fight.field.average * fight.field.strength[me]).round(), None),
    };
    fight.later(-1.0, |fight| {
        fight.tell(me, say("takes").on(foe).all(at).n(d));
        if let Some(it) = lies {
            fight.does(it, say("taken"));
            fight.tell(me, say("lay"));
        }
    });
    fight.tell(me, say("whack").on(foe).n(d));
    fight.hit_for(me, foe, d);
    if let (None, Some(n)) = (lies, fight.now.number) {
        let own = Own::Number { d: n.d, at: n.at };
        fight.comes_to_stay(me, own, Span::Open, say("number").at(n.at.into()).n(f64::from(n.d)));
    }
}

// ---- MY KIDS!

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// The enemies who stand between `me` and `foe`, or nearly.
fn in_her_way(fight: &Fight, me: usize, foe: usize) -> Heads {
    let at = |v: usize| {
        let q = fight.field.sq(fight.at(v));
        (f64::from(q.c), f64::from(q.r))
    };
    let (from, to) = (at(me), at(foe));
    let way = (to.0 - from.0, to.1 - from.1);
    let long = way.0 * way.0 + way.1 * way.1;
    fight.foes(me).only(|v| {
        let d = (at(v).0 - from.0, at(v).1 - from.1);
        let along = (d.0 * way.0 + d.1 * way.1) / long.max(1.0);
        let off = (d.0 * way.1 - d.1 * way.0).abs() / bf_core::dmath::hypot(way.0, way.1).max(1.0);
        v != foe && along > 0.0 && along < 1.0 && off < 0.6 && !fight.of(v).dug
    })
}

/// She storms at `foe` in a straight line, through everybody, until she stands next to it, in so many `beats`.
fn storms(fight: &mut Fight, me: usize, foe: usize, beats: f64) {
    if fight.apart(me, foe) > 1
        && let Some(q) = fight.beside(fight.at(foe), fight.at(me))
    {
        fight.send(me, q, Way::slides(beats));
    }
}

/// Tells of the `kids` four beats early, behind whom they go, and of the `storm` as she sets off: from which square, at whom, and
/// through whom. When that has put the enemy out, they all come `home`.
fn my_kids(fight: &mut Fight, me: usize, foe: usize) {
    starts(fight, me);
    let through = in_her_way(fight, me, foe);
    fight.later(-4.0, |fight| {
        fight.tell(me, say("kids").on(foe).at(usize::from(fight.now.start)))
    });
    fight.later(-0.3, |fight| {
        let from = fight.at(me);
        let whom = through.into_iter().fold(say("storm").at(from).on(foe), Say::on);
        fight.tell(me, whom);
        storms(fight, me, foe, 0.3);
    });
    fight.hit(me, foe, 0.9);
    for v in through {
        fight.hit(me, v, 0.3);
    }
    if fight.alive(foe) {
        fight.end_all(|by, own| by == me && matches!(own, All::TenorSax(Own::Kids { .. })));
        let kids = Own::Kids { on: foe as u8, left: 2 };
        fight.comes_to_stay(me, kids, Span::Open, say("kids").on(foe).n(2.0));
    } else {
        fight.tell(me, say("home"));
    }
}

/// Her next turn starts: she storms to `foe` once more before she does anything else, and `left` are left after that. Tells of the
/// `storm` as [`my_kids`] does.
fn fetches(fight: &mut Fight, it: It, foe: usize, left: u8) {
    let me = it.by;
    let through = in_her_way(fight, me, foe);
    let busy = fight
        .still_moves(me)
        .max(fight.still_moves(foe))
        .max(fight.still_hit(foe));
    fight.later(busy - 0.45, |fight| {
        let from = fight.at(me);
        let storm = say("storm").at(from).n(f64::from(left));
        let whom = |say: Say| through.into_iter().fold(say.on(foe), Say::on);
        fight.does(it, whom(storm));
        // (her next move has to know that she is out already)
        fight.tell(me, whom(storm));
        storms(fight, me, foe, 0.35);
    });
    fight.later(busy - 0.1, |fight| {
        fight.becomes(it, Own::Kids { on: foe as u8, left });
        for v in through {
            fight.bites(it, v, 0.3);
        }
        fight.bites(it, foe, 0.25);
    });
}

// ---- DO NOT FEED

fn within_five(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5)
}

/// Tells of the `bread` three beats early (from where, onto whom), and of the `geese`: on which square they meet, and whom they
/// trample on their way.
fn do_not_feed(fight: &mut Fight, me: usize, foe: usize) {
    starts(fight, me);
    let (from, on) = (fight.at(me), fight.at(foe));
    fight.later(-3.0, |fight| fight.tell(me, say("bread").on(foe).at(from).at(on)));
    let stage = &fight.field.stage;
    let at = fight.field.sq(on);
    let cross: Squares = (0..stage.n())
        .filter(|&q| {
            let q = fight.field.sq(q);
            q.c == at.c || q.r == at.r
        })
        .collect();
    let others = fight.foes_on(me, cross).only(|v| v != foe && !fight.of(v).dug);
    let geese = others.into_iter().fold(say("geese").at(on).on(foe), Say::on);
    fight.tell(me, geese);
    fight.hit(me, foe, 1.7);
    for v in others {
        fight.hit(me, v, 0.6);
    }
}

// ---- MINE NOW

/// How far a health bar can be stretched, in squares.
const LONGEST: u8 = 5;

/// The squares she walks over backwards towards `dir`, away from `foe`: three at most.
fn backs(fight: &Fight, me: usize, foe: usize, dir: Dir) -> Row {
    let mut path = Row::new();
    let mut at = fight.at(me);
    while path.len() < 3
        && let Some(q) = fight.step(at, dir)
        && fight.free(q)
        && fight.dist(q, fight.at(foe)) > fight.dist(at, fight.at(foe))
    {
        path.push(q);
        at = q;
    }
    path
}

/// Whose bar she takes, and where she walks with it: for everyone in reach the three ways that stretch it most.
fn ways_back(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 2) {
        let ends = Dir::ALL.into_iter().filter_map(|dir| backs(fight, me, foe, dir).last());
        let mut ends: Vec<At> = ends.collect();
        // (sideways the picture shows it best)
        let sideways = |q: At| {
            let (a, b) = (fight.field.sq(q), fight.field.sq(fight.at(foe)));
            i16::from((a.c - b.c).abs()) - i16::from((a.r - b.r).abs())
        };
        ends.sort_by_key(|&q| std::cmp::Reverse((fight.dist(q, fight.at(foe)), sideways(q))));
        ends.truncate(3);
        if ends.is_empty() {
            ends.push(fight.at(me));
        }
        aims.extend(ends.into_iter().map(|q| Aim::At(foe, q)));
    }
    aims
}

/// Tells of the `bite` two beats early (whose bar, and where she stands) and of the `snap`: how many squares long it was, and who
/// got it in the face besides. And see [`Own::Crooked`].
fn mine_now(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, end) = aim else { return };
    starts(fight, me);
    let from = fight.at(me);
    fight.later(-2.0, |fight| fight.tell(me, say("bite").on(foe).at(from)));
    let path = backs(fight, me, foe, fight.field.stage.dir_to(from, end));
    for (i, q) in path.into_iter().enumerate() {
        fight.later(-1.5 + 0.5 * i as f64, |fight| fight.send(me, q, Way::HOP));
        if fight.at(me) != q {
            // (something on the floor had other plans)
            break;
        }
    }
    if !fight.alive(me) {
        return;
    }
    let long = fight.apart(me, foe).min(LONGEST);
    let between = in_her_way(fight, me, foe);
    let snap = between
        .into_iter()
        .fold(say("snap").n(f64::from(long)).on(foe), Say::on);
    fight.tell(me, snap);
    fight.hit(me, foe, 0.45 * f64::from(long));
    for v in between {
        fight.hit(me, v, 0.5);
    }
    fight.later(0.6, |fight| fight.heal(me, 0.4, me));
    let hangs = |own: &All| matches!(own, All::TenorSax(Own::Crooked { on }) if usize::from(*on) == foe);
    let already = (0..fight.field.heads).any(|v| fight.stays_of(v).any(|(_, own)| hangs(&own)));
    if fight.alive(foe) && !already {
        fight.comes_to_stay(me, Own::Crooked { on: foe as u8 }, Span::Open, say("crooked").on(foe));
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn she_hits_with_the_number_of_the_last_hit() {
        let who = [
            ("TENOR SAX", (0, 0)),
            ("FLUTE", (6, 6)),
            ("TUBA", (2, 0)),
            ("HARP", (6, 5)),
        ];
        let mut fight = on_stage(&who);
        fight.now.number = None;
        fight.hit(1, 3, 1.6);
        let last = losses(&fight, 3)[0].1;
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!(losses(&fight, 2)[0].1, last, "exactly what the number says");
        // It lies there from now on, and every hit drops a new one.
        assert_eq!(fight.stays.len(), 1);
        fight.hit(1, 3, 0.4);
        let small = losses(&fight, 3)[1].1;
        let number = fight.stays_of(0).next().map(|(_, own)| own);
        let there = matches!(number, Some(All::TenorSax(Own::Number { d, at })) if d == small && usize::from(at) == fight.at(3));
        assert!(there, "{number:?}");
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!((losses(&fight, 2)[1].1, fight.stays.len()), (small, 1));
    }

    #[test]
    fn the_very_first_number_comes_out_of_the_enemy() {
        let mut fight = on_stage(&[("TENOR SAX", (0, 0)), ("TUBA", (3, 0))]);
        play(&mut fight, 0, Slot::Ability);
        let took = losses(&fight, 1);
        assert!(took.len() == 1 && took[0].1 > 0);
    }

    #[test]
    fn she_fetches_her_kids_on_her_next_two_turns() {
        let who = [
            ("TENOR SAX", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (4, 3)),
            ("HARP", (2, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!(
            (losses(&fight, 2).len(), losses(&fight, 3).len()),
            (1, 1),
            "right through the Harp"
        );
        assert_eq!(fight.apart(0, 2), 1);
        walks(&mut fight, 2, &[(5, 4), (6, 5)]);
        walks(&mut fight, 0, &[]);
        assert_eq!((losses(&fight, 2).len(), fight.stays.len()), (2, 1));
        assert_eq!(fight.apart(0, 2), 1);
        walks(&mut fight, 0, &[]);
        assert_eq!((losses(&fight, 2).len(), fight.stays.len()), (3, 0));
        walks(&mut fight, 0, &[]);
        assert_eq!(losses(&fight, 2).len(), 3, "they are all home");
    }

    #[test]
    fn geese_come_along_its_row_and_its_column() {
        let who = [
            ("TENOR SAX", (0, 0)),
            ("FLUTE", (3, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        let (bread, other) = (losses(&fight, 2)[0].1, losses(&fight, 3)[0].1);
        assert!(bread > 2 * other);
        assert!(losses(&fight, 1).is_empty(), "they know their friends");
    }

    #[test]
    fn a_long_bar_hurts_more_and_hangs_crooked() {
        let mut fight = on_stage(&[("TENOR SAX", (4, 3)), ("TUBA", (5, 3))]);
        let wide = q(&fight, 1, 3);
        fight.hurt(0, 60.0, None, Cause::Own);
        let hp = fight.hp(0);
        play_at(&mut fight, 0, Slot::Low, Aim::At(1, wide));
        let long = losses(&fight, 1)[0].1;
        assert_eq!((sq(&fight, 0), fight.stays.len()), ((1, 3), 1));
        assert!(fight.hp(0) > hp, "she caught a piece");
        let mut fight = on_stage(&[("TENOR SAX", (0, 0)), ("TUBA", (1, 1))]);
        play(&mut fight, 0, Slot::Low);
        assert!(
            long > 2 * losses(&fight, 1)[0].1,
            "in a corner there is no room for more"
        );
    }
}
