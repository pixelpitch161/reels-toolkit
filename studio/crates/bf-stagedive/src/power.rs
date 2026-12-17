//! Pushes: what a fighter's own power reaches, and what it does when it acts (design 5.5 and 5.6, Appendix A).
//!
//! A line is the squares `1..=reach` from a place along a direction, ended by a wall square or the stage's end (holes
//! do not end it). Every push goes through [`slide`], so guards, holes, wet squares and stopping short all apply.

use crate::kit::{Power, RowRule, Shape};
use crate::stage::{Dir, Past, Sq};
use crate::world::{Crack, Guard, MoveEnd, Moved, Push, StickyOn, WallRun, World, slide};
use serde::Serialize;

/// Where a power is pointed. Which fields mean something depends on the shape; [`Aim::nobody`] has none set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aim {
    /// The line it goes along (for a Throw, the way to the neighbour it picks up).
    pub dir: Option<Dir>,
    /// The square it centres on: a Stomp's own square, a Lob's landing square.
    pub sq: Option<Sq>,
    /// The fighter it is meant to hit, as the world stood when aimed (acting looks again).
    pub target: Option<usize>,
    /// A turn in the line: the Flute's cobra goes `.0` squares along `dir`, then turns to `.1`; the Mellophone's
    /// echo (`dir` towards the LED wall) goes the `.0` squares to the wall and comes back down the column on the `.1`
    /// side.
    pub corner: Option<(u8, Dir)>,
    /// Clockwise rather than anticlockwise (the Spin's turn).
    pub cw: bool,
}

impl Aim {
    /// A push at nobody: the mover pushes, but at no one.
    pub fn nobody() -> Aim {
        Aim {
            dir: None,
            sq: None,
            target: None,
            corner: None,
            cw: false,
        }
    }

    /// Along a line at a fighter.
    pub(crate) fn line(dir: Dir, target: usize) -> Aim {
        Aim {
            dir: Some(dir),
            target: Some(target),
            ..Aim::nobody()
        }
    }

    /// Centred on a square.
    pub(crate) fn at(sq: Sq) -> Aim {
        Aim {
            sq: Some(sq),
            ..Aim::nobody()
        }
    }

    /// Whether it is the push at nobody.
    pub(crate) fn is_nobody(&self) -> bool {
        self.dir.is_none() && self.sq.is_none()
    }
}

/// What happened when a power or special acted.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum What {
    /// A fighter moved: pushed, pulled, or the mover itself rolling or stepping on.
    Moved(Moved),
    /// Two fighters traded places.
    Swapped {
        /// The swapper.
        a: usize,
        /// The fighter it traded with.
        b: usize,
    },
    /// A fighter thrown over the mover's head.
    Thrown(Moved),
    /// A wall went up on these squares.
    WallUp(Vec<Sq>),
    /// These squares cracked.
    Cracked(Vec<Sq>),
    /// These squares turned wet.
    Wet(Vec<Sq>),
    /// A sticky stuck on a fighter, to send it this way.
    Stuck {
        /// The fighter it sticks to.
        on: usize,
        /// The way it will send it.
        dir: Dir,
    },
    /// These fighters were braced or guarded.
    Guarded(Vec<usize>),
    /// These fighters cannot walk on their next turn.
    Rooted(Vec<usize>),
    /// These fighters push 1 less on their next turn.
    Weakened(Vec<usize>),
    /// These fighters count as light from now on.
    MadeLight(Vec<usize>),
    /// These squares were marked for a drop.
    Marked(Vec<Sq>),
    /// The mover leapt onto a square.
    Leapt(Moved),
    /// Fighters put back where they stood.
    Rewound(Vec<Moved>),
    /// A push at nobody.
    Nobody,
}

/// One thing that happened, and when within the play.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// The eighth of the turn's second bar it lands on (0 is the one).
    pub slot: u8,
    /// The sixteenth after its slot, for quick taps.
    pub tap: u8,
    /// What happened.
    pub what: What,
}

impl Event {
    fn new(tap: u8, what: What) -> Event {
        Event { slot: 0, tap, what }
    }
}

/// The squares `1..=reach` from `from` along `dir`, ended by a wall square or the stage's end; holes do not end it.
pub(crate) fn line(world: &World, from: Sq, dir: Dir, reach: u8) -> Vec<Sq> {
    let mut out = Vec::new();
    let mut s = from;
    for _ in 0..reach {
        s = s + dir;
        if !world.stage.on(s) || world.wall_at(s) {
            break;
        }
        out.push(s);
    }
    out
}

/// The first fighter still in along a line, if any.
pub(crate) fn first_in(world: &World, from: Sq, dir: Dir, reach: u8) -> Option<usize> {
    line(world, from, dir, reach).into_iter().find_map(|s| world.at(s))
}

/// A plain push of `base` squares (before size) of `who` by `by`.
pub(crate) fn push(world: &World, who: usize, by: usize, dir: Dir, base: u8) -> Push {
    Push {
        who,
        by,
        dir,
        squares: world.fighters[who].size.sent(base),
        through_walls: false,
        unstoppable: false,
        past_puller: false,
    }
}

/// Slides the pushes and makes an event of each move, or one push at nobody when there are none.
pub(crate) fn slide_events(world: &mut World, pushes: &[Push], tap: u8) -> Vec<Event> {
    if pushes.is_empty() {
        return vec![Event::new(tap, What::Nobody)];
    }
    slide(world, pushes)
        .into_iter()
        .map(|m| Event::new(tap, What::Moved(m)))
        .collect()
}

/// The four lines a Shove, Pierce, Fan, Chain or Hook aims along: straight, or the Bass Guitar's diagonals.
fn lines_of(p: &Power) -> [Dir; 4] {
    if p.rule == RowRule::Diagonals {
        Dir::DIAGONAL
    } else {
        Dir::STRAIGHT
    }
}

/// The three lines of a Fan pointed `dir`: the diagonal on its left, straight ahead, the diagonal on its right.
pub(crate) fn fan(dir: Dir) -> [Dir; 3] {
    [dir.ccw(), dir, dir.cw()]
}

/// The two columns the Mellophone's echo can come back down, by the side they are on.
const ECHO_SIDES: [Dir; 2] = [Dir::W, Dir::E];

/// The echo's target: with the mover's column clear of fighters and wall squares up to the LED wall (within reach),
/// the first fighter down the column on `side`, from the back row towards the crowd.
fn echo_target(world: &World, me: Sq, side: Dir, reach: u8) -> Option<usize> {
    let up = line(world, me, Dir::N, reach);
    let clear = up.len() == me.r as usize && up.iter().all(|&s| world.at(s).is_none());
    if !clear {
        return None;
    }
    first_in(world, Sq::new(me.c + side.dc, -1), Dir::S, reach)
}

/// The cobra's target: along `dir` for `k` squares, all on the stage with no fighter or wall square, then turned to
/// `turn`, the first fighter within the rest of the reach.
fn cobra_target(world: &World, me: Sq, dir: Dir, k: u8, turn: Dir, reach: u8) -> Option<usize> {
    let leg = line(world, me, dir, k);
    if leg.len() != k as usize || leg.iter().any(|&s| world.at(s).is_some()) {
        return None;
    }
    first_in(world, *leg.last()?, turn, reach.saturating_sub(k))
}

/// The Bass Drum's target: the first fighter in the line with only open floor before it (it rolls, so a hole ends
/// its line too).
fn roll_target(world: &World, me: Sq, dir: Dir, reach: u8) -> Option<usize> {
    for s in line(world, me, dir, reach) {
        if world.holes.contains(&s) {
            return None;
        }
        if let Some(t) = world.at(s) {
            return Some(t);
        }
    }
    None
}

/// The first fighter a Shove's aim hits now, and the way it sends it.
fn shove_target(world: &World, me: Sq, p: &Power, aim: &Aim) -> Option<(usize, Dir)> {
    let dir = aim.dir?;
    match (p.rule, aim.corner) {
        (RowRule::Echo, Some((_, side))) => echo_target(world, me, side, p.reach).map(|t| (t, Dir::S)),
        (RowRule::Cobra, Some((k, turn))) => cobra_target(world, me, dir, k, turn, p.reach).map(|t| (t, turn)),
        (RowRule::RollIn, _) => roll_target(world, me, dir, p.reach).map(|t| (t, dir)),
        _ => first_in(world, me, dir, p.reach).map(|t| (t, dir)),
    }
}

/// Every aim of a Shove that reaches someone: its four lines, the echo's two columns, the cobra's turned lines.
fn shove_aims(world: &World, me: Sq, p: &Power) -> Vec<Aim> {
    let mut out = Vec::new();
    for dir in lines_of(p) {
        let target = match p.rule {
            RowRule::RollIn => roll_target(world, me, dir, p.reach),
            _ => first_in(world, me, dir, p.reach),
        };
        if let Some(t) = target {
            out.push(Aim::line(dir, t));
        }
    }
    if p.rule == RowRule::Echo {
        for side in ECHO_SIDES {
            if let Some(t) = echo_target(world, me, side, p.reach) {
                out.push(Aim {
                    corner: Some((me.r as u8, side)),
                    ..Aim::line(Dir::N, t)
                });
            }
        }
    }
    if p.rule == RowRule::Cobra {
        for dir in Dir::STRAIGHT {
            for k in 1..p.reach {
                if line(world, me, dir, k).len() != k as usize {
                    break;
                }
                for turn in [dir.cw().cw(), dir.ccw().ccw()] {
                    if let Some(t) = cobra_target(world, me, dir, k, turn, p.reach) {
                        out.push(Aim {
                            corner: Some((k, turn)),
                            ..Aim::line(dir, t)
                        });
                    }
                }
            }
        }
    }
    out
}

/// The fighters still in, other than the mover, within `reach` (Chebyshev) of `centre`.
pub(crate) fn round(world: &World, f: usize, centre: Sq, reach: u8) -> Vec<usize> {
    let reach = reach as i8;
    (0..world.fighters.len())
        .filter(|&i| {
            let d = dist(world.fighters[i].sq, centre);
            i != f && !world.fighters[i].out && d >= 1 && d <= reach
        })
        .collect()
}

