//! Bari Sax, the building site: A clumsy worker in a yellow hard hat who builds on you, bumps into you and pours you in concrete.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BARI SAX",
    size: Size::Heavy,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Brick by brick",
            "Puts a brick on the head of an enemy up to 3 squares away, each time one more on top. After the third it plants a tiny flag, and that is too much: everything crashes down, on neighbours too.",
        ),
        Move::new(
            "COMING THROUGH",
            "Takes a steel beam, five squares long, on its shoulder. Now, and whenever somebody plays before its next turn, it turns round to look, and the ends hit every enemy exactly 2 squares away. Beside it you are safe.",
        ),
        Move::new(
            "BLOCKHEAD",
            "The cement mixer swallows an enemy up to 3 squares away and pours it out as a concrete cube. A cube cannot roll: it tips over, one square a turn, until the next hit cracks it open and hurts double.",
        ),
        Move::new(
            "CLICK CLACK",
            "The crane hangs up to three enemies within 4 squares in a row with its steel balls, like the desk toy with five balls on strings. The wrecking ball hits one end, the other end flies: click, clack, click, clack.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(within_three, brick_by_brick),
        Act::All(somebody_at_an_end, coming_through),
        Act::Foe(within_three, blockhead),
        Act::All(somebody_to_hang_up, click_clack),
    ])
    // (the first click comes on beat 2, and it stands still by then)
    .lead(|slot, _| if matches!(slot, Slot::Low) { 2.0 } else { 0.0 }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The bricks of Brick by brick.
    Tower {
        /// On whose head they are.
        on: u8,
        /// How many.
        bricks: u8,
    },
    /// The beam of COMING THROUGH on its shoulder.
    Beam {
        /// The last turn in which it has heard somebody play.
        heard: u16,
    },
    /// The cube of BLOCKHEAD.
    Cube {
        /// Who is in it.
        on: u8,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Tower { on, .. } | Own::Cube { on } => Some(on.into()),
            Own::Beam { .. } => None,
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(self, Own::Beam { .. }) && who == it.by {
            fight.end(it);
        }
    }

    /// Somebody plays: that is worth a look, once its turn is over ([`Lasts::turn_ends`]).
    fn spoils(&self, fight: &mut Fight, it: It, _: usize, _: Slot, _: Aim) -> bool {
        if matches!(self, Own::Beam { .. }) {
            fight.becomes(it, Own::Beam { heard: fight.now.sn });
        }
        false
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(*self, Own::Beam { heard } if heard == fight.now.sn && who != it.by) && fight.is_real() {
            fight.later(0.5, |fight| looks_round(fight, it, who));
        }
    }

    /// (A head doesn't wait for that: there it looks at once.)
    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, _: u16) {
        let sn = fight.now.sn;
        if matches!(*self, Own::Beam { heard } if heard != sn && !fight.is_real())
            && blow.from == Cause::Hit
            && blow.me != it.by
        {
            fight.becomes(it, Own::Beam { heard: sn });
            looks_round(fight, it, blow.me);
        }
    }

    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        if matches!(*self, Own::Cube { on } if usize::from(on) == who) {
            limits.steps = limits.steps.min(1);
        }
    }

    /// Tells how the cube `tips` over: from where, to where.
    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At, how: How) {
        if matches!(*self, Own::Cube { on } if usize::from(on) == who) && how == How::Step {
            fight.does(it, say("tips").at(from).at(to));
        }
    }

    fn blow(&self, fight: &mut Fight, it: It, blow: &mut Blow) {
        if matches!(*self, Own::Cube { on } if usize::from(on) == blow.foe) {
            blow.d *= 2.0;
            fight.does(it, say("cracks").on(blow.foe).at(fight.at(blow.me)));
            fight.end(it);
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Tower { bricks, .. } => 0.22 * f64::from(bricks),
            Own::Beam { .. } => 0.1 + 0.15 * fight.near(it.by, 3).len() as f64,
            Own::Cube { .. } => 0.8,
        }
    }
}

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

// ---- Brick by brick

/// After so many bricks comes the flag.
const BRICKS: u8 = 3;

/// The bricks on the head of `foe`: one tower, whoever builds on it.
fn tower(fight: &Fight, foe: usize) -> Option<(It, u8)> {
    fight.stays.iter().find_map(|s| match s.own {
        All::BariSax(Own::Tower { on, bricks }) if usize::from(on) == foe => Some((s.it(), bricks)),
        _ => None,
    })
}

