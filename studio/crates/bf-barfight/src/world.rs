//! The match as it stands between shots (design section 5): every ball where it floats, with its HP and what is on
//! it, and the cover as shots meet it. A shot is planned on it ([`crate::shot::fire`]), which changes nothing, and
//! then landed on it ([`apply`]), which also works out what a plan cannot know: what a dome throws back and what a pop
//! leaves over.

use serde::{Deserialize, Serialize};

use crate::Side;
use crate::geom::dist;
use crate::page::{CoverGrid, Owner};
use crate::record::HitKind;
use crate::shot::{LAST_SLOT, Planned, PlannedHit, facing};

/// What a dome throws back at the shooter: this share of what it took.
const THROWN_BACK: f64 = 0.5;
/// How many eighths after the last blow it took a dome throws back: a beat.
const BACK_AFTER: u8 = 2;
/// The least that is left over of a blow that pops a ball and still flies on, in HP.
const FLIES_ON: f64 = 15.0;

/// A ball as the match stands: where it floats (it stays there until a blow that bursts one of its glasses knocks it to
/// another place: [`crate::record::Knock`]), its HP and what is on it.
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
    /// Its HP now. At 0 it has popped and is out of the match, unless a rewind brings it back.
    pub hp: f64,
    /// Its HP at the start: its share of its side's 1000.
    pub hp0: f64,
    /// How many shells it still wears besides its own glass ([`shells`]).
    pub shells: u8,
    /// Whether a dome is over it, which takes all of the next shot's blows on it.
    pub shield: bool,
    /// Whether it is iced: its side loses its next turn.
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

/// Where each glass of a ball but its last is empty, shares of the HP it started with, with `balls` a side: alone it has
/// three, which hold a quarter, a third and the rest, so that the first one breaks early and the last one is a fight of its
/// own; of two each has two, a third and the rest; of three or four each has one. This is the one table of it: the rules
/// break the glasses by it, the drink, the notches on the mats and the size of a blow go by it.
pub fn glass_ends(balls: u8) -> &'static [f64] {
    const ALONE: [f64; 2] = [3.0 / 4.0, 5.0 / 12.0];
    const OF_TWO: [f64; 1] = [2.0 / 3.0];
    match balls {
        0 | 1 => &ALONE,
        2 => &OF_TWO,
        _ => &[],
    }
}

/// What the glass holds that a ball with `spare` more of them stands in, with `balls` a side: from which share of its HP up
/// to which.
pub fn glass(balls: u8, spare: usize) -> [f64; 2] {
    let ends = glass_ends(balls);
    let gone = ends.len().saturating_sub(spare);
    let top = gone.checked_sub(1).map_or(1.0, |i| ends[i]);
    [ends.get(gone).copied().unwrap_or(0.0), top]
}

/// How many shells a ball wears besides its own glass with `balls` a side: two alone, one of two, none of three or four.
/// They break as its HP pass [`glass_ends`].
pub fn shells(balls: u8) -> u8 {
    glass_ends(balls).len() as u8
}

/// Damage left on a ball to go off later: a sticky shot's or a trap's goes off at the next turn's aim, as
/// [`crate::play`] plays it.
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
    /// It was iced: its side loses its next turn, and the other shoots again.
    Frozen,
    /// It thawed: the turn its ice stole is over.
    Thawed,
    /// A dome went over it.
    Shield,
    /// Its dome took the shot's last blow on it and broke.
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
    /// One of its shells broke off: only with one or two balls a side ([`shells`]).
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

impl World {
    /// Whether `side` has a ball left in the match.
    pub fn stands(&self, side: Side) -> bool {
        self.balls.iter().any(|b| b.side == side && b.alive())
    }

