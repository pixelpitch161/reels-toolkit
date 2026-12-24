//! Sousaphone, the drill: No square is safe: it comes from below and takes the stage apart.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SOUSAPHONE",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Drill set",
            "Dives into the floor, drills along under it, below people and walls, and comes up right under an enemy up to 4 squares away. The enemy is thrown onto the next square, the Sousaphone stands in its place.",
        ),
        Move::new(
            "SCREW LOOSE",
            "Puts its drill on an enemy next to it and screws it into the floor up to the neck. On its next turn the enemy needs its whole walk to unscrew itself, then it can hit from there.",
        ),
        Move::new(
            "SINKHOLE",
            "Sinks in, and for a round the floor 2 squares all round it becomes a funnel. Now, and at the end of its own turn, every enemy on the slope slides a square down. At the bottom waits the drill.",
        ),
        Move::new(
            "CUT TIME",
            "Drills a dotted line of holes round its own square. Crack. Its square stays up in the air, and the whole rest of the stage drops one floor with every enemy on it, then is winched up again.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(above_the_drill, drill_set),
        Act::Foe(next_to_it, screw_loose),
        Act::All(on_the_slope, sinkhole),
        Act::All(anybody, cut_time),
    ])
    .walk(Slot::Ability, Walk::far(3))
    .ways(Slot::Ability, only_as_far_as_needed)
    .walk(Slot::Lv2, Walk::far(1))
    .walk(Slot::Low, Walk::STILL)
    .lead(lead),
);

/// Under the floor from as early as it can, the first turn of the screw two beats before the last one, and a beat to sink in.
fn lead(slot: Slot, steps: u8) -> f64 {
    match slot {
        Slot::Ability => f64::from(3 - steps.min(2)),
        Slot::Lv2 => 2.0,
        Slot::Lv3 => 1.0,
        _ => 0.0,
    }
}

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// Somebody is screwed into the floor up to the neck.
    Screwed {
        /// Who.
        on: u8,
    },
    /// The floor round it is a funnel, until its next turn.
    Sinkhole {
        /// The square at the bottom, where the drill waits.
        at: u8,
    },
}

/// What the drill at the bottom of the funnel does.
const DRILLED: f64 = 0.9;

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Screwed { on } => Some(on.into()),
            Own::Sinkhole { .. } => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Sinkhole { at } = *self else { return None };
        let new = to(at.into()) as u8;
        (new != at).then_some(Own::Sinkhole { at: new }.into())
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            // (who misses its turn stays in there)
            Own::Screwed { on } if usize::from(on) == who && !fight.of(who).freeze => {
                fight.does(it, say("unscrews").on(who).at(fight.at(who)));
            }
            Own::Sinkhole { .. } if who == it.by => fight.end(it),
            _ => {}
        }
    }

    /// Out like a cork on the third beat of its turn, and then it can hit.
    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        if self.on() == Some(who) && beat == 3 {
            fight.end(it);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Sinkhole { at } = *self
            && fight.against(it.by, who)
        {
            // (after everything that its own move did)
            let after = fight.still_moves(who).max(fight.still_hit(who)) + 0.3;
            fight.later(after, |fight| slips(fight, it, who, at.into()));
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, _: At, _: How) {
        match *self {
            // (pulled out of there)
            Own::Screwed { on } if usize::from(on) == who => fight.end(it),
            // (no drill, no funnel)
            Own::Sinkhole { .. } if who == it.by => fight.end(it),
            _ => {}
        }
    }

    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        if self.on() == Some(who) {
            limits.steps = 0;
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Screwed { .. } => 0.3,
            Own::Sinkhole { at } => {
                let slope = |v: usize| match fight.dist(at.into(), fight.at(v)) {
                    0 | 1 => 0.8,
                    2 => 0.25,
                    _ => 0.0,
                };
                0.1 + fight.foes(it.by).into_iter().map(slope).sum::<f64>()
            }
        }
    }
}

// ---- Drill set

/// How far it drills.
const DRILLS: u8 = 4;

fn above_the_drill(fight: &Fight, me: usize) -> Heads {
    above(fight, me, fight.at(me))
}

