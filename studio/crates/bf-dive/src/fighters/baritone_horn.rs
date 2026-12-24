//! Baritone Horn, the bullfighter: It hardly lifts a finger; the enemies grow horns and hurt themselves.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BARITONE HORN",
    size: Size::Medium,
    reach: 5,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Olé",
            "Shakes its red cape at an enemy up to 5 squares away in a straight line. The enemy grows horns and charges all the way; behind the cape stands a plank fence. The longer the run-up, the harder the crash.",
        ),
        Move::new(
            "POINT TAKEN",
            "Sticks a long red plank on the horns of an enemy up to 3 squares away. On its next turn the plank swings round with every move it makes and hits its friends beside it, or else its own head.",
        ),
        Move::new(
            "DON'T MOVE",
            "A black bull lands on a free square for one round. Any enemy who takes a step is charged at once, from across the stage, and its walk is over. If nobody moves, it takes the nearest.",
        ),
        Move::new(
            "THE ROSE",
            "Throws its rose onto the back of one enemy, anywhere on the stage. That whole side sees red: its friends charge at it from wherever they stand, and it chases its own back in circles until it drops.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::Foe(who_sees_the_cape, ole),
    Act::Foe(within_three, point_taken),
    Act::Square(where_it_lands, dont_move),
    Act::Foe(anybody, the_rose),
]));

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The plank of POINT TAKEN on somebody's horns.
    Plank {
        /// Whose.
        on: u8,
    },
    /// The bull of DON'T MOVE.
    Bull(Bull),
}

