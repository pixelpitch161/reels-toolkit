//! Pushes: what a fighter's own power reaches, and what it does when it acts (design 5.5 and 5.6, Appendix A).
//!
//! A line is the squares `1..=reach` from a place along a direction, ended by a wall square or the stage's end (holes
//! do not end it). Every push goes through [`slide`], so guards, holes, wet squares and stopping short all apply.

use crate::kit::{Power, RowRule, Shape};
use crate::stage::{Dir, Past, Sq};
use crate::world::{Guard, MoveEnd, Moved, Push, World, slide};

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
    fn line(dir: Dir, target: usize) -> Aim {
        Aim {
            dir: Some(dir),
            target: Some(target),
            ..Aim::nobody()
        }
    }

    /// Centred on a square.
    fn at(sq: Sq) -> Aim {
        Aim {
            sq: Some(sq),
            ..Aim::nobody()
        }
    }

    /// Whether it is the push at nobody.
    fn is_nobody(&self) -> bool {
        self.dir.is_none() && self.sq.is_none()
    }
}

/// What happened when a power or special acted.
#[derive(Clone, Debug, PartialEq, Eq)]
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
#[derive(Clone, Debug, PartialEq, Eq)]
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
fn line(world: &World, from: Sq, dir: Dir, reach: u8) -> Vec<Sq> {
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
fn first_in(world: &World, from: Sq, dir: Dir, reach: u8) -> Option<usize> {
    line(world, from, dir, reach).into_iter().find_map(|s| world.at(s))
}

/// A plain push of `base` squares (before size) of `who` by `by`.
fn push(world: &World, who: usize, by: usize, dir: Dir, base: u8) -> Push {
    Push {
        who,
        by,
        dir,
        squares: world.fighters[who].size.sent(base),
        through_walls: false,
        unstoppable: false,
    }
}

/// Slides the pushes and makes an event of each move, or one push at nobody when there are none.
fn slide_events(world: &mut World, pushes: &[Push], tap: u8) -> Vec<Event> {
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
fn fan(dir: Dir) -> [Dir; 3] {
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
fn round(world: &World, f: usize, centre: Sq, reach: u8) -> Vec<usize> {
    let reach = reach as i8;
    (0..world.fighters.len())
        .filter(|&i| {
            let s = world.fighters[i].sq;
            let dist = (s.c - centre.c).abs().max((s.r - centre.r).abs());
            i != f && !world.fighters[i].out && dist >= 1 && dist <= reach
        })
        .collect()
}

/// A Chain's row: the first fighter in the line and the touching fighters behind it along the line, in order.
fn chain_row(world: &World, me: Sq, dir: Dir, reach: u8) -> Vec<usize> {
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

/// Every aim fighter `f`'s power `p` offers from where it stands: only aims that reach someone, or the push at
/// nobody alone when none does. Swap, Spin, Crack, Wall, Slick and Sticky offer only the push at nobody until their
/// own rules land.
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
        Shape::Swap | Shape::Spin | Shape::Crack | Shape::Wall | Shape::Slick | Shape::Sticky => Vec::new(),
    };
    if out.is_empty() {
        out.push(Aim::nobody());
    }
    out
}

/// Fighter `f` acts its power `p` at `aim`, adding `extra` squares to every push it makes (LOW and Giant), and
/// returns what happened in order, every event at slot 0. Whoever the aim reaches is found again as the world stands
/// now; an aim that reaches nobody now, or [`Aim::nobody`], gives a push at nobody. The Bass Clarinet is braced after
/// it shoves, until its side moves again. A mover put out by a bounce-back acts no further. The outs and push counts
/// are the match's to keep.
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
                    .map(|t| push(world, t, f, dir.back(), p.sends + extra))
                    .into_iter()
                    .collect();
                slide_events(world, &pushes, 0)
            }
            Shape::Throw => act_throw(world, f, p, aim, extra),
            Shape::Swap | Shape::Spin | Shape::Crack | Shape::Wall | Shape::Slick | Shape::Sticky => {
                vec![Event::new(0, What::Nobody)]
            }
        }
    };
    if p.rule == RowRule::Endpin && !world.fighters[f].out {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::kit;
    use crate::stage::Stage;
    use crate::world::{FighterState, WallRun};

    /// An `n` by `n` stage with these fighters: roster key, side and square.
    fn world(n: u8, list: &[(&str, u8, (i8, i8))]) -> World {
        let fighters = list
            .iter()
            .map(|&(name, side, (c, r))| FighterState::new(side, kit(name).unwrap(), Sq::new(c, r)))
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
}
