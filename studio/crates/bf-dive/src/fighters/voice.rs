//! Mic, the diva: a spoilt star: it winds you up in its cable, sings you out of your glass, and at the end it drops the mic.

use bf_core::dmath;

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "VOICE",
    size: Size::Light,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Mic swing",
            "Swings its mic on the cable at an enemy up to 3 squares away. The cable winds round it, tighter and tighter, and the mic comes last: bonk. One yank, and the enemy spins off like a top, one square to the side.",
        ),
        Move::new(
            "SING ALONG",
            "The golden karaoke ball hops onto an enemy up to 5 squares away. For one round it goes on hopping, each time onto whoever's turn it is. Enemies get it on the head, its own side bounces one square further.",
        ),
        Move::new(
            "HIGH NOTE",
            "Sings at an enemy up to 4 squares away until its glass ball bursts. Three pieces land beside it. Until it has walked over all three, it stands there bare, and every hit on it counts half more.",
        ),
        Move::new(
            "MIC DROP",
            "A giant mic falls head first onto any enemy, and for one beat the music stops. Then it tips over and rolls round in a circle, over every enemy within 2 squares, and at the end over the first one again.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Own(whom_and_where, mic_swing),
    Act::Foe(|fight, me| fight.near(me, 5), sing_along),
    Act::Foe(|fight, me| fight.near(me, 4), high_note),
    Act::Foe(|fight, me| fight.near(me, FAR), mic_drop),
]);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The golden ball of SING ALONG.
    Ball {
        /// How many enemies it has hopped onto after the first one.
        hops: u8,
    },
    /// The pieces of somebody's glass, after HIGH NOTE.
    Pieces {
        /// Whose.
        on: u8,
        /// Where those lie that it hasn't collected.
        left: Squares,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Pieces { on, .. } => Some(on.into()),
            Own::Ball { .. } => None,
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Ball { hops } = *self {
            hops_on(fight, it, who, hops);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        // (its last turn is that of the Mic itself)
        if matches!(self, Own::Ball { .. }) && who == it.by && fight.now.sn > it.born {
            fight.end(it);
        }
    }

    fn limits(&self, fight: &Fight, it: It, who: usize, limits: &mut Limits) {
        // (somebody who is stuck doesn't bounce, either)
        if matches!(self, Own::Ball { .. }) && !fight.against(it.by, who) && limits.steps > 0 {
            limits.steps += 1;
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        let Own::Pieces { on, mut left } = *self else { return };
        if who == usize::from(on) && left.has(to) {
            left.remove(to);
            fight.becomes(it, Own::Pieces { on, left });
            fight.does(it, say("clink").on(who).at(to).n(left.many() as f64));
            if left.none() {
                fight.end(it);
            }
        }
    }

    fn blow(&self, _: &mut Fight, _: It, blow: &mut Blow) {
        if self.on() == Some(blow.foe) {
            blow.d *= 1.5;
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Pieces { on, left } = *self else { return None };
        let new: Squares = left.map(to).collect();
        (new != left).then(|| Own::Pieces { on, left: new }.into())
    }

    fn floor(&self, fight: &Fight, _: It, who: usize, floor: &mut Floor) {
        if let Own::Pieces { on, left } = *self
            && who == usize::from(on)
        {
            for q in left {
                floor.cost[q] -= 0.1 * fight.field.average;
            }
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            // (until the Mic's next turn is over every other side has one turn for each of its own)
            Own::Ball { hops } => {
                let sides: Vec<u8> = fight.foes(it.by).into_iter().map(|v| fight.field.side[v]).collect();
                let others = (0..=u8::MAX).filter(|s| sides.contains(s)).count();
                let all = others * fight.mates(it.by).len();
                (usize::from(hops)..all).map(hurts).sum()
            }
            Own::Pieces { left, .. } => 0.15 + 0.15 * left.many() as f64,
        }
    }
}

// ---- Mic swing

/// Everybody within 3 squares, and for each the free square on its one side and on its other one, or what is nearest to that.
/// Its own one where there is no room.
fn whom_and_where(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 3) {
        let (at, on) = (fight.at(foe), fight.toward(me, foe));
        let side = |k: i8| {
            let ways = [2 * k, 3 * k, k].into_iter();
            ways.filter_map(|by| fight.step(at, on.turned(by)))
                .find(|&q| fight.free(q))
        };
        let sides = [side(1), side(-1)];
        aims.extend(sides.into_iter().flatten().map(|q| Aim::At(foe, q)));
        if sides == [None, None] {
            aims.push(Aim::At(foe, at));
        }
    }
    aims
}

/// When it yanks the cable, in beats after the big one, and how long the other one spins until it stands on its square.
const YANK: f64 = 0.5;
const SPINS: f64 = 0.5;

/// Tells of the `swing` (from where, to where, whom) and of the `yank` (from where, to where; n: how long it spins on its way).
fn mic_swing(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, q) = aim else { return };
    let (from, on) = (fight.at(me), fight.at(foe));
    fight.later(-3.0, |fight| fight.tell(me, say("swing").at(from).at(on).on(foe)));
    fight.hit(me, foe, 1.0);
    if !fight.alive(foe) {
        return;
    }
    fight.later(YANK, |fight| {
        fight.tell(me, say("yank").at(on).at(q).on(foe).n(SPINS));
        fight.send(foe, q, Way::slides(SPINS));
    });
}

