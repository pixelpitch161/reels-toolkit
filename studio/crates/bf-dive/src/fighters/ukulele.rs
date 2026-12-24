//! Ukulele, it surfs everything: A tiny pink ball with bare feet that treats the stage as an island: it keeps jumping off and coming back with the sea.

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "UKULELE",
    size: Size::Light,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Surf's up",
            "Walks to an edge or gap and jumps off with its board. A wave brings it back over any edge, up to 3 squares in. The first enemy there gets the board's nose, and the Ukulele stays beside it.",
        ),
        Move::new(
            "CRAB WALK",
            "A big crab drops onto an enemy up to 4 squares away and pinches it. Then it patrols that row, 2 squares sideways on every turn, back and forth, and pinches every enemy it meets. It cannot leave the row.",
        ),
        Move::new(
            "FLOOR IS LAVA",
            "The floor turns to lava for one round. A few rocks are left, always one too few for the enemies (a single enemy gets one, three steps off). In its turn, every beat on lava burns an enemy.",
        ),
        Move::new(
            "HANG TEN",
            "Jumps onto an enemy up to 3 squares away and surfs on it, up to 6 squares, round corners and over gaps, through every other enemy on the way. It parks the enemy where it likes and hops off.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Own(waves, surfs_up),
        Act::Foe(within_four, crab_walk),
        Act::All(anybody, floor_is_lava),
        Act::Own(rides, hang_ten),
    ])
    .lead(|slot, _| match slot {
        // (it has to be in the water, or on somebody, by then)
        Slot::Ability => 1.5,
        Slot::Low => 2.25,
        _ => 0.0,
    }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The crab of CRAB WALK.
    Crab(Crab),
    /// The lava of FLOOR IS LAVA with its rocks.
    Lava(Lava),
}

