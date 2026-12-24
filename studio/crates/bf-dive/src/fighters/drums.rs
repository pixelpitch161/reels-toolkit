//! Drums, the wind-up monkey: A clockwork monkey with two cymbals and no brakes; whatever it claps, the joke is on you.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "DRUMS",
    size: Size::Heavy,
    reach: ARMS,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Clap trap",
            "One spring arm grabs an enemy up to 3 squares away, the other grabs whatever is nearest: a second enemy, something that stands about on the stage, or a tent from the crowd. Then it claps the two together.",
        ),
        Move::new(
            "MONKEY BUSINESS",
            "Throws a banana peel at an enemy up to 4 squares away; it stays stuck underneath. The next time that enemy plays a special, its name comes up, it takes a run, slips and falls flat instead.",
        ),
        Move::new(
            "POP GOES THE...",
            "Throws a jack-in-the-box at an enemy up to 4 squares away. It stays there, and every step an enemy takes turns its crank one note further through Pop Goes the Weasel. Whoever's step is Pop gets the monkey inside.",
        ),
        Move::new(
            "LIGHTS OUT",
            "Claps once, and the light goes out. In the dark all enemies jump on the monkey, but they only get hold of each other, or, all alone, of a tent. Second clap, light on: the monkey sits far away.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(in_its_arms, clap_trap),
        Act::Foe(without_a_peel, monkey_business),
        Act::Foe(within_four, pop_goes_the),
        Act::Own(far_corners, lights_out),
    ])
    .walk(Slot::Low, Walk::STILL),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The banana peel of MONKEY BUSINESS.
    Peel {
        /// Under whom it is stuck.
        on: u8,
        /// For how many more turns of that one.
        left: u8,
    },
    /// The jack-in-the-box of POP GOES THE...
    Jack {
        /// Where it stands.
        at: u8,
        /// How many notes it has played.
        notes: u8,
        /// How many turns the Drums have had since.
        turns: u8,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Peel { on, .. } => Some(on.into()),
            Own::Jack { .. } => None,
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Jack { at, .. } => Squares::just(at.into()),
            Own::Peel { .. } => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Jack { at, notes, turns } = *self else {
            return None;
        };
        let now = to(at.into()) as u8;
        (now != at).then_some(Own::Jack { at: now, notes, turns }.into())
    }

    /// Its special slips on the peel: it `slips` on the big beat and is down a beat later.
    fn spoils(&self, fight: &mut Fight, it: It, who: usize, slot: Slot, _: Aim) -> bool {
        match *self {
            Own::Peel { on, .. } if usize::from(on) == who && slot.special() => {
                fight.does(it, say("slips").on(who).at(fight.at(who)));
                fight.later(1.0, |fight| {
                    fight.bites(it, who, 0.5);
                    fight.end(it);
                });
                true
            }
            _ => false,
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Jack { at, notes, turns } = *self else { return };
        if who != it.by {
            return;
        }
        fight.becomes(
            it,
            Own::Jack {
                at,
                notes,
                turns: turns + 1,
            },
        );
        // (nobody has dared to move: it has waited long enough)
        if turns + 1 == PATIENCE
            && let Some(foe) = fight.near_to(it.by, at.into(), FAR).first()
        {
            pops(fight, it, foe);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Peel { on, left } if usize::from(on) == who => {
                if left > 1 {
                    fight.becomes(it, Own::Peel { on, left: left - 1 });
                } else {
                    fight.end(it);
                }
            }
            _ => {}
        }
    }

    /// Every step of an enemy is a `note` (n: which one), and the last one is Pop.
    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, _: At, how: How) {
        let Own::Jack { at, notes, turns } = *self else { return };
        if how != How::Step || !fight.against(it.by, who) {
            return;
        }
        let notes = notes + 1;
        if notes == POP {
            pops(fight, it, who);
            return;
        }
        fight.becomes(it, Own::Jack { at, notes, turns });
        fight.does(it, say("note").on(who).n(notes.into()));
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match *self {
            Own::Peel { left, .. } => 0.3 + 0.25 * f64::from(left),
            Own::Jack { notes, .. } => 0.6 + 0.1 * f64::from(notes),
        }
    }
}

// ---- Clap trap

/// How far its arms reach.
const ARMS: u8 = 3;

fn in_its_arms(fight: &Fight, me: usize) -> Heads {
    fight.near(me, ARMS)
}

/// Tells of the `clap`: whom it has got and where, and what in its other hand. n is 2 for a second one, whom it names too with
/// its square, 1 for something that stands on the stage, with its square, and 0 for a tent.
fn clap_trap(fight: &mut Fight, me: usize, foe: usize) {
    let from = fight.at(me);
    let second = fight.near(me, ARMS).only(|v| v != foe).first();
    let about = fight.stood.shut.both(fight.round_about(from, ARMS));
    let thing = best_of(about, |q| -fight.straight(q, from));
    // (whatever is nearer, and of two as near the one it hurts too)
    let second = second.filter(|&v| thing.is_none_or(|q| fight.apart(me, v) <= fight.dist(from, q)));
    let clap = say("clap").on(foe).at(fight.at(foe));
    if let Some(other) = second {
        fight.tell(me, clap.on(other).at(fight.at(other)).n(2.0));
        fight.hit(me, foe, 0.7);
        fight.hit(me, other, 0.7);
        return;
    }
    fight.tell(me, clap.all(thing).n(f64::from(u8::from(thing.is_some()))));
    fight.hit(me, foe, 1.0);
}

