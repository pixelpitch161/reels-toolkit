//! Contrabass Clarinet, the tugboat: Put, put, put: a tiny, stubborn tugboat with a giant horn, and something is always hanging on its rope.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CONTRABASS CLARINET",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Tug life",
            "Throws its rope round an enemy up to 4 squares away and yanks. The rope stays on: when the tugboat walks on its next turn, that enemy is towed along behind it, square by square, wherever it goes.",
        ),
        Move::new(
            "SPARE TIRE",
            "Rolls a fat tire at an enemy up to 4 squares away, and it sticks round its belly. For two turns that enemy bounces off everybody it walks up to: both land a square further apart, and it gets hurt.",
        ),
        Move::new(
            "FOG BANK",
            "Fog covers 3 by 3 squares up to 4 squares away and creeps one square every turn towards the nearest enemy, for two rounds. Every enemy it swallows is rammed by something you never see, and thrown out.",
        ),
        Move::new(
            "BIGGER BOAT",
            "Pulls a giant ship onto the stage: its front crashes in over the edge, three rows wide, and rams every enemy there. On its next two turns the ship follows wherever the tugboat walks, and rams again.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Foe(within_four, tug_life),
    Act::Foe(within_four, spare_tire),
    Act::Square(for_the_fog, fog_bank),
    Act::Own(berths, bigger_boat),
]);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The rope of Tug life.
    Rope {
        /// Round whom it is.
        on: u8,
        /// The turn in which it was thrown.
        since: u16,
    },
    /// The tire of SPARE TIRE.
    Tire {
        /// Who wears it.
        on: u8,
        /// For how many turns of its own.
        left: u8,
        /// The turn in which it has bounced last.
        bounced: u16,
    },
    /// The cloud of FOG BANK.
    Fog {
        /// The square in its middle.
        at: u8,
        /// The turn in which it has moved last, or come.
        crept: u16,
    },
    /// The ship of BIGGER BOAT.
    Ship(Ship),
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Rope { on, .. } | Own::Tire { on, .. } => Some(on.into()),
            _ => None,
        }
    }

    fn stands(&self, fight: &Fight, _: It) -> Squares {
        match self {
            Own::Ship(ship) => ship.squares(fight),
            _ => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::Fog { at, crept } if to(at.into()) != usize::from(at) => {
                let at = to(at.into()) as u8;
                Some(Own::Fog { at, crept }.into())
            }
            _ => None,
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At, how: How) {
        if how != How::Step {
            return;
        }
        match *self {
            Own::Rope { on, .. } if who == it.by => tows(fight, it, on.into(), from),
            Own::Tire { on, left, bounced } if usize::from(on) == who && bounced != fight.now.sn => {
                let meets = |w: usize| w != who && fight.far(to, w) == 1 && fight.far(from, w) > 1;
                if let Some(w) = fight.there().only(meets).first() {
                    let bounced = fight.now.sn;
                    fight.becomes(it, Own::Tire { on, left, bounced });
                    bounces(fight, it, who, w);
                }
            }
            Own::Ship(ship) if who == it.by => ship.follows(fight, it, from, to),
            _ => {}
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            Own::Rope { since, .. } if who == it.by && since != fight.now.sn => fight.end(it),
            Own::Tire { on, left, bounced } if usize::from(on) == who => {
                let left = left - 1;
                fight.becomes(it, Own::Tire { on, left, bounced });
                if left == 0 {
                    fight.end(it);
                }
            }
            Own::Fog { at, crept } if crept != fight.now.sn => creeps(fight, it, at.into()),
            Own::Ship(ship) if who == it.by && ship.since != fight.now.sn => {
                let left = ship.left - 1;
                fight.becomes(it, Own::Ship(Ship { left, ..ship }));
                if left == 0 {
                    fight.end(it);
                }
            }
            _ => {}
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        let hurts = |share: f64| share * fight.field.average * fight.field.strength[it.by];
        match *self {
            Own::Tire { on, bounced, .. } if usize::from(on) == who && bounced != fight.now.sn => {
                let at = fight.at(who);
                let mut near = Squares::NONE;
                for w in fight.there().only(|w| w != who && fight.far(at, w) > 1) {
                    near.join(fight.round_about(fight.at(w), 1));
                }
                for q in near {
                    floor.cost[q] += hurts(BOING);
                    floor.stops.add(q);
                }
            }
            // (it only catches who is in it at the end of a turn, but who knows how far one gets)
            Own::Fog { at, .. } if fight.against(it.by, who) => {
                for q in fight.round_about(at.into(), 1) {
                    floor.cost[q] += hurts(0.4 * CAUGHT);
                }
            }
            _ => {}
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Rope { on, .. } => 0.2 + 0.02 * f64::from(fight.apart(it.by, on.into())),
            Own::Tire { left, .. } => 0.25 * f64::from(left),
            Own::Fog { at, .. } => {
                let near = fight.near_to(it.by, at.into(), 3).len();
                0.25 + 0.2 * near as f64
            }
            Own::Ship(ship) => 0.3 * f64::from(ship.left),
        }
    }
}

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Whether that is the rope of `me`, or its tire.
fn is_rope(own: &All) -> bool {
    matches!(own, All::ContrabassClarinet(Own::Rope { .. }))
}

// ---- Tug life

/// The rope is round it and tight on the big beat. It has only one.
fn tug_life(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && is_rope(own));
    fight.tell(me, say("yank").on(foe));
    fight.hit(me, foe, 0.8);
    if fight.alive(foe) {
        let own = Own::Rope {
            on: foe as u8,
            since: fight.now.sn,
        };
        fight.comes_to_stay(me, own, Span::Open, say("rope").on(foe));
    }
}

