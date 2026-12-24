//! Flute, the snake charmer: You dance to its tune, there is always a snake in the way, and the smallest one is the worst.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "FLUTE",
    size: Size::Light,
    reach: 5,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Charm offensive",
            "An enemy up to 5 squares away has to dance along: every step the Flute walks, it takes too, at the same moment. On the big beat the tune stops, and it falls flat on its face.",
        ),
        Move::new(
            "FLUTTER TONGUE",
            "Puts a basket on a free square up to 3 squares away. The cobra in it guards the eight squares around for two rounds: every enemy who stands there or steps in is bitten, and its walk is over.",
        ),
        Move::new(
            "SNAKES AND LADDERS",
            "A giant snake flops across the stage, its head under an enemy up to 4 squares away, who slides down to its tail. For two rounds every enemy stepping on the head slides too; friends climb the ladder.",
        ),
        Move::new(
            "PICCOLO",
            "The tiniest snake wriggles up to 5 squares to an enemy and nips it: the worst poison there is. It hurts again on each of its turns, until it or a friend has reached the antidote, far across the stage.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(within_five, charm_offensive),
        Act::Square(for_the_basket, flutter_tongue),
        Act::Own(heads_and_tails, snakes_and_ladders),
        Act::Foe(within_five, piccolo),
    ])
    .along(Slot::Ability, dances_along),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The basket of FLUTTER TONGUE, with the cobra in it.
    Basket(Basket),
    /// The snake of SNAKES AND LADDERS with its ladder.
    Snake {
        /// The square its head lies on.
        head: u8,
        /// The one its tail ends on.
        tail: u8,
    },
    /// The poison of PICCOLO.
    Poison {
        /// In whom it is.
        on: u8,
        /// Where the antidote stands.
        bottle: Option<u8>,
        /// How often it still hurts.
        left: u8,
    },
}

impl Lasts for Own {
    fn stands(&self, _: &Fight, _: It) -> Squares {
        match self {
            Own::Basket(b) => Squares::just(b.at.into()),
            _ => Squares::NONE,
        }
    }

    fn way(&self, _: &Fight, _: It) -> Option<(At, At)> {
        match *self {
            Own::Snake { head, tail } => Some((tail.into(), head.into())),
            _ => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let to = |q: u8| to(q.into()) as u8;
        let (is, own) = match *self {
            Own::Basket(b) => (to(b.at) != b.at, Own::Basket(Basket { at: to(b.at), ..b })),
            Own::Snake { head, tail } => {
                let (h, t) = (to(head), to(tail));
                ((h, t) != (head, tail), Own::Snake { head: h, tail: t })
            }
            Own::Poison { on, bottle, left } => {
                let new = bottle.map(to);
                (new != bottle, Own::Poison { on, bottle: new, left })
            }
        };
        is.then_some(own.into())
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Poison { on, .. } => Some(on.into()),
            _ => None,
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Poison { on, bottle, left } if usize::from(on) == who => {
                fight.does(it, say("hurts").on(who));
                fight.bites(it, who, 0.5);
                fight.becomes(
                    it,
                    Own::Poison {
                        on,
                        bottle,
                        left: left - 1,
                    },
                );
                if left == 1 {
                    fight.end(it);
                }
            }
            _ => {}
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        let foe = fight.against(it.by, who);
        match *self {
            Own::Basket(b) if foe && fight.dist(b.at.into(), to) == 1 && !b.had(fight, who) => {
                b.lunges(fight, it, who);
                fight.halt(who);
                fight.bites(it, who, 0.5);
            }
            Own::Snake { head, tail } if foe && to == usize::from(head) => {
                fight.does(it, say("slides").on(who).at(to).at(tail.into()));
                fight.halt(who);
                fight.bites(it, who, 0.5);
                fight.send(who, tail.into(), DOWN);
            }
            Own::Poison { on, bottle, .. } if Some(to as u8) == bottle && !fight.against(on.into(), who) => {
                fight.does(it, say("drinks").on(who).at(to));
                fight.end(it);
            }
            _ => {}
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        if !fight.against(it.by, who) {
            return;
        }
        let bite = 0.5 * fight.field.average * fight.field.strength[it.by];
        let squares = match *self {
            Own::Basket(b) if !b.had(fight, who) => fight.round_about(b.at.into(), 1),
            Own::Snake { head, .. } => Squares::just(head.into()),
            _ => Squares::NONE,
        };
        for q in squares {
            floor.cost[q] += bite;
            floor.stops.add(q);
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Basket(b) => 0.25 + 0.15 * fight.near_to(it.by, b.at.into(), 2).len() as f64,
            Own::Snake { head, .. } => 0.15 + 0.1 * fight.near_to(it.by, head.into(), 2).len() as f64,
            Own::Poison { on, bottle, left } => {
                let far = bottle.map_or(6, |q| fight.far(q.into(), on.into()));
                0.4 * f64::from(left) + 0.03 * f64::from(far)
            }
        }
    }
}

fn within_five(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5)
}

// ---- Charm offensive

/// The one it charms takes the same step, if it can. Tells of its `hop`; n is 1 when it only hops where it is.
fn dances_along(fight: &mut Fight, me: usize, aim: Aim, from: At, to: At) {
    let Aim::Foe(foe) = aim else { return };
    let next = fight.ahead(foe, fight.field.stage.dir_to(from, to));
    let next = next.filter(|&q| !fight.of(foe).dug && !fight.shut_to(q, foe) && fight.who(q).is_none());
    let stays = next.is_none();
    fight.tell(me, say("hop").on(foe).n(f64::from(u8::from(stays))));
    if let Some(q) = next {
        fight.send(foe, q, Way::HOP);
    }
}

/// Tells of the `end` of the tune, and for whom.
fn charm_offensive(fight: &mut Fight, me: usize, foe: usize) {
    fight.tell(me, say("end").on(foe));
    fight.hit(me, foe, 1.0);
}

// ---- FLUTTER TONGUE

/// A basket with a cobra in it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Basket {
    /// Where it stands.
    at: u8,
    /// Whom she has bitten in turn `sn`, a bit each.
    bitten: u8,
    sn: u16,
}

