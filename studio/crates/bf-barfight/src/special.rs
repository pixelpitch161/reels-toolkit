//! What a special does (design section 5.6, Appendix B): [`fire_special`] plans one of a fighter's three specials,
//! each in one of 17 forms, as [`crate::shot::fire`] plans its normal attack: what it would do on the eighths of the
//! turn's hit bar, changing nothing, for [`crate::world::apply`] to land. A team brain weighs many plans on copies of
//! the world, so `fire_special` is pure and cheap.
//!
//! What a special strikes is its list of beats ([`crate::kit::Beat`]): the eighths, and on each a share of D, a plain
//! hit's 130, times the special's `power` and the caller's `dmg`. Its shots fly the fighter's own flight, or the
//! special's, in the caller's shape, toward the aim (a ball's middle), and walk their way as a normal shot does: a shot
//! touches the first ball within [`BALL_R`] of its middle, never the shooter's nor a popped ball's, a friend like an
//! enemy. A note never stops or weakens it: it tears a hole of radius 24 where it enters one, and flies on. A special
//! that ignores cover tears none, and what its own side wrote no special meets. Only a dome stops it
//! ([`crate::world::apply`]). By form:
//!
//! - Two, three and many shots: one down the same way on each beat (0.9 D twice, 0.7 D three times, 0.35 D four or eight
//!   times). A mirrored special's second shot flies the first one's way mirrored; a splashing one's second shot
//!   splashes as a crash does.
//! - Big ring: 1.7 D to the ball it hits, and an eighth later a ring round that ball's middle: every other ball but the
//!   shooter whose edge is within 120 takes as much, falling to half at its edge. It tears holes of 30, one at the
//!   middle too.
//! - Beam: straight from the rim through the aim to the page's edge, through balls and cover: every ball on it takes
//!   1.3 D, and so does every enemy whose edge is within 26 of it: the first on the one, the others an eighth apart in
//!   the order it reaches them. It bites 12 every 6 along its line. One that swings on goes from its last ball to the
//!   nearest other enemy, for 0.7 D on beat two.
//! - Wave: every live enemy ball, one an eighth in the order the wave reaches them: 1.0 D, but half where cover lies on
//!   the wave's way to the ball's middle. It rolls out from the page's middle line (x 360), back from the enemy's edge of
//!   the page, or down from its upper edge.
//! - Every ball: from above, every live enemy ball, the nearest the shooter first, one an eighth: 0.9 D.
//! - Crash: from above, on the ball at the aim: 2.0 D, and an eighth later 0.5 D to every other ball but the shooter whose
//!   edge is within 100, or within 117 of one that splashes: it is that wide itself. One that walks drops each blow on the
//!   nearest other enemy that still stands, as far as it can tell from what it did itself, and on the same ball again where
//!   there is none; and its last blow leaves the side's last ball but one a last sip.
//! - Giant: one shot of 2.1 D. One that ploughs tears all the cover out of its lane, 24 to either side.
//! - Fan: a sweep from the shooter: every enemy ball within 40 degrees to either side of the aim, straight and through
//!   everything, 0.8 D: the aimed one on the one, the others an eighth apart, the nearest the aim's way first. One that
//!   goes across reaches every enemy whose edge is within 60 of the upright line through the aim instead, one that goes
//!   over all every enemy ball. One with several beats strikes them all on every ball, or deals them out one after the
//!   other.
//! - Swarm: a shot on each of its beats (0.85 D each), at the enemy balls in turn, the nearest the shooter first; where
//!   they are fewer than its shots the spare ones go round again, and all of them add up to what one at each would do.
//! - Chain: 1.0 D to the ball the shot hits, then jumps, straight and through cover, each to the nearest live enemy
//!   ball within 260 of the last ball that the chain has not hit, 0.85 of the hit before, one an eighth, until none is
//!   in reach.
//! - Trap: 0.5 D now, and 1.3 D left on the ball to go off at the next turn's aim.
//! - Freeze: 0.9 D, and ice on the ball: its side loses its next turn.
//! - Shield: a dome over every live ball of the side, then the fighter's normal attack.
//! - Cover: a note head (size 0.7) written 60 in front of every live ball of the side, toward the enemy but never past
//!   the middle line, then the normal attack.
//! - Trick, by its kind: a copy fires the enemy's last special as the fighter's own; a rewind gives each ball of the
//!   side back what it lost in the enemy's last turn, a popped one too, but at most what it is short of its starting HP,
//!   and half of all that hits the ball that shot; a shrink is a shot of 1.0 D; a slip-through flies straight through
//!   every ball but the aimed one, for 1.4 D; lights-out flies the homing flight, for 1.6 D.
//!
//! Each ball a special that weakens hits shoots weaker in its next turn. The shield and the cover fire the normal attack
//! at `dmg` times the special's power. Every special leaves its mark where it struck (design 5.6, SV2): on each ball it
//! hit (radius 16), on a blast's middle (the blast's radius), every 40 along a beam (radius 10), on each ball a rewind
//! heals.

