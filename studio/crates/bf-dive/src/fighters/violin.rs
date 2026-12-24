//! Violin, the duellist: The most elegant blade on the stage with the worst manners: it cuts in passing, and it cheats.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "VIOLIN",
    size: Size::Light,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Clean cut",
            "On its walk it strolls straight through up to two enemies, and nothing seems to happen. On the big beat it puts its bow away, and they fall apart in two halves and snap together again.",
        ),
        Move::new(
            "DUEL AT DAWN",
            "An enemy up to 3 squares away must turn its back. On 1, 2, 3 both walk away from each other; on the big beat they turn and strike. The Violin turns first. The further apart, the harder it hits.",
        ),
        Move::new(
            "TREMOLO",
            "Throws nine blades at an enemy up to 4 squares away. Eight miss: one sticks in every square round it. The ninth, on the big beat, hits. For a round the eight cut every enemy who steps over them.",
        ),
        Move::new(
            "BY A THREAD",
            "Hangs a blade over any enemy on its own four strings. It follows that enemy everywhere. Each step and each hit the enemy makes snaps a string. With the fourth, or on the Violin's next turn, it falls.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::All(has_passed, clean_cut),
    Act::Foe(within_three, duel_at_dawn),
    Act::Foe(within_four, tremolo),
    Act::Foe(anybody, by_a_thread),
])
.walk(Slot::Ability, Walk::USUAL.through())
.ways(Slot::Ability, through_them)
.walk(Slot::Lv2, Walk::STILL);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The blades of TREMOLO that have missed, and stick in the floor.
    Ring {
        /// Round which square.
        mid: u8,
        /// On which ones.
        at: Squares,
    },
    /// The blade of BY A THREAD.
    Blade {
        /// Over whom it hangs.
        on: u8,
        /// On how many strings.
        strings: u8,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Blade { on, .. } => Some(on.into()),
            Own::Ring { .. } => None,
        }
    }

    fn outlives(&self) -> bool {
        matches!(self, Own::Blade { .. })
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Ring { mid, at } = *self else { return None };
        let new = (to(mid.into()) as u8, at.map(to).collect());
        (new != (mid, at)).then_some(Own::Ring { mid: new.0, at: new.1 }.into())
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Blade { on, .. } if who == it.by => falls(fight, it, on.into()),
            _ => {}
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, how: How) {
        match *self {
            Own::Ring { at, .. } if at.has(to) && fight.against(it.by, who) => {
                fight.does(it, say("cut").on(who).at(to));
                fight.bites(it, who, STEP);
            }
            Own::Blade { on, strings } if usize::from(on) == who && how == How::Step => {
                snaps(fight, it, who, strings);
            }
            _ => {}
        }
    }

    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, _: u16) {
        match *self {
            Own::Blade { on, strings } if usize::from(on) == blow.me && blow.from == Cause::Hit => {
                snaps(fight, it, blow.me, strings);
            }
            _ => {}
        }
    }

    fn out(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Blade { on, .. } if who == it.by => falls(fight, it, on.into()),
            _ => {}
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        if let Own::Ring { at, .. } = *self
            && fight.against(it.by, who)
        {
            let cut = STEP * fight.field.average * fight.field.strength[it.by];
            at.for_each(|q| floor.cost[q] += cut);
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Ring { mid, .. } => 0.05 + 0.2 * fight.near_to(it.by, mid.into(), 1).len() as f64,
            Own::Blade { on, .. } => {
                let beside = fight.near_to(it.by, fight.at(on.into()), 1).len().saturating_sub(1);
                0.9 * FALL + 0.3 * beside as f64
            }
        }
    }
}

// ---- Clean cut

/// Through how many enemies it strolls at most.
const MOST: usize = 2;

/// Its ways lead straight through an enemy, or through that one and another one next to it, and out on the other side.
fn through_them(fight: &Fight, me: usize, steps: u8) -> Vec<Row> {
    let mut ways = Vec::new();
    for foe in fight.near(me, steps.saturating_sub(1)) {
        let on = fight.at(foe);
        let Some(way) = way_to(fight, me, on, steps) else {
            continue;
        };
        out_of(fight, me, way, &mut ways);
        if way.len() + 2 > steps.into() {
            continue;
        }
        for next in fight.near_to(me, on, 1).only(|v| !way.has(fight.at(v))) {
            if fight.parted(on, fight.at(next)) {
                continue;
            }
            let mut way = way;
            way.push(fight.at(next));
            out_of(fight, me, way, &mut ways);
        }
    }
    ways
}

