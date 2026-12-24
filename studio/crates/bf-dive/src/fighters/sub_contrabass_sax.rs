//! Sub-Contrabass Sax, the biggest and slowest: Everybody sees it coming, for ages, and it still lands on them.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SUB-CONTRABASS SAX",
    size: Size::Heavy,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Topple",
            "It walks one square at most. Then it falls over like a tree, 3 squares long, in any direction, even across a gap. Every enemy under it is hit, and it gets up where its top came down.",
        ),
        Move::new(
            "ASSEMBLY REQUIRED",
            "The plan of a giant sax, 3 by 3 squares, lights up under any enemy. Now and on every turn a part drops onto an enemy there. The fifth finishes it: it plays one note and collapses on its neighbours.",
        ),
        Move::new(
            "SNAIL MAIL",
            "Hits an enemy up to 4 squares away and sits a snail down beside it. That enemy's next hit goes by snail: the snail carries it, one square a turn, to the square it was aimed at.",
        ),
        Move::new(
            "164 YEARS",
            "164 years pass on one beat, for every enemy on the stage. It takes a hard hit, and it is old now: on its next two turns it can walk or it can hit, but not both.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Way(over_somebody, topple),
        Act::Foe(anybody, assembly_required),
        Act::Foe(within_four, snail_mail),
        Act::All(always, a_hundred_and_sixty_four_years),
    ])
    .walk(Slot::Ability, Walk::far(1))
    // (one heavy step, and then the horn needs two beats to grow and fall)
    .lead(|slot, _| if slot == Slot::Ability { 2.0 } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The plan of ASSEMBLY REQUIRED.
    Plan {
        /// Its middle.
        mid: u8,
        /// Its squares.
        at: Squares,
        /// How many parts lie on it.
        parts: u8,
    },
    /// The snail of SNAIL MAIL.
    Snail {
        /// Whose hit it waits for, or carries.
        on: u8,
        /// Where it is.
        at: u8,
        /// Where it has to go, and how hard that hit is, once it has it.
        load: Option<(u8, f32)>,
    },
    /// Somebody is 164 years older.
    Old {
        /// Who.
        on: u8,
        /// For how many more turns of its own.
        turns: u8,
        /// Whether it has walked on this one.
        walked: bool,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Snail { on, .. } | Own::Old { on, .. } => Some(on.into()),
            Own::Plan { .. } => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::Plan { mid, at, parts } => {
                let new = (to(mid.into()) as u8, at.map(to).collect());
                let (mid, at) = (new != (mid, at)).then_some(new)?;
                Some(Own::Plan { mid, at, parts }.into())
            }
            Own::Snail { on, at, load } => {
                let new = to(at.into()) as u8;
                (new != at).then_some(Own::Snail { on, at: new, load }.into())
            }
            Own::Old { .. } => None,
        }
    }

    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        if matches!(*self, Own::Old { on, .. } if usize::from(on) == who) {
            limits.either = true;
        }
    }

    fn spoils(&self, fight: &mut Fight, it: It, who: usize, slot: Slot, aim: Aim) -> bool {
        let Own::Snail { on, at, load: None } = *self else {
            return false;
        };
        let Some((to, share)) = hit_of(fight, who, slot, aim).filter(|_| usize::from(on) == who) else {
            return false;
        };
        let load = Some((to as u8, share));
        fight.becomes(it, Own::Snail { on, at, load });
        let from = fight.at(who);
        fight.does(it, say("load").on(who).at(from).at(at.into()).at(to));
        true
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, _: At, how: How) {
        if let Own::Old { on, turns, .. } = *self
            && usize::from(on) == who
            && how == How::Step
        {
            let walked = true;
            fight.becomes(it, Own::Old { on, turns, walked });
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            // (the first part comes with the move itself)
            Own::Plan { parts, .. } if it.born != fight.now.sn => {
                let last = parts + 1 >= PARTS;
                fight.later(if last { 0.15 } else { 0.3 }, |fight| next_part(fight, it, who));
            }
            Own::Snail { load: Some(_), .. } => fight.later(0.2, |fight| creeps(fight, it)),
            Own::Old { on, turns, walked } if usize::from(on) == who => {
                let left = turns.saturating_sub(1);
                let own = Own::Old {
                    on,
                    turns: left,
                    walked: false,
                };
                fight.becomes(it, own);
                if walked {
                    // (that was all it could do)
                    fight.does(it, say("puffs").on(who).n(left.into()));
                }
                if left == 0 {
                    fight.later(0.4, |fight| fight.end(it));
                }
            }
            _ => {}
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Plan { mid, at, parts } => {
                let left = f64::from(PARTS.saturating_sub(parts));
                let there = if fight.foes_on(it.by, at).is_empty() { 0.0 } else { 0.75 };
                let near = fight.near_to(it.by, mid.into(), 2).len() as f64;
                there + 0.1 * left + near * if left <= 1.0 { 0.6 } else { 0.1 }
            }
            Own::Snail { load: None, .. } => 0.8,
            Own::Snail {
                on,
                at,
                load: Some((to, share)),
            } => {
                let there = fight.who(to.into()).is_some_and(|v| fight.against(on.into(), v));
                let soon = fight.dist(at.into(), to.into()) <= 2;
                match (there, soon) {
                    (true, true) => -0.6 * f64::from(share),
                    (true, false) => -0.2 * f64::from(share),
                    _ => 0.0,
                }
            }
            Own::Old { turns, .. } => 0.45 * f64::from(turns),
        }
    }
}