impl Lasts for Own {
    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let (is, own) = match *self {
            Own::Crab(c) => {
                let at = to(c.at.into()) as u8;
                (at != c.at, Own::Crab(Crab { at, ..c }))
            }
            Own::Lava(l) => {
                let rocks: Squares = l.rocks.map(to).collect();
                (rocks != l.rocks, Own::Lava(Lava { rocks, ..l }))
            }
        };
        is.then_some(own.into())
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Lava(l) = *self {
            fight.becomes(it, Own::Lava(Lava { turn: who as u8, ..l }));
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Lava(l) = *self {
            let had = l.had | 1 << who;
            fight.becomes(it, Own::Lava(Lava { had, ..l }));
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        match *self {
            Own::Crab(c) if beat <= 2 => c.scuttles(fight, it),
            Own::Lava(l) => l.burns(fight, it, who),
            Own::Crab(_) => {}
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        if let Own::Crab(c) = *self
            && to == usize::from(c.at)
            && fight.against(it.by, who)
        {
            c.pinches(fight, it, who);
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        if !fight.against(it.by, who) {
            return;
        }
        let hit = fight.field.average * fight.field.strength[it.by];
        match *self {
            Own::Crab(c) => {
                for q in c.way(fight, 2).into_iter().chain([c.at.into()]) {
                    floor.cost[q] += 0.5 * PINCH * hit;
                }
            }
            Own::Lava(l) => {
                for q in (0..fight.field.stage.n()).filter(|&q| !l.rocks.has(q)) {
                    floor.cost[q] += BURNS * hit;
                }
            }
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        let foes = fight.foes(it.by).into_iter();
        match *self {
            Own::Crab(c) => {
                let (next, row) = (c.way(fight, 4), fight.field.sq(c.at.into()).r);
                let meets = |v: usize| match fight.at(v) {
                    q if next.has(q) => 0.5,
                    q if fight.field.sq(q).r == row => 0.2,
                    _ => 0.06,
                };
                foes.map(meets).sum::<f64>().min(PINCH * f64::from(c.left))
            }
            Own::Lava(l) => foes.map(|v| l.will_burn(fight, v)).sum(),
        }
    }
}

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4).only(|v| !fight.of(v).dug)
}

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

// ---- Surf's up

/// The four straight ways, the one to the crowd first.
const STRAIGHT: [Dir; 4] = [Dir(2), Dir(0), Dir(4), Dir(6)];

/// How far a wave gets onto the stage.
const INLAND: usize = 3;

/// Whether there is water on that side of `q`: past an edge, or in a gap, but not behind the back row, where the wall is.
fn wet(fight: &Fight, q: At, dir: Dir) -> bool {
    let wall = dir == Dir(6) && fight.field.sq(q).r == 0;
    !wall && fight.field.stage.step(q, dir).is_none()
}

/// Where a wave towards `dir` gets onto the stage that hits `foe` before anybody else.
fn comes_in(fight: &Fight, me: usize, foe: usize, dir: Dir) -> Option<At> {
    let back = dir.turned(4);
    let mut q = fight.at(foe);
    for _ in 1..INLAND {
        if wet(fight, q, back) {
            break;
        }
        q = fight.step(q, back)?;
        if fight.shut(q) || fight.who(q).is_some_and(|v| v != me) {
            return None;
        }
    }
    wet(fight, q, back).then_some(q)
}

/// From a square at the water: every wave that hits somebody.
fn waves(fight: &Fight, me: usize) -> Vec<Aim> {
    let at = fight.at(me);
    if !STRAIGHT.into_iter().any(|dir| wet(fight, at, dir)) {
        return Vec::new();
    }
    let foes = fight.foes(me).only(|v| !fight.of(v).dug).into_iter();
    let all = foes.flat_map(|v| STRAIGHT.map(|dir| (v, dir)));
    let some = all.filter(|&(v, dir)| comes_in(fight, me, v, dir).is_some());
    some.map(|(v, dir)| Aim::Dance(v, dir)).collect()
}

/// Tells of how it jumps `off` (from where, n is the way) and of the `wave` (over which square it comes in and on which it
/// leaves the Ukulele, whom it hits, and n is its way).
fn surfs_up(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    let (at, back) = (fight.at(me), dir.turned(4));
    let off = STRAIGHT.into_iter().find(|&dir| wet(fight, at, dir));
    let Some((off, over)) = off.zip(comes_in(fight, me, foe, dir)) else {
        return;
    };
    // (next to who gets the nose of its board: where it comes from, or as near to that as there is room)
    let to = match fight.step(fight.at(foe), back) {
        Some(q) if over != fight.at(foe) => q,
        _ => fight.beside_towards(fight.at(foe), back).unwrap_or(at),
    };
    fight.later(-1.5, |fight| fight.tell(me, say("off").at(at).n(off.0.into())));
    fight.later(-0.8, |fight| fight.send(me, to, Way::AT_ONCE));
    let ends = fight.at(me);
    fight.later(-1.5, |fight| {
        fight.tell(me, say("wave").at(over).at(ends).on(foe).n(dir.0.into()))
    });
    fight.hit(me, foe, 1.0);
}

// ---- CRAB WALK

/// How hard it pinches, every time.
const PINCH: f64 = 0.7;

/// The crab.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Crab {
    /// Where it is.
    at: u8,
    /// Which way it walks: right or left.
    dir: Dir,
    /// How often it still pinches.
    left: u8,
    /// Whom it has pinched in turn `sn`, a bit each.
    had: u8,
    sn: u16,
}

impl Crab {
    /// How it is after one more step: it turns round where its row ends.
    fn next(self, fight: &Fight) -> Option<Crab> {
        let on = |dir: Dir| {
            let q = fight.step(self.at.into(), dir).filter(|&q| !fight.shut(q))?;
            Some(Crab {
                at: q as u8,
                dir,
                ..self
            })
        };
        on(self.dir).or_else(|| on(self.dir.turned(4)))
    }

    /// The squares of its next `n` steps.
    fn way(self, fight: &Fight, n: usize) -> Row {
        let (mut way, mut c) = (Row::new(), self);
        for _ in 0..n {
            let Some(next) = c.next(fight) else { break };
            c = next;
            way.push(c.at.into());
        }
        way
    }

    /// One step sideways, and it pinches whom it meets there. Tells of its `step` (n is the way).
    fn scuttles(self, fight: &mut Fight, it: It) {
        let Some(c) = self.next(fight) else { return };
        let q = usize::from(c.at);
        fight.becomes(it, Own::Crab(c));
        fight.does(it, say("step").at(q).n(c.dir.0.into()));
        if let Some(v) = fight.who(q).filter(|&v| fight.against(it.by, v)) {
            c.pinches(fight, it, v);
        }
    }

