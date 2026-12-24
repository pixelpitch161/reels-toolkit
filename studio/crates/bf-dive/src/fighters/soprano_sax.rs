//! Soprano Sax, the hornets: A tiny green sax whose hornets can be anything: a fist, the edge of the stage, even the sax itself.

use super::prelude::*;
use crate::stage::Sq;
use crate::tape::CARD;

pub(crate) const KIT: Kit = Kit {
    key: "SOPRANO SAX",
    size: Size::Light,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Hive mind",
            "Its hornets form one giant thing and hit one enemy up to 4 squares away. Next to it: a fist. In a straight line: an arrow, through everybody in it. Anywhere else: a fly swatter, from above.",
        ),
        Move::new(
            "SWELL",
            "One hornet stings an enemy up to 4 squares away, and it swells up until it fills 2 x 2 squares. For two rounds it fits over no bridge, and whatever covers two of its squares hits it twice.",
        ),
        Move::new(
            "BUZZ OFF",
            "The yellow and black stripes round the stage take off: they were hornets all along. On every beat they close in by a square from all sides and drive the enemies to the middle. Big beat: they all sting.",
        ),
        Move::new(
            "TAKE FIVE",
            "Ball and sax burst into five hornets, each on a free square next to an enemy, and all sting. For two rounds each is a fifth of its health and has to be hit by itself. Then they fly together.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::Foe(within_four, hive_mind),
    Act::Foe(within_four, swell),
    Act::All(anybody, buzz_off),
    Act::All(anybody, take_five),
]));

/// How many hornets TAKE FIVE makes of it.
const FIVE: usize = 5;