impl Basket {
    /// Whether she has bitten `who` in this turn already.
    fn had(&self, fight: &Fight, who: usize) -> bool {
        self.sn == fight.now.sn && self.bitten >> who & 1 == 1
    }

    /// She lunges at `who`, once a turn. Tells of her `bite`. As she is then.
    fn lunges(mut self, fight: &mut Fight, it: It, who: usize) -> Basket {
        if self.sn != fight.now.sn {
            (self.sn, self.bitten) = (fight.now.sn, 0);
        }
        self.bitten |= 1 << who;
        fight.becomes(it, Own::Basket(self));
        fight.does(it, say("bite").on(who).at(fight.at(who)));
        self
    }
}

/// The free squares up to 3 away, next to an enemy if there are any: else the one nearest to one.
fn for_the_basket(fight: &Fight, me: usize) -> Vec<At> {
    let free = fight.spots(fight.at(me), 3);
    let beside = |r: u8| free.filter(move |&q| !fight.near_to(me, q, r).is_empty());
    let next_to: Vec<At> = beside(1).collect();
    if !next_to.is_empty() {
        return next_to;
    }
    let nearest = fight.nearest(me).map(|v| fight.at(v));
    let nearest = nearest.and_then(|to| best_of(free, |q| -fight.straight(q, to)));
    nearest.into_iter().collect()
}

/// It lands on the big beat, and she bites whoever stands next to it.
fn flutter_tongue(fight: &mut Fight, me: usize, q: At) {
    let mut b = Basket {
        at: q as u8,
        bitten: 0,
        sn: 0,
    };
    let there = fight.near_to(me, q, 1);
    let it = fight.comes_to_stay(me, Own::Basket(b), Span::Rounds(2), say("basket").at(q));
    for foe in there {
        b = b.lunges(fight, it, foe);
        fight.hit(me, foe, 0.6);
    }
}

// ---- SNAKES AND LADDERS

/// How somebody gets down the snake.
const DOWN: Way = Way::slides(1.0);

/// Its head goes under an enemy up to 4 squares away, and its tail as far from there as it reaches, in the directions with
/// the most room.
fn heads_and_tails(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 4).only(|v| !fight.of(v).dug) {
        let head = fight.at(foe);
        let tail = |dir| {
            let row = fight.row(head, dir, Line::flies(5));
            row.reversed().into_iter().find(|&q| fight.free(q))
        };
        let tails: Vec<At> = Dir::ALL.into_iter().filter_map(tail).collect();
        let far = |q: At| fight.dist(head, q);
        let most = tails.iter().map(|&q| far(q)).max().unwrap_or(0);
        aims.extend(
            tails
                .into_iter()
                .filter(|&q| far(q) + 1 >= most)
                .map(|q| Aim::At(foe, q)),
        );
    }
    aims
}