// ---- Topple

/// How many squares long it is when it lies there.
const LONG: Line = Line::flies(3);

fn over_somebody(fight: &Fight, me: usize, dir: Dir) -> bool {
    !fight.in_row(me, dir, LONG).is_empty()
}

/// Tells of the `fall`: where it stood and then all squares it lies on, whom it falls on, and which way (n, as a [`Dir`]).
/// Then the ball gets to its other end.
fn topple(fight: &mut Fight, me: usize, dir: Dir) {
    let from = fight.at(me);
    let (row, under) = (fight.row(from, dir, LONG), fight.in_row(me, dir, LONG));
    fight.tell(me, say("fall").at(from).all(row).whom(under).n(f64::from(dir.0)));
    for foe in under {
        fight.hit(me, foe, 1.0);
    }
    // (as far out as there is room for it, or else next to whoever has its top on the head)
    let up = row.into_iter().filter(|&q| fight.free(q)).last().or(row.last());
    if let Some(q) = up {
        fight.later(0.5, |fight| fight.send(me, q, Way::slides(0.45)));
    }
}

// ---- ASSEMBLY REQUIRED

/// How many parts there are.
const PARTS: u8 = 5;
/// How hard one lands on somebody, and how hard the last note is.
const PART: f64 = 0.7;

fn anybody(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

/// The `plan` stays, told with its middle and its squares, and the first part lands on `foe`.
fn assembly_required(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::SubContrabassSax(Own::Plan { .. })));
    let mid = best_middle(fight, me, foe);
    let own = Own::Plan {
        mid: mid as u8,
        at: fight.field.within(mid, 1),
        parts: 1,
    };
    let plan = say("plan").on(foe).at(mid).all(fight.field.within(mid, 1));
    fight.comes_to_stay(me, own, Span::Open, plan);
    fight.hit(me, foe, PART);
}

/// The middle of a plan that `foe` stands on: as much of it as can be lies on the floor, other enemies stand on it too, and
/// `foe` near the middle.
fn best_middle(fight: &Fight, me: usize, foe: usize) -> At {
    let on = fight.at(foe);
    let good = |q: At| {
        let (floor, foes) = (fight.field.within(q, 1), fight.near_to(me, q, 1));
        foes.len() as f64 + 0.15 * floor.count() as f64 - 0.3 * fight.straight(q, on)
    };
    best_of(fight.field.within(on, 1), good).unwrap_or(on)
}

/// The next part comes down, at the end of the turn of `who`: on that one if it is an enemy and still there, or on the one
/// nearest to the middle. Tells of the `part` (n: which one it is; on whom, and where that is).
fn next_part(fight: &mut Fight, it: It, who: usize) {
    let Some(Own::Plan { mid, at, parts }) = now(fight, it) else {
        return;
    };
    let parts = parts + 1;
    fight.becomes(it, Own::Plan { mid, at, parts });
    let near = |v: &usize| -fight.straight(fight.at(*v), mid.into()) + if *v == who { 9.0 } else { 0.0 };
    let foe = best_of(fight.foes_on(it.by, at), |v| near(&v));
    let part = say("part").n(parts.into());
    match foe {
        Some(v) => {
            fight.does(it, part.on(v).at(fight.at(v)));
            fight.bites(it, v, PART);
        }
        None => fight.does(it, part),
    }
    if parts >= PARTS {
        fight.later(0.8, |fight| plays_and_falls(fight, it, mid.into()));
    }
}