use crate::Side;
use crate::flight::{self, Path};
use crate::geom::{add, dist, room, scale, sub, unit};
use crate::kit::{Attack, Beat, Flight, Form, Kit, Manner, Special, Trick};
use crate::page::{BALL_R, CELL, CoverPiece, PAGE_W, PieceKind};
use crate::play::SPREAD;
use crate::record::HitKind;
use crate::shot::{
    BLAST_EDGE, LAST_SLOT, NEAR, Planned, PlannedMark, Rule, Shot, Trace, all_but, facing, fire, jump, lengths, share,
    spot, walk,
};
use crate::world::{BallState, Pending, StatusKind, World};

/// D: a plain hit's damage at the reference, which every beat's number is a share of.
const D: f64 = 130.0;
/// The hole a special tears where its way enters a note: its radius.
const TEAR: f64 = 24.0;
/// How far apart a special that ploughs tears its holes: near enough to leave a lane as wide as they are.
const PLOUGH_EVERY: f64 = 12.0;
/// A big ring's radius.
const RING_R: f64 = 120.0;
/// How many eighths after its blow a big ring or a crash's splash reaches the other balls.
const AFTER: u8 = 1;
/// The holes a big ring tears: their radius.
const RING_BITE: f64 = 30.0;
/// How far beside a beam's line an enemy's edge is still hit.
const BEAM_SIDE: f64 = 26.0;
/// The holes a beam bites along its line, and a sweep where it enters a note: their radius.
const LINE_BITE: f64 = 12.0;
/// How far apart along its line a beam bites.
const BEAM_BITES: f64 = 6.0;
/// How far apart along its line a beam leaves its marks.
const BEAM_MARKS: f64 = 40.0;
/// A beam's marks: their radius.
const BEAM_MARK_R: f64 = 10.0;
/// What a beam that swings on does to the ball it ends on: this share of D.
const SWING: f64 = 0.7;
/// What a wave keeps of its damage on a ball behind cover.
const SOFTENED: f64 = 0.5;
/// The page's middle line, across: the line a wave sweeps out from, and that cover is never written past.
const MIDDLE: f64 = PAGE_W / 2.0;
/// A crash's splash: its share of D on each ball it reaches.
const SPLASH: f64 = 0.5;
/// How far from a crash's middle its splash reaches a ball's edge.
const SPLASH_R: f64 = 100.0;
/// The same of a crash that splashes: all that what falls lies on (BASS DROP's record is 5.3 balls from its middle to its
/// edge).
const WIDE_SPLASH_R: f64 = 5.3 * BALL_R;
/// What the last blow of a crash that walks leaves the last ball but one, HP, however its blows' spread falls out.
const SIP: f64 = 2.0;
/// How far a sweep reaches to either side of the way to its aim: the cosine of 40 degrees.
const SWEEP_COS: f64 = 0.766_044_443_118_978;
/// How far from the line across an enemy's edge is still hit.
const ACROSS: f64 = 60.0;
/// How far a chain jumps, middle to middle.
const CHAIN_REACH: f64 = 260.0;
/// A chain's falloff: each jump takes this share of the hit before.
const CHAIN_ON: f64 = 0.85;
/// A trap: its share of D left on the ball, to go off later.
const TRAP_LATER: f64 = 1.3;
/// The note heads a cover special writes: their size.
const WALL_SIZE: f64 = 0.7;
/// How far in front of each ball of its side a cover special writes its note, toward the enemy.
const WALL_GAP: f64 = 60.0;
/// What a rewind throws at the ball that shot: this share of what it gives back.
const REWOUND: f64 = 0.5;
/// The mark a special leaves on each ball it hit: its radius.
const MARK_R: f64 = 16.0;

