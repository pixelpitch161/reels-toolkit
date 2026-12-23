//! The team brain (design section 5.5: AM1, Aedan's brain note, FR2): each turn [`decide`] weighs every shot the
//! side's shooter can take and takes the one worth most. One brain plans for the whole side: the most damage in all, a
//! low ball finished off, or a chord gone on with.
//!
//! The options, in order: the normal attack at every live enemy ball (in their order in [`World::balls`]), aimed at the
//! ball's middle, in every shape of the fighter's flight ([`flight::variants`]); then each special of a level the
//! caller makes available, in the kit's order (LV2, LV3, the low special). A special whose plan is the same wherever it
//! is aimed (a wave, every ball and a swarm, which pick their own balls, and a rewind) is fired once in every shape of
//! the special's flight ([`flight_of`]; one where it flies none), aimed at the first live enemy ball's middle; every
//! other form at every live enemy ball, in every shape. A copy aims and flies as the special it copies. A special with
//! nothing to work on ([`fire_special`] gives `None`), or that would take nothing from the enemy and give nothing back, is
//! no option. A plan that hits the ball of the side's chord has the note that joins it ([`ring_chord`]).
//!
//! An option is weighed by landing its plan on a copy of the world ([`apply`]), with all that flies on and all that a dome
//! throws back. It is worth the HP the enemy loses: the damage dealt (at most each ball's HP) and the damage the plan
//! leaves on enemy balls to go off later (at most the HP each has left after the shot); 150 for each enemy ball it pops,
//! and 1000 if no enemy ball is left; less the HP the side's own balls lose, counted the same way, and 250 for each of
//! them it pops; plus the HP it gives back to the side's balls and 200 for each it brings back, 110 for ice on an enemy
//! ball, 90 for raising the side's domes, 40 for each enemy ball it weakens, 30 for hitting the chord's ball and 40 for a
//! special.
//!
//! Friendly fire (FR2): an option that hurts a friend is dropped unless the enemy loses more than the side does.
//!
//! The highest value wins, with no dice on the target: among the options within 6 of the best the side takes the ball of
//! its chord, then the one with the least HP, then the nearest. Which of the ways at that ball it takes, of those within 6
//! of the best, the match's generator draws: once a decision, always.
//!
//! Where FR2 leaves no option at all, the shooter fires its normal attack at the nearest live enemy ball in its first
//! shape, weighed as usual. The same world, choices and generator always make the same decision.

use std::mem;

use bf_core::rng::Generator;
use serde::{Deserialize, Serialize};

use crate::Side;
use crate::flight;
use crate::geom::dist;
use crate::kit::{Form, Kit, Level, Special, Trick};
use crate::page::Owner;
use crate::record::Chord;
use crate::shot::{Planned, fire, ring_chord};
use crate::special::{SpecialCtx, fire_special, flight_of};
use crate::world::{Applied, StatusKind, World, apply};

/// What popping an enemy ball is worth, on top of the HP it took.
const POP: f64 = 150.0;
/// What ending the match is worth: no enemy ball left.
const KO: f64 = 1000.0;
/// What each HP a ball of the side loses costs.
const FRIENDLY: f64 = 1.0;
/// What popping a ball of the side costs.
const OWN_POP: f64 = 250.0;
/// What firing a special is worth, on top of what it does.
const SPECIAL: f64 = 40.0;
/// What bringing a popped ball of the side back is worth, on top of its HP.
const BACK_IN: f64 = 200.0;
/// What ice on an enemy ball is worth: the side shoots again.
const ICE: f64 = 110.0;
/// What raising the side's domes is worth, however many stand.
const DOMES: f64 = 90.0;
/// What each enemy ball that is weakened is worth.
const WEAKENED: f64 = 40.0;
/// What hitting the ball of the side's chord is worth, on top of the note that joins it.
const HUNT: f64 = 30.0;
/// How near the best value an option is as good: then the target decides, not the value.
const AS_GOOD: f64 = 6.0;
/// What the shooter does with its turn. Balls are their indices in [`World::balls`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Choice {
    /// Its normal attack at a ball's middle.
    Shot {
        /// The ball aimed at.
        target: usize,
        /// The shape of the fighter's flight.
        variant: u8,
    },
    /// Its special of `level`, aimed at a ball's middle.
    Special {
        /// Which of its specials.
        level: Level,
        /// The ball aimed at: for a special whose plan is the same wherever it is aimed (a wave, every ball, a swarm,
        /// a rewind), the first live enemy ball.
        target: usize,
        /// The shape of the special's flight ([`flight_of`]): 0 where it flies none.
        variant: u8,
    },
}