    /// The live ball of `side` nearest the middle of the ball `from`, but for those in `past`, with how far their middles
    /// lie apart: the first in order where two are as near.
    pub(crate) fn nearest(&self, side: Side, from: usize, past: &[usize]) -> Option<(usize, f64)> {
        let at = [self.balls[from].x, self.balls[from].y];
        (self.balls.iter().enumerate())
            .filter(|&(i, b)| b.side == side && b.alive() && i != from && !past.contains(&i))
            .map(|(i, b)| (i, dist(at, [b.x, b.y])))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

/// A blow as it landed on a ball still in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landed {
    /// The blow: the plan's own, or one that landing the plan made ([`HitKind::FlyOn`], [`HitKind::ThrownBack`]).
    pub hit: PlannedHit,
    /// The ball whose blow it is: the shooter, or for a blow thrown back the ball whose dome threw it.
    pub by: usize,
    /// The HP it took off: 0 where a dome took it.
    pub dealt: f64,
    /// Whether a dome took it.
    pub shielded: bool,
    /// Whether it popped the ball.
    pub popped: bool,
}

/// What [`apply`] did to the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Applied {
    /// Every blow that reached a ball still in, in the order they landed. The one that leaves a side with no ball is the
    /// last.
    pub landed: Vec<Landed>,
    /// The balls that popped, each once, in the order they popped.
    pub popped: Vec<usize>,
    /// What it changed on balls besides damage, in the order it changed them, and the eighth of the hit bar each changed
    /// on: the domes it put up, a dome a shot broke (with its last blow there), each shell that broke, then what else it
    /// did to the balls it hit, with its first blow on each: what it froze, weakened and left damage on; and what it gave
    /// back, on the one.
    pub status: Vec<(usize, StatusKind, u8)>,
    /// The side it left with no ball, and on which eighth: the match is over.
    pub ko: Option<(Side, u8)>,
}

/// A dome that is taking a shot's blows: what they were worth so far.
struct Dome {
    ball: usize,
    took: f64,
}

/// Lands the plan `p` on the world, in this order:
///
/// 1. Its domes ([`StatusKind::Shield`] in its `status`) go up.
/// 2. Its hits, in slot order (in the plan's order within a slot). A dome takes every hit on its ball, whole; with the
///    last of them it breaks and throws one blow back at the shooter: half of what it took, a beat later. (A plan that
///    pierces goes through: the dome breaks and the hit lands.) Any other hit takes its damage off its ball, at most the
///    ball's HP; a ball at 0 pops, and later hits on it do nothing. What a hit that pops an enemy leaves over, from
///    [`FLIES_ON`] HP on, flies to the nearest other ball of that side, at any distance, and lands two beats later (one
///    beat from the fifth eighth on, never from the last two), as a hit like any other: it may fly on again. Nothing
///    flies on of what goes off at an aim ([`HitKind::GoesOff`] in the plan). A hit that leaves a side with no ball ends
///    the match: nothing lands after it.
/// 3. Its other statuses, in its order: [`StatusKind::Frozen`] ices the ball and [`StatusKind::Weakened`] weakens it,
///    unless a dome took its hits; [`StatusKind::Healed`] gives a ball still in HP back, up to its `hp0`, and
///    [`StatusKind::Returned`] brings a popped one back with them. No plan sets the rest.
/// 4. Its bites open the cover; then its writes are written, the
///    owner's own, filling holes: a plan's shots never bite the cover it writes.
/// 5. Each of its pendings goes onto its ball, from `owner`'s turn, unless a dome took its hits or it popped.
pub fn apply(world: &mut World, p: &Planned, owner: Owner) -> Applied {
    let mut done = Applied::default();
    for &(i, what) in &p.status {
        let ball = &mut world.balls[i];
        if what == StatusKind::Shield && ball.alive() && !ball.shield {
            ball.shield = true;
            done.status.push((i, what, 0));
        }
    }
    // the balls whose dome took the hits, onto which nothing hostile of this plan goes: no ice, weakening or pending
    let mut shielded = Vec::new();
    land_hits(world, p, &mut done, &mut shielded);
    let first = |done: &Applied, i: usize| {
        (done.landed.iter())
            .find(|l| l.hit.ball == i && !l.shielded)
            .map_or(0, |l| l.hit.slot)
    };
    let over = done.ko.is_some();
    for &(i, what) in &p.status {
        let ball = &mut world.balls[i];
        let hostile = matches!(what, StatusKind::Frozen | StatusKind::Weakened);
        if hostile && (over || !ball.alive() || shielded.contains(&i)) {
            continue;
        }
        // what changed the ball, if anything did
        let changed = match what {
            StatusKind::Frozen => (!std::mem::replace(&mut ball.frozen, true)).then_some(what),
            StatusKind::Weakened => (!std::mem::replace(&mut ball.weakened, true)).then_some(what),
            StatusKind::Healed(h) if ball.alive() => {
                let hp = (ball.hp + h).min(ball.hp0);
                let given = hp - ball.hp;
                ball.hp = hp;
                (given > 0.0).then_some(StatusKind::Healed(given))
            }
            StatusKind::Returned(h) if !ball.alive() && h > 0.0 => {
                ball.hp = h.min(ball.hp0);
                (ball.shield, ball.frozen, ball.weakened) = (false, false, false);
                Some(StatusKind::Returned(ball.hp))
            }
            // the domes went up before the hits; no plan sets the rest
            _ => None,
        };
        if let Some(what) = changed {
            let slot = if hostile { first(&done, i) } else { 0 };
            done.status.push((i, what, slot));
        }
    }
    for b in &p.bites {
        world.cover.bite(b.x, b.y, b.r);
    }
    for piece in &p.writes {
        world.cover.write(piece, Some(owner.side));
    }
    for &(i, pending) in &p.pending {
        let ball = &mut world.balls[i];
        if ball.alive() && !over && !shielded.contains(&i) {
            ball.pending.push(Pending {
                from_turn: owner.turn,
                ..pending
            });
            let slot = first(&done, i);
            done.status.push((i, StatusKind::Pending, slot));
        }
    }
    done
}