/// What a special may work on besides the world: what the enemy did last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpecialCtx {
    /// The enemy's last special, which a copy fires back; `None` before the enemy has fired one.
    pub enemy_last: Option<&'static Special>,
    /// What the enemy's last turn took off balls: a ball (its index in [`World::balls`]) and the HP it lost, as often
    /// as it lost some. A rewind gives the shooter's side back what it lost.
    pub lost_last_enemy_turn: Vec<(usize, f64)>,
    /// The ball that shot in the enemy's last turn, which a rewind hits.
    pub enemy_shooter: Option<usize>,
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
    match (sp.form, sp.trick) {
        (Form::TwoShots | Form::ThreeShots | Form::ManyShots, _) => s.shots(aim),
        (Form::BigRing, _) => s.big_ring(aim),
        (Form::Beam, _) => s.beam(aim),
        (Form::Wave, _) => s.wave(),
        (Form::EveryBall, _) => s.every_ball(),
        (Form::Crash, _) if sp.how == Some(Manner::Walks) => s.walk_on(aim),
        (Form::Crash, _) => s.crash(aim),
        (Form::Giant, _) | (Form::Trick, Some(Trick::Shrink | Trick::LightsOut)) => {
            s.one(aim);
        }
        (Form::Fan, _) => s.sweep(aim),
        (Form::Swarm, _) => s.swarm(),
        (Form::Chain, _) => {
            if let Some(b) = s.one(aim) {
                s.jumps(b);
            }
        }
        (Form::Trap, _) => {
            if let Some(b) = s.one(aim) {
                let later = Pending {
                    damage: TRAP_LATER * s.unit,
                    by: shooter,
                    from_turn: 0,
                };
                s.shot.plan.pending.push((b, later));
            }
        }
        (Form::Freeze, _) => {
            if let Some(b) = s.one(aim) {
                s.shot.plan.status.push((b, StatusKind::Frozen));
            }
        }
        (Form::Shield, _) => s.shield(&kit.attack, dmg * sp.power, aim),
        (Form::Cover, _) => s.cover(&kit.attack, dmg * sp.power, aim),
        (Form::Trick, Some(Trick::Copy)) => {
            let copied = ctx.enemy_last.filter(|last| last.trick != Some(Trick::Copy))?;
            return fire_special(world, shooter, kit, copied, dmg * sp.power, variant, aim, ctx);
        }
        (Form::Trick, Some(Trick::Rewind)) => s.rewind(ctx)?,
        (Form::Trick, Some(Trick::SlipThrough)) => s.slip_through(aim),
        // a trick of no kind bends no rule (every kit's trick has one)
        (Form::Trick, None) => return None,
    }
    Some(s.finish(sp.weaken))
}

/// The flight the shots of the special `sp` fly for a fighter whose kit is `kit`, the flight whose shapes
/// ([`flight::variants`]) a team brain tries: the special's own where it has one, else the fighter's, for the forms that
/// fly it (two, three and many shots, a big ring, a giant, a swarm, a chain, a trap, a freeze, a shrink, and the normal
/// attack a shield or a cover fires); straight for a beam, a sweep and a slip-through; homing for lights-out. `None` for a
/// form whose blows fly no path (a wave, every ball, a crash, a rewind) and for a copy, which flies the special it
/// copies, fired as the fighter's own: ask for that one.
pub fn flight_of(kit: &Kit, sp: &Special) -> Option<Flight> {
    let own = Some(sp.flight.unwrap_or(kit.attack.flight));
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

/// A special being planned: the shot it builds its plan in, the special, the flight of its shots and the shape picked,
/// whether they are thrown over everything as its fighter's are, and D times its power and the caller's `dmg`.
struct Strike<'w> {
    shot: Shot<'w>,
    sp: Special,
    flight: Flight,
    variant: u8,
    lobs: bool,
    unit: f64,
}

/// A shot's way to what stops it, and the ball that did, with where the shot touched it.
#[derive(Clone)]
struct Way {
    path: Path,
    touch: Option<(usize, [f64; 2])>,
}

impl<'w> Strike<'w> {
    /// The special `sp` of the ball `shooter`, whose kit is `kit`, in the shape `variant`, its numbers multiplied by
    /// `dmg`, planning nothing yet.
    fn new(world: &'w World, shooter: usize, kit: &Kit, sp: &Special, dmg: f64, variant: u8) -> Strike<'w> {
        let flight = flight_of(kit, sp).unwrap_or(kit.attack.flight);
        Strike {
            shot: Shot::new(world, shooter, dmg),
            sp: *sp,
            flight,
            variant,
            lobs: kit.attack.lobs && flight == kit.attack.flight,
            unit: D * sp.power * dmg,
        }
    }

    /// The special's beats.
    fn beats(&self) -> &'static [Beat] {
        self.sp.beats
    }

    /// The special's first beat: the one, where it has none.
    fn first(&self) -> Beat {
        self.beats().first().copied().unwrap_or((0, 0.0))
    }