/// What one swing of the plank takes.
const BONK: f64 = 0.25;
/// What the bull takes when it charges.
const CHARGE: f64 = 1.4;

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Plank { on } => Some(on.into()),
            Own::Bull(_) => None,
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        match self {
            Own::Bull(bull) => Squares::just(bull.at.into()),
            Own::Plank { .. } => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Bull(bull) = *self else { return None };
        let at = to(bull.at.into()) as u8;
        (at != bull.at).then_some(Own::Bull(Bull { at, ..bull }).into())
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, _: At, how: How) {
        match *self {
            Own::Plank { on } if usize::from(on) == who && how == How::Step => swings(fight, it, who),
            Own::Bull(bull) if fight.against(it.by, who) => bull.sees(fight, it, who, how),
            _ => {}
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        if beat == 4 && matches!(*self, Own::Plank { on } if usize::from(on) == who) {
            swings(fight, it, who);
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, _: usize) {
        let Own::Bull(bull) = *self else { return };
        if let Some(foe) = bull.after {
            bull.charges(fight, it, foe.into());
        }
        if bull.over {
            fight.end(it);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Plank { on } if usize::from(on) == who => fight.end(it),
            Own::Bull(bull) if usize::from(it.by) == who && it.born != fight.now.sn => bull.has_waited(fight, it),
            _ => {}
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        let hit = fight.field.average * fight.field.strength[it.by];
        match *self {
            Own::Plank { on } if usize::from(on) == who => floor.step += BONK * hit,
            Own::Bull(bull) if fight.against(it.by, who) && bull.last != fight.now.sn => {
                for q in 0..fight.field.stage.n() {
                    floor.cost[q] += CHARGE * hit;
                    floor.stops.add(q);
                }
            }
            _ => {}
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match *self {
            Own::Plank { .. } => 0.4,
            Own::Bull(bull) if bull.left == CHARGES => 1.3,
            Own::Bull(_) => 0.4,
        }
    }
}

// ---- Olé

/// How many beats the whole run takes, at most, and how many for one square.
const RUN: f64 = 0.85;
const PER_SQUARE: f64 = 0.4;

/// The squares between `me` and `foe`, the first of its run first, if it stands in a straight line up to five squares away and
/// can run all of it: over its friends, but not over anybody of the side of `me`.
fn run_up(fight: &Fight, me: usize, foe: usize) -> Option<Row> {
    let (from, on) = (fight.at(me), fight.at(foe));
    let row = fight.row(from, fight.toward(me, foe), Line::runs(5));
    if !row.has(on) || fight.of(foe).dug {
        return None;
    }
    let mut run = Row::new();
    for q in row {
        if q == on {
            break;
        }
        if fight.shut_to(q, foe) || fight.who(q).is_some_and(|v| !fight.against(me, v)) {
            return None;
        }
        run.push(q);
    }
    Some(run.reversed())
}

fn who_sees_the_cape(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5).only(|foe| run_up(fight, me, foe).is_some())
}

/// It runs on the beat before the big one, square by square, and crashes on that. Tells of the `cape`: whom it is shaken at,
/// from where that one comes, where the Baritone Horn stands and where the run ends, n beats before the crash it starts; and
/// of every friend that is `trampled`.
fn ole(fight: &mut Fight, me: usize, foe: usize) {
    let Some(run) = run_up(fight, me, foe) else { return };
    let (from, stands) = (fight.at(foe), fight.at(me));
    let free = run.into_iter().zip(1..).filter(|&(q, _)| fight.who(q).is_none());
    let (end, last) = free.last().unwrap_or((from, 0));
    let one = PER_SQUARE.min(RUN / f64::from(last.max(1)));
    let starts = one * f64::from(last);
    fight.tell(me, say("cape").on(foe).at(from).at(stands).at(end).n(starts));
    let mut over = 0;
    for (i, q) in run.into_iter().enumerate() {
        // (when it is there; those it only pushes against the fence at the end are hit with it)
        let there = (one * (i + 1) as f64 - starts).min(0.0);
        if let Some(friend) = fight.who(q).filter(|&v| v != foe) {
            fight.later(there - 0.5 * one, |fight| {
                fight.tell(me, say("trampled").on(friend).at(q));
                fight.hit(me, friend, 0.4);
            });
            over += 1;
            continue;
        }
        let long = one * f64::from(over + 1);
        over = 0;
        fight.later(there - long, |fight| fight.send(foe, q, Way::slides(long)));
        if fight.at(foe) != q {
            // (something else has got hold of it on its way)
            return;
        }
    }
    fight.hit(me, foe, 0.6 + 0.2 * f64::from(last));
}

// ---- POINT TAKEN

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

/// Tells of the `plank` that flies over (from where, to where, and whom). It stays until its next turn is over.
fn point_taken(fight: &mut Fight, me: usize, foe: usize) {
    let (from, to) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("plank").at(from).at(to).on(foe));
    fight.hit(me, foe, 0.7);
    let on = foe as u8;
    fight.end_all(|by, own| by == me && matches!(*own, All::BaritoneHorn(Own::Plank { on: v }) if v == on));
    fight.comes_to_stay(me, Own::Plank { on }, Span::Open, say("stuck").on(foe));
}

/// The plank on the horns of `who` swings round once: into all of its friends beside it, or else onto its own head. Tells of
/// its `swing`: who, and then whom it hits.
fn swings(fight: &mut Fight, it: It, who: usize) {
    let friends = fight.mates(who).only(|v| v != who && fight.apart(who, v) <= 1);
    let named = friends.into_iter().fold(say("swing").on(who), |say, v| say.on(v));
    fight.does(it, named.at(fight.at(who)));
    if friends.is_empty() {
        fight.bites(it, who, BONK);
    }
    for v in friends {
        fight.bites(it, v, BONK);
    }
}

// ---- DON'T MOVE

/// How often the bull charges.
const CHARGES: u8 = 2;

/// The bull.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bull {
    /// Where it stands.
    at: u8,
    /// How often it still charges.
    left: u8,
    /// The turn it charged in last.
    last: u16,
    /// Whom it charges at as soon as the next turn starts.
    after: Option<u8>,
    /// Whether it trots off with that.
    over: bool,
}

impl Bull {
    /// `who` has moved: a step is charged at once, and that walk is over. Whoever jumps, or is made to run, it gets when this
    /// turn is over.
    fn sees(mut self, fight: &mut Fight, it: It, who: usize, how: How) {
        if self.last == fight.now.sn || self.after.is_some() {
            return;
        }
        match how {
            How::Step => {
                fight.halt(who);
                self.charges(fight, it, who);
            }
            How::Own => {
                self.after = Some(who as u8);
                fight.becomes(it, Own::Bull(self));
            }
            _ => {}
        }
    }

    /// Its round is over, with the next turn of its own fighter (whom it leaves the time to shake its cape at somebody). When
    /// nobody has moved it takes the nearest.
    fn has_waited(mut self, fight: &mut Fight, it: It) {
        if self.after.is_none() && self.left == CHARGES {
            let nearest = fight.near_to(it.by, self.at.into(), FAR).first();
            self.after = nearest.map(|v| v as u8);
        }
        self.over = true;
        fight.becomes(it, Own::Bull(self));
        if self.after.is_none() {
            fight.end(it);
        }
    }

