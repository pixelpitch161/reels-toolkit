//! What a normal shot does (design section 5.4): [`fire`] flies a fighter's attack along its path over the world and
//! plans what it would do there, its hits, bites, writes and pendings on the eighths of the turn's hit bar, without
//! changing anything; [`crate::world::apply`] lands the plan. A team brain fires many plans on copies of the world to
//! weigh them, so `fire` is pure and cheap.
//!
//! A shot walks its path ([`crate::flight::path`]) point by point from the shooter's rim. It touches a ball at the
//! first point within [`BALL_R`] of the ball's middle (never the shooter's, never a popped ball's). What it touches first
//! is its first contact, which lands on the one (slot 0); a path that touches nothing is a miss. Friendly fire: a friend
//! is hit like an enemy on the line, in a blast, by a chain's jump and by a boomerang coming back.
//!
//! No note stops a shot. Where its way enters cover it bites a hole of radius 16 and flies on, with half of all its
//! numbers. Four kinds are not halved: a pierce, which goes through (and through domes too); a dig, which bites a tunnel
//! through all the cover on its way, a hole of radius 9 every 6; a homing shot, which swims round notes, and a stepping
//! one, which walks over them, and so leave them whole. A lobbed shot flies over notes and balls and touches only the
//! ball it is aimed at. What a side wrote itself none of its shots meets.
//!
//! What it does at its first contact, by its landing, every number times `dmg`, on each of the attack's beats:
//!
//! - Plain: 130 to the ball. A plain shot that flew off the page's edge bounces on from its ball to the nearest other
//!   enemy, for half, on beat two.
//! - Area: 110 to the ball, and a ring round its middle that reaches every other ball but the shooter whose edge is
//!   within the ring's radius (100, or 80 for a small blast) on beat two: as hard at the middle, falling to half at its
//!   edge. It bites a hole at the middle.
//! - Pierce: 115 to the ball, and on through the balls behind, each taking 0.75 of the one before; from its last enemy it
//!   glances on to the nearest other one within 180, for half, on beat two or an eighth after its last.
//! - Chain: 100 to the ball, then up to 2 jumps, each straight (through cover) to the nearest live ball within 150 of
//!   the ball it leaves that the chain has not hit, either side but never the shooter, taking 0.8 of the hit before,
//!   on the next eighth.
//! - Split: 70 to the ball, then three pieces of 45 from where it hit, one each at the nearest other enemies within 180,
//!   straight and through cover, on the eighths 1, 2 and 3; a piece that finds none left falls on the ball itself.
//! - Sticky: 55 to the ball now and 95 left on it, to go off at the next turn's aim.
//! - Makes cover: 110 to the ball, and a note head (size 0.6, unturned) written 46 from its middle toward the
//!   shooter's.
//! - Dig: 120 to the ball. A dig that reaches no ball is a miss but for its tunnel.
//!
//! A boomerang flies on past the balls it hits, out and back to the shooter. A contact after the first (a pierce's next
//! ball, a boomerang's later one) is a plain hit of the landing's damage (falling off for a pierce) on the eighth the
//! shot gets there, flying on as fast as it flew to its first contact: at least one after the contact before, at most 7.
//! A shot touches each ball once.
//!
//! Where a side's last shot hit the ball its shot before hit, and so on, the shots make a chord ([`ring_chord`]).

use serde::{Deserialize, Serialize};

use crate::flight::{self, Path};
use crate::geom::{add, dist, dist2, scale, sub, unit};
use crate::kit::{Attack, Flight, Landing, base_damage};
use crate::page::{BALL_R, CoverPiece, PieceKind};
use crate::record::{Chord, HitKind};
use crate::world::{BallState, Pending, StatusKind, World};

/// The hole a shot bites where it enters cover: its radius.
const NOTE_BITE: f64 = 16.0;
/// What a shot has left of its numbers once it has flown through a note, or several.
const THROUGH_NOTE: f64 = 0.5;
/// An area blast's damage at the edge of its ring, as a share of its damage at the middle.
pub(crate) const BLAST_EDGE: f64 = 0.5;
/// How many eighths after the blast its ring reaches the other balls: beat two.
const RING_AFTER: u8 = 2;
/// An area blast's bite at its middle, as a share of its ring's radius: a hole of 38, 30 for a small blast.
const BLAST_BITE: f64 = 0.38;
/// A pierce's falloff: each ball after the first takes this share of the one before.
const PIERCE_ON: f64 = 0.75;
/// How far a pierce glances on from its last ball, middle to middle.
const GLANCE_REACH: f64 = 180.0;
/// What a pierce that glances on, or a shot that bounces on, does to the next ball: this share of its landing's damage.
const GLANCE: f64 = 0.5;
/// The eighth a glance or a bounce lands on, where its shot's last contact came before: beat two.
const GLANCE_SLOT: u8 = 2;
/// A chain's jumps: at most this many.
const CHAIN_JUMPS: usize = 2;
/// How far a chain jumps, middle to middle.
const CHAIN_REACH: f64 = 150.0;
/// A chain's falloff: each jump takes this share of the hit before.
const CHAIN_ON: f64 = 0.8;
/// The eighths a split's pieces land on.
const PIECES: [u8; 3] = [1, 2, 3];
/// How far a split's piece seeks a ball, from the middle of the ball the shot hit to its middle.
const PIECE_REACH: f64 = 180.0;
/// What a split's piece does to the ball it hits.
const PIECE_DAMAGE: f64 = 45.0;
/// What a sticky shot leaves on the ball, to go off later.
const STICKY_LATER: f64 = 95.0;
/// The note head a makes-cover shot writes: its size.
const NOTE_SIZE: f64 = 0.6;
/// How far from the middle of the ball it hit a makes-cover shot writes its note, toward the shooter's middle.
const NOTE_GAP: f64 = 46.0;
/// A dig's tunnel: the radius of its bites.
const TUNNEL_R: f64 = 9.0;
/// How far apart along its path a dig bites its tunnel.
const TUNNEL_EVERY: f64 = 6.0;
/// How much short of [`TUNNEL_EVERY`] still counts as there: a path's points are 2 apart but for rounding.
pub(crate) const NEAR: f64 = 1e-9;
/// The last eighth of the hit bar.
pub(crate) const LAST_SLOT: u8 = 7;
/// What joins a chord: the ball rings after its second shot in a row by this share of what that shot did there, and
/// after the third, which closes the chord, by this.
const CHORD: [f64; 2] = [0.25, 0.5];
/// How many eighths after the shot's last blow on it the ball rings: a beat.
const CHORD_AFTER: u8 = 2;

