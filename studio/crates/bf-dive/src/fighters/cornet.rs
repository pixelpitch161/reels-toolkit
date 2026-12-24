//! Cornet, the hustler: The fastest hands on the stage: the floor, the hats, even you, nothing stays where it was.

use super::prelude::*;
use crate::tape::CARD;

pub(crate) const KIT: Kit = Kit {
    key: "CORNET",
    size: Size::Light,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Plunger",
            "Sticks a plunger on the square under a fighter up to 3 squares away, lifts square and fighter and slams them down in place of any square next to it. The two squares change places, with whoever stands on them.",
        ),
        Move::new(
            "PASS THE HAT",
            "Its derby hops from enemy to enemy, three hops of up to 4 squares. Everybody it lands on has to pay in some health, as gold coins. On the big beat it tips them all out over the last one.",
        ),
        Move::new(
            "DERBY HAT",
            "Three derby hats drop round an enemy up to 3 squares away; one hides the Cornet. They swap places and it has to guess: always wrong, a plunger jumps out. The first attack on the hidden Cornet goes wrong too.",
        ),
        Move::new(
            "STOP-TIME",
            "The band stops and everybody else freezes. The Cornet alone walks up to 6 squares and leaves five plungers hanging in the air, aimed at the enemies it passes. When the band comes back in, all five hit at once.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Own(for_the_plunger, plunger),
        Act::Foe(within_four, pass_the_hat),
        Act::Foe(to_be_fooled, derby_hat),
        Act::All(passes_somebody, stop_time),
    ])
    .walk(Slot::Lv2, Walk::STILL)
    .walk(Slot::Lv3, Walk::STILL)
    .walk(Slot::Low, Walk::far(6))
    // (the plunger sticks two beats before the big one)
    .lead(|slot, _| if slot == Slot::Ability { 2.0 } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The two hats of DERBY HAT: one over the Cornet, wherever that stands, and an empty one.
    Hats {
        /// Where the empty one stands.
        empty: u8,
        /// Whose attack went wrong, and in which turn.
        fooled: Option<(u8, u16)>,
        /// How many beats after the big one its last hit came.
        late: f64,
    },
}

impl Lasts for Own {
    fn stands(&self, _: &Fight, _: It) -> Squares {
        let Own::Hats { empty, .. } = *self;
        Squares::just(empty.into())
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Hats { empty, fooled, late } = *self;
        let new = Own::Hats {
            empty: to(empty.into()) as u8,
            fooled,
            late,
        };
        (to(empty.into()) != usize::from(empty)).then_some(new.into())
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if who == it.by {
            fight.end(it);
        }
    }

    fn blow(&self, fight: &mut Fight, it: It, blow: &mut Blow) {
        let Own::Hats { empty, fooled, late } = *self;
        // (a brain doesn't know which hat is the empty one, either)
        if blow.foe != it.by || !fight.against(it.by, blow.me) || !fight.is_real() {
            return;
        }
        // the whole attack of the first one, however many hits it has
        let now = (blow.me as u8, fight.now.sn);
        if fooled.is_some_and(|f| f != now) {
            return;
        }
        blow.d = 0.0;
        // (its hits may come over the end of the turn; the hats are gone by then)
        let after = since_the_hit(fight);
        if fooled.is_none() {
            // (the hat they hit was the empty one all along)
            let wrong = say("wrong").on(blow.me).at(fight.at(it.by)).at(empty.into());
            let last = if after < -1.0 { -3.0 } else { LAST_HIT };
            fight.later((last - after).min(0.0), |fight| fight.does(it, wrong));
        }
        let own = Own::Hats {
            empty,
            fooled: Some(now),
            late: late.max(after).min(LAST_HIT),
        };
        fight.becomes(it, own);
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, _: usize) {
        let Own::Hats { empty, fooled, late } = *self;
        if fooled.is_some() {
            // (a turn somebody misses takes no time: the next one starts right away)
            let missed = since_the_hit(fight) < -1.0;
            let last = if missed { 0.0 } else { (late + OUT_OF_IT).min(0.95) };
            let last = fight.still_moves(it.by).max(last);
            fight.later(last, |fight| {
                fight.end(it);
                fight.send(it.by, empty.into(), Way::AT_ONCE);
            });
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        0.75
    }
}

/// How many beats after the big one of this turn the log is just now.
fn since_the_hit(fight: &Fight) -> f64 {
    fight.tape.as_ref().map_or(0.0, |t| t.beat() - CARD - fight.now.hit)
}

/// How long after an attack that went wrong it comes out of the other hat, in beats: before the next turn starts.
const OUT_OF_IT: f64 = 0.75;
const LAST_HIT: f64 = 0.4;

// ---- Plunger

/// Everybody within three squares, and every square next to it that can come in its place: a piece of floor with nobody of its
/// own side on it.
fn for_the_plunger(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 3) {
        let q = fight.at(foe);
        let there = Dir::ALL.into_iter().filter_map(|dir| fight.step(q, dir));
        let other = |&t: &At| !fight.shut(t) && fight.who(t).is_none_or(|v| v != foe && fight.against(me, v));
        aims.extend(there.filter(other).map(|t| Aim::At(foe, t)));
    }
    aims
}