/// `foe` comes a square nearer to where the tugboat was a step ago, round everybody in its way. Tells how it is `towed`
/// (from where, to where).
fn tows(fight: &mut Fight, it: It, foe: usize, tug: At) {
    let on = fight.at(foe);
    if fight.of(foe).away || on == tug {
        return;
    }
    let others: Squares = fight.there().into_iter().map(|w| fight.at(w)).collect();
    let next = fight.next_on_way(on, Squares::just(tug), others);
    let Some(q) = next.filter(|&q| fight.free(q) && !fight.shut_to(q, foe)) else {
        return;
    };
    fight.does(it, say("towed").on(foe).at(on).at(q));
    fight.bites(it, foe, 0.1);
    fight.send(foe, q, Way::slides(0.6).landing());
}

// ---- SPARE TIRE

/// How much a bounce hurts who wears the tire.
const BOING: f64 = 0.4;
/// How far apart they fly.
const APART: Way = Way::flies(0.6, 0.7);

/// It plops over it on the big beat. Nobody wears two of them.
fn spare_tire(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| {
        by == me && matches!(own, All::ContrabassClarinet(Own::Tire { on, .. }) if usize::from(*on) == foe)
    });
    fight.tell(me, say("tire").on(foe));
    fight.hit(me, foe, 0.7);
    if fight.alive(foe) {
        let own = Own::Tire {
            on: foe as u8,
            left: 2,
            bounced: 0,
        };
        fight.comes_to_stay(me, own, Span::Open, say("tire").on(foe));
    }
}

/// `v` has walked up to `w`: both hop a square back, if there is one, and the walk is over. Tells of the `boing` (who wears
/// the tire and whom it met, on which squares, and n is the way from there to the first one).
fn bounces(fight: &mut Fight, it: It, v: usize, w: usize) {
    let back = fight.toward(w, v);
    fight.does(
        it,
        say("boing")
            .on(v)
            .on(w)
            .at(fight.at(v))
            .at(fight.at(w))
            .n(f64::from(back.0)),
    );
    fight.halt(v);
    fight.bites(it, v, BOING);
    let mut go = Vec::with_capacity(2);
    for (x, dir) in [(v, back), (w, back.turned(4))] {
        let next = fight.ahead(x, dir);
        let next = next.filter(|&q| fight.free(q) && !fight.shut_to(q, x));
        go.extend(next.map(|q| (x, q, APART)));
    }
    fight.send_all(&go);
}