/// The square of a hornet that has been swatted.
const SWATTED: u8 = u8::MAX;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The swelling of SWELL.
    Swollen {
        /// Whose it is.
        on: u8,
        /// Which of its corners the one it swelled up from is, of [`CORNERS`].
        corner: u8,
    },
    /// The hornets that TAKE FIVE has made of it.
    Five {
        /// The square of each, or [`SWATTED`].
        at: [u8; FIVE],
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Swollen { on, .. } => Some(on.into()),
            Own::Five { .. } => None,
        }
    }

    /// (A swelling goes down in its own time, whoever has gone out meanwhile.)
    fn outlives(&self) -> bool {
        matches!(self, Own::Swollen { .. })
    }

    fn times(&self, _: &Fight, it: It, who: usize, covered: usize) -> usize {
        match *self {
            Own::Swollen { on, .. } if usize::from(on) == who => covered.min(2),
            Own::Five { .. } if it.by == who => covered,
            _ => 1,
        }
    }

    /// The hornet nearest to an enemy is the one that enemy aims at.
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Five { at } = *self
            && fight.against(who, it.by)
        {
            scatter(fight, it.by, &at, fight.at(who));
        }
    }

    fn floor(&self, fight: &Fight, _: It, who: usize, floor: &mut Floor) {
        if matches!(*self, Own::Swollen { on, .. } if usize::from(on) == who) {
            for q in (0..fight.field.stage.n()).filter(|&q| is_bridge(fight, q)) {
                floor.stops.add(q);
                floor.cost[q] += f64::from(fight.hp(who));
            }
        }
    }

    /// Tells what the swollen one `fills` wherever it gets to, and when it is `stuck` in front of a bridge.
    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At, how: How) {
        match *self {
            Own::Swollen { on, corner } if usize::from(on) == who => {
                if how == How::Step && is_bridge(fight, to) && !is_bridge(fight, from) {
                    fight.does(it, say("stuck").on(who).at(from).at(to));
                    fight.halt(who);
                    fight.send(who, from, Way::slides(0.35));
                }
                if !fight.stays_on(it) || !fight.alive(who) {
                    return;
                }
                let (corner, squares) = two_by_two(fight, who, Some(corner));
                fight.becomes(it, Own::Swollen { on, corner });
                fight.spread(who, squares);
                in_time(fight, |fight| {
                    fight.does(it, say("fills").on(who).all(fight.body(who)));
                });
            }
            Own::Five { mut at } if it.by == who => {
                at.iter_mut()
                    .filter(|q| usize::from(**q) == from)
                    .for_each(|q| *q = to as u8);
                fight.becomes(it, Own::Five { at });
                in_time(fight, |fight| fight.does(it, say("blown").at(from).at(to)));
            }
            _ => {}
        }
    }

    /// Whatever hits the hornets swats one of them, and only that one.
    fn blow(&self, fight: &mut Fight, it: It, blow: &mut Blow) {
        if let Own::Five { at } = *self
            && it.by == blow.foe
            && left(&at) > 1
        {
            let each = f64::from(fight.hp(blow.foe)) / left(&at) as f64;
            // (with that much of it gone it doesn't fly any more)
            if blow.d >= 0.4 * each {
                blow.d = each.max(1.0);
            }
        }
    }

    /// Tells which one is `swatted`, on which square, and how many are left.
    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, took: u16) {
        let Own::Five { mut at } = *self else { return };
        let (me, n) = (it.by, left(&at));
        let each = usize::from(fight.hp(me) + took) / n.max(1);
        if blow.foe != me || !fight.alive(me) || n < 2 || usize::from(took) < each {
            return;
        }
        let on = fight.at(me);
        let there = (0..FIVE).filter(|&i| at[i] != SWATTED);
        let Some(i) = best_of(there, |i| -fight.straight(on, at[i].into())) else {
            return;
        };
        let q = usize::from(std::mem::replace(&mut at[i], SWATTED));
        fight.becomes(it, Own::Five { at });
        in_time(fight, |fight| {
            fight.does(it, say("swatted").at(q).n(left(&at) as f64));
            scatter(fight, me, &at, fight.at(blow.me));
        });
    }

    fn takes(&self, _: &Fight, it: It, who: usize) -> Takes {
        match self {
            Own::Five { .. } if it.by == who => Takes::Turn,
            _ => Takes::Nothing,
        }
    }

    /// Tells how they `fly` on to the next enemies: from where, to where, one after the other, and whom each stings.
    fn plays(&self, fight: &mut Fight, it: It, me: usize) {
        let Own::Five { mut at } = *self else { return };
        let mut to = beside_enemies(fight, me, left(&at));
        let mut fly = say("fly");
        let mut stung = Heads::new();
        for q in at.iter_mut().filter(|q| **q != SWATTED) {
            // (each to the nearest of them: nobody flies about for nothing)
            let from = usize::from(*q);
            let Some(i) = best_of(0..to.len(), |i| -fight.straight(from, to[i].0)) else {
                break;
            };
            let (next, foe) = to.swap_remove(i);
            fly = fly.at(from).at(next).on(foe);
            stung.push(foe);
            *q = next as u8;
        }
        fight.does(it, fly);
        fight.becomes(it, Own::Five { at });
        fight.later(2.5, |fight| scatter(fight, me, &at, fight.at(me)));
        for (i, foe) in stung.into_iter().enumerate() {
            fight.later(3.0 + RATTLE * i as f64, |fight| {
                if fight.alive(me) {
                    fight.bites(it, foe, 0.15);
                }
            });
        }
    }

    fn ends(&self, fight: &mut Fight, it: It) {
        let who = match *self {
            Own::Swollen { on, .. } => on.into(),
            Own::Five { .. } => it.by,
        };
        fight.spread(who, Squares::NONE);
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Five { at } = *self else { return None };
        let now = at.map(|q| if q == SWATTED { q } else { to(q.into()) as u8 });
        (now != at).then_some(Own::Five { at: now }.into())
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match self {
            Own::Swollen { .. } => 0.5,
            Own::Five { at } => 0.25 * left(at) as f64,
        }
    }
}

/// Does this before the next turn starts: the last hits of a long move come when that has begun, and what stays on the stage may
/// be over by then.
fn in_time(fight: &mut Fight, what: impl FnOnce(&mut Fight)) {
    let late = fight
        .tape
        .as_ref()
        .map_or(0.0, |t| t.beat() - CARD - fight.now.hit - 1.0);
    fight.later(-late.max(0.0), what);
}

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

fn is_bridge(fight: &Fight, q: At) -> bool {
    fight.field.stage.map.bridge(fight.field.sq(q))
}

// ---- Hive mind

/// Tells what the swarm turns into: a `fist` or a `swatter` (on whom, and from which square to which), or an `arrow` (through
/// whom, and over which squares, the first one being where it starts).
fn hive_mind(fight: &mut Fight, me: usize, foe: usize) {
    let from = fight.at(me);
    let on = best_of(fight.body(foe), |q| -fight.straight(from, q)).unwrap_or(fight.at(foe));
    if fight.apart(me, foe) > 1 {
        let rows = Dir::ALL.map(|dir| fight.row(from, dir, Line::flies(FAR)));
        // (through as much of it as there is a way)
        let covers = |row: Row| row.into_iter().collect::<Squares>().both(fight.body(foe)).many();
        if let Some(row) = best_of(rows, |row| covers(row) as f64).filter(|&row| covers(row) > 0) {
            let squares: Squares = row.into_iter().collect();
            let hit = fight.foes_on(me, squares);
            fight.tell(me, say("arrow").at(from).all(row).whom(hit));
            fight.hit_on(me, squares, 0.8);
            return;
        }
    }
    let what = if fight.apart(me, foe) > 1 { "swatter" } else { "fist" };
    fight.tell(me, say(what).on(foe).at(from).at(on));
    fight.hit(me, foe, 1.0);
}

