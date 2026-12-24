//! Contrabass, the elephant: A big gentle elephant that never looks where it is going, or where it sits down.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CONTRABASS",
    size: Size::Heavy,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Backing track",
            "Walks backwards without looking, beep, beep, beep, and on the big beat sits down: on the enemy right behind it, and half on whoever stands to the left and right of that one. Then it gets up again.",
        ),
        Move::new(
            "SLAP BASS",
            "Jumps onto the near end of a row, and its five squares tip like a seesaw. The enemy furthest out flies up, the further out the higher, and comes down on a friend's head, or behind the Contrabass.",
        ),
        Move::new(
            "NEVER FORGETS",
            "Its trunk swats an enemy up to 3 squares away, and it ties a knot in it so as not to forget. Until its next turn every hit it takes ties one more. Then they all come undone: one whack each, for whoever tied it, wherever they stand.",
        ),
        Move::new(
            "THE ELEPHANT",
            "A mouse runs in. The Contrabass turns into a huge elephant, panics and runs up to 8 squares criss-cross over the stage, two a beat. Every enemy in its way is trampled, as often as it comes past.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(behind_it, backing_track),
        Act::Own(seesaws, slap_bass),
        Act::Foe(within_three, never_forgets),
        Act::All(can_run, the_elephant),
    ])
    // (it goes backwards: the last step of its way has to lead towards somebody)
    .walk(Slot::Ability, Walk::far(3))
    .ways(Slot::Ability, backwards)
    .walk(Slot::Low, Walk::STILL),
);

/// How many knots fit into its trunk: they all come undone in the first half of its next turn.
const KNOTS: usize = 5;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The knots of NEVER FORGETS.
    Knots {
        /// Who tied them, one after the other.
        tied: List<KNOTS>,
    },
}

impl Lasts for Own {
    /// Another hit, another knot.
    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, took: u16) {
        let Own::Knots { mut tied } = *self;
        if blow.foe == it.by && took > 0 && fight.against(blow.me, it.by) && tied.len() < KNOTS {
            tied.push(blow.me);
            fight.becomes(it, Own::Knots { tied });
            fight.does(it, say("ties").on(blow.me).n(tied.len() as f64));
        }
    }

    /// They all come undone, and it remembers everybody. (The drawing of the move that it plays in this turn is told when its
    /// trunk is `free` again.)
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Knots { tied } = *self;
        if who != it.by {
            return;
        }
        let one = if tied.len() <= 3 { 0.5 } else { 0.25 };
        let when = |i: usize| 0.5 + one * i as f64;
        fight.tell(it.by, say("free").n(when(tied.len() - 1) - 3.0));
        for (i, v) in tied.into_iter().enumerate() {
            fight.later(when(i), |fight| {
                let whom = if fight.alive(v) {
                    say("undone").on(v).at(fight.at(v))
                } else {
                    say("undone")
                };
                fight.does(it, whom.n((tied.len() - i) as f64));
                fight.bites(it, v, 0.6);
            });
        }
        fight.later(when(tied.len() - 1), |fight| fight.end(it));
    }

    fn worth(&self, fight: &Fight, _: It) -> f64 {
        let Own::Knots { tied } = *self;
        // (and somebody is going to tie one more)
        0.3 + 0.55 * tied.into_iter().filter(|&v| fight.alive(v)).count() as f64
    }
}

// ---- Backing track

/// Its ways: up to every enemy, and the last step leads towards that one. It stays where it is only where no such way leads
/// to an enemy right next to it.
fn backwards(fight: &Fight, me: usize, steps: u8) -> Vec<Row> {
    let walks = fight.walks(me, steps, Walk::USUAL);
    let stops = fight.floor(me).stops;
    let mut ways = Vec::new();
    for foe in fight.near(me, steps + 1) {
        let on = fight.at(foe);
        let so_far = ways.len();
        for q in fight.round_about(on, 1) {
            if q == on || !walks.ends.has(q) {
                continue;
            }
            let towards = fight.field.stage.dir_to(q, on);
            if fight.step(q, towards) != Some(on) {
                continue;
            }
            // (straight on, or else nearly)
            let way = [0, 1, -1].into_iter().find_map(|k| {
                let dir = towards.turned(k);
                let before = fight.step(q, dir.turned(4))?;
                if !walks.ends.has(before) || walks.steps[before] >= steps || stops.has(before) {
                    return None;
                }
                let mut way = walks.path(before);
                way.push(q);
                Some(way)
            });
            ways.extend(way);
        }
        if ways.len() == so_far && fight.apart(me, foe) == 1 {
            ways.push(Row::new());
        }
    }
    ways
}