/// Whom it gets at from `q`: nobody who holds on to the floor.
fn above(fight: &Fight, me: usize, q: At) -> Heads {
    fight.near_to(me, q, DRILLS).only(|v| !fight.of(v).dug)
}

/// It dives in right where it is if it can, or else after as few steps as will do.
fn only_as_far_as_needed(fight: &Fight, me: usize, steps: u8) -> Vec<Row> {
    let walks = fight.walks(me, steps, Walk::USUAL);
    let near = walks.ends.only(|q| !above(fight, me, q).is_empty());
    let least = near.into_iter().map(|q| walks.steps[q]).min();
    let ends = near.only(|q| Some(walks.steps[q]) == least);
    ends.into_iter().map(|q| walks.path(q)).collect()
}

/// Tells of the `drill` when it dives in: from where to where it goes under the floor, whom it comes up under, and how many
/// beats it takes. On the big beat it stands there, and that one is thrown onto the next square on the drill's way.
fn drill_set(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on) = (fight.at(me), fight.at(foe));
    let takes = lead(Slot::Ability, fight.now.steps);
    fight.later(-takes, |fight| {
        fight.tell(me, say("drill").at(from).at(on).on(foe).n(takes))
    });
    let dir = fight.field.stage.dir_to(from, on);
    fight.hit(me, foe, 1.0);
    if !fight.alive(me) {
        return;
    }
    // (with no room round there it lands where the drill has dived in)
    let next = fight.beside_towards(on, dir).unwrap_or(from);
    fight.send_all(&[(me, on, Way::AT_ONCE), (foe, next, Way::flies(0.9, 1.5))]);
}

// ---- SCREW LOOSE

fn next_to_it(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 1)
}

/// Three turns of the screw. Tells of the `screw`: from where and on which square, and whom. That one is `screwed` in then.
fn screw_loose(fight: &mut Fight, me: usize, foe: usize) {
    let on = foe as u8;
    let old = |_: usize, own: &All| matches!(*own, All::Sousaphone(Own::Screwed { on: v }) if v == on);
    fight.later(-3.0, |fight| fight.end_all(old));
    let (from, at) = (fight.at(me), fight.at(foe));
    fight.later(-3.0, |fight| fight.tell(me, say("screw").at(from).at(at).on(foe)));
    for (beat, share) in [(-2.0, 0.3), (-1.0, 0.3), (0.0, 0.5)] {
        fight.later(beat, |fight| {
            fight.hit(me, foe, share);
        });
    }
    if fight.alive(foe) && fight.alive(me) {
        fight.comes_to_stay(me, Own::Screwed { on }, Span::Open, say("screwed").on(foe).at(at));
    }
}

// ---- SINKHOLE

/// How far the slope goes.
const SLOPE: u8 = 2;

fn on_the_slope(fight: &Fight, me: usize) -> bool {
    !fight.near(me, SLOPE).is_empty()
}

/// The floor tips inwards. Tells of the `funnel`: where, and who is on it.
fn sinkhole(fight: &mut Fight, me: usize) {
    let at = fight.at(me);
    let there = fight.near(me, SLOPE);
    let it = fight.comes_to_stay(
        me,
        Own::Sinkhole { at: at as u8 },
        Span::Open,
        say("funnel").at(at).whom(there),
    );
    // (those next to the drill first: they make room for the others)
    for foe in there {
        slides(fight, it, foe, at, |fight| fight.hit(me, foe, DRILLED));
    }
}

/// After its own turn `who` slides on, if it is on the slope.
fn slips(fight: &mut Fight, it: It, who: usize, at: At) {
    if fight.alive(who) && !fight.of(who).away && fight.stays_on(it) {
        slides(fight, it, who, at, |fight| fight.bites(it, who, DRILLED));
    }
}

/// How many beats it takes to slide a square down, and to fly back up from the drill.
const SLIDES: f64 = 0.4;
const FLUNG: Way = Way::flies(0.7, 1.4);

