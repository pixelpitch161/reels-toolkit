//! Trombone, the artist: A dead serious painter in a red beret: what it paints is real, and what it rubs out is gone.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "TROMBONE",
    size: Size::Medium,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "One way",
            "Slaps a painted arrow under a fighter up to 3 squares away, pointing wherever it likes: off it slides, 2 squares that way. The arrow stays for one round and sends every enemy who comes onto it the same way.",
        ),
        Move::new(
            "SAD TROMBONE",
            "Turns its slide into an eraser and rubs out an enemy up to 3 squares away, a quarter on every sad note. On its turn that enemy quickly draws itself again, like a child would, and hits half as hard.",
        ),
        Move::new(
            "LOOK DOWN",
            "Pulls a painted hole under a fighter up to 4 squares away. It hangs in the air until it looks down. Then it falls. On its next turn it has to climb out first, and that takes its whole walk.",
        ),
        Move::new(
            "JUST PAINT",
            "Paints a tunnel at the edge of the stage and rails coming out of it: up to 10 squares, round any corner, through as many enemies as it can. A real train comes out and follows them.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Own(whom_and_which_way, one_way),
    Act::Foe(within_three, sad_trombone),
    Act::Foe(who_can_fall, look_down),
    Act::All(there_is_a_way, just_paint),
])
.walk(Slot::Lv2, Walk::far(1))
.walk(Slot::Lv3, Walk::STILL)
.walk(Slot::Low, Walk::STILL)
.lead(|slot, _| if matches!(slot, Slot::Lv2) { 2.25 } else { 0.0 });

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// An arrow of One way.
    Arrow {
        /// On which square.
        at: u8,
        /// Where it points.
        dir: Dir,
        /// Whether it is just sending somebody on.
        sends: bool,
    },
    /// Somebody whom SAD TROMBONE has rubbed out.
    Scribble {
        /// Who.
        on: u8,
    },
    /// The hole of LOOK DOWN.
    Hole {
        /// Who is down there.
        on: u8,
        /// On which square it is.
        at: u8,
    },
}

/// What an arrow does to an enemy it sends on.
const SENT: f64 = 0.3;
/// What it does to two of them when one falls on top of the other.
const ON_TOP: f64 = 0.7;

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Scribble { on } | Own::Hole { on, .. } => Some(on.into()),
            Own::Arrow { .. } => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let new = |at: u8| Some(to(at.into()) as u8).filter(|&q| q != at);
        match *self {
            Own::Arrow { at, dir, sends } => new(at).map(|at| Own::Arrow { at, dir, sends }.into()),
            Own::Hole { on, at } => new(at).map(|at| Own::Hole { on, at }.into()),
            Own::Scribble { .. } => None,
        }
    }

    /// Whoever was rubbed out `draws` itself again, and whoever is down in the hole `climbs` out of it, for all of its walk.
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Scribble { on } if usize::from(on) == who => fight.does(it, say("draws").on(who).at(fight.at(who))),
            Own::Hole { on, at } if usize::from(on) == who => {
                fight.does(it, say("climbs").on(who).at(at.into()));
                fight.later(CLIMBS, |fight| fight.back(who, at.into(), OUT));
            }
            _ => {}
        }
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        match *self {
            Own::Hole { on, .. } if usize::from(on) == who => Takes::Climb,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, _: usize) {
        fight.later(CLIMBS, |fight| fight.end(it));
    }

    /// (An arrow is still there on its painter's next turn: it sends whoever comes from the next one round the corner.)
    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            // (not before everybody has slid over it)
            Own::Arrow { .. } if who == it.by && it.born != fight.now.sn => fight.later(1.0, |fight| fight.end(it)),
            Own::Scribble { on } if usize::from(on) == who => fight.end(it),
            _ => {}
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        if !fight.against(it.by, who) {
            return;
        }
        match *self {
            Own::Arrow { at, dir, .. } if usize::from(at) == to && fight.at(who) == to && !sends_already(fight) => {
                fight.halt(who);
                fight.becomes(it, Own::Arrow { at, dir, sends: true });
                fight.later(fight.still_moves(who), |fight| {
                    fight.does(it, say("sends").on(who).at(to));
                    fight.bites(it, who, SENT);
                    slides(fight, who, dir);
                });
                fight.becomes(it, Own::Arrow { at, dir, sends: false });
            }
            Own::Hole { on, at } if usize::from(at) == to && usize::from(on) != who => {
                falls_on_top(fight, it, who, on.into(), to);
            }
            _ => {}
        }
    }

    fn blow(&self, _: &mut Fight, _: It, blow: &mut Blow) {
        if matches!(*self, Own::Scribble { on } if usize::from(on) == blow.me) && blow.from == Cause::Hit {
            blow.d *= 0.5;
        }
    }

    fn ends(&self, fight: &mut Fight, _: It) {
        if let Own::Hole { on, at } = *self {
            fight.back(on.into(), at.into(), OUT);
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        let (at, share) = match *self {
            Own::Arrow { at, .. } => (usize::from(at), SENT),
            Own::Hole { on, at } if usize::from(on) != who => (usize::from(at), ON_TOP),
            _ => return,
        };
        if fight.against(it.by, who) {
            floor.cost[at] += share * fight.field.average * fight.field.strength[it.by];
            floor.stops.add(at);
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Arrow { at, .. } => 0.05 + 0.05 * fight.near_to(it.by, at.into(), 2).len() as f64,
            Own::Scribble { .. } => 0.4,
            Own::Hole { .. } => 0.35,
        }
    }
}

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

