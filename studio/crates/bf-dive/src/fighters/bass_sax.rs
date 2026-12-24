//! Bass Sax, the pinball machine: The stage is its pinball table, and everybody else is the ball.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS SAX",
    size: Size::Heavy,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Pad bumpers",
            "Two bumpers pop up out of the floor on both sides of an enemy up to 3 squares away, and it rattles between them: ding, ding, ding, ding. Then it shoots out on a free side.",
        ),
        Move::new(
            "MULTIBALL",
            "Three steel balls roll off across the stage and do not stop: with every turn, no matter whose, each rolls 2 squares further and bounces off edges and fighters. A ball is gone when it has hit an enemy.",
        ),
        Move::new(
            "TILT",
            "Tips the whole stage three times, on beats 2, 3 and 4, each time to another side. Every enemy rolls until something stops it: an edge, a fighter, a bumper. Every crash hurts. Its own side holds on.",
        ),
        Move::new(
            "EXTRA BALL",
            "Two giant flippers fold out at the front edge and bat the nearest enemy up the stage. They wait there. When the Bass Sax is knocked out, they shoot it back in, with a tenth of its health.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(in_reach, pad_bumpers),
        Act::Way(rolls_off, multiball),
        Act::Own(ways_round, tilt),
        Act::All(anybody, extra_ball),
    ])
    // (it has a whole stage to tip, and jumps to its first edge before beat 2)
    .walk(Slot::Lv3, Walk::STILL)
    .lead(|slot, _| if slot == Slot::Lv3 { 2.0 + STAMPS } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The bumpers of its ability, until the next pair pops up.
    Bumpers {
        /// The squares they stand on.
        at: Squares,
    },
    /// A steel ball of MULTIBALL.
    Ball {
        /// Where it is.
        at: u8,
        /// Which way it rolls.
        way: Dir,
    },
    /// The two flippers of EXTRA BALL, until they have saved it once.
    Flippers {
        /// The square at the front edge that lies between them.
        at: u8,
        /// Whether the Bass Sax is on its way down to them.
        drained: bool,
    },
}

