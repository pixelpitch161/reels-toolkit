//! Oboe, the duck: Calm, a little snooty, everybody has to listen to it, and sooner or later there is a duck.

use super::prelude::*;
use crate::stage::Sq;
use crate::state::HEALTH;

pub(crate) const KIT: Kit = Kit {
    key: "OBOE",
    size: Size::Light,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Pecking order",
            "Pecks an enemy up to 3 squares away. Whoever is pecked must peck the nearest of its own side, up to 2 squares away, and so on, nobody twice. The last one has nobody left and pecks itself.",
        ),
        Move::new(
            "DUCK!",
            "A giant duck drops out of the sky on 2 by 2 squares, up to 4 squares away, and sits down as if on eggs. Enemies under it can’t walk until it gets up on the Oboe’s next turn.",
        ),
        Move::new(
            "MOTHER DUCK",
            "An egg drops over an enemy up to 4 squares away and cracks. It hatches as a duckling and takes the Oboe for its mother: on its next turn it waddles over and cuddles up instead of hitting.",
        ),
        Move::new(
            "TUNE UP",
            "Everybody tunes to the Oboe. It holds one note, and the health bar of the healthiest enemy slides down while its own slides up, by the same amount, until both are level or the note is over.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::Foe(within_three, pecking_order),
    Act::Own(where_it_can_sit, duck),
    Act::Foe(within_four, mother_duck),
    Act::All(anybody, tune_up),
]));

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The giant duck of DUCK!, on its eggs.
    Duck {
        /// The squares it sits on.
        on: Squares,
        /// Those of them where nobody is under it: nobody gets onto these.
        shut: Squares,
    },
    /// What has hatched in MOTHER DUCK: a duckling, all round an enemy.
    Duckling {
        /// Who that is.
        on: u8,
    },
}

impl Own {
    /// The duck as it sits there now: nobody gets onto the squares where it has nobody under it.
    fn sits(fight: &Fight, on: Squares) -> Own {
        let shut = on.filter(|&q| fight.who(q).is_none()).collect();
        Own::Duck { on, shut }
    }

    /// Somebody has got out from under it, or in: it settles down again.
    fn settles(&self, fight: &mut Fight, it: It) {
        if let Own::Duck { on, .. } = *self {
            fight.becomes(it, Own::sits(fight, on));
        }
    }
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Duckling { on } => Some(on.into()),
            Own::Duck { .. } => None,
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Duck { shut, .. } => shut,
            Own::Duckling { .. } => Squares::NONE,
        }
    }

    /// The duck gets up.
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(self, Own::Duck { .. }) && who == it.by {
            fight.end(it);
        }
    }

    /// Nobody gets away from under it.
    fn limits(&self, fight: &Fight, it: It, who: usize, limits: &mut Limits) {
        if let Own::Duck { on, .. } = *self
            && fight.against(it.by, who)
            && on.has(fight.at(who))
        {
            limits.steps = 0;
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, _: usize, from: At, to: At, _: How) {
        if matches!(self, Own::Duck { on, .. } if on.has(from) || on.has(to)) {
            self.settles(fight, it);
        }
    }

    fn out(&self, fight: &mut Fight, it: It, _: usize) {
        self.settles(fight, it);
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        if self.on() == Some(who) {
            Takes::Turn
        } else {
            Takes::Nothing
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        waddles_to_its_mother(fight, it, who);
    }

    /// The fluff blows off.
    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if self.on() == Some(who) {
            fight.end(it);
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Duck { on, shut } = *self else { return None };
        let new: Squares = on.map(to).collect();
        let shut = shut.map(to).collect();
        (new != on).then(|| Own::Duck { on: new, shut }.into())
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Duck { on, .. } => 0.25 * fight.foes_on(it.by, on).len() as f64,
            // (a turn of the enemy that is gone)
            Own::Duckling { .. } => 0.9,
        }
    }
}

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

// ---- Pecking order

/// Who pecks whom after `first`: each the nearest one of its own side that has not been pecked yet, up to 2 squares away.
fn order(fight: &Fight, first: usize) -> Heads {
    let mut order = Heads::new();
    let mut next = Some(first);
    while let Some(v) = next {
        order.push(v);
        let friends = fight.mates(v).only(|w| !order.has(w) && fight.apart(v, w) <= 2);
        next = friends.sorted_by(|w| (fight.apart(v, w), fight.hp(w))).first();
    }
    order
}

/// Tells of the `peck` (from where to where, and whom), then of each one that `passes` it on (who, and to whom), half a beat
/// after the one before or sooner, so that all is over in a beat, and of the last one, who pecks `itself`.
fn pecking_order(fight: &mut Fight, me: usize, foe: usize) {
    let row = order(fight, foe);
    let space = 1.0 / row.len().max(2) as f64;
    fight.tell(me, say("peck").on(foe).at(fight.at(me)).at(fight.at(foe)));
    fight.hit(me, foe, 0.8);
    for (i, v) in row.into_iter().enumerate() {
        // (who has gone out over it pecks nobody)
        if !fight.alive(v) {
            return;
        }
        fight.later(space * (i + 1) as f64, |fight| match row.get(i + 1) {
            Some(w) => {
                fight.tell(me, say("passes").on(v).on(w));
                fight.hit(me, w, 0.5);
            }
            None => {
                fight.tell(me, say("itself").on(v));
                fight.hit(me, v, 0.2);
            }
        });
    }
}

