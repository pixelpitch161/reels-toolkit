//! Piccolo, the sharpshooter: The smallest one on the stage never misses, and it likes to play with its targets first.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "PICCOLO",
    size: Size::Light,
    reach: 6,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Crack shot",
            "Never aims at the enemy, always at the disco ball hanging above it, up to 6 squares away, whoever stands in between. It drops on the enemy’s head and bursts, and the splinters hit everyone of its side beside it.",
        ),
        Move::new(
            "FAIR GAME",
            "Turns any enemy’s row into a shooting gallery and shoots that enemy flat. For two rounds the row moves one square sideways every turn; an enemy who reaches the end tips over and comes in again at the other.",
        ),
        Move::new(
            "OVER THE BAND",
            "From the top of the LED wall, where nobody can reach it, it puts a target ring on any enemy: one shot now, one when that enemy has walked again. On its next turn it jumps down anywhere.",
        ),
        Move::new(
            "GLASS SHATTER",
            "The whole floor turns to glass, and cracks shoot up under every enemy. Until the Piccolo’s next turn, each square an enemy steps off breaks behind it and cuts it, and nobody can stand on a broken one.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(within_six, crack_shot),
        Act::Foe(on_a_row, fair_game),
        Act::Foe(anybody, over_the_band),
        Act::All(always, glass_shatter),
    ])
    .walk(Slot::Lv3, Walk::STILL),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The shooting gallery of FAIR GAME.
    Belt {
        /// The squares of its row.
        row: Squares,
        /// Whether it moves to the right.
        right: bool,
    },
    /// Itself on top of the LED wall, over the band.
    Perch {
        /// On whom its target ring still is.
        ring: Option<u8>,
        /// Whether it has jumped down.
        down: bool,
    },
    /// The floor of glass, with its holes.
    Glass { holes: Squares },
}

impl Lasts for Own {
    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Glass { holes } => holes,
            _ => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        // (the belt belongs to the place, not to the boards that lie there)
        let Own::Glass { holes } = *self else { return None };
        let new: Squares = holes.map(to).collect();
        (new != holes).then_some(Own::Glass { holes: new }.into())
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if who != it.by {
            return;
        }
        match *self {
            Own::Perch { ring, down: false } => {
                // (it had no walk in between)
                if let Some(foe) = ring {
                    shoots_again(fight, it, foe.into());
                }
                let q = best_place(fight, who);
                fight.becomes(it, Own::Perch { ring: None, down: true });
                fight.does(it, say("jumps").at(q));
                fight.back(who, q, DOWN);
            }
            Own::Glass { .. } => fight.end(it),
            _ => {}
        }
    }

    fn takes(&self, _: &Fight, it: It, who: usize) -> Takes {
        match *self {
            // (the jump is its walk)
            Own::Perch { down: true, .. } if who == it.by => Takes::Walk,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, _: usize) {
        fight.end(it);
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(self, Own::Perch { down: true, .. }) && who == it.by {
            fight.end(it);
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        match *self {
            Own::Belt { row, right } if beat == 4 && it.born != fight.now.sn => {
                fight.later(CLACKS, |fight| moves_on(fight, it, row, right));
            }
            Own::Perch { ring: Some(foe), .. } if beat == 3 && usize::from(foe) == who => shoots_again(fight, it, who),
            _ => {}
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, _: At, how: How) {
        if let Own::Glass { mut holes } = *self
            && how == How::Step
            && fight.against(it.by, who)
            && fight.who(from).is_none()
        {
            holes.add(from);
            fight.becomes(it, Own::Glass { holes });
            fight.does(it, say("breaks").at(from).on(who));
            fight.bites(it, who, 0.4);
        }
    }

    fn out(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Perch { ring: Some(foe), down } = *self
            && usize::from(foe) == who
        {
            fight.becomes(it, Own::Perch { ring: None, down });
        }
    }

    fn ends(&self, fight: &mut Fight, it: It) {
        if matches!(self, Own::Perch { .. }) {
            let q = fight.at(it.by);
            fight.back(it.by, q, DOWN);
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        if matches!(self, Own::Glass { .. }) && fight.against(it.by, who) {
            floor.step += 0.4 * fight.field.average * fight.field.strength[it.by];
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Belt { row, right } => {
                let order = in_order(fight, row, right);
                let left = |v: usize| order.iter().rev().position(|&q| q == fight.at(v));
                let foes = fight.foes(it.by).into_iter().filter_map(left);
                foes.map(|n| (0.4 - 0.06 * n as f64).max(0.05)).sum()
            }
            Own::Perch { ring, down } => {
                let safe = if down { 0.0 } else { 0.4 };
                safe + if ring.is_some() { 0.6 } else { 0.0 }
            }
            Own::Glass { .. } => 0.3 * fight.foes(it.by).len() as f64,
        }
    }
}

// ---- Crack shot

fn within_six(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 6)
}

/// How long its splinters fly to the next one, in beats.
const FLIES: f64 = 0.2;

/// Tells on whose head the disco `ball` drops, and whom its splinters hit.
fn crack_shot(fight: &mut Fight, me: usize, foe: usize) {
    let q = fight.at(foe);
    let beside = fight.near_to(me, q, 1).only(|v| v != foe && !fight.against(foe, v));
    let all = [foe].into_iter().chain(beside).collect();
    fight.tell(me, say("ball").at(q).whom(all));
    fight.hit(me, foe, 1.0);
    fight.later(FLIES, |fight| {
        for v in beside {
            fight.hit(me, v, 0.3);
        }
    });
}

// ---- FAIR GAME

/// How long after the big beat the belt moves on, in beats.
const CLACKS: f64 = 0.5;
/// How it does that.
const JERK: Way = Way::flies(0.35, 0.01);

/// The squares of the row that `q` is in.
fn row_of(fight: &Fight, q: At) -> Squares {
    let r = fight.field.sq(q).r;
    (0..fight.field.stage.n())
        .filter(|&t| fight.field.sq(t).r == r)
        .collect()
}

/// Those of them that move, the last one at the end: not where a wall or a hole is.
fn in_order(fight: &Fight, row: Squares, right: bool) -> Vec<At> {
    let goes = |&q: &At| fight.free(q) || fight.who(q).is_some() && !fight.shut(q);
    let mut order: Vec<At> = row.filter(goes).collect();
    order.sort_by_key(|&q| fight.field.sq(q).c);
    if !right {
        order.reverse();
    }
    order
}

fn on_a_row(fight: &Fight, me: usize) -> Heads {
    let row = |v| in_order(fight, row_of(fight, fight.at(v)), true);
    fight.foes(me).only(|v| row(v).len() > 1)
}

/// The belt goes to the end that the one it shoots at is nearer to. Tells of the `gallery` as it is put up (its squares in the
/// order they move), of the `shot`, and of the `belt`, which has the same squares.
fn fair_game(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::Piccolo(Own::Belt { .. })));
    let at = fight.at(foe);
    let row = row_of(fight, at);
    let order = in_order(fight, row, true);
    let place = order.iter().position(|&q| q == at).unwrap_or(0);
    let right = 2 * place + 1 >= order.len();
    let order = in_order(fight, row, right);
    fight.later(-3.0, |fight| fight.tell(me, say("gallery").all(order.iter().copied())));
    fight.tell(me, say("shot").at(at).on(foe));
    fight.hit(me, foe, 1.0);
    fight.comes_to_stay(
        me,
        Own::Belt { row, right },
        Span::Rounds(2),
        say("belt").all(order).on(foe),
    );
}