// ---- SWELL

/// The four ways to lie on 2 x 2 squares: how far the first column and row of these are from the square of its own.
const CORNERS: [(i8, i8); 4] = [(0, -1), (-1, -1), (0, 0), (-1, 0)];

/// The 2 x 2 squares with most room for `v`, or as many of them as there are, and which of [`CORNERS`] that is; of those as
/// good the one it has lain in so far (`was`). Before it swells whoever stands there makes room.
fn two_by_two(fight: &Fight, v: usize, was: Option<u8>) -> (u8, Squares) {
    let (at, sq) = (fight.at(v), fight.field.sq(fight.at(v)));
    let room = |&q: &At| {
        let taken = fight
            .who(q)
            .is_some_and(|w| w != v && (was.is_some() || fight.of(w).dug));
        q == at || !taken && !fight.shut(q) && !is_bridge(fight, q)
    };
    let lies = |(c, r): (i8, i8)| {
        let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(x, y)| Sq::new(sq.c + c + x, sq.r + r + y));
        let there = four.into_iter().filter_map(|s| fight.field.stage.find(s));
        there.filter(room).collect::<Squares>()
    };
    let others = |squares: Squares| squares.filter(|&q| fight.who(q).is_some_and(|w| w != v)).count();
    let all = (0..4u8).map(|i| (i, lies(CORNERS[usize::from(i)])));
    let good = |i: u8, squares: Squares| (squares.many(), was == Some(i), 4 - others(squares));
    all.rev()
        .max_by_key(|&(i, squares)| good(i, squares))
        .unwrap_or((0, Squares::just(at)))
}

/// Tells whom it stings (`sting`), and then that one is `swollen`: on which squares, and who was squeezed aside.
fn swell(fight: &mut Fight, me: usize, foe: usize) {
    fight.tell(me, say("sting").on(foe).at(fight.at(foe)));
    fight.hit(me, foe, 0.8);
    deflate(fight, foe);
    // (who is on more squares than one already doesn't swell)
    if !fight.alive(foe) || !fight.of(foe).also.none() {
        return;
    }
    let (corner, squares) = two_by_two(fight, foe, None);
    let aside = fight.there().only(|v| v != foe && squares.has(fight.at(v)));
    for v in aside {
        let from = fight.at(v);
        let free = fight.spots(from, FAR).without(squares);
        if let Some(q) = best_of(free, |q| -fight.straight(from, q)) {
            fight.send(v, q, Way::slides(0.4));
        }
    }
    fight.spread(foe, squares);
    let own = Own::Swollen { on: foe as u8, corner };
    let said = aside.into_iter().fold(say("swollen").on(foe), |said, v| said.on(v));
    fight.comes_to_stay(me, own, Span::Rounds(2), said.all(fight.body(foe)));
}

/// The air goes out of `v`, if it is swollen.
fn deflate(fight: &mut Fight, v: usize) {
    fight.end_all(|_, own| matches!(*own, All::SopranoSax(Own::Swollen { on, .. }) if usize::from(on) == v));
}

// ---- BUZZ OFF

/// The hornets have closed in by `k` squares from all sides: these are left between them. There is always room for all the
/// `foes`: at least one row and column for one of them, two for up to four, and three for more.
fn between_them(fight: &Fight, k: i8, foes: usize) -> Squares {
    let map = &fight.field.stage.map;
    let least = [1, 1, 2, 2, 2][foes.min(4)] + i8::from(foes > 4);
    let in_it = |x: i8, n: u8| {
        let (n, k) = (n as i8, k.min((n as i8 - least) / 2).max(0));
        (k..n - k).contains(&x)
    };
    let on = |&q: &At| in_it(fight.field.sq(q).c, map.w()) && in_it(fight.field.sq(q).r, map.h()) && !fight.shut(q);
    (0..fight.field.stage.n()).filter(on).collect()
}