// ---- DUCK!

/// The squares of the 2 by 2 that has `q` in one corner and goes on towards `dir`, a diagonal, as far as there is floor.
fn two_by_two(fight: &Fight, q: At, dir: Dir) -> Squares {
    let s = fight.field.sq(q);
    let corners = [(0, 0), (dir.dc(), 0), (0, dir.dr()), (dir.dc(), dir.dr())];
    let there = |(c, r)| fight.field.stage.find(Sq::new(s.c + c, s.r + r));
    corners.into_iter().filter_map(there).collect()
}

/// Every enemy up to 4 squares away with one of the four places over it where nobody of its own side is; of those that get the
/// same enemies the one with the most floor, and where the one it is dropped on sticks out in front.
fn where_it_can_sit(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut places: Vec<(Squares, f64, Aim)> = Vec::new();
    for foe in fight.near(me, 4) {
        for dir in [Dir(5), Dir(7), Dir(1), Dir(3)] {
            let on = two_by_two(fight, fight.at(foe), dir);
            let friends = fight.mates(me).into_iter().any(|v| !fight.body(v).both(on).none());
            if friends || on.many() < 2 {
                continue;
            }
            let whom = fight.foes_on(me, on).into_iter().collect();
            let back = f64::from(u8::from(dir.dr() < 0));
            let near = on.map(|q| fight.straight(q, fight.at(me))).sum::<f64>() / on.many() as f64;
            let good = on.many() as f64 + 0.6 * back - 0.01 * near;
            let aim = Aim::Dance(foe, dir);
            match places.iter_mut().find(|p| p.0 == whom) {
                Some(same) if same.1 >= good => {}
                Some(same) => (same.1, same.2) = (good, aim),
                None => places.push((whom, good, aim)),
            }
        }
    }
    places.into_iter().map(|p| p.2).collect()
}

/// The `duck` comes down on the big beat: on whose square, then all of its squares; n is the direction in which they lie from
/// that one. It is about everybody under it.
fn duck(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    fight.end_all(|by, own| by == me && matches!(own, All::Oboe(Own::Duck { .. })));
    let on = two_by_two(fight, fight.at(foe), dir);
    let under = fight.foes_on(me, on);
    let word = say("duck").at(fight.at(foe)).all(on).whom(under).n(dir.0.into());
    fight.comes_to_stay(me, Own::sits(fight, on), Span::Open, word);
    fight.hit_on(me, on, 1.1);
}

// ---- MOTHER DUCK

/// Tells of the `egg`: over whom. The `duckling` comes with the same.
fn mother_duck(fight: &mut Fight, me: usize, foe: usize) {
    let its = |own: &All| matches!(own, All::Oboe(Own::Duckling { on }) if usize::from(*on) == foe);
    fight.end_all(|by, own| by == me && its(own));
    fight.tell(me, say("egg").on(foe).at(fight.at(foe)));
    fight.hit(me, foe, 0.9);
    if fight.alive(foe) {
        let own = Own::Duckling { on: foe as u8 };
        fight.comes_to_stay(me, own, Span::Open, say("duckling").on(foe));
    }
}

/// `who` walks to its mother as near as it gets, up to 3 squares, and does nothing else. It `waddles` there, and on the big beat
/// it `cuddles` up to her, or `peeps` if it is still too far away.
fn waddles_to_its_mother(fight: &mut Fight, it: It, who: usize) {
    let mother = it.by;
    let walks = fight.walks(who, fight.most_steps(who).min(3), Walk::USUAL);
    let end = best_of(walks.ends, |q| {
        let near = f64::from(fight.far(q, mother)) + 0.05 * fight.straight(q, fight.at(mother));
        -near - 0.1 * f64::from(walks.steps[q]) - walks.cost[q] / fight.field.average
    });
    fight.does(it, say("waddles").on(mother));
    fight.walk(who, walks.path(end.unwrap_or(fight.at(who))), 0.0, None);
    fight.beats(who, 3);
    fight.set_time(fight.now.hit);
    if fight.alive(who) && fight.alive(mother) {
        let there = fight.apart(who, mother) <= 1;
        fight.does(it, say(if there { "cuddles" } else { "peeps" }).on(mother));
    }
}

// ---- TUNE UP

/// The most that slides from one health bar to the other, in average hits.
const SLIDES: f64 = 1.25;