// ---- FOG BANK

/// What it costs to be caught by the fog later on.
const CAUGHT: f64 = 0.6;
/// How they shoot out of it.
const OUT: Way = Way::flies(0.5, 0.8).turning(1.0);

/// The squares up to 4 away where the fog swallows the most of them. Of those the ones where the tugboat stays out of it,
/// and where it covers the most squares and isn't right at the back, where one would hardly see it.
fn for_the_fog(fight: &Fight, me: usize) -> Vec<At> {
    let at = fight.at(me);
    let worth = |q: At| match fight.near_to(me, q, 1).len() {
        0 => 0,
        n => {
            let front = usize::from(fight.field.sq(q).r > 1);
            let out = usize::from(fight.dist(q, at) > 1);
            20 * n + 10 * out + fight.round_about(q, 1).many() + 2 * front
        }
    };
    let squares = fight.round_about(at, 4);
    let most = squares.map(worth).max().unwrap_or(0);
    squares.filter(|&q| most > 0 && worth(q) == most).collect()
}

/// On the big beat everybody in it is rammed. Tells of the `fog` (its middle), whom it has swallowed.
fn fog_bank(fight: &mut Fight, me: usize, q: At) {
    let there = fight.near_to(me, q, 1);
    fight.tell(me, say("fog").at(q).whom(there));
    let own = Own::Fog {
        at: q as u8,
        crept: fight.now.sn,
    };
    let it = fight.comes_to_stay(me, own, Span::Rounds(2), say("fog").at(q).whom(there));
    for foe in there {
        fight.hit(me, foe, 1.2);
    }
    throws_out(fight, it, q, there);
}

/// At the end of every turn it comes a square nearer to the nearest enemy, unless it has got one, and rams whoever is in it.
/// Tells how it `creeps` (from where, to where).
fn creeps(fight: &mut Fight, it: It, at: At) {
    let mut middle = at;
    let nearest = fight.foes(it.by).sorted_by(|v| fight.far(at, v)).first();
    if let Some(v) = nearest.filter(|&v| fight.far(at, v) > 1) {
        let to = fight.at(v);
        let near = fight
            .round_about(at, 1)
            .filter(|&q| fight.straight(q, to) < fight.straight(at, to));
        middle = best_of(near, |q| -fight.straight(q, to)).unwrap_or(at);
    }
    let crept = fight.now.sn;
    fight.becomes(
        it,
        Own::Fog {
            at: middle as u8,
            crept,
        },
    );
    fight.later(0.25, |fight| {
        if middle != at {
            fight.does(it, say("creeps").at(at).at(middle));
        }
        let there = fight.near_to(it.by, middle, 1);
        for foe in there {
            fight.bites(it, foe, CAUGHT);
        }
        throws_out(fight, it, middle, there);
    });
}

/// All of these fly out at the side that is nearest to them, two squares clear of it if there is room. Tells who is `rammed`
/// (from where, to where).
fn throws_out(fight: &mut Fight, it: It, middle: At, some: Heads) {
    for foe in some {
        if !fight.alive(foe) || fight.of(foe).away {
            continue;
        }
        let from = fight.at(foe);
        let clear = |q: At| f64::from(fight.dist(q, middle).min(3));
        let free = fight.spots(from, FAR).filter(|&q| fight.dist(q, middle) > 1);
        // (not to where the cloud would hide it)
        let hidden = |q: At| {
            let (s, m) = (fight.field.sq(q), fight.field.sq(middle));
            s.r < m.r && (s.c - m.c).abs() <= 1
        };
        let far = |q: At| {
            let less = if hidden(q) { 4.0 } else { 0.0 };
            1.2 * clear(q) - fight.straight(q, from) + 0.1 * fight.straight(q, middle) - less
        };
        let Some(q) = best_of(free, far) else { continue };
        fight.does(it, say("rammed").on(foe).at(from).at(q));
        fight.send(foe, q, OUT);
    }
}

