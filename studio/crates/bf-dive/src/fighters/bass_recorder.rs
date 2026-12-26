//! Bass Recorder, the tape recorder: it has recorded the whole fight, and now you get it back.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS RECORDER",
    size: Size::Medium,
    reach: 9,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Playback",
            "Plays back the last walk of any enemy: a copy of it made of brown tape takes the same steps and crashes into its back. The further it walked, the harder. If it stood still, the copy falls on its head.",
        ),
        Move::new(
            "FAST FORWARD",
            "Winds on an enemy up to 5 squares away. Its next turn runs at double speed, without brakes: always six squares, past everything it wanted, bumping whoever is in the way. It strikes from wherever it ends up.",
        ),
        Move::new(
            "TAPE SALAD",
            "A cassette bursts over 3 by 3 squares, up to 4 away. The tape sticks to every enemy there, wherever it walks. A round later a giant pencil winds it all up into one fat ball, enemies included, and slams it down.",
        ),
        Move::new(
            "GREATEST HITS",
            "The three hardest hits of this whole fight land again, all on one enemy, anywhere. The tape drags it from one to the next, and brown copies of the fighters who made them are waiting there.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Foe(anyone, playback),
    Act::Foe(within_five, fast_forward),
    Act::Square(where_it_bursts, tape_salad),
    Act::Foe(anyone, greatest_hits),
])
// (the tape drags somebody about from the first beat on)
.walk(Slot::Low, Walk::STILL);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// FAST FORWARD: who is wound on.
    Wound { on: u8 },
    /// The tape of TAPE SALAD: the middle of its squares, and who sticks to it.
    Salad { mid: u8, stuck: Heads },
}

impl Lasts for Own {
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Salad { mid, stuck } = *self
            && who == it.by
        {
            winds_it_up(fight, it, mid.into(), stuck);
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        // (nobody was in reach where it ended up)
        if self.on() == Some(who) && beat == 4 && !fight.of(who).hit {
            fight.does(it, say("misses").on(who));
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        // (a turn it misses takes no time: it runs on its next one)
        if self.on() == Some(who) && fight.now.beats >= 4 {
            fight.end(it);
        }
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Wound { on } => Some(on.into()),
            Own::Salad { .. } => None,
        }
    }

    fn takes(&self, fight: &Fight, _: It, who: usize) -> Takes {
        // (who can't walk can't run either)
        if self.on() == Some(who) && fight.most_steps(who) > 0 {
            Takes::Walk
        } else {
            Takes::Nothing
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        runs_past_it(fight, it, who);
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Salad { mid, stuck } = *self else {
            return None;
        };
        let new = to(mid.into()) as u8;
        (new != mid).then_some(Own::Salad { mid: new, stuck }.into())
    }

    fn worth(&self, fight: &Fight, _: It) -> f64 {
        match *self {
            Own::Wound { .. } => 0.65,
            Own::Salad { stuck, .. } => {
                let there = stuck.only(|v| fight.alive(v)).len();
                0.95 * BALL * there as f64 * load(there)
            }
        }
    }
}

fn anyone(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

/// How much of a load each of `n` gets who share it.
fn load(n: usize) -> f64 {
    [1.0, 1.0, 0.65, 0.5, 0.4][n.min(4)]
}

// ---- Playback

/// Its last walk again, and then straight on to where `foe` is now, if something has moved it since: every square from the first
/// one on, and how many of its own steps are in there.
fn its_way(fight: &Fight, foe: usize) -> (Vec<At>, usize) {
    let on = fight.at(foe);
    let Some(road) = fight.memory.road(foe).filter(|r| !r.over.is_empty()) else {
        return (vec![on], 0);
    };
    let mut way = vec![usize::from(road.from)];
    way.extend(road.over);
    while let Some(&q) = way.last().filter(|&&q| q != on) {
        let next = fight.field.stage.step(q, fight.field.stage.dir_to(q, on));
        // (over a gap in one hop)
        way.push(next.filter(|&t| fight.dist(t, on) < fight.dist(q, on)).unwrap_or(on));
    }
    (way, road.over.len())
}

/// Tells of the `tape` from the first beat on: every square of the way that the copy takes, the last one under the enemy, and how
/// many steps that one walked. One square only: it stood still, and the copy falls on its head.
fn playback(fight: &mut Fight, me: usize, foe: usize) {
    let (way, steps) = its_way(fight, foe);
    fight.later(-3.0, |fight| {
        fight.tell(me, say("tape").on(foe).all(way).n(steps as f64));
    });
    fight.hit(me, foe, 0.8 + 0.12 * steps as f64);
}

// ---- FAST FORWARD

/// How many squares it runs, and how many beats a step takes then: it is through before beat 3, as after any walk, or no move could
/// come after it.
const RUNS: usize = 6;
const QUICK: f64 = 1.0 / 3.0;
/// What a bump costs both.
const BUMP: f64 = 0.3;

fn within_five(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5)
}

/// The `heads` of two arrows light up over it.
fn fast_forward(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::BassRecorder(Own::Wound { .. })));
    let own = Own::Wound { on: foe as u8 };
    fight.comes_to_stay(me, own, Span::Open, say("heads").on(foe));
    fight.hit(me, foe, 0.8);
}