// ---- MONKEY BUSINESS

/// For how many turns of whom it sticks to a peel is slippery.
const SLIPPERY: u8 = 3;

/// Whether `own` is something of the kind that `which` picks.
fn is(own: &All, which: fn(&Own) -> bool) -> bool {
    matches!(own, All::Drums(own) if which(own))
}

fn without_a_peel(fight: &Fight, me: usize) -> Heads {
    let has_one = |v: usize| {
        let its = |own: &All| matches!(own, All::Drums(Own::Peel { on, .. }) if usize::from(*on) == v);
        fight.stays_of(me).any(|(_, own)| its(&own))
    };
    fight.near(me, 4).only(|v| !has_one(v))
}

/// The `peel` comes with the square it is thrown from.
fn monkey_business(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && is(own, |o| matches!(o, Own::Peel { .. })));
    fight.hit(me, foe, 0.5);
    let own = Own::Peel {
        on: foe as u8,
        left: SLIPPERY,
    };
    fight.comes_to_stay(me, own, Span::Open, say("peel").at(fight.at(me)).on(foe));
}

// ---- POP GOES THE...

/// The how manieth step is Pop.
const POP: u8 = 5;
/// On the how manieth turn of the Drums it doesn't wait any longer.
const PATIENCE: u8 = 2;

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// The `box` comes with the square it is thrown from and the one it stays on: next to whose head it bounces off, beside it if
/// there is room, and not in everybody's way on a bridge.
fn pop_goes_the(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && is(own, |o| matches!(o, Own::Jack { .. })));
    let (from, on) = (fight.at(me), fight.at(foe));
    fight.hit(me, foe, 0.5);
    let stage = &fight.field.stage;
    let worth = |q: At| {
        let (s, t) = (stage.sq[q], stage.sq[on]);
        let (bridge, row) = (stage.map.bridge(s), s.r != t.r);
        0.1 * fight.straight(q, from) - 3.0 * f64::from(u8::from(bridge)) - f64::from(u8::from(row))
    };
    let near = best_of(fight.spots(on, 1), worth);
    let place = near.or_else(|| best_of(fight.spots(on, FAR), |q| -fight.straight(q, on)));
    let Some(q) = place else { return };
    let own = Own::Jack {
        at: q as u8,
        notes: 0,
        turns: 0,
    };
    fight.comes_to_stay(me, own, Span::Open, say("box").at(from).at(q).on(foe));
}

/// The monkey in the box `it` claps `who`, whose walk is over, and that was the box. Tells of the `pop`: whom, and where.
fn pops(fight: &mut Fight, it: It, who: usize) {
    fight.does(it, say("pop").on(who).at(fight.at(who)));
    fight.halt(who);
    fight.bites(it, who, 1.4);
    fight.end(it);
}

// ---- LIGHTS OUT

/// When the monkey is away from where it sat, and when they jump there.
const SNEAKS: f64 = -2.5;
const JUMP: f64 = -2.0;

/// The free squares furthest from where it sits now.
fn far_corners(fight: &Fight, me: usize) -> Vec<Aim> {
    let from = fight.at(me);
    let mut free: Vec<At> = fight.spots(from, FAR).collect();
    free.sort_by(|&a, &b| fight.straight(b, from).total_cmp(&fight.straight(a, from)));
    free.into_iter().take(6).map(Aim::Square).collect()
}

