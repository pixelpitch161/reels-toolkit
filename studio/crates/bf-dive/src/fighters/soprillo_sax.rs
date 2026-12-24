//! Soprillo Sax, the tiniest: a yellow spark that is always somewhere else: behind you, under your feet, and in the end inside you.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SOPRILLO SAX",
    size: Size::Light,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Run rings",
            "A live wire unrolls behind it while it walks. On the big beat the wire snaps straight, from its first square to its last, and shocks every enemy on that line. So it runs round you and stops behind you.",
        ),
        Move::new(
            "YOUR OWN SIZE",
            "Swaps sizes with an enemy up to 3 squares away for one round. Now the Soprillo is the giant and hits like one. The enemy is a marble: it only tickles, and needs a whole turn for one square.",
        ),
        Move::new(
            "SMALL WORLD",
            "Live wire closes round the 3 by 3 squares it stands in. For one round the whole floor outside is live: every enemy out there gets a shock now, and another if it ends its turn out there.",
        ),
        Move::new(
            "33 CENTIMETRES",
            "Jumps into the glass ball of an enemy up to 3 squares away and stays inside until its next turn. Nobody can hit it there. Every step of that enemy rattles it. Then the Soprillo pops out like a cork.",
        ),
    ],
};

/// How many squares it can run round somebody (twice as fast as it walks).
const RUN: u8 = 5;

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::All(|fight, me| !wire(fight, me).2.is_empty(), run_rings),
        Act::Foe(|fight, me| fight.near(me, 3), your_own_size),
        Act::All(|fight, me| !out_there(fight, me).is_empty(), small_world),
        Act::Foe(|fight, me| fight.near(me, 3), thirty_three_centimetres),
    ])
    .walk(Slot::Ability, Walk::far(RUN))
    .ways(Slot::Ability, round_them)
    // (the wire has to get round it first)
    .lead(|slot, _| if slot == Slot::Lv3 { 1.0 } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The Soprillo is a giant, and `on` is a marble.
    Sizes { on: u8 },
    /// Live wire round the squares `inside`: the floor outside it is live. `had`: who has ended a turn since then.
    World { inside: Squares, had: Heads },
    /// The Soprillo is in the ball of `on`. `out`: this is the turn on which it pops out.
    Inside { on: u8, out: bool },
}