/// The straightest way to square `to`, if that leaves it a step to get on from there.
fn way_to(fight: &Fight, me: usize, to: At, steps: u8) -> Option<Row> {
    let (mut way, mut q) = (Row::new(), fight.at(me));
    while q != to {
        let next = fight.next_on_way(q, Squares::just(to), Squares::NONE);
        q = next.filter(|&q| way.len() + 1 < steps.into() && !fight.shut_to(q, me))?;
        way.push(q);
    }
    Some(way)
}

/// Adds the `ways` that go on from the last square of `way` with one more step: straight on or nearly, and only where it
/// can't, round a corner; never back.
fn out_of(fight: &Fight, me: usize, way: Row, ways: &mut Vec<Row>) {
    let Some(on) = way.last() else { return };
    let before = match way.len() {
        1 => Some(fight.at(me)),
        n => way.get(n - 2),
    };
    let on_from = before.map_or(Dir(0), |q| fight.field.stage.dir_to(q, on));
    let bend = |dir: Dir| dir.apart(on_from).max(1);
    let free = |dir: &Dir| fight.step(on, *dir).is_some_and(|q| fight.free(q));
    let outs = || Dir::ALL.into_iter().filter(|&dir| bend(dir) < 4).filter(free);
    let least = outs().map(bend).min();
    for q in outs()
        .filter(|&dir| Some(bend(dir)) == least)
        .filter_map(|dir| fight.step(on, dir))
    {
        let mut way = way;
        way.push(q);
        ways.push(way);
    }
}

/// The enemies it has strolled through on this turn, one after the other, and where that was on its way.
fn passed(fight: &Fight, me: usize) -> List<MOST> {
    let foes = fight.foes(me);
    let mut whom = List::new();
    for q in fight.now.path {
        let there = foes.into_iter().find(|&v| fight.body(v).has(q));
        if let Some(v) = there.filter(|&v| whom.len() < MOST && !whom.has(v)) {
            whom.push(v);
        }
    }
    whom
}

fn has_passed(fight: &Fight, me: usize) -> bool {
    !passed(fight, me).is_empty()
}

/// Tells of every `cut`: in whom, and three squares: where it came from, where it cut, and where it went on to.
fn clean_cut(fight: &mut Fight, me: usize) {
    let (whom, path) = (passed(fight, me), fight.now.path);
    let share = if whom.len() > 1 { 0.7 } else { 1.0 };
    for foe in whom {
        let mut from = usize::from(fight.now.start);
        for (i, q) in path.into_iter().enumerate() {
            if fight.body(foe).has(q) {
                let to = path.get(i + 1).unwrap_or(q);
                fight.tell(me, say("cut").on(foe).at(from).at(q).at(to));
                break;
            }
            from = q;
        }
    }
    for foe in whom {
        fight.hit(me, foe, share);
    }
}

// ---- DUEL AT DAWN

/// When they take their paces.
const PACES: [f64; 3] = [-3.0, -2.0, -1.0];

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

/// Tells of the `duel` as it begins (with whom, from where to where), of every `pace` (whose; n is 1 when it can't get any
/// further and marks time), and of the `strike` (whom, from where to where; n: how many squares lie between them).
fn duel_at_dawn(fight: &mut Fight, me: usize, foe: usize) {
    let (a, b) = (fight.at(me), fight.at(foe));
    fight.later(-3.5, |fight| fight.tell(me, say("duel").on(foe).at(a).at(b)));
    // (who can only walk or hit on this turn stands where it is, and hits)
    let mine = if fight.limits(me, 3).either {
        0
    } else {
        fight.most_steps(me)
    };
    let its = fight.most_steps(foe);
    for (i, beats) in PACES.into_iter().enumerate() {
        fight.later(beats, |fight| {
            for (v, other, most) in [(me, foe, mine), (foe, me, its)] {
                let next = further(fight, v, other).filter(|_| i < most.into());
                fight.tell(me, say("pace").on(v).n(f64::from(u8::from(next.is_none()))));
                if let Some(q) = next {
                    fight.send(v, q, Way::HOP);
                }
            }
        });
    }
    if !fight.alive(me) {
        return;
    }
    let between = f64::from(fight.apart(me, foe).saturating_sub(1));
    let strike = say("strike").on(foe).at(fight.at(me)).at(fight.at(foe));
    fight.tell(me, strike.n(between));
    fight.hit(me, foe, 1.0 + 0.1 * between);
}

/// The free square next to `v` that lies further from `other`, straight on if it can.
fn further(fight: &Fight, v: usize, other: usize) -> Option<At> {
    let (away, far) = (fight.toward(other, v), |q: At| fight.straight(q, fight.at(other)));
    let next = Dir::ALL.into_iter().filter_map(|dir| Some((dir, fight.ahead(v, dir)?)));
    let next = next.filter(|&(_, q)| fight.free(q) && far(q) > far(fight.at(v)) + 0.01);
    best_of(next, |(dir, q)| 0.1 * far(q) - f64::from(dir.apart(away))).map(|n| n.1)
}