// ---- One way

/// How far an arrow sends somebody, and how many beats every square of that takes.
const SLIDES: usize = 2;
const PER_SQUARE: f64 = 0.25;

/// Whom, and in which direction: all in which there is room, or, if there is none, away from the Trombone.
fn whom_and_which_way(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in within_three(fight, me) {
        let before = aims.len();
        let room = |dir: &Dir| on_it_goes(fight, foe, *dir).is_some();
        aims.extend(Dir::ALL.into_iter().filter(room).map(|dir| Aim::Dance(foe, dir)));
        if aims.len() == before {
            aims.push(Aim::Dance(foe, fight.toward(me, foe)));
        }
    }
    aims
}

/// The next square of `v` when it slides towards `dir`, if there is room.
fn on_it_goes(fight: &Fight, v: usize, dir: Dir) -> Option<At> {
    let next = fight.ahead(v, dir);
    next.filter(|&q| fight.who(q).is_none() && !fight.shut_to(q, v))
}

/// `v` slides towards `dir`, square by square, unless something on its way has got hold of it: another arrow, or whatever moves
/// or stops it there.
fn slides(fight: &mut Fight, v: usize, dir: Dir) {
    let mut at = fight.at(v);
    for i in 0..SLIDES {
        let so_far = PER_SQUARE * i as f64;
        let taken = i > 0 && (is_there_an_arrow(fight, v, at) || fight.still_moves(v) > so_far + 0.01);
        let next = on_it_goes(fight, v, dir).filter(|_| fight.alive(v) && fight.at(v) == at && !taken);
        let Some(q) = next else { return };
        fight.later(so_far + PER_SQUARE, |fight| {
            fight.send(v, q, Way::slides(PER_SQUARE).landing());
        });
        at = q;
    }
}

/// Whether another arrow is just sending somebody on: nobody goes round more than one corner in one go (that would take longer
/// than there is time for).
fn sends_already(fight: &Fight) -> bool {
    let mut arrows = fight.stays.iter();
    arrows.any(|s| matches!(s.own, All::Trombone(Own::Arrow { sends: true, .. })))
}

/// Whether an arrow lies on `q` that sends `v` on.
fn is_there_an_arrow(fight: &Fight, v: usize, q: At) -> bool {
    let mut there = fight.stays.iter().filter(|s| fight.against(s.by.into(), v));
    there.any(|s| matches!(s.own, All::Trombone(Own::Arrow { at, .. }) if usize::from(at) == q))
}

/// Tells of what it `paints`: from where, on which square, under whom, and n is where it points. That stays, an `arrow`.
fn one_way(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    let (from, at) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("paints").at(from).at(at).on(foe).n(dir.0.into()));
    fight.hit(me, foe, 0.8);
    // (over whatever arrow is there already)
    fight.end_all(|_, own| matches!(*own, All::Trombone(Own::Arrow { at: q, .. }) if usize::from(q) == at));
    let own = Own::Arrow {
        at: at as u8,
        dir,
        sends: false,
    };
    fight.comes_to_stay(me, own, Span::Open, say("arrow").at(at).n(dir.0.into()));
    slides(fight, foe, dir);
}

// ---- SAD TROMBONE