/// `foe` slides down a square. Next to the drill that is into it, which is a `hit`, and up to the rim again. Tells who
/// `skids`, from where, and to where: down to the drill (1) or not (0).
fn slides(fight: &mut Fight, it: It, foe: usize, at: At, hit: impl FnOnce(&mut Fight) -> u16) {
    let from = fight.at(foe);
    let (far, dug) = (fight.dist(at, from), fight.of(foe).dug);
    if far == 1 {
        // (the first ones do that while the floor tips, before the big beat)
        let first = it.born == fight.now.sn && fight.now.beats < 4;
        let takes = if first { 0.0 } else { SLIDES };
        fight.later(takes, |fight| {
            fight.does(it, say("skids").on(foe).at(from).at(at).n(1.0));
            hit(fight);
            let rim = fight.spots(at, SLOPE).filter(|&q| fight.dist(at, q) == SLOPE);
            let rim = best_of(rim, |q| -fight.straight(q, from));
            let out = rim.or_else(|| {
                best_of(fight.spots(at, FAR).filter(|&q| fight.dist(at, q) > 1), |q| {
                    -fight.straight(q, from)
                })
            });
            if let Some(q) = out.filter(|_| !dug) {
                fight.send(foe, q, FLUNG);
            }
        });
    } else if far == SLOPE && !dug {
        let down = fight.spots(at, 1).filter(|&q| fight.dist(q, from) == 1);
        if let Some(q) = best_of(down, |q| -fight.straight(q, at) - 0.1 * fight.straight(q, from)) {
            fight.does(it, say("skids").on(foe).at(from).at(q));
            fight.send(foe, q, Way::slides(SLIDES));
        }
    }
}

// ---- CUT TIME

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