/// Lands the hits of `p` (step 2 of [`apply`]'s notes) into `done`; `shielded` gets the balls whose dome took them.
fn land_hits(world: &mut World, p: &Planned, done: &mut Applied, shielded: &mut Vec<usize>) {
    let shooters = world.balls[p.by].side;
    let goes_off = p.hits.iter().any(|h| h.kind == HitKind::GoesOff);
    let mut queue: Vec<(PlannedHit, usize)> = p.hits.iter().map(|&h| (h, p.by)).collect();
    // a stable sort keeps the plan's order within a slot
    queue.sort_by_key(|(h, _)| h.slot);
    let mut domes: Vec<Dome> = Vec::new();
    let mut k = 0;
    while let Some(&(hit, by)) = queue.get(k) {
        k += 1;
        let i = hit.ball;
        if !world.balls[i].alive() {
            continue;
        }
        if world.balls[i].shield && !p.pierces {
            let took = match domes.iter_mut().find(|d| d.ball == i) {
                Some(dome) => {
                    dome.took += hit.damage;
                    dome.took
                }
                None => {
                    domes.push(Dome {
                        ball: i,
                        took: hit.damage,
                    });
                    hit.damage
                }
            };
            done.landed.push(Landed {
                hit,
                by,
                dealt: 0.0,
                shielded: true,
                popped: false,
            });
            if !queue[k..].iter().any(|(h, _)| h.ball == i) {
                world.balls[i].shield = false;
                done.status.push((i, StatusKind::ShieldBroken, hit.slot));
                shielded.push(i);
                if by == p.by && p.by != i {
                    let back = thrown_back(world, p.by, i, took * THROWN_BACK, hit.slot);
                    insert(&mut queue, k, (back, i));
                }
            }
            continue;
        }
        if std::mem::replace(&mut world.balls[i].shield, false) {
            done.status.push((i, StatusKind::ShieldBroken, hit.slot));
        }
        let per_side = world.balls.len() / 2;
        let ball = &mut world.balls[i];
        let dealt = hit.damage.min(ball.hp);
        ball.hp -= dealt;
        let popped = !ball.alive();
        done.landed.push(Landed {
            hit,
            by,
            dealt,
            shielded: false,
            popped,
        });
        // a shell breaks where the HP pass the share of `hp0` its glass is empty at
        while !popped && ball.shells > 0 && ball.hp <= ball.hp0 * glass(per_side as u8, ball.shells.into())[0] {
            ball.shells -= 1;
            done.status.push((i, StatusKind::Shell, hit.slot));
        }
        if !popped {
            continue;
        }
        done.popped.push(i);
        let side = world.balls[i].side;
        if !world.stands(side) {
            done.ko = Some((side, hit.slot));
            return;
        }
        let left = hit.damage - dealt;
        if goes_off || side == shooters || left < FLIES_ON {
            continue;
        }
        // the beat after a pop stays silent
        let slot = match hit.slot {
            0..=3 => hit.slot + 4,
            4 | 5 => hit.slot + 2,
            _ => continue,
        };
        if let Some((next, _)) = world.nearest(side, i, &[]) {
            let from = [world.balls[i].x, world.balls[i].y];
            let [x, y] = facing([world.balls[next].x, world.balls[next].y], from);
            let on = PlannedHit {
                slot,
                ball: next,
                damage: left,
                x,
                y,
                kind: HitKind::FlyOn(i),
            };
            insert(&mut queue, k, (on, by));
        }
    }
}