/// Who is right behind it, after its last step backwards.
fn behind_it(fight: &Fight, me: usize) -> Heads {
    let (at, path) = (fight.at(me), fight.now.path);
    let before = match path.len() {
        0 => None,
        1 => Some(fight.now.start.into()),
        n => path.get(n - 2),
    };
    let went = before.map(|q| fight.field.stage.dir_to(q, at));
    fight.near(me, 1).only(|v| {
        let dir = fight.toward(me, v);
        fight.step(at, dir).is_some_and(|q| fight.body(v).has(q)) && went.is_none_or(|went| went.apart(dir) <= 1)
    })
}

/// Tells where it `sits`: from where, and on which square, then on whom, and whom else that catches on either side.
fn backing_track(fight: &mut Fight, me: usize, foe: usize) {
    let (at, dir) = (fight.at(me), fight.toward(me, foe));
    let on = fight.step(at, dir).unwrap_or(fight.at(foe));
    let beside: Squares = [-1, 1]
        .into_iter()
        .filter_map(|k| fight.step(at, dir.turned(k)))
        .collect();
    let too = fight.foes_on(me, beside).only(|v| v != foe);
    let mut whom = Heads::new();
    whom.push(foe);
    too.into_iter().for_each(|v| whom.push(v));
    fight.tell(me, say("sits").at(at).at(on).whom(whom));
    fight.hit(me, foe, 1.0);
    for v in too {
        fight.hit(me, v, 0.5);
    }
}

// ---- SLAP BASS

/// The squares of the seesaw from its near end `near` towards `dir`: five, or as many as there are.
fn plank(fight: &Fight, near: At, dir: Dir) -> Row {
    let mut squares = Row::new();
    squares.push(near);
    for q in fight.row(near, dir, Line::runs(4)) {
        if fight.shut(q) {
            break;
        }
        squares.push(q);
    }
    squares
}

/// The enemy furthest out on that `plank`, and how many squares it is away from its near end. (Who is dug in doesn't fly.)
fn furthest_out(fight: &Fight, me: usize, plank: Row) -> Option<(usize, usize)> {
    (1..plank.len()).rev().find_map(|i| {
        let there = Squares::just(plank.get(i)?);
        let v = fight.foes_on(me, there).only(|v| !fight.of(v).dug).first()?;
        Some((v, i))
    })
}

/// The seesaws it can jump onto, by their two ends. It always jumps forwards: straight on (over somebody's head or a gap,
/// too), or slantwise.
fn seesaws(fight: &Fight, me: usize) -> Vec<Aim> {
    let (at, stage) = (fight.at(me), &fight.field.stage);
    let mut aims = Vec::new();
    if fight.of(me).dug {
        return aims;
    }
    for dir in Dir::ALL.into_iter().filter(|dir| !dir.slant()) {
        let free = |q: &At| fight.free(*q) && !fight.parted(at, *q);
        let next = fight.step(at, dir).filter(free);
        let straight_on = next.or_else(|| stage.find(fight.field.sq(at) + dir + dir).filter(free));
        let slantwise = [-1, 1].map(|k| fight.step(at, dir.turned(k)).filter(free));
        for near in [straight_on, slantwise[0], slantwise[1]].into_iter().flatten() {
            let plank = plank(fight, near, dir);
            if plank.len() >= 3 && furthest_out(fight, me, plank).is_some() {
                aims.extend(plank.last().map(|end| Aim::Spots(near, end)));
            }
        }
    }
    aims
}