/// A shot's plan: what it would do to the world, on the eighths of its turn's hit bar (slots 0 to 7, 0 the one).
/// Every damage in it is already multiplied by the shot's `dmg`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Planned {
    /// The ball whose shot it is: its index in [`World::balls`].
    pub by: usize,
    /// Whether it goes through domes, breaking them: a normal pierce does.
    pub pierces: bool,
    /// Its hits on balls, in slot order.
    pub hits: Vec<PlannedHit>,
    /// Its bites out of the cover, in slot order.
    pub bites: Vec<PlannedBite>,
    /// The cover it writes on the page.
    pub writes: Vec<CoverPiece>,
    /// The statuses it sets on balls, by ball (none for a normal shot).
    pub status: Vec<(usize, StatusKind)>,
    /// The damage it leaves on balls to go off later, by ball.
    pub pending: Vec<(usize, Pending)>,
    /// The ways it flies: the shot's own, then the ways from a ball it hit to the next (its split's pieces', its chain's
    /// jumps', a glance's).
    pub traces: Vec<Trace>,
    /// The marks it leaves on the page where it struck, in slot order: a special's (none for a normal shot).
    pub marks: Vec<PlannedMark>,
}

/// A planned hit on a ball.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlannedHit {
    /// The eighth of the hit bar it lands on: 0 is the one.
    pub slot: u8,
    /// The ball: its index in [`World::balls`].
    pub ball: usize,
    /// The HP it takes off, before a dome or the ball's HP stops it.
    pub damage: f64,
    /// Where it lands, across the page: where the shot touched the ball, or for a blast's hit on another ball, the
    /// point of that ball's edge facing the blast's middle.
    pub x: f64,
    /// Where it lands, down the page.
    pub y: f64,
    /// Why it hits the ball.
    pub kind: HitKind,
}

/// A planned bite out of the cover: it opens every cover cell whose middle lies within `r` of (`x`, `y`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlannedBite {
    /// The eighth of the hit bar it lands on, 0 the one; for a bite on the way ([`PlannedBite::on_way`]) the eighth that
    /// way first touches a ball on.
    pub slot: u8,
    /// Its middle, across the page.
    pub x: f64,
    /// Its middle, down the page.
    pub y: f64,
    /// Its radius.
    pub r: f64,
    /// Where the shot bites it in passing: how far along its way to its first contact, as a share of that way. `None`
    /// for a bite where it lands.
    pub on_way: Option<f64>,
}

/// A mark a special leaves on the page where it struck (design 5.6, SV2): a burn, a crack or a ring of ink that stays
/// to the end of the match.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlannedMark {
    /// The eighth of the hit bar it is made on: 0 is the one.
    pub slot: u8,
    /// Its middle, across the page.
    pub x: f64,
    /// Its middle, down the page.
    pub y: f64,
    /// Its radius.
    pub r: f64,
}

/// A way a shot flies, for the picture: the shot's own, a split's piece's, a chain's jump's or a glance's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    /// How it flies: a piece, a jump and a glance fly straight.
    pub flight: Flight,
    /// Its path as far as it flew: up to the contact that stopped it, or all of it where nothing did. A boomerang
    /// stopped before its turning point has no `back_from`.
    pub path: Path,
    /// Each ball it touched along it, in order: how far along the path that lies, as a share of the path's length (1 on
    /// a path of no length), and its slot.
    pub contacts: Vec<(f64, u8)>,
    /// Where it starts from a hit rather than from the shooter. `None` for a way from the shooter, which leaves in the
    /// aim bar so that it lands on its first contact's slot, and in a record written before it was kept.
    #[serde(default)]
    pub from: Option<Start>,
}

/// Where a way starts that starts from a hit: a split's piece, a chain's jump, a glance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Start {
    /// The ball whose hit it starts from.
    pub ball: usize,
    /// The eighth of the hit bar it leaves on.
    pub slot: u8,
}