/// Tells how the stripes `close` in (they are n squares from every side then) and drive on whom they get to, and whom they
/// `sting`.
fn buzz_off(fight: &mut Fight, me: usize) {
    let foes = fight.foes(me);
    let mut closed = 0;
    for beats in [-2.0, -1.0] {
        fight.later(beats, |fight| {
            // (no further than there is floor for all of them: the middle may be a hole)
            let can_stand = |&q: &At| fight.who(q).is_none_or(|v| foes.has(v));
            if between_them(fight, closed + 1, foes.len()).filter(can_stand).count() >= foes.len() {
                closed += 1;
            }
            let mut left = between_them(fight, closed, foes.len());
            let driven = foes.only(|v| fight.alive(v) && !left.has(fight.at(v)) && !fight.of(v).dug);
            let mut go: Vec<(usize, At, Way)> = Vec::new();
            for v in driven {
                // (over gaps, too: nobody stays behind)
                let from = fight.at(v);
                let room = left.filter(|&q| fight.who(q).is_none() && !fight.shut_to(q, v));
                let near = |q: At| -10.0 * f64::from(fight.dist(from, q)) - fight.straight(from, q);
                if let Some(q) = best_of(room, near) {
                    left.remove(q);
                    go.push((v, q, Way::HOP));
                }
            }
            fight.tell(me, say("close").whom(driven).n(closed.into()));
            fight.send_all(&go);
        });
    }
    fight.tell(me, say("sting").whom(foes));
    for foe in foes {
        fight.hit(me, foe, if foes.len() > 1 { 1.1 } else { 1.8 });
    }
}

// ---- TAKE FIVE

/// How many beats lie between the stings of two hornets.
const RATTLE: f64 = 0.12;

/// How many of the hornets are left.
fn left(at: &[u8; FIVE]) -> usize {
    at.iter().filter(|&&q| q != SWATTED).count()
}

/// Squares next to enemies for `n` hornets of `me`, each with the enemy it is next to: every enemy gets one in its turn, and
/// round one enemy they are as far from each other as they can. (Where there is no room any more they are a bit further away.)
fn beside_enemies(fight: &Fight, me: usize, n: usize) -> Vec<(At, usize)> {
    let (foes, own) = (fight.foes(me).sorted_by(|v| fight.apart(me, v)), fight.body(me));
    let mut all: Vec<(At, usize)> = Vec::with_capacity(n);
    for i in 0..n {
        let turns = (0..foes.len()).filter_map(|j| foes.get((i + j) % foes.len()));
        let place = |foe: usize, r: u8| {
            let free = own.filter(|&q| fight.far(q, foe) <= r).collect::<Squares>();
            let free = fight.body(foe).fold(free, |free, q| free.and(fight.spots(q, r)));
            let taken: Squares = all.iter().map(|a| a.0).collect();
            let from_others = |q: At| {
                all.iter()
                    .filter(|a| a.1 == foe)
                    .map(|a| fight.straight(q, a.0))
                    .fold(9.0, f64::min)
            };
            let far = |q: At| f64::from(fight.far(q, foe));
            let good = |q: At| from_others(q) - 10.0 * far(q) - 0.01 * fight.straight(q, fight.at(me));
            best_of(free.without(taken), good).map(|q| (q, foe))
        };
        let near = turns.clone().find_map(|foe| place(foe, 1));
        match near.or_else(|| turns.clone().find_map(|foe| place(foe, FAR))) {
            Some(place) => all.push(place),
            None => break,
        }
    }
    all
}

/// The hornets of `me` get to their squares: it is on all of these, and its own one, which is aimed at, is the one nearest to
/// `near`, and of two as near the one nearer to the crowd, who see it best.
fn scatter(fight: &mut Fight, me: usize, at: &[u8; FIVE], near: At) {
    if !fight.alive(me) {
        return;
    }
    let all = at.iter().filter(|&&q| q != SWATTED).map(|&q| usize::from(q));
    // (one can hover over a hole that has come since, but nobody gets at it there)
    let squares: Squares = all.filter(|&q| !fight.shut(q)).collect();
    let Some(first) = best_of(squares, |q| 0.001 * q as f64 - fight.straight(near, q)) else {
        fight.spread(me, squares);
        return;
    };
    fight.later(fight.still_moves(me), |fight| {
        let old = fight.at(me);
        if !fight.of(me).also.has(first) {
            fight.send(me, first, Way::AT_ONCE);
        } else if first != old {
            // (it is there already: only another one of them counts as the first, and nobody has moved)
            let x = fight.of_mut(me);
            x.at = first as u8;
            x.also.remove(first);
            x.also.add(old);
            fight.note(|f| What::Move {
                who: me,
                to: f.sq(first),
                how: How::Own,
                way: Some(Way::AT_ONCE),
            });
        }
        // (something may lie in wait where it gets to)
        if fight.alive(me) {
            fight.spread(me, squares);
        }
    });
}

