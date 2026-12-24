//! Bass Clarinet, the prima ballerina: A big dark horn in a pink tutu that takes ballet deadly seriously, and sooner or later everybody has to dance.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS CLARINET",
    size: Size::Medium,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "On point",
            "Leaps up to 2 squares onto the tiny point where four squares meet, spins there on one toe and kicks every enemy standing on those four. Then it steps down onto any free square beside it.",
        ),
        Move::new(
            "RED SHOES",
            "Puts red shoes on an enemy up to 4 squares away. They dance to every tune: the next four times anybody plays, they run two squares with it, wherever the ballerina likes. Bumping into friends or the edge hurts.",
        ),
        Move::new(
            "TOUGH NUT",
            "Sends a wooden nutcracker soldier to an enemy up to 4 squares away. It bites onto the ball and hangs on, wherever the enemy goes: one crack every turn, as many as the enemy has quarters of its health left.",
        ),
        Move::new(
            "HANG IN THERE",
            "Its tutu grows into a Christmas tree, and all enemies hang on it like Christmas balls; they are glass, after all. It turns on its toe, faster and faster, and on the big beat they fly off to all sides.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Own(points_and_ways_down, on_point),
        Act::Foe(within_four, red_shoes),
        Act::Foe(within_four, tough_nut),
        Act::All(anybody, hang_in_there),
    ])
    .walk(Slot::Low, Walk::STILL),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The shoes of RED SHOES.
    Shoes {
        /// Who wears them.
        on: u8,
        /// How many tunes they still dance to.
        left: u8,
        /// Whether they hear one just now.
        tune: bool,
    },
    /// The nutcracker of TOUGH NUT.
    Soldier {
        /// Whom it has bitten.
        on: u8,
        /// How often it still cracks.
        left: u8,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Shoes { on, .. } | Own::Soldier { on, .. } => Some(on.into()),
        }
    }

    /// The nutcracker cracks as a turn starts.
    fn turn_starts(&self, fight: &mut Fight, it: It, _: usize) {
        let Own::Soldier { on, left } = *self else { return };
        let (v, left) = (usize::from(on), left - 1);
        fight.becomes(it, Own::Soldier { on, left });
        fight.does(it, say("crack").on(v).n(left.into()));
        fight.bites(it, v, CRACK);
        if left == 0 {
            fight.end(it);
        }
    }

    /// The shoes spoil nothing: this is how they hear that somebody plays.
    fn spoils(&self, fight: &mut Fight, it: It, _: usize, _: Slot, _: Aim) -> bool {
        if let Own::Shoes { on, left, .. } = *self {
            fight.becomes(it, Own::Shoes { on, left, tune: true });
        }
        false
    }

    /// And off they go, right after the big beat. Tells of the `tune`, and whose it is.
    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        if let Own::Shoes { on, left, tune: true } = *self
            && beat == 4
        {
            let left = left - 1;
            fight.becomes(it, Own::Shoes { on, left, tune: false });
            fight.does(it, say("tune").on(who).n(left.into()));
            dance(fight, it, on.into(), left);
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match *self {
            Own::Shoes { left, .. } => 0.27 * f64::from(left),
            Own::Soldier { left, .. } => 0.9 * CRACK * f64::from(left),
        }
    }
}

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

fn anybody(fight: &Fight, me: usize) -> bool {
    !on_the_tree(fight, me).is_empty()
}

// ---- On point

/// How many beats after the big one it has stepped down.
const DOWN: f64 = 1.0;

/// The squares round a point where they meet, clockwise from the upper left one. At the corner of a gap there are three.
type Four = [Option<At>; 4];

/// Every such point up to 2 squares from `me`.
fn points(fight: &Fight, me: usize) -> impl Iterator<Item = Four> + '_ {
    let s = fight.field.sq(fight.at(me));
    let find = move |(c, r): (i8, i8)| {
        let stage = &fight.field.stage;
        stage.sq.iter().position(|q| (q.c, q.r) == (s.c + c, s.r + r))
    };
    let all = (-2..=1).flat_map(|r| (-2..=1).map(move |c| (c, r)));
    let round = move |(c, r): (i8, i8)| [(c, r), (c + 1, r), (c + 1, r + 1), (c, r + 1)].map(find);
    all.map(round).filter(|four| four.iter().flatten().count() >= 3)
}