/// Plans the normal attack `attack` of the ball `shooter` (its index in [`World::balls`]) aimed at `aim`, flying in
/// the shape `variant`, its numbers multiplied by `dmg` (see the module's notes). Its first trace is the shot's own.
pub fn fire(world: &World, shooter: usize, attack: &Attack, dmg: f64, variant: u8, aim: [f64; 2]) -> Planned {
    let mut shot = Shot::new(world, shooter, dmg);
    let from = shot.spot(shooter);
    let mut path = flight::path(attack.flight, variant, from, aim);
    let landing = attack.landing;
    let rule = Rule {
        through_balls: landing == Landing::Pierce || path.back_from.is_some(),
        digs: landing == Landing::Dig,
    };
    let past = if attack.lobs {
        all_but(world, aim)
    } else {
        vec![shooter]
    };
    let walk = walk(world, shooter, &path.pts, &past, rule);
    path.pts.truncate(walk.end + 1);
    path.back_from = path.back_from.filter(|&k| k <= walk.end);
    let far = lengths(&path.pts);
    let length = far[walk.end];
    let first = walk.balls.first().map_or(walk.end, |c| c.at);
    // where it bites in passing up to its first contact, and past it on the eighth it gets there
    let beats = flight::beats(attack.flight);
    let over = matches!(attack.flight, Flight::Homing | Flight::Steps) || attack.lobs;
    let bites = match (landing, over) {
        (Landing::Dig, _) => Some((&walk.tunnel, TUNNEL_R)),
        (_, true) => None,
        (_, false) => Some((&walk.enters, NOTE_BITE)),
    };
    for (&at, r) in bites.into_iter().flat_map(|(at, r)| at.iter().map(move |at| (at, r))) {
        if at <= first {
            shot.bite_on_way(0, path.pts[at], r, share(far[at], far[first]));
        } else {
            shot.bite(later_slot(far[first], far[at] - far[first], beats, 0), path.pts[at], r);
        }
    }
    // a note in its way takes half of it
    let halved = |at: usize| {
        let whole = over || matches!(landing, Landing::Pierce | Landing::Dig);
        !whole && walk.enters.first().is_some_and(|&e| e < at)
    };
    let base = base_damage(&landing);
    let (mut on, mut slot) = (1.0, 0);
    let mut contacts = Vec::with_capacity(walk.balls.len());
    for (k, &Contact { at, ball }) in walk.balls.iter().enumerate() {
        let p = path.pts[at];
        shot.dmg = dmg * if halved(at) { THROUGH_NOTE } else { 1.0 };
        if k == 0 {
            shot.land(attack, ball, p, heading(&path.pts, at, from));
        } else {
            slot = later_slot(far[first], far[at] - far[first], beats, slot);
            if landing == Landing::Pierce {
                on *= PIERCE_ON;
            }
            shot.hit(HitKind::Glance, slot, ball, base * on * shot.dmg, p);
        }
        contacts.push((share(far[at], length), slot));
    }
    let trace = Trace {
        flight: attack.flight,
        path,
        contacts,
        from: None,
    };
    shot.plan.traces.insert(0, trace);
    // how far it goes on to one more ball
    let reach = match landing {
        Landing::Pierce => Some(GLANCE_REACH),
        Landing::Plain if attack.flight == Flight::Bank => Some(f64::INFINITY),
        _ => None,
    };
    if let Some(reach) = reach {
        shot.glance(GLANCE * base * shot.dmg, reach);
    }
    shot.plan.pierces = landing == Landing::Pierce;
    shot.finish()
}

/// Every ball a lobbed shot at `aim` flies over: all but the one whose middle is within a radius of it.
pub(crate) fn all_but(world: &World, aim: [f64; 2]) -> Vec<usize> {
    (0..world.balls.len())
        .filter(|&i| dist2(spot(&world.balls[i]), aim) > BALL_R * BALL_R)
        .collect()
}

/// Adds to `plan` the note that joins the chord of its side, where one stands and the plan hits its ball: the ball rings a
/// beat after the plan's last blow there, by [`CHORD`]'s share of all of them. A dome over the ball takes the shot, and
/// nothing rings.
pub(crate) fn ring_chord(world: &World, plan: &mut Planned, chord: Option<Chord>) {
    let Some(chord) = chord else {
        return;
    };
    let ball = &world.balls[chord.ball];
    if ball.shield && !plan.pierces {
        return;
    }
    let Some(&last) = plan.hits.iter().rfind(|h| h.ball == chord.ball) else {
        return;
    };
    let slot = (last.slot + CHORD_AFTER).min(LAST_SLOT);
    let notes = chord.notes + 1;
    // after the others of its eighth
    let at = plan.hits.partition_point(|h| h.slot <= slot);
    plan.hits.insert(
        at,
        PlannedHit {
            slot,
            damage: 0.0,
            kind: HitKind::Chord(notes),
            ..last
        },
    );
    tune_chord(plan);
}

/// Sets the note that joins a chord in `plan`, where it has one, to its share of the plan's other blows on its ball as they
/// stand.
pub(crate) fn tune_chord(plan: &mut Planned) {
    let joined = |h: &PlannedHit| match h.kind {
        HitKind::Chord(notes) => Some(CHORD[usize::from(notes.clamp(2, 3)) - 2]),
        _ => None,
    };
    let Some((k, share)) = (plan.hits.iter().enumerate()).find_map(|(k, h)| joined(h).map(|share| (k, share))) else {
        return;
    };
    let ball = plan.hits[k].ball;
    let blows: f64 = (plan.hits.iter())
        .filter(|h| h.ball == ball && joined(h).is_none())
        .map(|h| h.damage)
        .sum();
    plan.hits[k].damage = share * blows;
}

/// A shot being planned: the world it flies over, its shooter (an index in [`World::balls`]), the multiplier on its
/// numbers and its plan so far.
pub(crate) struct Shot<'w> {
    pub(crate) world: &'w World,
    pub(crate) shooter: usize,
    pub(crate) dmg: f64,
    pub(crate) plan: Planned,
}

