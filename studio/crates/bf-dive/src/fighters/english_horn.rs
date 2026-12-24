//! English Horn, the swan: A white swan on black water at midnight, slow, sad, elegant, and quietly making fools of everybody.

use super::prelude::*;
use crate::stage::{Mirror, Sq};

pub(crate) const KIT: Kit = Kit {
    key: "ENGLISH HORN",
    size: Size::Light,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Still water",
            "In the black water its reflection is a swan, always on the exact opposite side of the stage: when it steps left, the swan steps right. On the big beat the swan strikes an enemy within 2 squares of it.",
        ),
        Move::new(
            "SWAN BOAT",
            "Scoops up an enemy up to 4 squares away in a swan pedal boat. Alone in it you only go in circles: on its next turn it pedals round four squares, back to where it was, and rams its friends.",
        ),
        Move::new(
            "MIND THE GAP",
            "Splits the stage open along any enemy’s row. It holds on to both sides, stretched across the black river like a bridge, and whoever crosses walks over it. On its next turn it lets go: splash, and the swan bites.",
        ),
        Move::new(
            "NEITHER ENGLISH NOR A HORN",
            "Two stand-ins rise beside it: one is very English, one is a real horn. Both hit the nearest enemy at once. For two rounds, the next two hits meant for the English Horn land on them instead.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(near_the_swan, still_water),
        Act::Foe(within_four, swan_boat),
        Act::Foe(whose_row_can_open, mind_the_gap),
        Act::All(somebody_is_there, neither_english_nor_a_horn),
    ])
    // (it is across before the stage opens)
    .lead(|slot, _| if matches!(slot, Slot::Lv3) { 1.0 } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The boat of SWAN BOAT.
    Boat {
        /// Who sits in it.
        on: u8,
    },
    /// The river of MIND THE GAP.
    River {
        /// Who is the bridge.
        on: u8,
        /// On which square.
        at: u8,
        /// Where there is water.
        water: Squares,
    },
    /// The stand-ins of NEITHER ENGLISH NOR A HORN, as far as they are still there.
    Two {
        /// The one in the teacup, on its left.
        tea: bool,
        /// The real horn, on its right.
        horn: bool,
    },
}