/// The blow of `damage` the dome over the ball `dome` throws back at the ball `shooter` after its last on `slot`.
fn thrown_back(world: &World, shooter: usize, dome: usize, damage: f64, slot: u8) -> PlannedHit {
    let (to, from) = (&world.balls[shooter], &world.balls[dome]);
    let [x, y] = facing([to.x, to.y], [from.x, from.y]);
    PlannedHit {
        slot: (slot + BACK_AFTER).min(LAST_SLOT),
        ball: shooter,
        damage,
        x,
        y,
        kind: HitKind::ThrownBack,
    }
}

/// Puts `blow` into `queue`, whose blows before `from` have landed: after the others of its slot.
fn insert(queue: &mut Vec<(PlannedHit, usize)>, from: usize, blow: (PlannedHit, usize)) {
    let at = from + queue[from..].iter().take_while(|(h, _)| h.slot <= blow.0.slot).count();
    queue.insert(at, blow);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{OWNER, SHOOTER, duel, head};

    /// A hit of `damage` on `ball` on `slot`, at its middle.
    fn hit(slot: u8, ball: usize, damage: f64) -> PlannedHit {
        PlannedHit {
            slot,
            ball,
            damage,
            x: 0.0,
            y: 0.0,
            kind: HitKind::Own,
        }
    }

    /// A plan of the ball 0's with `hits`.
    fn plan(hits: &[PlannedHit]) -> Planned {
        Planned {
            hits: hits.to_vec(),
            ..Planned::default()
        }
    }

    /// The blows as (slot, ball, HP taken, kind).
    fn landed(done: &Applied) -> Vec<(u8, usize, f64, HitKind)> {
        (done.landed.iter())
            .map(|l| (l.hit.slot, l.hit.ball, l.dealt, l.hit.kind))
            .collect()
    }

    /// A dome takes every blow of the shot on its ball, whole, keeps its ice and its bomb off it, breaks with the last and
    /// throws one blow back at the shooter a beat later: half of all it took, from the ball under it. A shot that pierces
    /// breaks it and lands.
    #[test]
    fn a_dome_takes_the_whole_shot_and_throws_half_back() {
        let mut w = duel(&[[400.0, 321.0], [600.0, 321.0]], &[]);
        w.balls[1].shield = true;
        let mut p = plan(&[hit(0, 1, 60.0), hit(1, 2, 10.0), hit(2, 1, 100.0)]);
        p.status = vec![(1, StatusKind::Frozen)];
        p.pending = vec![(
            1,
            Pending {
                damage: 95.0,
                by: 0,
                from_turn: 0,
            },
        )];
        let mut through = w.clone();
        let done = apply(&mut w, &p, OWNER);
        let own = HitKind::Own;
        assert_eq!(
            landed(&done),
            [
                (0, 1, 0.0, own),
                (1, 2, 10.0, own),
                (2, 1, 0.0, own),
                (4, 0, 80.0, HitKind::ThrownBack)
            ]
        );
        assert_eq!((done.landed[3].by, done.landed[3].shielded), (1, false));
        assert_eq!(done.status, [(1, StatusKind::ShieldBroken, 2)]);
        let ball = &w.balls[1];
        assert!(!ball.shield && !ball.frozen && ball.pending.is_empty() && ball.hp == 333.0);
        assert_eq!(w.balls[0].hp, 253.0);

        p.pierces = true;
        let done = apply(&mut through, &p, OWNER);
        assert_eq!((through.balls[1].hp, through.balls[0].hp), (173.0, 333.0));
        assert_eq!(done.status[0], (1, StatusKind::ShieldBroken, 0));
        assert!(through.balls[1].frozen && through.balls[1].pending.len() == 1);
    }

    /// What a blow that pops a ball leaves over, from 15 HP on, flies to the nearest other ball of its side two beats
    /// later, however far; from the fifth eighth on a beat later, and nothing after a pop on the last beat. It flies on again
    /// where it pops that one too.
    #[test]
    fn what_a_pop_leaves_over_flies_on() {
        let start = duel(&[[400.0, 321.0], [600.0, 321.0], [700.0, 60.0]], &[]);
        let after = |hp: [f64; 3], slot: u8, damage: f64| {
            let mut w = start.clone();
            for (b, hp) in w.balls[1..].iter_mut().zip(hp) {
                b.hp = hp;
            }
            landed(&apply(&mut w, &plan(&[hit(slot, 1, damage)]), OWNER))[1..].to_vec()
        };
        let on = HitKind::FlyOn;
        assert_eq!(after([50.0, 300.0, 300.0], 0, 130.0), [(4, 2, 80.0, on(1))]);
        assert_eq!(
            after([50.0, 20.0, 300.0], 0, 130.0),
            [(4, 2, 20.0, on(1)), (6, 3, 60.0, on(2))]
        );
        assert_eq!(after([50.0, 300.0, 300.0], 5, 130.0), [(7, 2, 80.0, on(1))]);
        assert_eq!(after([50.0, 300.0, 300.0], 6, 130.0), []);
        assert_eq!(after([50.0, 300.0, 300.0], 0, 64.0), []);
    }

    /// The hit that leaves a side with no ball ends the match: nothing lands after it, on its eighth neither. It may be the
    /// shooter's own, by a dome.
    #[test]
    fn the_last_ball_ends_it() {
        let mut w = duel(&[[400.0, 321.0]], &[]);
        w.balls[1].hp = 100.0;
        let done = apply(
            &mut w.clone(),
            &plan(&[hit(1, 1, 130.0), hit(1, 0, 5.0), hit(3, 1, 9.0)]),
            OWNER,
        );
        assert_eq!(
            (done.ko, done.landed.len(), &done.popped[..]),
            (Some((Side::B, 1)), 1, &[1][..])
        );
        w.balls[1].shield = true;
        w.balls[0].hp = 40.0;
        let done = apply(&mut w, &plan(&[hit(0, 1, 130.0)]), OWNER);
        assert_eq!((done.ko, done.landed[1].hit.damage), (Some((Side::A, 2)), 65.0));
    }

    /// One or two balls a side wear shells: two alone, one of two. One breaks as each glass is empty ([`glass_ends`]), two at
    /// once where a blow takes the ball past both. The glasses hold all of the HP between them, the last the most.
    #[test]
    fn shells_break_as_a_glass_is_empty() {
        assert_eq!([1, 2, 3, 4].map(shells), [2, 1, 0, 0]);
        for balls in 1..=4 {
            let all: Vec<[f64; 2]> = (0..=shells(balls).into())
                .rev()
                .map(|spare| glass(balls, spare))
                .collect();
            assert!(all[0][1] == 1.0 && all[all.len() - 1][0] == 0.0, "{all:?}");
            assert!(all.windows(2).all(|w| w[0][0] == w[1][1]), "{all:?}");
            assert!(all.windows(2).all(|w| w[0][1] - w[0][0] < w[1][1] - w[1][0]), "{all:?}");
        }
        let mut w = duel(&[[400.0, 321.0]], &[]);
        let b = &mut w.balls[1];
        (b.hp, b.hp0, b.shells) = (1000.0, 1000.0, 2);
        let shells_in = |done: &Applied| done.status.iter().filter(|s| s.1 == StatusKind::Shell).count();
        let mut hard = w.clone();
        for (damage, broke, left) in [(240.0, 0, 2), (20.0, 1, 1), (310.0, 0, 1), (20.0, 1, 0), (400.0, 0, 0)] {
            let done = apply(&mut w, &plan(&[hit(0, 1, damage)]), OWNER);
            assert_eq!((shells_in(&done), w.balls[1].shells), (broke, left), "{damage}");
        }
        assert_eq!(shells_in(&apply(&mut hard, &plan(&[hit(2, 1, 600.0)]), OWNER)), 2);
    }

    /// The states a plan sets: domes go up before the hits land; what it gives back goes up to what the ball started with,
    /// and brings a popped ball back; ice, weakness and what is left to go off go on the balls it hit, once, on the eighth of
    /// its first blow there. Its bites open the cover, its writes are its own side's.
    #[test]
    fn what_else_a_plan_does() {
        let mut w = duel(&[[400.0, 321.0], [600.0, 321.0]], &[head(300.0, 321.0, 0.6)]);
        (w.balls[1].hp, w.balls[2].hp) = (300.0, 0.0);
        let mut p = plan(&[hit(1, 0, 20.0), hit(3, 0, 20.0)]);
        p.by = 1;
        p.status = vec![
            (1, StatusKind::Shield),
            (0, StatusKind::Frozen),
            (0, StatusKind::Weakened),
            (1, StatusKind::Healed(100.0)),
            (2, StatusKind::Returned(120.0)),
        ];
        p.bites = vec![crate::shot::PlannedBite {
            slot: 0,
            x: 300.0,
            y: 321.0,
            r: 30.0,
            on_way: None,
        }];
        p.writes = vec![head(500.0, 100.0, 0.6)];
        let theirs = Owner { side: Side::B, turn: 3 };
        let done = apply(&mut w, &p, theirs);
        assert_eq!(
            done.status,
            [
                (1, StatusKind::Shield, 0),
                (0, StatusKind::Frozen, 1),
                (0, StatusKind::Weakened, 1),
                (1, StatusKind::Healed(33.0), 0),
                (2, StatusKind::Returned(120.0), 0),
            ]
        );
        assert_eq!((w.balls[2].hp, w.balls[1].hp, w.balls[1].shield), (120.0, 333.0, true));
        assert!(!w.cover.solid(300.0, 321.0));
        assert!(w.cover.solid_for(Side::A, 500.0, 100.0) && !w.cover.solid_for(Side::B, 500.0, 100.0));
        // the same again changes nothing that is so already
        let again = apply(&mut w, &p, theirs);
        assert!(again.status.is_empty(), "{:?}", again.status);
    }

    /// The nearest ball of a side to another, but for those left out.
    #[test]
    fn the_nearest_of_a_side() {
        let mut w = duel(&[[400.0, 321.0], [600.0, 321.0], [410.0, 321.0]], &[]);
        assert_eq!(w.nearest(Side::B, 0, &[]).map(|n| n.0), Some(1));
        assert_eq!(w.nearest(Side::B, 1, &[]), Some((3, 10.0)));
        assert_eq!(w.nearest(Side::B, 1, &[3]).map(|n| n.0), Some(2));
        w.balls[1].hp = 0.0;
        assert_eq!(w.nearest(Side::B, 0, &[]), Some((3, 410.0 - SHOOTER[0])));
        assert_eq!(w.nearest(Side::A, 0, &[]), None);
    }
}