impl<'w> Shot<'w> {
    /// A shot of the ball `shooter`, its numbers multiplied by `dmg`, that plans nothing yet.
    pub(crate) fn new(world: &'w World, shooter: usize, dmg: f64) -> Shot<'w> {
        Shot {
            world,
            shooter,
            dmg,
            plan: Planned {
                by: shooter,
                ..Planned::default()
            },
        }
    }

    /// Where the ball `i` floats: its middle.
    pub(crate) fn spot(&self, i: usize) -> [f64; 2] {
        spot(&self.world.balls[i])
    }

    /// Whether the ball `i` is on the other side than the shooter.
    pub(crate) fn enemy(&self, i: usize) -> bool {
        self.world.balls[i].side != self.world.balls[self.shooter].side
    }

    /// Plans a hit of `damage` on the ball `ball` on `slot`, landing at `at`, as `kind` says why.
    pub(crate) fn hit(&mut self, kind: HitKind, slot: u8, ball: usize, damage: f64, at: [f64; 2]) {
        let [x, y] = at;
        self.plan.hits.push(PlannedHit {
            slot,
            ball,
            damage,
            x,
            y,
            kind,
        });
    }

    /// Plans a bite of radius `r` around `at` where the shot lands on `slot`.
    pub(crate) fn bite(&mut self, slot: u8, at: [f64; 2], r: f64) {
        self.tear(slot, at, r, None);
    }

    /// Plans a bite of radius `r` around `at`, `share` of the way to a contact on `slot`.
    pub(crate) fn bite_on_way(&mut self, slot: u8, at: [f64; 2], r: f64, share: f64) {
        self.tear(slot, at, r, Some(share));
    }

    /// Plans a bite.
    fn tear(&mut self, slot: u8, [x, y]: [f64; 2], r: f64, on_way: Option<f64>) {
        self.plan.bites.push(PlannedBite { slot, x, y, r, on_way });
    }

    /// The plan, its hits and bites in slot order (in the order they were planned within a slot).
    pub(crate) fn finish(mut self) -> Planned {
        self.plan.hits.sort_by_key(|h| h.slot);
        self.plan.bites.sort_by_key(|b| b.slot);
        self.plan
    }

    /// What `attack` does to the ball `b`, its first contact, touched at `at`, the shot flying `heading` there.
    fn land(&mut self, attack: &Attack, b: usize, at: [f64; 2], heading: [f64; 2]) {
        let base = base_damage(&attack.landing) * self.dmg;
        for &(slot, share) in attack.beats {
            self.hit(HitKind::Own, slot, b, base * share, at);
            if let Landing::Area { r } = attack.landing {
                self.ring(slot, b, r, base * share);
            }
        }
        match attack.landing {
            Landing::Chain => self.chain(b, base, attack.beats.last().map_or(0, |b| b.0)),
            Landing::Split => self.split(b, at),
            Landing::Sticky => {
                let pending = Pending {
                    damage: STICKY_LATER * self.dmg,
                    by: self.shooter,
                    from_turn: 0,
                };
                self.plan.pending.push((b, pending));
            }
            Landing::MakesCover => self.write_before(b, heading),
            _ => {}
        }
    }

    /// The ring of an area blast of `damage` that struck the ball `b` on `slot`: [`RING_AFTER`] eighths later every other
    /// live ball but the shooter whose edge is within `r` of that ball's middle takes it, less the farther its edge is,
    /// down to half at `r`, on its edge facing the middle. The blast bites [`BLAST_BITE`] of `r` out of the cover at the
    /// middle.
    fn ring(&mut self, slot: u8, b: usize, r: f64, damage: f64) {
        let world = self.world;
        let middle = self.spot(b);
        let later = (slot + RING_AFTER).min(LAST_SLOT);
        for (i, ball) in world.balls.iter().enumerate() {
            let edge = (dist(middle, spot(ball)) - BALL_R).max(0.0);
            if i == self.shooter || i == b || !ball.alive() || edge > r {
                continue;
            }
            let damage = damage * (1.0 - BLAST_EDGE * edge / r);
            self.hit(HitKind::Ring, later, i, damage, facing(spot(ball), middle));
        }
        self.bite(slot, middle, BLAST_BITE * r);
    }

    /// From the last enemy the shot has hit on to the nearest other enemy it has not, where one's middle is within `reach`
    /// of its middle: a hit of `damage` on beat two, or an eighth after the shot's last blow there where that comes later.
    /// Its way is a straight one from ball to ball. Returns the ball.
    pub(crate) fn glance(&mut self, damage: f64, reach: f64) -> Option<usize> {
        let struck: Vec<usize> = self.plan.hits.iter().map(|h| h.ball).collect();
        let last = *self.plan.hits.iter().rfind(|h| self.enemy(h.ball))?;
        let side = self.world.balls[last.ball].side;
        let (next, d) = self.world.nearest(side, last.ball, &struck)?;
        if d > reach {
            return None;
        }
        self.jump_on(
            HitKind::Glance,
            (last.ball, last.slot),
            GLANCE_SLOT.max(last.slot + 1),
            next,
            damage,
        );
        Some(next)
    }

    /// A blow of `damage` that goes from the ball `from`, hit on its slot, straight and through cover to the ball `to`,
    /// where it lands on `slot` (at most the last), with its way.
    pub(crate) fn jump_on(&mut self, kind: HitKind, from: (usize, u8), slot: u8, to: usize, damage: f64) -> [f64; 2] {
        let slot = slot.min(LAST_SLOT);
        let path = jump(self.spot(from.0), self.spot(to));
        let at = path.pts[path.pts.len() - 1];
        self.hit(kind, slot, to, damage, at);
        self.plan.traces.push(Trace {
            flight: Flight::Straight,
            path,
            contacts: vec![(1.0, slot)],
            from: Some(Start {
                ball: from.0,
                slot: from.1.min(slot.saturating_sub(1)),
            }),
        });
        at
    }

    /// A chain's jumps from the ball `first`, which took `damage` in all from the shot, its last hit on `slot`: up to
    /// [`CHAIN_JUMPS`], each from the ball it leaves to the nearest live ball within [`CHAIN_REACH`] of its middle
    /// that the chain has not hit (either side, never the shooter; the first in order where two are as near), taking
    /// [`CHAIN_ON`] of the hit before, on the next slot.
    fn chain(&mut self, first: usize, damage: f64, slot: u8) {
        let world = self.world;
        let (mut chained, mut damage, mut slot) = (vec![first], damage, slot);
        for _ in 0..CHAIN_JUMPS {
            let last = chained[chained.len() - 1];
            let from = self.spot(last);
            let next = (world.balls.iter().enumerate())
                .filter(|&(i, b)| b.alive() && i != self.shooter && !chained.contains(&i))
                .map(|(i, b)| (i, dist(from, spot(b))))
                .filter(|&(_, d)| d <= CHAIN_REACH)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((next, _)) = next else {
                break;
            };
            damage *= CHAIN_ON;
            self.jump_on(HitKind::Jump, (last, slot), slot + 1, next, damage);
            slot = (slot + 1).min(LAST_SLOT);
            chained.push(next);
        }
    }

    /// A split's three pieces from `at`, where the shot hit the ball `hit`: one each at the nearest other live enemies
    /// within [`PIECE_REACH`] of that ball, middle to middle, straight and through cover, for [`PIECE_DAMAGE`] on its
    /// slot. A piece that finds none left falls on the ball itself.
    fn split(&mut self, hit: usize, at: [f64; 2]) {
        let enemies = self.world.balls[self.shooter].side.other();
        let mut past = Vec::new();
        for slot in PIECES {
            let damage = PIECE_DAMAGE * self.dmg;
            match (self.world.nearest(enemies, hit, &past)).filter(|&(_, d)| d <= PIECE_REACH) {
                Some((next, _)) => {
                    self.jump_on(HitKind::Piece, (hit, 0), slot, next, damage);
                    past.push(next);
                }
                None => self.hit(HitKind::Piece, slot, hit, damage, at),
            }
        }
    }

    /// Makes cover: a note head written [`NOTE_GAP`] from the middle of the ball `hit` toward the shooter's (back
    /// along `heading`, the shot's way where it hit, were the two middles one).
    fn write_before(&mut self, hit: usize, heading: [f64; 2]) {
        let ball = self.spot(hit);
        let toward = unit(sub(self.spot(self.shooter), ball)).unwrap_or(scale(heading, -1.0));
        let [x, y] = add(ball, scale(toward, NOTE_GAP));
        self.plan.writes.push(CoverPiece {
            kind: PieceKind::NoteHead,
            x,
            y,
            s: NOTE_SIZE,
            rot: 0.0,
        });
    }
}

/// A ball a walk touched: the index of the point of the way where it touched it, and the ball's in [`World::balls`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Contact {
    pub(crate) at: usize,
    pub(crate) ball: usize,
}