/// Both squares go with everything on them. Tells which square is `lifted` and to where, who is on it, and who is on the
/// other one.
fn plunger(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, to) = aim else { return };
    let from = fight.at(foe);
    let other = fight.who(to).filter(|&v| v != foe);
    let whom = [foe].into_iter().chain(other).collect();
    fight.tell(me, say("lifted").at(from).at(to).whom(whom));
    fight.carry(&[(from, to), (to, from)], Way::AT_ONCE);
    fight.hit(me, foe, 1.0);
    if let Some(v) = other {
        fight.hit(me, v, 0.5);
    }
}

// ---- PASS THE HAT

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Where the hat hops from `at`: to the nearest one that hasn't paid yet, else to one that has, but not twice on the same head
/// if there is another one.
fn hops_on(fight: &Fight, me: usize, at: At, paid: Heads) -> Option<usize> {
    let near = fight.near_to(me, at, 4);
    let new = near.only(|v| !paid.has(v)).first();
    let other = near.only(|v| paid.last() != Some(v)).first();
    new.or(other).or(near.first())
}

/// A hop on each of the first three beats, and on the big one it tips over. Tells of the way of the `hat`: the squares it hops
/// to and who pays there, the first square being the one it comes from; and whom it `tips` everything over.
fn pass_the_hat(fight: &mut Fight, me: usize, first: usize) {
    let mut at = fight.at(me);
    let (mut way, mut paid) = (say("hat").at(at), Heads::new());
    let mut next = Some(first);
    for beat in [-3.0, -2.0, -1.0] {
        let Some(foe) = next else { break };
        at = fight.at(foe);
        way = way.at(at);
        paid.push(foe);
        fight.later(beat, |fight| {
            fight.hit(me, foe, 0.2);
        });
        next = hops_on(fight, me, at, paid);
    }
    fight.tell(me, way.whom(paid));
    let last = paid.last().filter(|&v| fight.alive(v)).or(next);
    if let Some(last) = last {
        fight.tell(me, say("tips").on(last).at(fight.at(last)));
        fight.hit(me, last, 0.9);
    }
}

// ---- DERBY HAT

/// Three squares for the hats round `foe`, as far from each other as they get: the one the Cornet hides on first, and last the
/// one that is lifted.
fn round_it(fight: &Fight, me: usize, foe: usize) -> Option<[At; 3]> {
    let (q, from) = (fight.at(foe), fight.at(me));
    let stands_there = |r: u8| Some(from).filter(|_| fight.dist(q, from) <= r);
    let mut free: Vec<At> = fight.spots(q, 1).chain(stands_there(1)).collect();
    if free.len() < 3 {
        free = fight.spots(q, 2).chain(stands_there(2)).collect();
    }
    // (a hat right in front of somebody hides it)
    let hides = |t: At| {
        if fight.field.stage.dir_to(q, t) == Dir(2) {
            1.0
        } else {
            0.0
        }
    };
    let mut best: Option<([At; 3], f64)> = None;
    for (i, &a) in free.iter().enumerate() {
        for (j, &b) in free.iter().enumerate().skip(i + 1) {
            for &c in &free[j + 1..] {
                let round = fight.straight(a, b).min(fight.straight(b, c)).min(fight.straight(a, c));
                let near = fight.straight(a, q) + fight.straight(b, q) + fight.straight(c, q);
                let worth = round - 0.2 * near - hides(a) - hides(b) - hides(c);
                if best.is_none_or(|(_, most)| worth > most) {
                    best = Some(([a, b, c], worth));
                }
            }
        }
    }
    let (mut all, _) = best?;
    // it hides where the others are farthest away
    let near = |t: At| {
        fight
            .foes(me)
            .into_iter()
            .filter(|&v| v != foe)
            .map(|v| fight.dist(t, fight.at(v)))
            .min()
    };
    all.sort_by_key(|&t| std::cmp::Reverse(near(t)));
    Some(all)
}

fn to_be_fooled(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3).only(|foe| round_it(fight, me, foe).is_some())
}

/// Tells of the three `hats`: where the Cornet stood, where the hats end up (its own one first, last the one that is lifted), and
/// who has to guess. Two `hats` stay.
fn derby_hat(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::Cornet(Own::Hats { .. })));
    let Some([mine, empty, lifted]) = round_it(fight, me, foe) else {
        return;
    };
    fight.tell(
        me,
        say("guess")
            .at(fight.at(me))
            .all([mine, empty, lifted])
            .at(fight.at(foe))
            .on(foe),
    );
    fight.hit(me, foe, 1.0);
    if !fight.alive(me) {
        return;
    }
    fight.send(me, mine, Way::AT_ONCE);
    let own = Own::Hats {
        empty: empty as u8,
        fooled: None,
        late: 0.0,
    };
    fight.comes_to_stay(me, own, Span::Open, say("hats").at(fight.at(me)).at(empty).on(foe));
}

