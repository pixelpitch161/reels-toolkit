//! Octobass, the machine: It hardly moves. It pulls a lever, and the stage does the fighting.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "OCTOBASS",
    size: Size::Heavy,
    reach: 4,
    walk: 2,
    ghost: false,
    moves: [
        Move::new(
            "Lever punch",
            "On every beat it either takes a step or unfolds one more joint of its lever arm, round any corner and past everybody. On the big beat the felt fist hits an enemy, up to 4 squares away.",
        ),
        Move::new(
            "METRONOME",
            "Stands a metronome, tall as a house, on a free square up to 3 away. On every big beat, whoever's turn it is, its arm swings across and hits enemies on the two squares there. After six swings it stops.",
        ),
        Move::new(
            "SEVEN LEVERS",
            "Up to seven levers stand up on a winding path to an enemy, each bigger than the one before. They fall like dominoes, two a beat. The more levers, the bigger the last one, which falls on the enemy.",
        ),
        Move::new(
            "YOU'RE TOAST",
            "Pulls a lever, and two squares side by side, up to 4 squares away, sink into the floor like bread into a toaster. They glow on 2 and 3. On the big beat the enemies on them pop up, burnt.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(within_its_arm, lever_punch),
        Act::Own(places_to_stand, metronome),
        Act::Foe(with_a_way, seven_levers),
        Act::Own(slots, youre_toast),
    ])
    .walk(Slot::Lv3, Walk::STILL)
    // (first the steps, a beat each, and then the joints; the toaster needs two beats and a bit)
    .lead(|slot, steps| match (slot, steps) {
        (Slot::Ability, _) => 3.0 - f64::from(steps.min(3)),
        (Slot::Low, 0) => 3.0,
        (Slot::Low, _) => 2.0,
        _ => 0.0,
    }),
);

/// How often the metronome swings, and how hard it hits the first time and later.
const SWINGS: u8 = 6;
const FIRST: f64 = 1.0;
const LATER: f64 = 0.5;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The METRONOME.
    Metronome {
        /// Where it stands.
        at: u8,
        /// The side that its arm hangs over: `Dir(0)` right or `Dir(4)` left.
        over: Dir,
        /// How many swings are left.
        left: u8,
    },
}