/// How a walk goes on past what it touches. A walk touches each ball once, but it sees only its own contacts: a
/// boomerang with a blast, chain or split landing would hit again on its way back the balls those effects hit (no kit
/// has that combination today).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rule {
    /// Through balls, touching each once (a pierce, a boomerang); else a ball stops it.
    pub(crate) through_balls: bool,
    /// Whether it bites a tunnel through cover (a dig).
    pub(crate) digs: bool,
}

/// What a walk along a way met.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Walk {
    /// The balls it touched, in order along the way.
    pub(crate) balls: Vec<Contact>,
    /// The points where it entered cover: on it, and not at the point before.
    pub(crate) enters: Vec<usize>,
    /// The points where a dig bit its tunnel: its first point on cover and every [`TUNNEL_EVERY`] after while on
    /// cover.
    pub(crate) tunnel: Vec<usize>,
    /// The index of the last point the shot reached: where it stopped, or the way's last point.
    pub(crate) end: usize,
}

/// Walks the way `pts` of a shot of the ball `shooter` point by point. It touches a ball at the first point within
/// [`BALL_R`] of the ball's middle (the nearest one where two are), unless the ball has popped, is in `skip` or was
/// touched already; it stops there, but where `rule` lets it on. No cover stops it; what the shooter's side wrote it does
/// not even meet.
pub(crate) fn walk(world: &World, shooter: usize, pts: &[[f64; 2]], skip: &[usize], rule: Rule) -> Walk {
    let side = world.balls[shooter].side;
    let mut walk = Walk {
        balls: Vec::new(),
        enters: Vec::new(),
        tunnel: Vec::new(),
        end: pts.len().saturating_sub(1),
    };
    // whether the point before was on cover, and how far the way has gone since the tunnel's last bite
    let (mut inside, mut since_bite) = (false, f64::INFINITY);
    for (i, &p) in pts.iter().enumerate() {
        if let Some(ball) = ball_at(world, p, skip, &walk.balls) {
            walk.balls.push(Contact { at: i, ball });
            if !rule.through_balls {
                walk.end = i;
                break;
            }
        }
        if rule.digs && i > 0 {
            since_bite += dist(pts[i - 1], p);
        }
        let on = world.cover.solid_for(side, p[0], p[1]);
        if on && !inside {
            walk.enters.push(i);
        }
        if on && rule.digs && since_bite >= TUNNEL_EVERY - NEAR {
            walk.tunnel.push(i);
            since_bite = 0.0;
        }
        inside = on;
    }
    walk
}

/// The ball a walk touches at `p`: the live ball nearest `p` within [`BALL_R`] of it, of those not in `skip` and not
/// among the walk's contacts so far.
fn ball_at(world: &World, p: [f64; 2], skip: &[usize], before: &[Contact]) -> Option<usize> {
    let mut nearest: Option<(usize, f64)> = None;
    for (i, b) in world.balls.iter().enumerate() {
        // squared distances: a walk asks this at every point
        let d = dist2(spot(b), p);
        if d <= BALL_R * BALL_R
            && nearest.is_none_or(|(_, n)| d < n)
            && b.alive()
            && !skip.contains(&i)
            && !before.iter().any(|c| c.ball == i)
        {
            nearest = Some((i, d));
        }
    }
    nearest.map(|(i, _)| i)
}

/// A way from the ball whose middle is `from` to the ball whose middle is `to`: straight from the first's rim, through
/// cover, cut where it first touches the second (within [`BALL_R`] of its middle), which is where it lands.
pub(crate) fn jump(from: [f64; 2], to: [f64; 2]) -> Path {
    let mut path = flight::path(Flight::Straight, 0, from, to);
    let touch = path
        .pts
        .iter()
        .position(|&p| dist2(p, to) <= BALL_R * BALL_R)
        .unwrap_or(path.pts.len() - 1);
    path.pts.truncate(touch + 1);
    path
}

/// Where a ball floats: its middle.
pub(crate) fn spot(b: &BallState) -> [f64; 2] {
    [b.x, b.y]
}

/// How far along `pts` each of its points lies: as many as there are points.
pub(crate) fn lengths(pts: &[[f64; 2]]) -> Vec<f64> {
    let mut length = 0.0;
    (0..pts.len())
        .map(|i| {
            if i > 0 {
                length += dist(pts[i - 1], pts[i]);
            }
            length
        })
        .collect()
}

/// `l` as a share of `length`: 1 where `length` is 0.
pub(crate) fn share(l: f64, length: f64) -> f64 {
    if length > 0.0 { l / length } else { 1.0 }
}

/// The slot of a contact `extra` along the shot's path past its first contact, which it reached `first` along the
/// path on the one, `beats` beats after it left: the eighth it gets there flying on at that speed (2 eighths a beat),
/// at least one after `before`, the slot of the contact before, and at most the last.
fn later_slot(first: f64, extra: f64, beats: f64, before: u8) -> u8 {
    let eighths = if first > 0.0 {
        (2.0 * beats * extra / first).round()
    } else {
        f64::from(LAST_SLOT)
    };
    // a whole number from before + 1 to 7
    eighths.max(f64::from(before) + 1.0).min(f64::from(LAST_SLOT)) as u8
}