    /// A shot's way in the shape `variant` toward `to`, cut at the ball that stops it, which it reaches on `slot`; it
    /// tears a hole of radius `tear` where it enters a note.
    fn fly(&mut self, variant: u8, to: [f64; 2], slot: u8, tear: f64) -> Way {
        let world = self.shot.world;
        let shooter = self.shot.shooter;
        let mut path = flight::path(self.flight, variant, self.shot.spot(shooter), to);
        let past = if self.lobs { all_but(world, to) } else { vec![shooter] };
        let rule = Rule {
            through_balls: false,
            digs: false,
        };
        let walk = walk(world, shooter, &path.pts, &past, rule);
        path.pts.truncate(walk.end + 1);
        path.back_from = path.back_from.filter(|&k| k <= walk.end);
        if self.sp.how == Some(Manner::Ploughs) {
            self.plough(slot, &path.pts);
        } else if !self.sp.ignore_cover && !self.lobs {
            self.tear(slot, &path.pts, &walk.enters, tear);
        }
        let touch = walk.balls.first().map(|c| (c.ball, path.pts[c.at]));
        Way { path, touch }
    }

    /// Tears a hole of radius `r` at each of the points `enters` of the way `pts` to a ball reached on `slot`, but where
    /// the hole before reaches it.
    fn tear(&mut self, slot: u8, pts: &[[f64; 2]], enters: &[usize], r: f64) {
        if enters.is_empty() {
            return;
        }
        let far = lengths(pts);
        let mut last: Option<[f64; 2]> = None;
        for &i in enters {
            if last.is_none_or(|l| dist(l, pts[i]) > r) {
                self.shot
                    .bite_on_way(slot, pts[i], r, share(far[i], far[pts.len() - 1]));
                last = Some(pts[i]);
            }
        }
    }

    /// Tears the cover out of the whole lane of the way `pts` to a ball reached on `slot`.
    fn plough(&mut self, slot: u8, pts: &[[f64; 2]]) {
        let far = lengths(pts);
        let mut next = 0.0;
        for (i, &p) in pts.iter().enumerate() {
            if far[i] >= next - NEAR {
                self.shot.bite_on_way(slot, p, TEAR, share(far[i], far[pts.len() - 1]));
                next = far[i] + PLOUGH_EVERY;
            }
        }
    }

    /// Lands a blow of `share` D on `slot` where the way `way` touched a ball, with its mark there and the way's trace.
    fn land(&mut self, slot: u8, way: &Way, share: f64) {
        if let Some((b, at)) = way.touch {
            self.strike(slot, b, share, at);
        }
        self.trace(way.path.clone(), way.touch.map(|_| slot));
    }

    /// A blow of `share` D on the ball `b` on `slot`, struck at `at`, and its mark there.
    fn strike(&mut self, slot: u8, b: usize, share: f64, at: [f64; 2]) {
        let slot = slot.min(LAST_SLOT);
        self.shot.hit(HitKind::Own, slot, b, share * self.unit, at);
        self.mark(slot, at, MARK_R);
    }