/// It makes its plans as always, but it runs, and doesn't stop where it wanted to: six squares, over whoever is in the way. Tells of
/// the `runs`: over which squares, and past whom.
fn runs_past_it(fight: &mut Fight, it: It, who: usize) {
    let mut slots = fight.specials(who, false);
    slots.insert(0, Slot::Ability);
    let plan = fight.choose(who, &slots, false, None);
    let wanted = match plan.play {
        Some((_, Aim::Foe(v) | Aim::Dance(v, _) | Aim::At(v, _) | Aim::Pair(v, _))) => Some(v),
        _ => fight.nearest(who),
    };
    let way = without_brakes(fight, who, plan.path, wanted);
    let runs = say("runs").at(fight.at(who)).all(way);
    fight.does(it, wanted.map_or(runs, |v| runs.on(v)));
    let through = fight.now.through;
    (fight.now.through, fight.now.runs) = (true, Some(QUICK));
    fight.walk(who, way, 0.0, Some((bumps, Aim::All)));
    (fight.now.through, fight.now.runs) = (through, None);
}

/// `path`, and on in its last direction (without one: toward `wanted`), until it is six squares long. At the edge, at a gap or a wall it
/// skids round the corner. The last square is a free one.
fn without_brakes(fight: &Fight, who: usize, path: Row, wanted: Option<usize>) -> Row {
    let stage = &fight.field.stage;
    let mut way: Row = path.into_iter().take(RUNS).collect();
    let before = |way: &Row| match way.len() {
        0 | 1 => fight.at(who),
        n => way.get(n - 2).unwrap_or(fight.at(who)),
    };
    let mut on = match way.last() {
        Some(q) => stage.dir_to(before(&way), q),
        None => wanted.map_or(Dir(0), |v| fight.toward(who, v)),
    };
    let next = |q: At, dir: Dir| fight.step(q, dir).filter(|&t| !fight.shut_to(t, who));
    // how many squares it could go on that way
    let far = |q: At, dir: Dir| {
        let (mut q, mut n) = (q, 0);
        while let Some(t) = next(q, dir).filter(|_| n < RUNS) {
            (q, n) = (t, n + 1);
        }
        n
    };
    let free = |q: At| fight.who(q).is_none_or(|v| v == who);
    // (one or two more, if it would stop on somebody's head)
    while way.len() < RUNS + 2 {
        let q = way.last().unwrap_or(fight.at(who));
        if way.len() >= RUNS && free(q) {
            break;
        }
        if next(q, on).is_none() {
            let round = [1, -1, 2, -2, 3, -3, 4].map(|k: i8| (k.abs(), on.turned(k)));
            let open = round.into_iter().filter(|r| next(q, r.1).is_some());
            let Some((_, dir)) = open.min_by_key(|r| (r.0, std::cmp::Reverse(far(q, r.1)))) else {
                break;
            };
            on = dir;
        }
        let Some(t) = next(q, on) else { break };
        way.push(t);
    }
    while way.last().is_some_and(|q| !free(q)) {
        way = way.at_most(way.len() - 1);
    }
    way
}