/// It moves one square on. Tells that it `moves` (its squares in the order they move, and who tips over at its end: n is 1 when
/// that hurts).
fn moves_on(fight: &mut Fight, it: It, row: Squares, right: bool) {
    let order = in_order(fight, row, right);
    let (Some(&first), Some(&last)) = (order.first(), order.last()) else {
        return;
    };
    let mut moved: Vec<(At, At)> = order.windows(2).map(|w| (w[0], w[1])).collect();
    moved.push((last, first));
    // (a fence stops it)
    let stuck = |&(a, b): &(At, At)| fight.who(a).is_some() && fight.parted(a, b);
    if order.len() < 2 || moved.iter().any(stuck) {
        return;
    }
    let tips = fight.there().only(|v| fight.at(v) == last);
    let hurt = tips.only(|v| fight.against(it.by, v));
    let n = f64::from(u8::from(!hurt.is_empty()));
    fight.does(it, say("moves").all(order).whom(tips).n(n));
    fight.carry(&moved, JERK);
    for v in hurt {
        fight.bites(it, v, 0.4);
    }
}

// ---- OVER THE BAND

/// How it jumps down again. (A little lift, or it would leave a skid on the boards; the drawing takes it down from the wall.)
const DOWN: Way = Way::flies(1.0, 0.02);

fn anybody(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

/// It is out of everybody's reach up there. Tells of the `shot`, and of its `perch` (from where it jumped, where it shoots,
/// and who has the ring on it).
fn over_the_band(fight: &mut Fight, me: usize, foe: usize) {
    let (from, at) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("shot").at(at).on(foe));
    fight.leave(me);
    fight.hit(me, foe, 0.8);
    let ring = fight.alive(foe).then_some(foe as u8);
    let own = Own::Perch { ring, down: false };
    fight.comes_to_stay(me, own, Span::Open, say("perch").at(from).at(at).on(foe));
}

/// The second shot, and the ring is gone. Tells of it: `again`.
fn shoots_again(fight: &mut Fight, it: It, foe: usize) {
    fight.becomes(
        it,
        Own::Perch {
            ring: None,
            down: false,
        },
    );
    if fight.of(foe).away {
        return;
    }
    fight.does(it, say("again").at(fight.at(foe)).on(foe));
    fight.bites(it, foe, 0.6);
}

