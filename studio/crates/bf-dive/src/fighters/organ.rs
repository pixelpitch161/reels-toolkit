//! Organ, the haunted cathedral: It hardly moves; its ghosts do the work, and two eyes in the dark show you where they are hiding.

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "ORGAN",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Haunted pipes",
            "A new pipe shoots up, and the ghost flies into it from the Organ or from its last pipe, up to 4 squares, straight through every enemy on the way. The old pipe sinks.",
        ),
        Move::new(
            "REST IN PEACE",
            "A huge sleepy ghost drops onto an enemy up to 4 squares away and sleeps there for one round. Every enemy who plays within 2 squares of it wakes it up and gets its pillow in the face.",
        ),
        Move::new(
            "ORGAN DONOR",
            "A phantom swaps the instrument of an enemy up to 4 squares away for a rubber chicken: on its next turn it can only squeak. Then the Organ shoots the instrument back home, through everybody in the way.",
        ),
        Move::new(
            "TOCCATA",
            "A ghost choir, one row as wide as the stage, rises at one edge and walks right across, two squares on every turn. There is one gap in it. Enemies who aren't in the gap when it passes are hit.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::Own(flights, haunted_pipes),
    Act::Foe(within_four, rest_in_peace),
    Act::Foe(who_has_one, organ_donor),
    Act::Own(edges, toccata),
]));

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The pipe of Haunted pipes, with the ghost in it.
    Pipe {
        /// Its square.
        at: u8,
    },
    /// The ghost of REST IN PEACE, asleep.
    Sleeper {
        /// Where it lies.
        at: u8,
        /// The last turn in which it has heard somebody play.
        heard: u16,
    },
    /// The rubber chicken of ORGAN DONOR.
    Chicken {
        /// In whose ball it is.
        on: u8,
    },
    /// The ghost choir of TOCCATA.
    Choir(Choir),
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Chicken { on } => Some(on.into()),
            _ => None,
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Pipe { at } => Squares::just(at.into()),
            _ => Squares::NONE,
        }
    }

    fn bars(&self, fight: &Fight, _: It) -> Squares {
        match *self {
            Own::Choir(choir) => choir.stands_on(fight),
            _ => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let to = |at: u8| to(at.into()) as u8;
        match *self {
            Own::Pipe { at } => Some(Own::Pipe { at: to(at) }.into()),
            Own::Sleeper { at, heard } => Some(Own::Sleeper { at: to(at), heard }.into()),
            _ => None,
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if who != it.by {
            return;
        }
        match *self {
            Own::Sleeper { .. } => fight.end(it),
            Own::Chicken { on } => shoots_it_home(fight, it, on.into()),
            _ => {}
        }
    }

    /// The chicken squeaks instead. The sleeping ghost hears every move near it: once that is over, it wakes up
    /// ([`Lasts::turn_ends`]).
    fn spoils(&self, fight: &mut Fight, it: It, who: usize, _: Slot, aim: Aim) -> bool {
        match *self {
            Own::Chicken { on } if usize::from(on) == who => {
                squeaks(fight, it, who, aim);
                return true;
            }
            Own::Sleeper { at, .. } if is_heard(fight, it, at, who) => {
                let heard = fight.now.sn;
                fight.becomes(it, Own::Sleeper { at, heard });
            }
            _ => {}
        }
        false
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(*self, Own::Sleeper { heard, .. } if heard == fight.now.sn && who != it.by) && fight.is_real() {
            fight.later(WAKES, |fight| wakes_up(fight, it, who));
        }
    }

    /// (A head doesn't wait for that: there it wakes up at once.)
    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, _: u16) {
        let sn = fight.now.sn;
        if let Own::Sleeper { at, heard } = *self
            && heard != sn
            && !fight.is_real()
            && blow.from == Cause::Hit
            && is_heard(fight, it, at, blow.me)
        {
            fight.becomes(it, Own::Sleeper { at, heard: sn });
            wakes_up(fight, it, blow.me);
        }
    }

    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        // (it would be a pity about a special)
        if matches!(*self, Own::Chicken { on } if usize::from(on) == who) {
            limits.specials = false;
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, _: usize, beat: u8) {
        if let Own::Choir(choir) = *self
            && beat == 4
            && it.born != fight.now.sn
        {
            choir.walks_on(fight, it);
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Pipe { at } => 0.1 + 0.1 * fight.near_to(it.by, at.into(), 3).len() as f64,
            Own::Sleeper { at, .. } => 0.1 + 0.25 * fight.near_to(it.by, at.into(), 3).len() as f64,
            // the shot, and most of a hit
            Own::Chicken { .. } => 1.3,
            Own::Choir(choir) => choir.is_worth(fight, it),
        }
    }
}

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