    /// It crosses the stage, hits `foe` and stops next to it. Tells of its `charge`: at whom, from where, to where, and where
    /// that one stands; it is told as it hits.
    fn charges(self, fight: &mut Fight, it: It, foe: usize) {
        if !fight.foes(it.by).has(foe) {
            return;
        }
        let (from, on) = (usize::from(self.at), fight.at(foe));
        let near = fight.dist(from, on) <= 1;
        let next = fight.beside(on, from).filter(|_| !near).unwrap_or(from);
        let left = self.left - 1;
        let bull = Bull {
            at: next as u8,
            left,
            last: fight.now.sn,
            after: None,
            ..self
        };
        fight.does(it, say("charge").on(foe).at(from).at(next).at(on));
        fight.becomes(it, Own::Bull(bull));
        fight.bites(it, foe, CHARGE);
        if left == 0 {
            fight.end(it);
        }
    }
}

/// Four free squares next to every enemy, those next to the most of them first; if there are none at all the one nearest to one.
fn where_it_lands(fight: &Fight, me: usize) -> Vec<At> {
    let foes = fight.foes(me);
    let mut beside = [0u8; SQUARES];
    for foe in foes {
        for q in fight.spots(fight.at(foe), 1) {
            beside[q] += 1;
        }
    }
    let mut all: Vec<At> = Vec::new();
    for foe in foes {
        let mut its: Vec<At> = fight.spots(fight.at(foe), 1).collect();
        its.sort_by_key(|&q| std::cmp::Reverse(beside[q]));
        its.truncate(4);
        all.extend(its.into_iter().filter(|q| !all.contains(q)).collect::<Vec<_>>());
    }
    if all.is_empty() {
        let to = fight.nearest(me).map(|v| fight.at(v));
        let nearest = to.and_then(|to| best_of(fight.spots(to, FAR), |q| -fight.straight(q, to)));
        all.extend(nearest);
    }
    all
}

/// It drops onto the stage on the big beat, and hurts whoever stands next to it. From then on nobody moves. Tells where it
/// `lands`.
fn dont_move(fight: &mut Fight, me: usize, q: At) {
    fight.end_all(|by, own| by == me && matches!(own, All::BaritoneHorn(Own::Bull(_))));
    let beside = fight.near_to(me, q, 1);
    let bull = Bull {
        at: q as u8,
        left: CHARGES,
        last: fight.now.sn,
        after: None,
        over: false,
    };
    fight.tell(me, say("lands").at(q));
    fight.comes_to_stay(me, Own::Bull(bull), Span::Open, say("bull").at(q));
    for foe in beside {
        fight.hit(me, foe, 0.4);
    }
}

// ---- THE ROSE

