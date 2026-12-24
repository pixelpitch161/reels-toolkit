//! Cello, William Tell: It aims at the apple, honest, and it hits you, every single time.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CELLO",
    size: Size::Heavy,
    reach: 9,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Hold still",
            "One enemy wears an apple. From anywhere on the stage the Cello shoots at the apple and hits the enemy, who quickly throws the apple onto a friend's head: that one is next. Alone, it is always next.",
        ),
        Move::new(
            "LOVE HURTS",
            "A heart arrow makes any enemy fall in love with a cactus, which the Cello puts up to 3 squares from it. It runs over and hugs it. On its next turn it first goes back for another hug.",
        ),
        Move::new(
            "TAKE A BOW",
            "A cello bow as long as the stage is wide sweeps across it, over everybody's heads. All the enemies duck just in time. They get up again, very proud of themselves. That is when it comes back.",
        ),
        Move::new(
            "LAST TRY, HONEST",
            "The apple on any enemy's head swells to two by two squares. At last the arrow hits it: it squashes the enemy, splits, and the halves roll off both ways, over every other enemy in that row.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::Foe(who_wears_it, hold_still),
    Act::Own(places_for_the_cactus, love_hurts),
    Act::All(anybody, take_a_bow),
    Act::Foe(anyone, last_try_honest),
]));

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The apple of Hold still.
    Apple {
        /// On whose head it is.
        on: u8,
    },
    /// The cactus of LOVE HURTS.
    Cactus {
        /// Where it stands.
        at: u8,
        /// Who is in love with it.
        on: u8,
    },
}