// ---- Haunted pipes

/// The pipe of `me`, and its square.
fn pipe(fight: &Fight, me: usize) -> Option<(It, At)> {
    fight.stays_of(me).find_map(|(it, own)| match own {
        All::Organ(Own::Pipe { at }) => Some((it, at.into())),
        _ => None,
    })
}

/// A flight of the ghost from `from` towards `dir`, up to 4 squares: where the new pipe comes up, and the enemies it flies
/// through on its way there, the first of them first. The pipe is behind as many of them as there can be; where there is no
/// room behind the first one it comes up beside it, and the ghost turns off after that one.
fn flight(fight: &Fight, me: usize, from: At, dir: Dir) -> Option<(At, Heads)> {
    let mut through = Heads::new();
    let mut best: Option<(At, Heads)> = None;
    for q in fight.row(from, dir, Line::flies(4)) {
        match fight.who(q) {
            Some(v) if fight.against(me, v) && !through.has(v) => through.push(v),
            None if fight.free(q) && best.map_or(0, |b| b.1.len()) < through.len() => best = Some((q, through)),
            _ => {}
        }
    }
    let first = through.first()?;
    best.or_else(|| {
        let at = fight.at(first);
        let on = |&q: &At| f64::from(fight.field.stage.dir_to(at, q).apart(dir));
        let beside = fight.spots(at, 1).into_iter().min_by(|p, q| on(p).total_cmp(&on(q)))?;
        Some((beside, through.at_most(1)))
    })
}

/// Everywhere the ghost can fly from the Organ or from its last pipe with somebody in its way.
fn flights(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut all = Vec::new();
    for from in [Some(fight.at(me)), pipe(fight, me).map(|p| p.1)].into_iter().flatten() {
        for dir in Dir::ALL {
            if let Some((to, _)) = flight(fight, me, from, dir) {
                let aim = Aim::Spots(from, to);
                if !all.contains(&aim) {
                    all.push(aim);
                }
            }
        }
    }
    all
}

/// Tells how the ghost `flies`: from where, into which new pipe, and through whom, in this order. The new `pipe` stays, on its
/// square; the old one says that the ghost `leaves`, if it comes out of that.
fn haunted_pipes(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Spots(from, to) = aim else { return };
    let ways = Dir::ALL.into_iter().filter_map(|dir| flight(fight, me, from, dir));
    let Some((_, through)) = { ways }.find(|f| f.0 == to) else {
        return;
    };
    fight.tell(me, say("flies").at(from).at(to).whom(through));
    if let Some((it, at)) = pipe(fight, me) {
        if at == from {
            fight.does(it, say("leaves"));
        }
        fight.end(it);
    }
    fight.comes_to_stay(me, Own::Pipe { at: to as u8 }, Span::Rounds(2), say("pipe").at(to));
    for (i, v) in through.into_iter().enumerate() {
        fight.hit(me, v, if i == 0 { 1.0 } else { 0.6 });
    }
}

// ---- REST IN PEACE

/// How long after somebody's big beat the ghost has had enough of it.
const WAKES: f64 = 0.6;

/// How far it hears.
const HEARS: u8 = 2;

/// Whether the ghost that sleeps on square `at` is woken up when `who` plays.
fn is_heard(fight: &Fight, it: It, at: u8, who: usize) -> bool {
    fight.against(it.by, who) && fight.far(at.into(), who) <= HEARS
}

/// The ghost stays where the enemy stands now: it `sleeps` on that one, on its square.
fn rest_in_peace(fight: &mut Fight, me: usize, foe: usize) {
    let (at, heard) = (fight.at(foe), fight.now.sn);
    fight.hit(me, foe, 0.6);
    let own = Own::Sleeper { at: at as u8, heard };
    fight.comes_to_stay(me, own, Span::Open, say("sleeps").at(at).on(foe));
}