// ---- TREMOLO

/// When the blades land that miss, faster and faster.
const MISSES: [f64; 8] = [-3.0, -2.5, -2.0, -1.5, -1.25, -1.0, -0.75, -0.5];
/// Where they do, one side after the other.
const ROUND: [Dir; 8] = [Dir(4), Dir(0), Dir(5), Dir(1), Dir(6), Dir(2), Dir(7), Dir(3)];
/// What a step over one of them costs.
const STEP: f64 = 0.3;

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Tells of every `blade` that misses as it lands: on which square, and the how manieth it is. The ninth hits, and the
/// `ring` stays: the middle of it, and then the squares of the blades in their order.
fn tremolo(fight: &mut Fight, me: usize, foe: usize) {
    let on = fight.at(foe);
    let round = ROUND
        .into_iter()
        .filter_map(|dir| fight.field.stage.find(fight.field.sq(on) + dir));
    let round: Row = round.collect();
    for (i, q) in round.into_iter().enumerate() {
        fight.later(MISSES[i * MISSES.len() / round.len()], |fight| {
            fight.tell(me, say("blade").at(q).n(i as f64));
            fight.hit_on(me, Squares::just(q), 0.4);
        });
    }
    let own = Own::Ring {
        mid: on as u8,
        at: round.into_iter().collect(),
    };
    fight.comes_to_stay(me, own, Span::Rounds(1), say("ring").on(foe).at(on).all(round));
    fight.hit(me, foe, 1.4);
}

// ---- BY A THREAD

/// What it costs when the blade comes down.
const FALL: f64 = 2.1;

fn anybody(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

/// It pricks its glass, and there the `blade` hangs from now on.
fn by_a_thread(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.4);
    if fight.alive(foe) {
        let own = Own::Blade {
            on: foe as u8,
            strings: 4,
        };
        fight.comes_to_stay(me, own, Span::Open, say("blade").on(foe).at(fight.at(foe)));
    }
}

/// `on` has moved or hit: a string snaps. Tells of the `snap` (n: how many are left); with the last one the blade falls half
/// a beat later.
fn snaps(fight: &mut Fight, it: It, on: usize, strings: u8) {
    let left = strings.saturating_sub(1);
    fight.becomes(
        it,
        Own::Blade {
            on: on as u8,
            strings: left,
        },
    );
    fight.does(it, say("snap").on(on).at(fight.at(on)).n(left.into()));
    if left == 0 {
        fight.later(0.5, |fight| falls(fight, it, on));
    }
}

