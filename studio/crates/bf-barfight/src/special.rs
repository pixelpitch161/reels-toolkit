//! What a special does (design section 5.6, Appendix B): [`fire_special`] plans one of a fighter's three specials,
//! each in one of 17 forms, as [`crate::shot::fire`] plans its normal attack: what it would do on the eighths of the
//! turn's hit bar, changing nothing, for [`crate::world::apply`] to land. A team brain weighs many plans on copies of
//! the world, so `fire_special` is pure and cheap.
//!
//! Every number is a share of D, a plain hit's 130, times the special's `power` (1.25 for the low special, 1.0 for
//! LV2 and LV3) and the caller's `dmg`. A special's shots fly the fighter's own flight, in the caller's shape, toward
//! the aim (a ball's middle or a point of cover), unless its form flies otherwise, and walk their way as a normal shot
//! does: a shot touches a ball within [`BALL_R`] of its middle, never the shooter's nor a popped ball's, a friend
//! like an enemy; cover stops it, and it bites 12 there, unless the special ignores cover: then its shots pass cover,
//! biting nothing. By form:
//!
//! - Two shots: two shots of 0.9 D down one way, on beats one and two (the eighths 0 and 2).
//! - Three shots: three of 0.7 D, one a beat (0, 2 and 4).
//! - Many shots: `count` shots of 0.35 D, one a beat for four or fewer, one an eighth for more.
//! - Big ring: a shot that goes off where it first touches something, around the middle of the ball it hit or the
//!   point of cover it met: every ball but the shooter whose edge is within 100 takes 1.7 D at the middle, falling to
//!   half at 100, and it bites 30 at the middle.
//! - Beam: straight from the rim through the aim to the page's edge, through balls and cover: every ball on it takes
//!   1.3 D on the one, and it bites 12 every 6 along its line.
//! - Wave: every live enemy ball, the nearest the page's middle line (x 360) first, one an eighth: 1.0 D, but half
//!   where cover lies on the level way from the middle line to the ball's middle.
//! - Every ball: from above, every live enemy ball, the nearest the shooter first, one an eighth: 0.9 D.
//! - Crash: from above, on the ball at the aim (or on the aim, where no ball is): 2.0 D, and 0.5 D to every other ball
//!   but the shooter whose edge is within 50.
//! - Giant: one shot of 2.1 D, which bites 24 where cover stops it.
//! - Fan: five straight shots from the rim, on the aim and 16 and 32 degrees to either side, each to the page's edge,
//!   all on the one: 0.55 D each.
//! - Swarm: a shot at each of up to `count` live enemy balls, the nearest the shooter first, one an eighth: 0.85 D.
//! - Chain: 1.0 D to the ball the shot hits, then jumps, straight and through cover, each to the nearest live enemy
//!   ball within 220 of the last ball that the chain has not hit, 0.85 of the hit before, one an eighth, until none is
//!   in reach.
//! - Trap: 0.5 D now, and 1.3 D left on the ball to go off at the next turn's aim.
//! - Freeze: 0.9 D, and the ball skips its next turn.
//! - Shield: a dome over every live ball of the side, then the fighter's normal attack.
//! - Cover: a note head (size 0.7) written 60 in front of every live ball of the side, toward the enemy but never past
//!   the middle line, then the normal attack, on the page as it was before the notes: the new wall never blocks its
//!   own shot, and as landing bites before it writes, the shot never bites it.
//! - Trick, by its kind: a copy fires the enemy's last special as the fighter's own; a rewind gives each live ball of
//!   the side back what it lost in the enemy's last turn, but at most what it is short of its starting HP, so the plan
//!   says what each ball gets; a shrink is a shot of 1.0 D; a slip-through flies straight through every ball but the
//!   aimed one and through cover, for 1.4 D; lights-out flies the homing flight through cover, for 1.6 D.
//!
//! A crash, big ring or freeze of `count` n above 1 lands its damage on its ball in n hits of the damage / n * 1.15,
//! on the eighths from the one, and its splash, ring or freeze once, with the first. Where cover stops a shot, each
//! of its hits there is a bite. Each ball a special that weakens hits shoots weaker in its next turn. A dome that
//! takes a special's hit keeps the rest of what the special does against its ball off it ([`crate::world::apply`]):
//! a freeze, a weaken, a trap's damage left for later. The shield and the cover fire the normal attack at `dmg` times
//! the special's power. Every special leaves its mark where it struck (design 5.6, SV2): on each ball or point of
//! cover it hit (radius 16), on a blast's middle (the blast's radius), every 40 along a beam (radius 10), on each
//! ball a rewind heals.