impl Lasts for Own {
    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Cactus { at, .. } => Squares::just(at.into()),
            Own::Apple { .. } => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::Cactus { at, on } => {
                let new = to(at.into()) as u8;
                (new != at).then_some(Own::Cactus { at: new, on }.into())
            }
            Own::Apple { .. } => None,
        }
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Cactus { on, .. } => Some(on.into()),
            // (it rolls on to the next one)
            Own::Apple { .. } => None,
        }
    }

    /// The apple rolls to the next one: a friend of who fell if there is one, or else the nearest of the others.
    fn out(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Apple { on } = *self else { return };
        if usize::from(on) != who {
            return;
        }
        let foes = fight.foes(it.by);
        let friends = foes.only(|v| !fight.against(who, v));
        let near = best_of(foes, |v| -fight.straight(fight.at(who), fight.at(v)));
        match friends.first().or(near) {
            Some(next) => {
                fight.becomes(it, Own::Apple { on: next as u8 });
                fight.does(it, say("rolls").on(who).on(next).at(fight.at(who)));
            }
            None => fight.end(it),
        }
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        match *self {
            Own::Cactus { on, .. } if usize::from(on) == who => Takes::Walk,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Cactus { at, .. } = *self {
            one_more_hug(fight, it, who, at.into());
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match self {
            Own::Apple { .. } => 0.0,
            // (the hug, and the walk that goes with it)
            Own::Cactus { .. } => 0.55,
        }
    }
}

/// Everybody on the other sides that something of the Cello's can move.
fn movable(fight: &Fight, me: usize) -> Heads {
    fight.foes(me).only(|v| !fight.of(v).dug)
}

fn anyone(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

// ---- Hold still

/// The apple of `me`, and on whose head it is.
fn apple(fight: &Fight, me: usize) -> Option<(It, usize)> {
    fight.stays_of(me).find_map(|(it, own)| match own {
        All::Cello(Own::Apple { on }) => Some((it, on.into())),
        _ => None,
    })
}

/// Only who wears the apple: anybody while there is none, or while that one is off the stage.
fn who_wears_it(fight: &Fight, me: usize) -> Heads {
    let foes = fight.foes(me);
    match apple(fight, me).filter(|&(_, on)| foes.has(on)) {
        Some((_, on)) => foes.only(|v| v == on),
        None => foes,
    }
}

/// On whose head `v` puts the apple: the next one of its side, or its own again.
fn next_head(fight: &Fight, v: usize) -> usize {
    let friends = fight.mates(v).only(|w| w != v);
    friends.only(|w| w > v).first().or(friends.first()).unwrap_or(v)
}

/// Tells of the `arrow` (from where, and at whom). The `apple` comes with its first shot; it is `aimed` at, and `thrown` from
/// one head to another one a beat after the hit.
fn hold_still(fight: &mut Fight, me: usize, foe: usize) {
    let mut it = None;
    fight.later(-3.0, |fight| {
        it = Some(match apple(fight, me) {
            Some((it, on)) => {
                if on != foe {
                    fight.becomes(it, Own::Apple { on: foe as u8 });
                    fight.does(it, say("thrown").on(on).on(foe));
                }
                it
            }
            None => fight.comes_to_stay(me, Own::Apple { on: foe as u8 }, Span::Open, say("apple").on(foe)),
        });
        if let Some(it) = it {
            fight.does(it, say("aimed"));
        }
    });
    fight.tell(me, say("arrow").at(fight.at(me)).on(foe));
    fight.hit(me, foe, 1.0);
    if let Some(it) = it.filter(|_| fight.alive(foe)) {
        let next = next_head(fight, foe);
        fight.becomes(it, Own::Apple { on: next as u8 });
        fight.later(1.0, |fight| fight.does(it, say("thrown").on(foe).on(next)));
    }
}

// ---- LOVE HURTS

/// How far from who falls in love with it the cactus stands at most.
const NEAR_BY: u8 = 3;

/// Where `v` hugs a cactus on `q`: where it stands already, or else on the nearest free square next to it.
fn arms_of(fight: &Fight, v: usize, q: At) -> Option<At> {
    let at = fight.at(v);
    if fight.dist(at, q) <= 1 {
        return Some(at);
    }
    fight.beside(q, at)
}

/// For every enemy the furthest free square up to 3 away in every direction, where it can get at it; only those with the
/// longest way to run, and not right at the wall if it can be helped: the ribbon with the move's name hangs there.
fn places_for_the_cactus(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in movable(fight, me) {
        let at = fight.at(foe);
        let place = |dir| {
            let row = fight.row(at, dir, Line::flies(NEAR_BY)).reversed();
            row.into_iter()
                .find(|&q| fight.free(q) && arms_of(fight, foe, q).is_some())
        };
        let mut places: Vec<At> = Dir::ALL.into_iter().filter_map(place).collect();
        if places.iter().any(|&q| fight.field.sq(q).r > 0) {
            places.retain(|&q| fight.field.sq(q).r > 0);
        }
        let most = places.iter().map(|&q| fight.dist(at, q)).max().unwrap_or(0);
        let far = places.into_iter().filter(|&q| fight.dist(at, q) == most);
        aims.extend(far.map(|q| Aim::At(foe, q)));
    }
    aims
}

/// The hops of `v` to square `to`, the last one on the big beat: over the floor, round everybody. Without such a way of
/// three hops at most it gets there with one leap.
fn races(fight: &mut Fight, v: usize, to: At) {
    let others = fight.there().only(|w| w != v);
    let taken = others.into_iter().fold(Squares::NONE, |all, w| all.and(fight.body(w)));
    let (mut way, mut q) = (Row::new(), fight.at(v));
    while q != to && way.len() < 3 {
        let Some(next) = fight.next_on_way(q, Squares::just(to), taken) else {
            break;
        };
        way.push(next);
        q = next;
    }
    if q != to {
        fight.send(v, to, Way::flies(0.8, 0.9).landing());
        return;
    }
    let n = way.len();
    for (i, q) in way.into_iter().enumerate() {
        let hop = Way {
            beats: 0.36,
            lift: 0.3,
            ..Way::HOP
        };
        fight.later(-0.4 * (n - 1 - i) as f64, |fight| fight.send(v, q, hop));
    }
}

/// Tells of the heart `arrow` (from where, and at whom) and of the hug. The `cactus` comes with its square and who is in
/// love with it; every one of its `hug`s names both, and its number is 1 for the last one.
fn love_hurts(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, q) = aim else { return };
    fight.end_all(|by, own| by == me && matches!(own, All::Cello(Own::Cactus { .. })));
    let own = Own::Cactus {
        at: q as u8,
        on: foe as u8,
    };
    let mut it = None;
    fight.later(-3.0, |fight| {
        it = Some(fight.comes_to_stay(me, own, Span::Open, say("cactus").at(q).on(foe)));
    });
    fight.tell(me, say("arrow").at(fight.at(me)).on(foe));
    if let Some(to) = arms_of(fight, foe, q) {
        races(fight, foe, to);
    }
    if let Some(it) = it {
        fight.does(it, say("hug").at(q).on(foe));
    }
    fight.hit(me, foe, 1.0);
}

/// Before anything else `who` runs back to the cactus on `q` and hugs it once more, on the beat before the big one: on foot
/// if that gets it there, or with one leap. Then the cactus has had enough.
fn one_more_hug(fight: &mut Fight, it: It, who: usize, q: At) {
    let hit = fight.now.hit;
    if fight.dist(fight.at(who), q) > 1 {
        let walks = fight.walks(who, 6, Walk::USUAL);
        let end = best_of(walks.ends.only(|t| fight.dist(t, q) == 1), |t| {
            -f64::from(walks.steps[t])
        });
        match end.or_else(|| arms_of(fight, who, q)) {
            Some(end) if walks.steps[end] < FAR => {
                fight.walk(who, walks.path(end), 1.0, None);
            }
            Some(end) => {
                fight.set_time(hit - 1.0);
                fight.send(who, end, Way::flies(1.2, 0.9).landing());
            }
            None => {}
        }
    }
    fight.set_time(hit - 1.0);
    if fight.alive(who) && fight.dist(fight.at(who), q) <= 1 {
        fight.does(it, say("hug").at(q).on(who).n(1.0));
        fight.bites(it, who, 0.4);
    }
    fight.set_time(hit);
    fight.end(it);
}

// ---- TAKE A BOW

/// Tells whom it makes duck (`ducks`) and whom it mows down when it comes back (`mows`).
fn take_a_bow(fight: &mut Fight, me: usize) {
    let foes = fight.foes(me);
    fight.later(-3.0, |fight| fight.tell(me, say("ducks").whom(foes)));
    fight.tell(me, say("mows").whom(foes));
    let share = match foes.len() {
        0 | 1 => 1.8,
        2 => 1.2,
        n => 2.7 / n as f64,
    };
    for foe in foes {
        fight.hit(me, foe, share);
    }
}

// ---- LAST TRY, HONEST

/// How many beats a half takes for a square.
const ROLLS: f64 = 0.22;

/// Tells of the big `apple` (on whose head it is, and from whose it came there; n is 0 when it is a new one), of how it
/// `splits` (the squares the halves roll over, to the left and then to the right; n is how many of them are to the left), and
/// of whom they roll over: `over`.
fn last_try_honest(fight: &mut Fight, me: usize, foe: usize) {
    let on = fight.at(foe);
    let old = apple(fight, me);
    fight.later(-3.5, |fight| {
        let was = old.map_or(foe, |(_, was)| was);
        fight.tell(me, say("apple").on(foe).on(was).n(f64::from(u8::from(old.is_some()))));
        if let Some((it, _)) = old {
            fight.does(it, say("swells"));
        }
    });
    if let Some((it, _)) = old {
        fight.end(it);
    }
    let [left, right] = [Dir(4), Dir(0)].map(|dir| fight.row(on, dir, Line::flies(FAR)));
    let others = [Dir(4), Dir(0)].map(|dir| fight.in_row_from(me, on, dir, Line::flies(FAR)));
    let both = left.into_iter().chain(right);
    fight.tell(me, say("splits").on(foe).all(both).n(left.len() as f64));
    fight.hit(me, foe, 2.4);
    for v in others.into_iter().flatten().filter(|&v| v != foe) {
        let far = f64::from(fight.far(on, v));
        fight.later(0.15 + ROLLS * far, |fight| {
            fight.tell(me, say("over").on(v));
            fight.hit(me, v, 0.8);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn whoever_wears_the_apple_gets_shot_and_hands_it_on() {
        let who = [("CELLO", (0, 0)), ("FLUTE", (0, 6)), ("TUBA", (6, 0)), ("HARP", (6, 6))];
        let mut fight = on_stage(&who);
        let aims = |fight: &Fight| fight.act(0, Slot::Ability).aims(fight, 0);
        assert_eq!(aims(&fight), [Aim::Foe(2), Aim::Foe(3)], "nobody wears it yet");
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!((losses(&fight, 2).len(), aims(&fight)), (1, vec![Aim::Foe(3)]));
        play(&mut fight, 0, Slot::Ability);
        assert_eq!((losses(&fight, 3).len(), aims(&fight)), (1, vec![Aim::Foe(2)]));
        // Who goes out leaves it to the next one, and who is alone keeps it.
        fight.of_mut(2).hp = 1;
        play(&mut fight, 0, Slot::Ability);
        assert_eq!((fight.alive(2), aims(&fight)), (false, vec![Aim::Foe(3)]));
        play(&mut fight, 0, Slot::Ability);
        assert_eq!((aims(&fight), fight.stays.len()), (vec![Aim::Foe(3)], 1));
    }

    #[test]
    fn it_hugs_the_cactus_and_comes_back_for_more() {
        let mut fight = on_stage(&[("CELLO", (0, 0)), ("TUBA", (3, 3))]);
        let cactus = q(&fight, 6, 3);
        play_at(&mut fight, 0, Slot::Lv2, Aim::At(1, cactus));
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((5, 3), 1));
        assert!(fight.shut(cactus), "nobody gets onto the cactus");
        // It is pushed away, runs back, and then plays its own move from there.
        fight.put(1, q(&fight, 2, 6), How::Push);
        walks(&mut fight, 1, &[(0, 6)]);
        let hugs = losses(&fight, 1);
        assert_eq!((fight.dist(fight.at(1), cactus), hugs.len()), (1, 2));
        assert!(hugs[0].1 > 2 * hugs[1].1, "{hugs:?}");
        assert!(fight.stays.is_empty() && !fight.shut(cactus));
    }

    #[test]
    fn the_bow_finds_everybody_wherever_they_stand() {
        let who = [("CELLO", (0, 0)), ("FLUTE", (3, 3)), ("TUBA", (6, 0)), ("HARP", (2, 6))];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!([1, 2, 3].map(|v| losses(&fight, v).len()), [0, 1, 1]);
        let hard = |fight: &Fight| fight.field.average * fight.field.strength[0];
        let share = |fight: &Fight, v: usize| f64::from(losses(fight, v)[0].1) / hard(fight);
        let each = share(&fight, 2);
        let mut fight = on_stage(&[("CELLO", (0, 0)), ("TUBA", (6, 6))]);
        play(&mut fight, 0, Slot::Lv3);
        assert!(share(&fight, 1) > 1.2 * each, "one alone gets more of it");
    }

    #[test]
    fn the_halves_roll_over_the_others_in_that_row() {
        let who = [
            ("CELLO", (0, 0)),
            ("FLUTE", (1, 3)),
            ("ORGAN", (6, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 3)),
            ("OBOE", (3, 5)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(3));
        assert_eq!([1, 3, 4, 5].map(|v| losses(&fight, v).len()), [0, 1, 1, 0]);
        assert!(losses(&fight, 3)[0].1 > 2 * losses(&fight, 4)[0].1);
    }
}