// ---- SING ALONG

/// How hard the ball lands on the enemy it hops onto as number `hop`, the first one after the big beat being 0.
fn hurts(hop: usize) -> f64 {
    if hop == 0 { 0.5 } else { 0.25 }
}

/// The `ball` comes on beat 3, hops along on the wall, and lands on that one on the big beat: `lands`.
fn sing_along(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::Voice(Own::Ball { .. })));
    let mut it = None;
    fight.later(-3.0, |fight| {
        let ball = say("ball").on(foe);
        it = Some(fight.comes_to_stay(me, Own::Ball { hops: 0 }, Span::Open, ball));
    });
    if let Some(it) = it {
        fight.does(it, say("lands").on(foe).at(fight.at(foe)).n(1.0));
    }
    fight.hit(me, foe, 1.0);
}

/// The turn of `who` starts and the ball `lands` on its head: that hurts an enemy (n: how much), and a friend (n is 0) gets
/// one square further.
fn hops_on(fight: &mut Fight, it: It, who: usize, hops: u8) {
    // (a missed turn is over before it could get there)
    if fight.of(who).freeze || fight.of(who).away || !fight.alive(who) {
        return;
    }
    let lands = say("lands").on(who).at(fight.at(who));
    if !fight.against(it.by, who) {
        fight.does(it, lands);
        return;
    }
    let share = hurts(hops.into());
    fight.becomes(it, Own::Ball { hops: hops + 1 });
    fight.does(it, lands.n(share));
    fight.bites(it, who, share);
}

// ---- HIGH NOTE

/// Three free squares, the first one beside `foe`, each beside the one before and one further away from it: one walk of three
/// collects them all, rather one away from `me`. Where that can't be, three that touch each other, or as many as there are.
fn where_they_land(fight: &Fight, me: usize, foe: usize) -> Row {
    let (from, at) = (fight.at(me), fight.at(foe));
    let next = |way: Row, on: bool| -> Vec<At> {
        let far = way.len() as u8 + 1;
        let there = Dir::ALL
            .into_iter()
            .filter_map(|dir| fight.step(way.last().unwrap_or(at), dir));
        let mut there: Vec<At> = there
            .filter(|&t| fight.free(t) && !way.has(t) && (!on || fight.dist(at, t) == far))
            .collect();
        there.sort_by(|&a, &b| fight.straight(from, b).total_cmp(&fight.straight(from, a)));
        there
    };
    let and = |mut way: Row, q: At| {
        way.push(q);
        way
    };
    let mut most = Row::new();
    for on in [true, false] {
        for one in next(Row::new(), on).into_iter().map(|q| and(Row::new(), q)) {
            for two in next(one, on).into_iter().map(|q| and(one, q)) {
                if let Some(&q) = next(two, on).first() {
                    return and(two, q);
                }
                most = if most.len() < 2 { two } else { most };
            }
            most = if most.is_empty() { one } else { most };
        }
    }
    // (the others where there is room at all)
    while most.len() < 3 {
        let spots = fight.spots(at, FAR).filter(|&q| !most.has(q));
        let Some(q) = best_of(spots, |q| -fight.straight(at, q)) else {
            break;
        };
        most.push(q);
    }
    most
}

/// Tells of the `note` (from where, to where, whom). The `pieces` burst off it on the big beat: from its square, and where they
/// land.
fn high_note(fight: &mut Fight, me: usize, foe: usize) {
    let (from, at) = (fight.at(me), fight.at(foe));
    fight.later(-3.0, |fight| fight.tell(me, say("note").at(from).at(at).on(foe)));
    let old = |by, own: &All| matches!(own, All::Voice(Own::Pieces { on, .. }) if by == me || usize::from(*on) == foe);
    fight.end_all(old);
    fight.hit(me, foe, 1.4);
    if !fight.alive(foe) {
        return;
    }
    let lie = where_they_land(fight, me, foe);
    let left: Squares = lie.into_iter().collect();
    let own = Own::Pieces { on: foe as u8, left };
    fight.comes_to_stay(me, own, Span::Rounds(2), say("pieces").on(foe).at(at).all(lie));
}