/// Everybody `tunes` from the first beat on: to whom it goes, and how much health slides (0: nobody has more than it, and the
/// note itself is the hit). On the big beat they are level, or as near to that as it gets, and it `rings` over the whole
/// stage, to its corners.
fn tune_up(fight: &mut Fight, me: usize) {
    let fullest = fight.foes(me).sorted_by(|v| (HEALTH - fight.hp(v), fight.apart(me, v)));
    let Some(foe) = fullest.first() else { return };
    let gap = f64::from(fight.hp(foe).saturating_sub(fight.hp(me)));
    let most = SLIDES * fight.field.average * fight.field.strength[me];
    let d = (0.5 * gap).min(most).floor();
    fight.later(-3.0, |fight| fight.tell(me, say("tunes").on(foe).n(d)));
    let stage = &fight.field.stage;
    let corner = |(x, y)| {
        best_of(0..stage.n(), |q| {
            x * f64::from(stage.sq[q].c) + y * f64::from(stage.sq[q].r)
        })
    };
    let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
        .into_iter()
        .filter_map(corner);
    let rings = say("rings").all(corners);
    fight.tell(me, rings);
    if d < 1.0 {
        fight.hit(me, foe, 1.3);
        return;
    }
    // (all of it on the big beat: with more than 300 health before that its LOW would be gone)
    let took = fight.hit_for(me, foe, d);
    fight.heal(me, f64::from(took) / fight.field.average, me);
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    /// What `v` lost last, in average hits of `me`.
    fn last_share(fight: &Fight, me: usize, v: usize) -> f64 {
        let d = losses(fight, v).last().unwrap().1;
        f64::from(d) / (fight.field.average * fight.field.strength[me])
    }

    #[test]
    fn whoever_is_pecked_pecks_the_next_one() {
        let who = [("OBOE", (0, 3)), ("FLUTE", (0, 6)), ("TUBA", (2, 3)), ("HARP", (4, 4))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        // The Tuba once, the Harp by the Tuba and then by itself.
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 2));
        assert!((last_share(&fight, 0, 2) - 0.8).abs() < 0.1);
        assert!((last_share(&fight, 0, 3) - 0.2).abs() < 0.05);
        // One who has nobody near pecks itself.
        let mut fight = on_stage(&[("OBOE", (0, 3)), ("TUBA", (2, 3))]);
        play(&mut fight, 0, Slot::Ability);
        assert_eq!(losses(&fight, 1).len(), 2);
    }

    #[test]
    fn nobody_walks_out_from_under_the_duck() {
        let who = [("OBOE", (0, 3)), ("FLUTE", (0, 6)), ("TUBA", (3, 3)), ("HARP", (4, 2))];
        let mut fight = on_stage(&who);
        let aims = fight.act(0, Slot::Lv2).aims(&fight, 0);
        assert!(aims.contains(&Aim::Dance(2, Dir(7))), "both of them at once: {aims:?}");
        play_at(&mut fight, 0, Slot::Lv2, Aim::Dance(2, Dir(7)));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        for v in [2, 3] {
            assert_eq!(fight.most_steps(v), 0);
        }
        let walks_in = |fight: &Fight| {
            let ends = fight.walks(1, 6, Walk::USUAL).ends;
            [q(fight, 3, 2), q(fight, 4, 3)].map(|q| ends.has(q))
        };
        assert_eq!(walks_in(&fight), [false, false], "and nobody through it");
        // Pushed out from under it, and that square is shut too.
        fight.put(2, q(&fight, 3, 5), How::Push);
        assert!(fight.shut(q(&fight, 3, 3)) && fight.most_steps(2) > 0);
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty() && fight.most_steps(3) > 0, "it has got up");
        assert!(walks_in(&fight)[1]);
    }

    #[test]
    fn the_duckling_waddles_to_its_mother() {
        let mut fight = on_stage(&[("OBOE", (0, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        let play = turn(&mut fight, 1, &[(5, 3)], Some((Slot::Ability, Aim::Foe(0))));
        assert_eq!((play, sq(&fight, 1)), (Play::Taken, (1, 3)));
        assert!(losses(&fight, 0).is_empty() && fight.stays.is_empty());
        // And the one after that is its own again.
        walks(&mut fight, 1, &[(2, 3)]);
        assert_eq!(sq(&fight, 1), (2, 3));
    }

    #[test]
    fn two_health_bars_get_level() {
        let who = [("OBOE", (0, 3)), ("FLUTE", (0, 6)), ("TUBA", (3, 3)), ("HARP", (6, 0))];
        let mut fight = on_stage(&who);
        (fight.of_mut(0).hp, fight.of_mut(2).hp, fight.of_mut(3).hp) = (290, 300, 330);
        play(&mut fight, 0, Slot::Low);
        assert_eq!((fight.hp(0), fight.hp(2), fight.hp(3)), (310, 300, 310));
        // Not more than the note is long.
        let mut fight = on_stage(&who);
        fight.of_mut(0).hp = 10;
        play(&mut fight, 0, Slot::Low);
        let took = 1000 - fight.hp(2);
        assert!((last_share(&fight, 0, 2) - 1.25).abs() < 0.05 && fight.hp(0) == 10 + took);
        // Nobody has more: a hit.
        let mut fight = on_stage(&who);
        (fight.of_mut(2).hp, fight.of_mut(3).hp) = (900, 800);
        play(&mut fight, 0, Slot::Low);
        assert!((last_share(&fight, 0, 2) - 1.3).abs() < 0.15 && fight.hp(0) == 1000);
    }
}
