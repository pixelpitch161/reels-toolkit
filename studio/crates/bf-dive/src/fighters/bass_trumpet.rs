//! Bass Trumpet, the Valkyrie: A whole heavy opera in one ball: its hammer always lies somewhere, and you are always standing in its way home.

use super::prelude::*;
use crate::tape::CARD;

pub(crate) const KIT: Kit = Kit {
    key: "BASS TRUMPET",
    size: Size::Medium,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Hammer",
            "One turn it throws its hammer at a fighter up to 4 squares away, and the hammer stays lying there. The next turn it walks where it likes and calls it home: every enemy in between is hit.",
        ),
        Move::new(
            "VALKYRIE RIDE",
            "Winged horses land, one for it and one for each friend. For one round its side rides instead of walking: up to 6 squares, over gaps and heads, and every enemy they ride over is trampled. It goes first.",
        ),
        Move::new(
            "B FLAT",
            "Hammers an enemy next to it flat as a plate, three blows on its anvil, and wears it as a shield. For one round every hit meant for the Bass Trumpet lands on that enemy; then it pops off.",
        ),
        Move::new(
            "NOT OVER YET",
            "Puts on the opera helmet and rams its spear into the floor. Until it has sung, nothing can knock it out: its health stops at 1. Next turn it sings: one giant note on the enemy with the least health.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Own(for_the_hammer, hammer),
        Act::Foe(on_its_way, valkyrie_ride),
        Act::Foe(next_to_it, b_flat),
        Act::All(always, not_over_yet),
    ])
    .walk(Slot::Lv2, Walk::STILL)
    // (the first of three blows comes two beats before the big one)
    .lead(|slot, _| if slot == Slot::Lv3 { 2.3 } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// Its hammer, until it calls it home.
    Hammer {
        /// Where it lies.
        at: u8,
    },
    /// A winged horse of VALKYRIE RIDE, for one ride.
    Horse {
        /// Who sits on it.
        on: u8,
    },
    /// An enemy that hangs on its arm, flat as a plate.
    Shield {
        /// Who.
        on: u8,
        /// Whether that one has missed its turn already.
        missed: bool,
    },
    /// The helmet and the spear of NOT OVER YET, until it has sung.
    Helmet {
        /// Where the spear is in the floor.
        at: u8,
    },
}