    /// It pinches `who`, once a turn, and has enough after the last time. Tells of the `pinch`.
    fn pinches(mut self, fight: &mut Fight, it: It, who: usize) {
        if self.sn != fight.now.sn {
            (self.sn, self.had) = (fight.now.sn, 0);
        }
        if self.had >> who & 1 == 1 {
            return;
        }
        self.had |= 1 << who;
        self.left -= 1;
        fight.becomes(it, Own::Crab(self));
        fight.does(it, say("pinch").on(who).at(self.at.into()));
        fight.bites(it, who, PINCH);
        if self.left == 0 {
            fight.end(it);
        }
    }
}

/// It lands on the big beat, and it will set off to where more of the others are in that row, or more room. It pinches three
/// times in all.
fn crab_walk(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::Ukulele(Own::Crab(_))));
    let at = fight.at(foe);
    let more = |dir: &Dir| {
        let row = fight.row(at, *dir, Line::runs(FAR));
        let foes = row.only(|q| fight.who(q).is_some_and(|v| fight.against(me, v)));
        (3 * foes.len() + row.len(), dir.0)
    };
    let dir = [Dir(0), Dir(4)].into_iter().max_by_key(more).unwrap_or(Dir(0));
    let crab = Crab {
        at: at as u8,
        dir,
        left: 2,
        had: 1 << foe,
        sn: fight.now.sn,
    };
    let said = say("crab").at(at).on(foe).n(dir.0.into());
    fight.comes_to_stay(me, Own::Crab(crab), Span::Rounds(2), said);
    fight.hit(me, foe, PINCH);
}

// ---- FLOOR IS LAVA

/// What a beat on the lava costs.
const BURNS: f64 = 0.35;

/// The lava.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lava {
    /// The squares that are none.
    rocks: Squares,
    /// Whose turn it is.
    turn: u8,
    /// Who has had its turn on it, a bit each.
    had: u8,
}

impl Lava {
    /// A beat goes by for `who`, whose turn it is. Tells whom it `burns`, and where.
    fn burns(self, fight: &mut Fight, it: It, who: usize) {
        let q = fight.at(who);
        if fight.against(it.by, who) && !fight.of(who).away && !self.rocks.has(q) {
            fight.does(it, say("burns").on(who).at(q));
            fight.bites(it, who, BURNS);
        }
    }

    /// What it will cost `v`, in average hits.
    fn will_burn(self, fight: &Fight, v: usize) -> f64 {
        let on_rock = self.rocks.has(fight.at(v));
        match () {
            _ if self.had >> v & 1 == 1 => 0.0,
            // (whoever has its turn now: more than that, so that it does run for a rock)
            _ if usize::from(self.turn) == v && on_rock => 0.35,
            _ if usize::from(self.turn) == v => 2.6,
            _ if on_rock => 0.0,
            _ => 1.0,
        }
    }
}

/// The squares that stay rocks: one less than there are enemies, where most of them get in two or three steps but nobody in
/// one, and not close to each other. One alone gets one that is three steps off.
fn rocks(fight: &Fight, me: usize) -> Squares {
    let foes = fight.foes(me);
    let walks: Vec<_> = foes.into_iter().map(|v| fight.walks(v, 3, Walk::USUAL)).collect();
    let mut rocks = Squares::NONE;
    for _ in 0..foes.len().saturating_sub(1).max(1) {
        let free = (0..fight.field.stage.n()).filter(|&q| fight.free(q) && !rocks.has(q));
        let good = |q: At| {
            let steps = walks.iter().map(|w| match w.steps[q] {
                3 => 3.0,
                2 => 2.0,
                1 => -2.0,
                _ => 0.0,
            });
            let close = rocks.filter(|&r| fight.dist(q, r) <= 2).count();
            steps.sum::<f64>() - 2.5 * close as f64 + 0.05 * fight.straight(q, fight.at(me))
        };
        if let Some(q) = best_of(free, good) {
            rocks.add(q);
        }
    }
    rocks
}

/// The lava comes with the squares of its rocks.
fn floor_is_lava(fight: &mut Fight, me: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::Ukulele(Own::Lava(_))));
    let lava = Lava {
        rocks: rocks(fight, me),
        turn: me as u8,
        had: 0,
    };
    let said = say("lava").all(lava.rocks);
    fight.comes_to_stay(me, Own::Lava(lava), Span::Rounds(1), said);
    for foe in fight.foes(me) {
        fight.hit(me, foe, 0.6);
    }
}

// ---- HANG TEN

/// How many squares a ride is long at most.
const RIDE: u8 = 6;

/// When it starts and when it is over, in beats.
const FROM: f64 = -1.9;
const UNTIL: f64 = -0.35;

/// The way of a ride on `foe` to `end`: its own square, those of all the others who are not too far out of the way, the
/// nearest first, and `end`.
fn ride(fight: &Fight, me: usize, foe: usize, end: At) -> Row {
    let (mut way, mut at, mut left) = (Row::new(), fight.at(foe), RIDE);
    let mut others = fight.foes(me).only(|v| v != foe);
    let there = |v: usize| fight.at(v);
    way.push(at);
    loop {
        let fits = others.only(|v| fight.dist(at, there(v)) + fight.dist(there(v), end) <= left);
        let Some(v) = best_of(fits, |v| -fight.straight(at, there(v))) else {
            break;
        };
        others = others.only(|w| w != v);
        left -= fight.dist(at, there(v));
        at = there(v);
        way.push(at);
    }
    way.push(end);
    way
}