/// It comes down on `on` and is gone. Tells of the `fall`: on whom, and where.
fn falls(fight: &mut Fight, it: It, on: usize) {
    let q = fight.at(on);
    let beside = fight.near_to(it.by, q, 1).only(|v| v != on);
    fight.does(it, say("fall").on(on).at(q));
    fight.end(it);
    fight.bites(it, on, FALL);
    for v in beside {
        fight.bites(it, v, 0.4);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// How many hits everybody but the first one took.
    fn hits(fight: &Fight) -> Vec<usize> {
        (1..fight.field.heads).map(|v| losses(fight, v).len()).collect()
    }

    #[test]
    fn it_strolls_through_you_and_only_then_you_fall_in_two() {
        let mut fight = on_stage(&[("VIOLIN", (1, 3)), ("TUBA", (3, 3))]);
        let cut = Some((Slot::Ability, Aim::All));
        turn(&mut fight, 0, &[(2, 3), (3, 3), (4, 3)], cut);
        assert_eq!((sq(&fight, 0), sq(&fight, 1)), ((4, 3), (3, 3)));
        assert_eq!(hits(&fight), [1]);
        let hurt = log(&fight).iter().find(|e| matches!(e.what, What::Hurt { .. }));
        let strike = log(&fight).iter().find(|e| matches!(e.what, What::Strike { .. }));
        assert_eq!(hurt.unwrap().beat, strike.unwrap().beat, "not a beat sooner");
        // (past somebody is not through it)
        turn(&mut fight, 0, &[(4, 2), (3, 2)], cut);
        assert_eq!(hits(&fight), [1]);
    }

    #[test]
    fn two_in_a_row_get_less_each() {
        let who = [
            ("VIOLIN", (1, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (2, 3)),
            ("HARP", (3, 3)),
        ];
        let mut fight = on_stage(&who);
        let cut = Some((Slot::Ability, Aim::All));
        turn(&mut fight, 0, &[(2, 3), (3, 3), (4, 3)], cut);
        assert_eq!(hits(&fight), [0, 1, 1]);
        turn(&mut fight, 0, &[(3, 3), (3, 4)], cut);
        let its = losses(&fight, 3);
        assert!(its[0].1 < its[1].1, "and more alone");
    }

    /// It finds a way through somebody at the edge or in a corner, too, and through two of them if it can.
    #[test]
    fn it_finds_its_way_through() {
        for (from, foe) in [((3, 2), (3, 0)), ((2, 2), (0, 0)), ((3, 3), (3, 5)), ((6, 3), (4, 2))] {
            let mut fight = on_stage(&[("VIOLIN", from), ("TUBA", foe)]);
            let plan = fight.choose(0, &[Slot::Ability], false, None);
            let on = q(&fight, foe.0, foe.1);
            assert!(
                plan.play.is_some() && plan.path.has(on),
                "from {from:?} through {foe:?}"
            );
        }
        let who = [
            ("VIOLIN", (1, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (2, 3)),
            ("HARP", (2, 2)),
        ];
        let mut fight = on_stage(&who);
        let plan = fight.choose(0, &[Slot::Ability], false, None);
        fight.go(0, &plan);
        assert_eq!(passed(&fight, 0).len(), 2);
    }

    #[test]
    fn three_paces_apart_and_the_further_the_harder() {
        let who = [
            ("VIOLIN", (3, 3)),
            ("SNARE DRUM", (0, 0)),
            ("TUBA", (4, 3)),
            ("SNARE DRUM", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!((sq(&fight, 0).0, sq(&fight, 2).0), (0, 6), "all the way to the edge");
        let far = losses(&fight, 2)[0].1;
        // With push-ups to do, both of them mark time.
        let mut fight = on_stage(&who);
        play_at(&mut fight, 1, Slot::Lv2, Aim::Foe(2));
        play_at(&mut fight, 3, Slot::Lv2, Aim::Foe(0));
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!((sq(&fight, 0).0, sq(&fight, 2).0), (3, 4), "nobody can walk");
        let lost = losses(&fight, 2);
        assert!(lost.len() == 2 && lost[1].1 < far, "{lost:?}");
    }

    #[test]
    fn eight_blades_miss_and_cut_whoever_steps_over_them() {
        let who = [
            ("VIOLIN", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert_eq!(hits(&fight), [0, 1, 1]);
        assert!(losses(&fight, 2)[0].1 > 2 * losses(&fight, 3)[0].1);
        walks(&mut fight, 2, &[]);
        assert_eq!(hits(&fight), [0, 1, 1], "standing still is safe");
        walks(&mut fight, 1, &[(1, 1), (2, 2)]);
        assert_eq!(hits(&fight), [0, 1, 1], "a friend steps over them");
        walks(&mut fight, 3, &[(4, 2), (5, 2)]);
        assert_eq!(hits(&fight), [0, 1, 2]);
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty(), "the round is over");
    }

    #[test]
    fn every_move_snaps_a_string() {
        let mut fight = on_stage(&[("VIOLIN", (0, 0)), ("TUBA", (6, 6))]);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(hits(&fight), [1]);
        turn(&mut fight, 1, &[(5, 5), (4, 4), (3, 3)], None);
        let Own::Blade { strings, .. } = blade(&fight) else {
            panic!()
        };
        assert_eq!((strings, hits(&fight)), (1, vec![1]), "one string left");
        fight.now.hitting = true;
        fight.hit(1, 0, 0.5);
        fight.now.hitting = false;
        assert_eq!((fight.stays.len(), hits(&fight)), (0, vec![2]));
        assert!(losses(&fight, 1)[1].1 > 4 * losses(&fight, 1)[0].1);
    }

    #[test]
    fn it_falls_on_the_next_turn_or_when_the_violin_goes_out() {
        let who = [
            ("VIOLIN", (0, 0)),
            ("FLUTE", (0, 6)),
            ("TUBA", (6, 6)),
            ("HARP", (5, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        let mut other = fight.imagined();
        walks(&mut fight, 2, &[]);
        assert_eq!(hits(&fight), [0, 1, 0]);
        walks(&mut fight, 0, &[]);
        assert_eq!(
            (hits(&fight), fight.stays.len()),
            (vec![0, 2, 1], 0),
            "and the one beside it"
        );
        let before = other.hp(2);
        other.hurt(0, 2000.0, Some(2), Cause::Hit);
        assert!(!other.alive(0) && other.hp(2) < before && other.stays.is_empty());
    }

    /// The blade that hangs over somebody.
    fn blade(fight: &Fight) -> Own {
        match fight.stays[0].own {
            All::Violin(own) => own,
            _ => panic!("no blade"),
        }
    }
}