/// Tells of the `brick` (on whose head, and the how manieth it is: the fourth one is the flag). The `tower` stays, and says
/// `brick` with every one more, and `flag` when that is planted.
fn brick_by_brick(fight: &mut Fight, me: usize, foe: usize) {
    let there = tower(fight, foe);
    let n = there.map_or(1, |t| t.1 + 1);
    fight.tell(me, say("brick").on(foe).n(n.into()));
    if let Some((it, BRICKS)) = there {
        fight.later(-1.0, |fight| fight.does(it, say("flag")));
        comes_down(fight, me, foe, |fight, v, share| {
            fight.hit(me, v, share);
        });
        return;
    }
    fight.hit(me, foe, 0.8);
    if !fight.alive(foe) {
        return;
    }
    let own = Own::Tower {
        on: foe as u8,
        bricks: n,
    };
    match there {
        Some((it, _)) => {
            fight.becomes(it, own);
            fight.does(it, say("brick").on(foe).n(n.into()));
        }
        None => {
            fight.comes_to_stay(me, own, Span::Open, say("tower").on(foe).n(1.0));
        }
    }
}

/// All the bricks on the head of `foe` come down, on it and on the enemies of `me` next to it, the harder the more there are;
/// `hits` is how. Tells of the `crash`: on whom beside it, and how many bricks.
fn comes_down(fight: &mut Fight, me: usize, foe: usize, hits: impl Fn(&mut Fight, usize, f64)) {
    let Some((it, bricks)) = tower(fight, foe) else { return };
    let beside = fight.near_to(me, fight.at(foe), 1).only(|v| v != foe);
    fight.does(it, say("crash").whom(beside).n(bricks.into()));
    fight.end(it);
    let part = f64::from(bricks) / f64::from(BRICKS);
    hits(fight, foe, 1.6 * part);
    for v in beside {
        hits(fight, v, 0.4 * part);
    }
}

// ---- COMING THROUGH

/// The enemies where the ends of a beam on the shoulder of `me` get.
fn at_the_ends(fight: &Fight, me: usize) -> Heads {
    fight.foes(me).only(|v| fight.apart(me, v) == 2)
}

fn somebody_at_an_end(fight: &Fight, me: usize) -> bool {
    !at_the_ends(fight, me).is_empty()
}

/// The `beam` stays on its shoulder; it comes with whom it hits.
fn coming_through(fight: &mut Fight, me: usize) {
    let hit = at_the_ends(fight, me);
    let heard = fight.now.sn;
    fight.comes_to_stay(me, Own::Beam { heard }, Span::Open, say("beam").whom(hit));
    for foe in hit {
        fight.hit(me, foe, 0.8);
    }
    fight.later(0.25, |fight| {
        for foe in hit {
            comes_down(fight, me, foe, |fight, v, share| {
                fight.hit(me, v, share);
            });
        }
    });
}

/// It turns round to see who that was, and the ends of its beam hit. Tells how it `turns`: at whom it looks, and then whom it
/// hits.
fn looks_round(fight: &mut Fight, it: It, at: usize) {
    let hit = at_the_ends(fight, it.by);
    let mut whom = Heads::new();
    whom.push(at);
    hit.into_iter().for_each(|v| whom.push(v));
    fight.does(it, say("turns").whom(whom));
    for foe in hit {
        fight.bites(it, foe, 0.5);
    }
    fight.later(0.25, |fight| {
        for foe in hit {
            comes_down(fight, it.by, foe, |fight, v, share| {
                fight.bites(it, v, share);
            });
        }
    });
}

// ---- BLOCKHEAD

/// When the mixer has swallowed somebody.
const GULP: f64 = -2.5;

/// Tells of the `mixer`: over which square, and whom it swallows. What comes out is the `cube` (who is in it, and where), and
/// bricks on that one's head are `away` for as long as it is in the drum.
fn blockhead(fight: &mut Fight, me: usize, foe: usize) {
    let on = fight.at(foe);
    fight.tell(me, say("mixer").at(on).on(foe));
    fight.later(GULP, |fight| {
        if let Some((it, _)) = tower(fight, foe) {
            fight.does(it, say("away").n(-GULP));
        }
        // (an old cube goes back into the drum)
        fight.end_all(|_, own| matches!(*own, All::BariSax(Own::Cube { on }) if usize::from(on) == foe));
    });
    fight.hit(me, foe, 0.7);
    if fight.alive(foe) {
        let own = Own::Cube { on: foe as u8 };
        fight.comes_to_stay(me, own, Span::Rounds(2), say("cube").at(on).on(foe));
    }
}