/// A Chain's row: the first fighter in the line and the touching fighters behind it along the line, in order.
pub(crate) fn chain_row(world: &World, me: Sq, dir: Dir, reach: u8) -> Vec<usize> {
    let Some(first) = first_in(world, me, dir, reach) else {
        return Vec::new();
    };
    let mut row = vec![first];
    let mut s = world.fighters[first].sq + dir;
    while let Some(next) = world.at(s) {
        row.push(next);
        s = s + dir;
    }
    row
}

/// Whether a Cello on `me` can throw its neighbour that way: the square past it on the other side is free, past the
/// front or a side edge, or a hole.
fn can_throw_to(world: &World, me: Sq, dir: Dir) -> bool {
    let land = me + dir.back();
    world.free(land) || world.stage.past(land) == Past::Out || world.holes.contains(&land)
}

/// Chebyshev distance between two squares.
pub(crate) fn dist(a: Sq, b: Sq) -> i8 {
    (a.c - b.c).abs().max((a.r - b.r).abs())
}

/// Whether the square is floor: on the stage, not a hole, not a wall square.
fn floor(world: &World, s: Sq) -> bool {
    world.stage.on(s) && !world.holes.contains(&s) && !world.wall_at(s)
}

/// A Swap's or the Marimba's aim: at fighter `t` on its square.
pub(crate) fn at_fighter(world: &World, t: usize) -> Aim {
    Aim {
        target: Some(t),
        ..Aim::at(world.fighters[t].sq)
    }
}

/// The squares a Crack cracks along `dir`: under the first fighter in the line within reach, and for the Timpani
/// the next square along too, when it is floor (on the stage, not a hole or a wall square).
fn crack_squares(world: &World, me: Sq, p: &Power, dir: Dir) -> Vec<Sq> {
    let Some(t) = first_in(world, me, dir, p.reach) else {
        return Vec::new();
    };
    let under = world.fighters[t].sq;
    let mut out = vec![under];
    let next = under + dir;
    if p.rule == RowRule::TwoCracks && floor(world, next) {
        out.push(next);
    }
    out
}

/// Whether a wall can go up on the square: free, and not cracked (a cracked square is about to give way).
pub(crate) fn wall_can_stand(world: &World, s: Sq) -> bool {
    world.free(s) && !world.cracks.iter().any(|c| c.sq == s)
}

/// A Wall's run of `len` squares from `first` along `dir`, if a wall can stand on every one and each is within
/// `reach` of `me`.
fn wall_run(world: &World, me: Sq, first: Sq, dir: Dir, len: u8, reach: u8) -> Option<Vec<Sq>> {
    let mut sqs = Vec::new();
    let mut s = first;
    for _ in 0..len {
        if !wall_can_stand(world, s) || dist(me, s) > reach as i8 {
            return None;
        }
        sqs.push(s);
        s = s + dir;
    }
    (!sqs.is_empty()).then_some(sqs)
}

/// The ways a Wall's run goes: across, then down.
const WALL_DIRS: [Dir; 2] = [Dir::E, Dir::S];

/// Every run a Wall can put up, row by row from the back, then column by column, across before down.
fn wall_aims(world: &World, me: Sq, p: &Power) -> Vec<Aim> {
    let reach = p.reach.min(world.stage.n) as i8;
    let mut out = Vec::new();
    for r in me.r - reach..=me.r + reach {
        for c in me.c - reach..=me.c + reach {
            for dir in WALL_DIRS {
                let first = Sq::new(c, r);
                if wall_run(world, me, first, dir, p.wall_len, p.reach).is_some() {
                    out.push(Aim {
                        dir: Some(dir),
                        ..Aim::at(first)
                    });
                }
            }
        }
    }
    out
}

/// The squares a Slick newly wets along `dir`: those of the first `wet` squares of the line that are neither holes
/// nor wet already.
fn wet_squares(world: &World, me: Sq, p: &Power, dir: Dir) -> Vec<Sq> {
    line(world, me, dir, p.wet)
        .into_iter()
        .filter(|s| !world.holes.contains(s) && !world.wet.contains(s))
        .collect()
}

/// Every aim fighter `f`'s power `p` offers from where it stands: only aims that reach someone, or the push at
/// nobody alone when none does. A Wall offers every run it can put up (never on a cracked square) and a Slick every
/// line with someone in reach or a square not yet wet, someone near or not.
pub fn aims(world: &World, f: usize, p: &Power) -> Vec<Aim> {
    let me = world.fighters[f].sq;
    let mut out = match p.shape {
        Shape::Shove => shove_aims(world, me, p),
        Shape::Pierce | Shape::Chain | Shape::Hook => lines_of(p)
            .into_iter()
            .filter_map(|d| first_in(world, me, d, p.reach).map(|t| Aim::line(d, t)))
            .collect(),
        Shape::Fan => lines_of(p)
            .into_iter()
            .filter_map(|d| {
                let t = fan(d).into_iter().find_map(|l| first_in(world, me, l, p.reach))?;
                Some(Aim::line(d, t))
            })
            .collect(),
        Shape::Stomp => {
            if round(world, f, me, p.reach).is_empty() {
                Vec::new()
            } else {
                vec![Aim::at(me)]
            }
        }
        Shape::Lob => {
            let reach = p.reach.min(world.stage.n) as i8;
            let mut out = Vec::new();
            for r in me.r - reach..=me.r + reach {
                for c in me.c - reach..=me.c + reach {
                    let s = Sq::new(c, r);
                    if s != me && world.stage.on(s) && !round(world, f, s, 1).is_empty() {
                        out.push(Aim::at(s));
                    }
                }
            }
            out
        }
        Shape::Throw => Dir::ALL8
            .into_iter()
            .filter_map(|d| {
                let t = world.at(me + d)?;
                can_throw_to(world, me, d).then(|| Aim::line(d, t))
            })
            .collect(),
        Shape::Swap => round(world, f, me, p.reach)
            .into_iter()
            .map(|t| at_fighter(world, t))
            .collect(),
        Shape::Spin => {
            if round(world, f, me, 1).is_empty() {
                Vec::new()
            } else {
                [true, false].into_iter().map(|cw| Aim { cw, ..Aim::at(me) }).collect()
            }
        }
        Shape::Crack if p.rule == RowRule::FarCrack => round(world, f, me, p.reach)
            .into_iter()
            .map(|t| at_fighter(world, t))
            .collect(),
        Shape::Crack | Shape::Sticky => Dir::STRAIGHT
            .into_iter()
            .filter_map(|d| first_in(world, me, d, p.reach).map(|t| Aim::line(d, t)))
            .collect(),
        Shape::Wall => wall_aims(world, me, p),
        Shape::Slick => Dir::STRAIGHT
            .into_iter()
            .filter_map(|d| {
                let target = first_in(world, me, d, p.reach);
                (target.is_some() || !wet_squares(world, me, p, d).is_empty()).then_some(Aim {
                    dir: Some(d),
                    target,
                    ..Aim::nobody()
                })
            })
            .collect(),
    };
    if out.is_empty() {
        out.push(Aim::nobody());
    }
    out
}

/// Fighter `f` acts its power `p` at `aim`, adding `extra` squares to every push it makes (LOW and Giant), and returns
/// what happened in order, every event at slot 0. Whoever the aim reaches is found again as the world stands now; an
/// aim that reaches nobody now, or [`Aim::nobody`], gives a push at nobody. The Bass Clarinet is braced after it shoves
/// on a turn it did not walk (ruling 29: its endpin plants only standing still), until its side moves again. A mover
/// put out by a bounce-back acts no further. The outs and push counts are the match's to keep.
pub fn act(world: &mut World, f: usize, p: &Power, aim: &Aim, extra: u8) -> Vec<Event> {
    let mut events = if aim.is_nobody() {
        vec![Event::new(0, What::Nobody)]
    } else {
        match p.shape {
            Shape::Shove => act_shove(world, f, p, aim, extra),
            Shape::Pierce => {
                let dir = aim.dir.unwrap_or(Dir::N);
                let me = world.fighters[f].sq;
                let pushes: Vec<Push> = line(world, me, dir, p.reach)
                    .into_iter()
                    .filter_map(|s| world.at(s))
                    .map(|t| push(world, t, f, dir, p.sends + extra))
                    .collect();
                slide_events(world, &pushes, 0)
            }
            Shape::Fan => {
                let me = world.fighters[f].sq;
                let pushes: Vec<Push> = fan(aim.dir.unwrap_or(Dir::N))
                    .into_iter()
                    .filter_map(|l| first_in(world, me, l, p.reach).map(|t| push(world, t, f, l, p.sends + extra)))
                    .collect();
                slide_events(world, &pushes, 0)
            }
            Shape::Stomp | Shape::Lob => {
                let centre = aim.sq.unwrap_or(world.fighters[f].sq);
                let reach = if p.shape == Shape::Stomp { p.reach } else { 1 };
                let pushes: Vec<Push> = round(world, f, centre, reach)
                    .into_iter()
                    .filter_map(|t| {
                        let dir = Dir::of(centre, world.fighters[t].sq)?;
                        Some(push(world, t, f, dir, p.sends + extra))
                    })
                    .collect();
                slide_events(world, &pushes, 0)
            }
            Shape::Chain => {
                let dir = aim.dir.unwrap_or(Dir::N);
                let me = world.fighters[f].sq;
                let pushes: Vec<Push> = chain_row(world, me, dir, p.reach)
                    .last()
                    .map(|&t| push(world, t, f, dir, p.sends + extra))
                    .into_iter()
                    .collect();
                slide_events(world, &pushes, 0)
            }
            Shape::Hook => {
                let dir = aim.dir.unwrap_or(Dir::N);
                let me = world.fighters[f].sq;
                let pushes: Vec<Push> = first_in(world, me, dir, p.reach)
                    .map(|t| Push {
                        past_puller: true,
                        ..push(world, t, f, dir.back(), p.sends + extra)
                    })
                    .into_iter()
                    .collect();
                slide_events(world, &pushes, 0)
            }
            Shape::Throw => act_throw(world, f, p, aim, extra),
            Shape::Swap => act_swap(world, f, p, aim, extra),
            Shape::Spin => act_spin(world, f, aim, extra),
            Shape::Crack => act_crack(world, f, p, aim),
            Shape::Wall => act_wall(world, f, p, aim, extra),
            Shape::Slick => act_slick(world, f, p, aim, extra),
            Shape::Sticky => act_sticky(world, f, p, aim, extra),
        }
    };
    if p.rule == RowRule::Endpin && !world.fighters[f].out && !world.fighters[f].walked {
        world.fighters[f].guard = Guard::Brace;
        events.push(Event::new(0, What::Guarded(vec![f])));
    }
    events
}

