//! The match as it stands between shots (design section 5): every ball where it floats, with its HP and what is on
//! it, and the cover as shots meet it. A shot is planned on it ([`crate::shot::fire`]), which changes nothing, and
//! then landed on it ([`apply`]).

use serde::{Deserialize, Serialize};

use crate::Side;
use crate::page::{CoverGrid, Owner};
use crate::shot::Planned;

/// A ball as the match stands: where it floats (balls never move), its HP and what is on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BallState {
    /// Its side.
    pub side: Side,
    /// Its place among its side's balls, from 0.
    pub idx: u8,
    /// Its middle, across the page.
    pub x: f64,
    /// Its middle, down the page.
    pub y: f64,
    /// Its HP now. At 0 it has popped and is out of the match.
    pub hp: f64,
    /// Its HP at the start: its share of its side's 1000.
    pub hp0: f64,
    /// Whether a dome is over it, which takes the next hit on it whole and breaks.
    pub shield: bool,
    /// Whether it skips its next turn.
    pub frozen: bool,
    /// Whether its next shot is weaker.
    pub weakened: bool,
    /// The damage left on it to go off later, in the order it was left.
    pub pending: Vec<Pending>,
}

impl BallState {
    /// Whether it is still in the match: its HP is above 0.
    pub fn alive(&self) -> bool {
        self.hp > 0.0
    }
}

/// Damage left on a ball to go off later: a sticky shot's goes off at the start of the shooting side's next turn.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pending {
    /// The HP it takes off when it goes off.
    pub damage: f64,
    /// The ball that left it: its index in [`World::balls`].
    pub by: usize,
    /// The turn it was left in.
    pub from_turn: u32,
}

/// What can happen to a ball besides damage.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum StatusKind {
    /// It was frozen: it skips its next turn.
    Frozen,
    /// It thawed.
    Thawed,
    /// A dome went over it.
    Shield,
    /// Its dome took a hit and broke.
    ShieldBroken,
    /// Its next shot is weaker.
    Weakened,
    /// Damage was left on it to go off later.
    Pending,
    /// It got this much HP back.
    Healed(f64),
}

/// The match as it stands between shots: every ball, popped ones too (a ball keeps its index all match), and the
/// cover.
#[derive(Clone, Debug)]
pub struct World {
    /// The balls of both sides.
    pub balls: Vec<BallState>,
    /// The cover, with the holes bitten so far.
    pub cover: CoverGrid,
}

/// What [`apply`] did to the world.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Applied {
    /// What each of the plan's hits dealt, in the plan's order: its ball and the HP it took off (0 where a shield
    /// took the hit or the ball had popped).
    pub dealt: Vec<(usize, f64)>,
    /// The balls that popped, each once, in the order they popped.
    pub popped: Vec<usize>,
    /// The statuses it changed, in the order it changed them: [`StatusKind::ShieldBroken`] for each shield a hit
    /// broke, then [`StatusKind::Pending`] for each pending it left on a ball.
    pub status: Vec<(usize, StatusKind)>,
}