use bf_core::dmath;

use crate::Side;
use crate::flight::{self, Path};
use crate::geom::{add, dist, left_of, room, scale, sub, unit};
use crate::kit::{Attack, Flight, Form, Kit, Special, Trick};
use crate::page::{BALL_R, CELL, CoverPiece, PAGE_W, PieceKind};
use crate::record::HitKind;
use crate::shot::{
    BITE_R, BLAST_EDGE, Contact, LAST_SLOT, NEAR, Planned, PlannedMark, Rule, SEVERAL, Shot, Start, Touch, Trace,
    facing, fire, jump, lengths, share, spot, walk,
};
use crate::world::{BallState, Pending, StatusKind, World};

/// D: a plain hit's damage at the reference, which every form's numbers are shares of.
const D: f64 = 130.0;
/// Two shots: each shot's share of D.
const TWO_SHOTS: f64 = 0.9;
/// Three shots: each shot's share of D.
const THREE_SHOTS: f64 = 0.7;
/// Many shots: each shot's share of D.
const MANY_SHOTS: f64 = 0.35;
/// Many shots up to this many go one a beat; more go one an eighth.
const ONE_A_BEAT: u8 = 4;
/// A big ring: its share of D at its middle.
const BIG_RING: f64 = 1.7;
/// A big ring's radius.
const RING_R: f64 = 100.0;
/// The hole a big ring bites at its middle: its radius.
const RING_BITE: f64 = 30.0;
/// A beam: its share of D.
const BEAM: f64 = 1.3;
/// How far apart along its line a beam bites.
const BEAM_BITES: f64 = 6.0;
/// How far apart along its line a beam leaves its marks.
const BEAM_MARKS: f64 = 40.0;
/// A beam's marks: their radius.
const BEAM_MARK_R: f64 = 10.0;
/// A wave: its share of D.
const WAVE: f64 = 1.0;
/// What a wave keeps of its damage on a ball behind cover.
const SOFTENED: f64 = 0.5;
/// The page's middle line, across: the line a wave sweeps out from, and that cover is never written past.
const MIDDLE: f64 = PAGE_W / 2.0;
/// Every ball: its share of D on each ball.
const EVERY_BALL: f64 = 0.9;
/// A crash: its share of D on its ball.
const CRASH: f64 = 2.0;
/// A crash's splash: its share of D on each ball it reaches.
const SPLASH: f64 = 0.5;
/// How far from a crash's middle its splash reaches a ball's edge.
const SPLASH_R: f64 = 50.0;
/// A giant: its share of D.
const GIANT: f64 = 2.1;
/// The hole a giant bites where cover stops it: its radius.
const GIANT_BITE: f64 = 24.0;
/// A fan: each shot's share of D.
const FAN: f64 = 0.55;
/// A fan's shots: each one's turn off the way to the aim, in degrees, to the left where positive (up, for a shot
/// going right).
const FAN_TURNS: [f64; 5] = [-32.0, -16.0, 0.0, 16.0, 32.0];
/// A swarm: each shot's share of D.
const SWARM: f64 = 0.85;
/// A chain: its share of D on the ball its shot hits.
const CHAIN: f64 = 1.0;
/// How far a chain jumps, middle to middle.
const CHAIN_REACH: f64 = 220.0;
/// A chain's falloff: each jump takes this share of the hit before.
const CHAIN_ON: f64 = 0.85;
/// A trap: its share of D now.
const TRAP_NOW: f64 = 0.5;
/// A trap: its share of D left on the ball, to go off later.
const TRAP_LATER: f64 = 1.3;
/// A freeze: its share of D.
const FREEZE: f64 = 0.9;
/// The note heads a cover special writes: their size.
const WALL_SIZE: f64 = 0.7;
/// How far in front of each ball of its side a cover special writes its note, toward the enemy.
const WALL_GAP: f64 = 60.0;
/// A shrink: its share of D.
const SHRINK: f64 = 1.0;
/// A slip-through: its share of D.
const SLIP_THROUGH: f64 = 1.4;
/// Lights-out: its share of D.
const LIGHTS_OUT: f64 = 1.6;
/// The mark a special leaves on each ball or point of cover it hit: its radius.
const MARK_R: f64 = 16.0;