/// It has played its one note, and `falls` on everybody round it.
fn plays_and_falls(fight: &mut Fight, it: It, mid: At) {
    let round = fight.near_to(it.by, mid, 2);
    fight.does(it, say("falls").at(mid).whom(round));
    for v in round {
        fight.bites(it, v, PART);
    }
    fight.end(it);
}

/// What `it` is now.
fn now(fight: &Fight, it: It) -> Option<Own> {
    fight.stays_of(it.by).find_map(|(other, own)| match own {
        All::SubContrabassSax(own) if other == it => Some(own),
        _ => None,
    })
}

// ---- SNAIL MAIL

/// How hard a hit is that comes by snail, slot by slot, where its own number doesn't tell.
const POST: [f64; 4] = [1.0, 1.5, 1.5, 2.0];

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// The `snail` stays, told with whom it waits for, and where it sits.
fn snail_mail(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 1.0);
    if !fight.alive(foe) {
        return;
    }
    // (one that still waits for the same enemy's hit goes home)
    fight.end_all(
        |_, own| matches!(*own, All::SubContrabassSax(Own::Snail { on, load: None, .. }) if usize::from(on) == foe),
    );
    let on = fight.at(foe);
    // (left or right of it if it can, or before it: behind it nobody would see it; and on the side of the Sax)
    let (from, row) = (fight.at(me), |q: At| fight.field.sq(q).r);
    let seen = |q: At| match row(q) - row(on) {
        0 => 0.0,
        1 => 1.0,
        _ => 2.0,
    };
    let at = best_of(fight.spots(on, 1), |q| -seen(q) - 0.05 * fight.straight(q, from)).unwrap_or(on);
    let own = Own::Snail {
        on: foe as u8,
        at: at as u8,
        load: None,
    };
    fight.comes_to_stay(me, own, Span::Open, say("snail").on(foe).at(at));
}

/// The hit that a move of `who` would be: the square of the enemy it is aimed at, or else of the one it hurts most, and how
/// hard it is there. None if it hurts nobody, or first of all helps its own side.
fn hit_of(fight: &Fight, who: usize, slot: Slot, aim: Aim) -> Option<(At, f32)> {
    if matches!(fight.act(who, slot), Act::Guard(_)) {
        return None;
    }
    let mut then = fight.imagined();
    then.play(who, slot, aim);
    let took = |v: usize| f64::from(fight.hp(v).saturating_sub(then.hp(v)));
    let hurt = fight.foes(who).only(|v| took(v) > 0.0);
    let aimed = match aim {
        Aim::Foe(v) | Aim::Dance(v, _) | Aim::At(v, _) | Aim::Pair(v, _) => Some(v),
        _ => None,
    };
    let foe = aimed.filter(|&v| hurt.has(v)).or_else(|| best_of(hurt, |v| took(v)))?;
    // (who would go out over it can't lose more than all it has)
    let share = match then.alive(foe) {
        true => took(foe) / (fight.field.average * fight.field.strength[who]),
        false => POST[slot as usize],
    };
    Some((fight.at(foe), share as f32))
}

/// It creeps one square on, and when it is there, it delivers. Tells how it `creeps` (from where, to where; n: how many
/// squares are left), and what it `brings` (where; whom it hits, if anybody is there).
fn creeps(fight: &mut Fight, it: It) {
    let Some(Own::Snail {
        on,
        at,
        load: Some((to, share)),
    }) = now(fight, it)
    else {
        return;
    };
    // (round everybody who stands in its way, or over them if there is no other)
    let goal = Squares::just(to.into());
    let others: Squares = fight
        .there()
        .into_iter()
        .map(|v| fight.at(v))
        .filter(|&q| q != usize::from(to))
        .collect();
    let next = fight
        .next_on_way(at.into(), goal, others)
        .or_else(|| fight.next_on_way(at.into(), goal, Squares::NONE));
    if let Some(q) = next {
        let load = Some((to, share));
        fight.becomes(it, Own::Snail { on, at: q as u8, load });
        let left = f64::from(fight.dist(q, to.into()));
        fight.does(it, say("creeps").at(at.into()).at(q).n(left));
    }
    let q = next.unwrap_or(at.into());
    if next.is_some() && q != usize::from(to) {
        return;
    }
    fight.later(0.65, |fight| {
        let there = fight.who(q).filter(|&v| fight.against(on.into(), v));
        let brings = say("brings").at(q);
        fight.does(it, there.map_or(brings, |v| brings.on(v)));
        if let Some(v) = there {
            fight.hit_by(on.into(), v, share.into(), Cause::Own);
        }
        fight.end(it);
    });
}