/// Whom it kicks there.
fn kicked(fight: &Fight, me: usize, four: Four) -> Heads {
    fight.foes_on(me, four.into_iter().flatten().collect())
}

/// Where it can step down from there: onto any free one of the four, its own one too, and if there is none it leaps back.
fn ways_down(fight: &Fight, me: usize, four: Four) -> Squares {
    let own = fight.at(me);
    let there = |&q: &At| q == own || fight.free(q) && !fight.parted(own, q);
    let free: Squares = four.into_iter().flatten().filter(there).collect();
    if free.none() { Squares::just(own) } else { free }
}

/// Aimed at one it kicks, and at the square where it steps down.
fn points_and_ways_down(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for four in points(fight, me) {
        let Some(foe) = kicked(fight, me, four).first() else {
            continue;
        };
        for q in ways_down(fight, me, four) {
            let aim = Aim::At(foe, q);
            if !aims.contains(&aim) {
                aims.push(aim);
            }
        }
    }
    aims
}

/// Of the points that go with its aim it takes the one with the most enemies. Tells of the `point` (it lies halfway between
/// the two squares), of every `kick` as its leg comes round, a square every quarter of a beat, and of its step `down`.
fn on_point(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, down) = aim else { return };
    let right = |four: &Four| kicked(fight, me, *four).has(foe) && ways_down(fight, me, *four).has(down);
    let most = |four: Four| (4 * kicked(fight, me, four).len() + four.iter().flatten().count()) as f64;
    let Some(four) = best_of(points(fight, me).filter(right), most) else {
        return;
    };
    let across = match four {
        [Some(a), _, Some(b), _] | [_, Some(a), _, Some(b)] => [a, b],
        _ => return,
    };
    fight.tell(me, say("point").all(across).on(foe));
    let some = kicked(fight, me, four);
    let share = if some.len() == 1 { 1.0 } else { 0.8 };
    let on = |v: usize| four.iter().position(|q| q.is_some_and(|q| fight.body(v).has(q)));
    let first = on(foe).unwrap_or(0);
    let turns: Vec<(usize, usize)> = (some.into_iter())
        .map(|v| ((on(v).unwrap_or(0) + 4 - first) % 4, v))
        .collect();
    for (quarters, v) in turns {
        fight.later(0.25 * quarters as f64, |fight| {
            fight.tell(me, say("kick").on(v).at(fight.at(v)));
            fight.hit(me, v, share);
        });
    }
    fight.later(DOWN, |fight| {
        fight.tell(me, say("down").at(down));
        fight.send(me, down, Way::HOP);
    });
}

// ---- RED SHOES

/// To how many tunes they dance.
const TUNES: u8 = 4;
/// How many beats a step of theirs takes: it is a waltz.
const TRIP: f64 = 1.0 / 3.0;

/// Two shoes land on its head, one after the other, and on the big beat it has them on. Tells of every `shoe`.
fn red_shoes(fight: &mut Fight, me: usize, foe: usize) {
    let shoes = |own: &All| matches!(own, All::BassClarinet(Own::Shoes { .. }));
    fight.end_all(|by, own| by == me && shoes(own));
    for (n, beats) in [(0.0, -2.0), (1.0, -1.0)] {
        fight.later(beats, |fight| {
            fight.tell(me, say("shoe").on(foe).n(n));
            fight.hit(me, foe, 0.15);
        });
    }
    let own = Own::Shoes {
        on: foe as u8,
        left: TUNES,
        tune: false,
    };
    fight.hit(me, foe, 0.3);
    if fight.alive(foe) {
        fight.comes_to_stay(me, own, Span::Open, say("shoes").on(foe));
    }
}