/// What the boat does to every friend it rams.
const RAMS: f64 = 0.4;
/// What a bridge gets from everybody who walks over it.
const BOING: f64 = 0.3;
/// What the splash and the swan do to it when it lets go.
const SNAP: f64 = 0.5;

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Boat { on } | Own::River { on, .. } => Some(on.into()),
            Own::Two { .. } => None,
        }
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        if self.on() == Some(who) {
            Takes::Walk
        } else {
            Takes::Nothing
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Boat { .. } => goes_round(fight, it, who),
            Own::River { at, .. } => lets_go(fight, it, who, at.into()),
            Own::Two { .. } => {}
        }
    }

    /// (The gap has closed long before that, but for a bridge that misses its turn.)
    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if self.on() == Some(who) {
            fight.end(it);
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::River { water, .. } => water,
            _ => Squares::NONE,
        }
    }

    fn walked_over(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::River { at, .. } => Squares::just(at.into()),
            _ => Squares::NONE,
        }
    }

    /// Whoever crosses goes `boing` on the bridge. When that one is taken off its square, there is none, and the gap closes.
    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, how: How) {
        let Own::River { on, at, .. } = *self else { return };
        if usize::from(on) == who {
            if to != usize::from(at) {
                fight.end(it);
            }
        } else if to == usize::from(at) && how == How::Step && fight.who(to) == Some(on.into()) {
            fight.does(it, say("boing").at(to).on(who));
            fight.bites(it, on.into(), BOING);
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        if let Own::River { at, .. } = *self {
            let hurts = BOING * fight.field.average * fight.field.strength[it.by];
            floor.cost[usize::from(at)] += if fight.against(it.by, who) { hurts } else { -hurts };
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::River { on, at, water } = *self else {
            return None;
        };
        let (new, wet) = (to(at.into()) as u8, water.map(to).collect::<Squares>());
        let same = new == at && water.into_iter().all(|q| to(q) == q);
        (!same).then(|| {
            Own::River {
                on,
                at: new,
                water: wet,
            }
            .into()
        })
    }

    /// A stand-in gets the hit that was meant for it: the one on the side it comes from, if it is still there. That one is
    /// `caught`: 0 the one in the teacup, 1 the horn.
    fn blow(&self, fight: &mut Fight, it: It, blow: &mut Blow) {
        let Own::Two { tea, horn } = *self else { return };
        if blow.foe != it.by {
            return;
        }
        let column = |v: usize| fight.field.sq(fight.at(v)).c;
        let cup = tea && (!horn || column(blow.me) <= column(it.by));
        blow.d = 0.0;
        fight.does(it, say("caught").on(blow.me).n(if cup { 0.0 } else { 1.0 }));
        let (tea, horn) = if cup { (false, horn) } else { (tea, false) };
        if tea || horn {
            fight.becomes(it, Own::Two { tea, horn });
        } else {
            fight.end(it);
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match *self {
            // (a walk that is gone, and now and then a friend)
            Own::Boat { .. } => 0.45,
            Own::River { .. } => SNAP + 0.4,
            Own::Two { tea, horn } => 0.7 * f64::from(u8::from(tea) + u8::from(horn)),
        }
    }
}

// ---- Still water

/// Where its swan is: on the exact opposite side of the stage, floor or not.
fn opposite(fight: &Fight, me: usize) -> Sq {
    let map = &fight.field.stage.map;
    Mirror::Turned.of(fight.field.sq(fight.at(me)), map.w(), map.h())
}

/// The enemies within two squares of its swan. (Right in the middle of the stage there is no other side.)
fn near_the_swan(fight: &Fight, me: usize) -> Heads {
    let swan = opposite(fight, me);
    if swan == fight.field.sq(fight.at(me)) {
        return Heads::new();
    }
    let near = |q: At| {
        let s = fight.field.sq(q);
        (s.c - swan.c).abs().max((s.r - swan.r).abs()) <= 2
    };
    fight.foes(me).only(|v| fight.body(v).into_iter().any(near))
}

/// Tells of the `swan`, and whom it strikes.
fn still_water(fight: &mut Fight, me: usize, foe: usize) {
    fight.tell(me, say("swan").at(fight.at(foe)).on(foe));
    fight.hit(me, foe, 1.0);
}

// ---- SWAN BOAT

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// The `boat` comes for somebody and stays.
fn swan_boat(fight: &mut Fight, me: usize, foe: usize) {
    let on = foe as u8;
    fight.end_all(|by, own| by == me && matches!(own, All::EnglishHorn(Own::Boat { on: v }) if *v == on));
    fight.hit(me, foe, 1.1);
    fight.comes_to_stay(me, Own::Boat { on }, Span::Open, say("boat").on(foe).at(fight.at(foe)));
}

/// The three squares that the boat of `on` goes round by before it is home again: those with the most of its friends on them,
/// and nobody else who stands in the way.
fn round_trip(fight: &Fight, it: It, on: usize) -> Option<[At; 3]> {
    let home = fight.at(on);
    let trip = |dir: Dir, side: i8| {
        let open = |q: At, dir: Dir| fight.step(q, dir).filter(|&t| !fight.shut_to(t, on));
        let first = open(home, dir)?;
        let second = open(first, dir.turned(side))?;
        let third = open(second, dir.turned(4))?;
        (open(third, dir.turned(4 + side)) == Some(home)).then_some([first, second, third])
    };
    let clear = |trip: &[At; 3]| {
        let friend = |v: usize| v == on || fight.against(it.by, v) && !fight.of(v).dug;
        trip.iter().all(|&q| fight.who(q).is_none_or(friend))
    };
    // (one on the first corner is rammed before there is any speed)
    let rams = |trip: [At; 3]| {
        let friend = |q: At| f64::from(u8::from(fight.who(q).is_some_and(|v| v != on)));
        0.6 * friend(trip[0]) + friend(trip[1]) + friend(trip[2])
    };
    // (of two as good the one nearer to the middle of the stage)
    let map = &fight.field.stage.map;
    let off = |q: At| {
        let s = fight.field.sq(q);
        (2 * s.c + 1 - map.w() as i8).abs() + (2 * s.r + 1 - map.h() as i8).abs()
    };
    let straight = Dir::ALL.into_iter().filter(|dir| !dir.slant());
    let trips = straight.flat_map(|dir| [trip(dir, 2), trip(dir, -2)]).flatten();
    best_of(trips.filter(clear), |trip| rams(trip) - 0.01 * f64::from(off(trip[1])))
}

/// How long before it reaches a corner the boat has its beak in whoever stands there.
const BUMP: f64 = 0.4;

/// `on` pedals round four squares, one corner on every beat, and is back home on the big one. Tells of the squares it `pedals`
/// round by, from home to home, and of every friend it `rams`: whom, and where. Where there is no way round, it `spins`.
fn goes_round(fight: &mut Fight, it: It, on: usize) {
    let home = fight.at(on);
    let Some(trip) = round_trip(fight, it, on) else {
        return fight.does(it, say("spins").at(home).on(on));
    };
    fight.does(it, say("pedals").at(home).all(trip).at(home).on(on));
    let round: Squares = trip.into_iter().chain([home]).collect();
    for (i, q) in trip.into_iter().enumerate() {
        let there = i as f64;
        fight.later((there - BUMP).max(0.0), |fight| {
            if let Some(v) = fight.who(q).filter(|&v| v != on && fight.alive(on)) {
                fight.does(it, say("rams").at(q).on(v));
                fight.bites(it, v, RAMS);
                let aside = best_of(fight.spots(q, 3).without(round), |t| -fight.straight(t, q));
                if let Some(aside) = aside.filter(|_| fight.alive(v)) {
                    fight.send(v, aside, Way::flies(0.6, 0.5));
                }
            }
        });
        fight.later(there, |fight| {
            if fight.who(q).is_none() {
                fight.send(on, q, Way::slides(0.8).landing());
            }
        });
    }
    fight.later(2.0, |fight| fight.send(on, home, Way::slides(1.0)));
}

// ---- MIND THE GAP

/// Everybody it can tear a row open under: not in its own one, and not where it is open already.
fn whose_row_can_open(fight: &Fight, me: usize) -> Heads {
    let row = |q: At| fight.field.sq(q).r;
    let open = |r: i8| {
        let its = |own: &All| matches!(own, All::EnglishHorn(Own::River { at, .. }) if row(usize::from(*at)) == r);
        fight.stays.iter().any(|s| its(&s.own))
    };
    fight.foes(me).only(|v| {
        let r = row(fight.at(v));
        r != row(fight.at(me)) && !open(r)
    })
}

/// Tells how the stage `splits`: the squares of the row, and who is the bridge; and of everybody who `falls` in: who, where, and
/// where the water throws it out again. A friend hops out of the row in time. The `river` stays.
fn mind_the_gap(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::EnglishHorn(Own::River { .. })));
    let (at, sq) = (fight.at(foe), |fight: &Fight, q: At| fight.field.sq(q));
    let row: Squares = (0..fight.field.stage.n())
        .filter(|&q| sq(fight, q).r == sq(fight, at).r)
        .collect();
    fight.tell(me, say("splits").all(row).on(foe));
    for v in fight
        .there()
        .only(|v| v != foe && row.has(fight.at(v)) && !fight.of(v).dug)
    {
        let from = fight.at(v);
        let bank = best_of(fight.spots(from, FAR).without(row), |q| -fight.straight(q, from));
        let Some(bank) = bank else { continue };
        if fight.against(me, v) {
            fight.tell(me, say("falls").at(from).at(bank).on(v));
            fight.send(v, bank, Way::flies(0.9, 1.0));
            fight.hit(me, v, 0.6);
        } else {
            fight.later(-1.25, |fight| fight.send(v, bank, Way::flies(0.5, 0.5).landing()));
        }
    }
    fight.hit(me, foe, 1.0);
    // (whoever stands too firmly keeps the floor under it)
    let water = row.filter(|&q| fight.who(q).is_none()).collect();
    let (on, bridge) = (foe as u8, at as u8);
    let river = Own::River { on, at: bridge, water };
    fight.comes_to_stay(me, river, Span::Open, say("river").at(at).all(water).on(foe));
}