/// Tells of the `dark`: the square they all jump to, the one the monkey is on when the light is back, and who jumps.
fn lights_out(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Square(corner) = aim else { return };
    let (spot, foes) = (fight.at(me), fight.foes(me));
    fight.tell(me, say("dark").at(spot).at(corner).whom(foes));
    fight.later(SNEAKS, |fight| fight.send(me, corner, Way::AT_ONCE));
    // (who stands too firmly, or behind a fence, gets its share where it is)
    let comes = |fight: &Fight, v: usize| !fight.of(v).dug && !fight.parted(fight.at(v), spot);
    let jump = foes
        .only(|v| comes(fight, v))
        .sorted_by(|v| fight.dist(fight.at(v), spot));
    let all: Vec<_> = jump.into_iter().map(|v| (v, spot, Way::flies(0.5, 0.6))).collect();
    fight.later(JUMP, |fight| fight.send_all(&all));
    let share = if foes.len() == 1 { 2.5 } else { 1.5 };
    for v in foes {
        fight.hit(me, v, share);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::{Play, What};

    /// The numbers of everything that is told by `name`.
    fn told(fight: &Fight, name: &str) -> Vec<f64> {
        let its = |e: &crate::record::Event| match &e.what {
            What::Does { name: n, n: k, .. } if n == name => Some(*k),
            _ => None,
        };
        log(fight).iter().filter_map(its).collect()
    }

    /// What the first hit of the Drums took off `v`, in average hits.
    fn share(fight: &Fight, v: usize) -> f64 {
        f64::from(losses(fight, v)[0].1) / (fight.field.average * fight.field.strength[0])
    }

    #[test]
    fn it_claps_whatever_it_gets_hold_of() {
        // One alone and a tent.
        let mut fight = on_stage(&[("DRUMS", (0, 3)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        let alone = share(&fight, 1);
        assert_eq!(told(&fight, "clap"), [0.0]);
        // Two of them.
        let who = [("DRUMS", (3, 3)), ("OBOE", (3, 6)), ("TUBA", (0, 3)), ("HARP", (5, 3))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        assert!(share(&fight, 2) < 0.9 * alone && told(&fight, "clap") == [2.0]);
        // Something that stands about.
        let mut fight = on_stage(&[("FLUTE", (0, 3)), ("DRUMS", (3, 1))]);
        let basket = q(&fight, 2, 2);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Square(basket));
        turn(&mut fight, 1, &[], Some((Slot::Ability, Aim::Foe(0))));
        assert_eq!((told(&fight, "clap"), losses(&fight, 0).len()), (vec![1.0], 1));
    }

    #[test]
    fn a_special_slips_on_the_peel_and_an_ability_does_not() {
        let mut fight = on_stage(&[("DRUMS", (0, 3)), ("EUPHONIUM", (4, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(1));
        assert!(!fight.act(0, Slot::Lv2).aims(&fight, 0).contains(&Aim::Foe(1)));
        let hit = turn(&mut fight, 1, &[], Some((Slot::Ability, Aim::Foe(0))));
        assert_eq!((hit, losses(&fight, 0).len()), (Play::Move(Slot::Ability), 1));
        let slips = turn(&mut fight, 1, &[], Some((Slot::Low, Aim::Foe(0))));
        assert_eq!((slips, losses(&fight, 0).len()), (Play::Spoilt(Slot::Low), 1));
        assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (2, 0));
        // The next one goes well.
        let plays = turn(&mut fight, 1, &[], Some((Slot::Low, Aim::Foe(0))));
        assert_eq!(plays, Play::Move(Slot::Low));
    }

    #[test]
    fn a_peel_dries_up_after_three_turns() {
        let mut fight = on_stage(&[("DRUMS", (0, 3)), ("TUBA", (4, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(1));
        for left in [1, 1, 0] {
            walks(&mut fight, 1, &[]);
            assert_eq!(fight.stays.len(), left);
        }
    }

    #[test]
    fn the_fifth_step_of_the_enemies_is_pop() {
        let who = [("DRUMS", (0, 3)), ("OBOE", (0, 6)), ("TUBA", (3, 3)), ("HARP", (6, 0))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert_eq!((losses(&fight, 2).len(), fight.stood.shut.many()), (1, 1));
        walks(&mut fight, 1, &[(1, 6), (2, 6), (3, 6)]);
        assert!(told(&fight, "note").is_empty(), "friends may walk as they like");
        walks(&mut fight, 2, &[(3, 4), (3, 5), (4, 5)]);
        assert_eq!(told(&fight, "note"), [1.0, 2.0, 3.0]);
        walks(&mut fight, 3, &[(6, 1), (6, 2), (6, 3)]);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        assert_eq!((sq(&fight, 3), fight.stays.len()), ((6, 2), 0), "and its walk is over");
    }

    #[test]
    fn a_box_that_nobody_winds_jumps_by_itself() {
        let mut fight = on_stage(&[("DRUMS", (0, 3)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(1));
        for hits in [1, 2] {
            walks(&mut fight, 1, &[]);
            walks(&mut fight, 0, &[]);
            assert_eq!(losses(&fight, 1).len(), hits);
        }
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn in_the_dark_they_only_get_hold_of_each_other() {
        let who = [("DRUMS", (1, 1)), ("OBOE", (0, 6)), ("TUBA", (5, 3)), ("HARP", (6, 6))];
        let mut fight = on_stage(&who);
        let corner = q(&fight, 6, 5);
        play_at(&mut fight, 0, Slot::Low, Aim::Square(corner));
        assert_eq!((sq(&fight, 0), sq(&fight, 2)), ((6, 5), (1, 1)));
        assert_eq!(fight.apart(2, 3), 1, "in one heap");
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        assert!(fight.near(0, 3).is_empty(), "and nobody is near the monkey");
        // All alone it gets hold of a tent, and that is worse.
        let one = share(&fight, 2);
        let mut fight = on_stage(&[("DRUMS", (3, 3)), ("TUBA", (3, 0))]);
        play(&mut fight, 0, Slot::Low);
        assert!(share(&fight, 1) > 1.3 * one);
    }
}