impl Lasts for Own {
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Inside { on, .. } = *self
            && who == it.by
            && !fight.of(who).freeze
        {
            // (who is off the stage has no turn)
            fight.becomes(it, Own::Inside { on, out: true });
            fight.of_mut(who).away = false;
            // (something else plays this turn: then it is out of there now)
            if fight.taken(who).is_none_or(|(other, _)| other != it) {
                fight.of_mut(who).away = true;
                fight.end(it);
            }
        }
        if matches!(*self, Own::Sizes { on } if usize::from(on) == who) && !fight.of(who).freeze {
            fight.does(it, say("runs").on(who));
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        // (it comes with a turn of the Soprillo)
        if fight.now.sn == it.born {
            return;
        }
        // (a missed turn takes no time)
        let missed = fight.now.beats < 4;
        match *self {
            Own::Sizes { .. } if who == it.by => {
                fight.later(if missed { 0.0 } else { BACK_AGAIN }, |fight| fight.end(it));
            }
            Own::World { inside, mut had } if fight.against(it.by, who) && !had.has(who) => {
                had.push(who);
                fight.becomes(it, Own::World { inside, had });
                if is_out_there(fight, who, inside) {
                    fight.later(if missed { 0.0 } else { AGAIN }, |fight| {
                        fight.does(it, say("shock").on(who).at(fight.at(who)));
                        fight.bites(it, who, 0.9);
                    });
                }
            }
            _ => {}
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, how: How) {
        if how != How::Step {
            return;
        }
        if self.is_in(who) {
            fight.does(it, say("rattles").on(who).at(to));
            fight.bites(it, who, RATTLE);
        } else if matches!(self, Own::Sizes { .. }) && who == it.by {
            fight.does(it, say("thump").at(to));
        }
    }

    fn blow(&self, _: &mut Fight, it: It, blow: &mut Blow) {
        if let Own::Sizes { on } = *self
            && blow.from == Cause::Hit
        {
            if blow.me == it.by {
                blow.d *= 1.5;
            } else if blow.me == usize::from(on) {
                blow.d *= 0.5;
            }
        }
    }

    fn ends(&self, fight: &mut Fight, it: It) {
        // (that one is out, or it was no turn to pop out on)
        if let Own::Inside { on, .. } = *self {
            fight.back(it.by, fight.at(on.into()), Way::AT_ONCE);
        }
    }

    fn takes(&self, _: &Fight, it: It, who: usize) -> Takes {
        match self {
            Own::Inside { out: true, .. } if who == it.by => Takes::Turn,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, _: usize) {
        if let Own::Inside { on, .. } = *self {
            pops_out(fight, it, on.into());
        }
    }

    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        if matches!(*self, Own::Sizes { on } if usize::from(on) == who) {
            limits.steps = limits.steps.min(1);
            limits.either = true;
        }
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Sizes { on } | Own::Inside { on, .. } => Some(on.into()),
            Own::World { .. } => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::World { inside, had } = *self else {
            return None;
        };
        let new: Squares = inside.map(to).collect();
        (new != inside).then(|| Own::World { inside: new, had }.into())
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        if self.is_in(who) {
            floor.step += RATTLE * fight.field.average * fight.field.strength[it.by];
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            // its own next hit, and that of the marble
            Own::Sizes { .. } => 0.4 + 0.5,
            // (nobody waits for that: who can comes in)
            Own::World { inside, had } => {
                let yet = |v: usize| !had.has(v) && is_out_there(fight, v, inside);
                0.75 * fight.foes(it.by).only(yet).len() as f64
            }
            // popping out, and nobody finds it until then
            Own::Inside { .. } => 1.2,
        }
    }
}

impl Own {
    /// Whether the Soprillo is in the ball of `who`.
    fn is_in(&self, who: usize) -> bool {
        matches!(*self, Own::Inside { on, .. } if usize::from(on) == who)
    }
}

// ---- Run rings

/// How near the middle of somebody the wire has to pass, in squares: then it goes through its ball. It is as tight as it can be
/// round somebody in a corner, whom nobody gets behind.
const THROUGH: f64 = 0.5;
const CORNERED: f64 = 0.75;

/// The enemies between two squares, the nearest to the first one first.
fn between(fight: &Fight, me: usize, from: At, to: At) -> Heads {
    let (a, b) = (fight.field.sq(from), fight.field.sq(to));
    let (x, y) = (f64::from(b.c - a.c), f64::from(b.r - a.r));
    let far = (x * x + y * y).sqrt();
    let within = |q: At, near: f64| {
        let s = fight.field.sq(q);
        let (u, v) = (f64::from(s.c - a.c), f64::from(s.r - a.r));
        // how far along the wire that is, and how far beside it
        let along = (u * x + v * y) / far;
        along > 0.0 && along < far && (u * y - v * x).abs() / far < near
    };
    let cuts = |v: usize| {
        // (a corner has three squares round it)
        let corner = fight.round_about(fight.at(v), 1).many() <= 4;
        let near = if corner { CORNERED } else { THROUGH };
        fight.body(v).into_iter().any(|q| within(q, near))
    };
    let whom = fight.foes(me).only(|v| from != to && cuts(v));
    whom.sorted_by(|v| fight.far(from, v))
}

/// The wire that `me` has unrolled on its walk: the square where it begins, how many steps `me` had made by then, and the
/// enemies between there and its last square. It begins on the first square, unless there are more of them that way.
fn wire(fight: &Fight, me: usize) -> (At, usize, Heads) {
    let (from, to) = (usize::from(fight.now.start), fight.at(me));
    let mut best = (from, 0, between(fight, me, from, to));
    for (i, q) in fight.now.path.into_iter().enumerate() {
        let some = between(fight, me, q, to);
        if some.len() > best.2.len() {
            best = (q, i + 1, some);
        }
    }
    best
}

/// Its ways end where the wire has somebody between its two ends. When that is nowhere to be had from where it stands, or
/// only on other squares, it first goes to a square next to an enemy, and there the wire begins.
fn round_them(fight: &Fight, me: usize, most: u8) -> Vec<Row> {
    let first = fight.walks(me, most, Walk::USUAL);
    let foes = fight.foes(me);
    let near = |q: At| foes.into_iter().any(|v| fight.far(q, v) == 1);
    let mut there = fight.imagined();
    let mut ways: Vec<(usize, Row)> = Vec::new();
    for from in first.ends {
        let used = first.steps[from];
        if used > 0 && (used + 2 > most || !near(from)) {
            continue;
        }
        there.of_mut(me).at = from as u8;
        let then = there.walks(me, if used > 0 { (most - used).min(3) } else { most }, Walk::USUAL);
        for to in then.ends {
            let many = between(fight, me, from, to).len();
            let before = ways.iter().position(|w| w.1.last() == Some(to));
            if many <= before.map_or(0, |i| ways[i].0) {
                continue;
            }
            let mut way = first.path(from);
            if then.steps[to] == 1 && used + 2 <= most {
                // (past a corner in an arc: the wire is not to be straight already)
                let arc = fight.spots(from, 1).both(fight.spots(to, 1)).next();
                arc.into_iter().for_each(|q| way.push(q));
            }
            then.path(to).into_iter().for_each(|q| way.push(q));
            match before {
                Some(i) => ways[i] = (many, way),
                None => ways.push((many, way)),
            }
        }
    }
    ways.into_iter().map(|w| w.1).collect()
}

/// Tells of the `snap` with every square that the wire has gone over, from its first to its last, and whom it cuts through.
/// Its number is after how many of the steps the wire began.
fn run_rings(fight: &mut Fight, me: usize) {
    let (from, steps, some) = wire(fight, me);
    let then = fight.now.path.into_iter().skip(steps);
    fight.tell(me, say("snap").at(from).all(then).whom(some).n(steps as f64));
    for foe in some {
        fight.hit(me, foe, 1.0);
    }
}

// ---- YOUR OWN SIZE

/// When both are as big as ever again, after the next hit of the Soprillo.
const BACK_AGAIN: f64 = 0.75;

fn your_own_size(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::SoprilloSax(Own::Sizes { .. })));
    fight.hit(me, foe, 0.4);
    let own = Own::Sizes { on: foe as u8 };
    fight.comes_to_stay(me, own, Span::Open, say("sizes").on(foe));
}