/// A Shove: `taps` pushes a sixteenth apart, each at whoever is first by then. The Viola shoves `rested` when it was
/// not its side's last mover; the Contrabass moves the whole touching row in front and steps into the freed square;
/// the Bass Drum rolls up to its target first.
fn act_shove(world: &mut World, f: usize, p: &Power, aim: &Aim, extra: u8) -> Vec<Event> {
    let rested = p.rule == RowRule::Rest && !world.fighters[f].moved_last;
    let base = if rested { p.rested } else { p.sends } + extra;
    let mut events = Vec::new();
    for tap in 0..p.taps.max(1) {
        // A bounce-back can put the mover out: then its act ends.
        if world.fighters[f].out {
            break;
        }
        let me = world.fighters[f].sq;
        let Some((target, dir)) = shove_target(world, me, p, aim) else {
            events.push(Event::new(tap, What::Nobody));
            continue;
        };
        if p.rule == RowRule::RollIn {
            let stop = world.fighters[target].sq + dir.back();
            if stop != me {
                let mut path = vec![me];
                let mut s = me;
                while s != stop {
                    s = s + dir;
                    path.push(s);
                }
                world.fighters[f].sq = stop;
                let roll = Moved {
                    who: f,
                    path,
                    end: MoveEnd::Stopped,
                };
                events.push(Event::new(tap, What::Moved(roll)));
            }
        }
        let mut row = vec![target];
        if p.rule == RowRule::WalkOn {
            let mut s = world.fighters[target].sq + dir;
            while let Some(next) = world.at(s) {
                row.push(next);
                s = s + dir;
            }
        }
        let pushes: Vec<Push> = row.iter().map(|&t| push(world, t, f, dir, base)).collect();
        events.extend(slide_events(world, &pushes, tap));
        if p.rule == RowRule::WalkOn && !world.fighters[f].out {
            let me = world.fighters[f].sq;
            let freed = me + dir;
            if world.free(freed) {
                world.fighters[f].sq = freed;
                let step = Moved {
                    who: f,
                    path: vec![me, freed],
                    end: MoveEnd::Stopped,
                };
                events.push(Event::new(tap, What::Moved(step)));
            }
        }
    }
    events
}

/// A Throw: the neighbour that way lands on the square just past the Cello on the other side, then slides on
/// `sent - 1`; past the front or a side edge, or onto a hole, it is out. A guarded neighbour is pushed instead, so its
/// guard answers as to any push.
fn act_throw(world: &mut World, f: usize, p: &Power, aim: &Aim, extra: u8) -> Vec<Event> {
    let me = world.fighters[f].sq;
    let Some(dir) = aim.dir else {
        return vec![Event::new(0, What::Nobody)];
    };
    let Some(t) = world.at(me + dir).filter(|_| can_throw_to(world, me, dir)) else {
        return vec![Event::new(0, What::Nobody)];
    };
    let away = dir.back();
    let thrown = push(world, t, f, away, p.sends + extra);
    if world.fighters[t].guard != Guard::None {
        return slide_events(world, &[thrown], 0);
    }
    let from = world.fighters[t].sq;
    let land = me + away;
    if !world.free(land) {
        world.fighters[t].out = true;
        world.fighters[t].sq = me;
        let hole = world.holes.contains(&land);
        let moved = Moved {
            who: t,
            path: vec![from],
            end: MoveEnd::Out { over: me, hole },
        };
        return vec![Event::new(0, What::Thrown(moved))];
    }
    world.fighters[t].sq = land;
    let on = Push {
        squares: thrown.squares - 1,
        ..thrown
    };
    let moved = match slide(world, &[on]).into_iter().next() {
        Some(m) => Moved {
            path: [vec![from], m.path].concat(),
            ..m
        },
        None => Moved {
            who: t,
            path: vec![from, land],
            end: MoveEnd::Stopped,
        },
    };
    vec![Event::new(0, What::Thrown(moved))]
}

/// A push at nobody, as a whole act.
pub(crate) fn nobody() -> Vec<Event> {
    vec![Event::new(0, What::Nobody)]
}

/// A Swap: the swapper trades places with the aimed fighter, still in and within its reach (size does not count),
/// then bumps it `sends` on (by size), away from the swapper, through [`slide`]. A braced fighter is not swapped.
fn act_swap(world: &mut World, f: usize, p: &Power, aim: &Aim, extra: u8) -> Vec<Event> {
    let me = world.fighters[f].sq;
    let Some(t) = aim.target.filter(|t| round(world, f, me, p.reach).contains(t)) else {
        return nobody();
    };
    if world.fighters[t].guard == Guard::Brace {
        return nobody();
    }
    let there = world.fighters[t].sq;
    world.fighters[f].sq = there;
    world.fighters[t].sq = me;
    let mut events = vec![Event::new(0, What::Swapped { a: f, b: t })];
    if let Some(away) = Dir::of(there, me) {
        let bump = push(world, t, f, away, p.sends + extra);
        events.extend(slide_events(world, &[bump], 0));
    }
    events
}

/// A Spin: every fighter on the eight squares round the spinner moves one notch round it at once, clockwise as seen
/// on the map when `aim.cw`, whatever its size. Past the front or a side edge, or onto a hole, it is out. Past the
/// back edge (stopped by the LED wall), onto a wall square, braced, or turning onto the square of one that stays, it
/// stays. One event per fighter on the ring, from the square towards the LED wall round clockwise. Then (ruling 31,
/// like Swap and Wall) every fighter on the ring still in and not braced slides `1 + extra` (by size) outward from
/// the spinner, all in one [`slide`] (farthest first), so a decoy or bounce answers it.
fn act_spin(world: &mut World, f: usize, aim: &Aim, extra: u8) -> Vec<Event> {
    if aim.sq.is_none() {
        return nobody();
    }
    let me = world.fighters[f].sq;
    let notch = |d: Dir| if aim.cw { d.cw() } else { d.ccw() };
    // Each fighter on the ring: who, from, to, and how it ends if it does not move.
    let mut ring: Vec<(usize, Sq, Sq, Option<MoveEnd>)> = Dir::ALL8
        .into_iter()
        .filter_map(|d| {
            let who = world.at(me + d)?;
            let (from, to) = (me + d, me + notch(d));
            let end = if world.fighters[who].guard == Guard::Brace {
                Some(MoveEnd::Held)
            } else {
                match world.stage.past(to) {
                    Past::Wall => Some(MoveEnd::Wall),
                    Past::Out => Some(MoveEnd::Out {
                        over: from,
                        hole: false,
                    }),
                    Past::On if world.holes.contains(&to) => Some(MoveEnd::Out { over: from, hole: true }),
                    Past::On if world.wall_at(to) => Some(MoveEnd::Stopped),
                    Past::On => None,
                }
            };
            Some((who, from, to, end))
        })
        .collect();
    if ring.is_empty() {
        return nobody();
    }
    // Turning onto the square of one that stays, it stays too, until nothing changes.
    let stays = |e: &Option<MoveEnd>| matches!(e, Some(MoveEnd::Held | MoveEnd::Wall | MoveEnd::Stopped));
    loop {
        let staying: Vec<Sq> = ring.iter().filter(|r| stays(&r.3)).map(|r| r.1).collect();
        let mut changed = false;
        for r in ring.iter_mut().filter(|r| r.3.is_none() && staying.contains(&r.2)) {
            r.3 = Some(MoveEnd::Stopped);
            changed = true;
        }
        if !changed {
            break;
        }
    }
    let mut events = Vec::new();
    for &(who, from, to, end) in &ring {
        let moved = match end {
            None => {
                world.fighters[who].sq = to;
                Moved {
                    who,
                    path: vec![from, to],
                    end: MoveEnd::Stopped,
                }
            }
            Some(end) => {
                if matches!(end, MoveEnd::Out { .. }) {
                    world.fighters[who].out = true;
                }
                Moved {
                    who,
                    path: vec![from],
                    end,
                }
            }
        };
        events.push(Event::new(0, What::Moved(moved)));
    }
    let shoves: Vec<Push> = ring
        .iter()
        .filter(|r| !world.fighters[r.0].out && world.fighters[r.0].guard != Guard::Brace)
        .filter_map(|r| Some(push(world, r.0, f, Dir::of(me, world.fighters[r.0].sq)?, 1 + extra)))
        .collect();
    if !shoves.is_empty() {
        events.extend(slide_events(world, &shoves, 0));
    }
    events
}

/// A Crack: the Sousaphone cracks the square under the first fighter in the aimed line, the Timpani that square and
/// the next along, the Marimba the aimed fighter's square within its reach. Each gives way on the next turn's one; a
/// square already cracked stays as it was.
fn act_crack(world: &mut World, f: usize, p: &Power, aim: &Aim) -> Vec<Event> {
    let me = world.fighters[f].sq;
    let squares = if p.rule == RowRule::FarCrack {
        match aim.sq {
            Some(s) if (1..=p.reach as i8).contains(&dist(me, s)) && floor(world, s) => vec![s],
            _ => Vec::new(),
        }
    } else {
        aim.dir.map_or_else(Vec::new, |d| crack_squares(world, me, p, d))
    };
    let new: Vec<Sq> = squares.into_iter().filter(|&s| !cracked(world, s)).collect();
    crack(world, new)
}

