//! Euphonium, the little army: A gunner who always misses twice, with the bravest little marchers in the world.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "EUPHONIUM",
    size: Size::Medium,
    reach: 5,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Bell mortar",
            "Three shells at an enemy 2 to 5 squares away, over heads, gaps and walls: one on the square in front of it, one on the square behind it, one right on it. Enemies on those squares are hit too.",
        ),
        Move::new(
            "MARCHING ORDERS",
            "One marcher jumps out and marches off on his own, a square on every beat, also during other fighters' turns, always to the nearest enemy and right over its head. After three heads he salutes and is gone.",
        ),
        Move::new(
            "IDENTITY CRISIS",
            "Shoots a bomb straight up over its own head. Just before it comes down, the Euphonium and one enemy anywhere on the stage change places. The bomb hits that enemy, and enemies next to it get half.",
        ),
        Move::new(
            "NOT A TUBA",
            "A big wooden tuba on wheels rolls up beside any enemy and opens. Marchers climb out, stand on every free square round that enemy, up to eight, and all drum on it at once. More room, more marchers.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(in_range, bell_mortar),
        Act::All(anybody, marching_orders),
        Act::Foe(movable, identity_crisis),
        Act::Foe(with_room, not_a_tuba),
    ])
    .walk(Slot::Lv3, Walk::STILL)
    // (its first shell lands two beats early)
    .lead(|slot, _| if slot == Slot::Ability { 2.0 } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The marcher of MARCHING ORDERS.
    Marcher(Marcher),
}

impl Lasts for Own {
    fn beat(&self, fight: &mut Fight, it: It, _: usize, _: u8) {
        let Own::Marcher(m) = *self;
        march(fight, it, m);
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Marcher(m) = *self;
        let (at, from) = (to(m.at.into()) as u8, to(m.from.into()) as u8);
        (at != m.at).then_some(Own::Marcher(Marcher { at, from, ..m }).into())
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        let Own::Marcher(m) = self;
        0.45 * f64::from(HEADS_EACH - m.heads)
    }
}

// ---- Bell mortar

fn in_range(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5).only(|v| fight.apart(me, v) >= 2)
}

/// Tells of `aim` (from where to where it shoots) and of every `shell` as it lands: n is 0 for the one in front of the
/// enemy, 1 for the one behind it and 2 for the one on it, and it has no square when it falls into a gap.
fn bell_mortar(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on) = (fight.at(me), fight.at(foe));
    let back = fight.toward(foe, me);
    fight.tell(me, say("aim").at(from).at(on).on(foe));
    for (n, dir, beats) in [(0.0, back, -2.0), (1.0, back.turned(4), -1.0)] {
        fight.later(beats, |fight| {
            let q = fight.field.stage.step(on, dir);
            fight.tell(me, say("shell").on(foe).all(q).n(n));
            if let Some(q) = q {
                fight.hit_on(me, Squares::just(q), 0.5);
            }
        });
    }
    fight.tell(me, say("shell").on(foe).at(on).n(2.0));
    fight.hit(me, foe, 1.0);
}

// ---- MARCHING ORDERS

/// Over how many heads a marcher walks.
const HEADS_EACH: u8 = 3;

/// A little bandsman on his way.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Marcher {
    /// Where he is.
    at: u8,
    /// The square he came from.
    from: u8,
    /// How many heads he has walked over.
    heads: u8,
    /// The last one he walked over.
    last: Option<u8>,
}

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

/// He is out on the first beat of the turn and marches on all the others: `marcher` comes where the Euphonium stood then, and
/// see [`march`].
fn marching_orders(fight: &mut Fight, me: usize) {
    let start = usize::from(fight.now.start);
    let m = Marcher {
        at: start as u8,
        from: start as u8,
        heads: 0,
        last: None,
    };
    let mut he = None;
    fight.later(-3.5, |fight| {
        he = Some(fight.comes_to_stay(me, Own::Marcher(m), Span::Rounds(2), say("marcher").at(start)));
    });
    let Some(he) = he else { return };
    // (from the big beat on he goes by himself, but not in a head, where no time goes by)
    for beat in 1..=if fight.is_real() { 3 } else { 4 } {
        fight.later(f64::from(beat) - 4.0, |fight| {
            if let Some(m) = marcher(fight, he) {
                march(fight, he, m);
            }
        });
    }
}

/// The marcher `it` as he is now.
fn marcher(fight: &Fight, it: It) -> Option<Marcher> {
    let its = fight.stays_of(it.by).find(|s| s.0 == it);
    its.and_then(|(_, own)| match own {
        crate::fighters::Own::Euphonium(Own::Marcher(m)) => Some(m),
        _ => None,
    })
}