/// It `lets go` of both sides and falls in, the swan `snaps` a beat later, and the gap closes on beat 3, with that one on top.
fn lets_go(fight: &mut Fight, it: It, who: usize, at: At) {
    fight.does(it, say("lets go").at(at).on(who));
    fight.later(1.0, |fight| {
        fight.does(it, say("snaps").at(at).on(who));
        fight.bites(it, who, SNAP);
    });
    fight.later(2.0, |fight| fight.end(it));
}

// ---- NEITHER ENGLISH NOR A HORN

fn somebody_is_there(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

/// The `two` rise and stay. The one in the cup throws its `tea`, and right after it comes the `blast` of the horn: whom at.
fn neither_english_nor_a_horn(fight: &mut Fight, me: usize) {
    fight.comes_to_stay(me, Own::Two { tea: true, horn: true }, Span::Rounds(2), say("two"));
    for (i, name) in ["tea", "blast"].into_iter().enumerate() {
        fight.later(0.25 * i as f64, |fight| {
            if let Some(foe) = fight.nearest(me).filter(|_| fight.alive(me)) {
                fight.tell(me, say(name).at(fight.at(foe)).on(foe));
                fight.hit(me, foe, 0.7);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    fn told(fight: &Fight, what: &str) -> usize {
        let named = |e: &&crate::record::Event| matches!(&e.what, What::Does { name, .. } if name == what);
        log(fight).iter().filter(named).count()
    }

    #[test]
    fn its_swan_is_on_the_exact_opposite_side_of_the_stage() {
        // (the stage is 7 by 7)
        let mut fight = on_stage(&[("ENGLISH HORN", (0, 1)), ("TUBA", (4, 3))]);
        assert_eq!(opposite(&fight, 0), Sq::new(6, 5));
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        assert_eq!(losses(&fight, 1).len(), 1);
        let near = |at| near_the_swan(&on_stage(&[("ENGLISH HORN", at), ("TUBA", (4, 3))]), 0).len();
        assert_eq!(
            (near((5, 5)), near((5, 3)), near((3, 3))),
            (0, 0, 0),
            "too far away, and no other side"
        );
        assert_eq!(near((3, 4)), 1, "right behind it, over there");
    }

    #[test]
    fn who_sits_in_a_swan_boat_goes_round_in_circles_and_rams_its_friends() {
        let who = [
            ("ENGLISH HORN", (0, 0)),
            ("OBOE", (6, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (4, 4)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        walks(&mut fight, 1, &[]);
        // The Tuba wants to walk away, but its boat does something else, and it can still hit from where it was.
        let play = turn(&mut fight, 2, &[(2, 3)], None);
        assert_eq!((play, sq(&fight, 2)), (Play::Walk, (3, 3)));
        assert_eq!(
            (losses(&fight, 2).len(), losses(&fight, 3).len(), told(&fight, "rams")),
            (1, 1, 1)
        );
        assert_ne!(sq(&fight, 3), (4, 4), "it had to make room");
        assert!(fight.stays.is_empty(), "the boat sinks");
        walks(&mut fight, 2, &[(2, 3)]);
        assert_eq!(sq(&fight, 2), (2, 3));
    }

    #[test]
    fn whoever_crosses_the_gap_walks_over_who_is_stretched_across_it() {
        let who = [
            ("ENGLISH HORN", (3, 0)),
            ("OBOE", (2, 2)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert_eq!(
            (losses(&fight, 2).len(), losses(&fight, 3).len()),
            (1, 1),
            "the Harp falls in"
        );
        assert_ne!(sq(&fight, 3).1, 3, "and climbs out on one side");
        // The only way across is over the Tuba.
        walks(&mut fight, 1, &[(2, 3)]);
        assert_eq!(sq(&fight, 1), (2, 2), "water");
        walks(&mut fight, 1, &[(3, 3)]);
        assert_eq!(sq(&fight, 1), (2, 2), "nobody stops on it");
        walks(&mut fight, 1, &[(3, 3), (3, 4)]);
        assert_eq!((sq(&fight, 1), losses(&fight, 2).len()), ((3, 4), 2), "boing");
        let ways = fight.walks(1, 2, Walk::USUAL).ends;
        assert!(ways.has(q(&fight, 3, 2)) && !ways.has(q(&fight, 2, 3)));
        // Then it lets go, and the gap closes.
        assert_eq!(turn(&mut fight, 2, &[(4, 3)], None), Play::Walk);
        assert_eq!((losses(&fight, 2).len(), sq(&fight, 2)), (3, (3, 3)));
        assert!(fight.stays.is_empty() && fight.stood.shut.none());
    }

    #[test]
    fn without_its_bridge_the_gap_closes() {
        let mut fight = on_stage(&[("ENGLISH HORN", (3, 0)), ("TUBA", (3, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        let next = q(&fight, 3, 4);
        fight.send(1, next, Way::AT_ONCE);
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn its_stand_ins_hit_with_it_and_take_two_hits_for_it() {
        let mut fight = on_stage(&[("ENGLISH HORN", (3, 3)), ("TUBA", (5, 3))]);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(losses(&fight, 1).len(), 2, "hot tea, and a blast");
        fight.now.sn += 1;
        for share in [0.5, 1.0, 0.7] {
            fight.hit(1, 0, share);
        }
        assert_eq!(
            (losses(&fight, 0).len(), told(&fight, "caught")),
            (1, 2),
            "only the third one gets there"
        );
        assert!(fight.stays.is_empty());
    }
}