/// Whether the square is already cracked.
fn cracked(world: &World, s: Sq) -> bool {
    world.cracks.iter().any(|c| c.sq == s)
}

/// Cracks these squares, to give way on the next turn's one, as one `Cracked` event; nobody when there are none.
fn crack(world: &mut World, new: Vec<Sq>) -> Vec<Event> {
    if new.is_empty() {
        return nobody();
    }
    let falls_turn = world.turn + 1;
    world.cracks.extend(new.iter().map(|&sq| Crack { sq, falls_turn }));
    vec![Event::new(0, What::Cracked(new))]
}

/// A repeat of a Crack in a special (Ruling 19): it runs on along its line past `last`, the last square the special
/// cracked, and cracks the next floor square not yet cracked (the Timpani the next two). The line is the aimed `dir`,
/// or for the Marimba the way from the mover to the aimed square. Holes are passed over; a wall square or the
/// stage's end stops the run. Nobody when no square is left.
pub(crate) fn crack_on(world: &mut World, f: usize, p: &Power, aim: &Aim, last: Sq) -> Vec<Event> {
    let dir = if p.rule == RowRule::FarCrack {
        aim.sq.and_then(|s| Dir::of(world.fighters[f].sq, s))
    } else {
        aim.dir
    };
    let Some(dir) = dir else {
        return nobody();
    };
    let count = if p.rule == RowRule::TwoCracks { 2 } else { 1 };
    let mut new = Vec::new();
    let mut s = last + dir;
    while new.len() < count && world.stage.on(s) && !world.wall_at(s) {
        if floor(world, s) && !cracked(world, s) {
            new.push(s);
        }
        s = s + dir;
    }
    crack(world, new)
}

/// A Wall: the aimed run goes up, if still free and in reach, and stands until `world.wall_until`; then every fighter
/// on the eight squares round it but the builder is shoved `sends` (by size) away from its nearest wall square (ties
/// by the run's order), all in one [`slide`].
fn act_wall(world: &mut World, f: usize, p: &Power, aim: &Aim, extra: u8) -> Vec<Event> {
    let me = world.fighters[f].sq;
    let (Some(first), Some(dir)) = (aim.sq, aim.dir) else {
        return nobody();
    };
    let Some(sqs) = wall_run(world, me, first, dir, p.wall_len, p.reach) else {
        return nobody();
    };
    raise_wall(world, f, sqs, p.sends + extra, &[f])
}

/// Raises a wall on `sqs` that stands until `world.wall_until`, then shoves every fighter still in on the eight
/// squares round it, but those in `spared`, `base` (by size) away from its nearest wall square (straight-line distance,
/// ties by the run's order), all in one [`slide`]. `f` is the builder.
pub(crate) fn raise_wall(world: &mut World, f: usize, sqs: Vec<Sq>, base: u8, spared: &[usize]) -> Vec<Event> {
    world.walls.push(WallRun {
        sqs: sqs.clone(),
        until: world.wall_until,
    });
    let mut events = vec![Event::new(0, What::WallUp(sqs.clone()))];
    let pushes: Vec<Push> = (0..world.fighters.len())
        .filter(|&t| !spared.contains(&t) && !world.fighters[t].out)
        .filter_map(|t| {
            let at = world.fighters[t].sq;
            let nearest = sqs
                .iter()
                .filter(|&&s| dist(s, at) == 1)
                .min_by_key(|&&s| (s.c - at.c).pow(2) + (s.r - at.r).pow(2))?;
            Some(push(world, t, f, Dir::of(*nearest, at)?, base))
        })
        .collect();
    if !pushes.is_empty() {
        events.extend(slide_events(world, &pushes, 0));
    }
    events
}

/// A Slick: the first `wet` squares of the aimed line turn wet (the event lists only those newly wet), then the first
/// fighter in the line within reach goes `sends` (by size) along it, over the wet squares.
fn act_slick(world: &mut World, f: usize, p: &Power, aim: &Aim, extra: u8) -> Vec<Event> {
    let Some(dir) = aim.dir else {
        return nobody();
    };
    let me = world.fighters[f].sq;
    let wet = wet_squares(world, me, p, dir);
    let target = first_in(world, me, dir, p.reach);
    if wet.is_empty() && target.is_none() {
        return nobody();
    }
    world.wet.extend(wet.iter().copied());
    let mut events = Vec::new();
    if !wet.is_empty() {
        events.push(Event::new(0, What::Wet(wet)));
    }
    if let Some(t) = target {
        let shove = push(world, t, f, dir, p.sends + extra);
        events.extend(slide_events(world, &[shove], 0));
    }
    events
}