/// The way `pts` goes at its point `i`: from the point before it (from `from` at the first point).
fn heading(pts: &[[f64; 2]], i: usize, from: [f64; 2]) -> [f64; 2] {
    let before = if i > 0 { pts[i - 1] } else { from };
    unit(sub(pts[i], before)).unwrap_or([1.0, 0.0])
}

/// The point of the ball whose middle is `c` nearest `p`: `p` itself inside the ball, else its edge facing `p`.
pub(crate) fn facing(c: [f64; 2], p: [f64; 2]) -> [f64; 2] {
    let d = dist(c, p);
    if d <= BALL_R {
        p
    } else {
        add(c, scale(sub(p, c), BALL_R / d))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Side::{A, B};
    use crate::kit::Beat;
    use crate::testing::{OWNER, SHOOTER, ball, duel, head, world};
    use crate::world::apply;
    use Flight::{Bank, Boomerang, Homing, Steps, Straight};

    /// An attack that flies `flight` and lands `landing`, once.
    fn attack(flight: Flight, landing: Landing) -> Attack {
        Attack {
            name: "TEST",
            flight,
            landing,
            beats: &[(0, 1.0)],
            lobs: false,
        }
    }

    /// The plan's hits as (slot, ball, damage to a millionth, kind).
    fn hits(p: &Planned) -> Vec<(u8, usize, f64, HitKind)> {
        (p.hits.iter())
            .map(|h| (h.slot, h.ball, (h.damage * 1e6).round() / 1e6, h.kind))
            .collect()
    }

    /// The plan's bites as (slot, radius).
    fn bites(p: &Planned) -> Vec<(u8, f64)> {
        p.bites.iter().map(|b| (b.slot, b.r)).collect()
    }

    /// Whether two points are one but for rounding.
    fn same(a: [f64; 2], b: [f64; 2]) -> bool {
        dist(a, b) < 1e-9
    }

    /// A plain shot hits the first ball on its line on the one, not the one it aims at, where its path first comes within a
    /// radius of the ball's middle, and its trace stops there; a ball that has popped it flies through. An attack of
    /// several beats strikes them all there. Aimed where nothing is, it is a miss whose trace is all of its path.
    #[test]
    fn plain_hits_first_ball_on_line() {
        let mut w = duel(&[[400.0, 321.0], [600.0, 321.0], [300.0, 321.0]], &[]);
        w.balls[3].hp = 0.0;
        let plain = attack(Straight, Landing::Plain);
        let p = fire(&w, 0, &plain, 1.5, 0, [600.0, 321.0]);
        assert_eq!(hits(&p), [(0, 1, 195.0, HitKind::Own)]);
        assert!(same([p.hits[0].x, p.hits[0].y], [379.0, 321.0]) && p.bites.is_empty());
        let [trace] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        assert_eq!((&trace.contacts[..], trace.path.pts.len()), (&[(1.0, 0)][..], 119));

        let twice: &[Beat] = &[(0, 0.3), (3, 1.5)];
        let p = fire(&w, 0, &Attack { beats: twice, ..plain }, 1.0, 0, [600.0, 321.0]);
        assert_eq!(hits(&p), [(0, 1, 39.0, HitKind::Own), (3, 1, 195.0, HitKind::Own)]);

        let miss = fire(&w, 0, &plain, 1.0, 0, [600.0, 150.0]);
        assert!(miss.hits.is_empty() && miss.traces[0].contacts.is_empty());
        assert_eq!(miss.traces[0].path, flight::path(Straight, 0, SHOOTER, [600.0, 150.0]));
    }

    /// No note stops a shot: where its way enters one it bites a hole of 16 in passing, and lands with half of all it does,
    /// however many notes it flew through, on the same beats. A shot that swims round notes, walks over them or is lobbed
    /// leaves them whole and keeps its strength; a pierce and a dig keep theirs too.
    #[test]
    fn a_note_takes_half_and_stops_nothing() {
        // the first is on the shot's row from x 241 on, the second behind it
        let notes = [head(261.0, 321.0, 0.8), head(320.0, 321.0, 0.6)];
        let w = duel(&[[400.0, 321.0]], &notes);
        let aim = [400.0, 321.0];
        let p = fire(&w, 0, &attack(Straight, Landing::Plain), 1.0, 0, aim);
        assert_eq!(hits(&p), [(0, 1, 65.0, HitKind::Own)]);
        assert_eq!(bites(&p), [(0, 16.0), (0, 16.0)]);
        assert!(same([p.bites[0].x, p.bites[0].y], [241.0, 321.0]));
        let share = p.bites[0].on_way.expect("bitten in passing");
        assert!((share - (241.0 - 143.0) / (379.0 - 143.0)).abs() < 1e-9, "{share}");
        for whole in [
            attack(Homing, Landing::Plain),
            attack(Steps, Landing::Plain),
            Attack {
                lobs: true,
                ..attack(Straight, Landing::Plain)
            },
        ] {
            let p = fire(&w, 0, &whole, 1.0, 0, aim);
            assert_eq!(
                (hits(&p), p.bites.len()),
                (vec![(0, 1, 130.0, HitKind::Own)], 0),
                "{whole:?}"
            );
        }
        let through = fire(&w, 0, &attack(Straight, Landing::Pierce), 1.0, 0, aim);
        assert_eq!((through.hits[0].damage, through.bites.len()), (115.0, 2));
        // a dig bites its way open, a small hole every 6
        let dig = fire(&w, 0, &attack(Straight, Landing::Dig), 1.0, 0, aim);
        assert!(dig.hits[0].damage == 120.0 && dig.bites.len() > 6 && dig.bites.iter().all(|b| b.r == 9.0));
        let mut dug = w.clone();
        apply(&mut dug, &dig, OWNER);
        assert!((0..118).all(|k| !dug.cover.solid(143.0 + 2.0 * f64::from(k), 321.0)));
    }

    /// A lobbed shot flies over every ball but the one it is aimed at.
    #[test]
    fn a_lobbed_shot_touches_only_its_aim() {
        let w = duel(&[[300.0, 321.0], [500.0, 321.0]], &[]);
        let mortar = Attack {
            lobs: true,
            ..attack(Straight, Landing::Area { r: 100.0 })
        };
        let p = fire(&w, 0, &mortar, 1.0, 0, [500.0, 321.0]);
        assert_eq!(hits(&p), [(0, 2, 110.0, HitKind::Own)]);
    }

    /// An area blast's ring reaches on beat two every other ball but the shooter whose edge is within its radius, a friend
    /// too: as hard at the middle, falling to half at its edge. It bites a hole at the middle on the one.
    #[test]
    fn a_blast_rings_on_beat_two() {
        // edges 78 and 100 from the blast's middle, and one just past
        let mut w = duel(&[[400.0, 321.0], [500.0, 321.0], [400.0, 199.0], [277.5, 321.0]], &[]);
        w.balls[3].side = A;
        w.balls[4].y = 319.0;
        let p = fire(
            &w,
            0,
            &attack(Straight, Landing::Area { r: 100.0 }),
            1.0,
            0,
            [400.0, 321.0],
        );
        // (the shot meets the ball at 277.5 first: lob it over)
        assert_eq!(p.hits[0].ball, 4);
        let lob = Attack {
            lobs: true,
            ..attack(Straight, Landing::Area { r: 100.0 })
        };
        let p = fire(&w, 0, &lob, 1.0, 0, [400.0, 321.0]);
        let want = [
            (0, 1, 110.0, HitKind::Own),
            (2, 2, 110.0 * (1.0 - 0.5 * 0.78), HitKind::Ring),
            (2, 3, 55.0, HitKind::Ring),
        ];
        assert_eq!(hits(&p), want);
        assert_eq!(bites(&p), [(0, 38.0)]);
        // the ring lands on the edge facing the middle
        assert!(same([p.hits[1].x, p.hits[1].y], [478.0, 321.0]));
    }

    /// A pierce goes on through the balls behind for 0.75 of the one before, and from its last enemy it glances on to the
    /// nearest other one within 180, for half, on beat two or an eighth after its last; it goes through a dome.
    #[test]
    fn a_pierce_glances_on() {
        let pierce = attack(Straight, Landing::Pierce);
        let mut w = duel(&[[400.0, 321.0], [450.0, 321.0], [560.0, 200.0]], &[]);
        let p = fire(&w, 0, &pierce, 1.0, 0, [400.0, 321.0]);
        assert_eq!(p.hits.len(), 3, "{p:?}");
        assert_eq!(
            (p.hits[1].ball, p.hits[1].damage, p.hits[1].kind),
            (2, 86.25, HitKind::Glance)
        );
        let last = p.hits[2];
        assert_eq!((last.ball, last.damage, last.kind), (3, 57.5, HitKind::Glance));
        assert!(last.slot >= 2 && last.slot > p.hits[1].slot);
        let way = p.traces.last().expect("its way");
        assert_eq!(way.from.map(|s| s.ball), Some(2));
        w.balls[1].shield = true;
        let done = apply(&mut w, &p, OWNER);
        assert!(!w.balls[1].shield && done.landed.iter().all(|l| !l.shielded));

        let far = duel(&[[300.0, 321.0], [500.0, 221.0]], &[]);
        let p = fire(&far, 0, &pierce, 1.0, 0, [300.0, 321.0]);
        assert_eq!(p.hits.len(), 1, "224 is past its reach");
    }

    /// A plain shot off the page's edge bounces on to the nearest other enemy, however far, for half on beat two.
    #[test]
    fn a_bank_bounces_on() {
        let w = duel(&[[500.0, 196.0], [640.0, 60.0]], &[]);
        let p = fire(&w, 0, &attack(Bank, Landing::Plain), 1.0, 0, [500.0, 196.0]);
        assert_eq!(hits(&p), [(0, 1, 130.0, HitKind::Own), (2, 2, 65.0, HitKind::Glance)]);
        let alone = duel(&[[500.0, 196.0]], &[]);
        let p = fire(&alone, 0, &attack(Bank, Landing::Plain), 1.0, 0, [500.0, 196.0]);
        assert_eq!(p.hits.len(), 1);
    }

    /// A chain jumps twice at most, straight and through cover, each to the nearest ball within 150 it has not hit, never the
    /// shooter, for 0.8 of the hit before, an eighth apart.
    #[test]
    fn a_chain_jumps_on() {
        let w = duel(
            &[[400.0, 321.0], [500.0, 321.0], [500.0, 221.0], [600.0, 221.0]],
            &[head(450.0, 321.0, 0.6)],
        );
        let p = fire(&w, 0, &attack(Straight, Landing::Chain), 1.0, 0, [400.0, 321.0]);
        assert_eq!(
            hits(&p),
            [
                (0, 1, 100.0, HitKind::Own),
                (1, 2, 80.0, HitKind::Jump),
                (2, 3, 64.0, HitKind::Jump)
            ]
        );
        assert!(p.bites.is_empty() && p.traces.len() == 3);
    }

    /// A split's three pieces seek the nearest other enemies within 180, one each on the eighths after the one, and those
    /// that find none left fall on the ball it hit.
    #[test]
    fn a_splits_pieces_seek() {
        let w = duel(&[[400.0, 321.0], [400.0, 150.0], [590.0, 321.0]], &[]);
        let p = fire(&w, 0, &attack(Straight, Landing::Split), 1.0, 0, [400.0, 321.0]);
        assert_eq!(
            hits(&p),
            [
                (0, 1, 70.0, HitKind::Own),
                (1, 2, 45.0, HitKind::Piece),
                (2, 1, 45.0, HitKind::Piece),
                (3, 1, 45.0, HitKind::Piece)
            ]
        );
    }

    /// A sticky shot leaves 95 on the ball. A shot that makes cover writes a note before the ball it hit, which its own side
    /// shoots through whole and the other side only by half.
    #[test]
    fn what_a_shot_leaves_behind() {
        let mut w = duel(&[[400.0, 321.0]], &[]);
        let p = fire(&w, 0, &attack(Straight, Landing::Sticky), 2.0, 0, [400.0, 321.0]);
        assert_eq!(
            (p.hits[0].damage, p.pending[0].0, p.pending[0].1.damage),
            (110.0, 1, 190.0)
        );

        let fence = attack(Straight, Landing::MakesCover);
        let p = fire(&w, 0, &fence, 1.0, 0, [400.0, 321.0]);
        assert_eq!(p.writes, [head(354.0, 321.0, 0.6)]);
        apply(&mut w, &p, OWNER);
        assert!(w.cover.solid(354.0, 321.0));
        let plain = attack(Straight, Landing::Plain);
        let ours = fire(&w, 0, &plain, 1.0, 0, [400.0, 321.0]);
        assert_eq!((ours.hits[0].damage, ours.bites.len()), (130.0, 0));
        let theirs = fire(&w, 1, &plain, 1.0, 0, SHOOTER);
        assert_eq!((theirs.hits[0].damage, theirs.bites.len()), (65.0, 1));
    }

    /// A boomerang flies on through the ball it hits, out and back to the shooter: a ball on its way back takes a hit too,
    /// on the eighth the shot gets there, and no ball is hit twice.
    #[test]
    fn a_boomerang_hits_on_the_way_back() {
        let aim = [500.0, 321.0];
        let way = flight::path(Boomerang, 0, SHOOTER, aim);
        let turn = way.back_from.expect("a boomerang turns");
        // a friend halfway home, far from the way out
        let home = way.pts[turn + (way.pts.len() - turn) / 2];
        assert!(way.pts[..=turn].iter().all(|&q| dist(q, home) > 2.0 * BALL_R));
        let w = world(vec![ball(A, 0, SHOOTER), ball(A, 1, home), ball(B, 0, aim)], &[]);
        let p = fire(&w, 0, &attack(Boomerang, Landing::Plain), 1.0, 0, aim);
        let struck: Vec<_> = p.hits.iter().map(|h| (h.ball, h.kind)).collect();
        assert_eq!(struck, [(2, HitKind::Own), (1, HitKind::Glance)]);
        assert!(p.hits[1].slot >= 1 && p.traces[0].path == way);
    }

    /// The chord: a plan that hits the ball its side is on rings there a beat after its last blow, by a quarter of all it
    /// does there for the second in a row and half for the third; not where a dome takes the shot, nor where it hits other
    /// balls. The bar ends it at the latest.
    #[test]
    fn a_chord_rings_a_beat_later() {
        let mut w = duel(&[[400.0, 321.0], [600.0, 100.0]], &[]);
        let twice: &[Beat] = &[(0, 0.4), (1, 0.6)];
        let shot = Attack {
            beats: twice,
            ..attack(Straight, Landing::Plain)
        };
        let plan = fire(&w, 0, &shot, 1.0, 0, [400.0, 321.0]);
        let on = |w: &World, ball: usize, notes: u8| {
            let mut plan = plan.clone();
            ring_chord(w, &mut plan, Some(Chord { ball, notes }));
            hits(&plan)[2..].to_vec()
        };
        assert_eq!(on(&w, 1, 1), [(3, 1, 32.5, HitKind::Chord(2))]);
        assert_eq!(on(&w, 1, 2), [(3, 1, 65.0, HitKind::Chord(3))]);
        assert_eq!(on(&w, 2, 1), []);
        w.balls[1].shield = true;
        assert_eq!(on(&w, 1, 1), []);
        w.balls[1].shield = false;
        let late = Attack {
            beats: &[(6, 1.0)],
            ..shot
        };
        let mut plan = fire(&w, 0, &late, 1.0, 0, [400.0, 321.0]);
        ring_chord(&w, &mut plan, Some(Chord { ball: 1, notes: 1 }));
        assert_eq!(plan.hits.last().map(|h| h.slot), Some(7));
    }

    /// Every fighter's attack on pages as matches draw them (3 a side, half cover, one ball popped), from every ball at every
    /// enemy in every shape: the same shot plans the same, always hits a ball, on the eighths of the bar in order, never the
    /// shooter nor a popped one, and touches something with its first trace.
    #[test]
    fn every_kit_plans_on_a_real_page() {
        use crate::kit::KITS;
        use crate::page::{cover_pieces, spots};
        use bf_core::rng::Generator;

        let mut rng = Generator::new(1);
        let placed = spots(3, &mut rng);
        let cover = cover_pieces(0.5, 0.5, &placed, &mut rng);
        let balls = placed.iter().map(|s| ball(s.side, s.idx, [s.x, s.y])).collect();
        let mut w = world(balls, &cover);
        w.balls[4].hp = 0.0;
        for kit in KITS.iter() {
            for (shooter, me) in w.balls.iter().enumerate().filter(|(_, b)| b.alive()) {
                for target in w.balls.iter().filter(|b| b.side != me.side && b.alive()) {
                    for variant in 0..flight::variants(kit.attack.flight) {
                        let aim = [target.x, target.y];
                        let p = fire(&w, shooter, &kit.attack, 1.0, variant, aim);
                        let what = format!("{} from {shooter} at {aim:?}, {variant}", kit.fighter);
                        assert_eq!(fire(&w, shooter, &kit.attack, 1.0, variant, aim), p, "{what}");
                        assert!(p.hits.is_sorted_by_key(|h| h.slot) && p.bites.is_sorted_by_key(|b| b.slot));
                        assert!(
                            !p.hits.is_empty() && p.hits.iter().all(|h| h.slot <= LAST_SLOT),
                            "{what}"
                        );
                        for h in &p.hits {
                            assert!(h.ball != shooter && w.balls[h.ball].alive() && h.damage > 0.0, "{what}");
                        }
                        assert!(!p.traces[0].contacts.is_empty(), "{what}");
                        for t in &p.traces {
                            let shares: Vec<f64> = t.contacts.iter().map(|c| c.0).collect();
                            assert!(
                                shares.is_sorted() && shares.iter().all(|s| (0.0..=1.0).contains(s)),
                                "{what}"
                            );
                        }
                    }
                }
            }
        }
    }
}