/// What a special may work on besides the world: what the enemy did last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpecialCtx {
    /// The enemy's last special, which a copy fires back; `None` before the enemy has fired one.
    pub enemy_last: Option<&'static Special>,
    /// What the enemy's last turn took off balls: a ball (its index in [`World::balls`]) and the HP it lost, as often
    /// as it lost some. A rewind gives the shooter's side back what it lost.
    pub lost_last_enemy_turn: Vec<(usize, f64)>,
}

/// Plans the special `sp` of the ball `shooter` (its index in [`World::balls`]), whose kit is `kit`, aimed at `aim` in
/// the shape `variant` of its flight, its numbers multiplied by `dmg`, with `ctx` what the enemy did last (see the
/// module's notes). `None` where a trick has nothing to work on: a copy with no enemy special yet, or with only a copy
/// to copy; a rewind with nothing to give back (no ball of the side that lost HP in the enemy's last turn is short of
/// its starting HP).
#[allow(clippy::too_many_arguments)] // the plan's signature: the brain fires a special as it fires a shot
pub fn fire_special(
    world: &World,
    shooter: usize,
    kit: &Kit,
    sp: &Special,
    dmg: f64,
    variant: u8,
    aim: [f64; 2],
    ctx: &SpecialCtx,
) -> Option<Planned> {
    let mut s = Strike::new(world, shooter, kit, sp, dmg, variant);
    let (own, n) = (kit.attack.flight, sp.count.max(1));
    match (sp.form, sp.trick) {
        (Form::TwoShots, _) => s.shots(aim, TWO_SHOTS, [0, 2]),
        (Form::ThreeShots, _) => s.shots(aim, THREE_SHOTS, [0, 2, 4]),
        (Form::ManyShots, _) => {
            let step = if n <= ONE_A_BEAT { 2 } else { 1 };
            s.shots(aim, MANY_SHOTS, (0..n).map(|k| k.saturating_mul(step)));
        }
        (Form::BigRing, _) => s.big_ring(aim, n),
        (Form::Beam, _) => s.beam(aim),
        (Form::Wave, _) => s.wave(),
        (Form::EveryBall, _) => s.every_ball(),
        (Form::Crash, _) => s.crash(aim, n),
        (Form::Giant, _) => {
            s.one(own, aim, GIANT, 1, GIANT_BITE);
        }
        (Form::Fan, _) => s.fan(aim),
        (Form::Swarm, _) => s.swarm(n),
        (Form::Chain, _) => {
            if let Some(b) = s.one(own, aim, CHAIN, 1, BITE_R) {
                s.jumps(b);
            }
        }
        (Form::Trap, _) => {
            if let Some(b) = s.one(own, aim, TRAP_NOW, 1, BITE_R) {
                let later = Pending {
                    damage: TRAP_LATER * s.unit,
                    by: shooter,
                    from_turn: 0,
                };
                s.shot.plan.pending.push((b, later));
            }
        }
        (Form::Freeze, _) => {
            if let Some(b) = s.one(own, aim, FREEZE, n, BITE_R) {
                s.shot.plan.status.push((b, StatusKind::Frozen));
            }
        }
        (Form::Shield, _) => s.shield(&kit.attack, dmg * sp.power, aim),
        (Form::Cover, _) => s.cover(&kit.attack, dmg * sp.power, aim),
        (Form::Trick, Some(Trick::Copy)) => {
            let copied = ctx.enemy_last.filter(|last| last.trick != Some(Trick::Copy))?;
            return fire_special(world, shooter, kit, copied, dmg, variant, aim, ctx);
        }
        (Form::Trick, Some(Trick::Rewind)) => s.rewind(&ctx.lost_last_enemy_turn)?,
        (Form::Trick, Some(Trick::Shrink)) => {
            s.one(own, aim, SHRINK, 1, BITE_R);
        }
        (Form::Trick, Some(Trick::SlipThrough)) => s.slip_through(aim),
        (Form::Trick, Some(Trick::LightsOut)) => {
            s.one(Flight::Homing, aim, LIGHTS_OUT, 1, BITE_R);
        }
        // a trick of no kind bends no rule (every kit's trick has one)
        (Form::Trick, None) => return None,
    }
    Some(s.finish(sp.weaken))
}