/// Whom of the others such a ride runs over, the first one first, and how much of the way is behind it by then.
fn run_over(fight: &Fight, me: usize, foe: usize, way: Row) -> Vec<(usize, f64)> {
    let legs: Vec<(At, At)> = way.into_iter().zip(way.into_iter().skip(1)).collect();
    let whole: f64 = legs.iter().map(|&(a, b)| fight.straight(a, b)).sum();
    let (mut over, mut done): (Vec<(usize, f64)>, f64) = (Vec::new(), 0.0);
    for (a, b) in legs {
        let (from, to, n) = (fight.field.sq(a), fight.field.sq(b), fight.dist(a, b));
        for i in 1..=n {
            let part = f64::from(i) / f64::from(n);
            let on = |a: i8, b: i8| a + (f64::from(b - a) * part).round() as i8;
            let q = fight.field.stage.find(Sq::new(on(from.c, to.c), on(from.r, to.r)));
            let new = |&v: &usize| v != foe && fight.against(me, v) && over.iter().all(|o| o.0 != v);
            if let Some(v) = q.and_then(|q| fight.who(q)).filter(new) {
                over.push((v, (done + part * fight.straight(a, b)) / whole));
            }
        }
        done += fight.straight(a, b);
    }
    over
}

/// On whom up to 3 squares away it can ride, and to where: as far as it gets in every direction, or just past one of the
/// others.
fn rides(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 3).only(|v| !fight.of(v).dug) {
        let at = fight.at(foe);
        let far = |dir| {
            let row = fight.row(at, dir, Line::flies(RIDE)).reversed();
            row.into_iter().find(|&q| fight.free(q))
        };
        let past = |v: usize| {
            let q = fight.at(v);
            let end = fight.beside_towards(q, fight.field.stage.dir_to(at, q))?;
            (fight.dist(at, q) + fight.dist(q, end) <= RIDE).then_some(end)
        };
        let others = fight.foes(me).only(|v| v != foe);
        let ends = Dir::ALL.into_iter().filter_map(far);
        let ends: Squares = ends.chain(others.into_iter().filter_map(past)).collect();
        // (not right at the wall if it can be helped: the ribbon with the move's name hangs there)
        let seen: Squares = ends.filter(|&q| fight.field.sq(q).r > 0).collect();
        let ends = if seen.none() { ends } else { seen };
        aims.extend(ends.map(|q| Aim::At(foe, q)));
    }
    aims
}