// ---- MIC DROP

/// How hard it rolls over each of one, two, three, four and more enemies.
const ROLLS: [f64; 4] = [1.0, 0.65, 0.5, 0.4];
/// When it lies there and starts to roll, and when it has rolled all the way round, in beats after the big one: into the next
/// turn, which waits for it.
const STARTS: f64 = 0.45;
const ROUND: f64 = 1.5;

/// The square its handle points to when it falls over, about which it rolls: two or three squares from `foe`, so that all of
/// `others` are in the way of it, on the wide side of the stage.
fn pivot(fight: &Fight, foe: usize, others: Heads) -> At {
    let (at, stage) = (fight.at(foe), &fight.field.stage);
    let (wide, deep) = (f64::from(stage.map.w()), f64::from(stage.map.h()));
    let bad = |q: At| {
        let far = |v: usize| {
            (fight.straight(q, fight.at(v)) - 2.9).max(0.0) + (1.0 - fight.straight(q, fight.at(v))).max(0.0)
        };
        let s = fight.field.sq(q);
        let off = |a: i8, n: f64| (f64::from(a) - 0.5 * (n - 1.0)).abs();
        let out = dmath::hypot(off(s.c, wide), off(s.r, deep));
        10.0 * others.into_iter().map(far).sum::<f64>() + 4.0 * (fight.straight(q, at) - 2.3).abs() + out
    };
    best_of(0..stage.n(), |q| -bad(q)).unwrap_or(at)
}

/// How far it has to turn from one square to another one about `hub`, clockwise, as a part of the whole round.
fn turns(fight: &Fight, hub: At, from: At, to: At) -> f64 {
    let way = |q: At| {
        let (a, b) = (fight.field.sq(hub), fight.field.sq(q));
        dmath::atan2(f64::from(b.r - a.r), f64::from(b.c - a.c))
    };
    (way(to) - way(from)).rem_euclid(dmath::TAU) / dmath::TAU
}

/// Tells of the `mic` (from where, onto which square, whom; then the square about which it rolls) and of everybody it `rolls`
/// over, one after the other in the way it goes round, the first one again at the end. For one beat before the big one the band
/// is silent.
fn mic_drop(fight: &mut Fight, me: usize, foe: usize) {
    let (from, at) = (fight.at(me), fight.at(foe));
    let beside = fight.near_to(me, at, 2).only(|v| v != foe);
    let hub = pivot(fight, foe, beside);
    let share = ROLLS[beside.len().min(ROLLS.len() - 1)];
    fight.later(-3.0, |fight| fight.tell(me, say("mic").on(foe).at(from).at(at).at(hub)));
    fight.hit(me, foe, 1.5);
    let far = |fight: &Fight, v: usize| turns(fight, hub, at, fight.at(v));
    for v in beside.sorted_by(|v| (1000.0 * far(fight, v)) as i32) {
        // (slow at first, and then faster and faster)
        let beat = STARTS + (ROUND - STARTS) * dmath::pow(far(fight, v), 1.0 / 1.5);
        fight.later(beat, |fight| rolls(fight, me, v, share));
    }
    fight.later(ROUND, |fight| rolls(fight, me, foe, share));
    fight.holds(ROUND + 0.25);
}