/// The flight the shots of the special `sp` fly for a fighter whose kit is `kit`, the flight whose shapes
/// ([`flight::variants`]) a team brain tries: the fighter's own for the forms that fly it (two, three and many shots, a
/// big ring, a giant, a swarm, a chain, a trap, a freeze, a shrink, and the normal attack a shield or a cover fires);
/// straight for a beam, a fan and a slip-through; homing for lights-out. `None` for a form whose blows fly no path (a
/// wave, every ball, a crash, a rewind) and for a copy, which flies the special it copies, fired as the fighter's own:
/// ask for that one.
pub fn flight_of(kit: &Kit, sp: &Special) -> Option<Flight> {
    let own = Some(kit.attack.flight);
    match sp.form {
        Form::TwoShots
        | Form::ThreeShots
        | Form::ManyShots
        | Form::BigRing
        | Form::Giant
        | Form::Swarm
        | Form::Chain
        | Form::Trap
        | Form::Freeze
        | Form::Shield
        | Form::Cover => own,
        Form::Beam | Form::Fan => Some(Flight::Straight),
        Form::Wave | Form::EveryBall | Form::Crash => None,
        Form::Trick => match sp.trick {
            Some(Trick::Shrink) => own,
            Some(Trick::SlipThrough) => Some(Flight::Straight),
            Some(Trick::LightsOut) => Some(Flight::Homing),
            Some(Trick::Copy | Trick::Rewind) | None => None,
        },
    }
}

/// A special being planned: the shot it builds its plan in, the fighter's own flight and the shape picked, whether
/// its shots pass cover, and D times its power and the caller's `dmg`.
struct Strike<'w> {
    shot: Shot<'w>,
    flight: Flight,
    variant: u8,
    passes_cover: bool,
    unit: f64,
}