// ---- SMALL WORLD

/// When the floor bites who has stayed out there, after the big beat of its turn.
const AGAIN: f64 = 0.4;

/// Whether `v` is on the stage and not with a foot on the squares `inside`.
fn is_out_there(fight: &Fight, v: usize, inside: Squares) -> bool {
    fight.alive(v) && !fight.of(v).away && fight.body(v).both(inside).none()
}

/// The enemies who are not next to `me`.
fn out_there(fight: &Fight, me: usize) -> Heads {
    let inside = fight.round_about(fight.at(me), 1);
    fight.near(me, FAR).only(|v| is_out_there(fight, v, inside))
}

/// The `world` comes with the squares inside, its middle first.
fn small_world(fight: &mut Fight, me: usize) {
    let (q, some) = (fight.at(me), out_there(fight, me));
    let inside = fight.round_about(q, 1);
    let own = Own::World {
        inside,
        had: Heads::new(),
    };
    let around = inside.filter(|&t| t != q);
    fight.comes_to_stay(me, own, Span::Rounds(1), say("world").at(q).all(around).whom(some));
    for foe in some {
        fight.hit(me, foe, 0.8);
    }
}

// ---- 33 CENTIMETRES

/// What a step of the one it is in costs that one.
const RATTLE: f64 = 0.2;