/// One beat of his march, a square over the floor to the nearest enemy, but not to the one he has just walked over if there
/// is another one. Tells of a `step` (from where, to where; n is 0 on the floor, 1 on the head of whom it names, and 2 when
/// he marks time) and of his `salute` on the head of the last one.
fn march(fight: &mut Fight, it: It, mut m: Marcher) {
    let from = usize::from(m.at);
    let under_him = |v: usize| fight.body(v).has(from);
    let body = |some: Heads| some.into_iter().fold(Squares::NONE, |all, v| all.and(fight.body(v)));
    let foes = fight.foes(it.by);
    let (last, others) = (
        foes.only(|v| m.last == Some(v as u8)),
        foes.only(|v| m.last != Some(v as u8)),
    );
    let goal = if others.is_empty() { last } else { others };
    let next = if others.into_iter().any(under_him) {
        // (somebody has just come to where he is)
        Some(from)
    } else if goal.into_iter().any(under_him) {
        // (down the other side of the only one, and then he turns on his heel)
        let stage = &fight.field.stage;
        let on = stage.dir_to(m.from.into(), from);
        best_of(fight.spots(from, 1), |t| -f64::from(stage.dir_to(from, t).apart(on)))
    } else {
        let round = |avoid| fight.next_on_way(from, body(goal), avoid);
        let way = round(body(fight.mates(it.by)).and(body(last).without(body(goal))));
        way.or_else(|| round(Squares::NONE))
    };
    let Some(to) = next else {
        fight.does(it, say("step").at(from).at(from).n(2.0));
        return;
    };
    let head = goal.into_iter().find(|&v| fight.body(v).has(to));
    (m.from, m.at) = (from as u8, to as u8);
    if let Some(v) = head {
        (m.heads, m.last) = (m.heads + 1, Some(v as u8));
    }
    fight.becomes(it, Own::Marcher(m));
    let step = say("step").at(from).at(to);
    let Some(v) = head else {
        fight.does(it, step);
        return;
    };
    fight.does(it, step.on(v).n(1.0));
    fight.bites(it, v, 0.5);
    if m.heads == HEADS_EACH {
        fight.does(it, say("salute").at(to));
        fight.end(it);
    }
}

// ---- IDENTITY CRISIS

fn movable(fight: &Fight, me: usize) -> Heads {
    match fight.of(me).dug {
        true => Heads::new(),
        false => fight.foes(me).only(|v| !fight.of(v).dug),
    }
}

/// Tells of the `bomb` (over which square, and with whom it is going to change places) and of its `blast`.
fn identity_crisis(fight: &mut Fight, me: usize, foe: usize) {
    let (mine, its) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("bomb").at(mine).on(foe));
    fight.later(-0.5, |fight| {
        fight.send_all(&[(me, its, Way::AT_ONCE), (foe, mine, Way::AT_ONCE)]);
    });
    fight.tell(me, say("blast").at(mine));
    let beside = fight.near_to(me, mine, 1).only(|v| v != foe);
    fight.hit(me, foe, 1.7);
    for v in beside {
        fight.hit(me, v, 0.7);
    }
}

// ---- NOT A TUBA

fn with_room(fight: &Fight, me: usize) -> Heads {
    fight.foes(me).only(|v| !fight.spots(fight.at(v), 1).none())
}

/// Tells of the `tuba`: the square it stops on, then those where the marchers stand, and round whom.
fn not_a_tuba(fight: &mut Fight, me: usize, foe: usize) {
    let on = fight.at(foe);
    let round = fight.spots(on, 1);
    let stop = fight.beside(on, fight.at(me)).unwrap_or(on);
    fight.tell(me, say("tuba").on(foe).at(stop).all(round).n(round.many() as f64));
    fight.hit(me, foe, 0.4 * round.many() as f64);
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn two_shells_miss_and_the_third_one_sits() {
        let who = [
            ("EUPHONIUM", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (4, 3)),
            ("HARP", (5, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        let (on, behind) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((on.len(), behind.len()), (1, 1));
        assert!(on[0].1 > behind[0].1);
    }

    #[test]
    fn a_marcher_walks_over_three_heads() {
        let who = [
            ("EUPHONIUM", (0, 0)),
            ("FLUTE", (0, 6)),
            ("TUBA", (2, 0)),
            ("HARP", (6, 0)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv2);
        // (out, on the Tuba's head, and two squares on by the big beat)
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 0));
        // Two more, and he is on the Harp; then it is a long way back.
        walks(&mut fight, 2, &[]);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 1, &[]);
        assert_eq!((losses(&fight, 2).len(), fight.stays.len()), (2, 0), "he has saluted");
    }

    #[test]
    fn with_one_enemy_he_turns_on_his_heel() {
        let mut fight = on_stage(&[("EUPHONIUM", (0, 0)), ("TUBA", (1, 0))]);
        play(&mut fight, 0, Slot::Lv2);
        assert_eq!(losses(&fight, 1).len(), 2, "on it, off, on it again, off");
    }

    #[test]
    fn it_bombs_its_own_square_and_somebody_else_stands_there() {
        let who = [
            ("EUPHONIUM", (0, 0)),
            ("FLUTE", (6, 6)),
            ("TUBA", (5, 5)),
            ("HARP", (1, 1)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert_eq!((sq(&fight, 0), sq(&fight, 2)), ((5, 5), (0, 0)));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
    }

    #[test]
    fn more_room_more_marchers() {
        let mut fight = on_stage(&[("EUPHONIUM", (3, 6)), ("TUBA", (0, 0))]);
        play(&mut fight, 0, Slot::Low);
        let corner = losses(&fight, 1)[0].1;
        let mut fight = on_stage(&[("EUPHONIUM", (3, 6)), ("TUBA", (3, 3))]);
        play(&mut fight, 0, Slot::Low);
        assert!(losses(&fight, 1)[0].1 > 2 * corner);
    }
}