fn rolls(fight: &mut Fight, me: usize, v: usize, share: f64) {
    if fight.alive(v) {
        fight.tell(me, say("rolls").on(v).at(fight.at(v)));
        fight.hit(me, v, share);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_spins_you_off_to_one_side() {
        let who = [("VOICE", (0, 3)), ("FLUTE", (0, 0)), ("TUBA", (3, 3)), ("HARP", (3, 2))];
        let mut fight = on_stage(&who);
        let aims = fight.act(0, Slot::Ability).aims(&fight, 0);
        assert!(aims.contains(&Aim::At(2, q(&fight, 3, 4))), "{aims:?}");
        let aim = Aim::At(2, q(&fight, 3, 4));
        play_at(&mut fight, 0, Slot::Ability, aim);
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((3, 4), 1));
    }

    #[test]
    fn without_room_it_spins_on_the_spot() {
        let who = [("VOICE", (1, 1)), ("FLUTE", (0, 1)), ("TUBA", (0, 0)), ("HARP", (1, 0))];
        let mut fight = on_stage(&who);
        let aim = Aim::At(2, q(&fight, 0, 0));
        play_at(&mut fight, 0, Slot::Ability, aim);
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((0, 0), 1));
    }

    #[test]
    fn the_ball_lands_on_whoever_has_its_turn() {
        let who = [("VOICE", (0, 0)), ("FLUTE", (0, 6)), ("TUBA", (4, 0)), ("HARP", (6, 6))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!(fight.most_steps(1), fight.field.kit[1].walk + 1);
        walks(&mut fight, 2, &[]);
        walks(&mut fight, 1, &[(1, 6), (2, 6), (3, 6), (4, 6)]);
        walks(&mut fight, 3, &[]);
        let (on, further) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((on.len(), further.len(), losses(&fight, 1).len()), (2, 1, 0));
        assert!(on[0].1 > on[1].1 && on[1].1 > further[0].1);
        // It comes home with the Mic's own turn.
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty());
        assert_eq!(fight.most_steps(1), fight.field.kit[1].walk);
    }

    #[test]
    fn who_misses_its_turn_gets_no_ball_on_its_head() {
        let mut fight = on_stage(&[("VOICE", (0, 0)), ("TUBA", (4, 0))]);
        play(&mut fight, 0, Slot::Lv2);
        fight.of_mut(1).freeze = true;
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 1);
    }

    #[test]
    fn a_brain_can_collect_all_of_it_in_one_walk() {
        let mut fight = on_stage(&[("VOICE", (0, 3)), ("TUBA", (2, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        let last = where_they_land_now(&fight);
        let way = fight.walks(1, 3, Walk::USUAL).path(last);
        assert_eq!(way.len(), 3);
        for q in way {
            let s = fight.field.sq(q);
            walks(&mut fight, 1, &[(s.c, s.r)]);
        }
        assert!(fight.stays.is_empty());
    }

    /// The piece that lies furthest from the second fighter.
    fn where_they_land_now(fight: &Fight) -> At {
        let Some((_, All::Voice(Own::Pieces { left, .. }))) = fight.stays_of(0).next() else {
            panic!("no pieces")
        };
        best_of(left, |q| f64::from(fight.far(q, 1))).unwrap()
    }

    #[test]
    fn it_has_to_collect_its_glass() {
        let mut fight = on_stage(&[("VOICE", (0, 3)), ("TUBA", (3, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        let lie = where_they_land(&fight, 0, 1);
        let all: Vec<(i8, i8)> = lie.into_iter().map(|q| fight.field.sq(q)).map(|s| (s.c, s.r)).collect();
        // Bare, every hit on it counts half more.
        fight.now.hitting = true;
        let bare = fight.hit_for(0, 1, 40.0);
        assert_eq!(bare, 60);
        walks(&mut fight, 1, &all[..2]);
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 0, &[]);
        walks(&mut fight, 1, &all[2..]);
        assert!(fight.stays.is_empty(), "one walk of three would have done");
        fight.now.hitting = true;
        assert_eq!(fight.hit_for(0, 1, 40.0), 40);
    }

    #[test]
    fn even_in_a_corner_one_walk_collects_all_of_them() {
        let mut fight = on_stage(&[("VOICE", (1, 1)), ("TUBA", (0, 0))]);
        play(&mut fight, 0, Slot::Lv3);
        let Some((_, All::Voice(Own::Pieces { left, .. }))) = fight.stays_of(0).next() else {
            panic!("no pieces")
        };
        assert_eq!(left.many(), 3);
        for _ in 0..4 {
            walks(&mut fight, 1, &[]);
            walks(&mut fight, 0, &[]);
        }
        assert!(fight.stays.is_empty(), "they fly home by themselves");
    }

    #[test]
    fn it_rolls_round_over_everybody_near_and_over_the_first_one_again() {
        let who = [("VOICE", (0, 6)), ("FLUTE", (2, 2)), ("TUBA", (3, 3)), ("HARP", (4, 4))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        let (first, other) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((first.len(), other.len(), losses(&fight, 1).len()), (2, 1, 0));
        assert!(first[0].1 > 2 * first[1].1);
        // One alone gets all of it.
        let mut fight = on_stage(&[("VOICE", (0, 6)), ("TUBA", (6, 0))]);
        play(&mut fight, 0, Slot::Low);
        let all: u16 = losses(&fight, 1).iter().map(|l| l.1).sum();
        assert!(f64::from(all) > 2.2 * fight.field.average * fight.field.strength[0]);
    }
}