impl Choice {
    /// The ball it is aimed at.
    fn target(&self) -> usize {
        match *self {
            Choice::Shot { target, .. } | Choice::Special { target, .. } => target,
        }
    }
}

/// The shot the brain picks: what the shooter does, its plan and what it is worth.
#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
    /// What the shooter does.
    pub choice: Choice,
    /// Its plan, fired on the world as it stands, for [`apply`] to land.
    pub planned: Planned,
    /// Its value.
    pub value: f64,
}

/// What a side knows when its turn comes, besides the world.
#[derive(Clone, Copy, Debug)]
pub struct Turned<'a> {
    /// What the enemy did last.
    pub ctx: &'a SpecialCtx,
    /// The chord the side is on.
    pub chord: Option<Chord>,
}

/// Picks the shot of the ball `shooter` (its index in [`World::balls`]) of `side`, whose kit is `kit`, on `world` as it
/// stands (see the module's notes): from its normal attack and its specials of the levels in `avail`, their numbers
/// times `dmg` (the caller's multiplier, its power, handicap, scale, loudness and weakening in it). `rng` is the match's
/// generator, which draws once. The caller lands the decision's plan.
///
/// # Panics
/// When no enemy ball is left in the match.
#[allow(clippy::too_many_arguments)] // all a turn knows
pub fn decide(
    world: &World,
    side: Side,
    shooter: usize,
    kit: &Kit,
    avail: &[Level],
    dmg: f64,
    turned: &Turned<'_>,
    rng: &mut Generator,
) -> Decision {
    let brain = Brain {
        side,
        kit,
        avail,
        dmg,
        ctx: turned.ctx,
    };
    let (mut plans, mut weighed) = (Vec::new(), Vec::new());
    let mut scratch = world.clone();
    brain.options(world, shooter, |choice, mut planned| {
        ring_chord(world, &mut planned, turned.chord);
        let outcome = brain.weigh(world, &mut planned, &mut scratch);
        let hunts = (turned.chord).is_some_and(|c| planned.hits.iter().any(|h| h.ball == c.ball));
        weighed.push(Weighed {
            value: outcome.value + bonus(&choice) + if hunts { HUNT } else { 0.0 },
            kept: outcome.kept() && (outcome.does || !matches!(choice, Choice::Special { .. })),
            choice,
        });
        plans.push(planned);
    });
    let pick = take(world, shooter, &weighed, turned.chord, rng.random());
    // FR2 left nothing: the normal attack at the nearest enemy ball, in its first shape
    let shapes = usize::from(flight::variants(kit.attack.flight));
    let pick = pick.unwrap_or_else(|| nearest(world, shooter, &brain.enemies(world)) * shapes);
    let planned = plans.swap_remove(pick);
    let Weighed { choice, value, .. } = weighed.swap_remove(pick);
    Decision { choice, planned, value }
}

/// What a side weighs its shooters' options with: its side, its kit, the levels of the specials it may fire, the
/// damage multiplier and what the enemy did last.
struct Brain<'a> {
    side: Side,
    kit: &'a Kit,
    avail: &'a [Level],
    dmg: f64,
    ctx: &'a SpecialCtx,
}