/// It flops down on the big beat, and whoever is on its head `slides` (from where, to where).
fn snakes_and_ladders(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, tail) = aim else { return };
    let head = fight.at(foe);
    let own = Own::Snake {
        head: head as u8,
        tail: tail as u8,
    };
    let it = fight.comes_to_stay(me, own, Span::Rounds(2), say("snake").at(head).at(tail).on(foe));
    fight.does(it, say("slides").on(foe).at(head).at(tail));
    fight.hit(me, foe, 1.3);
    fight.send(foe, tail, DOWN);
}

// ---- PICCOLO

/// Tells of the little `snake` (from where, to whom). The poison comes with the square of the bottle.
fn piccolo(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("snake").at(from).at(on).on(foe));
    fight.hit(me, foe, 1.5);
    if !fight.alive(foe) {
        return;
    }
    let bottle = best_of(fight.spots(on, FAR), |q| {
        f64::from(fight.dist(q, on)) + 0.1 * fight.straight(q, on)
    });
    let own = Own::Poison {
        on: foe as u8,
        bottle: bottle.map(|q| q as u8),
        left: 2,
    };
    fight.comes_to_stay(me, own, Span::Open, say("poison").on(foe).all(bottle));
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn you_dance_every_step_it_takes() {
        let mut fight = on_stage(&[("FLUTE", (0, 3)), ("TUBA", (5, 3))]);
        let path = [(1, 3), (2, 3)].map(|(c, r)| q(&fight, c, r));
        fight.walk(0, path.into_iter().collect(), 0.0, Some((dances_along, Aim::Foe(1))));
        assert_eq!(sq(&fight, 1), (6, 3), "one step, and then it is at the edge");
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        assert_eq!(losses(&fight, 1).len(), 1);
    }

    #[test]
    fn the_cobra_guards_the_squares_round_its_basket() {
        let mut fight = on_stage(&[("FLUTE", (0, 3)), ("TUBA", (4, 3))]);
        let basket = q(&fight, 3, 3);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Square(basket));
        assert_eq!(losses(&fight, 1).len(), 1, "it stood there already");
        // Standing still is safe, and so is walking away; but the first step along the basket ends a walk.
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 1);
        walks(&mut fight, 1, &[(4, 4), (5, 4)]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (2, (4, 4)));
        walks(&mut fight, 1, &[(5, 4)]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (2, (5, 4)));
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty(), "two rounds are over");
    }

    #[test]
    fn enemies_slide_down_the_snake_and_friends_climb_up() {
        let who = [("FLUTE", (0, 3)), ("OBOE", (0, 6)), ("TUBA", (3, 3)), ("HARP", (3, 0))];
        let mut fight = on_stage(&who);
        let tail = q(&fight, 3, 6);
        play_at(&mut fight, 0, Slot::Lv3, Aim::At(2, tail));
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((3, 6), 1));
        fight.put(2, q(&fight, 6, 6), How::Push);
        walks(&mut fight, 3, &[(3, 1), (3, 2), (3, 3)]);
        assert_eq!((sq(&fight, 3), losses(&fight, 3).len()), ((3, 6), 1));
        fight.put(3, q(&fight, 6, 0), How::Push);
        fight.put(1, tail, How::Push);
        let up = fight.walks(1, 1, Walk::USUAL).path(q(&fight, 3, 3));
        assert_eq!(up.len(), 1, "one step up the ladder");
    }

    #[test]
    fn the_poison_goes_on_until_somebody_drinks() {
        let who = [("FLUTE", (0, 0)), ("OBOE", (0, 6)), ("TUBA", (1, 1)), ("HARP", (6, 5))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        walks(&mut fight, 2, &[]);
        assert_eq!(losses(&fight, 2).len(), 2);
        walks(&mut fight, 3, &[(6, 6)]);
        assert!(fight.stays.is_empty(), "its friend has reached the bottle");
        walks(&mut fight, 2, &[]);
        assert_eq!(losses(&fight, 2).len(), 2);
    }
}