// ---- BIGGER BOAT

/// How many rows of squares of the ship stay over the stage when it has come to rest.
const RESTS: i8 = 3;
/// How they fly off its bow.
const ASHORE: Way = Way::flies(0.7, 0.9).turning(1.0);

/// A ship that has come in over the back of the stage, three columns wide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ship {
    /// The column in its middle.
    col: i8,
    /// How many rows of squares it covers.
    deep: i8,
    /// For how many turns of the tugboat it stays.
    left: u8,
    /// The turn in which it came.
    since: u16,
    /// Whom it has rammed in turn `sn`, a bit each.
    rammed: u8,
    sn: u16,
}

impl Ship {
    /// The squares it is on.
    fn squares(&self, fight: &Fight) -> Squares {
        let stage = &fight.field.stage;
        let on = |q: &At| (stage.sq[*q].c - self.col).abs() <= 1 && stage.sq[*q].r < self.deep;
        (0..stage.n()).filter(on).collect()
    }

    /// Where it is, as a number for the drawing: a hundred for every column, and one for every row.
    fn place(&self) -> f64 {
        100.0 * f64::from(self.col) + f64::from(self.deep)
    }

    /// The tugboat has taken a step, and the ship takes the same one, as far as there is stage and unless it would run its
    /// tugboat over. Tells how it `sails` (n is its new place), and whom it `rams`.
    fn follows(mut self, fight: &mut Fight, it: It, from: At, to: At) {
        let (a, b) = (fight.field.sq(from), fight.field.sq(to));
        let (w, h) = size(fight);
        let col = (self.col + b.c - a.c).clamp(1, (w - 2).max(1));
        let deep = (self.deep + b.r - a.r).clamp(1, h);
        let ways = [(col, deep), (self.col, deep), (col, self.deep)];
        let new = |&(col, deep): &(i8, i8)| Ship { col, deep, ..self };
        let mut ways = ways.iter().map(new);
        let Some(ship) = ways.find(|s| *s != self && !s.squares(fight).has(to)) else {
            return;
        };
        self = ship;
        let squares = self.squares(fight);
        // (nor when there is no room for whoever is in its way)
        if fly_off(fight, squares, squares).is_none() {
            return;
        }
        if self.sn != fight.now.sn {
            (self.sn, self.rammed) = (fight.now.sn, 0);
        }
        let some = fight.foes_on(it.by, squares);
        let had = self.rammed;
        for v in some {
            self.rammed |= 1 << v;
        }
        fight.becomes(it, Own::Ship(self));
        fight.does(it, say("sails").n(self.place()));
        for v in some.only(|v| had >> v & 1 == 0) {
            fight.does(it, say("rams").on(v).at(fight.at(v)));
            fight.bites(it, v, 0.5);
        }
        let go = fly_off(fight, squares, squares);
        fight.send_all(&go.unwrap_or_default());
    }
}

/// How wide and how deep the stage is.
fn size(fight: &Fight) -> (i8, i8) {
    let all = || fight.field.stage.sq.iter();
    let (c, r) = (all().map(|q| q.c).max(), all().map(|q| q.r).max());
    (c.unwrap_or(0) + 1, r.unwrap_or(0) + 1)
}

/// The ship that comes in with its middle in column `col`: as far as the last enemy it reaches without running over `me`.
fn ship_at(fight: &Fight, me: usize, col: i8) -> Option<Ship> {
    let whole = Ship {
        col,
        deep: i8::MAX,
        left: 2,
        since: fight.now.sn,
        rammed: 0,
        sn: 0,
    };
    let row = |v: usize| fight.field.sq(fight.at(v)).r;
    let all = whole.squares(fight);
    let end = if all.has(fight.at(me)) { row(me) } else { i8::MAX };
    let reached = fight.foes_on(me, all).only(|v| row(v) < end);
    let deep = reached.into_iter().map(row).max()? + 1;
    Some(Ship { deep, ..whole })
}