impl Lasts for Own {
    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Hammer { at } => Squares::just(at.into()),
            _ => Squares::NONE,
        }
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Horse { on } | Own::Shield { on, .. } => Some(on.into()),
            _ => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let (at, new) = match *self {
            Own::Hammer { at } => (
                at,
                Own::Hammer {
                    at: to(at.into()) as u8,
                },
            ),
            Own::Helmet { at } => (
                at,
                Own::Helmet {
                    at: to(at.into()) as u8,
                },
            ),
            _ => return None,
        };
        (to(at.into()) != usize::from(at)).then_some(new.into())
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        // (worn until its turn has gone by)
        if matches!(self, Own::Shield { missed: true, .. }) && who == it.by {
            comes_off(fight, it, *self);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Horse { on } if usize::from(on) == who && it.born != fight.now.sn => fight.end(it),
            Own::Shield { on, .. } if usize::from(on) == who => {
                fight.becomes(it, Own::Shield { on, missed: true });
                // (nobody else is there to hit it)
                if fight.foes(it.by).is_empty() {
                    comes_off(fight, it, *self);
                }
            }
            // (somebody who only plays this back can't sing)
            Own::Helmet { .. } if who == it.by && it.born != fight.now.sn && fight.field.kit[who].key != KIT.key => {
                fight.end(it);
            }
            _ => {}
        }
    }

    fn limits(&self, _: &Fight, it: It, who: usize, limits: &mut Limits) {
        match *self {
            Own::Horse { on } if usize::from(on) == who && who != it.by => {
                (limits.through, limits.over) = (true, true);
                if limits.steps > 0 {
                    limits.steps = RIDES;
                }
            }
            // (it stands there and sings, whatever else it could do)
            Own::Helmet { .. } if who == it.by => (limits.steps, limits.specials) = (0, false),
            _ => {}
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, how: How) {
        if let Own::Horse { on } = *self
            && usize::from(on) == who
            && how == How::Step
            && let Some(foe) = fight.who(to).filter(|&v| fight.against(who, v))
        {
            fight.does(it, say("tramples").on(foe).at(to));
            fight.bites(it, foe, TRAMPLES);
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        // (of two ways as long it takes the one over their heads)
        if self.on() == Some(who) && matches!(self, Own::Horse { .. }) {
            for foe in fight.foes(who) {
                floor.cost[fight.at(foe)] -= TRAMPLES * fight.field.average * fight.field.strength[it.by];
            }
        }
    }

    fn blow(&self, fight: &mut Fight, it: It, blow: &mut Blow) {
        // (a brain doesn't think of it, or nobody would ever hit the shield)
        if let Own::Shield { on, .. } = *self
            && blow.foe == it.by
            && fight.against(it.by, blow.me)
            && fight.is_real()
        {
            let d = std::mem::take(&mut blow.d);
            // (what comes long after a move may meet a shield that is off by then; a missed turn takes no time at all)
            let after = fight.tape.as_ref().map_or(0.0, |t| t.beat() - CARD - fight.now.hit);
            let last = if after < -1.0 { -3.0 } else { 0.9 };
            let dong = say("dong").on(blow.me).n(d);
            fight.later((last - after).min(0.0), |fight| fight.does(it, dong));
            fight.hurt(on.into(), d, Some(blow.me), Cause::Own);
        }
    }

    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, took: u16) {
        if matches!(self, Own::Helmet { .. }) && blow.foe == it.by {
            fight.does(it, say("shaken").on(blow.me).n(f64::from(took)));
        }
    }

    fn saves(&self, _: &mut Fight, it: It, who: usize) -> Option<u16> {
        (matches!(self, Own::Helmet { .. }) && who == it.by).then_some(1)
    }

    fn ends(&self, fight: &mut Fight, it: It) {
        if let Own::Shield { on, .. } = *self {
            // (in front of it, as near to there as there is room)
            let q = fight.at(it.by);
            let q = fight.beside_towards(q, Dir(2)).unwrap_or(q);
            fight.back(on.into(), q, POPS);
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        let foes = fight.foes(it.by);
        match *self {
            Own::Hammer { at } => 0.1 + 0.15 * fight.near_to(it.by, at.into(), 3).len() as f64,
            Own::Horse { on } => {
                let rides = usize::from(on) != it.by;
                if rides { 0.3 } else { 0.0 }
            }
            Own::Shield { missed, .. } => {
                let turn = if missed { 0.0 } else { 0.85 };
                turn + 0.3 * foes.len().min(2) as f64
            }
            Own::Helmet { .. } => 1.6,
        }
    }
}

/// What it has on the stage.
fn has(fight: &Fight, me: usize, which: impl Fn(&Own) -> bool) -> Option<(It, Own)> {
    let mine = fight.stays_of(me).filter_map(|(it, own)| match own {
        All::BassTrumpet(own) => Some((it, own)),
        _ => None,
    });
    mine.into_iter().find(|(_, own)| which(own))
}

/// What it had of that before is gone.
fn away_with(fight: &mut Fight, me: usize, which: impl Fn(&Own) -> bool) {
    fight.end_all(|by, own| by == me && matches!(own, All::BassTrumpet(o) if which(o)));
}

// ---- Hammer

fn is_hammer(own: &Own) -> bool {
    matches!(own, Own::Hammer { .. })
}

fn is_helmet(own: &Own) -> bool {
    matches!(own, Own::Helmet { .. })
}

/// With the helmet on it sings, and nothing else. A hammer that lies somewhere comes home first, before it is thrown again.
fn for_the_hammer(fight: &Fight, me: usize) -> Vec<Aim> {
    if has(fight, me, is_helmet).is_some() {
        return fight.weakest(me).map(Aim::Foe).into_iter().collect();
    }
    match has(fight, me, is_hammer) {
        Some((_, Own::Hammer { at })) => vec![Aim::Square(at.into())],
        _ => fight.near(me, 4).into_iter().map(Aim::Foe).collect(),
    }
}

fn hammer(fight: &mut Fight, me: usize, aim: Aim) {
    match (aim, has(fight, me, is_helmet), has(fight, me, is_hammer)) {
        (Aim::Foe(foe), Some((it, _)), _) => sings(fight, me, it, foe),
        (Aim::Square(q), _, Some((it, _))) => comes_home(fight, me, it, q),
        (Aim::Foe(foe), ..) => throws(fight, me, foe),
        _ => {}
    }
}

/// It turns over in the air, hits, and stays behind the enemy. Tells of the `throw`: from where, at whom, and where it comes
/// down. The `hammer` lies there.
fn throws(fight: &mut Fight, me: usize, foe: usize) {
    let (from, q, dir) = (fight.at(me), fight.at(foe), fight.toward(me, foe));
    fight.hit(me, foe, 1.0);
    let behind = fight.beside_towards(q, dir);
    let behind = behind.or_else(|| best_of(fight.spots(q, FAR), |t| -fight.straight(t, q)));
    fight.tell(me, say("throw").at(from).at(q).all(behind).on(foe));
    if let Some(at) = behind {
        fight.comes_to_stay(
            me,
            Own::Hammer { at: at as u8 },
            Span::Open,
            say("hammer").at(at).at(q).on(foe),
        );
    }
}

/// How long it flies home, in beats: slowly at first, and it is caught on the big beat.
const HOME: f64 = 0.5;
/// How wide it is on its way, in squares to either side.
const WIDE: f64 = 0.75;

/// The enemies between `from` and `to`, and how far on the way each of them is, from 0 to 1.
fn in_between(fight: &Fight, me: usize, from: At, to: At) -> Vec<(usize, f64)> {
    let place = |q: At| {
        let s = fight.field.sq(q);
        (f64::from(s.c), f64::from(s.r))
    };
    let (a, b) = (place(from), place(to));
    let way = (b.0 - a.0, b.1 - a.1);
    let long = way.0 * way.0 + way.1 * way.1;
    let there = |foe: usize| {
        let on_it = |q: At| {
            let p = place(q);
            let p = (p.0 - a.0, p.1 - a.1);
            let u = (p.0 * way.0 + p.1 * way.1) / long;
            let off = (p.0 * way.1 - p.1 * way.0).abs() / long.sqrt();
            (long > 0.0 && u > 0.0 && u < 1.0 && off <= WIDE).then_some(u)
        };
        fight.body(foe).find_map(on_it).map(|u| (foe, u))
    };
    let mut all: Vec<(usize, f64)> = fight.foes(me).into_iter().filter_map(there).collect();
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    all
}

/// It shoots back into its glove, right through everybody. Tells that it goes `home`: from where to where, whom it hits, and
/// how long it flies.
fn comes_home(fight: &mut Fight, me: usize, it: It, from: At) {
    let to = fight.at(me);
    let hits = in_between(fight, me, from, to);
    let whom = hits.iter().map(|h| h.0).collect();
    fight.later(-HOME, |fight| {
        fight.does(it, say("home").at(from).at(to).whom(whom).n(HOME));
    });
    fight.tell(me, say("caught").at(from).at(to).whom(whom).n(HOME));
    for (foe, u) in hits {
        // (it gets faster all the way)
        fight.later(HOME * (u.sqrt() - 1.0), |fight| {
            fight.hit(me, foe, 0.9);
        });
    }
    fight.end(it);
}

// ---- VALKYRIE RIDE

/// How far a horse gets in one turn, and what it does to whoever is under it, as a share of an average hit.
const RIDES: u8 = 6;
const TRAMPLES: f64 = 0.4;

/// Everybody it can ride over with a square left to come down on.
fn on_its_way(fight: &Fight, me: usize) -> Heads {
    let walks = fight.walks(me, RIDES - 1, Walk::far(RIDES - 1).through().over());
    fight.foes(me).only(|v| walks.steps[fight.at(v)] < RIDES)
}

/// It rides over whoever is on its way and comes down hard on `foe`, then lands behind it. Tells of the `ride`: all squares
/// of its way from where it stood, the last one where it lands, and whom it rides over. Everybody on its side has a `horse`,
/// and its own one knows that way too.
fn valkyrie_ride(fight: &mut Fight, me: usize, foe: usize) {
    let (from, to) = (fight.at(me), fight.at(foe));
    let way = fight
        .walks(me, RIDES - 1, Walk::far(RIDES - 1).through().over())
        .path(to);
    let before = way.len().checked_sub(2).and_then(|i| way.get(i)).unwrap_or(from);
    let dir = fight.field.stage.dir_to(before, to);
    // (not straight in front of it: a rider is high, and nobody would see it behind that)
    let ahead = |q: At| {
        let to_there = fight.field.stage.dir_to(to, q);
        f64::from(to_there.apart(dir)) + if to_there == Dir(2) { 1.5 } else { 0.0 }
    };
    let lands = best_of(fight.spots(to, 1), |q| -ahead(q));
    let lands = lands
        .or_else(|| best_of(fight.spots(to, FAR), |t| -fight.straight(t, to)))
        .unwrap_or(from);
    let mates = fight.mates(me);
    let has_one = |own: &All| matches!(own, All::BassTrumpet(Own::Horse { on }) if mates.has((*on).into()));
    fight.end_all(|_, own| has_one(own));
    for on in mates {
        let said = say("horse").on(on).at(fight.at(on));
        let said = if on == me { said.all(way).at(lands) } else { said };
        let horse = Own::Horse { on: on as u8 };
        fight.later(-3.0, |fight| {
            fight.comes_to_stay(me, horse, Span::Rounds(1), said);
        });
    }
    let under = |q: At| fight.who(q).filter(|&v| fight.against(me, v));
    let trampled: Heads = way.into_iter().filter_map(under).collect();
    fight.tell(
        me,
        say("ride")
            .at(from)
            .all(way)
            .at(lands)
            .whom(trampled)
            .n(way.len() as f64),
    );
    for (i, q) in way.into_iter().enumerate() {
        let ahead = (way.len() - 1 - i) as f64;
        if let Some(v) = fight.who(q).filter(|&v| v != foe && fight.against(me, v)) {
            // (two squares a beat)
            fight.later(-ahead / 2.0, |fight| {
                fight.hit(me, v, TRAMPLES);
            });
        }
    }
    fight.hit(me, foe, 1.0);
    fight.send(me, lands, DOWN);
}

/// How it gets from the head of the last one down to the boards. (The drawing has the whole ride.)
const DOWN: Way = Way::flies(0.6, 0.02);

// ---- B FLAT

fn next_to_it(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 1)
}