/// Tells where it `bursts`, on which squares its hornets are then, and whom each stings; from the big beat on they are `five`.
fn take_five(fight: &mut Fight, me: usize) {
    deflate(fight, me);
    let (from, to) = (fight.at(me), beside_enemies(fight, me, FIVE));
    let said = to
        .iter()
        .fold(say("bursts").at(from), |said, &(q, foe)| said.at(q).on(foe));
    fight.tell(me, said);
    let mut at = [SWATTED; FIVE];
    for (slot, place) in at.iter_mut().zip(&to) {
        *slot = place.0 as u8;
    }
    fight.later(-0.25, |fight| scatter(fight, me, &at, from));
    if !fight.alive(me) {
        return;
    }
    let five = say("five").all(to.iter().map(|t| t.0));
    fight.comes_to_stay(me, Own::Five { at }, Span::Rounds(2), five);
    for (i, (_, foe)) in to.into_iter().enumerate() {
        fight.later(RATTLE * i as f64, |fight| {
            fight.hit(me, foe, 0.3);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn a_fist_an_arrow_and_a_swatter() {
        let who = [
            ("SOPRANO SAX", (0, 3)),
            ("FLUTE", (0, 6)),
            ("TUBA", (2, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(3));
        assert_eq!(
            (losses(&fight, 2).len(), losses(&fight, 3).len()),
            (1, 1),
            "right through both"
        );
        turn(&mut fight, 0, &[(0, 2)], Some((Slot::Ability, Aim::Foe(3))));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 2), "from above");
        turn(&mut fight, 0, &[(1, 2)], Some((Slot::Ability, Aim::Foe(2))));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 2), "next to it");
    }

    #[test]
    fn it_swells_and_an_arrow_hits_it_twice() {
        let who = [
            ("SOPRANO SAX", (0, 3)),
            ("FLUTE", (0, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!(fight.body(2).many(), 4);
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(2))));
        assert_eq!(losses(&fight, 2).len(), 3, "the sting, and the arrow twice");
        walks(&mut fight, 2, &[(3, 4), (3, 5)]);
        assert_eq!((fight.body(2).many(), sq(&fight, 2)), (4, (3, 5)));
        for v in [1, 3, 0, 1, 2, 3] {
            walks(&mut fight, v, &[]);
        }
        assert!(fight.stays.is_empty() && fight.body(2).many() == 1, "the air is out");
    }

    #[test]
    fn it_squeezes_others_aside() {
        let who = [
            ("SOPRANO SAX", (3, 5)),
            ("FLUTE", (0, 6)),
            ("TUBA", (0, 0)),
            ("HARP", (1, 0)),
        ];
        let mut fight = on_stage(&who);
        fight.put(0, q(&fight, 2, 2), How::Jump);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!(
            (fight.body(2).many(), sq(&fight, 2)),
            (4, (0, 0)),
            "all of the corner is its own"
        );
        assert!(fight.at(3) != q(&fight, 1, 0) && fight.apart(2, 3) == 1);
    }

    #[test]
    fn the_stripes_drive_them_to_the_middle() {
        let who = [
            ("SOPRANO SAX", (3, 6)),
            ("FLUTE", (0, 6)),
            ("TUBA", (0, 0)),
            ("HARP", (6, 3)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((2, 2), (4, 3)));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        // One enemy alone gets it all.
        let mut fight = on_stage(&[("SOPRANO SAX", (0, 3)), ("TUBA", (6, 6))]);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((4, 4), 1));
    }

    #[test]
    fn five_hornets_and_every_hit_swats_one() {
        let mut fight = on_stage(&[("SOPRANO SAX", (0, 3)), ("TUBA", (3, 3))]);
        fight.of_mut(0).hp = 300;
        play(&mut fight, 0, Slot::Low);
        assert_eq!((losses(&fight, 1).len(), fight.body(0).many()), (5, 5));
        assert!(fight.body(0).into_iter().all(|q| fight.far(q, 1) == 1));
        for n in 1..4u8 {
            fight.hit(1, 0, 1.4);
            let left = 5 - usize::from(n);
            assert_eq!(
                (fight.body(0).many(), fight.hp(0)),
                (left, 60 * left as u16),
                "{n} swatted"
            );
        }
        // Two of them sting on its turn, wherever the Tuba goes, and then it is one ball again.
        walks(&mut fight, 1, &[]);
        assert_eq!(turn(&mut fight, 0, &[], None), crate::record::Play::Taken);
        assert_eq!(losses(&fight, 1).len(), 7);
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 0, &[]);
        assert_eq!((fight.stays.len(), fight.body(0).many(), fight.hp(0)), (0, 1, 120));
    }
}