// ---- STOP-TIME

/// Every square of its walk, the one it comes from first.
fn its_way(fight: &Fight, me: usize) -> Row {
    let steps = usize::from(fight.now.steps);
    if steps == 0 {
        return [fight.at(me)].into_iter().collect();
    }
    let path = fight.now.path.into_iter().take(steps);
    [usize::from(fight.now.start)].into_iter().chain(path).collect()
}

/// Everybody it passes within two squares, the first one first.
fn passed(fight: &Fight, me: usize) -> Heads {
    let mut all = Heads::new();
    for q in its_way(fight, me) {
        for foe in fight.near_to(me, q, 2) {
            if !all.has(foe) {
                all.push(foe);
            }
        }
    }
    all
}

fn passes_somebody(fight: &Fight, me: usize) -> bool {
    !passed(fight, me).is_empty()
}

/// Five hits, shared out in the order it has passed them. Tells of the `plungers`: whom each is for.
fn stop_time(fight: &mut Fight, me: usize) {
    let all = passed(fight, me);
    let mut whom = Heads::new();
    for i in 0..5 {
        let standing = all.only(|v| fight.alive(v));
        let Some(foe) = standing.get(i * standing.len() / 5) else {
            break;
        };
        whom.push(foe);
        fight.hit(me, foe, 0.5);
    }
    fight.tell(me, say("plungers").whom(whom).all(its_way(fight, me)));
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    #[test]
    fn a_plunger_changes_the_floor() {
        let mut fight = on_stage(&[
            ("CORNET", (1, 3)),
            ("TUBA", (0, 0)),
            ("FLUTE", (3, 3)),
            ("PICCOLO", (4, 3)),
        ]);
        let to = q(&fight, 4, 3);
        play_at(&mut fight, 0, Slot::Ability, Aim::At(2, to));
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((4, 3), (3, 3)));
        let (one, other) = (losses(&fight, 2)[0].1, losses(&fight, 3)[0].1);
        assert!(one > other && other > 0, "{one} and {other}");
        assert!(
            !fight
                .act(0, Slot::Ability)
                .aims(&fight, 0)
                .contains(&Aim::At(3, fight.at(0)))
        );
    }

    #[test]
    fn everybody_pays_and_the_last_one_gets_it_all() {
        let mut fight = on_stage(&[
            ("CORNET", (0, 3)),
            ("TUBA", (0, 0)),
            ("FLUTE", (3, 3)),
            ("PICCOLO", (5, 3)),
        ]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!(
            (losses(&fight, 2).len(), losses(&fight, 3).len()),
            (3, 1),
            "Flute, Piccolo, Flute, and all of it"
        );
        let mut fight = on_stage(&[("CORNET", (0, 3)), ("FLUTE", (3, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        assert_eq!(losses(&fight, 1).len(), 4, "one alone pays three times");
    }

    #[test]
    fn the_first_guess_is_wrong_and_so_is_the_first_attack() {
        let mut fight = on_stage(&[("CORNET", (1, 3)), ("FLUTE", (3, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!(losses(&fight, 1).len(), 1);
        assert_eq!(fight.apart(0, 1), 1, "it hides beside it");
        let empty = |fight: &Fight| {
            fight.stays_of(0).find_map(|(_, own)| match own {
                All::Cornet(Own::Hats { empty, .. }) => Some(usize::from(empty)),
                _ => None,
            })
        };
        let other = empty(&fight).expect("an empty hat");
        assert!(!fight.free(other));
        // the next one to hit it finds nothing there, twice in one attack
        let hp = fight.hp(0);
        fight.now.sn += 1;
        fight.hit(1, 0, 1.0);
        fight.hit(1, 0, 0.5);
        assert_eq!(fight.hp(0), hp);
        fight.end_turn(1);
        assert_eq!(
            (fight.at(0), empty(&fight)),
            (other, None),
            "it was under the other one"
        );
        fight.hit(1, 0, 1.0);
        assert!(fight.hp(0) < hp);
    }

    #[test]
    fn the_hats_go_when_it_moves_again() {
        let mut fight = on_stage(&[("CORNET", (1, 3)), ("FLUTE", (3, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        walks(&mut fight, 1, &[]);
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn five_plungers_for_everybody_it_passes() {
        let mut fight = on_stage(&[
            ("CORNET", (0, 2)),
            ("TUBA", (0, 0)),
            ("FLUTE", (2, 4)),
            ("PICCOLO", (6, 4)),
        ]);
        let way = [(1, 2), (2, 2), (3, 2), (4, 2), (5, 2), (6, 1)];
        assert_eq!(
            turn(&mut fight, 0, &way, Some((Slot::Low, Aim::All))),
            Play::Move(Slot::Low)
        );
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (3, 2));
    }
}