/// Tells of the `ride` (on whom, over which squares, and at the end where it jumps from), of where the two of them are
/// when it `lands`, and of every one of the others that it runs `over`. Both have got there as soon as the ride starts: on
/// the way they are in the picture's hands.
fn hang_ten(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, end) = aim else { return };
    let way = ride(fight, me, foe, end);
    let over = run_over(fight, me, foe, way);
    fight.later(-2.25, |fight| {
        fight.tell(me, say("ride").on(foe).all(way).at(fight.at(me)));
    });
    fight.later(FROM, |fight| {
        fight.send(foe, end, Way::AT_ONCE);
        let last = way.get(way.len() - 2).unwrap_or(end);
        let back = fight.field.stage.dir_to(end, last);
        if let Some(q) = fight.beside_towards(end, back) {
            fight.send(me, q, Way::AT_ONCE);
        }
        fight.tell(me, say("lands").on(foe).at(fight.at(foe)).at(fight.at(me)));
    });
    for (v, part) in over {
        fight.later(FROM + (UNTIL - FROM) * part, |fight| {
            fight.tell(me, say("over").on(v));
            fight.hit(me, v, 0.7);
        });
    }
    fight.hit(me, foe, 2.0);
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_jumps_off_and_comes_back_over_another_edge() {
        let mut fight = on_stage(&[("UKULELE", (2, 3)), ("TUBA", (4, 3))]);
        let aims = |fight: &Fight| fight.act(0, Slot::Ability).aims(fight, 0);
        assert!(aims(&fight).is_empty(), "there is no water there");
        let corner = q(&fight, 0, 0);
        fight.put(0, corner, How::Step);
        assert_eq!(
            aims(&fight),
            [Aim::Dance(1, Dir(4))],
            "only the right edge is near enough"
        );
        play(&mut fight, 0, Slot::Ability);
        assert_eq!((sq(&fight, 0), sq(&fight, 1)), ((5, 3), (4, 3)));
        assert_eq!(losses(&fight, 1).len(), 1);
        // Behind the back row there is the wall, and who stands at an edge gets it right there.
        let (back, front, left) = (q(&fight, 3, 0), q(&fight, 3, 6), q(&fight, 0, 2));
        fight.put(1, back, How::Step);
        fight.put(0, front, How::Step);
        assert!(aims(&fight).is_empty());
        fight.put(1, left, How::Step);
        play_at(&mut fight, 0, Slot::Ability, Aim::Dance(1, Dir(0)));
        assert_eq!(fight.apart(0, 1), 1);
    }

    #[test]
    fn the_crab_walks_its_row_and_pinches_whom_it_meets() {
        let who = [
            ("UKULELE", (0, 0)),
            ("FLUTE", (6, 6)),
            ("TUBA", (2, 2)),
            ("HARP", (5, 2)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        let hits = |fight: &Fight| [2, 3].map(|v| losses(fight, v).len());
        assert_eq!(hits(&fight), [1, 0]);
        // It goes to the right: 3, 4, then 5 with the harp on it, 6, and back again.
        walks(&mut fight, 2, &[]);
        assert_eq!(hits(&fight), [1, 0]);
        walks(&mut fight, 1, &[]);
        assert_eq!(hits(&fight), [1, 1]);
        // Out of its row nobody gets anything, and who steps onto it does.
        let out = q(&fight, 5, 4);
        fight.put(3, out, How::Step);
        walks(&mut fight, 3, &[]);
        assert_eq!(hits(&fight), [1, 1]);
        walks(&mut fight, 2, &[(3, 1), (2, 2)]);
        assert_eq!((hits(&fight), fight.stays.len()), ([2, 1], 0), "that was the third one");
    }

    #[test]
    fn there_is_one_rock_too_few() {
        let who = [
            ("UKULELE", (0, 0)),
            ("FLUTE", (0, 6)),
            ("TUBA", (2, 2)),
            ("HARP", (6, 2)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv3);
        let Some((_, All::Ukulele(Own::Lava(lava)))) = fight.stays_of(0).next() else {
            panic!("no lava");
        };
        let rocks: Vec<At> = lava.rocks.collect();
        assert_eq!(rocks.len(), 1);
        let burnt = |fight: &Fight, v: usize| losses(fight, v).len() - 1;
        let path = fight.walks(2, 3, Walk::USUAL).path(rocks[0]).into_iter();
        let path: Vec<(i8, i8)> = path.map(|q| fight.field.sq(q)).map(|s| (s.c, s.r)).collect();
        walks(&mut fight, 2, &path);
        assert_eq!(
            (fight.at(2), burnt(&fight, 2)),
            (rocks[0], 2),
            "two beats on the way there"
        );
        walks(&mut fight, 1, &[(1, 5)]);
        assert_eq!(losses(&fight, 1).len(), 0, "its own side doesn't mind");
        walks(&mut fight, 3, &[]);
        assert_eq!(burnt(&fight, 3), 4, "every beat on it");
        // One alone has a rock three steps off, and runs for it.
        let mut fight = on_stage(&[("UKULELE", (0, 0)), ("TUBA", (4, 4))]);
        play(&mut fight, 0, Slot::Lv3);
        fight.now.sn += 1;
        fight.start_turn(1);
        let plan = fight.choose(1, &[Slot::Ability], false, None);
        let Some((_, All::Ukulele(Own::Lava(lava)))) = fight.stays_of(0).next() else {
            panic!("no lava");
        };
        let rocks: Vec<At> = lava.rocks.collect();
        assert_eq!((rocks.len(), plan.path.len(), plan.path.last()), (1, 3, Some(rocks[0])));
    }

    #[test]
    fn it_rides_one_of_them_through_the_other() {
        let who = [
            ("UKULELE", (0, 3)),
            ("FLUTE", (0, 6)),
            ("TUBA", (2, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        let end = q(&fight, 6, 3);
        play_at(&mut fight, 0, Slot::Low, Aim::At(2, end));
        assert_eq!([0, 2, 3].map(|v| sq(&fight, v)), [(5, 3), (6, 3), (4, 3)]);
        let [board, pin] = [2, 3].map(|v| losses(&fight, v)[0].1);
        assert!(board > 2 * pin, "{board} and {pin}");
        // The next one goes round a corner.
        let (over, up) = (q(&fight, 4, 3), q(&fight, 4, 0));
        let way: Vec<At> = ride(&fight, 0, 2, up).into_iter().collect();
        assert_eq!(way, [end, over, up]);
    }
}