/// Whoever is on the square it runs over is bumped, and so is it. Tells of the `bump`: where, and whom.
fn bumps(fight: &mut Fight, who: usize, _: Aim, _: At, to: At) {
    let wound =
        |s: &&crate::lasting::Stay| matches!(s.own, All::BassRecorder(Own::Wound { on }) if usize::from(on) == who);
    let Some(it) = fight.stays.iter().find(wound).map(|s| s.it()) else {
        return;
    };
    let Some(v) = fight.who(to).filter(|&v| v != who) else {
        return;
    };
    fight.does(it, say("bump").at(to).on(who).on(v));
    fight.bites(it, who, BUMP);
    if fight.against(it.by, v) {
        fight.bites(it, v, BUMP);
    }
}

// ---- TAPE SALAD

/// What the burst and the ball cost, for one of them alone.
const BURST: f64 = 0.7;
const BALL: f64 = 1.1;

/// The square of every enemy up to four squares away, and the one where it gets the most of them at once.
fn where_it_bursts(fight: &Fight, me: usize) -> Vec<At> {
    let (here, foes) = (fight.at(me), fight.near(me, 5));
    let on = |q: At| foes.only(|v| fight.far(q, v) <= 1).len();
    let mut some: Vec<At> = foes.into_iter().map(|v| fight.at(v)).collect();
    some.retain(|&q| fight.dist(here, q) <= 4);
    let most = some.iter().map(|&q| on(q)).max().unwrap_or(0);
    let near = fight.round_about(here, 4).filter(|&q| on(q) > most);
    // (of those as good the one with the most floor round it)
    let best = best_of(near, |q| {
        10.0 * on(q) as f64 + 0.1 * fight.round_about(q, 1).many() as f64
    });
    some.extend(best);
    some
}

/// The `cassette` bursts, and its `tape` lies there from then on: its middle, and who sticks to it.
fn tape_salad(fight: &mut Fight, me: usize, mid: At) {
    fight.end_all(|by, own| by == me && matches!(own, All::BassRecorder(Own::Salad { .. })));
    let squares = fight.round_about(mid, 1);
    let stuck = fight.foes_on(me, squares);
    let own = Own::Salad { mid: mid as u8, stuck };
    fight.comes_to_stay(me, own, Span::Open, say("tape").at(mid).whom(stuck));
    for v in stuck {
        fight.hit(me, v, BURST * load(stuck.len()));
    }
}

/// When the pencil has wound them all in, and when the ball comes down, in beats from the start of the turn.
const WOUND: f64 = 1.0;
const SLAM: f64 = 2.0;

/// Before it walks: the `pencil` comes down in the middle and winds up the tape, and everybody who sticks to it. They are on the middle
/// square then and beside it. Tells of the `slam`, too.
fn winds_it_up(fight: &mut Fight, it: It, mid: At, stuck: Heads) {
    let there = fight.there();
    let caught = stuck.only(|v| there.has(v)).sorted_by(|v| fight.far(mid, v));
    fight.does(it, say("pencil").at(mid).whom(caught));
    fight.later(WOUND, |fight| {
        let way = Way::slides(0.9 * WOUND).landing();
        let all: Vec<(usize, At, Way)> = caught.into_iter().map(|v| (v, mid, way)).collect();
        fight.send_all(&all);
    });
    fight.later(SLAM, |fight| {
        fight.does(it, say("slam").at(mid).whom(caught));
        for v in caught {
            fight.bites(it, v, BALL * load(caught.len()));
        }
        fight.end(it);
    });
}

// ---- GREATEST HITS