/// Where it jumps down: where nothing hurts it, as far from the next enemy as it can still shoot.
fn best_place(fight: &Fight, me: usize) -> At {
    let floor = fight.floor(me);
    let free = (0..fight.field.stage.n()).filter(|&q| fight.free(q));
    let far = |q: At| {
        let from = fight.foes(me).into_iter().map(|v| fight.far(q, v)).min().unwrap_or(0);
        // (6 squares is as far as its ability goes)
        let good = if from > 6 { 6.5 - f64::from(from) } else { from.into() };
        good - floor.cost[q] - 0.01 * fight.straight(q, fight.at(me))
    };
    best_of(free, far).unwrap_or(fight.at(me))
}

// ---- GLASS SHATTER

/// The cracks run to everybody at once, the harder the fewer they are. Tells of the `cracks` (from where, and to whom), and of
/// the `glass` (from where, and to which squares they run).
fn glass_shatter(fight: &mut Fight, me: usize) {
    let (from, foes) = (fight.at(me), fight.foes(me));
    let share = match foes.len() {
        1 => 1.4,
        2 => 1.05,
        n => 2.4 / n as f64,
    };
    fight.tell(me, say("cracks").at(from).whom(foes));
    for foe in foes {
        fight.hit(me, foe, share);
    }
    let cracked = say("glass").at(from).all(foes.into_iter().map(|v| fight.at(v)));
    fight.comes_to_stay(me, Own::Glass { holes: Squares::NONE }, Span::Open, cracked);
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn the_disco_ball_drops_on_one_and_its_splinters_hit_the_next() {
        let who = [
            ("PICCOLO", (0, 0)),
            ("HARP", (3, 0)),
            ("TUBA", (6, 0)),
            ("OBOE", (6, 1)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        let hits = [1, 2, 3].map(|v| losses(&fight, v).len());
        assert_eq!(hits, [0, 1, 1], "right over its friend");
        assert!(losses(&fight, 2)[0].1 > 2 * losses(&fight, 3)[0].1);
    }

    #[test]
    fn the_row_moves_on_every_turn_and_tips_them_over_at_its_end() {
        let mut fight = on_stage(&[("PICCOLO", (0, 0)), ("TUBA", (5, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(1));
        assert_eq!(
            (sq(&fight, 1), losses(&fight, 1).len()),
            ((5, 3), 1),
            "not on its own turn"
        );
        walks(&mut fight, 1, &[]);
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((6, 3), 1));
        walks(&mut fight, 0, &[]);
        assert_eq!(
            (sq(&fight, 1), losses(&fight, 1).len()),
            ((0, 3), 2),
            "in again at the other end"
        );
        walks(&mut fight, 1, &[(0, 4)]);
        assert_eq!(sq(&fight, 1), (0, 4), "it got off");
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty(), "two rounds are over");
    }

    #[test]
    fn nobody_reaches_it_on_the_wall_and_it_shoots_again_after_a_walk() {
        let mut fight = on_stage(&[("PICCOLO", (3, 3)), ("TUBA", (4, 3))]);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(1));
        assert!(fight.foes(1).is_empty() && fight.who(q(&fight, 3, 3)).is_none());
        assert_eq!(losses(&fight, 1).len(), 1);
        walks(&mut fight, 1, &[(3, 3), (2, 3)]);
        assert_eq!(losses(&fight, 1).len(), 2, "the ring went along");
        walks(&mut fight, 0, &[]);
        assert!(
            !fight.of(0).away && fight.stays.is_empty(),
            "down again, and its turn goes on"
        );
        assert_eq!(fight.apart(0, 1), 4, "as far from it as it gets");
        assert_eq!(losses(&fight, 1).len(), 2);
    }

    #[test]
    fn who_misses_its_turn_is_shot_when_it_jumps_down() {
        let mut fight = on_stage(&[("PICCOLO", (3, 3)), ("TUBA", (4, 3))]);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(1));
        fight.of_mut(1).freeze = true;
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 1);
        walks(&mut fight, 0, &[]);
        assert_eq!(losses(&fight, 1).len(), 2);
    }

    #[test]
    fn the_glass_breaks_behind_every_step_until_its_next_turn() {
        let mut fight = on_stage(&[("PICCOLO", (0, 0)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Low);
        let whole = losses(&fight, 1).len();
        walks(&mut fight, 1, &[(4, 4), (5, 4)]);
        assert_eq!((whole, losses(&fight, 1).len()), (1, 3), "a cut for every step");
        let holes = [(4, 3), (4, 4)].map(|(c, r)| q(&fight, c, r));
        assert!(holes.iter().all(|&h| !fight.free(h)));
        walks(&mut fight, 0, &[(1, 0)]);
        assert!(holes.iter().all(|&h| fight.free(h)), "the floor is whole again");
    }
}
