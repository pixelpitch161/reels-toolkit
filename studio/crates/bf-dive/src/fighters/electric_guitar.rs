//! Electric Guitar, never looks back: The coolest one on the stage: it leaves lightning on you, turns its back and strolls on, and everything behind it blows up.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "ELECTRIC",
    size: Size::Medium,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Wait for it",
            "Just strolls past, up to 3 squares. On every enemy that is next to it on the way it sticks a bolt of lightning, like a candle. On the big beat they all go off behind its back.",
        ),
        Move::new(
            "DISTORTION",
            "Turns an enemy up to 2 squares away into a foot pedal, sunk into its square, and jumps on it: on, off. Until that enemy's next turn, any friend of the Electric who walks over it sets it off again.",
        ),
        Move::new(
            "TAPPING",
            "Clips jumper cables onto an enemy up to 4 squares away and taps its power. On its next turn that enemy only starts on the third try: one step, and half a hit. The other half goes on top of the Electric's next one.",
        ),
        Move::new(
            "GUITAR SMASH",
            "Smashes a guitar on an enemy up to 2 squares away and leaves it lying there, still plugged in. It whines louder and louder, and its glowing ring grows by a square on every turn, up to three. When the Electric plays again, it all blows up behind its back.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::All(has_passed_somebody, wait_for_it),
    Act::Foe(within_two, distortion),
    Act::Foe(within_four, tapping),
    Act::Foe(within_two, guitar_smash),
]));

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The enemy that DISTORTION has turned into a pedal. It is off the stage while it is one, so everybody can walk over it.
    Pedal {
        /// Who that is.
        on: u8,
        /// The square it is sunk into.
        at: u8,
    },
    /// The flat battery of the one that TAPPING has tapped.
    Flat {
        /// Who that is.
        on: u8,
    },
    /// The power that the Electric has got from it, for its next hit.
    Glow,
    /// The guitar of GUITAR SMASH with its ring.
    Wreck {
        /// The square it lies on.
        at: u8,
        /// How many squares round it are in the ring.
        ring: u8,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Pedal { on, .. } | Own::Flat { on } => Some(on.into()),
            _ => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let to = |q: u8| to(q.into()) as u8;
        let (is, own) = match *self {
            Own::Pedal { on, at } => (to(at) != at, Own::Pedal { on, at: to(at) }),
            Own::Wreck { at, ring } => (to(at) != at, Own::Wreck { at: to(at), ring }),
            own => (false, own),
        };
        is.then_some(own.into())
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            // (it is a ball again, and plays as usual)
            Own::Pedal { on, .. } if usize::from(on) == who => fight.end(it),
            Own::Flat { on } if usize::from(on) == who => fight.does(it, say("tries").on(who)),
            Own::Wreck { at, ring } => whines(fight, it, who, at.into(), (ring + 1).min(WIDEST)),
            _ => {}
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Flat { on } = *self
            && usize::from(on) == who
        {
            fight.end(it);
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        match *self {
            Own::Pedal { on, at } if to == usize::from(at) && !fight.against(it.by, who) => {
                steps_on(fight, it, on.into(), who);
            }
            _ => {}
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        match *self {
            // (of two ways as long, its friends take the one over the pedal)
            Own::Pedal { at, .. } if !fight.against(it.by, who) => {
                floor.cost[usize::from(at)] -= STEP * fight.field.average * fight.field.strength[it.by];
            }
            _ => {}
        }
    }

    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        if let Own::Flat { on } = *self
            && usize::from(on) == who
        {
            limits.steps = limits.steps.min(1);
        }
    }

    fn blow(&self, fight: &mut Fight, it: It, blow: &mut Blow) {
        match *self {
            Own::Flat { on } if usize::from(on) == blow.me && blow.from == Cause::Hit => blow.d *= 0.5,
            Own::Glow if it.by == blow.me && blow.from == Cause::Hit => {
                blow.d += TAPPED * fight.field.average * fight.field.strength[it.by];
                fight.does(it, say("spent").on(blow.foe));
                fight.end(it);
            }
            _ => {}
        }
    }

    fn ends(&self, fight: &mut Fight, _: It) {
        if let Own::Pedal { on, at } = *self {
            pops_up(fight, on.into(), at.into());
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Pedal { at, .. } => {
                let friends = fight.mates(it.by).only(|v| v != it.by && fight.far(at.into(), v) <= 3);
                0.2 * friends.len() as f64
            }
            Own::Flat { .. } => 0.5,
            Own::Glow => 0.8 * TAPPED,
            Own::Wreck { at, .. } => 0.8 * fight.near_to(it.by, at.into(), at_the_end(fight, it)).len() as f64,
        }
    }
}

fn within_two(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 2)
}

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

// ---- Wait for it