impl<'w> Strike<'w> {
    /// The special `sp` of the ball `shooter`, whose kit is `kit`, in the shape `variant`, its numbers multiplied by
    /// `dmg`, planning nothing yet.
    fn new(world: &'w World, shooter: usize, kit: &Kit, sp: &Special, dmg: f64, variant: u8) -> Strike<'w> {
        Strike {
            shot: Shot::new(world, shooter, dmg),
            flight: kit.attack.flight,
            variant,
            passes_cover: sp.ignore_cover,
            unit: D * sp.power * dmg,
        }
    }

    /// How its shots walk: on through balls where `through_balls`, else stopped by the first; on through cover where
    /// it passes cover (a walk that digs goes on through cover, listing where a dig would bite, and a special bites
    /// none of it), else stopped by it.
    fn rule(&self, through_balls: bool) -> Rule {
        Rule {
            through_balls,
            digs: self.passes_cover,
        }
    }

    /// A shot's way: `flight` in the caller's shape from the shooter toward `to`, walked to what stops it (a ball, or
    /// cover where it does not pass cover) and cut there; with what it touched first, and where.
    fn fly(&self, flight: Flight, to: [f64; 2]) -> (Path, Option<(Touch, [f64; 2])>) {
        let from = self.shot.spot(self.shot.shooter);
        let mut path = flight::path(flight, self.variant, from, to);
        let walk = walk(self.shot.world, &path.pts, &[self.shot.shooter], self.rule(false));
        path.pts.truncate(walk.end + 1);
        path.back_from = path.back_from.filter(|&k| k <= walk.end);
        let first = walk.contacts.first().map(|c| (c.what, path.pts[c.at]));
        (path, first)
    }

    /// Lands a shot on `slot` on what it touched: `damage` on a ball, or a bite of `bite` on cover; and its mark there.
    fn land(&mut self, slot: u8, (what, at): (Touch, [f64; 2]), damage: f64, bite: f64) {
        match what {
            Touch::Ball(b) => self.shot.hit(HitKind::Own, slot, b, damage, at),
            Touch::Cover => self.shot.bite(slot, at, bite),
        }
        self.mark(slot, at, MARK_R);
    }

    /// A trace of `flight` along `path` from the shooter, with a contact at its end on `slot` where the way touched
    /// something.
    fn trace(&mut self, flight: Flight, path: Path, slot: Option<u8>) {
        let contacts = slot.map(|slot| vec![(1.0, slot)]).unwrap_or_default();
        self.shot.plan.traces.push(Trace {
            flight,
            path,
            contacts,
            from: None,
        });
    }

    /// Leaves a mark of radius `r` at `at` on `slot`; where the same mark is left already, it keeps the earlier slot.
    fn mark(&mut self, slot: u8, [x, y]: [f64; 2], r: f64) {
        let marks = &mut self.shot.plan.marks;
        match marks.iter_mut().find(|m| (m.x, m.y, m.r) == (x, y, r)) {
            Some(m) => m.slot = m.slot.min(slot),
            None => marks.push(PlannedMark { slot, x, y, r }),
        }
    }

    /// Shots of `share` D down the one way of the fighter's own flight to the aim, one landing on each of `slots`,
    /// each with its trace.
    fn shots(&mut self, aim: [f64; 2], share: f64, slots: impl IntoIterator<Item = u8>) {
        let (path, touch) = self.fly(self.flight, aim);
        for slot in slots {
            let slot = slot.min(LAST_SLOT);
            if let Some(touch) = touch {
                self.land(slot, touch, share * self.unit, BITE_R);
            }
            self.trace(self.flight, path.clone(), touch.map(|_| slot));
        }
    }

    /// One shot of `flight` at the aim: on the ball it meets, `share` D in `n` hits on the eighths from the one (each
    /// share / n * 1.15 for n above 1); where cover stops it, a bite of `bite` on each of those eighths. Returns the
    /// ball it hit.
    fn one(&mut self, flight: Flight, aim: [f64; 2], share: f64, n: u8, bite: f64) -> Option<usize> {
        let (path, touch) = self.fly(flight, aim);
        if let Some(touch) = touch {
            for slot in eighths(n) {
                self.land(slot, touch, split(share * self.unit, n), bite);
            }
        }
        self.trace(flight, path, touch.map(|_| 0));
        match touch? {
            (Touch::Ball(b), _) => Some(b),
            (Touch::Cover, _) => None,
        }
    }

    /// A big ring: a shot at the aim that goes off where it first touches something, around the middle of the ball it
    /// hit or the point of cover it met. The ball it hit takes the ring's full damage where the shot touched it (in `n`
    /// hits); every other live ball but the shooter whose edge is within the ring takes it once on the one, falling
    /// to half at the ring's edge, on its edge facing the middle. It bites at the middle and leaves the ring there.
    fn big_ring(&mut self, aim: [f64; 2], n: u8) {
        let (path, touch) = self.fly(self.flight, aim);
        self.trace(self.flight, path, touch.map(|_| 0));
        let Some((what, at)) = touch else {
            return;
        };
        let full = BIG_RING * self.unit;
        let (middle, struck) = match what {
            Touch::Ball(b) => (self.shot.spot(b), Some(b)),
            Touch::Cover => (at, None),
        };
        if let Some(b) = struck {
            for slot in eighths(n) {
                self.shot.hit(HitKind::Own, slot, b, split(full, n), at);
            }
        }
        self.around(HitKind::Ring, middle, RING_R, struck, |edge| {
            full * (1.0 - BLAST_EDGE * edge / RING_R)
        });
        self.shot.bite(0, middle, RING_BITE);
        self.mark(0, middle, RING_R);
    }

    /// Hits on the one, as `kind`, every live ball but the shooter and `struck` whose edge is within `r` of `middle`,
    /// each for `damage` of how far its edge is, on its edge facing the middle.
    fn around(&mut self, kind: HitKind, middle: [f64; 2], r: f64, struck: Option<usize>, damage: impl Fn(f64) -> f64) {
        let world = self.shot.world;
        for (i, b) in world.balls.iter().enumerate() {
            let edge = (dist(middle, spot(b)) - BALL_R).max(0.0);
            if i == self.shot.shooter || Some(i) == struck || !b.alive() || edge > r {
                continue;
            }
            self.shot.hit(kind, 0, i, damage(edge), facing(spot(b), middle));
        }
    }

    /// A beam: straight from the rim through the aim to the page's edge (or to the cover that stops it, where it does
    /// not pass cover), hitting every ball on its way on the one where it reaches it, biting every [`BEAM_BITES`]
    /// along its line and leaving a mark every [`BEAM_MARKS`].
    fn beam(&mut self, aim: [f64; 2]) {
        let from = self.shot.spot(self.shot.shooter);
        let way = unit(sub(aim, from)).unwrap_or([1.0, 0.0]);
        let mut path = flight::path(Flight::Straight, 0, from, to_edge(from, way));
        let walk = walk(self.shot.world, &path.pts, &[self.shot.shooter], self.rule(true));
        path.pts.truncate(walk.end + 1);
        let (along, length) = lengths(&path.pts, &walk.contacts);
        let mut contacts = Vec::with_capacity(walk.contacts.len());
        for (c, l) in walk.contacts.iter().zip(along) {
            let at = path.pts[c.at];
            match c.what {
                Touch::Ball(b) => self.shot.hit(HitKind::Own, 0, b, BEAM * self.unit, at),
                Touch::Cover => self.shot.bite(0, at, BITE_R),
            }
            contacts.push((share(l, length), 0));
        }
        // how far the line has gone since its last bite and its last mark
        let (mut since_bite, mut since_mark) = (f64::INFINITY, f64::INFINITY);
        for (i, &p) in path.pts.iter().enumerate() {
            if i > 0 {
                let step = dist(path.pts[i - 1], p);
                since_bite += step;
                since_mark += step;
            }
            if since_bite >= BEAM_BITES - NEAR {
                self.shot.bite(0, p, BITE_R);
                since_bite = 0.0;
            }
            if since_mark >= BEAM_MARKS - NEAR {
                self.mark(0, p, BEAM_MARK_R);
                since_mark = 0.0;
            }
        }
        self.shot.plan.traces.push(Trace {
            flight: Flight::Straight,
            path,
            contacts,
            from: None,
        });
    }

    /// A wave: every live enemy ball, the nearest the middle line first, one an eighth, on its edge facing the middle
    /// line; half where cover lies between the middle line and the ball, unless the special passes cover.
    fn wave(&mut self) {
        for (k, b) in self.enemies_by(|ball| (ball.x - MIDDLE).abs()).into_iter().enumerate() {
            let middle = self.shot.spot(b);
            let softened = !self.passes_cover && self.behind_cover(middle);
            let damage = WAVE * if softened { SOFTENED } else { 1.0 } * self.unit;
            let at = facing(middle, [MIDDLE, middle[1]]);
            self.shot.hit(HitKind::Own, eighth(k), b, damage, at);
            self.mark(eighth(k), at, MARK_R);
        }
    }

    /// Whether cover lies on the level way from the middle line to the point `[x, y]`: a point of the way, at most a
    /// cell apart from end to end, on cover.
    fn behind_cover(&self, [x, y]: [f64; 2]) -> bool {
        let steps = ((x - MIDDLE).abs() / CELL).ceil().max(1.0);
        // a whole number from 1 to the page's width in cells
        let steps = steps as u32;
        (0..=steps).any(|k| {
            let across = MIDDLE + (x - MIDDLE) * f64::from(k) / f64::from(steps);
            self.shot.world.cover.solid(across, y)
        })
    }

    /// Every ball: from above, every live enemy ball, the nearest the shooter first, one an eighth, on its top.
    fn every_ball(&mut self) {
        let from = self.shot.spot(self.shot.shooter);
        for (k, b) in self.enemies_by(|ball| dist(from, spot(ball))).into_iter().enumerate() {
            let [x, y] = self.shot.spot(b);
            let top = [x, y - BALL_R];
            self.shot.hit(HitKind::Own, eighth(k), b, EVERY_BALL * self.unit, top);
            self.mark(eighth(k), top, MARK_R);
        }
    }

    /// A crash: from above, on the live ball (not the shooter) whose middle is nearest the aim within a radius, its
    /// damage on its top in `n` hits; then its splash, around that ball's middle, or around the aim where no ball is
    /// there, on every other live ball but the shooter whose edge is within [`SPLASH_R`]. It leaves the splash as its
    /// mark.
    fn crash(&mut self, aim: [f64; 2], n: u8) {
        let world = self.shot.world;
        let struck = world
            .balls
            .iter()
            .enumerate()
            .filter(|&(i, b)| i != self.shot.shooter && b.alive())
            .map(|(i, b)| (i, dist(aim, spot(b))))
            .filter(|&(_, d)| d <= BALL_R)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i);
        let middle = struck.map_or(aim, |b| self.shot.spot(b));
        if let Some(b) = struck {
            let top = [middle[0], middle[1] - BALL_R];
            for slot in eighths(n) {
                self.shot.hit(HitKind::Own, slot, b, split(CRASH * self.unit, n), top);
            }
        }
        let splash = SPLASH * self.unit;
        self.around(HitKind::Splash, middle, SPLASH_R, struck, |_| splash);
        self.mark(0, middle, SPLASH_R);
    }

