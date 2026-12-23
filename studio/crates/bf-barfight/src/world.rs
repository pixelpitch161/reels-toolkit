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

/// Damage left on a ball to go off later: a sticky shot's or a trap's goes off at the next turn's aim (the enemy's
/// turn), as [`crate::play`] plays it.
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
    /// Its dome folded up: no hit came.
    ShieldGone,
    /// Its next shot is weaker.
    Weakened,
    /// It shot weaker, and its shots are back to full.
    Recovered,
    /// Damage was left on it to go off later.
    Pending,
    /// It got this much HP back.
    Healed(f64),
    /// It had popped, and is back in the match with this much HP.
    Returned(f64),
    /// One of its shells broke off.
    Shell,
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
    /// The statuses it changed, in the order it changed them: [`StatusKind::Shield`] for each dome it put up,
    /// [`StatusKind::ShieldBroken`] for each shield a hit broke, [`StatusKind::Frozen`], [`StatusKind::Weakened`] and
    /// [`StatusKind::Healed`] (with the HP it gave back) for each of the plan's other statuses that changed its ball,
    /// then [`StatusKind::Pending`] for each pending it left on a ball.
    pub status: Vec<(usize, StatusKind)>,
}

/// Lands the plan `p` on the world, in this order:
///
/// 1. Its domes ([`StatusKind::Shield`] in its `status`) go up; a ball under one already keeps it.
/// 2. Its hits, in slot order (in the plan's order within a slot): a hit on a ball under a shield takes nothing off
///    and breaks the shield; any other takes its damage off its ball, capped at the ball's HP; a ball at 0 HP pops,
///    and later hits on it take nothing.
/// 3. Its other statuses, in its order: [`StatusKind::Frozen`] freezes the ball and [`StatusKind::Weakened`] weakens
///    it, unless a shield took a hit on that ball in this plan; [`StatusKind::Healed`] gives it the HP back, up to
///    its `hp0`. No plan sets the rest.
/// 4. Its bites open the cover, each cell remembering `owner` as who opened it; then its writes are written, filling
///    holes, so the cover a plan writes is whole: its own shots never bite it.
/// 5. Each of its pendings goes onto its ball, from `owner`'s turn, unless a shield took a hit on that ball in this
///    plan.
///
/// Nothing lands on a ball that has popped: no status (a heal never revives a ball), no pending. A shield that takes
/// one of the plan's hits keeps the plan's freeze, weaken and pendings off its ball (the plan's later hits on it land
/// as hits); what the plan does for the ball's side, a dome or a heal, lands still.
pub fn apply(world: &mut World, p: &Planned, owner: Owner) -> Applied {
    let mut done = Applied {
        dealt: p.hits.iter().map(|h| (h.ball, 0.0)).collect(),
        popped: Vec::new(),
        status: Vec::new(),
    };
    for &(i, what) in &p.status {
        let ball = &mut world.balls[i];
        if what == StatusKind::Shield && ball.alive() && !ball.shield {
            ball.shield = true;
            done.status.push((i, what));
        }
    }
    // the balls whose shield took a hit, onto which nothing hostile of this plan goes: no freeze, weaken or pending
    let mut shielded = Vec::new();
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
            shielded.push(hit.ball);
            continue;
        }
        let dealt = hit.damage.min(ball.hp);
        ball.hp -= dealt;
        done.dealt[k].1 = dealt;
        if !ball.alive() {
            done.popped.push(hit.ball);
        }
    }
    for &(i, what) in &p.status {
        let ball = &mut world.balls[i];
        let hostile = matches!(what, StatusKind::Frozen | StatusKind::Weakened);
        if !ball.alive() || (hostile && shielded.contains(&i)) {
            continue;
        }
        // what changed the ball, if anything did
        let changed = match what {
            StatusKind::Frozen => (!std::mem::replace(&mut ball.frozen, true)).then_some(what),
            StatusKind::Weakened => (!std::mem::replace(&mut ball.weakened, true)).then_some(what),
            StatusKind::Healed(h) => {
                let hp = (ball.hp + h).min(ball.hp0);
                let given = hp - ball.hp;
                if given > 0.0 {
                    ball.hp = hp;
                    Some(StatusKind::Healed(given))
                } else {
                    None
                }
            }
            // the domes went up before the hits
            StatusKind::Shield
            | StatusKind::Thawed
            | StatusKind::ShieldBroken
            | StatusKind::ShieldGone
            | StatusKind::Recovered
            | StatusKind::Returned(_)
            | StatusKind::Shell
            | StatusKind::Pending => None,
        };
        if let Some(what) = changed {
            done.status.push((i, what));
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
        if ball.alive() && !shielded.contains(&i) {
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
    use crate::record::HitKind;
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
                    kind: HitKind::Own,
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

    /// A plan's domes go up before its hits, so a dome it puts up takes its hit on that ball; a ball under a dome
    /// already keeps its one. After the hits it freezes, weakens and heals, in its order: a heal gives back at most
    /// what the ball is short of its starting HP, nothing lands on a ball that has popped (a heal never revives it),
    /// no freeze on a ball whose dome took a hit, and only what changed a ball is listed.
    #[test]
    fn statuses_land_around_the_hits() {
        let mut w = world(vec![
            ball(0, 250.0),
            ball(1, 250.0),
            ball(2, 30.0),
            ball(3, 250.0),
            ball(4, 250.0),
        ]);
        w.balls[1].shield = true;
        w.balls[3].hp = 200.0;
        w.balls[4].hp = 0.0;
        let mut p = plan(&[(0, 0, 100.0), (0, 2, 130.0)]);
        p.status = vec![
            (0, StatusKind::Shield),
            (1, StatusKind::Shield),
            (2, StatusKind::Frozen),
            (3, StatusKind::Weakened),
            (3, StatusKind::Healed(80.0)),
            (3, StatusKind::Weakened),
            (4, StatusKind::Healed(50.0)),
            (0, StatusKind::Frozen),
        ];
        let done = apply(&mut w, &p, OWNER);
        assert_eq!(done.dealt, [(0, 0.0), (2, 30.0)]);
        assert_eq!(done.popped, [2]);
        let want = [
            (0, StatusKind::Shield),
            (0, StatusKind::ShieldBroken),
            (3, StatusKind::Weakened),
            (3, StatusKind::Healed(50.0)),
        ];
        assert_eq!(done.status, want);
        let b = &w.balls;
        assert!(!b[0].shield && !b[0].frozen && b[0].hp == 250.0);
        assert!(b[1].shield && !b[1].frozen);
        assert!(!b[2].alive() && !b[2].frozen);
        assert!(b[3].weakened && b[3].hp == 250.0);
        assert!(b[4].hp == 0.0 && !b[4].alive());
    }
}