    /// A trace of the special's flight along `path` from the shooter, with a contact at its end on `slot` where the way
    /// touched something.
    fn trace(&mut self, path: Path, slot: Option<u8>) {
        let contacts = slot.map(|slot| vec![(1.0, slot)]).unwrap_or_default();
        self.shot.plan.traces.push(Trace {
            flight: self.flight,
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

    /// A shot on each beat, all down one way to the aim; every second one down that way mirrored, where the special is
    /// mirrored, and with a splash round the ball it hits, where the special splashes.
    fn shots(&mut self, aim: [f64; 2]) {
        let beats = self.beats();
        let way = self.fly(self.variant, aim, self.first().0, TEAR);
        // the two shapes of a pair bend to either side
        let other = (self.sp.how == Some(Manner::Mirrored)).then(|| self.fly(self.variant ^ 1, aim, beats[1].0, TEAR));
        for (k, &(slot, share)) in beats.iter().enumerate() {
            let second = k % 2 == 1;
            let way = other.as_ref().filter(|_| second).unwrap_or(&way);
            self.land(slot, way, share);
            if let (true, Some(Manner::Splashes), Some((b, _))) = (second, self.sp.how, way.touch) {
                self.splash(slot, b, SPLASH_R);
            }
        }
    }

    /// One shot at the aim, every beat on the ball it meets. Returns that ball.
    fn one(&mut self, aim: [f64; 2]) -> Option<usize> {
        let way = self.fly(self.variant, aim, self.first().0, TEAR);
        if let Some((b, at)) = way.touch {
            for &(slot, share) in self.beats() {
                self.strike(slot, b, share, at);
            }
        }
        let slot = way.touch.map(|_| self.first().0);
        self.trace(way.path, slot);
        way.touch.map(|(b, _)| b)
    }

    /// A big ring: a shot at the aim whose beats land on the ball it meets; then, once, its ring round that ball's
    /// middle, as hard there as all its beats, falling to half at the ring's edge. It bites at the middle and leaves the
    /// ring there.
    fn big_ring(&mut self, aim: [f64; 2]) {
        let (slot, _) = self.first();
        let way = self.fly(self.variant, aim, slot, RING_BITE);
        self.trace(way.path, way.touch.map(|_| slot));
        let Some((b, at)) = way.touch else {
            return;
        };
        for &(slot, share) in self.beats() {
            self.shot.hit(HitKind::Own, slot, b, share * self.unit, at);
        }
        let full = self.unit * self.beats().iter().map(|b| b.1).sum::<f64>();
        self.around(HitKind::Ring, slot + AFTER, b, RING_R, |edge| {
            full * (1.0 - BLAST_EDGE * edge / RING_R)
        });
        let middle = self.shot.spot(b);
        self.shot.bite(slot, middle, RING_BITE);
        self.mark(slot, middle, RING_R);
    }

    /// Hits on `slot`, as `kind`, every live ball but the shooter and `struck` whose edge is within `r` of the middle of
    /// the ball `struck`, each for `damage` of how far its edge is, on its edge facing the middle.
    fn around(&mut self, kind: HitKind, slot: u8, struck: usize, r: f64, damage: impl Fn(f64) -> f64) {
        let world = self.shot.world;
        let middle = self.shot.spot(struck);
        for (i, b) in world.balls.iter().enumerate() {
            let edge = (dist(middle, spot(b)) - BALL_R).max(0.0);
            if i == self.shot.shooter || i == struck || !b.alive() || edge > r {
                continue;
            }
            (self.shot).hit(kind, slot.min(LAST_SLOT), i, damage(edge), facing(spot(b), middle));
        }
    }

    /// A splash on `slot` round the ball `struck`: [`SPLASH`] D to every other ball but the shooter whose edge is within `r`
    /// of its middle.
    fn splash(&mut self, slot: u8, struck: usize, r: f64) {
        let splash = SPLASH * self.unit;
        self.around(HitKind::Splash, slot, struck, r, |_| splash);
    }

    /// A beam: straight from the rim through the aim to the page's edge, through every ball on its line and every enemy
    /// whose edge is within [`BEAM_SIDE`] of it: every beat on each of them, an eighth later from ball to ball in the
    /// order it reaches them. It bites every [`BEAM_BITES`] along its line and leaves a mark every [`BEAM_MARKS`]. One
    /// that swings on goes on from its last ball.
    fn beam(&mut self, aim: [f64; 2]) {
        let world = self.shot.world;
        let from = self.shot.spot(self.shot.shooter);
        let way = unit(sub(aim, from)).unwrap_or([1.0, 0.0]);
        let path = flight::path(Flight::Straight, 0, from, to_edge(from, way));
        // the balls it reaches: how far from the shooter's middle it touches each, and where
        let mut reached: Vec<(f64, usize, [f64; 2])> = (world.balls.iter().enumerate())
            .filter(|&(i, b)| i != self.shot.shooter && b.alive())
            .filter_map(|(i, b)| {
                let to = sub(spot(b), from);
                let along = to[0] * way[0] + to[1] * way[1];
                let beside = (to[0] * way[1] - to[1] * way[0]).abs();
                let reach = if self.shot.enemy(i) { BALL_R + BEAM_SIDE } else { BALL_R };
                if along <= 0.0 || beside > reach {
                    return None;
                }
                let touch = along - (BALL_R * BALL_R - beside * beside).max(0.0).sqrt();
                Some((touch, i, facing(spot(b), add(from, scale(way, touch)))))
            })
            .collect();
        reached.sort_by(|a, b| a.0.total_cmp(&b.0));
        let far = lengths(&path.pts);
        let length = far[path.pts.len() - 1];
        let mut contacts = Vec::with_capacity(reached.len());
        for (k, &(touch, b, at)) in reached.iter().enumerate() {
            for &(slot, share) in self.beats() {
                self.shot.hit(HitKind::Own, eighth(slot, k), b, share * self.unit, at);
            }
            contacts.push((
                share((touch - BALL_R).clamp(0.0, length), length),
                eighth(self.first().0, k),
            ));
        }
        // where along the line it bites and marks next
        let (mut bite, mut mark) = (0.0, 0.0);
        for (&p, &l) in path.pts.iter().zip(&far) {
            if l >= bite - NEAR {
                self.shot.bite(0, p, LINE_BITE);
                bite = l + BEAM_BITES;
            }
            if l >= mark - NEAR {
                self.mark(0, p, BEAM_MARK_R);
                mark = l + BEAM_MARKS;
            }
        }
        self.shot.plan.traces.push(Trace {
            flight: Flight::Straight,
            path,
            contacts,
            from: None,
        });
        if self.sp.how == Some(Manner::SwingsOn) {
            self.shot.glance(SWING * self.unit, f64::INFINITY);
        }
    }

    /// A wave: every live enemy ball in the order the wave reaches them, one an eighth, on its edge facing where the wave
    /// comes from; half where cover lies on the wave's way there, unless the special passes cover.
    fn wave(&mut self) {
        let how = self.sp.how;
        // where the wave sets out toward a ball
        let from = move |b: &BallState| match how {
            Some(Manner::FarEdge) => [if b.x < MIDDLE { 0.0 } else { PAGE_W }, b.y],
            Some(Manner::Top) => [b.x, 0.0],
            _ => [MIDDLE, b.y],
        };
        for (k, b) in self.enemies_by(|b| dist(from(b), spot(b))).into_iter().enumerate() {
            let middle = self.shot.spot(b);
            let start = from(&self.shot.world.balls[b]);
            let softened = !self.sp.ignore_cover && self.behind_cover(start, middle);
            let left = if softened { SOFTENED } else { 1.0 };
            for &(slot, share) in self.beats() {
                self.strike(eighth(slot, k), b, share * left, facing(middle, start));
            }
        }
    }

    /// Whether cover the side meets lies on the straight way from `a` to `b`: a point of the way, at most a cell apart
    /// from end to end, on it.
    fn behind_cover(&self, a: [f64; 2], b: [f64; 2]) -> bool {
        let side = self.shot.world.balls[self.shot.shooter].side;
        // a whole number from 1 to the page's width in cells
        let steps = (dist(a, b) / CELL).ceil().max(1.0) as u32;
        (0..=steps).any(|k| {
            let u = f64::from(k) / f64::from(steps);
            let [x, y] = add(a, scale(sub(b, a), u));
            self.shot.world.cover.solid_for(side, x, y)
        })
    }

    /// Every ball: from above, every live enemy ball, the nearest the shooter first, one an eighth, on its top; a mirrored
    /// one goes back on every second beat, the farthest first.
    fn every_ball(&mut self) {
        let from = self.shot.spot(self.shot.shooter);
        let back = self.sp.how == Some(Manner::Mirrored);
        let balls = self.enemies_by(|b| dist(from, spot(b)));
        for (k, &b) in balls.iter().enumerate() {
            for (round, &(slot, share)) in self.beats().iter().enumerate() {
                let turn = if back && round % 2 == 1 { balls.len() - 1 - k } else { k };
                self.strike(eighth(slot, turn), b, share, self.top(b));
            }
        }
    }

    /// The top of the ball `b`, where what falls on it strikes.
    fn top(&self, b: usize) -> [f64; 2] {
        let [x, y] = self.shot.spot(b);
        [x, y - BALL_R]
    }

    /// The live ball (not the shooter) whose middle is nearest the aim within a radius.
    fn under(&self, aim: [f64; 2]) -> Option<usize> {
        (self.shot.world.balls.iter().enumerate())
            .filter(|&(i, b)| i != self.shot.shooter && b.alive())
            .map(|(i, b)| (i, dist(aim, spot(b))))
            .filter(|&(_, d)| d <= BALL_R)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// A crash: from above, its beats on the top of the ball at the aim; then, once, its splash round it, which it leaves
    /// as its mark.
    fn crash(&mut self, aim: [f64; 2]) {
        let Some(b) = self.under(aim) else {
            return;
        };
        for &(slot, share) in self.beats() {
            self.shot.hit(HitKind::Own, slot, b, share * self.unit, self.top(b));
        }
        let r = if self.sp.how == Some(Manner::Splashes) {
            WIDE_SPLASH_R
        } else {
            SPLASH_R
        };
        let (slot, _) = self.first();
        self.splash(slot + AFTER, b, r);
        self.mark(slot, self.shot.spot(b), r);
    }

    /// A crash that walks: from above, the first beat on the ball at the aim, each next one on the nearest other enemy
    /// that still stands after what fell on it so far, and on the same ball again where there is none. Where its last blow
    /// would pop the side's last ball but one, it leaves that a last [`SIP`]: the match goes on, and who is shot at the glass
    /// of the screen has to be there still when it drops off.
    fn walk_on(&mut self, aim: [f64; 2]) {
        let world = self.shot.world;
        let Some(mut b) = self.under(aim) else {
            return;
        };
        let enemies = world.balls[self.shot.shooter].side.other();
        let mut left: Vec<f64> = world.balls.iter().map(|b| b.hp).collect();
        let last = self.beats().len() - 1;
        for (k, &(slot, share)) in self.beats().iter().enumerate() {
            let mut damage = share * self.unit;
            let stand = (0..left.len()).filter(|&i| world.balls[i].side == enemies && left[i] > 0.0);
            if k == last && stand.count() == 2 && left[b] > 0.0 {
                // (what is planned may come out harder by the spread, what fell on it before too)
                let before = world.balls[b].hp - left[b];
                damage = damage.min((world.balls[b].hp - SIP) / (1.0 + SPREAD) - before);
            }
            if damage <= 0.0 {
                break;
            }
            self.strike(slot, b, damage / self.unit, self.top(b));
            left[b] -= damage;
            let down: Vec<usize> = (0..left.len()).filter(|&i| left[i] <= 0.0).collect();
            b = world.nearest(enemies, b, &down).map_or(b, |(next, _)| next);
        }
    }

    /// A sweep: every enemy ball in its reach once, straight from the rim and through everything, the aimed one first,
    /// the others an eighth apart in the order the sweep gets to them; it tears small holes where its ways enter notes.
    /// Its several beats strike every ball, or go round them one by one where they are dealt out.
    fn sweep(&mut self, aim: [f64; 2]) {
        let world = self.shot.world;
        let from = self.shot.spot(self.shot.shooter);
        let way = unit(sub(aim, from)).unwrap_or([1.0, 0.0]);
        let how = self.sp.how;
        // how much a ball's way turns away from the aim's: 1 less the cosine
        let turned = move |b: &BallState| {
            let to = unit(sub(spot(b), from)).unwrap_or(way);
            1.0 - (to[0] * way[0] + to[1] * way[1])
        };
        let across = move |b: &BallState| ((b.x - aim[0]).abs() - BALL_R).max(0.0);
        let mut balls = match how {
            Some(Manner::Across) => self.enemies_by(|b| dist(aim, spot(b))),
            _ => self.enemies_by(turned),
        };
        balls.retain(|&b| match how {
            Some(Manner::Across) => across(&world.balls[b]) <= ACROSS,
            Some(Manner::OverAll) => true,
            _ => turned(&world.balls[b]) <= 1.0 - SWEEP_COS,
        });
        let beats = self.beats();
        for (k, &b) in balls.iter().enumerate() {
            let path = jump(from, self.shot.spot(b));
            let at = path.pts[path.pts.len() - 1];
            // which beats strike this ball, and on which eighths
            let own: Vec<Beat> = match how {
                Some(Manner::DealtOut) => beats.iter().copied().skip(k).step_by(balls.len()).collect(),
                _ if beats.len() > 1 => beats.to_vec(),
                _ => beats.iter().map(|&(slot, share)| (eighth(slot, k), share)).collect(),
            };
            let Some(&(slot, _)) = own.first() else {
                break;
            };
            let shooter = self.shot.shooter;
            let rule = Rule {
                through_balls: true,
                digs: false,
            };
            let entered = walk(world, shooter, &path.pts, &[shooter], rule).enters;
            self.tear(slot, &path.pts, &entered, LINE_BITE);
            for (slot, share) in own {
                self.strike(slot, b, share, at);
            }
            self.trace(path, Some(slot));
        }
    }

    /// A swarm: a shot on each beat at the live enemy balls in turn, the nearest the shooter first, round again where
    /// they are fewer than the shots; all of them together do what one at each ball would.
    fn swarm(&mut self) {
        let from = self.shot.spot(self.shot.shooter);
        let targets = self.enemies_by(|b| dist(from, spot(b)));
        let shots = self.beats().len();
        // counts of a few
        let spread = targets.len().min(shots) as f64 / shots as f64;
        for (&(slot, share), &b) in self.beats().iter().zip(targets.iter().cycle()) {
            let way = self.fly(self.variant, self.shot.spot(b), slot, TEAR);
            self.land(slot, &way, share * spread);
        }
    }

    /// A chain's jumps from the ball `first`, which its shot hit: each, straight and through cover, from the ball it
    /// leaves to the nearest live enemy ball within [`CHAIN_REACH`] of it that the chain has not hit (the first in
    /// order where two are as near), [`CHAIN_ON`] of the hit before, on the next eighth, until none is in reach.
    fn jumps(&mut self, first: usize) {
        let world = self.shot.world;
        let enemies = world.balls[self.shot.shooter].side.other();
        let (mut slot, share) = self.first();
        let (mut last, mut chained, mut damage) = (first, vec![first], share * self.unit);
        while let Some((next, d)) = world.nearest(enemies, last, &chained) {
            if d > CHAIN_REACH {
                break;
            }
            damage *= CHAIN_ON;
            let at = self.shot.jump_on(HitKind::Jump, (last, slot), slot + 1, next, damage);
            slot = (slot + 1).min(LAST_SLOT);
            self.mark(slot, at, MARK_R);
            chained.push(next);
            last = next;
        }
    }

    /// A shield: a dome over every live ball of the shooter's side, then the normal `attack` at `dmg`, with a mark
    /// where it struck.
    fn shield(&mut self, attack: &Attack, dmg: f64, aim: [f64; 2]) {
        self.shot.plan = fire(self.shot.world, self.shot.shooter, attack, dmg, self.variant, aim);
        self.shot.plan.status = self.side().into_iter().map(|i| (i, StatusKind::Shield)).collect();
        self.mark_struck();
    }

    /// Cover: a note head written [`WALL_GAP`] in front of every live ball of the shooter's side, toward the enemy but
    /// never past the middle line; then the normal `attack` at `dmg`, with a mark where it struck.
    fn cover(&mut self, attack: &Attack, dmg: f64, aim: [f64; 2]) {
        let world = self.shot.world;
        let wall: Vec<CoverPiece> = (self.side().into_iter())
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

    /// A rewind: each ball of the shooter's side gets back all it lost in the enemy's last turn, but at most what it is
    /// short of its starting HP, with a mark on it; one that popped then comes back into the match with it. Half of all
    /// that hits the ball that shot, where it is still in. `None` where none of them has any to get back.
    fn rewind(&mut self, ctx: &SpecialCtx) -> Option<()> {
        let world = self.shot.world;
        let side = world.balls[self.shot.shooter].side;
        let mut given = 0.0;
        for (i, b) in world.balls.iter().enumerate().filter(|(_, b)| b.side == side) {
            let lost = ctx.lost_last_enemy_turn.iter().filter(|&&(j, _)| j == i);
            let back = lost.map(|&(_, hp)| hp).sum::<f64>().min(b.hp0 - b.hp);
            if back <= 0.0 {
                continue;
            }
            let what = if b.alive() {
                StatusKind::Healed(back)
            } else {
                StatusKind::Returned(back)
            };
            self.shot.plan.status.push((i, what));
            self.mark(0, spot(b), MARK_R);
            given += back;
        }
        if let Some(b) = ctx.enemy_shooter.filter(|&b| given > 0.0 && world.balls[b].alive()) {
            self.shot.hit(HitKind::Own, 0, b, REWOUND * given, self.shot.spot(b));
        }
        (given > 0.0).then_some(())
    }

    /// A slip-through: straight from the rim to the ball at the aim, on through every other ball.
    fn slip_through(&mut self, aim: [f64; 2]) {
        let (slot, share) = self.first();
        let from = self.shot.spot(self.shot.shooter);
        let struck = self.under(aim);
        let path = jump(from, struck.map_or(aim, |b| self.shot.spot(b)));
        if let Some(b) = struck {
            self.strike(slot, b, share, path.pts[path.pts.len() - 1]);
        }
        self.trace(path, struck.map(|_| slot));
    }

    /// The live balls of the shooter's side, its own among them, in order.
    fn side(&self) -> Vec<usize> {
        let balls = &self.shot.world.balls;
        (0..balls.len())
            .filter(|&i| !self.shot.enemy(i) && balls[i].alive())
            .collect()
    }

    /// The live balls of the other side, in order of `key` (in their order where two are level).
    fn enemies_by(&self, key: impl Fn(&BallState) -> f64) -> Vec<usize> {
        let balls = &self.shot.world.balls;
        let mut enemies: Vec<(usize, f64)> = (0..balls.len())
            .filter(|&i| self.shot.enemy(i) && balls[i].alive())
            .map(|i| (i, key(&balls[i])))
            .collect();
        enemies.sort_by(|a, b| a.1.total_cmp(&b.1));
        enemies.into_iter().map(|(i, _)| i).collect()
    }

    /// Marks where the normal attack in the plan struck: at each of its hits.
    fn mark_struck(&mut self) {
        let struck: Vec<_> = (self.shot.plan.hits.iter()).map(|h| (h.slot, [h.x, h.y])).collect();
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

/// The eighth of the ball `k` places down the order (from 0) of a special that goes from ball to ball, its beat on
/// `slot`: an eighth later for each, at most the last.
fn eighth(slot: u8, k: usize) -> u8 {
    u8::try_from(k).map_or(LAST_SLOT, |k| slot.saturating_add(k).min(LAST_SLOT))
}

/// Where the way from `from` along the unit vector `way` leaves the page: its point on the page's edge.
fn to_edge(from: [f64; 2], way: [f64; 2]) -> [f64; 2] {
    add(from, scale(way, room(from, way)))
}

#[cfg(test)]
mod tests;