// ---- CLICK CLACK

fn somebody_to_hang_up(fight: &Fight, me: usize) -> bool {
    !fight.near(me, 4).is_empty()
}

/// Tells of the `frame` (whom it hangs up) and of every `click`, n being the how manieth it is, from 0.
fn click_clack(fight: &mut Fight, me: usize) {
    let hung = fight.near(me, 4).at_most(3);
    let each = if hung.len() > 1 { 2.0 / 3.0 } else { 1.0 };
    fight.tell(me, say("frame").whom(hung));
    for (n, beats, share) in [(0.0, -2.0, 0.5), (1.0, -1.0, 0.6), (2.0, 0.0, 0.9), (3.0, 1.0, 0.5)] {
        fight.later(beats, |fight| {
            fight.tell(me, say("click").n(n));
            for foe in hung {
                fight.hit(me, foe, share * each);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    const BUILD: Option<(Slot, Aim)> = Some((Slot::Ability, Aim::Foe(2)));

    #[test]
    fn three_bricks_and_a_flag() {
        let who = [
            ("BARI SAX", (0, 3)),
            ("FLUTE", (0, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        for n in 1..=3 {
            turn(&mut fight, 0, &[], BUILD);
            assert_eq!((losses(&fight, 2).len(), tower(&fight, 2).unwrap().1), (n, n as u8));
        }
        assert!(losses(&fight, 3).is_empty());
        turn(&mut fight, 0, &[], BUILD);
        let (on, beside) = (losses(&fight, 2), losses(&fight, 3));
        assert!(fight.stays.is_empty() && on[3].1 > on[0].1 && beside.len() == 1);
    }

    #[test]
    fn it_turns_round_whenever_somebody_plays() {
        let mut fight = on_stage(&[("BARI SAX", (0, 3)), ("FLUTE", (2, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        assert_eq!(losses(&fight, 1).len(), 1);
        // Nobody makes a noise; the Flute plays from two squares away; and from right beside it.
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 1);
        let tune = Some((Slot::Ability, Aim::Foe(0)));
        turn(&mut fight, 1, &[], tune);
        assert_eq!(losses(&fight, 1).len(), 2);
        turn(&mut fight, 1, &[(1, 3)], tune);
        assert_eq!(losses(&fight, 1).len(), 2, "beside it you are safe");
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty(), "its next turn");
    }

    #[test]
    fn its_beam_brings_a_tower_down() {
        let mut fight = on_stage(&[("BARI SAX", (0, 3)), ("TUBA", (2, 3))]);
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(1))));
        turn(&mut fight, 0, &[], Some((Slot::Lv2, Aim::All)));
        assert_eq!((losses(&fight, 1).len(), tower(&fight, 1)), (3, None));
    }

    #[test]
    fn a_cube_tips_one_square_and_the_next_hit_cracks_it() {
        let mut fight = on_stage(&[("BARI SAX", (0, 3)), ("FLUTE", (3, 3))]);
        assert_eq!(fight.most_steps(1), 3);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(1));
        assert_eq!(fight.most_steps(1), 1);
        walks(&mut fight, 1, &[(2, 3)]);
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(1))));
        let lost = losses(&fight, 1);
        assert!(lost[1].1 > 19 * lost[0].1 / 10, "a brick counts double: {lost:?}");
        assert_eq!(fight.most_steps(1), 3);
    }

    #[test]
    fn click_clack_click_clack() {
        let mut fight = on_stage(&[("BARI SAX", (0, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Low);
        // (its hardest click, in average hits)
        let third = |fight: &Fight, v: usize| f64::from(losses(fight, v)[2].1) / fight.field.average;
        assert!(losses(&fight, 1).len() == 4 && third(&fight, 1) > 0.8);
        let who = [
            ("BARI SAX", (0, 3)),
            ("FLUTE", (0, 6)),
            ("TUBA", (4, 3)),
            ("HARP", (3, 1)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        for v in [2, 3] {
            assert!(losses(&fight, v).len() == 4 && third(&fight, v) < 0.7, "a third less");
        }
    }
}