fn anybody(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

/// The shortest way of `v` over the floor to a square next to `to`, round everybody and everything. None: there is no way,
/// or only a very long one.
fn way_beside(fight: &Fight, v: usize, to: At) -> Option<Row> {
    let taken = |q: At| fight.shut_to(q, v) || fight.who(q).is_some_and(|w| w != v);
    let steps = fight.field.stage.walk_from(to, taken);
    let mut q = fight.at(v);
    let mut left = steps[q].filter(|&n| n <= 12)?;
    let mut way = Row::new();
    while left > 1 {
        let next = Dir::ALL.into_iter().filter_map(|dir| fight.step(q, dir));
        q = best_of(next.filter(|&t| steps[t] == Some(left - 1)), |t| -fight.straight(t, to))?;
        way.push(q);
        left -= 1;
    }
    Some(way)
}

/// How far apart the crashes of its friends are, in beats.
const NEXT: f64 = 0.15;

/// Its friends run at it so that they are there on the big beat, one after the other. Tells of the `rose`: who throws it from
/// where, to where, on whom, and then which friends run into that one.
fn the_rose(fight: &mut Fight, me: usize, foe: usize) {
    let (from, to) = (fight.at(me), fight.at(foe));
    let friends = fight.mates(foe).only(|v| v != foe && !fight.of(v).dug);
    let friends = friends.sorted_by(|v| fight.far(to, v));
    let named = friends.into_iter().fold(say("rose").on(foe), |say, v| say.on(v));
    fight.tell(me, named.at(from).at(to));
    for (i, v) in friends.into_iter().enumerate() {
        let there = NEXT * i as f64;
        match way_beside(fight, v, to) {
            Some(way) => {
                let n = way.len();
                let one = 0.34_f64.min(2.6 / n.max(1) as f64);
                for (k, q) in way.into_iter().enumerate() {
                    let sets_off = there - one * (n - k) as f64;
                    fight.later(sets_off, |fight| fight.send(v, q, Way::slides(one)));
                    if fight.at(v) != q {
                        break;
                    }
                }
            }
            // (no way leads there: it leaps)
            None => {
                if let Some(q) = fight.beside(to, fight.at(v)) {
                    fight.later(there, |fight| fight.send(v, q, Way::flies(0.9, 1.4).landing()));
                }
            }
        }
    }
    fight.hit(me, foe, 2.4);
    for (i, v) in friends.into_iter().enumerate() {
        if fight.far(to, v) <= 1 {
            fight.later(NEXT * i as f64, |fight| {
                fight.hit(me, v, 0.5);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    const ME: &str = "BARITONE HORN";

    #[test]
    fn the_longer_the_run_up_the_harder_the_crash() {
        let lost = |c: i8| {
            let mut fight = on_stage(&[(ME, (0, 3)), ("TUBA", (c, 3))]);
            play(&mut fight, 0, Slot::Ability);
            assert_eq!(sq(&fight, 1), (1, 3), "all the way to the cape");
            losses(&fight, 1)[0].1
        };
        assert!(lost(5) > lost(3) && lost(3) > lost(1));
        let fight = on_stage(&[(ME, (0, 3)), ("TUBA", (4, 2))]);
        assert!(fight.act(0, Slot::Ability).aims(&fight, 0).is_empty(), "not in a line");
    }

    #[test]
    fn it_tramples_its_own_friend() {
        let mut fight = on_stage(&[(ME, (0, 3)), ("OBOE", (0, 0)), ("TUBA", (4, 3)), ("HARP", (2, 3))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((1, 3), (2, 3)));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
    }

    #[test]
    fn the_plank_hits_a_friend_or_its_own_head() {
        let mut fight = on_stage(&[(ME, (0, 3)), ("OBOE", (0, 0)), ("TUBA", (3, 3)), ("HARP", (6, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        walks(&mut fight, 2, &[(4, 3), (5, 3)]);
        // (the thunk and its own head; then twice its friend, the second time with its move)
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 2));
        assert_eq!(fight.stays.len(), 0, "it snaps");
    }

    #[test]
    fn whoever_takes_a_step_is_charged_from_across_the_stage() {
        let mut fight = on_stage(&[(ME, (0, 3)), ("OBOE", (0, 0)), ("TUBA", (6, 3)), ("HARP", (3, 6))]);
        let beside_harp = q(&fight, 2, 6);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Square(beside_harp));
        walks(&mut fight, 2, &[(6, 2), (6, 1), (6, 0)]);
        assert_eq!(sq(&fight, 2), (6, 2), "its walk is over");
        assert_eq!(losses(&fight, 2).len(), 1);
        walks(&mut fight, 1, &[(1, 0)]);
        assert_eq!(losses(&fight, 1).len(), 0, "friends may move");
        walks(&mut fight, 3, &[(4, 6)]);
        assert_eq!(losses(&fight, 3).len(), 2, "beside the landing, and charged");
        assert_eq!(fight.stays.len(), 0, "two charges, and off it trots");
    }

    #[test]
    fn it_takes_the_nearest_when_nobody_moves() {
        let mut fight = on_stage(&[(ME, (0, 3)), ("TUBA", (6, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 1);
        walks(&mut fight, 0, &[]);
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 2);
        assert_eq!(fight.stays.len(), 0);
    }

    #[test]
    fn running_at_the_cape_counts_as_moving() {
        let mut fight = on_stage(&[(ME, (0, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        walks(&mut fight, 1, &[]);
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(1))));
        assert_eq!(sq(&fight, 1), (1, 3));
        assert_eq!(losses(&fight, 1).len(), 2, "the landing and the crash");
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 3, "and then the bull");
    }

    #[test]
    fn its_friends_charge_at_the_rose() {
        let mut fight = on_stage(&[(ME, (0, 3)), ("OBOE", (0, 0)), ("TUBA", (6, 6)), ("HARP", (5, 0))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        assert_eq!(fight.apart(2, 3), 1, "from wherever it stands");
        assert!(losses(&fight, 2)[0].1 > 3 * losses(&fight, 3)[0].1);
    }
}