/// Tells of the `plank`: its squares, the near end first, who flies, and how far out that one stood. Then where it `lands`:
/// first on whose head, if it is somebody's, and then on which square.
fn slap_bass(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Spots(near, end) = aim else { return };
    let plank = plank(fight, near, fight.field.stage.dir_to(near, end));
    let Some((foe, out)) = furthest_out(fight, me, plank) else {
        return;
    };
    let (from, out) = (fight.at(me), out as f64);
    fight.tell(me, say("plank").all(plank).on(foe).n(out));
    fight.send(me, near, Way::flies(1.0, 1.3).landing());
    fight.hit(me, foe, 0.6 + 0.2 * out);
    if !fight.alive(foe) {
        return;
    }
    let its = fight.at(foe);
    let friends = fight.mates(foe).only(|v| v != foe && !fight.of(v).away);
    let near_one = |v: usize| -fight.straight(its, fight.at(v));
    let on_one = best_of(friends.only(|v| fight.beside(fight.at(v), from).is_some()), near_one);
    let lands = on_one.and_then(|v| fight.beside(fight.at(v), from)).unwrap_or(from);
    let mut said = say("lands").on(foe).at(lands).n(1.2 + 0.6 * out);
    if let Some(v) = on_one {
        said = said.on(v).at(fight.at(v));
    }
    fight.tell(me, said);
    fight.send(foe, lands, Way::flies(1.0, 1.2 + 0.6 * out));
    if let Some(v) = on_one {
        fight.later(1.0, |fight| {
            fight.hit(me, v, 0.5);
        });
    }
}

// ---- NEVER FORGETS

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

/// Tells whom it `swats`, and where that one stands. Then the `knots` stay.
fn never_forgets(fight: &mut Fight, me: usize, foe: usize) {
    fight.tell(me, say("swats").on(foe).at(fight.at(foe)));
    fight.hit(me, foe, 1.0);
    let mut tied = List::new();
    tied.push(foe);
    fight.comes_to_stay(me, Own::Knots { tied }, Span::Open, say("knots").on(foe));
}

// ---- THE ELEPHANT

/// How many squares it runs, two a beat.
const RUN: usize = 8;

/// Where it runs, and what happens on the way.
#[derive(Clone, Copy)]
struct Run {
    /// The squares, one after the other, without the one it starts from.
    way: List<RUN>,
    /// Which way the last step went, and how many before it went the same way.
    dir: Option<Dir>,
    straight: u8,
    /// Whom it has run over, and on which step (from 1) that was.
    over: List<RUN>,
    on: List<RUN>,
    /// How well it runs.
    score: f64,
}

impl Run {
    /// How often it has run over `v`.
    fn times(&self, v: usize) -> usize {
        self.over.into_iter().filter(|&w| w == v).count()
    }

    /// The step that comes on the big beat: one on which it runs over somebody, with not more than three after it.
    fn main(&self) -> Option<usize> {
        let fits = |&k: &usize| (3..=6).contains(&k) && self.way.len() <= k + 3;
        self.on.into_iter().filter(fits).min_by_key(|k| k.abs_diff(5))
    }
}

/// How it runs: criss-cross, with long legs and sharp corners, over every enemy it can get to; over one that is alone twice.
/// It looks one step after the other for the best ways so far.
fn runs(fight: &Fight, me: usize) -> Option<Run> {
    const WAYS: usize = 20;
    let (from, foes) = (fight.at(me), fight.foes(me));
    let most = foes.len() + 1;
    // (what it is worth to run over `v` once more)
    let again = |run: &Run, v: usize| match run.times(v) {
        0 => 2.5,
        1 if foes.len() == 1 => 2.5,
        1 => 1.0,
        _ => 0.0,
    };
    let mut ways = vec![Run {
        way: List::new(),
        dir: None,
        straight: 0,
        over: List::new(),
        on: List::new(),
        score: 0.0,
    }];
    let mut best: Option<(Run, f64)> = None;
    for step in 1..=RUN {
        let mut next: Vec<(Run, f64)> = Vec::with_capacity(ways.len() * 8);
        for run in &ways {
            let q = run.way.last().unwrap_or(from);
            for dir in Dir::ALL {
                let Some(to) = fight.step(q, dir).filter(|&t| !fight.shut_to(t, me)) else {
                    continue;
                };
                let mut run = *run;
                let turn = run.dir.map_or(0, |d| d.apart(dir));
                run.score += match (turn, run.straight) {
                    (0, 0..=2) => 0.12,
                    (2 | 3, 2..) => 0.3,
                    (2 | 3, _) => 0.05,
                    (4, _) => -0.4,
                    _ => -0.15,
                };
                run.score += if run.way.has(to) || to == from { -0.2 } else { 0.05 };
                run.straight = if turn == 0 { run.straight + 1 } else { 1 };
                run.dir = Some(dir);
                run.way.push(to);
                match fight.who(to).filter(|&v| v != me) {
                    Some(v) if !fight.against(me, v) => run.score -= 3.0,
                    // (whoever is in its way is trampled, so it doesn't come past there any more)
                    Some(v) if run.times(v) == 2 || run.over.len() == most => continue,
                    Some(v) => {
                        run.score += again(&run, v);
                        run.over.push(v);
                        run.on.push(step);
                    }
                    None => {}
                }
                let done = run.score
                    + match run.main() {
                        Some(5) => 1.0,
                        Some(4) => 0.7,
                        Some(_) => 0.2,
                        None => 0.0,
                    };
                let stops = fight.free(to) || to == from;
                if stops && !run.over.is_empty() && best.is_none_or(|(_, most)| done > most) {
                    best = Some((run, done));
                }
                // Whom it can still get to: it has to get off that one again, too.
                let left = RUN - step;
                let hope = |v: usize| {
                    let far = usize::from(fight.dist(to, fight.at(v))).max(2);
                    if far < left {
                        again(&run, v) * 0.9_f64.powi(far as i32)
                    } else {
                        0.0
                    }
                };
                let hopes = if run.over.len() < most {
                    foes.into_iter().map(hope).fold(0.0, f64::max)
                } else {
                    0.0
                };
                next.push((run, run.score + hopes));
            }
        }
        next.sort_by(|a, b| b.1.total_cmp(&a.1));
        // (not too many that are nearly the same)
        let mut kept: Vec<Run> = Vec::with_capacity(WAYS);
        for (run, _) in next {
            let alike = |other: &&Run| other.way.last() == run.way.last() && other.over == run.over;
            if kept.iter().filter(alike).count() < 2 {
                kept.push(run);
            }
            if kept.len() == WAYS {
                break;
            }
        }
        ways = kept;
    }
    best.map(|(run, _)| run)
}