    /// A fan: five straight shots from the rim, turned off the way to the aim by [`FAN_TURNS`], each to the page's
    /// edge, all on the one.
    fn fan(&mut self, aim: [f64; 2]) {
        let from = self.shot.spot(self.shot.shooter);
        let way = unit(sub(aim, from)).unwrap_or([1.0, 0.0]);
        for degrees in FAN_TURNS {
            let turn = degrees * dmath::PI / 180.0;
            let turned = add(scale(way, dmath::cos(turn)), scale(left_of(way), dmath::sin(turn)));
            let (path, touch) = self.fly(Flight::Straight, to_edge(from, turned));
            if let Some(touch) = touch {
                self.land(0, touch, FAN * self.unit, BITE_R);
            }
            self.trace(Flight::Straight, path, touch.map(|_| 0));
        }
    }

    /// A swarm: a shot of the fighter's own flight at each of up to `n` live enemy balls, the nearest the shooter
    /// first, one an eighth.
    fn swarm(&mut self, n: u8) {
        let from = self.shot.spot(self.shot.shooter);
        let targets = self.enemies_by(|ball| dist(from, spot(ball)));
        for (k, b) in targets.into_iter().take(usize::from(n)).enumerate() {
            let (path, touch) = self.fly(self.flight, self.shot.spot(b));
            if let Some(touch) = touch {
                self.land(eighth(k), touch, SWARM * self.unit, BITE_R);
            }
            self.trace(self.flight, path, touch.map(|_| eighth(k)));
        }
    }