/// All the columns in which it would ram somebody.
fn berths(fight: &Fight, me: usize) -> Vec<Aim> {
    let cols = 1..=(size(fight).0 - 2).max(1);
    let there = cols.filter(|&col| ship_at(fight, me, col).is_some());
    there.map(|col| Aim::Far(Dir::ALL[2], col as u8)).collect()
}

/// It crashes in as far as it has to, and comes to rest a little further back. Tells of the `ship`: whom it rams, and n is
/// how far it comes in. (What stays says where it rests.)
fn bigger_boat(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Far(_, col) = aim else { return };
    let Some(ship) = ship_at(fight, me, col as i8) else {
        return;
    };
    let squares = ship.squares(fight);
    let some = fight.foes_on(me, squares);
    fight.tell(me, say("ship").whom(some).n(ship.place()));
    for v in some {
        fight.hit(me, v, 1.6);
    }
    // (it goes back further where there is no room for all of them beside it)
    let there = |deep: i8| Ship { deep, ..ship };
    let room = |deep: i8| Some((there(deep), fly_off(fight, squares, there(deep).squares(fight))?));
    let Some((rests, go)) = (0..=ship.deep.min(RESTS)).rev().find_map(room) else {
        return;
    };
    fight.send_all(&go);
    fight.comes_to_stay(me, Own::Ship(rests), Span::Open, say("ship").n(rests.place()));
}

