//! What a normal shot does (design section 5.4): [`fire`] flies a fighter's attack along its path over the world and
//! plans what it would do there, its hits, bites, writes and pendings on the eighths of the turn's hit bar, without
//! changing anything; [`crate::world::apply`] lands the plan. A team brain fires many plans on copies of the world to
//! weigh them, so `fire` is pure and cheap.
//!
//! A shot walks its path ([`crate::flight::path`]) point by point from the shooter's rim. It touches a ball at the
//! first point within [`BALL_R`] of the ball's middle (never the shooter's, never a popped ball's) and cover at the
//! first point on a cover cell; at one point a ball comes before cover. What it touches first is its first contact,
//! which lands on the one (slot 0); a path that touches nothing is a miss. Friendly fire everywhere: a friend is hit
//! like an enemy, on the line, in a blast, by a chain's jump, by a split's piece and by a boomerang coming back.
//!
//! What it does at its first contact, by its landing, every number times `dmg`:
//!
//! - Plain: 130 to the ball.
//! - Area: a blast around the ball's middle, or around the point where the shot touched cover: every ball but the
//!   shooter whose edge is within the ring's radius r (64, or 44 for a small blast) takes 110 at the middle, falling
//!   to half at r, and it bites 0.6 r out of the cover at its middle.
//! - Pierce: 115 to the ball, and on through the balls behind, each taking 0.75 of the one before, until cover stops
//!   it.
//! - Chain: 100 to the ball, then up to 2 jumps, each straight (through cover) to the nearest live ball within 150 of
//!   the ball it leaves that the chain has not hit, either side but never the shooter, taking 0.8 of the hit before,
//!   on the next eighth.
//! - Split: 70 to the ball, then three pieces from where it hit, flying straight 28 degrees to the right of the shot's
//!   way there, straight on and 28 degrees to the left, up to 130 each, past that ball and the shooter: each hits the
//!   first ball it touches for 45 or bites the first cover, on the eighths 1, 2 and 3. A ball takes one piece at
//!   most: the pieces after it fly past it.
//! - Sticky: 55 to the ball now and 95 left on it, to go off at the next turn's aim.
//! - Makes cover: 110 to the ball, and a note head (size 0.6, unturned) written 46 from its middle toward the
//!   shooter's.
//! - Dig: cover does not stop it: it bites a tunnel through cover, a hole of radius 9 every 6 along its path, all on
//!   the one, and hits the first ball for 120. A dig that reaches no ball is a miss but for its tunnel.
//!
//! Where any other landing touches cover first, it bites a hole of radius 12 there and does nothing more.
//!
//! An attack of several hits (`hits` n above 1) lands n hits of the landing's damage / n * 1.15 on the eighths 0 to
//! n - 1, all at its first contact (n blasts for an area shot, n bites on cover). A boomerang flies on past the balls
//! it hits, out and back to the shooter, until cover stops it. A contact after the first (a pierce's next ball or its
//! stop, a boomerang's later ball) is a plain hit of the landing's damage (falling off for a pierce) or a bite of 12,
//! on the eighth the shot gets there, flying on as fast as it flew to its first contact: at least one after the
//! contact before, at most 7. A shot touches each ball once.

use bf_core::dmath;
use serde::{Deserialize, Serialize};

use crate::flight::{self, Path};
use crate::geom::{SPACING, add, dist, dist2, left_of, scale, sub, unit};
use crate::kit::{Attack, Flight, Landing, base_damage};
use crate::page::{BALL_R, CoverPiece, PAGE_H, PAGE_W, PieceKind};
use crate::record::HitKind;
use crate::world::{BallState, Pending, StatusKind, World};

/// The hole a shot bites where it lands on cover (or a pierce, a split's piece or a boomerang stops on it): its
/// radius.
pub(crate) const BITE_R: f64 = 12.0;
/// Each hit of an attack of several is the landing's damage / hits, times this.
pub(crate) const SEVERAL: f64 = 1.15;
/// An area blast's damage at the edge of its ring, as a share of its damage at the middle.
pub(crate) const BLAST_EDGE: f64 = 0.5;
/// An area blast's bite at its middle, as a share of its ring's radius.
const BLAST_BITE: f64 = 0.6;
/// A pierce's falloff: each ball after the first takes this share of the one before.
const PIERCE_ON: f64 = 0.75;
/// A chain's jumps: at most this many.
const CHAIN_JUMPS: usize = 2;
/// How far a chain jumps, middle to middle.
const CHAIN_REACH: f64 = 150.0;
/// A chain's falloff: each jump takes this share of the hit before.
const CHAIN_ON: f64 = 0.8;
/// A split's pieces: each one's turn off the shot's way where it hit, in degrees, to the left where positive (up,
/// for a shot going right), and its slot.
const PIECES: [(f64, u8); 3] = [(-28.0, 1), (0.0, 2), (28.0, 3)];
/// How far a split's piece flies.
const PIECE_REACH: f64 = 130.0;
/// What a split's piece does to the ball it hits.
const PIECE_DAMAGE: f64 = 45.0;
/// The steps of [`SPACING`] in a piece's reach.
const PIECE_STEPS: u32 = (PIECE_REACH / SPACING) as u32;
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

/// A shot's plan: what it would do to the world, on the eighths of its turn's hit bar (slots 0 to 7, 0 the one).
/// Every damage in it is already multiplied by the shot's `dmg`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Planned {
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
    /// The ways it flies: the shot's own, then its split's pieces' or its chain's jumps'.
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
    /// The HP it takes off, before a shield or the ball's HP stops it.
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
    /// The eighth of the hit bar it lands on: 0 is the one.
    pub slot: u8,
    /// Its middle, across the page.
    pub x: f64,
    /// Its middle, down the page.
    pub y: f64,
    /// Its radius.
    pub r: f64,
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

/// A way a shot flies, for the picture: the shot's own, a split's piece's or a chain's jump's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    /// How it flies: a piece or a jump flies straight.
    pub flight: Flight,
    /// Its path as far as it flew: up to the contact that stopped it, or all of it where nothing did. A boomerang
    /// stopped before its turning point has no `back_from`.
    pub path: Path,
    /// Each contact along it, in order: how far along the path it lies, as a share of the path's length (1 on a path
    /// of no length), and its slot.
    pub contacts: Vec<(f64, u8)>,
    /// Where it starts from a hit rather than from the shooter. `None` for a way from the shooter, which leaves in the
    /// aim bar so that it lands on its first contact's slot, and in a record written before it was kept.
    #[serde(default)]
    pub from: Option<Start>,
}