/// Everybody else falls a floor deep with the stage. Tells of the `cut`: round which square, and who falls.
fn cut_time(fight: &mut Fight, me: usize) {
    let foes = fight.foes(me);
    let all = fight.living().only(|v| v != me);
    fight.later(-3.0, |fight| fight.tell(me, say("cut").at(fight.at(me)).whom(all)));
    let share = (2.4 / foes.len() as f64).max(0.9);
    for foe in foes {
        fight.hit(me, foe, share);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    fn own(fight: &Fight, me: usize) -> Vec<Own> {
        let its = |(_, own): (It, All)| match own {
            All::Sousaphone(own) => Some(own),
            _ => None,
        };
        fight.stays_of(me).filter_map(its).collect()
    }

    /// The share of an average hit that every loss of `v` was, for hits of a fighter who isn't any stronger.
    fn shares(fight: &Fight, v: usize) -> Vec<i32> {
        let share = |(_, d): (Cause, u16)| (10.0 * f64::from(d) / fight.field.average).round() as i32;
        losses(fight, v).into_iter().map(share).collect()
    }

    #[test]
    fn it_comes_up_under_an_enemy_and_stands_in_its_place() {
        let mut fight = on_stage(&[("SOUSAPHONE", (0, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Ability);
        assert_eq!((sq(&fight, 0), sq(&fight, 1)), ((4, 3), (5, 3)));
        assert_eq!(losses(&fight, 1).len(), 1);
        // One square further is too far, so it walks a step first: just one.
        let mut fight = on_stage(&[("SOUSAPHONE", (0, 3)), ("TUBA", (5, 3))]);
        assert!(fight.act(0, Slot::Ability).aims(&fight, 0).is_empty());
        let ways = only_as_far_as_needed(&fight, 0, 3);
        assert!(!ways.is_empty() && ways.iter().all(|w| w.len() == 1));
        turn(&mut fight, 0, &[(1, 3)], Some((Slot::Ability, Aim::Foe(1))));
        assert_eq!((sq(&fight, 0), sq(&fight, 1)), ((5, 3), (6, 3)));
        // At the edge of the stage its enemy lands beside it.
        let mut fight = on_stage(&[("SOUSAPHONE", (3, 0)), ("TUBA", (0, 0))]);
        play(&mut fight, 0, Slot::Ability);
        assert_eq!(sq(&fight, 0), (0, 0));
        assert_eq!(fight.apart(0, 1), 1);
    }

    #[test]
    fn it_goes_below_walls_and_people() {
        let mut fight = on_stage(&[
            ("SOUSAPHONE", (0, 3)),
            ("TUBA", (1, 3)),
            ("FLUTE", (4, 3)),
            ("VIOLIN", (2, 3)),
        ]);
        let wall = [q(&fight, 3, 2), q(&fight, 3, 3), q(&fight, 3, 4)];
        fight.wall(2, wall);
        let on: Vec<Aim> = fight.act(0, Slot::Ability).aims(&fight, 0);
        assert!(on.contains(&Aim::Foe(2)));
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!((sq(&fight, 0), sq(&fight, 2)), ((4, 3), (5, 3)));
    }

    #[test]
    fn who_is_screwed_in_needs_its_walk_to_get_out() {
        let mut fight = on_stage(&[("SOUSAPHONE", (3, 3)), ("TRUMPET", (4, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        assert_eq!(losses(&fight, 1).len(), 3);
        assert_eq!(fight.most_steps(1), 0);
        // On its turn it stays where it is, but it can hit from there.
        let done = turn(&mut fight, 1, &[], Some((Slot::Ability, Aim::Way(Dir(4)))));
        assert!(matches!(done, crate::record::Play::Move(Slot::Ability)));
        assert!(own(&fight, 0).is_empty());
        assert_eq!(fight.most_steps(1), 3);
    }

    #[test]
    fn whoever_misses_its_turn_stays_screwed_in() {
        let mut fight = on_stage(&[("SOUSAPHONE", (3, 3)), ("TRUMPET", (4, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        fight.of_mut(1).freeze = true;
        walks(&mut fight, 1, &[]);
        assert_eq!(own(&fight, 0).len(), 1);
        // Pulled out of there by somebody it is free, too.
        let away = q(&fight, 6, 6);
        fight.put(1, away, How::Push);
        assert!(own(&fight, 0).is_empty());
    }

    #[test]
    fn the_funnel_leads_down_to_the_drill() {
        let mut fight = on_stage(&[
            ("SOUSAPHONE", (3, 3)),
            ("TUBA", (0, 0)),
            ("TRUMPET", (4, 3)),
            ("FLUTE", (1, 3)),
        ]);
        play(&mut fight, 0, Slot::Lv3);
        // The one next to it is at the drill already, and up on the rim again. The other one has slid a square down.
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((5, 3), (2, 3)));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 0));
        // After its own turn that one gets to the drill too, and the first one down a square.
        walks(&mut fight, 3, &[]);
        assert_eq!(sq(&fight, 3), (1, 3));
        assert_eq!(losses(&fight, 3).len(), 1);
        walks(&mut fight, 2, &[]);
        assert_eq!(sq(&fight, 2), (4, 3));
        // Whoever walks out of it is safe, and then the floor is flat again.
        walks(&mut fight, 3, &[(0, 3)]);
        assert_eq!(sq(&fight, 3), (0, 3));
        walks(&mut fight, 0, &[]);
        assert!(own(&fight, 0).is_empty());
        walks(&mut fight, 2, &[]);
        assert_eq!(losses(&fight, 2).len(), 1);
    }

    #[test]
    fn everybody_falls_but_the_sousaphone() {
        let mut fight = on_stage(&[("SOUSAPHONE", (3, 3)), ("TUBA", (0, 0))]);
        play(&mut fight, 0, Slot::Low);
        let alone = shares(&fight, 1);
        let mut fight = on_stage(&[
            ("SOUSAPHONE", (3, 3)),
            ("FLUTE", (4, 4)),
            ("TUBA", (0, 0)),
            ("TUBA", (6, 6)),
        ]);
        play(&mut fight, 0, Slot::Low);
        let two = shares(&fight, 2);
        assert_eq!((alone.len(), two.len()), (1, 1));
        assert!(alone[0] > 2 * two[0] - 3 && alone[0] > two[0], "{alone:?} {two:?}");
        assert!(losses(&fight, 1).is_empty() && losses(&fight, 0).is_empty());
    }
}