/// Lands the plan `p` on the world. Its hits go first, in slot order (in the plan's order within a slot): a hit on a
/// ball under a shield takes nothing off and breaks the shield; any other takes its damage off its ball, capped at
/// the ball's HP; a ball at 0 HP pops, and later hits on it take nothing. Then its bites open the cover, each cell
/// remembering `owner` as who opened it; its writes are written, filling holes; and each of its pendings goes onto
/// its ball, from `owner`'s turn, unless the ball has popped. It does not land the plan's `status`: a normal shot
/// sets none.
pub fn apply(world: &mut World, p: &Planned, owner: Owner) -> Applied {
    let mut done = Applied {
        dealt: p.hits.iter().map(|h| (h.ball, 0.0)).collect(),
        popped: Vec::new(),
        status: Vec::new(),
    };
    // the hits' places in the plan, in slot order (a stable sort keeps the plan's order within a slot)
    let mut order: Vec<usize> = (0..p.hits.len()).collect();
    order.sort_by_key(|&k| p.hits[k].slot);
    for k in order {
        let hit = &p.hits[k];
        let ball = &mut world.balls[hit.ball];
        if !ball.alive() {
            continue;
        }
        if ball.shield {
            ball.shield = false;
            done.status.push((hit.ball, StatusKind::ShieldBroken));
            continue;
        }
        let dealt = hit.damage.min(ball.hp);
        ball.hp -= dealt;
        done.dealt[k].1 = dealt;
        if !ball.alive() {
            done.popped.push(hit.ball);
        }
    }
    for b in &p.bites {
        world.cover.bite(b.x, b.y, b.r, owner);
    }
    for piece in &p.writes {
        world.cover.write(piece);
    }
    for &(i, pending) in &p.pending {
        let ball = &mut world.balls[i];
        if ball.alive() {
            ball.pending.push(Pending {
                from_turn: owner.turn,
                ..pending
            });
            done.status.push((i, StatusKind::Pending));
        }
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shot::PlannedHit;

    /// Who bites: side A in turn 3, not on purpose.
    const OWNER: Owner = Owner {
        side: Side::A,
        turn: 3,
        on_purpose: false,
    };

    /// A ball of side B with `hp` HP, out of every shot's way: these plans are made by hand.
    fn ball(idx: u8, hp: f64) -> BallState {
        BallState {
            side: Side::B,
            idx,
            x: 500.0,
            y: 100.0 + 150.0 * f64::from(idx),
            hp,
            hp0: hp,
            shield: false,
            frozen: false,
            weakened: false,
            pending: Vec::new(),
        }
    }

    /// A world of `balls` on a page with no cover.
    fn world(balls: Vec<BallState>) -> World {
        World {
            balls,
            cover: CoverGrid::from_pieces(&[]),
        }
    }

    /// A plan of these hits (slot, ball, damage) and nothing else.
    fn plan(hits: &[(u8, usize, f64)]) -> Planned {
        Planned {
            hits: hits
                .iter()
                .map(|&(slot, ball, damage)| PlannedHit {
                    slot,
                    ball,
                    damage,
                    x: 0.0,
                    y: 0.0,
                })
                .collect(),
            ..Planned::default()
        }
    }

    /// A shield takes the first hit that reaches its ball whole, in slot order, and breaks; the next hit lands.
    /// What each hit dealt comes in the plan's order.
    #[test]
    fn shield_takes_one_hit() {
        let mut w = world(vec![ball(0, 250.0), ball(1, 250.0)]);
        w.balls[1].shield = true;
        let done = apply(&mut w, &plan(&[(0, 1, 100.0), (1, 1, 100.0), (1, 0, 40.0)]), OWNER);
        assert_eq!(done.dealt, [(1, 0.0), (1, 100.0), (0, 40.0)]);
        assert_eq!(done.status, [(1, StatusKind::ShieldBroken)]);
        assert!(done.popped.is_empty());
        assert!(!w.balls[1].shield);
        assert_eq!((w.balls[0].hp, w.balls[1].hp), (210.0, 150.0));

        // the plan's order is not the slots' order: the hit on the one meets the shield
        w.balls[1].shield = true;
        let done = apply(&mut w, &plan(&[(2, 1, 30.0), (0, 1, 100.0)]), OWNER);
        assert_eq!(done.dealt, [(1, 30.0), (1, 0.0)]);
        assert_eq!(done.status, [(1, StatusKind::ShieldBroken)]);
        assert_eq!(w.balls[1].hp, 120.0);
    }

    /// A hit takes off at most what its ball has left; a ball at 0 pops (listed once, in the order the balls popped)
    /// and later hits on it take nothing, nor does a pending stay on it. A pending on a ball still in goes on from
    /// the owner's turn.
    #[test]
    fn damage_capped_and_pops() {
        let mut w = world(vec![ball(0, 250.0), ball(1, 50.0), ball(2, 30.0)]);
        let mut p = plan(&[(0, 1, 130.0), (0, 2, 20.0), (1, 2, 20.0), (2, 1, 130.0), (3, 2, 5.0)]);
        let pending = Pending {
            damage: 95.0,
            by: 0,
            from_turn: 0,
        };
        p.pending = vec![(1, pending), (0, pending)];
        let done = apply(&mut w, &p, OWNER);
        assert_eq!(done.dealt, [(1, 50.0), (2, 20.0), (2, 10.0), (1, 0.0), (2, 0.0)]);
        assert_eq!(done.popped, [1, 2]);
        assert_eq!(done.status, [(0, StatusKind::Pending)]);
        assert_eq!((w.balls[1].hp, w.balls[2].hp), (0.0, 0.0));
        assert!(!w.balls[1].alive() && !w.balls[2].alive() && w.balls[0].alive());
        assert!(w.balls[1].pending.is_empty());
        assert_eq!(
            w.balls[0].pending,
            [Pending {
                from_turn: 3,
                ..pending
            }]
        );

        // a popped ball stays popped: another plan's hits on it take nothing and it is not listed again
        let done = apply(&mut w, &plan(&[(0, 1, 10.0), (0, 0, 250.0)]), OWNER);
        assert_eq!(done.dealt, [(1, 0.0), (0, 250.0)]);
        assert_eq!(done.popped, [0]);
    }
}