/// Where a way starts that starts from a hit: a split's piece, a chain's jump.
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
    let walk = walk(world, &path.pts, &[shooter], rule);
    for &i in &walk.tunnel {
        shot.bite(0, path.pts[i], TUNNEL_R);
    }
    path.pts.truncate(walk.end + 1);
    path.back_from = path.back_from.filter(|&k| k <= walk.end);
    let (along, length) = lengths(&path.pts, &walk.contacts);
    let beats = flight::beats(attack.flight);
    let (base, mut on, mut slot) = (base_damage(&landing) * dmg, 1.0, 0);
    let mut contacts = Vec::with_capacity(walk.contacts.len());
    for (k, (c, &l)) in walk.contacts.iter().zip(&along).enumerate() {
        let p = path.pts[c.at];
        if k == 0 {
            shot.land(attack, c.what, p, heading(&path.pts, c.at, from));
        } else {
            slot = later_slot(along[0], l - along[0], beats, slot);
            if landing == Landing::Pierce {
                on *= PIERCE_ON;
            }
            match c.what {
                Touch::Ball(b) => shot.hit(HitKind::Glance, slot, b, base * on, p),
                Touch::Cover => shot.bite(slot, p, BITE_R),
            }
        }
        contacts.push((share(l, length), slot));
    }
    let trace = Trace {
        flight: attack.flight,
        path,
        contacts,
        from: None,
    };
    shot.plan.traces.insert(0, trace);
    shot.finish()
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
            plan: Planned::default(),
        }
    }

    /// Where the ball `i` floats: its middle.
    pub(crate) fn spot(&self, i: usize) -> [f64; 2] {
        spot(&self.world.balls[i])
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

    /// Plans a bite of radius `r` around `at` on `slot`.
    pub(crate) fn bite(&mut self, slot: u8, at: [f64; 2], r: f64) {
        let [x, y] = at;
        self.plan.bites.push(PlannedBite { slot, x, y, r });
    }

    /// The plan, its hits and bites in slot order (in the order they were planned within a slot).
    pub(crate) fn finish(mut self) -> Planned {
        self.plan.hits.sort_by_key(|h| h.slot);
        self.plan.bites.sort_by_key(|b| b.slot);
        self.plan
    }

    /// What `attack` does at its first contact, `what` touched at `at`, the shot flying `heading` there.
    fn land(&mut self, attack: &Attack, what: Touch, at: [f64; 2], heading: [f64; 2]) {
        let n = attack.hits.max(1);
        let base = base_damage(&attack.landing) * self.dmg;
        let each = if n > 1 { base / f64::from(n) * SEVERAL } else { base };
        let slots = (0..n).map(|k| k.min(LAST_SLOT));
        match (attack.landing, what) {
            (Landing::Area { r }, _) => {
                let (middle, touched) = match what {
                    Touch::Ball(b) => (self.spot(b), Some((b, at))),
                    Touch::Cover => (at, None),
                };
                for slot in slots {
                    self.blast(slot, middle, r, each, touched);
                }
            }
            (_, Touch::Cover) => {
                for slot in slots {
                    self.bite(slot, at, BITE_R);
                }
            }
            (landing, Touch::Ball(b)) => {
                for slot in slots {
                    self.hit(HitKind::Own, slot, b, each, at);
                }
                match landing {
                    Landing::Chain => self.chain(b, base, (n - 1).min(LAST_SLOT)),
                    Landing::Split => self.split(b, at, heading),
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
        }
    }

    /// An area blast on `slot` around `middle`, `damage` there: every live ball but the shooter whose edge is within
    /// `r` of the middle takes it, less the farther its edge is, down to half at `r`. The ball the shot touched
    /// (`touched`, with where) is hit where it was touched, the others on their edges facing the middle. It bites 0.6
    /// `r` out of the cover at its middle.
    fn blast(&mut self, slot: u8, middle: [f64; 2], r: f64, damage: f64, touched: Option<(usize, [f64; 2])>) {
        let world = self.world;
        for (i, b) in world.balls.iter().enumerate() {
            let edge = (dist(middle, spot(b)) - BALL_R).max(0.0);
            if i == self.shooter || !b.alive() || edge > r {
                continue;
            }
            let (kind, at) = match touched {
                Some((ball, at)) if ball == i => (HitKind::Own, at),
                _ => (HitKind::Ring, facing(spot(b), middle)),
            };
            self.hit(kind, slot, i, damage * (1.0 - BLAST_EDGE * edge / r), at);
        }
        self.bite(slot, middle, BLAST_BITE * r);
    }

    /// A chain's jumps from the ball `first`, which took `damage` in all from the shot, its last hit on `slot`: up to
    /// [`CHAIN_JUMPS`], each from the ball it leaves to the nearest live ball within [`CHAIN_REACH`] of its middle
    /// that the chain has not hit (either side, never the shooter; the first in order where two are as near), taking
    /// [`CHAIN_ON`] of the hit before, on the next slot. A jump flies straight from the ball it leaves, through cover,
    /// and lands where it first touches the next ball.
    fn chain(&mut self, first: usize, damage: f64, slot: u8) {
        let world = self.world;
        let (mut chained, mut damage, mut slot) = (vec![first], damage, slot);
        for _ in 0..CHAIN_JUMPS {
            let from = self.spot(chained[chained.len() - 1]);
            let next = world
                .balls
                .iter()
                .enumerate()
                .filter(|&(i, b)| b.alive() && i != self.shooter && !chained.contains(&i))
                .map(|(i, b)| (i, dist(from, spot(b))))
                .filter(|&(_, d)| d <= CHAIN_REACH)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((next, _)) = next else {
                break;
            };
            let path = jump(from, self.spot(next));
            let start = Start {
                ball: chained[chained.len() - 1],
                slot: slot.min(LAST_SLOT - 1),
            };
            damage *= CHAIN_ON;
            slot = (slot + 1).min(LAST_SLOT);
            self.hit(HitKind::Jump, slot, next, damage, path.pts[path.pts.len() - 1]);
            self.plan.traces.push(Trace {
                flight: Flight::Straight,
                path,
                contacts: vec![(1.0, slot)],
                from: Some(start),
            });
            chained.push(next);
        }
    }

    /// A split's three pieces from `at`, where the shot hit the ball `hit` flying `heading`: each flies straight from
    /// there, turned off `heading` by its angle ([`PIECES`]), up to [`PIECE_REACH`] or the page's edge, past the ball
    /// `hit`, the shooter and the balls the pieces before it hit, and hits the first ball it touches for
    /// [`PIECE_DAMAGE`] or bites the first cover, on its slot.
    fn split(&mut self, hit: usize, at: [f64; 2], heading: [f64; 2]) {
        // the balls the pieces fly past: a ball takes one piece at most
        let mut past = vec![self.shooter, hit];
        for (degrees, slot) in PIECES {
            let turn = degrees * dmath::PI / 180.0;
            let way = add(
                scale(heading, dmath::cos(turn)),
                scale(left_of(heading), dmath::sin(turn)),
            );
            let mut pts: Vec<[f64; 2]> = (0..=PIECE_STEPS)
                .map(|k| add(at, scale(way, SPACING * f64::from(k))))
                .take_while(|&p| inside_page(p))
                .collect();
            let stops = Rule {
                through_balls: false,
                digs: false,
            };
            let walk = walk(self.world, &pts, &past, stops);
            let mut contacts = Vec::new();
            if let Some(c) = walk.contacts.first() {
                let p = pts[c.at];
                match c.what {
                    Touch::Ball(b) => {
                        self.hit(HitKind::Piece, slot, b, PIECE_DAMAGE * self.dmg, p);
                        past.push(b);
                    }
                    Touch::Cover => self.bite(slot, p, BITE_R),
                }
                contacts.push((1.0, slot));
            }
            pts.truncate(walk.end + 1);
            self.plan.traces.push(Trace {
                flight: Flight::Straight,
                path: Path { pts, back_from: None },
                contacts,
                from: Some(Start { ball: hit, slot: 0 }),
            });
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

/// What a walk touches at a point of its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Touch {
    /// A ball: its index in [`World::balls`].
    Ball(usize),
    /// Cover.
    Cover,
}

/// Something a walk touched: the index of the point of the way where it touched it, and what.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Contact {
    pub(crate) at: usize,
    pub(crate) what: Touch,
}

/// How a walk goes on past what it touches. A walk touches each ball once, but it sees only its own contacts: a
/// boomerang with a blast, chain or split landing would hit again on its way back the balls those effects hit (no kit
/// has that combination today).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rule {
    /// Through balls, touching each once (a pierce, a boomerang); else a ball stops it.
    pub(crate) through_balls: bool,
    /// Through cover, biting a tunnel (a dig); else cover stops it.
    pub(crate) digs: bool,
}

/// What a walk along a way met.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Walk {
    /// What it touched, in order along the way.
    pub(crate) contacts: Vec<Contact>,
    /// The points where a dig bit its tunnel: its first point on cover and every [`TUNNEL_EVERY`] after while on
    /// cover.
    pub(crate) tunnel: Vec<usize>,
    /// The index of the last point the shot reached: where it stopped, or the way's last point.
    pub(crate) end: usize,
}

/// Walks the way `pts` point by point. It touches a ball at the first point within [`BALL_R`] of the ball's middle
/// (the nearest one where two are), unless the ball has popped, is in `skip` or was touched already; and cover at a
/// point on a cover cell, after a ball touched at the same point. What it touches stops it, but where `rule` lets it
/// on.
pub(crate) fn walk(world: &World, pts: &[[f64; 2]], skip: &[usize], rule: Rule) -> Walk {
    let mut walk = Walk {
        contacts: Vec::new(),
        tunnel: Vec::new(),
        end: pts.len().saturating_sub(1),
    };
    // how far the way has gone since the tunnel's last bite
    let mut since_bite = f64::INFINITY;
    for (i, &p) in pts.iter().enumerate() {
        if let Some(b) = ball_at(world, p, skip, &walk.contacts) {
            walk.contacts.push(Contact {
                at: i,
                what: Touch::Ball(b),
            });
            if !rule.through_balls {
                walk.end = i;
                break;
            }
        }
        if rule.digs {
            if i > 0 {
                since_bite += dist(pts[i - 1], p);
            }
            if since_bite >= TUNNEL_EVERY - NEAR && world.cover.solid(p[0], p[1]) {
                walk.tunnel.push(i);
                since_bite = 0.0;
            }
        } else if world.cover.solid(p[0], p[1]) {
            walk.contacts.push(Contact {
                at: i,
                what: Touch::Cover,
            });
            walk.end = i;
            break;
        }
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
            && !before.iter().any(|c| c.what == Touch::Ball(i))
        {
            nearest = Some((i, d));
        }
    }
    nearest.map(|(i, _)| i)
}

/// A chain's jump from the ball whose middle is `from` to the ball whose middle is `to`: straight from the first's
/// rim, through cover, cut where it first touches the second (within [`BALL_R`] of its middle), which is where it
/// lands.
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

/// How far along `pts` each of `contacts` lies, in their order, and how long `pts` is.
pub(crate) fn lengths(pts: &[[f64; 2]], contacts: &[Contact]) -> (Vec<f64>, f64) {
    let mut along = Vec::with_capacity(contacts.len());
    let mut length = 0.0;
    let mut next = contacts.iter().peekable();
    for (i, &p) in pts.iter().enumerate() {
        if i > 0 {
            length += dist(pts[i - 1], p);
        }
        while next.next_if(|c| c.at == i).is_some() {
            along.push(length);
        }
    }
    (along, length)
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

/// Whether `p` is on the page, its edges included.
fn inside_page(p: [f64; 2]) -> bool {
    (0.0..=PAGE_W).contains(&p[0]) && (0.0..=PAGE_H).contains(&p[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Side::{self, A, B};
    use crate::flight;
    use crate::kit::Landing;
    use crate::page::{BALL_R, CoverGrid, Owner, PieceKind};
    use crate::world::{Applied, BallState, apply};
    use Flight::{Boomerang, Straight};
    use bf_core::dmath;

    /// Side A's shooter in most worlds here. It is on the cell row y 321, so a level shot to the right puts its
    /// points on cells' middles: x 143 (its rim), 145, 147 and on. A ball on that row whose middle has an even x is
    /// touched 21 short of its middle: at 379 for a ball at 400.
    const SHOOTER: [f64; 2] = [121.0, 321.0];

    /// Who bites: side A in turn 7, on purpose.
    const OWNER: Owner = Owner {
        side: A,
        turn: 7,
        on_purpose: true,
    };

    /// A ball of `side` with 333 HP at `at`.
    fn ball(side: Side, idx: u8, [x, y]: [f64; 2]) -> BallState {
        BallState {
            side,
            idx,
            x,
            y,
            hp: 333.0,
            hp0: 333.0,
            shield: false,
            frozen: false,
            weakened: false,
            pending: Vec::new(),
        }
    }

    /// A world of `balls` on a page with `cover`.
    fn world(balls: Vec<BallState>, cover: &[CoverPiece]) -> World {
        World {
            balls,
            cover: CoverGrid::from_pieces(cover),
        }
    }

    /// An attack that flies `flight` and lands `landing`, `hits` times.
    fn attack(flight: Flight, landing: Landing, hits: u8) -> Attack {
        Attack {
            name: "TEST",
            flight,
            landing,
            hits,
        }
    }

    /// A note head of size `s` on (`x`, `y`), as the page prints them.
    fn head(x: f64, y: f64, s: f64) -> CoverPiece {
        CoverPiece {
            kind: PieceKind::NoteHead,
            x,
            y,
            s,
            rot: 0.0,
        }
    }

    /// The distance between two points.
    fn gap(a: [f64; 2], b: [f64; 2]) -> f64 {
        ((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1])).sqrt()
    }

    /// Whether two points are one but for rounding.
    fn same(a: [f64; 2], b: [f64; 2]) -> bool {
        gap(a, b) < 1e-9
    }

    /// The plan's hits as (slot, ball, damage).
    fn hits(p: &Planned) -> Vec<(u8, usize, f64)> {
        p.hits.iter().map(|h| (h.slot, h.ball, h.damage)).collect()
    }

    /// The plan's bites as (slot, radius).
    fn bites(p: &Planned) -> Vec<(u8, f64)> {
        p.bites.iter().map(|b| (b.slot, b.r)).collect()
    }

    /// Where a hit lands.
    fn hit_at(h: &PlannedHit) -> [f64; 2] {
        [h.x, h.y]
    }

    /// Where a bite is.
    fn bite_at(b: &PlannedBite) -> [f64; 2] {
        [b.x, b.y]
    }

    /// The last point of a path.
    fn end(path: &Path) -> [f64; 2] {
        *path.pts.last().expect("a path has points")
    }

    /// The first point of a level shot from [`SHOOTER`] to the right (x 143, 145 and on) that is on cover.
    fn first_cover(w: &World) -> [f64; 2] {
        let x = (0..289)
            .map(|k| 143.0 + 2.0 * f64::from(k))
            .find(|&x| w.cover.solid(x, 321.0))
            .expect("cover on the row");
        [x, 321.0]
    }

    /// A plain shot hits the first ball on its line, not the one it aims at: on the one, where its path first comes
    /// within a radius of the ball's middle, for 130 times `dmg`, and its trace stops there. It flies through a ball
    /// that has popped. Three quick blasts land three hits there on the eighths from the one, each 130 / 3 * 1.15.
    /// Aimed where nothing is, it is a miss: no hits, no bites, and its trace is all of its path.
    #[test]
    fn plain_hits_first_ball_on_line() {
        let mut popped = ball(B, 2, [300.0, 321.0]);
        popped.hp = 0.0;
        let balls = vec![
            ball(A, 0, SHOOTER),
            ball(B, 0, [400.0, 321.0]),
            ball(B, 1, [600.0, 321.0]),
            popped,
        ];
        let w = world(balls, &[]);
        let plain = attack(Straight, Landing::Plain, 1);
        let p = fire(&w, 0, &plain, 1.5, 0, [600.0, 321.0]);
        assert_eq!(hits(&p), [(0, 1, 195.0)]);
        assert!(same(hit_at(&p.hits[0]), [379.0, 321.0]), "{:?}", p.hits);
        assert!(p.bites.is_empty() && p.writes.is_empty() && p.pending.is_empty() && p.status.is_empty());
        let [trace] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        assert_eq!((trace.flight, &trace.contacts[..]), (Straight, &[(1.0, 0)][..]));
        // 143 to 379, 2 apart
        assert_eq!(trace.path.pts.len(), 119);
        assert!(same(end(&trace.path), [379.0, 321.0]));

        let three = fire(&w, 0, &attack(Straight, Landing::Plain, 3), 1.0, 0, [600.0, 321.0]);
        let each = 130.0 / 3.0 * 1.15;
        assert_eq!(hits(&three), [(0, 1, each), (1, 1, each), (2, 1, each)]);
        assert!(three.hits.iter().all(|h| same(hit_at(h), [379.0, 321.0])));

        let aim = [600.0, 150.0];
        let miss = fire(&w, 0, &plain, 1.0, 0, aim);
        assert!(miss.hits.is_empty() && miss.bites.is_empty());
        let whole = Trace {
            flight: Straight,
            path: flight::path(Straight, 0, SHOOTER, aim),
            contacts: Vec::new(),
            from: None,
        };
        assert_eq!(miss.traces, [whole]);
    }

    /// Friendly fire: a friend on the shot's line takes the hit an enemy would, and landing the shot takes it off
    /// the friend.
    #[test]
    fn friend_in_the_way_takes_the_hit() {
        let balls = vec![
            ball(A, 0, SHOOTER),
            ball(A, 1, [260.0, 321.0]),
            ball(B, 0, [500.0, 321.0]),
        ];
        let mut w = world(balls, &[]);
        let p = fire(&w, 0, &attack(Straight, Landing::Plain, 1), 1.0, 0, [500.0, 321.0]);
        assert_eq!(hits(&p), [(0, 1, 130.0)]);
        assert!(same(hit_at(&p.hits[0]), [239.0, 321.0]));
        let done = apply(&mut w, &p, OWNER);
        assert_eq!((&done.dealt[..], &done.popped[..]), (&[(1, 130.0)][..], &[][..]));
        assert_eq!((w.balls[1].hp, w.balls[2].hp), (203.0, 333.0));
    }

    /// An area blast goes off around the middle of the ball the shot hits: every ball whose edge is within its
    /// radius takes 110 at the middle, falling to half at the ring's edge, friends too, but never the shooter (here
    /// inside the ring) nor a popped ball; it bites 0.6 times its radius out of the cover at its middle. Two at once
    /// are two blasts there, on the one and the next eighth, each 110 / 2 * 1.15 at the middle. Blocked by cover, it
    /// goes off where the shot touched the cover.
    #[test]
    fn area_hits_everything_in_ring() {
        let mut popped = ball(B, 3, [550.0, 371.0]);
        popped.hp = 0.0;
        let balls = vec![
            ball(A, 0, [421.0, 321.0]), // the shooter, its edge 57 from the blast's middle
            ball(A, 1, [500.0, 241.0]), // a friend, its edge 58 away
            ball(B, 0, [500.0, 321.0]), // the target: the blast's middle
            ball(B, 1, [500.0, 401.0]), // 58 away
            ball(B, 2, [600.0, 321.0]), // 78 away: outside
            popped,                     // 48.7 away
        ];
        let w = world(balls, &[]);
        let area = attack(Straight, Landing::Area { r: 64.0 }, 1);
        let p = fire(&w, 0, &area, 1.0, 0, [500.0, 321.0]);
        let edge = 110.0 * (1.0 - 0.5 * 58.0 / 64.0);
        assert_eq!(hits(&p), [(0, 1, edge), (0, 2, 110.0), (0, 3, edge)]);
        // the target where the shot touched it (its points 443, 445, ... reach 479), the others on their edges
        // facing the middle
        let at: Vec<_> = p.hits.iter().map(hit_at).collect();
        assert!(same(at[0], [500.0, 263.0]), "{at:?}");
        assert!(same(at[1], [479.0, 321.0]), "{at:?}");
        assert!(same(at[2], [500.0, 379.0]), "{at:?}");
        let bite = PlannedBite {
            slot: 0,
            x: 500.0,
            y: 321.0,
            r: 0.6 * 64.0,
        };
        assert_eq!(p.bites, [bite]);
        assert_eq!(p.traces.len(), 1);

        let small = fire(
            &w,
            0,
            &attack(Straight, Landing::Area { r: 44.0 }, 1),
            1.0,
            0,
            [500.0, 321.0],
        );
        assert_eq!(hits(&small), [(0, 2, 110.0)]);
        assert_eq!(bites(&small), [(0, 0.6 * 44.0)]);

        let two = fire(
            &w,
            0,
            &attack(Straight, Landing::Area { r: 64.0 }, 2),
            1.0,
            0,
            [500.0, 321.0],
        );
        let (middle, each) = (110.0 / 2.0 * 1.15, 110.0 / 2.0 * 1.15 * (1.0 - 0.5 * 58.0 / 64.0));
        let want = [
            (0, 1, each),
            (0, 2, middle),
            (0, 3, each),
            (1, 1, each),
            (1, 2, middle),
            (1, 3, each),
        ];
        assert_eq!(hits(&two), want);
        assert_eq!(two.bites, [bite, PlannedBite { slot: 1, ..bite }]);

        let w = world(
            vec![ball(A, 0, SHOOTER), ball(B, 0, [340.0, 321.0])],
            &[head(300.0, 321.0, 0.6)],
        );
        let p = fire(&w, 0, &area, 1.0, 0, [340.0, 321.0]);
        let touch = first_cover(&w);
        let ball_gap = 340.0 - touch[0] - BALL_R;
        assert!((30.0..40.0).contains(&ball_gap), "{touch:?}");
        assert_eq!(p.hits.len(), 1);
        assert_eq!((p.hits[0].slot, p.hits[0].ball), (0, 1));
        assert!((p.hits[0].damage - 110.0 * (1.0 - 0.5 * ball_gap / 64.0)).abs() < 1e-9);
        assert!(same(hit_at(&p.hits[0]), [318.0, 321.0]));
        assert_eq!(bites(&p), [(0, 0.6 * 64.0)]);
        assert!(same(bite_at(&p.bites[0]), touch));
    }

    /// A pierce flies through the balls on its line, each taking 0.75 of the one before, each on the eighth the shot
    /// gets there flying on as fast as it flew to the first (236 in 2 beats: 59 an eighth), and stops at the first
    /// cover it reaches, biting it; the ball behind the cover is safe. A later contact comes at least an eighth after
    /// the one before, and never after the last eighth.
    #[test]
    fn pierce_hits_two_in_a_row() {
        let pierce = attack(Straight, Landing::Pierce, 1);
        let balls = vec![
            ball(A, 0, SHOOTER),
            ball(B, 0, [400.0, 321.0]),
            ball(B, 1, [500.0, 321.0]),
            ball(B, 2, [640.0, 321.0]),
        ];
        let w = world(balls, &[head(560.0, 321.0, 0.6)]);
        let p = fire(&w, 0, &pierce, 1.0, 0, [640.0, 321.0]);
        // touched at 379 (236 from the rim), at 479 (100 on: 1.69 eighths) and the cover at 545 (166 on: 2.81)
        let touch = first_cover(&w);
        assert!(same(touch, [545.0, 321.0]), "{touch:?}");
        assert_eq!(hits(&p), [(0, 1, 115.0), (2, 2, 115.0 * 0.75)]);
        assert!(same(hit_at(&p.hits[1]), [479.0, 321.0]));
        assert_eq!(bites(&p), [(3, 12.0)]);
        assert!(same(bite_at(&p.bites[0]), touch));
        let [trace] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        assert!(same(end(&trace.path), touch));
        let want = [(236.0 / 402.0, 0), (336.0 / 402.0, 2), (1.0, 3)];
        assert_eq!(trace.contacts.len(), want.len());
        for (&(share, slot), (want_share, want_slot)) in trace.contacts.iter().zip(want) {
            assert!(
                (share - want_share).abs() < 1e-9 && slot == want_slot,
                "{:?}",
                trace.contacts
            );
        }

        // far away and close together: touched 400, 444 and 488 from the rim (0.44 and 0.88 eighths on: 0 and 1)
        let balls = vec![
            ball(A, 0, SHOOTER),
            ball(B, 0, [564.0, 321.0]),
            ball(B, 1, [608.0, 321.0]),
            ball(B, 2, [652.0, 321.0]),
        ];
        let p = fire(&world(balls, &[]), 0, &pierce, 1.0, 0, [652.0, 321.0]);
        let falling = [115.0, 115.0 * 0.75, 115.0 * 0.75 * 0.75];
        assert_eq!(hits(&p), [(0, 1, falling[0]), (1, 2, falling[1]), (2, 3, falling[2])]);

        // near, then far: touched 36, 136 and 196 from the rim (11.1 and 17.8 eighths on)
        let balls = vec![
            ball(A, 0, SHOOTER),
            ball(B, 0, [200.0, 321.0]),
            ball(B, 1, [300.0, 321.0]),
            ball(B, 2, [360.0, 321.0]),
        ];
        let p = fire(&world(balls, &[]), 0, &pierce, 1.0, 0, [360.0, 321.0]);
        assert_eq!(hits(&p), [(0, 1, falling[0]), (7, 2, falling[1]), (7, 3, falling[2])]);
    }

    /// A chain jumps from the ball it hits to the nearest live ball within 150 that it has not hit, a friend as
    /// readily as an enemy but never the shooter (here the nearest to the friend), each 0.8 of the hit before (all
    /// times `dmg`) and on the next eighth, twice at most; each jump flies straight from the ball it leaves to the
    /// next. On cover it bites and does not jump.
    #[test]
    fn chain_jumps_to_nearest_even_a_friend() {
        let balls = vec![
            ball(A, 0, [420.0, 361.0]), // the shooter: 161 from the target, 90 from the friend
            ball(A, 1, [500.0, 320.0]), // a friend, 99 from the target
            ball(B, 0, [500.0, 221.0]), // the target
            ball(B, 1, [600.0, 301.0]), // 128 from the target, 102 from the friend
            ball(B, 2, [650.0, 370.0]), // 85 from B1: a third jump
        ];
        let w = world(balls, &[]);
        let p = fire(&w, 0, &attack(Straight, Landing::Chain, 1), 0.5, 0, [500.0, 221.0]);
        assert_eq!(hits(&p), [(0, 2, 50.0), (1, 1, 50.0 * 0.8), (2, 3, 50.0 * 0.8 * 0.8)]);
        assert!(p.bites.is_empty());
        let [_, first, second] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        let jumps = [
            (first, [500.0, 221.0], [500.0, 320.0], 1),
            (second, [500.0, 320.0], [600.0, 301.0], 2),
        ];
        for (jump, from, to, slot) in jumps {
            assert_eq!((jump.flight, &jump.contacts[..]), (Straight, &[(1.0, slot)][..]));
            let (start, last) = (jump.path.pts[0], end(&jump.path));
            assert!(
                (gap(start, from) - BALL_R).abs() < 1e-9,
                "leaves from its rim: {start:?}"
            );
            assert!(
                (BALL_R - 2.0..=BALL_R).contains(&gap(last, to)),
                "lands on the edge: {last:?}"
            );
            assert!(same(hit_at(&p.hits[usize::from(slot)]), last));
        }

        let balls = vec![
            ball(A, 0, SHOOTER),
            ball(B, 0, [400.0, 321.0]),
            ball(B, 1, [400.0, 221.0]),
        ];
        let w = world(balls, &[head(300.0, 321.0, 0.6)]);
        let p = fire(&w, 0, &attack(Straight, Landing::Chain, 1), 1.0, 0, [400.0, 321.0]);
        assert!(p.hits.is_empty());
        assert_eq!(bites(&p), [(0, 12.0)]);
        assert_eq!(p.traces.len(), 1);
    }

    /// A split hits the ball for 70, then breaks into three pieces where it hit, flying straight 28 degrees to the
    /// right of its way there (down, for a shot to the right), straight on and 28 to the left, up to 130 each and
    /// past the ball it hit: each hits the first ball in its way for 45 (both times `dmg`) or bites the first cover,
    /// on the eighths 1, 2 and 3, and a piece that meets nothing flies its full reach. Each piece has its trace.
    #[test]
    fn split_makes_three_pieces() {
        let balls = vec![
            ball(A, 0, SHOOTER),
            ball(B, 0, [400.0, 321.0]),
            ball(B, 1, [480.0, 321.0]),
        ];
        let w = world(balls, &[head(458.0, 279.0, 0.6)]);
        let p = fire(&w, 0, &attack(Straight, Landing::Split, 1), 2.0, 0, [400.0, 321.0]);
        // straight on from 379 by 2s, 459 is the first point within 22 of 480
        assert_eq!(hits(&p), [(0, 1, 140.0), (2, 2, 90.0)]);
        let hit = hit_at(&p.hits[0]);
        assert!(same(hit, [379.0, 321.0]) && same(hit_at(&p.hits[1]), [459.0, 321.0]));
        // 28 degrees to the left (up): its first point on the note head
        let turn = 28.0 * dmath::PI / 180.0;
        let up = [dmath::cos(turn), -dmath::sin(turn)];
        let touch = (0..=65)
            .map(|k| [hit[0] + up[0] * 2.0 * f64::from(k), hit[1] + up[1] * 2.0 * f64::from(k)])
            .find(|q| w.cover.solid(q[0], q[1]))
            .expect("the piece meets the note head");
        assert_eq!(bites(&p), [(3, 12.0)]);
        assert!(same(bite_at(&p.bites[0]), touch));

        let [shot, right, on, left] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        assert_eq!(shot.contacts, [(1.0, 0)]);
        assert!(right.contacts.is_empty() && right.path.pts.len() == 66, "{right:?}");
        let far = end(&right.path);
        assert!((gap(far, hit) - 130.0).abs() < 1e-9 && far[1] > hit[1], "{far:?}");
        assert_eq!(on.contacts, [(1.0, 2)]);
        assert!(same(end(&on.path), [459.0, 321.0]));
        assert_eq!(left.contacts, [(1.0, 3)]);
        assert!(same(end(&left.path), touch));
        for piece in [right, on, left] {
            assert_eq!(
                (piece.flight, piece.path.pts[0], piece.path.back_from),
                (Straight, hit, None)
            );
        }
    }

    /// A split's pieces hit a ball once between them: a ball in the way of two pieces is hit by the first of them,
    /// on its eighth, and the other flies on past it.
    #[test]
    fn split_pieces_hit_each_ball_once() {
        let balls = vec![
            ball(A, 0, SHOOTER),
            ball(B, 0, [400.0, 321.0]),
            ball(B, 1, [450.0, 336.0]), // 15 from the way straight on, 20.1 from the way 28 degrees to the right
        ];
        let w = world(balls, &[]);
        let p = fire(&w, 0, &attack(Straight, Landing::Split, 1), 1.0, 0, [400.0, 321.0]);
        assert_eq!(hits(&p), [(0, 1, 70.0), (1, 2, 45.0)]);
        let [_, right, on, _] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        assert_eq!(right.contacts, [(1.0, 1)]);
        assert!(on.contacts.is_empty() && on.path.pts.len() == 66, "{on:?}");
    }

    /// A split that cover stops bites a hole of 12 where it touched the cover, on the one, and sends no pieces.
    #[test]
    fn split_on_cover_sends_no_pieces() {
        let w = world(
            vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])],
            &[head(261.0, 321.0, 0.8)],
        );
        let p = fire(&w, 0, &attack(Straight, Landing::Split, 1), 1.0, 0, [400.0, 321.0]);
        assert!(p.hits.is_empty());
        assert_eq!(bites(&p), [(0, 12.0)]);
        assert!(same(bite_at(&p.bites[0]), first_cover(&w)));
        let [trace] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        assert_eq!(trace.contacts, [(1.0, 0)]);
    }

    /// A split's pieces never hit the shooter: a boomerang split that hits a friend on its way home sends its pieces
    /// on toward the shooter, and they fly through the shooter's ball.
    #[test]
    fn split_pieces_never_hit_the_shooter() {
        let (from, aim) = ([121.0, 196.0], [500.0, 196.0]);
        let way = flight::path(Boomerang, 0, from, aim);
        let turn = way.back_from.expect("a boomerang turns");
        // a friend 60 back along the way home, far from the way out
        let home = way.pts[way.pts.len() - 31];
        assert!(way.pts[..=turn].iter().all(|&q| gap(q, home) > 2.0 * BALL_R));
        let w = world(vec![ball(A, 0, from), ball(A, 1, home)], &[]);
        let p = fire(&w, 0, &attack(Boomerang, Landing::Split, 1), 1.0, 0, aim);
        assert_eq!(hits(&p), [(0, 1, 70.0)]);
        let through = p.traces[1..]
            .iter()
            .any(|piece| piece.path.pts.iter().any(|&q| gap(q, from) < BALL_R));
        assert!(through, "a piece flies through the shooter's ball: {:?}", p.traces);
    }

    /// A sticky shot hits for 55 now and leaves 95 on the ball, by the shooter, to go off later (both times `dmg`);
    /// landed, the pending goes on the ball from the owner's turn. On cover it bites and leaves nothing.
    #[test]
    fn sticky_leaves_pending() {
        let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
        let sticky = attack(Straight, Landing::Sticky, 1);
        let p = fire(&w, 0, &sticky, 2.0, 0, [400.0, 321.0]);
        assert_eq!(hits(&p), [(0, 1, 110.0)]);
        let left = Pending {
            damage: 190.0,
            by: 0,
            from_turn: 0,
        };
        assert_eq!(p.pending, [(1, left)]);
        let done = apply(&mut w, &p, OWNER);
        assert_eq!(done.status, [(1, StatusKind::Pending)]);
        assert_eq!(w.balls[1].pending, [Pending { from_turn: 7, ..left }]);
        assert_eq!(w.balls[1].hp, 223.0);

        let w = world(
            vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])],
            &[head(300.0, 321.0, 0.6)],
        );
        let p = fire(&w, 0, &sticky, 1.0, 0, [400.0, 321.0]);
        assert!(p.hits.is_empty() && p.pending.is_empty());
        assert_eq!(bites(&p), [(0, 12.0)]);
    }

    /// A makes-cover shot hits for 110 and writes a note head (size 0.6, unturned) 46 from the ball's middle toward
    /// the shooter's. Landed, the note is cover: the same shot again meets it and bites it. On cover it bites and
    /// writes nothing.
    #[test]
    fn makes_cover_writes_between() {
        let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
        let strings = attack(Straight, Landing::MakesCover, 1);
        let p = fire(&w, 0, &strings, 1.0, 0, [400.0, 321.0]);
        assert_eq!(hits(&p), [(0, 1, 110.0)]);
        assert_eq!(p.writes, [head(354.0, 321.0, 0.6)]);
        apply(&mut w, &p, OWNER);
        assert!(w.cover.solid(354.0, 321.0));
        let again = fire(&w, 0, &strings, 1.0, 0, [400.0, 321.0]);
        assert!(again.hits.is_empty() && again.writes.is_empty());
        assert_eq!(bites(&again), [(0, 12.0)]);
        assert!(same(bite_at(&again.bites[0]), first_cover(&w)));

        // a curve from below and to the left (the Harp's flight): still on the line between the ball's middle and
        // the shooter's, not back along the way the shot came in
        let w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 201.0])], &[]);
        let p = fire(
            &w,
            0,
            &attack(Flight::Curve, Landing::MakesCover, 1),
            1.0,
            0,
            [400.0, 201.0],
        );
        assert_eq!(hits(&p), [(0, 1, 110.0)]);
        let [note] = &p.writes[..] else {
            panic!("{:?}", p.writes)
        };
        let back = [SHOOTER[0] - 400.0, SHOOTER[1] - 201.0];
        let k = 46.0 / gap(SHOOTER, [400.0, 201.0]);
        assert!(
            same([note.x, note.y], [400.0 + k * back[0], 201.0 + k * back[1]]),
            "{note:?}"
        );

        let w = world(
            vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])],
            &[head(300.0, 321.0, 0.6)],
        );
        let p = fire(&w, 0, &strings, 1.0, 0, [400.0, 321.0]);
        assert!(p.hits.is_empty() && p.writes.is_empty());
        assert_eq!(bites(&p), [(0, 12.0)]);
    }

    /// A dig is not stopped by cover: it bites a tunnel of radius 9 every 6 along its way through it, all on the
    /// one, and hits the first ball for 120. Landed, the tunnel stays open, and a plain shot flies through it to the
    /// ball. A dig that reaches no ball is a miss but for its tunnel.
    #[test]
    fn dig_tunnels_through_cover() {
        let note = head(261.0, 321.0, 0.8);
        let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[note]);
        // the row is on cover from x 241 to 281: 21 of the shot's points
        let on_cover: Vec<f64> = (0..100)
            .map(|k| 143.0 + 2.0 * f64::from(k))
            .filter(|&x| w.cover.solid(x, 321.0))
            .collect();
        assert_eq!((on_cover[0], on_cover.len(), on_cover[20]), (241.0, 21, 281.0));
        let dig = attack(Straight, Landing::Dig, 1);
        let p = fire(&w, 0, &dig, 1.0, 0, [400.0, 321.0]);
        assert_eq!(hits(&p), [(0, 1, 120.0)]);
        let tunnel = [241.0, 247.0, 253.0, 259.0, 265.0, 271.0, 277.0];
        assert_eq!(bites(&p), [(0, 9.0); 7]);
        for (b, x) in p.bites.iter().zip(tunnel) {
            assert!(same(bite_at(b), [x, 321.0]), "{:?}", p.bites);
        }
        let [trace] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        assert_eq!(trace.contacts, [(1.0, 0)]);
        assert!(same(end(&trace.path), [379.0, 321.0]));

        apply(&mut w, &p, OWNER);
        assert!(on_cover.iter().all(|&x| !w.cover.solid(x, 321.0)));
        let plain = fire(&w, 0, &attack(Straight, Landing::Plain, 1), 1.0, 0, [400.0, 321.0]);
        assert_eq!(hits(&plain), [(0, 1, 130.0)]);

        let w = world(vec![ball(A, 0, SHOOTER)], &[note]);
        let miss = fire(&w, 0, &dig, 1.0, 0, [400.0, 321.0]);
        assert!(miss.hits.is_empty());
        assert_eq!(bites(&miss), [(0, 9.0); 7]);
        assert!(miss.traces[0].contacts.is_empty());
        assert_eq!(miss.traces[0].path, flight::path(Straight, 0, SHOOTER, [400.0, 321.0]));
    }

    /// Cover in the way stops a plain shot: it bites a hole of radius 12 where the shot first touched the cover, on
    /// the one, and the ball behind is safe. Landed, the hole is open and remembers who bit it. Three quick blasts
    /// bite three times where they touch, on the eighths from the one.
    #[test]
    fn cover_stops_plain_and_bites() {
        let mut w = world(
            vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])],
            &[head(261.0, 321.0, 0.8)],
        );
        let p = fire(&w, 0, &attack(Straight, Landing::Plain, 1), 1.0, 0, [400.0, 321.0]);
        let touch = first_cover(&w);
        assert!(same(touch, [241.0, 321.0]), "{touch:?}");
        assert!(p.hits.is_empty());
        assert_eq!(bites(&p), [(0, 12.0)]);
        assert!(same(bite_at(&p.bites[0]), touch));
        let [trace] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        assert_eq!(trace.contacts, [(1.0, 0)]);
        assert!(same(end(&trace.path), touch));

        let done = apply(&mut w, &p, OWNER);
        assert!(done.dealt.is_empty() && done.popped.is_empty() && done.status.is_empty());
        // 10 from the bite's middle is open, 14 is not
        assert!(!w.cover.solid(241.0, 321.0) && !w.cover.solid(251.0, 321.0) && w.cover.solid(255.0, 321.0));
        assert_eq!(w.cover.opener_at(241.0, 321.0), Some(OWNER));
        assert_eq!(w.balls[1].hp, 333.0);

        let three = fire(&w, 0, &attack(Straight, Landing::Plain, 3), 1.0, 0, [400.0, 321.0]);
        assert!(three.hits.is_empty());
        assert_eq!(bites(&three), [(0, 12.0), (1, 12.0), (2, 12.0)]);
        let edge = first_cover(&w);
        assert!(
            three.bites.iter().all(|b| same(bite_at(b), edge)),
            "{edge:?}: {:?}",
            three.bites
        );
    }

    /// A boomerang flies on through the ball it hits, out and back to the shooter: a ball on its way back takes a hit
    /// too, on the eighth the shot gets there flying on as fast as it flew to the first, and no ball is hit twice.
    /// Cover stops it, and its trace then has no turning point.
    #[test]
    fn boomerang_hits_on_the_way_back() {
        let aim = [500.0, 321.0];
        let way = flight::path(Boomerang, 0, SHOOTER, aim);
        let turn = way.back_from.expect("a boomerang turns");
        // a friend halfway home, far from the way out
        let home = way.pts[turn + (way.pts.len() - turn) / 2];
        assert!(way.pts[..=turn].iter().all(|&q| gap(q, home) > 2.0 * BALL_R));
        let w = world(vec![ball(A, 0, SHOOTER), ball(A, 1, home), ball(B, 0, aim)], &[]);
        let p = fire(&w, 0, &attack(Boomerang, Landing::Plain, 1), 1.0, 0, aim);
        // how far along the way it first touches a ball, and the way's length
        let along = |i: usize| way.pts[..=i].windows(2).map(|w| gap(w[0], w[1])).sum::<f64>();
        let touch = |c: [f64; 2]| way.pts.iter().position(|&q| gap(q, c) <= BALL_R).expect("touched");
        let (out, back, length) = (along(touch(aim)), along(touch(home)), along(way.pts.len() - 1));
        let slot = (2.0 * flight::beats(Boomerang) * (back - out) / out).round();
        assert!((1.0..=7.0).contains(&slot), "{out} then {back}: {slot}");
        assert_eq!(hits(&p), [(0, 2, 130.0), (slot as u8, 1, 130.0)]);
        let [trace] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        assert_eq!(trace.path, way, "nothing stopped it: all of its way, out and back");
        let want = [(out / length, 0), (back / length, slot as u8)];
        assert_eq!(trace.contacts.len(), want.len());
        for (&(share, slot), (want_share, want_slot)) in trace.contacts.iter().zip(want) {
            assert!(
                (share - want_share).abs() < 1e-9 && slot == want_slot,
                "{:?}",
                trace.contacts
            );
        }

        // a note head on the way out, a third of the way to the turn
        let block = way.pts[turn / 3];
        let w = world(w.balls, &[head(block[0], block[1], 0.6)]);
        let p = fire(&w, 0, &attack(Boomerang, Landing::Plain, 1), 1.0, 0, aim);
        assert!(p.hits.is_empty());
        assert_eq!(bites(&p), [(0, 12.0)]);
        let [trace] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        assert_eq!((&trace.contacts[..], trace.path.back_from), (&[(1.0, 0)][..], None));
        assert!(trace.path.pts.len() <= turn / 3 + 1 && same(end(&trace.path), bite_at(&p.bites[0])));
    }

    /// A plan is plain data: written as JSON it reads back the same, its traces, pieces, writes and pendings too, and
    /// so does what landing it did.
    #[test]
    fn plans_read_back_from_json() {
        let balls = vec![
            ball(A, 0, SHOOTER),
            ball(B, 0, [400.0, 321.0]),
            ball(B, 1, [480.0, 321.0]),
        ];
        let w = world(balls, &[head(458.0, 279.0, 0.6)]);
        let shots = [
            (Straight, Landing::Split),
            (Straight, Landing::Sticky),
            (Straight, Landing::MakesCover),
            (Straight, Landing::Chain),
            (Boomerang, Landing::Plain),
        ];
        for (flight, landing) in shots {
            let p = fire(&w, 0, &attack(flight, landing, 1), 1.0, 0, [400.0, 321.0]);
            assert!(!p.hits.is_empty() && !p.traces.is_empty(), "{landing:?}");
            let json = serde_json::to_string(&p).expect("a plan is JSON");
            let back: Planned = serde_json::from_str(&json).expect("it reads back");
            assert_eq!(back, p, "{landing:?}");
            let done = apply(&mut w.clone(), &p, OWNER);
            let json = serde_json::to_string(&done).expect("what landing did is JSON");
            assert_eq!(serde_json::from_str::<Applied>(&json).expect("it reads back"), done);
        }
    }

    /// Every fighter's attack on pages as matches draw them (3 a side, half cover, one ball popped), from every ball
    /// at every enemy in every shape: the same shot plans the same; its hits and bites are on the eighths 0 to 7 in
    /// order, never on the shooter or a popped ball, for damage above 0; its first trace is its own flight's and
    /// touches something (aimed at a ball's middle, a shot meets that ball if nothing comes first), and every trace's
    /// contacts lie along it in order.
    #[test]
    fn every_kit_plans_on_a_real_page() {
        use crate::kit::KITS;
        use crate::page::{cover_pieces, spots};
        use bf_core::rng::Generator;

        for seed in 0..3 {
            let mut rng = Generator::new(seed);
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
                            let what = format!("seed {seed}: {} from {shooter} at {aim:?}, {variant}", kit.fighter);
                            assert_eq!(fire(&w, shooter, &kit.attack, 1.0, variant, aim), p, "{what}");
                            assert!(p.hits.is_sorted_by_key(|h| h.slot) && p.bites.is_sorted_by_key(|b| b.slot));
                            assert!(p.hits.iter().all(|h| h.slot <= 7) && p.bites.iter().all(|b| b.slot <= 7));
                            for h in &p.hits {
                                assert!(h.ball != shooter && w.balls[h.ball].alive() && h.damage > 0.0, "{what}");
                            }
                            assert_eq!(p.traces[0].flight, kit.attack.flight, "{what}");
                            assert!(!p.traces[0].contacts.is_empty(), "{what}");
                            for t in &p.traces {
                                let shares = t.contacts.iter().map(|c| c.0);
                                assert!(shares.clone().all(|s| (0.0..=1.0).contains(&s)), "{what}");
                                assert!(shares.collect::<Vec<_>>().is_sorted(), "{what}");
                            }
                        }
                    }
                }
            }
        }
    }
}