impl Lasts for Own {
    /// On every big beat it swings across, and is over the other side. (Whoever is still on its way, or still being hit, gets
    /// it a little later.)
    fn beat(&self, fight: &mut Fight, it: It, _: usize, beat: u8) {
        let Own::Metronome { at, over, left } = *self;
        if beat != 4 || it.born == fight.now.sn {
            return;
        }
        let (at, over, left) = (usize::from(at), over.turned(4), left - 1);
        fight.becomes(
            it,
            Own::Metronome {
                at: at as u8,
                over,
                left,
            },
        );
        fight.does(it, say("swings").at(at).all(swept(fight, at, over)).n(f64::from(left)));
        for v in fight.foes_on(it.by, swept(fight, at, over).into_iter().collect()) {
            let wait = fight.still_hit(v).max(fight.still_moves(v));
            fight.later(wait, |fight| {
                fight.does(it, say("knocks").on(v).at(fight.at(v)));
                fight.bites(it, v, LATER);
            });
        }
        if left == 0 {
            fight.end(it);
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        let Own::Metronome { at, .. } = *self;
        Squares::just(at.into())
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Metronome { at, over, left } = *self;
        let new = to(at.into()) as u8;
        (new != at).then_some(Own::Metronome { at: new, over, left }.into())
    }

    /// The other side is next, and then this one again.
    fn worth(&self, fight: &Fight, it: It) -> f64 {
        let Own::Metronome { at, over, left } = *self;
        let there = |dir: Dir| {
            let foes = fight.foes_on(it.by, swept(fight, at.into(), dir).into_iter().collect());
            foes.len() as f64
        };
        let then = if left > 1 { 0.12 * there(over) } else { 0.0 };
        LATER * there(over.turned(4)) + then + 0.05 * f64::from(left)
    }
}

// ---- Lever punch

/// How many joints its arm unfolds: one on every beat on which it hasn't walked.
fn joints(fight: &Fight) -> u8 {
    4_u8.saturating_sub(fight.now.steps).max(1)
}

/// How many squares it is from `from` to every square, right past everybody but round gaps and walls, up to `most`.
fn past_everybody(fight: &Fight, from: At, most: u8) -> [u8; SQUARES] {
    let mut steps = [FAR; SQUARES];
    let mut line = List::<SQUARES>::new();
    steps[from] = 0;
    line.push(from);
    let mut i = 0;
    while let Some(q) = line.get(i) {
        i += 1;
        if steps[q] == most {
            continue;
        }
        for to in Dir::ALL.into_iter().filter_map(|dir| fight.step(q, dir)) {
            if steps[to] == FAR && !fight.shut(to) {
                steps[to] = steps[q] + 1;
                line.push(to);
            }
        }
    }
    steps
}

fn within_its_arm(fight: &Fight, me: usize) -> Heads {
    let steps = past_everybody(fight, fight.at(me), joints(fight));
    fight.near(me, joints(fight)).only(|v| steps[fight.at(v)] != FAR)
}

/// The way of its arm to `foe`: the squares of its joints, the last of them the one that is hit, as many as it has joints or as
/// it takes. It rather goes round somebody than over a head, and comes from behind.
fn arm(fight: &Fight, me: usize, foe: usize) -> Row {
    let (from, to) = (fight.at(me), fight.at(foe));
    let left = past_everybody(fight, to, joints(fight));
    let straight = fight.field.stage.dir_to(from, to);
    let mut best: Option<(Row, f64)> = None;
    let mut line: Vec<(Row, f64)> = vec![(Row::new(), 0.0)];
    while let Some((way, score)) = line.pop() {
        let q = way.last().unwrap_or(from);
        for dir in Dir::ALL {
            let Some(next) = fight.step(q, dir).filter(|&t| t != from && !way.has(t)) else {
                continue;
            };
            let more = joints(fight) - way.len() as u8 - 1;
            if left[next] > more {
                continue;
            }
            let mut way = way;
            way.push(next);
            if next == to {
                // (the longer, and the more from behind, the better)
                let score = score + 0.8 * f64::from(dir.apart(straight)) + 0.6 * way.len() as f64;
                if best.is_none_or(|(_, most)| score > most) {
                    best = Some((way, score));
                }
            } else {
                let taken = if fight.who(next).is_some() { 1.5 } else { 0.0 };
                line.push((way, score - taken));
            }
        }
    }
    best.map_or_else(Row::new, |(way, _)| way)
}

/// Tells of its `arm`: from which square, over which ones and onto whom. Its number is the beat of its last joint but the fist.
fn lever_punch(fight: &mut Fight, me: usize, foe: usize) {
    if fight.is_real() {
        let way = arm(fight, me, foe);
        fight.tell(me, say("arm").at(fight.at(me)).all(way).on(foe).n(way.len() as f64));
    }
    fight.hit(me, foe, 1.0);
}

// ---- METRONOME

/// The two squares next to `at` that its arm sweeps over on the side `dir`, as far as there are any.
fn swept(fight: &Fight, at: At, dir: Dir) -> List<2> {
    let mut q = fight.field.sq(at);
    let mut squares = List::new();
    for _ in 0..2 {
        q = q + dir;
        fight.field.stage.find(q).into_iter().for_each(|t| squares.push(t));
    }
    squares
}

/// Where it can stand: on a free square up to 3 away, with an enemy on one of the two squares beside it. It goes with the side
/// on which that one is.
fn places_to_stand(fight: &Fight, me: usize) -> Vec<Aim> {
    let (at, stage) = (fight.at(me), &fight.field.stage);
    let mut aims = Vec::new();
    for foe in fight.near(me, 5) {
        for (dir, far) in [(Dir(0), 1), (Dir(4), 1), (Dir(0), 2), (Dir(4), 2)] {
            let mut q = fight.field.sq(fight.at(foe));
            (0..far).for_each(|_| q = q + dir.turned(4));
            let Some(q) = stage.find(q).filter(|&q| fight.free(q) && fight.dist(at, q) <= 3) else {
                continue;
            };
            // (it grows out of the floor while the Octobass still walks)
            let walked = fight.now.path.has(q) || usize::from(fight.now.start) == q;
            let aim = Aim::Spots(q, if dir == Dir(0) { 1 } else { 0 });
            if !walked && !aims.contains(&aim) {
                aims.push(aim);
            }
        }
    }
    aims
}

/// Tells of the `metronome`: where it stands, and on which squares its arm comes down. Then it stays (`ticks`).
fn metronome(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Spots(at, right) = aim else { return };
    fight.end_all(|by, own| by == me && matches!(own, All::Octobass(Own::Metronome { .. })));
    let over = if right == 1 { Dir(0) } else { Dir(4) };
    let squares = swept(fight, at, over);
    let side = f64::from(over.dc());
    fight.tell(me, say("metronome").at(at).all(squares).n(side));
    let own = Own::Metronome {
        at: at as u8,
        over,
        left: SWINGS - 1,
    };
    let it = fight.comes_to_stay(me, own, Span::Open, say("ticks").at(at).all(squares).n(side));
    for v in fight.foes_on(me, squares.into_iter().collect()) {
        fight.does(it, say("knocks").on(v).at(fight.at(v)));
        fight.hit(me, v, FIRST);
    }
}

// ---- SEVEN LEVERS

/// How many levers stand on a way of so many steps.
fn levers(steps: usize) -> usize {
    (steps + 2).min(7)
}

/// The ways of the levers: over free squares to one next to `foe`, five steps with the last one onto it if there is room for
/// that (then all seven stand), or fewer, or more to somebody far away. Winding, and rather with the last one beside the enemy.
fn trail(fight: &Fight, me: usize, foe: usize) -> Option<Row> {
    const MOST: u8 = 7;
    const WAYS: usize = 16;
    let (from, to) = (fight.at(me), fight.at(foe));
    // how far it is to the enemy, over free squares
    let mut left = [FAR; SQUARES];
    let mut line = List::<SQUARES>::new();
    left[to] = 0;
    line.push(to);
    let mut i = 0;
    while let Some(q) = line.get(i) {
        i += 1;
        if left[q] == MOST {
            break;
        }
        for t in Dir::ALL.into_iter().filter_map(|dir| fight.step(q, dir)) {
            if left[t] == FAR && (fight.free(t) || t == from) {
                left[t] = left[q] + 1;
                line.push(t);
            }
        }
    }
    let least = left[from];
    if least > MOST {
        return None;
    }
    let long = least.max(5);
    let mut best: Option<(Row, f64)> = None;
    let mut ways: Vec<(Row, Option<Dir>, f64)> = vec![(Row::new(), None, 0.0)];
    for step in 1..=long {
        let mut next: Vec<(Row, Option<Dir>, f64)> = Vec::new();
        for &(way, before, score) in &ways {
            let q = way.last().unwrap_or(from);
            for dir in Dir::ALL {
                let Some(t) = fight.step(q, dir) else { continue };
                if t == from || way.has(t) || left[t] == FAR || left[t] > long - step {
                    continue;
                }
                let turn = before.map_or(1, |d| d.apart(dir));
                let mut score = score + [0.1, 0.4, 0.3, -0.5, -9.0][usize::from(turn)];
                if step + 1 == long {
                    // (here the giant stands, and at the back of the stage there is little room over it)
                    let back = fight.field.sq(t).r == 0;
                    score += sideways(dir) - if back { 1.0 } else { 0.0 };
                }
                let mut way = way;
                way.push(t);
                if t == to {
                    // (the giant falls on the enemy from the side: that is seen best)
                    let score = score + 1.5 * sideways(dir) + 2.0 * levers(way.len()) as f64;
                    if best.is_none_or(|(_, most)| score > most) {
                        best = Some((way, score));
                    }
                } else {
                    next.push((way, Some(dir), score));
                }
            }
        }
        next.sort_by(|a, b| b.2.total_cmp(&a.2));
        next.truncate(WAYS);
        ways = next;
    }
    best.map(|(way, _)| way)
}

/// How much a step goes to the left or the right, 0 to 1.
fn sideways(dir: Dir) -> f64 {
    [1.0, 0.5, 0.0, 0.5][usize::from(dir.0) % 4]
}

fn with_a_way(fight: &Fight, me: usize) -> Heads {
    fight.foes(me).only(|v| trail(fight, me, v).is_some())
}

/// Tells of the `levers`: from which square, over which ones and onto whom they fall, and how many.
fn seven_levers(fight: &mut Fight, me: usize, foe: usize) {
    let Some(way) = trail(fight, me, foe) else { return };
    let n = levers(way.len()) as f64;
    fight.tell(me, say("levers").at(fight.at(me)).all(way).on(foe).n(n));
    fight.hit(me, foe, 0.4 + 0.2 * n);
}

// ---- YOU'RE TOAST

/// The two squares of the toaster: side by side, with an enemy up to 4 squares away on one of them, and rather with one on
/// each. (The same one twice where there is no other beside it.)
fn slots(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 4) {
        let at = fight.at(foe);
        let beside = [0, 4, 2, 6].into_iter().filter_map(|dir| fight.step(at, Dir(dir)));
        let open: List<4> = (beside)
            .filter(|&q| !fight.shut(q) && fight.who(q).is_none_or(|v| fight.against(me, v)))
            .collect();
        let both = open.only(|q| fight.who(q).is_some());
        let some = if both.is_empty() { open.at_most(1) } else { both };
        for q in some {
            let aim = Aim::Spots(at.min(q), at.max(q));
            if !aims.contains(&aim) {
                aims.push(aim);
            }
        }
        if some.is_empty() {
            aims.push(Aim::Spots(at, at));
        }
    }
    aims
}