impl Brain<'_> {
    /// Calls `each` with every option of the ball `shooter` on `world`, with its plan, in the options' order (see the
    /// module's notes).
    fn options(&self, world: &World, shooter: usize, mut each: impl FnMut(Choice, Planned)) {
        let kit = self.kit;
        let enemies = self.enemies(world);
        for &target in &enemies {
            for variant in 0..flight::variants(kit.attack.flight) {
                let planned = fire(world, shooter, &kit.attack, self.dmg, variant, middle(world, target));
                each(Choice::Shot { target, variant }, planned);
            }
        }
        for sp in kit.specials.iter().filter(|sp| self.avail.contains(&sp.level)) {
            let Some(fired) = fired_as(sp, self.ctx) else {
                continue;
            };
            let targets = if ignores_aim(fired) {
                &enemies[..enemies.len().min(1)]
            } else {
                &enemies[..]
            };
            let shapes = flight_of(kit, fired).map_or(1, flight::variants);
            for &target in targets {
                for variant in 0..shapes {
                    let aim = middle(world, target);
                    if let Some(planned) = fire_special(world, shooter, kit, sp, self.dmg, variant, aim, self.ctx) {
                        let level = sp.level;
                        each(Choice::Special { level, target, variant }, planned);
                    }
                }
            }
        }
    }

    /// What `planned` does, landed as the side's shot on `world`: on `scratch`, whose balls are set to `world`'s, with
    /// the plan's bites and writes set aside while it lands. They change the cover alone, and the cover changes nothing
    /// a plan is worth, so no copy of the cover is made or bitten for it.
    fn weigh(&self, world: &World, planned: &mut Planned, scratch: &mut World) -> Outcome {
        scratch.balls.clone_from(&world.balls);
        let (bites, writes) = (mem::take(&mut planned.bites), mem::take(&mut planned.writes));
        let owner = Owner {
            side: self.side,
            turn: 0,
        };
        let done = apply(scratch, planned, owner);
        (planned.bites, planned.writes) = (bites, writes);
        Outcome::of(world, scratch, &done, self.side)
    }

    /// The live balls of the other side on `world`, in their order.
    fn enemies(&self, world: &World) -> Vec<usize> {
        let balls = &world.balls;
        (0..balls.len())
            .filter(|&i| balls[i].side != self.side && balls[i].alive())
            .collect()
    }
}

/// What a plan did, landed by a side.
struct Outcome {
    /// The HP the enemy balls lost: the damage dealt them, and the damage the plan left on each to go off later, at
    /// most the HP it had left.
    enemy: f64,
    /// The HP the side's own balls lost, counted the same way.
    friendly: f64,
    /// Whether it took HP off the enemy or gave the side any back.
    does: bool,
    /// Its value but for a special's bonus and the hunt's.
    value: f64,
}

impl Outcome {
    /// What the plan did that, landed by `side` on `before`, made `after` and `done`.
    fn of(before: &World, after: &World, done: &Applied, side: Side) -> Outcome {
        let ours = |i: usize| before.balls[i].side == side;
        let (mut enemy, mut friendly) = (0.0, 0.0);
        for l in &done.landed {
            if ours(l.hit.ball) {
                friendly += l.dealt;
            } else {
                enemy += l.dealt;
            }
        }
        for (i, (was, is)) in before.balls.iter().zip(&after.balls).enumerate() {
            // what the plan left on the ball, after what was on it already
            let left: f64 = is.pending[was.pending.len()..].iter().map(|p| p.damage).sum();
            if left > 0.0 {
                let left = left.min(is.hp);
                if ours(i) {
                    friendly += left;
                } else {
                    enemy += left;
                }
            }
        }
        let own_pops = done.popped.iter().filter(|&&i| ours(i)).count() as f64;
        let pops = done.popped.len() as f64 - own_pops;
        let (mut given, mut states, mut domes) = (0.0, 0.0, 0.0);
        for &(i, what, _) in &done.status {
            match what {
                StatusKind::Healed(hp) if ours(i) => given += hp,
                StatusKind::Returned(hp) if ours(i) => given += hp + BACK_IN,
                StatusKind::Shield => domes = DOMES,
                StatusKind::Frozen if !ours(i) => states += ICE,
                StatusKind::Weakened if !ours(i) => states += WEAKENED,
                _ => {}
            }
        }
        let ko = if after.stands(side.other()) { 0.0 } else { KO };
        let value = enemy + POP * pops + ko - FRIENDLY * friendly - OWN_POP * own_pops + given + states + domes;
        Outcome {
            enemy,
            friendly,
            does: enemy > 0.0 || given > 0.0,
            value,
        }
    }