/// Where the shoes run with somebody: up to two squares, and the way in which it bumps into something then, and into whom.
#[derive(Clone, Copy)]
struct Run {
    squares: Row,
    bump: Option<(Dir, Option<usize>)>,
}

impl Run {
    /// It dances where it is.
    const NOWHERE: Run = Run {
        squares: Row::new(),
        bump: None,
    };
}

/// What happens when `v` steps from `q` towards `dir`: the square it gets to, or what it bumps into. None where one of the
/// ballerina's own side stands: her shoes don't run into those.
fn step_of(fight: &Fight, it: It, v: usize, q: At, dir: Dir) -> Option<Result<At, Option<usize>>> {
    let Some(next) = fight.step(q, dir).filter(|&t| !fight.shut_to(t, v)) else {
        return Some(Err(None));
    };
    match fight.who(next).filter(|&w| w != v) {
        None => Some(Ok(next)),
        Some(w) if fight.against(it.by, w) => Some(Err(Some(w))),
        Some(_) => None,
    }
}

/// The run she likes best: a step and then into somebody, or over the edge if there were nothing to hold it.
fn run_of(fight: &Fight, it: It, v: usize) -> Run {
    let from = fight.at(v);
    let bumps = |w: Option<usize>| if w.is_some() { 3.0 } else { 2.0 };
    let (mut best, mut most) = (Run::NOWHERE, 0.0);
    let mut look = |run: Run, worth: f64| {
        if worth > most {
            (best, most) = (run, worth);
        }
    };
    for first in Dir::ALL {
        match step_of(fight, it, v, from, first) {
            None => {}
            Some(Err(w)) => look(
                Run {
                    squares: Row::new(),
                    bump: Some((first, w)),
                },
                bumps(w),
            ),
            Some(Ok(a)) => {
                let mut squares = Row::new();
                squares.push(a);
                for turn in [0, 1, -1, 2, -2] {
                    let dir = first.turned(turn);
                    // (straight on looks best)
                    let less = 0.1 * f64::from(turn.abs());
                    match step_of(fight, it, v, a, dir) {
                        None => {}
                        Some(Err(w)) => {
                            let bump = Some((dir, w));
                            look(Run { squares, bump }, bumps(w) + 1.5 - less);
                        }
                        Some(Ok(b)) => {
                            let mut squares = squares;
                            squares.push(b);
                            look(Run { squares, bump: None }, 1.0 + 0.1 * fight.straight(from, b));
                        }
                    }
                }
            }
        }
    }
    best
}

/// They run with `v`, a square every third of a beat. Tells of every `step` (from where, to where), of a `bump` (from which
/// square, whom it bumps into beside itself, and n is the way) and, when they stay where they are, of a `tap`. After the
/// last tune they are gone.
fn dance(fight: &mut Fight, it: It, v: usize, left: u8) {
    // (whatever that tune still does to it comes first; by the next turn they have to be done)
    let starts = fight.still_moves(v).min(1.0);
    let trip = ((1.0 - starts) / 3.0).min(TRIP);
    let run = match trip < 0.16 || fight.of(v).dug || fight.of(v).away {
        true => Run::NOWHERE,
        false => run_of(fight, it, v),
    };
    let mut beats = starts + trip;
    if run.squares.is_empty() && run.bump.is_none() {
        fight.later(beats, |fight| fight.does(it, say("tap").on(v)));
    }
    let mut runs = true;
    for q in run.squares {
        if !runs {
            break;
        }
        let from = fight.at(v);
        fight.later(beats, |fight| {
            fight.does(it, say("step").on(v).at(from).at(q));
            fight.send(v, q, Way::flies(trip, 0.1).landing());
        });
        // (something there may have sent it on)
        runs = fight.stays_on(it) && fight.at(v) == q;
        beats += trip;
    }
    if let Some((dir, into)) = run.bump.filter(|_| runs) {
        let bump = say("bump").on(v).at(fight.at(v)).n(f64::from(dir.0));
        fight.later(beats, |fight| {
            fight.does(it, into.map_or(bump, |w| bump.on(w)));
            fight.bites(it, v, 0.3);
        });
        beats += trip;
    }
    if left == 0 {
        fight.later(beats, |fight| fight.end(it));
    }
}