// ---- 164 YEARS

/// For how many turns of its own somebody is old.
const TURNS: u8 = 2;

/// Everybody is `old` from now on, one after the other told by itself.
fn a_hundred_and_sixty_four_years(fight: &mut Fight, me: usize) {
    let foes = fight.foes(me);
    let share = (1.6 / foes.len().max(1) as f64).max(0.45);
    fight.end_all(|_, own| matches!(*own, All::SubContrabassSax(Own::Old { on, .. }) if foes.has(on.into())));
    fight.tell(me, say("years").whom(foes));
    for foe in foes {
        let own = Own::Old {
            on: foe as u8,
            turns: TURNS,
            walked: false,
        };
        fight.comes_to_stay(me, own, Span::Open, say("old").on(foe));
    }
    for foe in foes {
        fight.hit(me, foe, share);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    const SAX: &str = "SUB-CONTRABASS SAX";

    /// How many hits everybody but the first one took.
    fn hits(fight: &Fight) -> Vec<usize> {
        (1..fight.field.heads).map(|v| losses(fight, v).len()).collect()
    }

    fn stays(fight: &Fight) -> usize {
        fight.stays_of(0).count()
    }

    #[test]
    fn it_falls_on_everybody_under_it_and_gets_up_at_its_top() {
        let mut fight = on_stage(&[(SAX, (1, 3)), ("FLUTE", (0, 0)), ("TUBA", (2, 3)), ("HARP", (3, 3))]);
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Way(Dir(0)))));
        assert_eq!(hits(&fight), [0, 1, 1]);
        assert_eq!(sq(&fight, 0), (4, 3));
        // its top on somebody's head: it gets up before that one
        let mut fight = on_stage(&[(SAX, (1, 3)), ("TUBA", (4, 3))]);
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Way(Dir(0)))));
        assert_eq!((hits(&fight), sq(&fight, 0)), (vec![1], (3, 3)));
        // or next to it, when there is nowhere else
        let who = [(SAX, (1, 3)), ("FLUTE", (2, 3)), ("TUBA", (3, 3)), ("HARP", (4, 3))];
        let mut fight = on_stage(&who);
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Way(Dir(0)))));
        assert_eq!(hits(&fight), [0, 1, 1]);
        assert!(fight.apart(0, 3) == 1 && sq(&fight, 0).0 > 2);
    }

    #[test]
    fn it_walks_one_square_at_most_before_it_falls() {
        let mut fight = on_stage(&[(SAX, (0, 3)), ("TUBA", (4, 3))]);
        let plan = fight.choose(0, &[Slot::Ability], true, None);
        assert_eq!((plan.path.len(), plan.play.map(|p| p.0)), (1, Some(Slot::Ability)));
        let mut fight = on_stage(&[(SAX, (0, 3)), ("TUBA", (6, 3))]);
        assert_eq!(fight.choose(0, &[Slot::Ability], true, None).play, None);
    }

    #[test]
    fn a_part_a_turn_and_the_fifth_finishes_it() {
        let mut fight = on_stage(&[(SAX, (0, 3)), ("TUBA", (4, 3))]);
        turn(&mut fight, 0, &[], Some((Slot::Lv2, Aim::Foe(1))));
        assert_eq!((hits(&fight), stays(&fight)), (vec![1], 1));
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 0, &[]);
        walks(&mut fight, 1, &[]);
        assert_eq!((hits(&fight), stays(&fight)), (vec![4], 1));
        // the fifth, and the last note
        walks(&mut fight, 0, &[]);
        assert_eq!((hits(&fight), stays(&fight)), (vec![6], 0));
    }

    #[test]
    fn who_walks_off_the_plan_gets_no_parts() {
        let mut fight = on_stage(&[(SAX, (0, 3)), ("TUBA", (3, 3))]);
        turn(&mut fight, 0, &[], Some((Slot::Lv2, Aim::Foe(1))));
        walks(&mut fight, 1, &[(4, 3), (5, 3)]);
        walks(&mut fight, 0, &[]);
        walks(&mut fight, 1, &[(6, 3)]);
        walks(&mut fight, 0, &[]);
        assert_eq!((hits(&fight), stays(&fight)), (vec![1], 0));
    }

    #[test]
    fn the_whole_plan_lies_on_the_stage() {
        let mut fight = on_stage(&[(SAX, (0, 3)), ("TUBA", (6, 6))]);
        turn(&mut fight, 0, &[], Some((Slot::Lv2, Aim::Foe(1))));
        let own = fight.stays_of(0).next().unwrap().1;
        let All::SubContrabassSax(Own::Plan { mid, at, .. }) = own else {
            panic!("no plan");
        };
        assert_eq!((usize::from(mid), at.count()), (q(&fight, 5, 5), 9));
    }

    #[test]
    fn your_next_hit_goes_by_snail() {
        let mut fight = on_stage(&[(SAX, (0, 3)), ("VIOLIN", (4, 3))]);
        turn(&mut fight, 0, &[], Some((Slot::Lv3, Aim::Foe(1))));
        assert_eq!((hits(&fight), stays(&fight)), (vec![1], 1));
        let play = turn(&mut fight, 1, &[], Some((Slot::Lv3, Aim::Foe(0))));
        assert_eq!(play, Play::Spoilt(Slot::Lv3));
        assert!(losses(&fight, 0).is_empty());
        // three squares to go, and one is behind it already
        walks(&mut fight, 0, &[]);
        assert!(losses(&fight, 0).is_empty());
        walks(&mut fight, 1, &[]);
        assert_eq!((losses(&fight, 0).len(), stays(&fight)), (1, 0));
    }

    #[test]
    fn the_snail_goes_round_whoever_stands_in_its_way() {
        let who = [(SAX, (0, 3)), ("FLUTE", (2, 3)), ("VIOLIN", (4, 3)), ("HARP", (6, 6))];
        let mut fight = on_stage(&who);
        turn(&mut fight, 0, &[], Some((Slot::Lv3, Aim::Foe(2))));
        turn(&mut fight, 2, &[], Some((Slot::Lv3, Aim::Foe(0))));
        for me in [1, 3, 0] {
            let own = fight.stays_of(0).next().map(|s| s.1);
            let Some(All::SubContrabassSax(Own::Snail { at, .. })) = own else {
                break;
            };
            assert_eq!(fight.who(at.into()), None);
            walks(&mut fight, me, &[]);
        }
        assert_eq!((losses(&fight, 0).len(), losses(&fight, 1).len()), (1, 0));
    }

    #[test]
    fn by_snail_a_hit_is_as_hard_as_ever() {
        let blow = |by_snail: bool, slot: Slot| {
            let mut fight = on_stage(&[(SAX, (0, 3)), ("VIOLIN", (3, 3))]);
            if by_snail {
                turn(&mut fight, 0, &[], Some((Slot::Lv3, Aim::Foe(1))));
            }
            turn(&mut fight, 1, &[], Some((slot, Aim::Foe(0))));
            // (one square with this turn, and one with the next)
            walks(&mut fight, 0, &[]);
            f64::from(losses(&fight, 0)[0].1)
        };
        for slot in [Slot::Lv3, Slot::Low] {
            // (what the Violin leaves behind stays with the hit that never came)
            let (late, now) = (blow(true, slot), blow(false, slot));
            assert!((late / now - 1.0).abs() < 0.2, "{slot:?}: {late} and {now}");
        }
    }

    #[test]
    fn nobody_is_there_any_more_when_it_comes() {
        let mut fight = on_stage(&[(SAX, (0, 3)), ("VIOLIN", (4, 3))]);
        turn(&mut fight, 0, &[], Some((Slot::Lv3, Aim::Foe(1))));
        turn(&mut fight, 1, &[], Some((Slot::Lv3, Aim::Foe(0))));
        walks(&mut fight, 0, &[(0, 4)]);
        walks(&mut fight, 1, &[]);
        assert_eq!((losses(&fight, 0).len(), stays(&fight)), (0, 0));
        // and the one after that is as quick as ever
        let play = turn(&mut fight, 1, &[], Some((Slot::Lv3, Aim::Foe(0))));
        assert_eq!(play, Play::Move(Slot::Lv3));
        assert_eq!(losses(&fight, 0).len(), 1);
    }

    #[test]
    fn help_does_not_go_by_snail() {
        let guards = |fight: &Fight, slot: &Slot| matches!(fight.act(1, *slot), Act::Guard(_));
        for key in ["TUBA", "BASS SAX", "BARI SAX"] {
            let mut fight = on_stage(&[(SAX, (0, 3)), (key, (3, 3))]);
            let Some(slot) = Slot::ALL.into_iter().find(|slot| guards(&fight, slot)) else {
                continue;
            };
            turn(&mut fight, 0, &[], Some((Slot::Lv3, Aim::Foe(1))));
            let aim = fight.act(1, slot).aims(&fight, 1)[0];
            assert_eq!(turn(&mut fight, 1, &[], Some((slot, aim))), Play::Move(slot), "{key}");
            assert_eq!(stays(&fight), 1, "it still waits");
        }
    }

    #[test]
    fn who_is_old_walks_or_hits_but_not_both() {
        let mut fight = on_stage(&[(SAX, (0, 3)), ("TUBA", (4, 3))]);
        // (it would walk up to it and hit it)
        let plan = |fight: &mut Fight| {
            let plan = fight.choose(1, &[Slot::Ability], true, None);
            (plan.path.len(), plan.play.is_some())
        };
        let (path, play) = plan(&mut fight);
        assert!(path > 0 && play);
        turn(&mut fight, 0, &[], Some((Slot::Low, Aim::All)));
        assert_eq!(hits(&fight), [1]);
        for _ in 0..2 {
            assert!(fight.limits(1, 3).either);
            let (path, play) = plan(&mut fight);
            assert!(
                path > 0 && !play,
                "it is too far away to hit: it walks, and that is all"
            );
            walks(&mut fight, 1, &[]);
        }
        assert!(!fight.limits(1, 3).either && stays(&fight) == 0);
        let (path, play) = plan(&mut fight);
        assert!(path > 0 && play);
    }

    #[test]
    fn who_is_old_hits_from_where_it_is() {
        // whatever kind of walk a move has: the usual one, one right through others, or none
        for key in ["TUBA", "VIOLIN", SAX, "PICCOLO", "BARI SAX", "OCTOBASS"] {
            let mut fight = on_stage(&[(SAX, (2, 3)), (key, (3, 3))]);
            turn(&mut fight, 0, &[], Some((Slot::Low, Aim::All)));
            let mut plays = 0;
            for slot in Slot::ALL {
                let plan = fight.choose(1, &[slot], true, None);
                let both = plan.path.len() > 0 && plan.play.is_some();
                assert!(!both, "{key} walks and plays {slot:?}");
                plays += usize::from(plan.play.is_some());
            }
            assert!(plays > 0, "{key} can't play anything");
        }
    }

    #[test]
    fn who_is_old_does_not_run_on_after_its_hit() {
        for old in [false, true] {
            let mut fight = on_stage(&[(SAX, (0, 3)), ("SOPRILLO SAX", (3, 3))]);
            let mut ages = |by: usize, on: u8| {
                let own = Own::Old {
                    on,
                    turns: TURNS,
                    walked: false,
                };
                fight.comes_to_stay(by, own, Span::Open, say("old").on(on.into()));
            };
            // (the Sax gets nowhere: a square further away it is safe)
            ages(1, 0);
            if old {
                ages(0, 1);
            }
            let t = fight.now.hit;
            fight.run_on(1, t);
            assert_eq!(sq(&fight, 1) == (3, 3), old);
        }
    }

    #[test]
    fn who_is_old_is_no_danger_from_afar() {
        let mut fight = on_stage(&[(SAX, (0, 0)), ("TUBA", (6, 6))]);
        let near = q(&fight, 4, 4);
        assert_eq!(fight.danger(0)[near], 1);
        turn(&mut fight, 0, &[], Some((Slot::Low, Aim::All)));
        assert_eq!(fight.danger(0)[near], 0);
    }
}