fn can_run(fight: &Fight, me: usize) -> bool {
    !fight.of(me).dug && runs(fight, me).is_some()
}

/// Tells of its `run`: from which square, and over which ones, two a beat; its number is the step that comes on the big beat,
/// from 1. And every time it runs over somebody, whom it `tramples` and where.
fn the_elephant(fight: &mut Fight, me: usize) {
    let Some(run) = runs(fight, me) else { return };
    let main = run.main().unwrap_or(run.way.len().min(5)) as f64;
    let on = |step: usize| 0.5 * (step as f64 - main);
    fight.tell(me, say("run").at(fight.at(me)).all(run.way).n(main));
    for (v, step) in run.over.into_iter().zip(run.on) {
        fight.later(on(step), |fight| {
            if fight.alive(me) {
                fight.tell(me, say("tramples").on(v).at(fight.at(v)).n(step as f64));
                fight.hit(me, v, 1.3);
            }
        });
    }
    let (last, end) = (run.way.len(), run.way.last().unwrap_or(fight.at(me)));
    // (off the floor, as far as the dust is concerned)
    let way = Way::flies(0.5 * last as f64, 0.01).landing();
    fight.later(on(last), |fight| fight.send(me, end, way));
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_backs_up_and_sits_down_on_who_is_behind_it() {
        let who = [
            ("CONTRABASS", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (4, 3)),
            ("HARP", (4, 4)),
        ];
        let mut fight = on_stage(&who);
        let ways = backwards(&fight, 0, 3);
        let straight = [q(&fight, 1, 3), q(&fight, 2, 3), q(&fight, 3, 3)];
        assert!(ways.iter().any(|w| w.into_iter().eq(straight)));
        let done = turn(
            &mut fight,
            0,
            &[(1, 3), (2, 3), (3, 3)],
            Some((Slot::Ability, Aim::Foe(2))),
        );
        assert_eq!(done, crate::record::Play::Move(Slot::Ability));
        let (on, beside) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((on.len(), beside.len()), (1, 1));
        assert!(on[0].1 > beside[0].1);
    }

    #[test]
    fn it_never_sits_down_on_who_is_in_front_of_it() {
        let mut fight = on_stage(&[("CONTRABASS", (3, 3)), ("TUBA", (4, 3))]);
        let ways = backwards(&fight, 0, 3);
        assert!(!ways.is_empty());
        for way in ways {
            let mut path: Vec<(i8, i8)> = Vec::new();
            for t in way {
                let s = fight.field.sq(t);
                path.push((s.c, s.r));
            }
            let mut there = on_stage(&[("CONTRABASS", (3, 3)), ("TUBA", (4, 3))]);
            walks(&mut there, 0, &path);
            assert!(behind_it(&there, 0).has(1), "{path:?} ends with its back to the Tuba");
        }
        walks(&mut fight, 0, &[(3, 2), (3, 3)]);
        assert!(!behind_it(&fight, 0).has(1) && within_three(&fight, 0).has(1));
    }

    #[test]
    fn the_further_out_the_higher_and_down_on_a_friend() {
        let who = [
            ("CONTRABASS", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (5, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        let (near, end) = (q(&fight, 1, 3), q(&fight, 5, 3));
        play_at(&mut fight, 0, Slot::Lv2, Aim::Spots(near, end));
        assert_eq!(sq(&fight, 0), (1, 3));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        assert_eq!(fight.dist(fight.at(2), fight.at(3)), 1);
        // Nearer to the middle of the plank it flies lower.
        let mut other = on_stage(&[("CONTRABASS", (0, 3)), ("TUBA", (3, 3))]);
        play_at(&mut other, 0, Slot::Lv2, Aim::Spots(near, end));
        assert_eq!(sq(&other, 1), (0, 3), "behind the Contrabass");
        assert!(losses(&other, 1)[0].1 < losses(&fight, 2)[0].1);
    }

    #[test]
    fn it_jumps_over_who_stands_on_the_near_end() {
        let who = [
            ("CONTRABASS", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (1, 3)),
            ("HARP", (6, 3)),
        ];
        let mut fight = on_stage(&who);
        let (near, end) = (q(&fight, 2, 3), q(&fight, 6, 3));
        play_at(&mut fight, 0, Slot::Lv2, Aim::Spots(near, end));
        assert_eq!(losses(&fight, 3).len(), 1);
        assert_eq!(losses(&fight, 2).len(), 1, "the Harp has come down on it");
    }

    #[test]
    fn every_hit_ties_a_knot_and_each_knot_whacks_who_tied_it() {
        let who = [
            ("CONTRABASS", (0, 0)),
            ("FLUTE", (0, 6)),
            ("TUBA", (3, 0)),
            ("HARP", (1, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert_eq!(losses(&fight, 2).len(), 1);
        // Two hits by the Harp, wherever it is by then, and one by the Tuba.
        for v in [3, 2, 3] {
            fight.hit(v, 0, 0.1);
        }
        let tied = |fight: &Fight| {
            let first = fight.stays_of(0).next().map(|(_, own)| match own {
                All::Contrabass(Own::Knots { tied }) => tied.into_iter().collect::<Vec<_>>(),
                _ => Vec::new(),
            });
            first.unwrap_or_default()
        };
        assert_eq!(tied(&fight), [2, 3, 2, 3]);
        // Nobody else's turn undoes them.
        walks(&mut fight, 3, &[(2, 1), (3, 2), (4, 3)]);
        assert_eq!(losses(&fight, 3).len(), 0);
        walks(&mut fight, 0, &[(1, 1)]);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (3, 2));
        assert!(tied(&fight).is_empty());
    }

    #[test]
    fn one_alone_is_run_over_twice_wherever_it_stands() {
        for c in 0..7 {
            for r in 0..7 {
                if (c, r) == (3, 1) {
                    continue;
                }
                let mut fight = on_stage(&[("CONTRABASS", (3, 1)), ("TUBA", (c, r))]);
                play(&mut fight, 0, Slot::Low);
                let n = losses(&fight, 1).len();
                assert_eq!(n, 2, "a Tuba on {c}, {r}");
                assert!(fight.free(fight.at(1)) || fight.at(0) != fight.at(1));
            }
        }
    }

    #[test]
    fn the_run_goes_square_by_square_over_everybody() {
        let who = [
            ("CONTRABASS", (0, 0)),
            ("FLUTE", (1, 1)),
            ("TUBA", (3, 3)),
            ("HARP", (5, 2)),
        ];
        let mut fight = on_stage(&who);
        let run = runs(&fight, 0).unwrap();
        let mut q = fight.at(0);
        for t in run.way {
            assert_eq!(fight.dist(q, t), 1);
            q = t;
        }
        assert!(run.main().is_some(), "somebody is run over on the big beat");
        play(&mut fight, 0, Slot::Low);
        assert!(!losses(&fight, 2).is_empty() && !losses(&fight, 3).is_empty());
        assert!(losses(&fight, 1).is_empty(), "its friend isn't");
        assert_eq!(fight.at(0), q);
    }
}