/// Its four sad notes: every one of them takes a quarter.
const NOTES: [f64; 4] = [-2.0, -1.5, -1.0, 0.0];

/// Tells of the `eraser` (from where, on which square, and whom), and of every quarter that is `gone` (n: which one). Only
/// `crumbs` are left, until its turn.
fn sad_trombone(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on) = (fight.at(me), fight.at(foe));
    fight.later(-2.75, |fight| fight.tell(me, say("eraser").at(from).at(on).on(foe)));
    for (i, beats) in NOTES.into_iter().enumerate() {
        if !fight.alive(foe) || !fight.alive(me) {
            return;
        }
        fight.later(beats, |fight| {
            fight.tell(me, say("gone").on(foe).n(i as f64));
            fight.hit(me, foe, 0.25);
        });
    }
    let on = foe as u8;
    fight.end_all(|by, own| by == me && matches!(*own, All::Trombone(Own::Scribble { on: v }) if v == on));
    fight.comes_to_stay(
        me,
        Own::Scribble { on },
        Span::Open,
        say("crumbs").on(foe).at(fight.at(foe)),
    );
}

// ---- LOOK DOWN

/// How many beats after its turn has started it is out of the hole, and how it gets there.
const CLIMBS: f64 = 2.0;
const OUT: Way = Way::flies(0.4, 0.5).landing();