/// How it comes off its arm again.
const POPS: Way = Way::flies(0.7, 0.9).landing();

/// Three blows, and it is flat. Tells of the `anvil`: where that is, and who is on it. The `shield` is that one, on its arm.
fn b_flat(fight: &mut Fight, me: usize, foe: usize) {
    away_with(fight, me, |own| matches!(own, Own::Shield { .. }));
    let at = fight.at(me);
    if let Some((it, _)) = has(fight, me, is_hammer) {
        // (it needs its hammer for this)
        fight.later(-2.9, |fight| {
            fight.does(it, say("fetched").at(at));
            fight.end(it);
        });
    }
    let q = fight.at(foe);
    fight.tell(me, say("anvil").at(q).at(at).on(foe));
    for beat in [-2.0, -1.0, 0.0] {
        fight.later(beat, |fight| {
            fight.hit(me, foe, 0.3);
        });
    }
    if fight.alive(foe) && fight.alive(me) {
        let q = fight.at(foe);
        fight.leave(foe);
        let shield = Own::Shield {
            on: foe as u8,
            missed: false,
        };
        fight.comes_to_stay(me, shield, Span::Open, say("shield").on(foe).at(q).at(at));
    }
}

/// Nobody wears that one any more, after the last hit it takes for the Bass Trumpet.
fn comes_off(fight: &mut Fight, it: It, own: Own) {
    let last = own.on().map_or(0.0, |on| fight.still_hit(on));
    fight.later(last, |fight| fight.end(it));
}