/// It `wakes` up, and the one that did it gets the pillow in the face.
fn wakes_up(fight: &mut Fight, it: It, who: usize) {
    if fight.alive(who) {
        fight.does(it, say("wakes").on(who).at(fight.at(who)));
        fight.bites(it, who, 0.9);
    }
}

// ---- ORGAN DONOR

/// How long the instrument flies.
const FLIES: f64 = 0.5;

/// Whether `v` has a rubber chicken in its ball.
fn has_a_chicken(fight: &Fight, v: usize) -> bool {
    let is = |own: &All| matches!(*own, All::Organ(Own::Chicken { on }) if usize::from(on) == v);
    fight.stays.iter().any(|s| is(&s.own))
}

fn who_has_one(fight: &Fight, me: usize) -> Heads {
    within_four(fight, me).only(|v| !has_a_chicken(fight, v))
}

/// Tells whose instrument the phantom `swaps`. The `chicken` stays in that one's ball.
fn organ_donor(fight: &mut Fight, me: usize, foe: usize) {
    fight.tell(me, say("swaps").on(foe).at(fight.at(foe)));
    fight.hit(me, foe, 0.4);
    if fight.alive(foe) {
        let own = Own::Chicken { on: foe as u8 };
        fight.comes_to_stay(me, own, Span::Open, say("chicken").on(foe));
    }
}

/// Whatever `who` plays, it only `squeaks`, towards the square it says.
fn squeaks(fight: &mut Fight, it: It, who: usize, aim: Aim) {
    let at = match aim {
        Aim::Foe(v) => Some(v),
        _ => fight.near(who, FAR).first(),
    };
    let at = at.map_or(fight.at(it.by), |v| fight.at(v));
    fight.does(it, say("squeaks").at(at));
}

/// The squares between `a` and `b`, for something that flies straight from one to the other.
fn between(fight: &Fight, a: At, b: At) -> Squares {
    let (p, q) = (fight.field.sq(a), fight.field.sq(b));
    let part = |from: i8, to: i8, i: u8| {
        let u = f64::from(i) / 24.0;
        (f64::from(from) + f64::from(to - from) * u).round() as i8
    };
    (1..24)
        .filter_map(|i| {
            let at = Sq::new(part(p.c, q.c, i), part(p.r, q.r, i));
            fight.field.stage.find(at)
        })
        .filter(|&t| t != a && t != b)
        .collect()
}

/// The turn of the Organ starts: it `shoots` the instrument home. The squares are where the Organ is and where that goes;
/// whom it hits on the way comes first, each when it gets there, and its own fighter last.
fn shoots_it_home(fight: &mut Fight, it: It, foe: usize) {
    let (from, to) = (fight.at(it.by), fight.at(foe));
    let way = between(fight, from, to);
    let hit = fight.foes_on(it.by, way).only(|v| v != foe);
    let mut whom = hit;
    whom.push(foe);
    fight.does(it, say("shoots").at(from).at(to).whom(whom).n(FLIES));
    let far = f64::from(fight.far(from, foe).max(1));
    for v in hit {
        let there = FLIES * f64::from(fight.far(from, v)) / far;
        fight.later(there, move |fight| {
            fight.bites(it, v, 0.5);
        });
    }
    fight.later(FLIES, |fight| {
        fight.bites(it, foe, 0.7);
        fight.end(it);
    });
}

// ---- TOCCATA

/// How many squares the choir walks on every big beat.
const STRIDE: u8 = 2;

/// The ghost choir: a row right across the stage, with one gap in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Choir {
    /// Where it walks to ([`Dir`]).
    dir: u8,
    /// On which line it is, counted from the edge where it rose.
    line: u8,
    /// In which lane the gap is.
    gap: u8,
}

/// For a choir that walks towards `dir`: on which line square `q` is, and in which lane.
fn line_and_lane(fight: &Fight, dir: Dir, q: At) -> (u8, u8) {
    let (q, map) = (fight.field.sq(q), &fight.field.stage.map);
    let (c, r) = (q.c as u8, q.r as u8);
    match dir.0 {
        0 => (c, r),
        2 => (r, c),
        4 => (map.w() - 1 - c, r),
        _ => (map.h() - 1 - r, c),
    }
}