fn who_can_fall(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Tells of the `hole`: from where it comes, on which square it is, and who falls. That one is `down` there until its turn.
fn look_down(fight: &mut Fight, me: usize, foe: usize) {
    let (from, at) = (fight.at(me), fight.at(foe));
    fight.later(-3.5, |fight| fight.tell(me, say("hole").at(from).at(at).on(foe)));
    fight.hit(me, foe, 1.5);
    if !fight.alive(foe) || !fight.alive(me) {
        return;
    }
    fight.leave(foe);
    let own = Own::Hole {
        on: foe as u8,
        at: at as u8,
    };
    fight.comes_to_stay(me, own, Span::Open, say("down").on(foe).at(at));
}

/// `who` falls in on top of `on`, and bounces out again beside the hole. Tells of that: who falls `on_top` of whom, in where
/// and out where.
fn falls_on_top(fight: &mut Fight, it: It, who: usize, on: usize, at: At) {
    let out = best_of(fight.spots(at, FAR), |q| -fight.straight(q, at)).unwrap_or(at);
    fight.does(it, say("on_top").on(who).on(on).at(at).at(out));
    fight.halt(who);
    fight.bites(it, who, ON_TOP);
    if fight.of(on).away {
        // (who is off the stage can't be hurt)
        fight.of_mut(on).away = false;
        fight.bites(it, on, ON_TOP);
        fight.leave(on);
    }
    if out != at {
        fight.later(BOUNCES, |fight| fight.send(who, out, Way::flies(0.45, 0.9).landing()));
    }
}

/// How many beats it takes to fall on top of somebody and to bounce out again.
const BOUNCES: f64 = 0.75;

// ---- JUST PAINT

/// Over how many squares its rails go at most, and how many of them the train passes in a beat.
const RAILS: usize = 10;
const SPEED: f64 = 6.0;
/// The four ways that rails go.
const STRAIGHT: [Dir; 4] = [Dir(6), Dir(0), Dir(4), Dir(2)];

/// How little it likes to paint a tunnel at the edge of `q`, and at which: best at the back, where everybody sees into it. None:
/// there is no edge.
fn edge(fight: &Fight, q: At) -> Option<(Dir, f64)> {
    let least = [0.0, 1.5, 1.5, 4.0];
    let open = STRAIGHT.into_iter().zip(least);
    open.into_iter()
        .find(|&(dir, _)| fight.field.stage.step(q, dir).is_none())
}

/// The shortest way for rails from `from` to the square that costs the least in `ends` (that is told how many steps it is), over
/// at most `most` squares, round everything that stands there, everybody of its own side, and the squares that are `used`:
/// without `from`, the nearest first.
fn on_rails(
    fight: &Fight,
    me: usize,
    from: At,
    used: Squares,
    most: usize,
    ends: impl Fn(At, f64) -> Option<f64>,
) -> Option<Row> {
    let mut before = [None::<u8>; SQUARES];
    let mut line = List::<SQUARES>::new();
    let mut steps = [0u8; SQUARES];
    line.push(from);
    let here = ends(from, 0.0);
    let (mut best, mut least) = (here.map(|_| from), here.unwrap_or(f64::INFINITY));
    let mut i = 0;
    while let Some(q) = line.get(i) {
        i += 1;
        if usize::from(steps[q]) >= most {
            continue;
        }
        for t in STRAIGHT.into_iter().filter_map(|dir| fight.step(q, dir)) {
            let friend = fight.who(t).is_some_and(|v| !fight.against(me, v));
            if t == from || before[t].is_some() || used.has(t) || friend || fight.shut(t) {
                continue;
            }
            (before[t], steps[t]) = (Some(q as u8), steps[q] + 1);
            line.push(t);
            if let Some(cost) = ends(t, steps[t].into()).filter(|&c| c < least) {
                (best, least) = (Some(t), cost);
            }
        }
    }
    let mut row = Row::new();
    let mut q = best?;
    while q != from {
        row.push(q);
        q = before[q]?.into();
    }
    Some(row.reversed())
}

/// How many squares the train shall have for its run before it meets anybody: the first of these that costs it nobody.
const RUN_UPS: [f64; 3] = [3.0, 1.0, 0.0];

/// The squares of its rails, from the tunnel on: through one enemy, from there to the next one, and out at an edge if that is
/// near enough. The ones that meet the most enemies, and of those the ones that meet the weakest first.
fn rails(fight: &Fight, me: usize) -> Option<Row> {
    let foes = fight.foes(me);
    let through = |(first, run): (usize, f64)| -> Option<Row> {
        let at = fight.at(first);
        let start = |q: At, steps: f64| edge(fight, q).map(|e| e.1 + 2.0 * (steps - run).abs());
        let mut row = on_rails(fight, me, at, Squares::NONE, RAILS - 1, start)?.reversed();
        row.push(at);
        loop {
            let (last, left) = (row.last()?, RAILS - row.len());
            let used: Squares = row.into_iter().collect();
            let next = |q: At, steps: f64| {
                let there = foes.into_iter().any(|v| fight.at(v) == q && !used.has(q));
                there.then_some(steps)
            };
            let more = on_rails(fight, me, last, used, left, next).filter(|more| !more.is_empty());
            let Some(more) = more else {
                // and out
                let end = |q: At, steps: f64| edge(fight, q).filter(|_| q != last).map(|e| e.1 + steps);
                for q in on_rails(fight, me, last, used, left, end).unwrap_or(Row::new()) {
                    row.push(q);
                }
                return Some(row);
            };
            for q in more {
                row.push(q);
            }
        }
    };
    let all = foes.into_iter().flat_map(|v| RUN_UPS.map(|run| (v, run)));
    let all = all.filter_map(|way| Some((way, through(way)?)));
    let good = |((v, run), row): ((usize, f64), Row)| {
        let met = foes.into_iter().filter(|&w| row.has(fight.at(w))).count();
        met as f64 + 0.1 * run - 0.0003 * f64::from(fight.hp(v)) - 0.001 * row.len() as f64
    };
    best_of(all, good).map(|(_, row)| row)
}

fn there_is_a_way(fight: &Fight, me: usize) -> bool {
    rails(fight, me).is_some()
}

/// Tells of the `rails`: their squares from the tunnel on, whom the train meets, one after the other, and n is on which of the
/// squares it meets the first one: that is on the big beat. And of the `tunnels`: at which edge of the first square (n), and, if
/// the last one lies at an edge as well, a second one there (as another `tunnel`).
fn just_paint(fight: &mut Fight, me: usize) {
    let Some(row) = rails(fight, me) else { return };
    let foes = fight.foes(me);
    let met = row.into_iter().enumerate();
    let met = met.filter_map(|(i, q)| Some((i, foes.into_iter().find(|&v| fight.body(v).has(q))?)));
    let mut whom: Vec<(usize, usize)> = Vec::new();
    for (i, v) in met {
        if whom.iter().all(|w| w.1 != v) {
            whom.push((i, v));
        }
    }
    let first = whom.first().map_or(0, |w| w.0);
    let named: Heads = whom.iter().map(|w| w.1).collect();
    fight.later(-3.5, |fight| {
        fight.tell(me, say("rails").all(row).whom(named).n(first as f64));
        for (i, q) in [row.first(), row.last().filter(|_| row.len() > 1)]
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some((dir, _)) = edge(fight, q) {
                fight.tell(me, say("tunnel").at(q).n(f64::from(dir.0) + 10.0 * i as f64));
            }
        }
    });
    for (i, v) in whom {
        let share = if i == first { 2.4 } else { 1.2 };
        fight.later((i - first) as f64 / SPEED, |fight| {
            fight.hit(me, v, share);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_slides_off_and_the_arrow_sends_the_next_one() {
        let mut fight = on_stage(&[
            ("TROMBONE", (0, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 3)),
        ]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Dance(2, Dir(2)));
        assert_eq!(sq(&fight, 2), (3, 5));
        walks(&mut fight, 3, &[(5, 3), (4, 3), (3, 3)]);
        assert_eq!(
            (sq(&fight, 3), losses(&fight, 3).len()),
            ((3, 4), 1),
            "up to its friend"
        );
        // On its next turn the old arrow sends whoever comes from the new one round the corner.
        walks(&mut fight, 3, &[(4, 4), (5, 3)]);
        turn(
            &mut fight,
            0,
            &[(1, 3), (2, 3)],
            Some((Slot::Ability, Aim::Dance(3, Dir(4)))),
        );
        assert_eq!((sq(&fight, 3), losses(&fight, 3).len()), ((3, 4), 3));
        assert_eq!(fight.stays.len(), 1, "only the new one is left");
    }

    #[test]
    fn a_quarter_on_every_note_and_then_a_scribble_hits_half_as_hard() {
        let mut fight = on_stage(&[("TROMBONE", (2, 3)), ("FLUTE", (4, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        assert_eq!(losses(&fight, 1).len(), 4);
        play_flute(&mut fight);
        play_flute(&mut fight);
        let lost = losses(&fight, 0);
        assert!(2 * lost[0].1 < lost[1].1 + 25, "{lost:?}");
        assert!(3 * lost[0].1 > lost[1].1, "{lost:?}");
    }

    /// The Flute hits the Trombone with its ability, on a turn of its own.
    fn play_flute(fight: &mut Fight) {
        turn(fight, 1, &[], Some((Slot::Ability, Aim::Foe(0))));
    }

    #[test]
    fn it_climbs_out_for_its_whole_walk() {
        let mut fight = on_stage(&[
            ("TROMBONE", (0, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (5, 3)),
        ]);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert!(fight.of(2).away && !fight.foes(0).has(2));
        // Another one falls on top of it, and bounces out again.
        walks(&mut fight, 3, &[(4, 3), (3, 3), (2, 3)]);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        assert!(sq(&fight, 3) != (3, 3) && fight.who(q(&fight, 3, 3)).is_none());
        walks(&mut fight, 2, &[(4, 4), (5, 5)]);
        assert_eq!((sq(&fight, 2), fight.of(2).away, fight.stays.len()), ((3, 3), false, 0));
    }

    #[test]
    fn nothing_else_walks_whoever_climbs_out() {
        // The Harp's pup is there first, and would charm the Tuba over to it.
        let mut fight = on_stage(&[
            ("TROMBONE", (0, 3)),
            ("HARP", (6, 0)),
            ("TUBA", (3, 3)),
            ("OBOE", (0, 6)),
        ]);
        let pup = q(&fight, 6, 3);
        play_at(&mut fight, 1, Slot::Lv2, Aim::Square(pup));
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        walks(&mut fight, 2, &[]);
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((3, 3), 1));
        // On its next turn it can.
        walks(&mut fight, 2, &[]);
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((5, 3), 2));
    }

    #[test]
    fn the_train_goes_round_corners_through_all_of_them() {
        let mut fight = on_stage(&[
            ("TROMBONE", (0, 6)),
            ("OBOE", (2, 1)),
            ("TUBA", (2, 2)),
            ("HARP", (4, 4)),
        ]);
        let row = rails(&fight, 0).unwrap();
        assert!(
            row.len() <= RAILS && !row.has(q(&fight, 2, 1)),
            "not over its own friend"
        );
        assert!(edge(&fight, row.first().unwrap()).is_some());
        play(&mut fight, 0, Slot::Low);
        let (tuba, harp) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((tuba.len(), harp.len(), losses(&fight, 1).len()), (1, 1, 0));
        let (more, less) = (tuba[0].1.max(harp[0].1), tuba[0].1.min(harp[0].1));
        assert!(more > less + less / 2, "the first one gets the most");
    }
}