    /// A chain's jumps from the ball `first`, which its shot hit: each, straight and through cover, from the ball it
    /// leaves to the nearest live enemy ball within [`CHAIN_REACH`] of it that the chain has not hit (the first in
    /// order where two are as near), [`CHAIN_ON`] of the hit before, on the next eighth, until none is in reach.
    fn jumps(&mut self, first: usize) {
        let world = self.shot.world;
        let side = world.balls[self.shot.shooter].side;
        let (mut chained, mut damage, mut slot) = (vec![first], CHAIN * self.unit, 0);
        loop {
            let from = self.shot.spot(chained[chained.len() - 1]);
            let next = world
                .balls
                .iter()
                .enumerate()
                .filter(|&(i, b)| b.side != side && b.alive() && !chained.contains(&i))
                .map(|(i, b)| (i, dist(from, spot(b))))
                .filter(|&(_, d)| d <= CHAIN_REACH)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((next, _)) = next else {
                break;
            };
            let path = jump(from, self.shot.spot(next));
            let at = path.pts[path.pts.len() - 1];
            let start = Start {
                ball: chained[chained.len() - 1],
                slot: slot.min(LAST_SLOT - 1),
            };
            damage *= CHAIN_ON;
            slot = (slot + 1).min(LAST_SLOT);
            self.shot.hit(HitKind::Jump, slot, next, damage, at);
            self.mark(slot, at, MARK_R);
            self.shot.plan.traces.push(Trace {
                flight: Flight::Straight,
                path,
                contacts: vec![(1.0, slot)],
                from: Some(start),
            });
            chained.push(next);
        }
    }

    /// A shield: a dome over every live ball of the shooter's side, then the normal `attack` at `dmg`, with a mark
    /// where it struck.
    fn shield(&mut self, attack: &Attack, dmg: f64, aim: [f64; 2]) {
        let world = self.shot.world;
        self.shot.plan = fire(world, self.shot.shooter, attack, dmg, self.variant, aim);
        self.shot.plan.status = self.side().into_iter().map(|i| (i, StatusKind::Shield)).collect();
        self.mark_struck();
    }

    /// Cover: a note head written [`WALL_GAP`] in front of every live ball of the shooter's side, toward the enemy but
    /// never past the middle line; then the normal `attack` at `dmg`, planned on the page as it was before the notes,
    /// with a mark where it struck. Landing bites before it writes, so the new wall is whole: it never blocks its own
    /// shot and is never bitten by it.
    fn cover(&mut self, attack: &Attack, dmg: f64, aim: [f64; 2]) {
        let world = self.shot.world;
        let wall: Vec<CoverPiece> = self
            .side()
            .into_iter()
            .map(|i| {
                let b = &world.balls[i];
                let x = match b.side {
                    Side::A => (b.x + WALL_GAP).min(MIDDLE),
                    Side::B => (b.x - WALL_GAP).max(MIDDLE),
                };
                CoverPiece {
                    kind: PieceKind::NoteHead,
                    x,
                    y: b.y,
                    s: WALL_SIZE,
                    rot: 0.0,
                }
            })
            .collect();
        self.shot.plan = fire(world, self.shot.shooter, attack, dmg, self.variant, aim);
        self.shot.plan.writes.splice(0..0, wall);
        self.mark_struck();
    }