/// Everybody it has come past on its walk, the first one first: whom, on which beat, and from which square.
fn passed(fight: &Fight, me: usize) -> Vec<(usize, f64, At)> {
    let steps = usize::from(fight.now.steps);
    let mut all: Vec<(usize, f64, At)> = Vec::new();
    // (it steps as `Fight::walk` has it: the last time on the beat before the big one)
    let space = if steps > 3 { 0.5 } else { 1.0 };
    let beat = |k: usize| match k {
        0 => -3.0,
        _ => -1.0 - space * (steps - k) as f64,
    };
    let start = if steps == 0 {
        fight.at(me)
    } else {
        fight.now.start.into()
    };
    let path = fight.now.path.into_iter().take(steps);
    for (k, q) in std::iter::once(start).chain(path).enumerate() {
        for foe in fight.foes(me).only(|v| fight.far(q, v) <= 1) {
            if all.iter().all(|&(v, ..)| v != foe) {
                all.push((foe, beat(k), q));
            }
        }
    }
    all
}

fn has_passed_somebody(fight: &Fight, me: usize) -> bool {
    !passed(fight, me).is_empty()
}

/// Tells of every `bolt` as it sticks: on whom, and where the Electric is then.
fn wait_for_it(fight: &mut Fight, me: usize) {
    let some = passed(fight, me);
    for &(foe, beat, q) in &some {
        fight.later(beat, |fight| fight.tell(me, say("bolt").on(foe).at(q)));
    }
    for (i, (foe, ..)) in some.into_iter().enumerate() {
        fight.hit(me, foe, if i == 0 { 1.0 } else { 0.6 });
    }
}

// ---- DISTORTION

/// When the enemy is a pedal, and when the Electric jumps on that for the second time. (The next turn starts a beat after
/// the big one, and it may be that enemy's.)
const BOXED: f64 = -1.0;
const OFF: f64 = 0.5;
/// What a friend's step on it is worth.
const STEP: f64 = 0.5;

/// The `pedal` comes with its square and who that is. Tells of `on` and `off`.
fn distortion(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::ElectricGuitar(Own::Pedal { .. })));
    let q = fight.at(foe);
    let own = Own::Pedal {
        on: foe as u8,
        at: q as u8,
    };
    let mut it = None;
    fight.later(BOXED, |fight| {
        it = Some(fight.comes_to_stay(me, own, Span::Open, say("pedal").on(foe).at(q)));
    });
    let Some(it) = it else { return };
    fight.does(it, say("on").on(me));
    fight.hit(me, foe, 0.7);
    fight.later(OFF, |fight| {
        if fight.stays_on(it) {
            fight.does(it, say("off").on(me));
            fight.hit(me, foe, 0.7);
        }
    });
    if fight.stays_on(it) {
        fight.leave(foe);
    }
}

/// `who`, a friend, has stepped on the pedal that `on` is. Tells of that `step`.
fn steps_on(fight: &mut Fight, it: It, on: usize, who: usize) {
    fight.does(it, say("step").on(who));
    // (who is off the stage can't be hurt)
    fight.of_mut(on).away = false;
    fight.bites(it, on, STEP);
    if fight.stays_on(it) {
        fight.leave(on);
    }
}

/// The pedal is a ball again, on its square `q` or beside whoever stands there.
fn pops_up(fight: &mut Fight, on: usize, q: At) {
    if !fight.alive(on) || fight.who(fight.at(on)) == Some(on) {
        return;
    }
    if fight.at(on) == q && fight.free(q) {
        fight.of_mut(on).away = false;
        fight.stand(q, Some(on));
    } else {
        fight.of_mut(on).away = true;
        fight.back(on, q, Way::flies(0.4, 0.7).landing());
    }
}

// ---- TAPPING

/// How much of an average hit goes on top of the Electric's next one.
const TAPPED: f64 = 0.5;

/// Tells of the `cables`: from where to where, and on whom. The `flat` battery comes with who has it, the `glow` with the
/// Electric.
fn tapping(fight: &mut Fight, me: usize, foe: usize) {
    let (from, to) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("cables").on(foe).at(from).at(to));
    fight.hit(me, foe, 1.2);
    fight.end_all(|by, own| by == me && matches!(own, All::ElectricGuitar(Own::Flat { .. } | Own::Glow)));
    if fight.alive(foe) {
        let own = Own::Flat { on: foe as u8 };
        fight.comes_to_stay(me, own, Span::Open, say("flat").on(foe));
    }
    fight.comes_to_stay(me, Own::Glow, Span::Open, say("glow").on(me));
}

// ---- GUITAR SMASH

/// How far its ring grows.
const WIDEST: u8 = 3;

/// Tells of the `smash`: from where, to where, and on whom. The `wreck` comes with its square.
fn guitar_smash(fight: &mut Fight, me: usize, foe: usize) {
    let (from, q) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("smash").on(foe).at(from).at(q));
    fight.hit(me, foe, 1.4);
    let own = Own::Wreck { at: q as u8, ring: 0 };
    fight.comes_to_stay(me, own, Span::Open, say("wreck").at(q));
}