/// Tells of the `toaster`: its two squares, who sits in it, and on which beat it pulls the lever.
fn youre_toast(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Spots(a, b) = aim else { return };
    let squares = Squares::just(a).and(Squares::just(b));
    let whom = fight.foes_on(me, squares);
    let starts = if fight.now.steps == 0 { -3.0 } else { -2.2 };
    fight.tell(me, say("toaster").all(squares).whom(whom).n(starts));
    let share = if whom.len() == 1 { 2.5 } else { 1.6 };
    for v in whom {
        fight.hit(me, v, share);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::What;

    /// The squares that the drawing of the last move was told of by this `name`.
    fn told(fight: &Fight, name: &str) -> Vec<(i8, i8)> {
        let last = log(fight).iter().rev().find_map(|e| match &e.what {
            What::Does { name: n, sq, .. } if n == name => Some(sq.iter().map(|q| (q.c, q.r)).collect()),
            _ => None,
        });
        last.unwrap_or_default()
    }

    #[test]
    fn it_unfolds_a_joint_a_beat_and_comes_from_behind() {
        let mut fight = on_stage(&[("OCTOBASS", (1, 3)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        let arm = told(&fight, "arm");
        assert_eq!((arm.len(), arm[0], arm[4]), (5, (1, 3), (3, 3)));
        assert!(arm[3].0 >= 3, "{arm:?} hits it from the other side");
        assert_eq!(losses(&fight, 1).len(), 1);
    }

    #[test]
    fn every_step_costs_it_a_joint() {
        let mut fight = on_stage(&[("OCTOBASS", (0, 3)), ("TUBA", (5, 3))]);
        assert!(!within_its_arm(&fight, 0).has(1));
        turn(&mut fight, 0, &[(1, 3)], Some((Slot::Ability, Aim::Foe(1))));
        assert_eq!(losses(&fight, 1).len(), 0, "three joints don't get that far");
        let mut fight = on_stage(&[("OCTOBASS", (1, 3)), ("TUBA", (5, 3))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        assert_eq!(losses(&fight, 1).len(), 1);
    }

    #[test]
    fn it_gets_past_everybody() {
        let who = [
            ("OCTOBASS", (0, 0)),
            ("FLUTE", (6, 6)),
            ("TUBA", (1, 0)),
            ("HARP", (4, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(3));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (0, 1));
    }

    #[test]
    fn it_swings_on_every_big_beat_six_times() {
        let who = [
            ("OCTOBASS", (0, 0)),
            ("FLUTE", (0, 6)),
            ("TUBA", (4, 3)),
            ("HARP", (1, 3)),
        ];
        let mut fight = on_stage(&who);
        let at = q(&fight, 3, 3);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Spots(at, 1));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 0));
        assert!(!fight.free(at), "it stands there");
        // Tock: now the Harp gets it, and then the Tuba again; whoever has gone away doesn't.
        walks(&mut fight, 3, &[]);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        assert!(losses(&fight, 3)[0].1 < losses(&fight, 2)[0].1);
        walks(&mut fight, 1, &[]);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        walks(&mut fight, 3, &[(1, 2)]);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        walks(&mut fight, 0, &[]);
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 1, &[]);
        assert_eq!((fight.stays.len(), fight.free(at)), (0, true), "that was the sixth");
    }

    #[test]
    fn whoever_has_its_turn_steps_out_of_the_way() {
        let mut fight = on_stage(&[("OCTOBASS", (0, 0)), ("TUBA", (4, 3))]);
        let at = q(&fight, 3, 3);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Spots(at, 1));
        fight.now.sn += 1;
        let plan = fight.choose(1, &[], false, None);
        let end = plan.path.last().unwrap_or(fight.at(1));
        assert!(!swept(&fight, at, Dir(4)).has(end));
    }

    #[test]
    fn seven_levers_stand_wherever_there_is_room() {
        let who = [
            ("OCTOBASS", (2, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (4, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        let way = told(&fight, "levers");
        assert_eq!((way.len(), way[0], way[5]), (6, (2, 3), (4, 3)));
        assert!(
            way.windows(2)
                .all(|w| w[0].0.abs_diff(w[1].0).max(w[0].1.abs_diff(w[1].1)) == 1)
        );
        let all = losses(&fight, 2)[0].1;
        // In a corner behind its friends there is only room for a few.
        let who = [
            ("OCTOBASS", (0, 0)),
            ("FLUTE", (0, 1)),
            ("TUBA", (1, 1)),
            ("HARP", (1, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert_eq!(told(&fight, "levers").len(), 2);
        assert!(losses(&fight, 2)[0].1 < all);
    }

    #[test]
    fn two_slots_and_more_for_one_alone() {
        let who = [
            ("OCTOBASS", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        let both = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((both.0.len(), both.1.len()), (1, 1));
        let mut fight = on_stage(&[who[0], who[1], who[2], ("HARP", (6, 6))]);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(told(&fight, "toaster").len(), 2);
        assert!(losses(&fight, 2)[0].1 > both.0[0].1);
    }
}