    /// A rewind: each live ball of the shooter's side gets back all it lost in `lost` (a ball and the HP it lost, as
    /// often as it lost some), but at most what it is short of its starting HP, with a mark on it; `None` where none of
    /// them has any to get back.
    fn rewind(&mut self, lost: &[(usize, f64)]) -> Option<()> {
        let world = self.shot.world;
        for i in self.side() {
            let taken: f64 = lost.iter().filter(|&&(j, _)| j == i).map(|&(_, hp)| hp).sum();
            let back = taken.min(world.balls[i].hp0 - world.balls[i].hp);
            if back > 0.0 {
                self.shot.plan.status.push((i, StatusKind::Healed(back)));
                self.mark(0, self.shot.spot(i), MARK_R);
            }
        }
        (!self.shot.plan.status.is_empty()).then_some(())
    }

    /// A slip-through: straight from the rim through the aim, on through every ball (and through cover, where it
    /// passes cover), landing on the aimed ball alone: the first it touches whose middle is within a radius of the aim.
    fn slip_through(&mut self, aim: [f64; 2]) {
        let world = self.shot.world;
        let from = self.shot.spot(self.shot.shooter);
        let mut path = flight::path(Flight::Straight, 0, from, aim);
        let walk = walk(world, &path.pts, &[self.shot.shooter], self.rule(true));
        let lands = |c: &&Contact| match c.what {
            Touch::Ball(b) => dist(spot(&world.balls[b]), aim) <= BALL_R,
            Touch::Cover => true,
        };
        let touch = walk.contacts.iter().find(lands).copied();
        path.pts.truncate(touch.map_or(walk.end, |c| c.at) + 1);
        if let Some(c) = touch {
            self.land(0, (c.what, path.pts[c.at]), SLIP_THROUGH * self.unit, BITE_R);
        }
        self.trace(Flight::Straight, path, touch.map(|_| 0));
    }

    /// The live balls of the shooter's side, its own among them, in order.
    fn side(&self) -> Vec<usize> {
        let balls = &self.shot.world.balls;
        let side = balls[self.shot.shooter].side;
        (0..balls.len())
            .filter(|&i| balls[i].side == side && balls[i].alive())
            .collect()
    }

    /// The live balls of the other side, in order of `key` (in their order where two are level).
    fn enemies_by(&self, key: impl Fn(&BallState) -> f64) -> Vec<usize> {
        let balls = &self.shot.world.balls;
        let side = balls[self.shot.shooter].side;
        let mut enemies: Vec<(usize, f64)> = (0..balls.len())
            .filter(|&i| balls[i].side != side && balls[i].alive())
            .map(|i| (i, key(&balls[i])))
            .collect();
        enemies.sort_by(|a, b| a.1.total_cmp(&b.1));
        enemies.into_iter().map(|(i, _)| i).collect()
    }

    /// Marks where the normal attack in the plan struck: at each of its hits and bites.
    fn mark_struck(&mut self) {
        let plan = &self.shot.plan;
        let hits = plan.hits.iter().map(|h| (h.slot, [h.x, h.y]));
        let struck: Vec<_> = hits.chain(plan.bites.iter().map(|b| (b.slot, [b.x, b.y]))).collect();
        for (slot, at) in struck {
            self.mark(slot, at, MARK_R);
        }
    }

    /// The plan: its hits, bites and marks in slot order; where the special `weakens`, each ball it hits weakened,
    /// once, in the order they are first hit.
    fn finish(self, weakens: bool) -> Planned {
        let mut plan = self.shot.finish();
        if weakens {
            let mut hit: Vec<usize> = Vec::new();
            for h in &plan.hits {
                if !hit.contains(&h.ball) {
                    hit.push(h.ball);
                }
            }
            plan.status.extend(hit.into_iter().map(|b| (b, StatusKind::Weakened)));
        }
        plan.marks.sort_by_key(|m| m.slot);
        plan
    }
}

/// `total` damage in `n` hits: each total / n * 1.15 for n above 1.
fn split(total: f64, n: u8) -> f64 {
    if n > 1 { total / f64::from(n) * SEVERAL } else { total }
}

/// The eighths of `n` hits on the eighths from the one, at most the last.
fn eighths(n: u8) -> impl Iterator<Item = u8> {
    (0..n.max(1)).map(|k| k.min(LAST_SLOT))
}

/// The eighth of the ball `k` places down the order (from 0) of a form that hits one ball an eighth: at most the last.
fn eighth(k: usize) -> u8 {
    u8::try_from(k).map_or(LAST_SLOT, |k| k.min(LAST_SLOT))
}

/// Where the way from `from` along the unit vector `way` leaves the page: its point on the page's edge.
fn to_edge(from: [f64; 2], way: [f64; 2]) -> [f64; 2] {
    add(from, scale(way, room(from, way)))
}

#[cfg(test)]
mod tests;