impl Choir {
    /// The one that would walk towards `dir`, with the gap in the emptiest lane: a run away from the enemies nearest to it.
    fn rises(fight: &Fight, me: usize, dir: Dir) -> Choir {
        let foes = fight.foes(me).only(|v| !fight.of(v).away);
        let lane = |q: At| line_and_lane(fight, dir, q).1;
        let squares = |gap: u8| (0..fight.field.stage.n()).filter(|&q| lane(q) == gap).count();
        let lanes = (0..fight.field.stage.n()).map(lane).max().map_or(1, |l| l + 1);
        let longest = (0..lanes).map(squares).max().unwrap_or(0);
        let gap = (0..lanes).min_by_key(|&gap| {
            let off = |v: usize| lane(fight.at(v)).abs_diff(gap);
            let (inside, near) = (foes.only(|v| off(v) == 0).len(), foes.into_iter().map(off).min());
            let middle = (2 * gap + 1).abs_diff(lanes);
            (inside, longest - squares(gap), near.unwrap_or(2).abs_diff(2), middle)
        });
        Choir {
            dir: dir.0,
            line: 0,
            gap: gap.unwrap_or(0),
        }
    }

    fn place(&self, fight: &Fight, q: At) -> (u8, u8) {
        line_and_lane(fight, Dir(self.dir), q)
    }

    /// The squares in its lane `gap` or on its line, as `is` says.
    fn squares(&self, fight: &Fight, is: impl Fn((u8, u8)) -> bool) -> Squares {
        (0..fight.field.stage.n())
            .filter(|&q| is(self.place(fight, q)))
            .collect()
    }

    /// The squares it stands on: no enemy gets through but in the gap.
    fn stands_on(&self, fight: &Fight) -> Squares {
        self.squares(fight, |(line, lane)| line == self.line && lane != self.gap)
    }

    /// The enemies on its lines `from` to `to`, and how hard each of them is hit.
    fn catches(&self, fight: &Fight, me: usize, from: u8, to: u8) -> Vec<(usize, f64)> {
        let on = |v: usize| self.place(fight, fight.at(v));
        fight
            .foes(me)
            .only(|v| !fight.of(v).away && (from..=to).contains(&on(v).0))
            .into_iter()
            .map(|v| (v, if on(v).1 == self.gap { IN_THE_GAP } else { RIGHT_THROUGH }))
            .collect()
    }

    /// Two squares further it `walks`: n is the line on which it is then, and it says whom it walks through; who stood in the
    /// gap only gets `cold`.
    fn walks_on(self, fight: &mut Fight, it: It) {
        let line = self.line + STRIDE;
        let hit = self.catches(fight, it.by, self.line + 1, line);
        let some = |share: f64| hit.iter().filter(|h| h.1 == share).map(|h| h.0).collect();
        fight.does(it, say("walks").n(line.into()).whom(some(RIGHT_THROUGH)));
        fight.does(it, say("cold").whom(some(IN_THE_GAP)));
        fight.becomes(it, Own::Choir(Choir { line, ..self }));
        for (v, share) in hit {
            fight.bites(it, v, share);
        }
        let last = (0..fight.field.stage.n()).map(|q| self.place(fight, q).0).max();
        if last.is_none_or(|last| line >= last) {
            fight.end(it);
        }
    }

    /// What it still does: everybody before it is hit, but the later it gets there, the surer they are in the gap by then.
    fn is_worth(&self, fight: &Fight, it: It) -> f64 {
        let foes = fight.foes(it.by);
        let mut sides: Vec<u8> = fight.living().into_iter().map(|v| fight.field.side[v]).collect();
        sides.sort_unstable();
        sides.dedup();
        let one = |v: usize| {
            let (line, lane) = self.place(fight, fight.at(v));
            if line <= self.line {
                return 0.0;
            }
            if lane == self.gap {
                return IN_THE_GAP;
            }
            // (on the big beat of the turn it is seen in, or of the one after it)
            let beats = (line - self.line).div_ceil(STRIDE);
            let turns = if it.born == fight.now.sn { beats } else { beats - 1 };
            let its = usize::from(turns).div_ceil(sides.len().max(1));
            let runs = (its as f64 / fight.mates(v).len().max(1) as f64).min(1.0);
            RIGHT_THROUGH - (RIGHT_THROUGH - IN_THE_GAP) * 0.8 * runs
        };
        foes.into_iter().map(one).sum()
    }
}