// ---- TOUGH NUT

/// How hard it cracks.
const CRACK: f64 = 0.5;

/// Tells of the way of the `nutcracker`: from square to square over the floor, to whom, and how often it is going to crack.
fn tough_nut(fight: &mut Fight, me: usize, foe: usize) {
    let quarters = fight.hp(foe).div_ceil(250).clamp(1, 4) as u8;
    let soldier = |own: &All| matches!(own, All::BassClarinet(Own::Soldier { .. }));
    fight.end_all(|by, own| by == me && soldier(own));
    if fight.is_real() {
        let start = usize::from(fight.now.start);
        fight.tell(
            me,
            say("nutcracker")
                .all(march(fight, start, foe))
                .on(foe)
                .n(quarters.into()),
        );
    }
    fight.hit(me, foe, CRACK);
    if !fight.alive(foe) {
        return;
    }
    let own = Own::Soldier {
        on: foe as u8,
        left: quarters - 1,
    };
    let it = fight.comes_to_stay(me, own, Span::Open, say("bite").on(foe).n(quarters.into()));
    if quarters == 1 {
        fight.end(it);
    }
}

/// The squares from `from` to the one `foe` stands on, over the floor, both too; right through the air where no way leads.
fn march(fight: &Fight, from: At, foe: usize) -> List<SQUARES> {
    let mut way: List<SQUARES> = List::new();
    let on = fight.at(foe);
    way.push(from);
    let mut q = from;
    while let Some(next) = fight.next_on_way(q, Squares::just(on), Squares::NONE) {
        way.push(next);
        q = next;
        if way.len() >= 24 {
            break;
        }
    }
    if q != on {
        way = List::new();
        way.push(from);
        way.push(on);
    }
    way
}

// ---- HANG IN THERE

/// The enemies that hang on its tree: all but who stands too firmly.
fn on_the_tree(fight: &Fight, me: usize) -> Heads {
    fight.foes(me).only(|v| !fight.of(v).dug)
}

/// How they fly off.
const FLUNG: Way = Way::flies(0.75, 1.1).turning(1.0);