impl Lasts for Own {
    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Bumpers { at } => at,
            _ => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::Bumpers { at } => {
                let new: Squares = at.map(to).collect();
                (new != at).then_some(Own::Bumpers { at: new }.into())
            }
            Own::Ball { at, way } => {
                let new = to(at.into()) as u8;
                (new != at).then_some(Own::Ball { at: new, way }.into())
            }
            // (the flippers belong to the edge, not to the boards that lie there)
            Own::Flippers { .. } => None,
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, _: usize, beat: u8) {
        // (its first two squares are a part of the move)
        if matches!(self, Own::Ball { .. }) && it.born != fight.now.sn && (beat == 1 || beat == 3) {
            rolls_on(fight, it, *self);
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        if !fight.against(it.by, who) || fight.at(who) != to {
            return;
        }
        match *self {
            // (the one that rattles between them has had enough of them for one turn)
            Own::Bumpers { at } if it.born != fight.now.sn => {
                if let Some(b) = bumper_at(fight, at, to) {
                    bumps(fight, it, who, b);
                }
            }
            Own::Ball { at, .. } if usize::from(at) == to => clonk(fight, it, who),
            _ => {}
        }
    }

    fn saves(&self, fight: &mut Fight, it: It, who: usize) -> Option<u16> {
        let Own::Flippers { at, drained } = *self else {
            return None;
        };
        if who != it.by {
            return None;
        }
        // (somebody who holds it off the stage has to let go of it first)
        if !drained && !fight.of(who).away {
            let from = fight.at(who);
            fight.becomes(it, Own::Flippers { at, drained: true });
            fight.later(fight.still_hit(who), |fight| {
                fight.does(it, say("drains").at(from).at(at.into()).on(who));
            });
            fight.halt(who);
            fight.leave(who);
        }
        Some(1)
    }

    fn spoils(&self, _: &mut Fight, it: It, who: usize, _: Slot, _: Aim) -> bool {
        // (on its way down it plays nothing)
        matches!(self, Own::Flippers { drained: true, .. }) && who == it.by
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, _: usize) {
        if let Own::Flippers { at, drained: true } = *self {
            shoots_it_back(fight, it, at.into());
        }
    }

    fn ends(&self, fight: &mut Fight, it: It) {
        if let Own::Flippers { at, drained: true } = *self {
            fight.back(it.by, at.into(), Way::AT_ONCE);
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        if !fight.against(it.by, who) {
            return;
        }
        let hit = fight.field.average * fight.field.strength[it.by];
        match *self {
            Own::Bumpers { at } => {
                for q in at
                    .flat_map(|b| STRAIGHT.map(|d| fight.field.stage.step(b, d)))
                    .flatten()
                {
                    floor.cost[q] += BUMP * hit;
                    floor.stops.add(q);
                }
            }
            Own::Ball { at, way } => {
                let mut on = (usize::from(at), way);
                for k in 0..4 {
                    floor.cost[on.0] += if k == 0 { CLONK } else { 0.5 * CLONK } * hit;
                    on = next_square(fight, it.by, on);
                }
            }
            Own::Flippers { .. } => {}
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Bumpers { .. } => 0.1 * fight.foes(it.by).len() as f64,
            Own::Ball { at, way } => {
                // (nobody stands still for it, but the way it goes says something)
                let mut on = (usize::from(at), way);
                for k in 0..8 {
                    on = next_square(fight, it.by, on);
                    if fight.who(on.0).is_some_and(|v| fight.against(it.by, v)) {
                        return CLONK * (0.75 - 0.05 * f64::from(k));
                    }
                }
                CLONK * 0.3
            }
            Own::Flippers { drained, .. } => {
                if drained {
                    0.5
                } else {
                    1.5
                }
            }
        }
    }
}

/// The four directions of what stands right beside something.
const STRAIGHT: [Dir; 4] = [Dir(0), Dir(2), Dir(4), Dir(6)];

// ---- Pad bumpers

/// What a bumper takes off whoever comes against it later.
const BUMP: f64 = 0.3;
/// How long before the big beat they pop up, and how far apart the four blows between them are, in beats.
const POPS: f64 = 1.0;
const DING: f64 = 0.2;

fn in_reach(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

/// The two free squares beside `q` that lie most on both sides of it, left and right of it if they can: never where they would
/// wall somebody in.
fn both_sides(fight: &Fight, q: At) -> List<2> {
    let round = Dir::ALL.map(|d| fight.step(q, d).filter(|&t| fight.free(t)));
    let reach = |also: Squares| {
        let steps = fight.field.stage.walk_from(q, |t| fight.shut(t) || also.has(t));
        steps.iter().flatten().count()
    };
    let all = reach(Squares::NONE);
    let closes = |also: Squares| reach(also) + also.many() < all;
    let mut pairs: Vec<(f64, [At; 2])> = Vec::new();
    for a in Dir::ALL {
        for b in Dir::ALL {
            if let (true, Some(p), Some(q)) = (a.0 < b.0, round[usize::from(a.0)], round[usize::from(b.0)]) {
                // (one in front of it hides a little of it, and one behind it is hidden)
                let deep = f64::from(u8::from(a.dr() != 0) + u8::from(b.dr() != 0));
                pairs.push((4.0 * f64::from(a.apart(b)) - deep, [p, q]));
            }
        }
    }
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
    let fits = |p: &&(f64, [At; 2])| !closes(p.1.into_iter().collect());
    if let Some((_, pair)) = pairs.iter().find(fits) {
        return pair.iter().copied().collect();
    }
    let one = round.into_iter().flatten().find(|&t| !closes(Squares::just(t)));
    one.into_iter().collect()
}

/// The bumper on one of `at` that touches `q`.
fn bumper_at(fight: &Fight, at: Squares, q: At) -> Option<At> {
    let beside = STRAIGHT.into_iter().filter_map(|d| fight.field.stage.step(q, d));
    beside.into_iter().find(|&t| at.has(t))
}

/// All the bumpers there are.
fn pads(fight: &Fight) -> Squares {
    let mut all = Squares::NONE;
    for s in &fight.stays {
        if let All::BassSax(Own::Bumpers { at }) = s.own {
            all.join(at);
        }
    }
    all
}

/// Where the enemy on `q` shoots out: across the way it rattled, two squares far if it can, and not right beside a bumper.
fn way_out(fight: &Fight, me: usize, q: At, at: Squares) -> Option<At> {
    let stage = &fight.field.stage;
    let across = |d: Dir| {
        at.map(|b| f64::from(stage.dir_to(q, b).apart(d) % 4))
            .fold(4.0, f64::min)
    };
    let ways = Dir::ALL.into_iter().flat_map(|d| {
        let one = fight.step(q, d).filter(|&t| fight.free(t));
        let two = one.and_then(|t| fight.step(t, d)).filter(|&t| fight.free(t));
        [one.map(|t| (t, d, 0.0)), two.map(|t| (t, d, 0.5))]
    });
    let pads = pads(fight);
    let good = |(t, d, far): (At, Dir, f64)| {
        let clear = if bumper_at(fight, pads, t).is_none() { 4.0 } else { 0.0 };
        // (away from the Bass Sax rather than at it)
        clear + across(d) + far + 0.1 * f64::from(fight.far(t, me))
    };
    best_of(ways.flatten(), good).map(|w| w.0)
}

/// They pop up on both sides of it, and it rattles between them. The `bumpers` stay: whom they have between them, its square
/// and theirs. Tells how it `rattles`: from which square, and where it shoots out; and of every `ding`, as long as there is
/// somebody between them (n is its number, from 0).
fn pad_bumpers(fight: &mut Fight, me: usize, foe: usize) {
    let q = fight.at(foe);
    let mut at = List::new();
    let mut they = None;
    fight.later(-POPS, |fight| {
        fight.end_all(|by, own| by == me && matches!(own, All::BassSax(Own::Bumpers { .. })));
        at = both_sides(fight, q);
        if !at.is_empty() {
            let own = Own::Bumpers {
                at: at.into_iter().collect(),
            };
            they = Some(fight.comes_to_stay(me, own, Span::Open, say("bumpers").at(q).all(at).on(foe)));
        }
    });
    let out = way_out(fight, me, q, at.into_iter().collect());
    fight.tell(me, say("rattles").at(q).all(out).on(foe));
    for i in 0..4 {
        fight.later(DING * f64::from(i), |fight| {
            if let Some(it) = they.filter(|_| fight.alive(foe)) {
                fight.does(it, say("ding").on(foe).n(f64::from(i)));
            }
            fight.hit(me, foe, 0.25);
        });
    }
    if let Some(out) = out {
        fight.later(DING * 3.0, |fight| fight.send(foe, out, SHOT));
    }
}

/// How the last blow shoots it out from between them, and how it is bumped away later.
const SHOT: Way = Way::flies(0.4, 0.4).turning(1.0);
const KICK: Way = Way::flies(0.35, 0.25);

/// The bumper on `b` hits whoever came against it, and sends it a square away. Tells of the `bump`: which one, from where to
/// where, and whom.
fn bumps(fight: &mut Fight, it: It, who: usize, b: At) {
    let q = fight.at(who);
    let away = fight.field.stage.dir_to(b, q);
    // (straight away from it if it can, and never against the next one: it would still be on its way on its own turn)
    let pads = pads(fight);
    let clear = |&t: &At| fight.free(t) && bumper_at(fight, pads, t).is_none();
    let mut ways = [0, 1, -1, 2, -2]
        .into_iter()
        .filter_map(|k| fight.step(q, away.turned(k)));
    let out = ways.find(clear);
    fight.halt(who);
    let wait = fight.still_comes(who).max(fight.still_hit(who));
    fight.later(wait, |fight| {
        fight.does(it, say("bump").at(b).at(q).all(out).on(who));
        fight.bites(it, who, BUMP);
        if let Some(out) = out {
            fight.send(who, out, KICK);
        }
    });
}

// ---- MULTIBALL

/// What a steel ball does to whoever it hits.
const CLONK: f64 = 0.5;

fn rolls_off(fight: &Fight, me: usize, dir: Dir) -> bool {
    let from = fight.at(me);
    anybody(fight, me) && next_square(fight, me, (from, dir)).1 == dir
}

/// Where a ball of `me` that rolls so gets to next, and which way it rolls then: it bounces off what is in its way, but not off
/// an enemy.
fn next_square(fight: &Fight, me: usize, (at, way): (At, Dir)) -> (At, Dir) {
    let open = |d: Dir| {
        let q = fight.step(at, d).filter(|&q| !fight.shut(q));
        q.filter(|&q| fight.who(q).is_none_or(|v| fight.against(me, v)))
    };
    let back = way.turned(4);
    let mut ways = vec![way];
    if way.slant() {
        // (off the one of the two sides that is in its way)
        let (along, across) = (Dir(way.0 - 1), way.turned(1));
        let ways_on = |d: Dir| open(d).is_some();
        match (ways_on(along), ways_on(across)) {
            (true, false) => ways.push(mirrored(way, along)),
            (false, true) => ways.push(mirrored(way, across)),
            _ => {}
        }
    }
    ways.push(back);
    ways.extend(Dir::ALL);
    let on = ways.into_iter().find_map(|d| open(d).map(|q| (q, d)));
    on.unwrap_or((at, way))
}

/// The diagonal `way` after a bounce that leaves its part along `kept` as it is.
fn mirrored(way: Dir, kept: Dir) -> Dir {
    // (the two diagonals beside `kept`)
    if way == kept.turned(1) {
        kept.turned(-1)
    } else {
        kept.turned(1)
    }
}

/// Three of them, one straight on and one to either side. Each is a `ball` that stays, one more on every beat of the walk (its
/// squares: where it rolls off, and the first one it gets to).
fn multiball(fight: &mut Fight, me: usize, dir: Dir) {
    let from = fight.at(me);
    let mut balls = Vec::new();
    for (i, k) in [0, -1, 1].into_iter().enumerate() {
        let way = dir.turned(k);
        let first = next_square(fight, me, (from, way)).0;
        fight.later(i as f64 - 3.0, |fight| {
            let ball = Own::Ball { at: from as u8, way };
            let said = say("ball").at(from).at(first);
            balls.push(fight.comes_to_stay(me, ball, Span::Rounds(2), said));
        });
    }
    fight.later(0.5, |fight| {
        for it in balls {
            if let Some(own) = as_it_is(fight, it) {
                rolls_on(fight, it, own);
            }
        }
    });
}

/// What `it` is just now.
fn as_it_is(fight: &Fight, it: It) -> Option<Own> {
    fight.stays_of(it.by).find(|s| s.0 == it).and_then(|s| match s.1 {
        All::BassSax(own) => Some(own),
        _ => None,
    })
}

/// A ball is one square on. Tells of it as it gets there: it `rolls` from where to where.
fn rolls_on(fight: &mut Fight, it: It, own: Own) {
    let Own::Ball { at, way } = own else { return };
    let from = usize::from(at);
    let (to, way) = next_square(fight, it.by, (from, way));
    fight.becomes(it, Own::Ball { at: to as u8, way });
    fight.does(it, say("rolls").at(from).at(to));
    if let Some(foe) = fight.who(to).filter(|&v| fight.against(it.by, v)) {
        clonk(fight, it, foe);
    }
}

/// It has found somebody, and that was that. Tells of the `clonk`.
fn clonk(fight: &mut Fight, it: It, foe: usize) {
    let wait = fight.still_comes(foe).max(fight.still_hit(foe));
    fight.later(wait, |fight| {
        fight.does(it, say("clonk").at(fight.at(foe)).on(foe));
        fight.bites(it, foe, CLONK);
        fight.end(it);
    });
}

// ---- TILT

/// What the three crashes do to somebody alone.
const CRASHES: [f64; 3] = [0.5, 0.6, 0.7];
/// How long before every crash it comes down on the edge, how long its jump there takes, and how long the enemies roll, in
/// beats.
const STAMPS: f64 = 0.6;
const LEAPS: Way = Way::flies(0.4, 0.9).landing();
const ROLLS: f64 = 0.55;

/// First to one side, then to one of the two next to it, then back: four sides to begin with, and two ways round.
fn ways_round(fight: &Fight, me: usize) -> Vec<Aim> {
    if !anybody(fight, me) {
        return Vec::new();
    }
    let round = |d: Dir| [2, -2].map(|k| Aim::Bounce(d, d.turned(k)));
    STRAIGHT.into_iter().flat_map(round).collect()
}

/// The free square nearest to the middle of the edge that lies towards `dir`.
fn on_the_edge(fight: &Fight, me: usize, dir: Dir) -> At {
    let side = dir.turned(2);
    let n = fight.field.stage.n();
    let across = |q: At| f64::from(fight.field.along(q, side));
    let middle = (0..n).map(across).sum::<f64>() / n as f64;
    let free = (0..n).filter(|&q| fight.free(q) || q == fight.at(me));
    let good = |q: At| 10.0 * f64::from(fight.field.along(q, dir)) - (across(q) - middle).abs();
    best_of(free, good).unwrap_or(fight.at(me))
}

/// Where every enemy rolls to when the stage tips towards `dir`: as far as the way is free. Only those that move at all.
fn rolls_down(fight: &Fight, me: usize, dir: Dir) -> Vec<(usize, At)> {
    let mut on: Vec<Option<usize>> = (0..fight.field.stage.n()).map(|q| fight.who(q)).collect();
    let mut rolled = Vec::new();
    for v in fight.furthest_first(fight.foes(me).only(|v| !fight.of(v).dug), dir) {
        let from = fight.at(v);
        let mut to = from;
        while let Some(q) = fight.step(to, dir).filter(|&q| on[q].is_none() && !fight.shut_to(q, v)) {
            to = q;
        }
        if to != from {
            (on[from], on[to]) = (None, Some(v));
            rolled.push((v, to));
        }
    }
    rolled
}

/// It jumps from edge to edge, and the stage goes down under it every time. Tells how it `tips` when they crash (n is the
/// direction, its first square is where the Bass Sax stands on the edge, the others are where they end, and whom it is about),
/// and when it is `level` again.
fn tilt(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Bounce(first, second) = aim else { return };
    let less = if fight.foes(me).len() > 1 { 2.0 / 3.0 } else { 1.0 };
    for (i, dir) in [first, second, first.turned(4)].into_iter().enumerate() {
        let beat = i as f64 - 2.0;
        let edge = on_the_edge(fight, me, dir);
        fight.later(beat - STAMPS, |fight| fight.send(me, edge, LEAPS));
        let rolled = rolls_down(fight, me, dir);
        let whom: Heads = rolled.iter().map(|r| r.0).collect();
        fight.later(beat, |fight| {
            fight.tell(
                me,
                say("tips")
                    .at(fight.at(me))
                    .all(rolled.iter().map(|r| r.1))
                    .whom(whom)
                    .n(dir.0.into()),
            );
            let go = |&(v, q): &(usize, At)| {
                let squares = f64::from(fight.dist(fight.at(v), q));
                let turns = f64::from(dir.dc()) * squares * 0.38;
                (v, q, Way::slides(ROLLS).landing().turning(turns))
            };
            let all: Vec<(usize, At, Way)> = rolled.iter().map(go).collect();
            fight.send_all(&all);
            for (v, _) in rolled {
                fight.hit(me, v, CRASHES[i] * less);
            }
        });
    }
    fight.later(DROPS, |fight| fight.tell(me, say("level")));
}

/// How long after the last crash the stage drops back, in beats.
const DROPS: f64 = 0.75;

// ---- EXTRA BALL

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

/// How long the nearest enemy rolls down to the flippers, in beats, and how it flies up again.
const DRAINS: Way = Way::slides(1.1).landing();
const BATTED: Way = Way::flies(0.8, 1.2).turning(2.0);
/// How long after somebody's turn the flippers go off once more, how long the Bass Sax flies then, and what it does to the one
/// it crashes into.
const SMACK: f64 = 0.5;
const SHOOTS: Way = Way::flies(0.45, 0.5).turning(1.0);
const LANDS_ON: f64 = 0.5;
/// The health it comes back with.
const TENTH: u16 = 100;

/// The square at the front edge where the flippers bat somebody: in the middle of the edge, so that there is room for both of
/// them, and on a wide stage as near to that enemy as it gets.
fn between_them(fight: &Fight, foe: usize) -> At {
    let from = fight.field.sq(fight.at(foe));
    let wide = fight.field.stage.map.w() as i8;
    let good = |q: At| {
        let s = fight.field.sq(q);
        let tight = (2 - s.c.min(wide - 1 - s.c)).max(0);
        20.0 * f64::from(s.r) - 3.0 * f64::from(tight) - f64::from((s.c - from.c).abs())
    };
    let there = (0..fight.field.stage.n()).filter(|&q| fight.free(q) || q == fight.at(foe));
    best_of(there, good).unwrap_or(fight.at(foe))
}

/// The nearest enemy rolls down to them, and they bat it up the stage as far as there is room. The `flippers` stay: the square
/// between them. Tells of what they `bat`: from which square, from there and to where, and whom.
fn extra_ball(fight: &mut Fight, me: usize) {
    let Some(foe) = fight.nearest(me) else { return };
    let (from, at) = (fight.at(foe), between_them(fight, foe));
    fight.end_all(|by, own| by == me && matches!(own, All::BassSax(Own::Flippers { .. })));
    let own = Own::Flippers {
        at: at as u8,
        drained: false,
    };
    fight.later(-2.75, |fight| {
        fight.comes_to_stay(me, own, Span::Open, say("flippers").at(at));
    });
    fight.later(-0.02, |fight| fight.send(foe, at, DRAINS));
    let up = fight.field.stage.ray(at, Dir(6)).iter().map(|r| r.0);
    let up = up.filter(|&q| fight.free(q)).last();
    fight.tell(me, say("bat").at(from).at(at).all(up).on(foe));
    fight.hit(me, foe, 0.8);
    if let Some(up) = up {
        fight.send(foe, up, BATTED);
    }
}

/// The Bass Sax is down there, and they go off once more: it flies at the enemy nearest to them, and that was their extra ball.
/// Tells what they `shoot`: from between them to where, and at whom.
fn shoots_it_back(fight: &mut Fight, it: It, at: At) {
    let me = it.by;
    let foe = fight.near_to(me, at, FAR).first();
    let lands = foe.and_then(|v| fight.beside(fight.at(v), at)).unwrap_or(at);
    fight.later(fight.still_hit(me) + SMACK, |fight| {
        fight.does(it, say("shoot").at(at).at(lands).whom(foe.into_iter().collect()));
        fight.back(me, lands, SHOOTS);
        let more = TENTH.saturating_sub(fight.hp(me));
        fight.heal(me, f64::from(more) / fight.field.average, me);
        fight.later(SHOOTS.beats, |fight| {
            if let Some(foe) = foe {
                fight.bites(it, foe, LANDS_ON);
            }
            fight.end(it);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::{Event, What};
    use crate::tape::CARD;

    /// The squares of its bumpers.
    fn bumpers(fight: &Fight) -> Vec<(i8, i8)> {
        let at = fight.stays_of(0).find_map(|(_, own)| match own {
            All::BassSax(Own::Bumpers { at }) => Some(at),
            _ => None,
        });
        let at = at.into_iter().flatten();
        at.map(|q| (fight.field.sq(q).c, fight.field.sq(q).r)).collect()
    }

    #[test]
    fn it_rattles_between_two_bumpers_and_shoots_out() {
        let mut fight = on_stage(&[("BASS SAX", (3, 6)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        assert_eq!(losses(&fight, 1).len(), 4, "ding, ding, ding, ding");
        assert_eq!(bumpers(&fight), [(2, 3), (4, 3)]);
        assert_eq!(sq(&fight, 1), (3, 1), "out on a free side, away from the Bass Sax");
    }

    #[test]
    fn the_bumpers_wait_for_whoever_comes_against_them() {
        let who = [
            ("BASS SAX", (3, 6)),
            ("HARP", (0, 3)),
            ("TUBA", (3, 3)),
            ("FLUTE", (6, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        walks(&mut fight, 3, &[(5, 3), (5, 4)]);
        assert_eq!(losses(&fight, 3).len(), 1);
        assert_eq!(sq(&fight, 3), (6, 3), "kicked back, and its walk is over");
        walks(&mut fight, 1, &[(1, 3)]);
        assert!(losses(&fight, 1).is_empty(), "its own side leans on them");
        // The next pair pops up, and the old one is gone.
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(3))));
        assert_eq!(bumpers(&fight).len(), 2);
        assert!(!bumpers(&fight).contains(&(2, 3)));
    }

    #[test]
    fn nobody_is_bumped_into_its_own_turn() {
        let mut fight = on_stage(&[("BASS SAX", (3, 6)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        walks(&mut fight, 0, &[]);
        // The last thing that happens on this turn pushes it back between them.
        let between = q(&fight, 3, 3);
        fight.later(1.0, |fight| fight.put(1, between, How::Push));
        let is_bump = |e: &&Event| matches!(&e.what, What::Does { name, .. } if name == "bump");
        let bump = log(&fight).iter().find(is_bump).expect("a bump");
        assert_eq!(bump.beat - CARD - fight.now.hit, 1.0, "it could walk from there on");
        assert_eq!(losses(&fight, 1).len(), 5);
        assert!(
            bumper_at(&fight, pads(&fight), fight.at(1)).is_none(),
            "clear of both of them"
        );
    }

    #[test]
    fn bumpers_wall_nobody_in() {
        let mut fight = on_stage(&[("BASS SAX", (0, 3)), ("TUBA", (0, 0))]);
        play(&mut fight, 0, Slot::Ability);
        assert_eq!(bumpers(&fight).len(), 2);
        assert_ne!(sq(&fight, 1), (0, 0), "there is still a way out of the corner");
    }

    #[test]
    fn three_balls_roll_on_in_everybodys_turn() {
        let mut fight = on_stage(&[("BASS SAX", (0, 0)), ("TUBA", (6, 6))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Way(Dir(1)));
        let balls = |fight: &Fight| -> Vec<(i8, i8)> {
            let at = fight.stays_of(0).filter_map(|(_, own)| match own {
                All::BassSax(Own::Ball { at, .. }) => Some(fight.field.sq(at.into())),
                _ => None,
            });
            at.map(|s| (s.c, s.r)).collect()
        };
        assert_eq!(balls(&fight), [(1, 1), (1, 0), (0, 1)]);
        walks(&mut fight, 1, &[(6, 5)]);
        assert_eq!(balls(&fight), [(3, 3), (3, 0), (0, 3)]);
        walks(&mut fight, 0, &[]);
        assert_eq!(balls(&fight), [(5, 5), (5, 0), (0, 5)]);
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 0);
        assert_eq!(
            balls(&fight),
            [(5, 5), (5, 0), (0, 5)],
            "all of them turned round at the edge"
        );
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty(), "two rounds are over");
    }

    #[test]
    fn a_ball_that_has_found_somebody_is_gone() {
        let mut fight = on_stage(&[("BASS SAX", (0, 3)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Way(Dir(0)));
        walks(&mut fight, 1, &[]);
        assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (1, 2));
        // It walks into the next one by itself.
        let ball = fight.stays_of(0).next().and_then(|s| as_it_is(&fight, s.0));
        let Some(Own::Ball { at, .. }) = ball else {
            panic!("two are left")
        };
        let s = fight.field.sq(at.into());
        assert_eq!((s.c, s.r), (3, 0));
    }

    #[test]
    fn the_stage_tips_three_ways_round() {
        let mut fight = on_stage(&[("BASS SAX", (3, 3)), ("TUBA", (1, 1))]);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Bounce(Dir(0), Dir(2)));
        let lost: Vec<u16> = losses(&fight, 1).into_iter().map(|l| l.1).collect();
        assert_eq!(lost.len(), 3);
        assert_eq!(sq(&fight, 1), (0, 6), "right, down and left");
        assert_eq!(sq(&fight, 0), (0, 3), "on the edge that went down last");
    }

    #[test]
    fn they_roll_against_each_other_and_only_who_rolls_is_hurt() {
        let who = [
            ("BASS SAX", (3, 3)),
            ("HARP", (3, 5)),
            ("TUBA", (4, 0)),
            ("FLUTE", (6, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Bounce(Dir(0), Dir(2)));
        assert_eq!(sq(&fight, 1), (3, 5), "its own side holds on");
        // (the Flute stood at the right edge already)
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (3, 2));
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((0, 6), (1, 6)));
    }

    #[test]
    fn the_flippers_bat_one_up_the_stage() {
        let mut fight = on_stage(&[("BASS SAX", (3, 3)), ("TUBA", (0, 4))]);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(losses(&fight, 1).len(), 1);
        assert_eq!(sq(&fight, 1), (2, 0), "from the front edge to the back");
        assert_eq!(fight.stays.len(), 1);
    }

    #[test]
    fn they_shoot_it_back_in_when_it_is_knocked_out() {
        let mut fight = on_stage(&[("BASS SAX", (3, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Low);
        fight.of_mut(0).hp = 5;
        fight.of_mut(1).at = q(&fight, 4, 3) as u8;
        let before = losses(&fight, 1).len();
        fight.now.sn += 1;
        fight.now.hit += 4.0;
        fight.set_time(fight.now.hit);
        fight.now.hitting = true;
        fight.hit(1, 0, 1.0);
        fight.hit(1, 0, 1.0);
        fight.now.hitting = false;
        assert!(fight.alive(0) && fight.of(0).away, "out of everybody's reach");
        fight.end_turn(1);
        assert!(!fight.of(0).away && fight.stays.is_empty());
        assert_eq!(fight.hp(0), 100);
        assert_eq!(fight.apart(0, 1), 1);
        assert_eq!(losses(&fight, 1).len(), before + 1, "right into an enemy");
    }
}