/// A Sticky: the first fighter in the aimed line within reach gets a sticky that will send it `sends` along the line
/// (size counts when it pops).
fn act_sticky(world: &mut World, f: usize, p: &Power, aim: &Aim, extra: u8) -> Vec<Event> {
    let Some(dir) = aim.dir else {
        return nobody();
    };
    let me = world.fighters[f].sq;
    let Some(on) = first_in(world, me, dir, p.reach) else {
        return nobody();
    };
    world.stickies.push(StickyOn {
        on,
        by: f,
        dir,
        sends: p.sends + extra,
    });
    vec![Event::new(0, What::Stuck { on, dir })]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::kit;
    use crate::stage::Stage;
    use crate::world::{Crack, FighterState, StickyOn, WallRun};

    /// An `n` by `n` stage with these fighters: roster key, side and square.
    fn world(n: u8, list: &[(&str, u8, (i8, i8))]) -> World {
        let fighters = list
            .iter()
            .map(|&(name, side, (c, r))| FighterState::at_table(side, kit(name).unwrap(), Sq::new(c, r)))
            .collect();
        World::new(Stage { n }, fighters)
    }

    fn sq(c: i8, r: i8) -> Sq {
        Sq::new(c, r)
    }

    fn sqs(list: &[(i8, i8)]) -> Vec<Sq> {
        list.iter().map(|&(c, r)| Sq::new(c, r)).collect()
    }

    fn at(w: &World) -> Vec<Sq> {
        w.fighters.iter().map(|f| f.sq).collect()
    }

    /// Fighter `f` acts its own power at `aim`.
    fn act_own(w: &mut World, f: usize, aim: &Aim) -> Vec<Event> {
        let p = w.fighters[f].power;
        act(w, f, &p, aim, 0)
    }

    fn aims_own(w: &World, f: usize) -> Vec<Aim> {
        aims(w, f, &w.fighters[f].power)
    }

    fn moved(e: &Event) -> &Moved {
        match &e.what {
            What::Moved(m) | What::Thrown(m) => m,
            other => panic!("not a move: {other:?}"),
        }
    }

    #[test]
    fn nobody_in_reach_offers_the_push_at_nobody() {
        let mut w = world(5, &[("TRUMPET", 0, (0, 0)), ("TUBA", 1, (4, 4))]);
        assert_eq!(aims_own(&w, 0), vec![Aim::nobody()]);
        assert_eq!(aims_own(&w, 1), vec![Aim::nobody()]);
        let events = act_own(&mut w, 0, &Aim::nobody());
        assert_eq!(events, vec![Event::new(0, What::Nobody)]);
        // An aim whose line is empty by now pushes at nobody too, once a tap.
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(events.len(), 3);
        assert!(events.iter().all(|e| e.what == What::Nobody));
        assert_eq!(at(&w), sqs(&[(0, 0), (4, 4)]));
    }

    #[test]
    fn trumpet_three_taps_retarget() {
        // A light Violin next to it falls into the hole with the first tap; the next two hit the heavy Tuba, first in
        // line by then, 1 square each, the last one off the side.
        let mut w = world(7, &[("TRUMPET", 0, (2, 2)), ("VIOLIN", 1, (3, 2)), ("TUBA", 1, (5, 2))]);
        w.holes.insert(sq(4, 2));
        let aim = aims_own(&w, 0);
        assert_eq!(aim, vec![Aim::line(Dir::E, 1)]);
        let events = act_own(&mut w, 0, &aim[0]);
        let taps: Vec<(u8, usize)> = events.iter().map(|e| (e.tap, moved(e).who)).collect();
        assert_eq!(taps, vec![(0, 1), (1, 2), (2, 2)]);
        assert_eq!(
            moved(&events[0]).end,
            MoveEnd::Out {
                over: sq(3, 2),
                hole: true
            }
        );
        assert_eq!(moved(&events[1]).path, sqs(&[(5, 2), (6, 2)]));
        assert_eq!(
            moved(&events[2]).end,
            MoveEnd::Out {
                over: sq(6, 2),
                hole: false
            }
        );
        assert!(events.iter().all(|e| e.slot == 0));
        assert!(w.fighters[1].out && w.fighters[2].out);
    }

    #[test]
    fn viola_shoves_three_after_rest() {
        let mut w = world(7, &[("VIOLA", 0, (0, 3)), ("BASS TRUMPET", 1, (1, 3))]);
        let aim = Aim::line(Dir::E, 1);
        assert_eq!(aims_own(&w, 0), vec![aim]);
        // It was not its side's last mover: it shoves 3.
        act_own(&mut w, 0, &aim);
        assert_eq!(w.fighters[1].sq, sq(4, 3));
        // Having moved last, it shoves 1.
        w.fighters[0].moved_last = true;
        act_own(&mut w, 0, &aim);
        assert_eq!(w.fighters[1].sq, sq(4, 3));
        w.fighters[0].sq = sq(3, 3);
        act_own(&mut w, 0, &aim);
        assert_eq!(w.fighters[1].sq, sq(5, 3));
    }

    #[test]
    fn endpin_braces() {
        let mut w = world(5, &[("BASS CLARINET", 0, (2, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(moved(&events[0]).path, sqs(&[(3, 2), (4, 2)]));
        assert_eq!(events.last().unwrap().what, What::Guarded(vec![0]));
        assert_eq!(w.fighters[0].guard, Guard::Brace);
        // Nothing moves it now.
        let p = w.fighters[1].power;
        w.fighters[1].sq = sq(3, 2);
        let events = act(&mut w, 1, &p, &Aim::line(Dir::W, 0), 0);
        assert_eq!(moved(&events[0]).end, MoveEnd::Held);
        assert_eq!(w.fighters[0].sq, sq(2, 2));
        // Even a push at nobody plants it.
        let mut w = world(5, &[("BASS CLARINET", 0, (2, 2))]);
        act_own(&mut w, 0, &Aim::nobody());
        assert_eq!(w.fighters[0].guard, Guard::Brace);
    }

    #[test]
    fn endpin_plants_only_standing_still() {
        // Ruling 29: on a turn the Bass Clarinet walked it shoves without bracing, so the next push moves it.
        let mut w = world(5, &[("BASS CLARINET", 0, (2, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        w.fighters[0].walked = true;
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(moved(&events[0]).path, sqs(&[(3, 2), (4, 2)]));
        assert!(!events.iter().any(|e| matches!(e.what, What::Guarded(_))));
        assert_eq!(w.fighters[0].guard, Guard::None);
        let p = w.fighters[1].power;
        w.fighters[1].sq = sq(3, 2);
        act(&mut w, 1, &p, &Aim::line(Dir::W, 0), 0);
        assert_eq!(w.fighters[0].sq, sq(0, 2));
        // Standing still it plants again.
        w.fighters[0].walked = false;
        act_own(&mut w, 0, &Aim::nobody());
        assert_eq!(w.fighters[0].guard, Guard::Brace);
    }

    #[test]
    fn contrabass_walks_on() {
        // The touching row in front goes 1 (the light Trumpet 2), farthest first; the Contrabass steps in after.
        let mut w = world(
            7,
            &[
                ("CONTRABASS", 0, (1, 3)),
                ("BASS TRUMPET", 1, (2, 3)),
                ("TRUMPET", 1, (3, 3)),
                ("TUBA", 1, (5, 3)),
            ],
        );
        let aim = aims_own(&w, 0);
        assert_eq!(aim, vec![Aim::line(Dir::E, 1)]);
        let events = act_own(&mut w, 0, &aim[0]);
        let who: Vec<usize> = events.iter().map(|e| moved(e).who).collect();
        assert_eq!(who, vec![2, 1, 0]);
        // The Trumpet stops short of the Tuba, which was not touching.
        assert_eq!(at(&w), sqs(&[(2, 3), (3, 3), (4, 3), (5, 3)]));
        assert_eq!(moved(&events[2]).path, sqs(&[(1, 3), (2, 3)]));
    }

    #[test]
    fn bass_drum_rolls_in() {
        let mut w = world(7, &[("BASS DRUM", 0, (0, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        let aim = aims_own(&w, 0);
        assert_eq!(aim, vec![Aim::line(Dir::E, 1)]);
        let events = act_own(&mut w, 0, &aim[0]);
        assert_eq!(moved(&events[0]).who, 0);
        assert_eq!(moved(&events[0]).path, sqs(&[(0, 2), (1, 2), (2, 2)]));
        assert_eq!(moved(&events[1]).path, sqs(&[(3, 2), (4, 2), (5, 2)]));
        assert_eq!(at(&w), sqs(&[(2, 2), (5, 2)]));
        // It rolls on the floor: a hole on the way ends its line.
        let mut w = world(7, &[("BASS DRUM", 0, (0, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        w.holes.insert(sq(1, 2));
        assert_eq!(aims_own(&w, 0), vec![Aim::nobody()]);
    }

    #[test]
    fn mellophone_echo_hits_next_column_from_behind() {
        // Its column is clear to the LED wall; the echo comes back down column 3 and sends the first one there 2
        // towards the crowd. Column 1 is empty, so that echo is not offered.
        let mut w = world(
            5,
            &[
                ("MELLOPHONE", 0, (2, 3)),
                ("BASS TRUMPET", 1, (3, 1)),
                ("TUBA", 1, (3, 4)),
            ],
        );
        let aim = aims_own(&w, 0);
        let echo = Aim {
            corner: Some((3, Dir::E)),
            ..Aim::line(Dir::N, 1)
        };
        assert_eq!(aim, vec![echo]);
        let events = act_own(&mut w, 0, &echo);
        assert_eq!(events.len(), 1);
        assert_eq!(moved(&events[0]).path, sqs(&[(3, 1), (3, 2), (3, 3)]));
        // With someone in its column, the line hits them straight and there is no echo.
        let w = world(
            5,
            &[
                ("MELLOPHONE", 0, (2, 3)),
                ("BASS TRUMPET", 1, (3, 1)),
                ("TUBA", 1, (2, 0)),
            ],
        );
        assert_eq!(aims_own(&w, 0), vec![Aim::line(Dir::N, 2)]);
        // A wall square in its column stops the echo.
        let mut w = world(5, &[("MELLOPHONE", 0, (2, 3)), ("BASS TRUMPET", 1, (3, 1))]);
        w.walls.push(WallRun {
            sqs: vec![sq(2, 1)],
            until: 9.0,
        });
        assert_eq!(aims_own(&w, 0), vec![Aim::nobody()]);
    }

    #[test]
    fn flute_cobra_turns_one_corner() {
        let mut w = world(5, &[("FLUTE", 0, (0, 4)), ("BASS TRUMPET", 1, (2, 2))]);
        let aim = aims_own(&w, 0);
        let up_then_right = Aim {
            corner: Some((2, Dir::E)),
            ..Aim::line(Dir::N, 1)
        };
        let right_then_up = Aim {
            corner: Some((2, Dir::N)),
            ..Aim::line(Dir::E, 1)
        };
        assert_eq!(aim, vec![up_then_right, right_then_up]);
        // Pushed along the last leg.
        let events = act_own(&mut w, 0, &up_then_right);
        assert_eq!(moved(&events[0]).path, sqs(&[(2, 2), (3, 2), (4, 2)]));
        // A fighter on the first leg blocks that turn.
        let w = world(
            5,
            &[("FLUTE", 0, (0, 4)), ("BASS TRUMPET", 1, (2, 2)), ("TUBA", 1, (0, 3))],
        );
        let aim = aims_own(&w, 0);
        assert!(!aim.contains(&up_then_right));
        assert!(aim.contains(&right_then_up));
    }

    #[test]
    fn bass_guitar_diagonals_only() {
        let mut w = world(
            5,
            &[
                ("BASS GUITAR", 0, (2, 2)),
                ("TUBA", 1, (2, 1)),
                ("BASS TRUMPET", 1, (3, 3)),
            ],
        );
        let aim = aims_own(&w, 0);
        assert_eq!(aim, vec![Aim::line(Dir::SE, 2)]);
        act_own(&mut w, 0, &aim[0]);
        assert_eq!(w.fighters[2].sq, sq(4, 4));
        assert_eq!(w.fighters[1].sq, sq(2, 1));
    }

    #[test]
    fn pierce_moves_everyone_in_line_until_a_wall() {
        let mut w = world(
            7,
            &[
                ("TROMBONE", 0, (0, 2)),
                ("BASS TRUMPET", 1, (1, 2)),
                ("BASS TRUMPET", 1, (2, 2)),
                ("BASS TRUMPET", 1, (5, 2)),
            ],
        );
        w.walls.push(WallRun {
            sqs: vec![sq(4, 2)],
            until: 9.0,
        });
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        let who: Vec<usize> = events.iter().map(|e| moved(e).who).collect();
        assert_eq!(who, vec![2, 1]);
        assert_eq!(at(&w), sqs(&[(0, 2), (2, 2), (3, 2), (5, 2)]));
    }

    #[test]
    fn stomp_outward_friends_too() {
        let mut w = world(
            5,
            &[
                ("TUBA", 0, (2, 2)),
                ("BASS TRUMPET", 0, (2, 1)),
                ("BASS TRUMPET", 1, (3, 3)),
                ("TUBA", 1, (4, 2)),
            ],
        );
        let aim = aims_own(&w, 0);
        assert_eq!(aim, vec![Aim::at(sq(2, 2))]);
        let events = act_own(&mut w, 0, &aim[0]);
        assert_eq!(events.len(), 2);
        assert_eq!(at(&w), sqs(&[(2, 2), (2, 0), (4, 4), (4, 2)]));
        // The Sub-contrabass reaches 2: a fighter two away goes too.
        let mut w = world(
            7,
            &[
                ("SUB-CONTRABASS SAX", 0, (3, 3)),
                ("BASS TRUMPET", 1, (5, 3)),
                ("BASS TRUMPET", 1, (1, 1)),
            ],
        );
        {
            let a = aims_own(&w, 0)[0];
            act_own(&mut w, 0, &a)
        };
        assert_eq!(at(&w), sqs(&[(3, 3), (6, 3), (0, 0)]));
    }

    #[test]
    fn lob_moves_the_eight_round_it() {
        let mut w = world(
            7,
            &[
                ("EUPHONIUM", 0, (0, 0)),
                ("BASS TRUMPET", 1, (3, 3)),
                ("BASS TRUMPET", 1, (2, 2)),
                ("BASS TRUMPET", 1, (4, 3)),
                ("BASS TRUMPET", 1, (3, 4)),
                ("BASS TRUMPET", 1, (5, 5)),
            ],
        );
        let aim = aims_own(&w, 0);
        assert!(aim.contains(&Aim::at(sq(3, 3))));
        assert!(aim.iter().all(|a| a.sq.is_some()));
        act_own(&mut w, 0, &Aim::at(sq(3, 3)));
        assert_eq!(at(&w), sqs(&[(0, 0), (3, 3), (1, 1), (5, 3), (3, 5), (5, 5)]));
    }

    #[test]
    fn fan_three_lines() {
        let mut w = world(
            5,
            &[
                ("VIOLIN", 0, (2, 3)),
                ("BASS TRUMPET", 1, (1, 2)),
                ("BASS TRUMPET", 1, (2, 1)),
                ("BASS TRUMPET", 1, (3, 2)),
            ],
        );
        let aim = aims_own(&w, 0);
        assert_eq!(aim[0], Aim::line(Dir::N, 1));
        let events = act_own(&mut w, 0, &aim[0]);
        assert_eq!(events.len(), 3);
        assert_eq!(at(&w), sqs(&[(2, 3), (0, 1), (2, 0), (4, 1)]));
    }

    #[test]
    fn chain_last_one_flies() {
        let mut w = world(
            7,
            &[
                ("ELECTRIC", 0, (0, 2)),
                ("BASS TRUMPET", 1, (2, 2)),
                ("BASS TRUMPET", 1, (3, 2)),
                ("BASS TRUMPET", 1, (4, 2)),
            ],
        );
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(events.len(), 1);
        assert_eq!(moved(&events[0]).who, 3);
        assert_eq!(at(&w), sqs(&[(0, 2), (2, 2), (3, 2), (6, 2)]));
    }

    #[test]
    fn hook_pulls_toward_and_saves_a_teammate() {
        // A teammate teetering on the side edge is pulled 2 back in.
        let mut w = world(7, &[("ACCORDION", 0, (2, 2)), ("BASS TRUMPET", 0, (6, 2))]);
        assert!(w.teetering(1));
        let aim = aims_own(&w, 0);
        assert_eq!(aim, vec![Aim::line(Dir::E, 1)]);
        let events = act_own(&mut w, 0, &aim[0]);
        assert_eq!(moved(&events[0]).path, sqs(&[(6, 2), (5, 2), (4, 2)]));
        assert!(!w.teetering(1));
        // Pulled from close by, it stops short of the hooker.
        let mut w = world(7, &[("ACCORDION", 0, (1, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(at(&w), sqs(&[(1, 2), (2, 2)]));
    }

    #[test]
    fn hook_carries_on_past_the_hooker() {
        // Ruling 30: a light Violin pulled 3 (2, +1 light) from two squares away: one square to the hooker, its
        // square, then on to the far side's edge square.
        let mut w = world(7, &[("ACCORDION", 0, (1, 2)), ("VIOLIN", 1, (3, 2))]);
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(moved(&events[0]).path, sqs(&[(3, 2), (2, 2), (1, 2), (0, 2)]));
        assert_eq!(moved(&events[0]).end, MoveEnd::Stopped);
        assert_eq!(at(&w), sqs(&[(1, 2), (0, 2)]));
        // One square more and it goes over the side edge into the crowd, from the far edge square.
        let mut w = world(7, &[("ACCORDION", 0, (1, 2)), ("VIOLIN", 1, (3, 2))]);
        w.fighters[0].power.sends = 3;
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(
            moved(&events[0]).end,
            MoveEnd::Out {
                over: sq(0, 2),
                hole: false
            }
        );
        assert!(w.fighters[1].out);
        // Its last square would be the hooker's own: it stops just short of the hooker.
        let mut w = world(7, &[("ACCORDION", 0, (1, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(at(&w), sqs(&[(1, 2), (2, 2)]));
        // Stopped by a fighter past the hooker while on the hooker's square: it ends just short of the hooker too.
        let mut w = world(
            7,
            &[
                ("ACCORDION", 0, (2, 2)),
                ("BASS TRUMPET", 1, (4, 2)),
                ("TUBA", 1, (1, 2)),
            ],
        );
        w.fighters[0].power.sends = 4;
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(moved(&events[0]).path, sqs(&[(4, 2), (3, 2)]));
        assert_eq!(at(&w), sqs(&[(2, 2), (3, 2), (1, 2)]));
        // Towards the LED wall: past a hooker on the back row's next square, the wall stops it on the back row.
        let mut w = world(7, &[("ACCORDION", 0, (2, 1)), ("BASS TRUMPET", 1, (2, 3))]);
        w.fighters[0].power.sends = 5;
        let events = act_own(&mut w, 0, &Aim::line(Dir::S, 1));
        assert_eq!(moved(&events[0]).end, MoveEnd::Wall);
        assert_eq!(at(&w), sqs(&[(2, 1), (2, 0)]));
        // With the hooker on the back row itself, the LED wall stops it there: it ends just short of the hooker.
        let mut w = world(7, &[("ACCORDION", 0, (2, 0)), ("BASS TRUMPET", 1, (2, 2))]);
        w.fighters[0].power.sends = 5;
        act_own(&mut w, 0, &Aim::line(Dir::S, 1));
        assert_eq!(at(&w), sqs(&[(2, 0), (2, 1)]));
    }

    #[test]
    fn throw_over_its_head() {
        // Over its head onto the square past it, then 1 square on (sent 2).
        let mut w = world(7, &[("CELLO", 0, (3, 3)), ("BASS TRUMPET", 1, (4, 3))]);
        let aim = aims_own(&w, 0);
        assert_eq!(aim, vec![Aim::line(Dir::E, 1)]);
        let events = act_own(&mut w, 0, &aim[0]);
        assert_eq!(
            events[0].what,
            What::Thrown(Moved {
                who: 1,
                path: sqs(&[(4, 3), (2, 3), (1, 3)]),
                end: MoveEnd::Stopped
            })
        );
        // On the side edge: thrown into the crowd.
        let mut w = world(7, &[("CELLO", 0, (0, 3)), ("BASS TRUMPET", 1, (1, 3))]);
        let events = {
            let a = aims_own(&w, 0)[0];
            act_own(&mut w, 0, &a)
        };
        assert_eq!(
            moved(&events[0]).end,
            MoveEnd::Out {
                over: sq(0, 3),
                hole: false
            }
        );
        assert!(w.fighters[1].out);
        // Into a hole behind it: out.
        let mut w = world(7, &[("CELLO", 0, (3, 3)), ("BASS TRUMPET", 1, (3, 2))]);
        w.holes.insert(sq(3, 4));
        let events = {
            let a = aims_own(&w, 0)[0];
            act_own(&mut w, 0, &a)
        };
        assert_eq!(
            moved(&events[0]).end,
            MoveEnd::Out {
                over: sq(3, 3),
                hole: true
            }
        );
        // Not offered with a fighter or the LED wall behind it.
        let w = world(
            7,
            &[("CELLO", 0, (3, 3)), ("BASS TRUMPET", 1, (4, 3)), ("TUBA", 1, (2, 3))],
        );
        assert_eq!(aims_own(&w, 0), vec![Aim::nobody()]);
        let w = world(7, &[("CELLO", 0, (3, 0)), ("BASS TRUMPET", 1, (3, 1))]);
        assert_eq!(aims_own(&w, 0), vec![Aim::nobody()]);
        // A braced neighbour is held.
        let mut w = world(7, &[("CELLO", 0, (3, 3)), ("BASS TRUMPET", 1, (4, 3))]);
        w.fighters[1].guard = Guard::Brace;
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(moved(&events[0]).end, MoveEnd::Held);
        assert_eq!(w.fighters[1].sq, sq(4, 3));
    }

    #[test]
    fn trumpet_bounced_out_stops_tapping() {
        // Teetering on the side, it shoves a Bounce-guarded fighter, is bounced off on tap 0, and taps no more.
        let mut w = world(7, &[("TRUMPET", 0, (0, 2)), ("BASS TRUMPET", 1, (1, 2))]);
        w.fighters[1].guard = Guard::Bounce;
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(events.len(), 2);
        assert!(events.iter().all(|e| e.tap == 0));
        assert_eq!(moved(&events[0]).end, MoveEnd::Bounced);
        assert_eq!(
            moved(&events[1]).end,
            MoveEnd::Out {
                over: sq(0, 2),
                hole: false
            }
        );
        assert!(w.fighters[0].out);
        assert_eq!(w.fighters[1].sq, sq(1, 2));
    }

    #[test]
    fn contrabass_bounced_out_does_not_step_on() {
        // With 1 extra the bounce-back is 2 squares: off the side, past its old square, which is then free.
        let mut w = world(7, &[("CONTRABASS", 0, (1, 3)), ("BASS TRUMPET", 1, (2, 3))]);
        w.fighters[1].guard = Guard::Bounce;
        let p = w.fighters[0].power;
        let events = act(&mut w, 0, &p, &Aim::line(Dir::E, 1), 1);
        assert_eq!(events.len(), 2);
        assert_eq!(
            moved(&events[1]).end,
            MoveEnd::Out {
                over: sq(0, 3),
                hole: false
            }
        );
        assert!(w.fighters[0].out);
        assert_eq!(at(&w), sqs(&[(0, 3), (2, 3)]));
    }

    #[test]
    fn endpin_bounced_out_is_not_braced() {
        let mut w = world(7, &[("BASS CLARINET", 0, (0, 2)), ("BASS TRUMPET", 1, (1, 2))]);
        w.fighters[1].guard = Guard::Bounce;
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert!(w.fighters[0].out);
        assert_eq!(w.fighters[0].guard, Guard::None);
        assert!(events.iter().all(|e| matches!(e.what, What::Moved(_))));
        assert_eq!(events.len(), 2);
    }

    /// An aim at a fighter on its square (Swap, the Marimba's far crack).
    fn on(c: i8, r: i8, t: usize) -> Aim {
        Aim {
            sq: Some(sq(c, r)),
            target: Some(t),
            ..Aim::nobody()
        }
    }

    /// A Spin's aim round `(c, r)`.
    fn spin(c: i8, r: i8, cw: bool) -> Aim {
        Aim {
            sq: Some(sq(c, r)),
            cw,
            ..Aim::nobody()
        }
    }

    /// A Wall's aim: a run from `(c, r)` along `dir`.
    fn run(c: i8, r: i8, dir: Dir) -> Aim {
        Aim {
            sq: Some(sq(c, r)),
            dir: Some(dir),
            ..Aim::nobody()
        }
    }

    #[test]
    fn swap_trades_and_bumps_one_on() {
        // The Clarinet reaches 3 (Chebyshev, either side): the Tuba 4 away is not offered.
        let mut w = world(
            7,
            &[
                ("CLARINET", 0, (1, 3)),
                ("BASS TRUMPET", 1, (3, 3)),
                ("TUBA", 1, (5, 3)),
            ],
        );
        assert_eq!(aims_own(&w, 0), vec![on(3, 3, 1)]);
        let events = act_own(&mut w, 0, &on(3, 3, 1));
        assert_eq!(events[0].what, What::Swapped { a: 0, b: 1 });
        // Bumped 1 on, away from the swapper.
        assert_eq!(
            events[1].what,
            What::Moved(Moved {
                who: 1,
                path: sqs(&[(1, 3), (0, 3)]),
                end: MoveEnd::Stopped
            })
        );
        assert_eq!(events.len(), 2);
        assert_eq!(at(&w), sqs(&[(3, 3), (0, 3), (5, 3)]));
        // A teammate counts too, diagonally; a light one is bumped 2 (the swap itself ignored size): off the side.
        let mut w = world(5, &[("CLARINET", 0, (1, 2)), ("TRUMPET", 0, (2, 1))]);
        assert_eq!(aims_own(&w, 0), vec![on(2, 1, 1)]);
        let events = act_own(&mut w, 0, &on(2, 1, 1));
        assert_eq!(w.fighters[0].sq, sq(2, 1));
        assert_eq!(moved(&events[1]).path, sqs(&[(1, 2), (0, 3)]));
        assert_eq!(
            moved(&events[1]).end,
            MoveEnd::Out {
                over: sq(0, 3),
                hole: false
            }
        );
        // A braced fighter is not swapped.
        let mut w = world(5, &[("CLARINET", 0, (1, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        w.fighters[1].guard = Guard::Brace;
        assert_eq!(act_own(&mut w, 0, &on(3, 2, 1)), vec![Event::new(0, What::Nobody)]);
        assert_eq!(at(&w), sqs(&[(1, 2), (3, 2)]));
        // A Bounce guard answers the bump, not the swap: the bump comes back at the Clarinet.
        let mut w = world(5, &[("CLARINET", 0, (1, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        w.fighters[1].guard = Guard::Bounce;
        let events = act_own(&mut w, 0, &on(3, 2, 1));
        assert_eq!(events[0].what, What::Swapped { a: 0, b: 1 });
        assert_eq!(moved(&events[1]).end, MoveEnd::Bounced);
        assert_eq!(moved(&events[2]).path, sqs(&[(3, 2), (4, 2)]));
        assert_eq!(at(&w), sqs(&[(4, 2), (1, 2)]));
    }

    #[test]
    fn spin_turns_a_notch_and_off_the_edge_is_out() {
        // Round (0, 3) on the left edge: N goes to NE, E to SE, S past the side into the crowd.
        let base = || {
            world(
                5,
                &[
                    ("SOPRILLO SAX", 0, (0, 3)),
                    ("BASS TRUMPET", 1, (0, 2)),
                    ("TUBA", 1, (1, 3)),
                    ("VIOLIN", 1, (0, 4)),
                ],
            )
        };
        let mut w = base();
        assert_eq!(aims_own(&w, 0), vec![spin(0, 3, true), spin(0, 3, false)]);
        let events = act_own(&mut w, 0, &spin(0, 3, true));
        let ends: Vec<(usize, Vec<Sq>, MoveEnd)> = events
            .iter()
            .map(|e| {
                let m = moved(e);
                (m.who, m.path.clone(), m.end)
            })
            .collect();
        assert_eq!(
            ends,
            vec![
                (1, sqs(&[(0, 2), (1, 2)]), MoveEnd::Stopped),
                (2, sqs(&[(1, 3), (1, 4)]), MoveEnd::Stopped),
                (
                    3,
                    sqs(&[(0, 4)]),
                    MoveEnd::Out {
                        over: sq(0, 4),
                        hole: false
                    }
                ),
                // Then the shove 1 outward (ruling 31): NE from the spinner, and SE off the front edge.
                (1, sqs(&[(1, 2), (2, 1)]), MoveEnd::Stopped),
                (
                    2,
                    sqs(&[(1, 4)]),
                    MoveEnd::Out {
                        over: sq(1, 4),
                        hole: false
                    }
                ),
            ]
        );
        assert!(w.fighters[2].out && w.fighters[3].out);
        assert_eq!(at(&w)[..2], sqs(&[(0, 3), (2, 1)]));
        // Anticlockwise, with a hole at SE: N goes off the side, E to NE (then 1 on NE), S into the hole.
        let mut w = base();
        w.holes.insert(sq(1, 4));
        act_own(&mut w, 0, &spin(0, 3, false));
        assert!(w.fighters[1].out && w.fighters[3].out);
        assert_eq!(w.fighters[2].sq, sq(2, 1));
        // A wall square stops a fighter turning onto it; the shove still moves it 1 outward.
        let mut w = base();
        w.walls.push(WallRun {
            sqs: vec![sq(1, 2)],
            until: 9.0,
        });
        let events = act_own(&mut w, 0, &spin(0, 3, true));
        assert_eq!(moved(&events[0]).path, sqs(&[(0, 2)]));
        assert_eq!(w.fighters[1].sq, sq(0, 1));
        // By the LED wall: W cannot turn past the back edge and stays; SW turns into it and stays too, and so does S
        // behind it; a braced fighter stays (and is not shoved).
        let mut w = world(
            5,
            &[
                ("TURNTABLES", 0, (2, 0)),
                ("BASS TRUMPET", 1, (1, 0)),
                ("BASS TRUMPET", 1, (1, 1)),
                ("BASS TRUMPET", 1, (2, 1)),
                ("TUBA", 1, (3, 1)),
            ],
        );
        w.fighters[4].guard = Guard::Brace;
        let events = act_own(&mut w, 0, &spin(2, 0, true));
        let ends: Vec<MoveEnd> = events[..4].iter().map(|e| moved(e).end).collect();
        assert_eq!(
            ends,
            vec![MoveEnd::Held, MoveEnd::Stopped, MoveEnd::Stopped, MoveEnd::Wall]
        );
        assert_eq!(events.len(), 7);
        assert_eq!(at(&w), sqs(&[(2, 0), (0, 0), (0, 2), (2, 2), (3, 1)]));
    }

    #[test]
    fn spin_also_shoves_one_outward() {
        // Ruling 31: after the notch, everyone the spin turned that is still in and not braced slides 1 outward from
        // the spinner (size applying, farthest first in one slide).
        let mut w = world(
            7,
            &[
                ("TURNTABLES", 0, (3, 3)),
                ("BASS TRUMPET", 1, (3, 2)),
                ("VIOLIN", 1, (4, 3)),
                ("TUBA", 1, (2, 3)),
                ("BASS TRUMPET", 1, (2, 4)),
            ],
        );
        w.fighters[4].guard = Guard::Brace;
        let events = act_own(&mut w, 0, &spin(3, 3, true));
        // N turns to NE then goes 1 NE; E (light) to SE then 2 SE; W (heavy, 1) to NW then 1 NW; the braced SW stays.
        assert_eq!(at(&w), sqs(&[(3, 3), (5, 1), (6, 6), (1, 1), (2, 4)]));
        let shoves: Vec<(usize, Vec<Sq>)> = events[4..]
            .iter()
            .map(|e| (moved(e).who, moved(e).path.clone()))
            .collect();
        assert_eq!(
            shoves,
            vec![
                (1, sqs(&[(4, 2), (5, 1)])),
                (2, sqs(&[(4, 4), (5, 5), (6, 6)])),
                (3, sqs(&[(2, 2), (1, 1)])),
            ]
        );
        // Turned onto the front edge square, the shove puts it out; one already out is not shoved again.
        let mut w = world(
            5,
            &[
                ("TURNTABLES", 0, (2, 3)),
                ("BASS TRUMPET", 1, (1, 3)),
                ("BASS TRUMPET", 1, (3, 4)),
            ],
        );
        act_own(&mut w, 0, &spin(2, 3, false));
        // W turns anticlockwise to SW (1, 4) then out over the front; SE turns to E (3, 3) then 1 E to (4, 3).
        assert!(w.fighters[1].out);
        assert_eq!(w.fighters[1].sq, sq(1, 4));
        assert_eq!(w.fighters[2].sq, sq(4, 3));
        // A decoy answers the shove: it slips aside instead.
        let mut w = world(7, &[("TURNTABLES", 0, (3, 3)), ("BASS TRUMPET", 1, (3, 2))]);
        w.fighters[1].guard = Guard::Decoy;
        let events = act_own(&mut w, 0, &spin(3, 3, true));
        assert_eq!(moved(&events[1]).end, MoveEnd::Decoyed);
        assert_eq!(w.fighters[1].guard, Guard::None);
    }

    #[test]
    fn crack_marks_for_next_turn() {
        let mut w = world(5, &[("SOUSAPHONE", 0, (0, 2)), ("BASS TRUMPET", 1, (2, 2))]);
        w.turn = 4;
        assert_eq!(aims_own(&w, 0), vec![Aim::line(Dir::E, 1)]);
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(events, vec![Event::new(0, What::Cracked(sqs(&[(2, 2)])))]);
        assert_eq!(
            w.cracks,
            vec![Crack {
                sq: sq(2, 2),
                falls_turn: 5
            }]
        );
        assert_eq!(at(&w), sqs(&[(0, 2), (2, 2)]));
        // Out of its reach of 3: nothing to drill.
        let w = world(5, &[("SOUSAPHONE", 0, (0, 2)), ("BASS TRUMPET", 1, (4, 2))]);
        assert_eq!(aims_own(&w, 0), vec![Aim::nobody()]);
    }

    #[test]
    fn timpani_two_squares() {
        let mut w = world(5, &[("TIMPANI", 0, (0, 2)), ("BASS TRUMPET", 1, (2, 2))]);
        w.turn = 7;
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(events, vec![Event::new(0, What::Cracked(sqs(&[(2, 2), (3, 2)])))]);
        assert!(w.cracks.iter().all(|c| c.falls_turn == 8));
        // At the stage's end, or with a wall square next, only the one.
        let mut w = world(5, &[("TIMPANI", 0, (1, 2)), ("BASS TRUMPET", 1, (4, 2))]);
        act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(w.cracks.len(), 1);
        let mut w = world(5, &[("TIMPANI", 0, (0, 2)), ("BASS TRUMPET", 1, (2, 2))]);
        w.walls.push(WallRun {
            sqs: vec![sq(3, 2)],
            until: 9.0,
        });
        act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(w.cracks.len(), 1);
    }

    #[test]
    fn marimba_far_square() {
        // Any fighter's square within 4 (Chebyshev), in no line; one 5 away is not offered.
        let mut w = world(
            7,
            &[("MARIMBA", 0, (0, 0)), ("BASS TRUMPET", 1, (3, 4)), ("TUBA", 1, (5, 5))],
        );
        w.turn = 2;
        assert_eq!(aims_own(&w, 0), vec![on(3, 4, 1)]);
        let events = act_own(&mut w, 0, &on(3, 4, 1));
        assert_eq!(events, vec![Event::new(0, What::Cracked(sqs(&[(3, 4)])))]);
        assert_eq!(
            w.cracks,
            vec![Crack {
                sq: sq(3, 4),
                falls_turn: 3
            }]
        );
    }

    #[test]
    fn wall_goes_up_and_shoves_neighbours() {
        let mut w = world(
            7,
            &[
                ("BASS SAX", 0, (3, 3)),
                ("BASS TRUMPET", 1, (5, 3)),
                ("TUBA", 1, (4, 4)),
                ("VIOLIN", 1, (5, 1)),
                ("BASS TRUMPET", 1, (6, 6)),
            ],
        );
        w.wall_until = 12.5;
        // Runs of 2 free squares, across or down, all within its reach of 2.
        let aims = aims_own(&w, 0);
        assert!(aims.contains(&run(4, 2, Dir::S)));
        assert!(!aims.contains(&run(5, 2, Dir::S)));
        assert!(!aims.contains(&run(5, 5, Dir::E)));
        for a in &aims {
            let first = a.sq.unwrap();
            let dir = a.dir.unwrap();
            assert!(dir == Dir::E || dir == Dir::S);
            for s in [first, first + dir] {
                assert!(w.free(s), "{s:?}");
                assert!((s.c - 3).abs().max((s.r - 3).abs()) <= 2, "{s:?}");
            }
        }
        let events = act_own(&mut w, 0, &run(4, 2, Dir::S));
        assert_eq!(events[0].what, What::WallUp(sqs(&[(4, 2), (4, 3)])));
        assert_eq!(
            w.walls,
            vec![WallRun {
                sqs: sqs(&[(4, 2), (4, 3)]),
                until: 12.5
            }]
        );
        // Each neighbour goes 1 (by size) away from its nearest wall square; the builder and the far one stay.
        assert_eq!(events.len(), 4);
        assert_eq!(w.fighters[0].sq, sq(3, 3));
        assert_eq!(w.fighters[1].sq, sq(6, 3));
        assert_eq!(w.fighters[2].sq, sq(4, 5));
        let violin = events[1..].iter().map(moved).find(|m| m.who == 3).unwrap();
        assert_eq!(
            violin.end,
            MoveEnd::Out {
                over: sq(6, 0),
                hole: false
            }
        );
        assert!(w.fighters[3].out);
        assert_eq!(w.fighters[4].sq, sq(6, 6));
        // The wall ends a line.
        assert_eq!(line(&w, sq(2, 3), Dir::E, 4), sqs(&[(3, 3)]));
    }

    #[test]
    fn slick_wets_then_pushes_further() {
        let mut w = world(7, &[("UKULELE", 0, (0, 3)), ("BASS TRUMPET", 1, (2, 3))]);
        let aims = aims_own(&w, 0);
        assert_eq!(aims.len(), 3);
        assert!(aims.contains(&Aim::line(Dir::E, 1)));
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(events[0].what, What::Wet(sqs(&[(1, 3), (2, 3), (3, 3), (4, 3)])));
        // Sent 1, plus 1 for each new wet square it slides onto.
        assert_eq!(moved(&events[1]).path, sqs(&[(2, 3), (3, 3), (4, 3), (5, 3)]));
        assert_eq!(events.len(), 2);
        assert_eq!(w.wet.len(), 4);
        // With nobody in the line it still wets it.
        let mut w = world(7, &[("UKULELE", 0, (0, 3))]);
        let down = Aim {
            dir: Some(Dir::S),
            ..Aim::nobody()
        };
        let events = act_own(&mut w, 0, &down);
        assert_eq!(events, vec![Event::new(0, What::Wet(sqs(&[(0, 4), (0, 5), (0, 6)])))]);
    }

    #[test]
    fn wall_never_on_a_cracked_square() {
        // A cracked square is about to give way: no wall run of the Bass Sax, Harp or Piano may use it.
        for name in ["BASS SAX", "HARP", "PIANO"] {
            let mut w = world(7, &[(name, 0, (3, 3))]);
            let cracked = [sq(3, 2), sq(4, 3), sq(2, 4)];
            w.cracks.extend(cracked.iter().map(|&s| Crack { sq: s, falls_turn: 1 }));
            let len = w.fighters[0].power.wall_len;
            let aims = aims_own(&w, 0);
            assert!(!aims.is_empty() && aims[0] != Aim::nobody(), "{name}");
            for a in &aims {
                let (first, dir) = (a.sq.unwrap(), a.dir.unwrap());
                let mut s = first;
                for _ in 0..len {
                    assert!(!cracked.contains(&s), "{name} {a:?}");
                    s = s + dir;
                }
            }
        }
    }

    #[test]
    fn slick_not_offered_on_a_wet_empty_line() {
        // Its line down is wet already and empty: nothing to do there. Its line right is wet too, but someone stands in it.
        let mut w = world(7, &[("UKULELE", 0, (0, 0)), ("BASS TRUMPET", 1, (2, 0))]);
        for r in 1..5 {
            w.wet.insert(sq(0, r));
        }
        for c in 1..5 {
            w.wet.insert(sq(c, 0));
        }
        let aims = aims_own(&w, 0);
        assert!(aims.iter().all(|a| a.dir != Some(Dir::S)), "{aims:?}");
        assert!(aims.contains(&Aim::line(Dir::E, 1)));
        // Acting along the wet line with someone in it: no Wet event, only the push.
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert!(events.iter().all(|e| !matches!(e.what, What::Wet(_))), "{events:?}");
        // Part wet: the event lists only the newly wet squares.
        let mut w = world(7, &[("UKULELE", 0, (0, 0))]);
        w.wet.insert(sq(0, 1));
        let down = Aim {
            dir: Some(Dir::S),
            ..Aim::nobody()
        };
        let events = act_own(&mut w, 0, &down);
        assert_eq!(events, vec![Event::new(0, What::Wet(sqs(&[(0, 2), (0, 3), (0, 4)])))]);
        // All wet and nobody there: a push at nobody.
        assert_eq!(act_own(&mut w, 0, &down), vec![Event::new(0, What::Nobody)]);
    }

    #[test]
    fn sticky_is_recorded() {
        let mut w = world(5, &[("CORNET", 0, (0, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        assert_eq!(aims_own(&w, 0), vec![Aim::line(Dir::E, 1)]);
        let events = act_own(&mut w, 0, &Aim::line(Dir::E, 1));
        assert_eq!(events, vec![Event::new(0, What::Stuck { on: 1, dir: Dir::E })]);
        assert_eq!(
            w.stickies,
            vec![StickyOn {
                on: 1,
                by: 0,
                dir: Dir::E,
                sends: 2
            }]
        );
        assert_eq!(at(&w), sqs(&[(0, 2), (3, 2)]));
        // LOW's extra square goes on the sticky.
        let p = w.fighters[0].power;
        act(&mut w, 0, &p, &Aim::line(Dir::E, 1), 1);
        assert_eq!(w.stickies[1].sends, 3);
    }

    #[test]
    fn push_at_nobody() {
        // Nobody in reach: the push at nobody alone, and acting it changes nothing.
        for name in ["CLARINET", "SOPRILLO SAX", "SOUSAPHONE", "TIMPANI", "MARIMBA", "CORNET"] {
            let mut w = world(7, &[(name, 0, (0, 0)), ("BASS TRUMPET", 1, (6, 6))]);
            assert_eq!(aims_own(&w, 0), vec![Aim::nobody()], "{name}");
            assert_eq!(act_own(&mut w, 0, &Aim::nobody()), vec![Event::new(0, What::Nobody)]);
            assert!(w.cracks.is_empty() && w.stickies.is_empty());
            assert_eq!(at(&w), sqs(&[(0, 0), (6, 6)]));
        }
        // A wall with no free run of its length in reach, and a slick with no line to wet.
        let mut w = world(5, &[("BASS SAX", 0, (2, 2))]);
        for r in 0..5 {
            for c in 0..5 {
                if (c, r) != (2, 2) {
                    w.holes.insert(sq(c, r));
                }
            }
        }
        assert_eq!(aims_own(&w, 0), vec![Aim::nobody()]);
        let mut w = world(5, &[("UKULELE", 0, (0, 0))]);
        w.walls.push(WallRun {
            sqs: sqs(&[(1, 0), (0, 1)]),
            until: 9.0,
        });
        assert_eq!(aims_own(&w, 0), vec![Aim::nobody()]);
        // An aim missing the field its shape needs is a push at nobody too.
        let only_dir = Aim {
            dir: Some(Dir::E),
            ..Aim::nobody()
        };
        let only_sq = Aim {
            sq: Some(sq(1, 2)),
            ..Aim::nobody()
        };
        for (name, aim) in [
            ("CLARINET", only_dir),
            ("SOPRILLO SAX", only_dir),
            ("MARIMBA", only_dir),
            ("BASS SAX", only_sq),
            ("UKULELE", only_sq),
            ("CORNET", only_sq),
            ("SOUSAPHONE", only_sq),
        ] {
            let mut w = world(5, &[(name, 0, (0, 2)), ("BASS TRUMPET", 1, (1, 2))]);
            assert_eq!(act_own(&mut w, 0, &aim), vec![Event::new(0, What::Nobody)], "{name}");
            assert!(w.walls.is_empty() && w.wet.is_empty() && w.cracks.is_empty() && w.stickies.is_empty());
            assert_eq!(at(&w), sqs(&[(0, 2), (1, 2)]));
        }
    }
}