/// How hard they come back: the third best, the second best, and the best of them on the big beat.
const HITS: [f64; 3] = [0.6, 0.8, 1.2];

/// How long the tape drags somebody from one to the next, beats.
const DRAG: f64 = 0.6;

/// The three hardest hits so far, the best one last: who made it, and where. (Fewer than three: the best one again.)
fn the_best(fight: &Fight, me: usize, foe: usize) -> [(usize, At); 3] {
    let best = fight.memory.hardest(3);
    let one = |i: usize| {
        let hit = best.get(i).or(best.first());
        hit.map_or((me, fight.at(foe)), |h| (h.by.into(), h.at.into()))
    };
    [one(2), one(1), one(0)]
}

/// Where `foe` is dragged for a hit that landed on `place`: there, or as near to it as there is room, but a bit of a way from where it
/// is.
fn dragged_to(fight: &Fight, foe: usize, place: At) -> At {
    let here = fight.at(foe);
    let free = |far: u8| (0..fight.field.stage.n()).filter(move |&q| fight.free(q) && fight.dist(here, q) >= far);
    let near = |q: At| -fight.straight(q, place);
    let to = best_of(free(2), near).or_else(|| best_of(free(1), near));
    to.unwrap_or(here)
}

/// Tells of every `hit` as it lands: from where to where the tape drags the enemy, it and who made that hit first, and which of the
/// three it is (2 is the best).
fn greatest_hits(fight: &mut Fight, me: usize, foe: usize) {
    for (i, (by, place)) in the_best(fight, me, foe).into_iter().enumerate() {
        if !fight.alive(foe) || !fight.alive(me) {
            return;
        }
        fight.later(i as f64 - 2.0, |fight| {
            let (from, to) = (fight.at(foe), dragged_to(fight, foe, place));
            fight.send(foe, to, Way::slides(DRAG).landing());
            fight.tell(me, say("hit").at(from).at(fight.at(foe)).on(foe).on(by).n(i as f64));
            fight.hit(me, foe, HITS[i]);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// What `v` lost so far, in average hits of `by`.
    fn shares(fight: &Fight, v: usize, by: usize) -> Vec<f64> {
        let one = fight.field.average * fight.field.strength[by];
        losses(fight, v).iter().map(|l| f64::from(l.1) / one).collect()
    }

    fn about(a: f64, b: f64) -> bool {
        (0.91 * b..1.09 * b).contains(&a)
    }

    /// The squares of what was told by this name last.
    fn told(fight: &Fight, name: &str) -> Vec<(i8, i8)> {
        let all = log(fight).iter().rev();
        let mut its = all.filter_map(|e| match &e.what {
            What::Does { name: n, sq, .. } if n == name => Some(sq.iter().map(|s| (s.c, s.r)).collect()),
            _ => None,
        });
        its.next().unwrap_or_default()
    }

    #[test]
    fn the_copy_takes_the_same_steps() {
        let mut fight = on_stage(&[("BASS RECORDER", (0, 0)), ("TUBA", (6, 6))]);
        walks(&mut fight, 1, &[(5, 6), (4, 5), (3, 5)]);
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(1))));
        assert_eq!(told(&fight, "tape"), [(6, 6), (5, 6), (4, 5), (3, 5)]);
        assert!(about(shares(&fight, 1, 0)[0], 1.16));
        // Something has moved it since: the copy goes the rest straight, and that counts for nothing.
        fight.put(1, q(&fight, 1, 4));
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(1))));
        assert_eq!(told(&fight, "tape"), [(6, 6), (5, 6), (4, 5), (3, 5), (2, 4), (1, 4)]);
        assert!(about(shares(&fight, 1, 0)[1], 1.16));
        // It stood still: the copy falls on its head.
        walks(&mut fight, 1, &[]);
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(1))));
        assert_eq!(told(&fight, "tape"), [(1, 4)]);
        assert!(about(shares(&fight, 1, 0)[2], 0.8));
    }

    #[test]
    fn wound_on_it_runs_past_everything() {
        let who = [
            ("BASS RECORDER", (0, 3)),
            ("FLUTE", (3, 0)),
            ("TUBA", (4, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert!(about(shares(&fight, 2, 0)[0], 0.8));
        let from = sq(&fight, 2);
        walks(&mut fight, 2, &[]);
        assert_eq!(told(&fight, "runs").len(), 7, "six squares from {from:?}");
        assert_eq!(fight.now.steps, 6);
        let steps: Vec<f64> = fight.stepped(2);
        assert!(
            steps.windows(2).all(|w| (w[1] - w[0] - QUICK).abs() < 0.01),
            "{steps:?}"
        );
        assert_eq!(fight.stays.len(), 0, "and after that it is over");
    }

    #[test]
    fn whoever_is_in_the_way_is_bumped() {
        let who = [
            ("BASS RECORDER", (2, 3)),
            ("FLUTE", (2, 6)),
            ("TUBA", (6, 6)),
            ("HARP", (4, 6)),
        ];
        let mut fight = on_stage(&who);
        let way = without_brakes(&fight, 2, [q(&fight, 5, 6)].into_iter().collect(), Some(1));
        let end = way.last().unwrap();
        assert_eq!(fight.field.sq(end), crate::stage::Sq::new(0, 6), "on along the edge");
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        fight.now.through = true;
        fight.walk(2, way, 0.0, Some((bumps, Aim::All)));
        // It bumps into the Harp, a friend of its own, and into the Flute, a friend of the Recorder's.
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (3, 1));
        assert_eq!(losses(&fight, 1).len(), 0);
    }

    #[test]
    fn at_the_edge_it_skids_round_the_corner() {
        let fight = on_square(5, &[("BASS RECORDER", (0, 0)), ("TUBA", (3, 2))]);
        let up = [q(&fight, 3, 1), q(&fight, 3, 0)].into_iter().collect();
        let way: Vec<(i8, i8)> = without_brakes(&fight, 1, up, Some(0))
            .into_iter()
            .map(|q| (fight.field.sq(q).c, fight.field.sq(q).r))
            .collect();
        assert_eq!(way, [(3, 1), (3, 0), (2, 0), (1, 0), (0, 0), (0, 1)]);
    }

    #[test]
    fn a_pencil_winds_them_all_up() {
        let who = [
            ("BASS RECORDER", (0, 0)),
            ("FLUTE", (0, 1)),
            ("TUBA", (3, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        let mid = q(&fight, 3, 3);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Square(mid));
        assert!(about(shares(&fight, 2, 0)[0], 0.65 * BURST));
        walks(&mut fight, 2, &[(3, 4), (3, 5), (3, 6)]);
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 3, &[(5, 2), (6, 1), (6, 0)]);
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 0, &[]);
        // On the middle square and beside it, wherever they went.
        assert_eq!((fight.far(mid, 2), fight.far(mid, 3)), (0, 1));
        assert!(about(shares(&fight, 2, 0)[1], 0.65 * BALL));
        assert!(about(shares(&fight, 3, 0)[1], 0.65 * BALL));
        assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (0, 0));
    }

    #[test]
    fn the_three_best_come_back() {
        let who = [
            ("BASS RECORDER", (0, 0)),
            ("FLUTE", (0, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        for (me, foe, d) in [(1, 2, 40.0), (2, 0, 90.0), (3, 1, 70.0), (0, 3, 10.0)] {
            fight.hit_for(me, foe, d);
        }
        assert_eq!(the_best(&fight, 0, 2).map(|h| h.0), [1, 3, 2]);
        turn(&mut fight, 0, &[], Some((Slot::Low, Aim::Foe(2))));
        let got = shares(&fight, 2, 0);
        assert!(got[1..].iter().zip(HITS).all(|(&a, b)| about(a, b)), "{got:?}");
        // The best one landed on the Recorder itself: it gets it beside there.
        assert_eq!(fight.apart(0, 2), 1);
    }
}