    /// Whether FR2 keeps the plan: it hurt no ball of the side, or the enemy lost more than the side.
    fn kept(&self) -> bool {
        self.friendly <= 0.0 || self.enemy > self.friendly
    }
}

/// An option as [`decide`] weighs it.
struct Weighed {
    /// What the shooter would do.
    choice: Choice,
    /// Its value.
    value: f64,
    /// Whether it may be taken: FR2 keeps it, and a special does something.
    kept: bool,
}

/// The most a kept option of `weighed` is worth.
fn most(weighed: &[Weighed]) -> f64 {
    (weighed.iter().filter(|o| o.kept))
        .map(|o| o.value)
        .fold(f64::NEG_INFINITY, f64::max)
}

/// The option the ball `shooter` takes of those kept: its index in `weighed`, `None` where none is kept. Of the options
/// within [`AS_GOOD`] of the best it picks the target (the chord's ball, then the one with the least HP, then the
/// nearest), and `draw`, 0 to 1, picks among the ways at it.
fn take(world: &World, shooter: usize, weighed: &[Weighed], chord: Option<Chord>, draw: f64) -> Option<usize> {
    let least = most(weighed) - AS_GOOD;
    let good: Vec<usize> = (0..weighed.len())
        .filter(|&k| weighed[k].kept && weighed[k].value >= least)
        .collect();
    let from = middle(world, shooter);
    let rank = |k: usize| {
        let target = weighed[k].choice.target();
        let hunted = chord.is_some_and(|c| c.ball == target);
        (
            !hunted,
            world.balls[target].hp,
            dist(from, middle(world, target)),
            target,
        )
    };
    let first = good.iter().map(|&k| rank(k)).min_by(|a, b| {
        (a.0.cmp(&b.0))
            .then(a.1.total_cmp(&b.1))
            .then(a.2.total_cmp(&b.2))
            .then(a.3.cmp(&b.3))
    })?;
    let ways: Vec<usize> = (good.into_iter())
        .filter(|&k| weighed[k].choice.target() == first.3)
        .collect();
    // a draw below 1 picks one of them
    Some(ways[((draw * ways.len() as f64) as usize).min(ways.len() - 1)])
}

/// The place in `enemies` of the ball nearest the ball `shooter`, middle to middle: the first where two are as near.
///
/// # Panics
/// When `enemies` is empty.
fn nearest(world: &World, shooter: usize, enemies: &[usize]) -> usize {
    let from = middle(world, shooter);
    (enemies.iter().enumerate())
        .map(|(k, &b)| (k, dist(from, middle(world, b))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(k, _)| k)
        .expect("a live enemy ball: the match is not over")
}

/// The special `sp` fires as: for a copy, the enemy's last special (`None` before the enemy has fired one); else
/// itself.
pub(crate) fn fired_as<'s>(sp: &'s Special, ctx: &SpecialCtx) -> Option<&'s Special> {
    match sp.trick {
        Some(Trick::Copy) => ctx.enemy_last,
        _ => Some(sp),
    }
}

/// Whether the special's plan is the same wherever it is aimed ([`fire_special`]), so it is fired once in each shape:
/// a wave, every ball and a swarm, which pick their own balls, and a rewind.
pub(crate) fn ignores_aim(sp: &Special) -> bool {
    matches!(sp.form, Form::Wave | Form::EveryBall | Form::Swarm) || sp.trick == Some(Trick::Rewind)
}

/// What an option is worth for being a special: [`SPECIAL`] for a special, else nothing.
fn bonus(choice: &Choice) -> f64 {
    if matches!(choice, Choice::Special { .. }) {
        SPECIAL
    } else {
        0.0
    }
}

/// Where the ball `i` floats: its middle.
fn middle(world: &World, i: usize) -> [f64; 2] {
    let b = &world.balls[i];
    [b.x, b.y]
}

#[cfg(test)]
mod tests;