/// The share for whom it walks through, and for who stands in the gap.
const RIGHT_THROUGH: f64 = 2.5;
const IN_THE_GAP: f64 = 0.7;

/// The edges where it can rise: at the wall or at either side, but not at the crowd, where it would turn its back to
/// everybody. One choir at a time.
fn edges(fight: &Fight, me: usize) -> Vec<Aim> {
    let sings = fight
        .stays_of(me)
        .any(|(_, own)| matches!(own, All::Organ(Own::Choir(_))));
    if sings {
        return Vec::new();
    }
    [Dir(2), Dir(0), Dir(4)].map(Aim::Way).to_vec()
}

/// The `choir` rises on its first line and stays: n is where it walks to, the squares are its gap from there on, and it says
/// whom it hits as it rises. Who stands in the gap there only gets `cold`.
fn toccata(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Way(dir) = aim else { return };
    let choir = Choir::rises(fight, me, dir);
    let gap = choir.squares(fight, |(_, lane)| lane == choir.gap);
    let hit = choir.catches(fight, me, 0, 0);
    let some = |share: f64| hit.iter().filter(|h| h.1 == share).map(|h| h.0).collect();
    let says = say("choir").n(dir.0.into()).all(gap).whom(some(RIGHT_THROUGH));
    let it = fight.comes_to_stay(me, Own::Choir(choir), Span::Open, says);
    fight.does(it, say("cold").whom(some(IN_THE_GAP)));
    for (v, share) in hit {
        fight.hit(me, v, share);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    /// What `v` lost so far, in average hits of `me`.
    fn lost(fight: &Fight, me: usize, v: usize) -> f64 {
        let all: u16 = losses(fight, v).iter().map(|l| l.1).sum();
        f64::from(all) / (fight.field.average * fight.field.strength[me])
    }

    fn is_about(is: f64, share: f64) {
        assert!((is - share).abs() <= 0.09 * share, "{is} is not {share}");
    }

    #[test]
    fn its_ghost_flies_from_pipe_to_pipe() {
        let who = [("ORGAN", (0, 3)), ("OBOE", (0, 6)), ("TUBA", (2, 3)), ("HARP", (4, 1))];
        let mut fight = on_stage(&who);
        let aim = Aim::Spots(q(&fight, 0, 3), q(&fight, 3, 3));
        assert_eq!(flights(&fight, 0), [aim], "only one of them is in a row with it");
        play_at(&mut fight, 0, Slot::Ability, aim);
        is_about(lost(&fight, 0, 2), 1.0);
        assert!(fight.shut(q(&fight, 3, 3)), "nobody gets onto the square of the pipe");
        // Back out of the pipe, through the Tuba again and into a new one; and through the Harp, who is in no row with the
        // Organ.
        let (pipe_at, before) = (q(&fight, 3, 3), flights(&fight, 0));
        assert!(
            before
                .iter()
                .any(|a| matches!(*a, Aim::Spots(from, _) if from == pipe_at))
        );
        walks(&mut fight, 3, &[(5, 1)]);
        let aim = Aim::Spots(pipe_at, q(&fight, 6, 0));
        assert!(flights(&fight, 0).contains(&aim));
        play_at(&mut fight, 0, Slot::Ability, aim);
        is_about(lost(&fight, 0, 3), 1.0);
        assert!(fight.stays.len() == 1 && !fight.shut(pipe_at), "the old pipe sinks");
    }

    #[test]
    fn it_flies_through_two_and_turns_off_at_the_edge() {
        let who = [("ORGAN", (2, 3)), ("OBOE", (0, 6)), ("TUBA", (4, 3)), ("HARP", (5, 3))];
        let mut fight = on_stage(&who);
        let aim = Aim::Spots(q(&fight, 2, 3), q(&fight, 6, 3));
        play_at(&mut fight, 0, Slot::Ability, aim);
        is_about(lost(&fight, 0, 2), 1.0);
        is_about(lost(&fight, 0, 3), 0.6);
        // Nobody is safe with the edge at its back.
        let mut fight = on_stage(&[("ORGAN", (3, 3)), ("TUBA", (6, 3))]);
        let all = flights(&fight, 0);
        assert_eq!(all.len(), 1);
        play_at(&mut fight, 0, Slot::Ability, all[0]);
        is_about(lost(&fight, 0, 1), 1.0);
        let (_, at) = pipe(&fight, 0).unwrap();
        assert_eq!(fight.far(at, 1), 1, "the pipe is beside it then");
    }

    #[test]
    fn who_plays_beside_the_sleeper_gets_the_pillow() {
        let mut fight = on_stage(&[("ORGAN", (0, 3)), ("BARI SAX", (3, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(1));
        is_about(lost(&fight, 0, 1), 0.6);
        // It only walks about; it plays right beside it; and it plays three squares away.
        walks(&mut fight, 1, &[(3, 4)]);
        assert_eq!(losses(&fight, 1).len(), 1);
        let hits = Some((Slot::Ability, Aim::Foe(0)));
        turn(&mut fight, 1, &[(2, 3), (1, 3)], hits);
        is_about(lost(&fight, 0, 1), 1.5);
        turn(&mut fight, 1, &[(0, 4)], hits);
        assert_eq!(losses(&fight, 1).len(), 2);
        walks(&mut fight, 0, &[]);
        assert!(
            fight.stays_of(0).next().is_none(),
            "it is gone on the next turn of the Organ"
        );
    }

    #[test]
    fn a_rubber_chicken_only_squeaks_and_the_instrument_comes_home() {
        let who = [
            ("ORGAN", (0, 3)),
            ("OBOE", (0, 6)),
            ("BARI SAX", (4, 3)),
            ("HARP", (2, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        is_about(lost(&fight, 0, 2), 0.4);
        let hits = Some((Slot::Ability, Aim::Foe(0)));
        assert_eq!(turn(&mut fight, 2, &[(3, 3)], hits), Play::Spoilt(Slot::Ability));
        assert!(losses(&fight, 0).is_empty(), "squeak");
        // The Harp stands in the way of the shot.
        walks(&mut fight, 0, &[]);
        is_about(lost(&fight, 0, 2), 1.1);
        is_about(lost(&fight, 0, 3), 0.5);
        assert!(fight.stays.is_empty());
        assert_ne!(turn(&mut fight, 2, &[], hits), Play::Spoilt(Slot::Ability));
    }

    #[test]
    fn a_choir_crosses_the_stage_and_only_the_gap_is_safe() {
        let who = [("ORGAN", (0, 3)), ("OBOE", (0, 6)), ("TUBA", (3, 2)), ("HARP", (5, 0))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Way(Dir(2)));
        is_about(lost(&fight, 0, 3), 2.5);
        let choir = |fight: &Fight| match fight.stays.first()?.own {
            All::Organ(Own::Choir(choir)) => Some((choir.line, choir.gap)),
            _ => None,
        };
        let (_, gap) = choir(&fight).unwrap();
        assert!(gap != 3 && gap != 5, "nobody stands in the gap");
        // The Tuba runs for it: it only gets the cold.
        let to = gap as i8;
        let way: Vec<(i8, i8)> = if to < 3 {
            (to..3).rev().map(|c| (c, 2)).collect()
        } else {
            (4..=to).map(|c| (c, 2)).collect()
        };
        walks(&mut fight, 2, &way);
        is_about(lost(&fight, 0, 2), 0.7);
        assert_eq!(choir(&fight), Some((2, gap)));
        // Nobody of the other side gets back through the row, and its own side doesn't mind it.
        let at = q(&fight, 5, 2);
        assert!(fight.shut_to(at, 3) && !fight.shut_to(at, 1));
        for line in [4, 6] {
            walks(&mut fight, 1, &[]);
            assert_eq!(choir(&fight), (line < 6).then_some((line, gap)));
        }
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1), "once each");
        assert!(losses(&fight, 1).is_empty());
    }
}