/// How everybody on the squares that the ship has `run` over flies off, to the nearest free one that it doesn't stay on when it
/// `rests`. None if somebody would have to stay under it.
fn fly_off(fight: &Fight, run: Squares, rests: Squares) -> Option<Vec<(usize, At, Way)>> {
    let some = fight.there().only(|v| !fight.body(v).both(run).none());
    let mut taken = rests;
    let mut go = Vec::with_capacity(some.len());
    for v in some {
        let from = fight.at(v);
        let free = fight.spots(from, FAR).without(taken);
        // (over the bow rather than back along the ship)
        let near = |q: At| 0.2 * f64::from(fight.field.sq(q).r - fight.field.sq(from).r) - fight.straight(q, from);
        let Some(q) = best_of(free.without(run), near).or_else(|| best_of(free, near)) else {
            if fight.body(v).both(rests).none() {
                continue;
            }
            return None;
        };
        taken.add(q);
        go.push((v, q, ASHORE));
    }
    Some(go)
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::super::tuba;
    use super::*;

    #[test]
    fn whoever_is_on_its_rope_is_towed_along_on_its_next_walk() {
        let mut fight = on_stage(&[("CONTRABASS CLARINET", (0, 3)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (1, (3, 3)));
        // It can walk by itself, and is still on the rope.
        walks(&mut fight, 1, &[(4, 3)]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (1, (4, 3)));
        walks(&mut fight, 0, &[(0, 2), (0, 1)]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (3, (2, 2)));
        assert!(fight.stays.is_empty(), "until the tugboat has had that turn");
        walks(&mut fight, 0, &[(0, 0)]);
        assert_eq!(sq(&fight, 1), (2, 2));
    }

    #[test]
    fn who_wears_the_tire_bounces_off_everybody() {
        let who = [
            ("CONTRABASS CLARINET", (0, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (3, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!(losses(&fight, 2).len(), 1);
        // Off the harp, its own friend: a square back for both, and its walk is over.
        walks(&mut fight, 2, &[(3, 2), (3, 1), (4, 1)]);
        let places = (sq(&fight, 2), sq(&fight, 3));
        assert_eq!((losses(&fight, 2).len(), places), (2, ((3, 2), (3, 0))));
        // Off the tugboat, which has the edge behind it.
        walks(&mut fight, 2, &[(2, 3), (1, 3)]);
        let places = (sq(&fight, 2), sq(&fight, 0));
        assert_eq!((losses(&fight, 2).len(), places), (3, ((2, 3), (0, 3))));
        assert!(fight.stays.is_empty(), "two turns are over");
    }

    #[test]
    fn the_fog_throws_out_whoever_it_swallows_and_creeps_after_it() {
        let mut fight = on_stage(&[("CONTRABASS CLARINET", (0, 0)), ("TUBA", (3, 3))]);
        let middle = q(&fight, 3, 3);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Square(middle));
        assert_eq!(losses(&fight, 1).len(), 1);
        let far = |fight: &Fight| fight.dist(middle, fight.at(1));
        assert_eq!(far(&fight), 3, "two squares clear of it");
        // It doesn't get away by standing still.
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 1, "one square nearer");
        walks(&mut fight, 0, &[]);
        assert_eq!(losses(&fight, 1).len(), 2, "and there it is");
        for who in [1, 0, 1, 0] {
            walks(&mut fight, who, &[]);
        }
        assert!(fight.stays.is_empty(), "two rounds are over");
    }

    #[test]
    fn the_ship_rams_what_it_reaches_and_follows_its_tugboat() {
        let mut fight = on_stage(&[("CONTRABASS CLARINET", (0, 5)), ("TUBA", (3, 4))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Far(Dir::ALL[2], 3));
        assert_eq!(losses(&fight, 1).len(), 1);
        let ship = |fight: &Fight| {
            fight
                .stood
                .shut
                .map(|q| fight.field.sq(q))
                .map(|s| (s.c, s.r))
                .collect::<Vec<_>>()
        };
        let nine = |c: i8, deep: i8| {
            (0..deep)
                .flat_map(move |r| (c - 1..=c + 1).map(move |c| (c, r)))
                .collect::<Vec<_>>()
        };
        assert_eq!(ship(&fight), nine(3, 3), "it comes to rest three rows deep");
        // Down a row, and to the right: whoever is before its bow is rammed again, once a turn.
        fight.put(1, q(&fight, 4, 3));
        walks(&mut fight, 0, &[(1, 6), (2, 6)]);
        assert_eq!((ship(&fight), losses(&fight, 1).len()), (nine(5, 4), 2));
        assert!(!fight.stood.shut.has(fight.at(1)));
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty(), "two turns are over");
    }

    #[test]
    fn the_ship_keeps_back_where_there_is_no_room_to_get_out_of_its_way() {
        // Six on four by four squares, and holes in eight of those that are left: only two stay free.
        let who = [
            ("CONTRABASS CLARINET", (3, 0)),
            ("FLUTE", (3, 1)),
            ("HARP", (3, 2)),
            ("TUBA", (1, 0)),
            ("OBOE", (1, 1)),
            ("CELLO", (1, 2)),
        ];
        let mut fight = on_square(4, &who);
        let gone = [(0, 1), (0, 2), (0, 3), (1, 3), (2, 0), (2, 1), (2, 2), (3, 3)];
        let holes = tuba::Own::Holes(gone.into_iter().map(|(c, r)| q(&fight, c, r)).collect());
        fight.comes_to_stay(3, holes, Span::Open, say("holes"));
        play_at(&mut fight, 0, Slot::Low, Aim::Far(Dir::ALL[2], 1));
        for v in fight.there() {
            assert_eq!(losses(&fight, v).len(), usize::from(v > 2), "it rams them all the same");
            assert!(!fight.shut(fight.at(v)), "{v} stands under it");
        }
    }

    #[test]
    fn the_ship_never_runs_its_own_tugboat_over() {
        let mut fight = on_stage(&[("CONTRABASS CLARINET", (3, 2)), ("TUBA", (3, 5))]);
        let aims = fight.act(0, Slot::Low).aims(&fight, 0);
        let cols: Vec<u8> = aims
            .iter()
            .map(|a| if let Aim::Far(_, c) = a { *c } else { 9 })
            .collect();
        assert_eq!(cols, Vec::<u8>::new(), "it stands right before it");
        fight.put(0, q(&fight, 1, 4));
        assert_eq!(fight.act(0, Slot::Low).aims(&fight, 0).len(), 2);
    }
}