// ---- NOT OVER YET

/// Its `helmet` comes down and the spear goes into the floor, right through the feet of everybody beside it.
fn not_over_yet(fight: &mut Fight, me: usize) {
    away_with(fight, me, is_helmet);
    let (at, beside) = (fight.at(me), fight.near(me, 1));
    let helmet = Own::Helmet { at: at as u8 };
    fight.comes_to_stay(me, helmet, Span::Open, say("helmet").at(at).whom(beside));
    for foe in beside {
        fight.hit(me, foe, 0.5);
    }
}

/// How long after the big beat the helmet comes off, in beats.
const SUNG: f64 = 1.25;

/// The giant note. Tells that it `sings`: from where to where, and for whom.
fn sings(fight: &mut Fight, me: usize, it: It, foe: usize) {
    let (from, to) = (fight.at(me), fight.at(foe));
    fight.does(it, say("sings").at(from).at(to).on(foe));
    fight.tell(me, say("song").at(from).at(to).on(foe));
    fight.hit(me, foe, 1.5);
    fight.later(SUNG, |fight| fight.end(it));
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    fn hammer_lies(fight: &Fight) -> Option<(i8, i8)> {
        let at = fight.stays_of(0).find_map(|(_, own)| match own {
            All::BassTrumpet(Own::Hammer { at }) => Some(at),
            _ => None,
        })?;
        let s = fight.field.sq(at.into());
        Some((s.c, s.r))
    }

    #[test]
    fn the_hammer_goes_home_through_everybody() {
        let mut fight = on_stage(&[
            ("BASS TRUMPET", (0, 3)),
            ("TUBA", (0, 0)),
            ("FLUTE", (3, 3)),
            ("PICCOLO", (3, 5)),
        ]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!(hammer_lies(&fight), Some((4, 3)));
        assert_eq!(losses(&fight, 2).len(), 1);
        assert!(!fight.free(q(&fight, 4, 3)), "nobody gets onto it");
        // (the next turn: from down there the Piccolo is on its way too, but not the Flute)
        let home = Aim::Square(q(&fight, 4, 3));
        walks(&mut fight, 3, &[(3, 4), (2, 4)]);
        let play = turn(&mut fight, 0, &[(0, 4), (0, 5)], Some((Slot::Ability, home)));
        assert_eq!(play, Play::Move(Slot::Ability));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        assert_eq!(hammer_lies(&fight), None);
        assert!(
            fight.act(0, Slot::Ability).aims(&fight, 0).contains(&Aim::Foe(3)),
            "it can throw again"
        );
    }

    #[test]
    fn everybody_rides_over_heads() {
        let mut fight = on_stage(&[
            ("BASS TRUMPET", (0, 3)),
            ("TUBA", (0, 5)),
            ("FLUTE", (4, 3)),
            ("PICCOLO", (3, 5)),
        ]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!(sq(&fight, 0), (5, 3), "it lands behind the one it rode over");
        assert_eq!(losses(&fight, 2).len(), 1);
        assert_eq!(fight.most_steps(1), 6);
        walks(&mut fight, 1, &[(1, 5), (2, 5), (3, 5), (4, 5), (5, 5), (6, 5)]);
        assert_eq!(sq(&fight, 1), (6, 5));
        assert_eq!(losses(&fight, 3), [(Cause::Own, losses(&fight, 3)[0].1)], "trampled");
        assert_eq!(fight.most_steps(1), fight.field.kit[1].walk, "one ride");
        // (its own one is gone with its next turn)
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 2, &[]);
        walks(&mut fight, 3, &[]);
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn a_brain_rides_over_a_head() {
        let mut fight = on_stage(&[
            ("BASS TRUMPET", (0, 0)),
            ("TUBA", (0, 6)),
            ("FLUTE", (2, 2)),
            ("PICCOLO", (3, 5)),
        ]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        let plan = fight.choose(1, &[Slot::Ability], true, None);
        let over = |v: usize| plan.path.has(fight.at(v));
        assert!(over(2) || over(3), "{:?}", plan.path);
    }

    #[test]
    fn a_flat_one_takes_the_hits() {
        let mut fight = on_stage(&[
            ("BASS TRUMPET", (3, 3)),
            ("TUBA", (0, 0)),
            ("FLUTE", (4, 3)),
            ("PICCOLO", (3, 5)),
        ]);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert_eq!(losses(&fight, 2).len(), 3);
        assert!(fight.of(2).away && fight.free(q(&fight, 4, 3)));
        let hp = fight.hp(0);
        fight.now.sn += 1;
        fight.hit(3, 0, 1.0);
        assert_eq!((fight.hp(0), losses(&fight, 2).len()), (hp, 4), "its friend hits it");
        // (it misses its turn, and pops off when the Bass Trumpet has its next one)
        walks(&mut fight, 1, &[]);
        assert_eq!(turn(&mut fight, 2, &[], None), Play::Missed);
        assert!(fight.of(2).away);
        walks(&mut fight, 0, &[]);
        assert!(!fight.of(2).away && fight.apart(0, 2) == 1);
        fight.hit(3, 0, 1.0);
        assert!(fight.hp(0) < hp);
    }

    #[test]
    fn it_is_not_over_until_it_has_sung() {
        let mut fight = on_stage(&[("BASS TRUMPET", (3, 3)), ("FLUTE", (4, 3))]);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(losses(&fight, 1).len(), 1);
        for _ in 0..20 {
            fight.hit(1, 0, 1.0);
        }
        assert_eq!(fight.hp(0), 1);
        assert_eq!((fight.most_steps(0), fight.limits(0, 3).specials), (0, false));
        fight.of_mut(1).hp = 5;
        assert_eq!(
            turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(1)))),
            Play::Move(Slot::Ability)
        );
        assert!(!fight.alive(1), "the last note ends it");
        assert!(fight.stays.is_empty());
    }
}