/// Everybody lands as far as it can from the tree and from each other. Tells of the `tree` (where it stands), of everybody
/// who `hangs` on it from the start (from which square) and where each one is `flung`.
fn hang_in_there(fight: &mut Fight, me: usize) {
    let some = on_the_tree(fight, me);
    let at = fight.at(me);
    fight.later(-3.0, |fight| {
        fight.tell(me, say("tree").at(at).whom(some).n(some.len() as f64));
        for v in some {
            fight.tell(me, say("hangs").on(v).at(fight.at(v)));
        }
    });
    // (their own squares are free as well: they are all up on the tree)
    let theirs: Squares = some.into_iter().map(|v| fight.at(v)).collect();
    let mut free = fight.spots(at, FAR).and(theirs);
    let mut taken = Row::new();
    let mut lands = Vec::with_capacity(some.len());
    for v in some {
        let far = |q: At| {
            let others = taken.into_iter().map(|t| fight.straight(q, t)).fold(6.0, f64::min);
            fight.straight(q, at) + 0.8 * others - if q == fight.at(v) { 0.5 } else { 0.0 }
        };
        let Some(q) = best_of(free, far) else { break };
        free.remove(q);
        taken.push(q);
        lands.push((v, q));
    }
    let share = 4.8 / (some.len() as f64 + 1.0);
    for v in some {
        fight.hit(me, v, share);
    }
    let there = |fight: &Fight, v: usize| fight.alive(v) && !fight.of(v).away;
    let sent: Vec<(usize, At, Way)> = (lands.into_iter())
        .filter(|&(v, _)| there(fight, v))
        .map(|(v, q)| (v, q, FLUNG))
        .collect();
    for &(v, q, _) in &sent {
        fight.tell(me, say("flung").on(v).at(q));
    }
    fight.send_all(&sent);
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_kicks_whoever_stands_round_the_point_and_steps_down_beside_it() {
        let who = [
            ("BASS CLARINET", (1, 3)),
            ("FLUTE", (6, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (2, 4)),
        ];
        let mut fight = on_stage(&who);
        let down = q(&fight, 3, 4);
        play_at(&mut fight, 0, Slot::Ability, Aim::At(3, down));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        assert_eq!(sq(&fight, 0), (3, 4));
        // One alone gets it harder.
        let mut fight = on_stage(&[("BASS CLARINET", (1, 3)), ("TUBA", (3, 3))]);
        play(&mut fight, 0, Slot::Ability);
        let alone = f64::from(losses(&fight, 1)[0].1) / fight.field.average;
        assert!((0.9..1.1).contains(&alone), "{alone}");
        // Three squares away is too far.
        let fight = on_stage(&[("BASS CLARINET", (0, 3)), ("TUBA", (3, 3))]);
        assert!(points_and_ways_down(&fight, 0).is_empty());
    }

    #[test]
    fn the_red_shoes_dance_to_four_tunes() {
        let who = [
            ("BASS CLARINET", (0, 0)),
            ("FLUTE", (0, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (5, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!(
            (sq(&fight, 2), losses(&fight, 2).len()),
            ((3, 3), 3),
            "two shoes, and they are on"
        );
        // Nobody plays, nobody dances.
        walks(&mut fight, 2, &[]);
        assert_eq!(sq(&fight, 2), (3, 3));
        // Somebody plays: a step, and into its friend.
        let tune = |fight: &mut Fight| {
            let poison = fight.act(1, Slot::Low).aims(fight, 1);
            let aim = poison.first().copied();
            turn(fight, 1, &[], aim.map(|aim| (Slot::Low, aim)));
        };
        fight.put(1, q(&fight, 0, 3), How::Push);
        tune(&mut fight);
        assert_ne!(sq(&fight, 2), (3, 3));
        assert!(losses(&fight, 2).iter().any(|l| l.0 == Cause::Own));
        for _ in 0..3 {
            assert_eq!(fight.stays.iter().filter(|s| s.by == 0).count(), 1);
            tune(&mut fight);
        }
        assert_eq!(
            fight.stays.iter().filter(|s| s.by == 0).count(),
            0,
            "they dance off alone"
        );
    }

    #[test]
    fn the_shoes_run_into_a_friend_or_the_edge_but_never_into_her() {
        let who = [("BASS CLARINET", (4, 3)), ("TUBA", (5, 3))];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv2);
        let it = fight.stays[0].it();
        let run = run_of(&fight, it, 1);
        assert_eq!(run.squares.len(), 1);
        assert_eq!(run.bump, Some((Dir(0), None)), "a step, and then the edge");
    }

    #[test]
    fn the_healthier_it_is_the_more_often_it_cracks() {
        for (hp, cracks) in [(1000, 4), (751, 4), (700, 3), (400, 2), (250, 1)] {
            let mut fight = on_stage(&[("BASS CLARINET", (0, 3)), ("TUBA", (4, 3))]);
            fight.of_mut(1).hp = hp;
            play(&mut fight, 0, Slot::Lv3);
            for _ in 0..3 {
                walks(&mut fight, 1, &[]);
                walks(&mut fight, 0, &[]);
            }
            assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (cracks, 0), "{hp}");
        }
    }

    #[test]
    fn they_all_hang_on_the_tree_and_fly_off_to_all_sides() {
        let who = [
            ("BASS CLARINET", (3, 3)),
            ("FLUTE", (0, 6)),
            ("TUBA", (3, 0)),
            ("HARP", (4, 4)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        for v in [2, 3] {
            assert!(fight.apart(0, v) >= 3, "{:?}", sq(&fight, v));
        }
        assert!(fight.apart(2, 3) >= 4);
    }
}