/// It is `inside` whoever that comes with, from the square it comes with. (Who goes out over that leaves it the square.)
fn thirty_three_centimetres(fight: &mut Fight, me: usize, foe: usize) {
    let (from, q) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("dives").on(foe).at(from).at(q));
    fight.hit(me, foe, 0.9);
    if !fight.alive(me) {
        return;
    }
    if !fight.alive(foe) {
        fight.send(me, q, Way::AT_ONCE);
        return;
    }
    fight.leave(me);
    let own = Own::Inside {
        on: foe as u8,
        out: false,
    };
    fight.comes_to_stay(me, own, Span::Open, say("inside").on(foe).at(from));
}

/// Its next turn: it comes `out` on the big beat, and lands on the square that this is told with.
fn pops_out(fight: &mut Fight, it: It, on: usize) {
    let me = it.by;
    fight.of_mut(me).away = true;
    fight.beats(me, 3);
    // (what somebody left on the stage may have put that one out meanwhile)
    if !fight.stays_on(it) || !fight.alive(me) {
        return;
    }
    fight.set_time(fight.now.hit);
    let from = fight.at(on);
    let foes = fight.foes(me);
    let quiet = |q: At| {
        let near = foes.into_iter().map(|v| fight.far(q, v)).min();
        f64::from(near.unwrap_or(0)) + 0.1 * fight.straight(from, q)
    };
    let q = best_of(fight.spots(from, 2), quiet).unwrap_or(from);
    fight.does(it, say("out").on(on).at(from).at(q));
    fight.back(me, q, Way::AT_ONCE);
    // (this is its own turn: it can finish somebody off)
    fight.now.hitting = true;
    fight.hit(me, on, 1.1);
    fight.now.hitting = false;
    fight.take_back();
    fight.end(it);
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    const SAX: &str = "SOPRILLO SAX";

    #[test]
    fn the_wire_snaps_through_whom_it_has_run_round() {
        let who = [(SAX, (1, 3)), ("FLUTE", (0, 6)), ("TUBA", (2, 3)), ("HARP", (2, 1))];
        let mut fight = on_stage(&who);
        let round = |fight: &mut Fight| turn(fight, 0, &[(2, 2), (3, 3)], Some((Slot::Ability, Aim::All)));
        round(&mut fight);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 0));
        // (nobody is between two squares next to each other)
        let mut fight = on_stage(&who);
        turn(&mut fight, 0, &[(2, 2)], Some((Slot::Ability, Aim::All)));
        assert_eq!(losses(&fight, 2).len(), 0);
    }

    #[test]
    fn even_an_edge_or_a_corner_is_no_way_out() {
        // (who stands at the edge can only be cut along it, and the Soprillo stands in front of it)
        for (at, from) in [((3, 0), (3, 1)), ((0, 0), (1, 1)), ((6, 6), (4, 6))] {
            let mut fight = on_stage(&[(SAX, from), ("TUBA", at)]);
            let plan = fight.choose(0, &[Slot::Ability], true, None);
            assert_eq!(plan.play, Some((Slot::Ability, Aim::All)), "{at:?}");
            fight.go(0, &plan);
            play(&mut fight, 0, Slot::Ability);
            assert_eq!(losses(&fight, 1).len(), 1, "{at:?}");
        }
    }

    #[test]
    fn it_finds_its_way_round_somebody_four_squares_away() {
        let mut fight = on_stage(&[(SAX, (0, 3)), ("TUBA", (4, 3))]);
        let plan = fight.choose(0, &[Slot::Ability], true, None);
        assert_eq!((plan.path.len(), plan.play), (5, Some((Slot::Ability, Aim::All))));
    }

    #[test]
    fn the_giant_hits_like_one_and_the_marble_tickles() {
        let mut fight = on_stage(&[(SAX, (2, 3)), ("TUBA", (3, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        assert_eq!((fight.most_steps(1), fight.limits(1, 3).either), (1, true));
        assert_eq!((fight.most_steps(0), fight.limits(0, 3).either), (3, false));
        fight.now.sn += 1;
        assert!((42..=58).contains(&fight.hit(1, 0, 1.0)));
        turn(&mut fight, 0, &[(3, 2), (4, 3)], Some((Slot::Ability, Aim::All)));
        let last = losses(&fight, 1).last().unwrap().1;
        assert!((130..=170).contains(&last), "{last}");
        assert!(fight.stays.is_empty(), "both are as big as ever");
        assert_eq!(fight.most_steps(1), fight.field.kit[1].walk);
    }

    #[test]
    fn nobody_is_safe_but_next_to_it() {
        let who = [(SAX, (3, 3)), ("FLUTE", (6, 0)), ("TUBA", (4, 3)), ("HARP", (0, 3))];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv3);
        let shocks = |fight: &Fight| (losses(fight, 1).len(), losses(fight, 2).len(), losses(fight, 3).len());
        assert_eq!(shocks(&fight), (0, 0, 1));
        // one walks out of the ring, and the other one into it
        walks(&mut fight, 2, &[(5, 3)]);
        assert_eq!(shocks(&fight), (0, 1, 1));
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 3, &[(1, 3), (2, 3)]);
        assert_eq!(shocks(&fight), (0, 1, 1));
        walks(&mut fight, 0, &[]);
        walks(&mut fight, 2, &[]);
        assert_eq!((shocks(&fight), fight.stays.len()), ((0, 1, 1), 0));
    }

    #[test]
    fn who_can_comes_into_the_ring() {
        let mut fight = on_stage(&[(SAX, (3, 3)), ("HARP", (0, 0))]);
        play(&mut fight, 0, Slot::Lv3);
        fight.now.sn += 1;
        let plan = fight.choose(1, &[Slot::Ability], false, None);
        let q = plan.path.last().unwrap();
        assert_eq!(fight.dist(q, fight.at(0)), 1);
    }

    #[test]
    fn it_rattles_somebody_from_inside_and_pops_out() {
        let who = [(SAX, (1, 3)), ("FLUTE", (0, 6)), ("TUBA", (3, 3)), ("HARP", (6, 3))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        assert!(fight.of(0).away && !fight.foes(3).has(0));
        assert_eq!(fight.hit(3, 0, 1.0), 0, "nobody finds it there");
        walks(&mut fight, 2, &[(3, 2), (4, 2)]);
        let rattled = losses(&fight, 2);
        assert_eq!(
            rattled.iter().map(|l| l.0).collect::<Vec<_>>(),
            [Cause::Hit, Cause::Own, Cause::Own]
        );
        assert_eq!(turn(&mut fight, 0, &[], None), Play::Taken);
        let last = *losses(&fight, 2).last().unwrap();
        assert!(last.0 == Cause::Hit && last.1 > 95);
        assert!(!fight.of(0).away && fight.apart(0, 2) == 2 && fight.stays.is_empty());
        assert_eq!(fight.who(fight.at(0)), Some(0));
    }

    #[test]
    fn it_is_out_of_there_when_that_one_is_out() {
        let who = [(SAX, (1, 3)), ("FLUTE", (0, 6)), ("TUBA", (3, 3)), ("HARP", (6, 3))];
        for hp in [50, 150] {
            let mut fight = on_stage(&who);
            fight.of_mut(2).hp = hp;
            play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
            fight.now.hitting = true;
            fight.hit(1, 2, 2.0);
            fight.now.hitting = false;
            assert!(!fight.alive(2) && !fight.of(0).away && fight.stays.is_empty());
            assert_eq!((sq(&fight, 0), fight.who(fight.at(0))), ((3, 3), Some(0)));
        }
    }
}