/// The turn of `who` starts, and the ring round the wreck on `at` `grows` to `ring` squares. If that is the Electric and it
/// plays, all of it `blows` a beat later: with whom it hits, and how wide the ring was.
fn whines(fight: &mut Fight, it: It, who: usize, at: At, ring: u8) {
    fight.becomes(it, Own::Wreck { at: at as u8, ring });
    fight.does(it, say("grows").at(at).n(ring.into()));
    let plays = !fight.of(who).freeze && !fight.of(who).away;
    if who != it.by || !plays {
        return;
    }
    fight.later(1.0, |fight| {
        let there = fight.near_to(it.by, at, ring);
        fight.does(it, say("blows").at(at).whom(there).n(ring.into()));
        for foe in there {
            fight.bites(it, foe, 1.2);
        }
        fight.end(it);
    });
}

/// How far the ring reaches when the Electric plays again: until then everybody on its side has a turn, and somebody of every
/// other side after each of them.
fn at_the_end(fight: &Fight, it: It) -> u8 {
    let living = fight.living();
    let friends = living.only(|v| !fight.against(it.by, v)).len();
    let sides = (0..HEADS as u8).filter(|&side| living.into_iter().any(|v| fight.field.side[v] == side));
    ((friends * sides.count()) as u8).min(WIDEST)
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_strolls_past_and_never_looks_back() {
        let who = [
            ("ELECTRIC", (0, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (1, 2)),
            ("HARP", (4, 4)),
        ];
        let mut fight = on_stage(&who);
        turn(
            &mut fight,
            0,
            &[(1, 3), (2, 3), (3, 3)],
            Some((Slot::Ability, Aim::All)),
        );
        let (tuba, harp) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((tuba.len(), harp.len()), (1, 1), "both were next to it on the way");
        assert!(tuba[0].1 > harp[0].1, "the first one gets more");
        // Whoever it doesn't come past is safe.
        let far = on_stage(&[("ELECTRIC", (0, 0)), ("TUBA", (4, 4))]);
        assert!(far.act(0, Slot::Ability).aims(&far, 0).is_empty());
    }

    #[test]
    fn friends_set_the_pedal_off_until_its_turn() {
        let who = [
            ("ELECTRIC", (1, 3)),
            ("OBOE", (3, 1)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!(losses(&fight, 2).len(), 2, "on, off");
        assert!(!fight.foes(0).has(2), "nobody finds it");
        walks(&mut fight, 3, &[(5, 5)]);
        walks(&mut fight, 1, &[(3, 2), (3, 3), (3, 4)]);
        assert_eq!((losses(&fight, 2).len(), sq(&fight, 1)), (3, (3, 4)), "right over it");
        walks(&mut fight, 2, &[(4, 3)]);
        assert_eq!((sq(&fight, 2), fight.stays.len()), ((4, 3), 0), "it plays as usual");
        assert!(fight.foes(0).has(2));
    }

    #[test]
    fn whoever_stands_on_the_pedal_is_not_stood_on() {
        let who = [
            ("ELECTRIC", (1, 3)),
            ("OBOE", (3, 1)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        walks(&mut fight, 1, &[(3, 2), (3, 3)]);
        walks(&mut fight, 2, &[]);
        assert_eq!(sq(&fight, 1), (3, 3));
        assert_eq!(fight.apart(1, 2), 1);
    }

    #[test]
    fn half_of_its_next_hit_is_the_electrics() {
        let mut fight = on_stage(&[("ELECTRIC", (0, 3)), ("EUPHONIUM", (3, 3))]);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(1));
        assert_eq!((fight.most_steps(1), fight.stays.len()), (1, 2));
        turn(&mut fight, 1, &[(4, 3)], Some((Slot::Ability, Aim::Foe(0))));
        let of_a_hit =
            |fight: &Fight, me: usize, d: u16| f64::from(d) / (fight.field.average * fight.field.strength[me]);
        let weak = of_a_hit(&fight, 1, losses(&fight, 0)[0].1);
        assert!((0.45..0.55).contains(&weak), "{weak} is half a hit");
        assert_eq!((fight.most_steps(1), fight.stays.len()), (3, 1), "it has started");
        turn(
            &mut fight,
            0,
            &[(1, 3), (2, 3), (3, 3)],
            Some((Slot::Ability, Aim::All)),
        );
        let hard = of_a_hit(&fight, 0, losses(&fight, 1)[1].1);
        assert!(hard > 1.4, "{hard} is a hit and a half");
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn the_ring_grows_and_blows() {
        let who = [
            ("ELECTRIC", (1, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        walks(&mut fight, 2, &[(4, 3)]);
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 3, &[]);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 0));
        walks(&mut fight, 0, &[(0, 3)]);
        assert_eq!(
            (losses(&fight, 2).len(), losses(&fight, 3).len()),
            (2, 1),
            "three squares"
        );
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn one_alone_can_get_out_of_the_ring() {
        let mut fight = on_stage(&[("ELECTRIC", (1, 3)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(1));
        walks(&mut fight, 1, &[(4, 3), (5, 3), (6, 3)]);
        walks(&mut fight, 0, &[]);
        assert_eq!(losses(&fight, 1).len(), 1);
    }
}
