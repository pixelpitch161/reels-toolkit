//! The state of a match between turns, and the slide: how pushed fighters move (design 5.5).

use crate::kit::{Kit, Power, Size, tuned};
use crate::stage::{Dir, Past, Sq, Stage};
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::BTreeSet;

/// A guard a special left on a fighter (design 5.8): it lasts until the fighter's side moves again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guard {
    /// No guard.
    None,
    /// Braced: nothing moves it.
    Brace,
    /// The Ophicleide's SHED SKIN: a decoy takes the next push and the fighter slips 1 square aside.
    Decoy,
    /// The Bass Sax's FLIPPERS: the next push goes back at the pusher.
    Bounce,
}

/// One fighter in the match.
#[derive(Clone, Debug)]
pub struct FighterState {
    /// Its side: 0 the left, 1 the right, or its own number in a Free For All.
    pub side: u8,
    /// Its kit.
    pub kit: &'static Kit,
    /// The power it fights with (the kit's, tuned).
    pub power: Power,
    /// Where it stands; once out, the square it went over from.
    pub sq: Sq,
    /// Whether it has dived off the stage.
    pub out: bool,
    /// Its size now (a special can change it).
    pub size: Size,
    /// Its guard, if any.
    pub guard: Guard,
    /// Frozen: on its next turn it can push but not walk.
    pub rooted: bool,
    /// Weakened by a special until its next turn ends.
    pub weakened: bool,
    /// Whether it was its side's last mover.
    pub moved_last: bool,
    /// How many fighters it has put out.
    pub outs: u8,
    /// How many pushes it has made.
    pub pushes: u16,
    /// How many turns it has been its side's mover.
    pub moves: u16,
    /// Whether it walked on its last turn as its side's mover (Ruling 29: the Bass Clarinet's endpin plants only on a
    /// turn it stood still). Set by the match, and by the brain on its copies, before the mover acts.
    pub walked: bool,
}

impl FighterState {
    /// A fighter of `side` with this kit standing on `sq`: its tuned power and the kit's size, no guard, nothing
    /// marked, counters at 0.
    pub fn new(side: u8, kit: &'static Kit, sq: Sq) -> FighterState {
        FighterState {
            side,
            kit,
            power: tuned(kit),
            sq,
            out: false,
            size: kit.size,
            guard: Guard::None,
            rooted: false,
            weakened: false,
            moved_last: false,
            outs: 0,
            pushes: 0,
            moves: 0,
            walked: false,
        }
    }
}

#[cfg(test)]
impl FighterState {
    /// The same fighter with the Powers table's numbers in place of the tuned ones: the rule tests are written
    /// against the table, whatever `data/tuning.json` says.
    pub(crate) fn at_table(side: u8, kit: &'static Kit, sq: Sq) -> FighterState {
        FighterState {
            power: kit.power,
            ..FighterState::new(side, kit, sq)
        }
    }
}

/// A wall raised on the stage: a run of squares that stops fighters until it comes down.
#[derive(Clone, Debug, PartialEq)]
pub struct WallRun {
    /// Its squares.
    pub sqs: Vec<Sq>,
    /// When it comes down, in seconds.
    pub until: f64,
}

/// A cracked square: it holds until it gives way and becomes a hole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crack {
    /// The square.
    pub sq: Sq,
    /// The turn on whose one it gives way.
    pub falls_turn: u32,
}

/// A sticky stuck on a fighter: it sends that fighter on later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StickyOn {
    /// The fighter it sticks to.
    pub on: usize,
    /// The fighter who stuck it.
    pub by: usize,
    /// The way it will send it.
    pub dir: Dir,
    /// How many squares it will send it.
    pub sends: u8,
}

/// Everything on the stage between turns.
#[derive(Clone, Debug)]
pub struct World {
    /// The stage.
    pub stage: Stage,
    /// The fighters, side by side in line-up order.
    pub fighters: Vec<FighterState>,
    /// Squares that have fallen in: onto one is out.
    pub holes: BTreeSet<Sq>,
    /// Walls standing.
    pub walls: Vec<WallRun>,
    /// Cracked squares not yet fallen in.
    pub cracks: Vec<Crack>,
    /// Wet squares: each one slid onto adds a square to the push.
    pub wet: BTreeSet<Sq>,
    /// Stickies waiting to fire.
    pub stickies: Vec<StickyOn>,
    /// The turn being played (set by the match at each turn's start).
    pub turn: u32,
    /// When a wall raised now comes down, in seconds (set by the match at each turn's start).
    pub wall_until: f64,
}

impl World {
    /// The stage with these fighters on it: an empty floor, turn 0 and `wall_until` 0.
    pub fn new(stage: Stage, fighters: Vec<FighterState>) -> World {
        World {
            stage,
            fighters,
            holes: BTreeSet::new(),
            walls: Vec::new(),
            cracks: Vec::new(),
            wet: BTreeSet::new(),
            stickies: Vec::new(),
            turn: 0,
            wall_until: 0.0,
        }
    }

    /// The fighter still in who stands on the square, if any.
    pub fn at(&self, s: Sq) -> Option<usize> {
        self.fighters.iter().position(|f| !f.out && f.sq == s)
    }

    /// Whether a wall stands on the square.
    pub fn wall_at(&self, s: Sq) -> bool {
        self.walls.iter().any(|w| w.sqs.contains(&s))
    }

    /// Whether a fighter can go to the square: on the stage, with no fighter, hole or wall on it.
    pub fn free(&self, s: Sq) -> bool {
        self.stage.on(s) && self.at(s).is_none() && !self.holes.contains(&s) && !self.wall_at(s)
    }

    /// Whether fighter `f` is still in and stands on a front or side edge square: one more push will do.
    pub fn teetering(&self, f: usize) -> bool {
        let fighter = &self.fighters[f];
        !fighter.out && self.stage.is_edge(fighter.sq)
    }

    /// How many fighters of `side` are still in.
    pub fn alive(&self, side: u8) -> usize {
        self.fighters.iter().filter(|f| f.side == side && !f.out).count()
    }
}

/// One fighter sent a number of squares one way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Push {
    /// The fighter pushed.
    pub who: usize,
    /// The fighter pushing.
    pub by: usize,
    /// The way it goes.
    pub dir: Dir,
    /// How many squares it goes, size already counted.
    pub squares: u8,
    /// Whether it slides through wall squares.
    pub through_walls: bool,
    /// Whether nothing stops it: it goes through walls and guards (the Soprillo's 33 CENTIMETRES).
    pub unstoppable: bool,
    /// A hook's pull towards its puller `by` (ruling 30): it slides on through the puller's square and past its far
    /// side, but never ends on it.
    pub past_puller: bool,
}

/// How a slide ended.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MoveEnd {
    /// It ran out of squares, or stopped short of a fighter or a wall square.
    Stopped,
    /// It hit the LED wall and stopped on the back row (or, sliding through walls, on the last non-wall square it
    /// crossed).
    Wall,
    /// It went off: over the front or a side from `over`, or into a hole (`hole`) next to `over`.
    Out {
        /// Its last square on the stage.
        over: Sq,
        /// Whether it fell into a hole rather than over an edge.
        hole: bool,
    },
    /// A brace held it.
    Held,
    /// Its decoy took the push and it slipped aside.
    Decoyed,
    /// It bounced the push back at its pusher.
    Bounced,
}

/// How one fighter moved in a slide.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    /// The fighter.
    pub who: usize,
    /// The squares it stood on, from the one it left to its last one on the stage.
    pub path: Vec<Sq>,
    /// How it ended.
    pub end: MoveEnd,
}

/// Slides the pushed fighters (design 5.5), farthest from its pusher first (Chebyshev distance, ties by fighter
/// index), each square by square, and returns how each moved, in that order. A fighter already out, or a push of 0,
/// is skipped. A bounced push also returns its pusher's move, right after the bounce.
pub fn slide(world: &mut World, pushes: &[Push]) -> Vec<Moved> {
    let mut order: Vec<&Push> = pushes.iter().collect();
    order.sort_by_key(|p| {
        let from = world.fighters[p.by].sq;
        let to = world.fighters[p.who].sq;
        let dist = (to.c - from.c).abs().max((to.r - from.r).abs());
        (Reverse(dist), p.who)
    });
    let mut moved = Vec::new();
    for push in order {
        if world.fighters[push.who].out || push.squares == 0 {
            continue;
        }
        let guard = if push.unstoppable {
            Guard::None
        } else {
            world.fighters[push.who].guard
        };
        match guard {
            Guard::None => moved.push(slide_one(world, push)),
            Guard::Brace => moved.push(stay(world, push.who, MoveEnd::Held)),
            Guard::Decoy => moved.push(slip_aside(world, push)),
            Guard::Bounce => {
                world.fighters[push.who].guard = Guard::None;
                moved.push(stay(world, push.who, MoveEnd::Bounced));
                if let Some(back) = bounce_back(world, push) {
                    moved.push(back);
                }
            }
        }
    }
    moved
}

/// A fighter that did not move.
fn stay(world: &World, who: usize, end: MoveEnd) -> Moved {
    Moved {
        who,
        path: vec![world.fighters[who].sq],
        end,
    }
}

/// The decoy takes the push: the fighter slips 1 square to the first free side of the push's line, or stays when
/// both are taken; the guard is used up.
fn slip_aside(world: &mut World, push: &Push) -> Moved {
    let fighter = &mut world.fighters[push.who];
    fighter.guard = Guard::None;
    let from = fighter.sq;
    let mut path = vec![from];
    let aside = [from + push.dir.cw().cw(), from + push.dir.ccw().ccw()];
    if let Some(&to) = aside.iter().find(|&&s| world.free(s)) {
        world.fighters[push.who].sq = to;
        path.push(to);
    }
    Moved {
        who: push.who,
        path,
        end: MoveEnd::Decoyed,
    }
}

/// The bounced push sent back at its pusher, the same squares the other way: braced or decoyed as a normal push, but
/// its own Bounce does not bounce it again. `None` when the pusher is already out or pushed itself.
fn bounce_back(world: &mut World, push: &Push) -> Option<Moved> {
    let pusher = push.by;
    if pusher == push.who || world.fighters[pusher].out {
        return None;
    }
    let back = Push {
        who: pusher,
        by: push.who,
        dir: push.dir.back(),
        past_puller: false,
        ..*push
    };
    Some(match world.fighters[pusher].guard {
        Guard::Brace => stay(world, pusher, MoveEnd::Held),
        Guard::Decoy => slip_aside(world, &back),
        Guard::None | Guard::Bounce => slide_one(world, &back),
    })
}

/// Slides one fighter square by square with no guard in the way. Each wet square it enters adds a square, 3 at most;
/// a wall square is not floor while its wall stands, so a wet one adds nothing.
/// With `through_walls` or `unstoppable` it passes wall squares, but never gains a square from them and never ends on
/// one: when its squares run out on a wall square, or it is stopped (by a fighter, or by the LED wall) while standing
/// on one, it ends on the last non-wall square it crossed (its start square when it crossed none), and its path ends
/// there too. With `past_puller` it passes its puller's square the same way: ending there, it stops just short of
/// the puller.
fn slide_one(world: &mut World, push: &Push) -> Moved {
    let passes_walls = push.through_walls || push.unstoppable;
    let puller = push.past_puller.then(|| world.fighters[push.by].sq);
    let start = world.fighters[push.who].sq;
    let mut cur = start;
    let mut path = vec![start];
    let mut left = push.squares;
    let mut wet_bonus = 0;
    let end = loop {
        if left == 0 {
            break MoveEnd::Stopped;
        }
        let next = cur + push.dir;
        match world.stage.past(next) {
            Past::Wall => break MoveEnd::Wall,
            Past::Out => break MoveEnd::Out { over: cur, hole: false },
            Past::On => {}
        }
        if world.holes.contains(&next) {
            break MoveEnd::Out { over: cur, hole: true };
        }
        let blocked = world.at(next).is_some_and(|_| Some(next) != puller);
        if blocked || (world.wall_at(next) && !passes_walls) {
            break MoveEnd::Stopped;
        }
        cur = next;
        world.fighters[push.who].sq = cur;
        path.push(cur);
        left = left.saturating_sub(1);
        if world.wet.contains(&cur) && !world.wall_at(cur) && wet_bonus < 3 {
            wet_bonus += 1;
            left += 1;
        }
    };
    let cannot_end = |s: Sq| world.wall_at(s) || Some(s) == puller;
    if matches!(end, MoveEnd::Out { .. }) {
        world.fighters[push.who].out = true;
    } else if cannot_end(cur) {
        let keep = path[1..].iter().rposition(|&s| !cannot_end(s)).map_or(1, |i| i + 2);
        path.truncate(keep);
        world.fighters[push.who].sq = path[keep - 1];
    }
    Moved {
        who: push.who,
        path,
        end,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::KITS;

    /// A 5 by 5 stage with a fighter on each square given, sides alternating 0, 1.
    fn world(squares: &[(i8, i8)]) -> World {
        let fighters = squares
            .iter()
            .enumerate()
            .map(|(i, &(c, r))| FighterState::new((i % 2) as u8, &KITS[0], Sq::new(c, r)))
            .collect();
        World::new(Stage { n: 5 }, fighters)
    }

    fn push(who: usize, by: usize, dir: Dir, squares: u8) -> Push {
        Push {
            who,
            by,
            dir,
            squares,
            through_walls: false,
            unstoppable: false,
            past_puller: false,
        }
    }

    fn sqs(list: &[(i8, i8)]) -> Vec<Sq> {
        list.iter().map(|&(c, r)| Sq::new(c, r)).collect()
    }

    #[test]
    fn new_world_and_fighter_start_clean() {
        let w = world(&[(1, 1), (2, 2)]);
        let f = &w.fighters[0];
        assert_eq!(f.power, tuned(&KITS[0]));
        assert_eq!(f.size, KITS[0].size);
        assert_eq!(f.guard, Guard::None);
        assert!(!f.out && !f.rooted && !f.weakened && !f.moved_last);
        assert_eq!((f.outs, f.pushes, f.moves), (0, 0, 0));
        assert!(w.holes.is_empty() && w.walls.is_empty() && w.cracks.is_empty());
        assert!(w.wet.is_empty() && w.stickies.is_empty());
        assert_eq!((w.turn, w.wall_until), (0, 0.0));
    }

    #[test]
    fn world_queries() {
        let mut w = world(&[(0, 2), (2, 2), (4, 4)]);
        w.holes.insert(Sq::new(3, 3));
        w.walls.push(WallRun {
            sqs: sqs(&[(1, 0), (2, 0)]),
            until: 9.0,
        });
        assert_eq!(w.at(Sq::new(2, 2)), Some(1));
        assert_eq!(w.at(Sq::new(1, 1)), None);
        assert!(w.wall_at(Sq::new(2, 0)) && !w.wall_at(Sq::new(3, 0)));
        assert!(w.free(Sq::new(1, 1)));
        assert!(!w.free(Sq::new(2, 2)) && !w.free(Sq::new(3, 3)) && !w.free(Sq::new(1, 0)));
        assert!(!w.free(Sq::new(5, 1)) && !w.free(Sq::new(1, -1)));
        assert!(w.teetering(0) && !w.teetering(1) && w.teetering(2));
        assert_eq!((w.alive(0), w.alive(1)), (2, 1));
        w.fighters[2].out = true;
        assert!(!w.teetering(2));
        assert_eq!(w.alive(0), 1);
        assert_eq!(w.at(Sq::new(4, 4)), None);
    }

    #[test]
    fn slides_its_squares() {
        let mut w = world(&[(2, 2), (1, 2)]);
        let moved = slide(&mut w, &[push(0, 1, Dir::N, 2)]);
        assert_eq!(
            moved,
            vec![Moved {
                who: 0,
                path: sqs(&[(2, 2), (2, 1), (2, 0)]),
                end: MoveEnd::Stopped
            }]
        );
        assert_eq!(w.fighters[0].sq, Sq::new(2, 0));
        assert!(slide(&mut w, &[push(0, 1, Dir::S, 0)]).is_empty());
        w.fighters[0].out = true;
        assert!(slide(&mut w, &[push(0, 1, Dir::S, 2)]).is_empty());
    }

    #[test]
    fn stops_short_never_stacks() {
        // A row of three down column 2, the pusher above them: the first one, pushed south into the others, stops
        // short and nobody moves.
        let mut w = world(&[(2, 1), (2, 2), (2, 3), (2, 0)]);
        let moved = slide(&mut w, &[push(0, 3, Dir::S, 3)]);
        assert_eq!(moved[0].path, sqs(&[(2, 1)]));
        assert_eq!(moved[0].end, MoveEnd::Stopped);
        let squares: Vec<Sq> = w.fighters.iter().map(|f| f.sq).collect();
        assert_eq!(squares, sqs(&[(2, 1), (2, 2), (2, 3), (2, 0)]));
        // Pushed into a fighter two squares on, it stops next to it.
        let mut w = world(&[(0, 2), (3, 2), (0, 1)]);
        let moved = slide(&mut w, &[push(0, 2, Dir::E, 4)]);
        assert_eq!(moved[0].path, sqs(&[(0, 2), (1, 2), (2, 2)]));
        assert_eq!(w.fighters[1].sq, Sq::new(3, 2));
        let all: BTreeSet<Sq> = w.fighters.iter().map(|f| f.sq).collect();
        assert_eq!(all.len(), w.fighters.len());
    }

    #[test]
    fn same_push_slides_together() {
        // Two in a line pushed the same way by one push: the farthest goes first, so they slide together and end
        // next to each other.
        let mut w = world(&[(1, 2), (2, 2), (0, 2)]);
        let moved = slide(&mut w, &[push(0, 2, Dir::E, 1), push(1, 2, Dir::E, 1)]);
        assert_eq!(moved.iter().map(|m| m.who).collect::<Vec<_>>(), vec![1, 0]);
        assert_eq!(w.fighters[1].sq, Sq::new(3, 2));
        assert_eq!(w.fighters[0].sq, Sq::new(2, 2));
        // Sent 3 the farther one goes off the side and the nearer one stops on the edge.
        let mut w = world(&[(1, 2), (2, 2), (0, 2)]);
        let moved = slide(&mut w, &[push(0, 2, Dir::E, 3), push(1, 2, Dir::E, 3)]);
        assert_eq!(
            moved[0].end,
            MoveEnd::Out {
                over: Sq::new(4, 2),
                hole: false
            }
        );
        assert_eq!(moved[1].path, sqs(&[(1, 2), (2, 2), (3, 2), (4, 2)]));
        assert_eq!(moved[1].end, MoveEnd::Stopped);
        assert!(w.teetering(0));
    }

    #[test]
    fn wall_back_row_stops() {
        let mut w = world(&[(2, 2), (2, 4)]);
        let moved = slide(&mut w, &[push(0, 1, Dir::N, 5)]);
        assert_eq!(moved[0].path, sqs(&[(2, 2), (2, 1), (2, 0)]));
        assert_eq!(moved[0].end, MoveEnd::Wall);
        assert!(!w.fighters[0].out);
        assert!(!w.teetering(0));
    }

    #[test]
    fn off_front_and_sides_is_out() {
        for (dir, over) in [(Dir::S, (2, 4)), (Dir::E, (4, 2)), (Dir::W, (0, 2)), (Dir::SE, (4, 4))] {
            let mut w = world(&[(2, 2), (2, 1)]);
            let moved = slide(&mut w, &[push(0, 1, dir, 5)]);
            let over = Sq::new(over.0, over.1);
            assert_eq!(moved[0].end, MoveEnd::Out { over, hole: false }, "{dir:?}");
            assert_eq!(moved[0].path.last(), Some(&over));
            assert!(w.fighters[0].out);
            assert_eq!(w.fighters[0].sq, over);
            assert_eq!(w.alive(0), 0);
        }
        // Diagonally into the back corner: past the side is the crowd.
        let mut w = world(&[(0, 0), (1, 1)]);
        let moved = slide(&mut w, &[push(0, 1, Dir::NW, 1)]);
        assert_eq!(
            moved[0].end,
            MoveEnd::Out {
                over: Sq::new(0, 0),
                hole: false
            }
        );
    }

    #[test]
    fn hole_is_out() {
        let mut w = world(&[(1, 2), (0, 2)]);
        w.holes.insert(Sq::new(3, 2));
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 3)]);
        assert_eq!(moved[0].path, sqs(&[(1, 2), (2, 2)]));
        assert_eq!(
            moved[0].end,
            MoveEnd::Out {
                over: Sq::new(2, 2),
                hole: true
            }
        );
        assert!(w.fighters[0].out);
        // A crack holds until it gives way.
        let mut w = world(&[(1, 2), (0, 2)]);
        w.cracks.push(Crack {
            sq: Sq::new(2, 2),
            falls_turn: 3,
        });
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 2)]);
        assert_eq!(moved[0].path, sqs(&[(1, 2), (2, 2), (3, 2)]));
        assert_eq!(moved[0].end, MoveEnd::Stopped);
    }

    #[test]
    fn wet_adds_up_to_three() {
        // One wet square entered adds one.
        let mut w = world(&[(0, 4), (0, 3)]);
        w.wet.insert(Sq::new(1, 4));
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 1)]);
        assert_eq!(moved[0].path, sqs(&[(0, 4), (1, 4), (2, 4)]));
        // The square it starts on does not count.
        let mut w = world(&[(0, 4), (0, 3)]);
        w.wet.insert(Sq::new(0, 4));
        slide(&mut w, &[push(0, 1, Dir::E, 1)]);
        assert_eq!(w.fighters[0].sq, Sq::new(1, 4));
        // A wet floor adds 3 at most: 1 sent + 3 = 4 squares on a 5-wide stage, ending on the edge.
        let mut w = world(&[(0, 4), (0, 3)]);
        for c in 0..5 {
            w.wet.insert(Sq::new(c, 4));
        }
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 1)]);
        assert_eq!(moved[0].path, sqs(&[(0, 4), (1, 4), (2, 4), (3, 4), (4, 4)]));
        assert_eq!(moved[0].end, MoveEnd::Stopped);
    }

    #[test]
    fn brace_holds() {
        let mut w = world(&[(2, 2), (1, 2)]);
        w.fighters[0].guard = Guard::Brace;
        for _ in 0..2 {
            let moved = slide(&mut w, &[push(0, 1, Dir::E, 3)]);
            assert_eq!(moved[0].path, sqs(&[(2, 2)]));
            assert_eq!(moved[0].end, MoveEnd::Held);
        }
        assert_eq!(w.fighters[0].guard, Guard::Brace);
    }

    #[test]
    fn decoy_slips_aside() {
        // Pushed east: it slips to the first free of E turned clockwise twice (S), then anticlockwise twice (N).
        let mut w = world(&[(2, 2), (1, 2)]);
        w.fighters[0].guard = Guard::Decoy;
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 3)]);
        assert_eq!(moved[0].path, sqs(&[(2, 2), (2, 3)]));
        assert_eq!(moved[0].end, MoveEnd::Decoyed);
        assert_eq!(w.fighters[0].guard, Guard::None);
        // With the first side taken it slips the other way.
        let mut w = world(&[(2, 2), (1, 2), (2, 3)]);
        w.fighters[0].guard = Guard::Decoy;
        slide(&mut w, &[push(0, 1, Dir::E, 3)]);
        assert_eq!(w.fighters[0].sq, Sq::new(2, 1));
        // Both sides taken: it stays, the guard still used up. The next push moves it.
        let mut w = world(&[(2, 2), (1, 2), (2, 3), (2, 1)]);
        w.fighters[0].guard = Guard::Decoy;
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 1)]);
        assert_eq!(moved[0].path, sqs(&[(2, 2)]));
        assert_eq!(moved[0].end, MoveEnd::Decoyed);
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 1)]);
        assert_eq!(moved[0].end, MoveEnd::Stopped);
        assert_eq!(w.fighters[0].sq, Sq::new(3, 2));
    }

    #[test]
    fn bounce_returns_to_pusher() {
        let mut w = world(&[(3, 2), (2, 2)]);
        w.fighters[0].guard = Guard::Bounce;
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 2)]);
        assert_eq!(
            moved,
            vec![
                Moved {
                    who: 0,
                    path: sqs(&[(3, 2)]),
                    end: MoveEnd::Bounced
                },
                Moved {
                    who: 1,
                    path: sqs(&[(2, 2), (1, 2), (0, 2)]),
                    end: MoveEnd::Stopped
                },
            ]
        );
        assert_eq!(w.fighters[0].guard, Guard::None);
        // A pusher with a Bounce of its own does not bounce it again, and a bounce can send it off.
        let mut w = world(&[(3, 2), (2, 2)]);
        w.fighters[0].guard = Guard::Bounce;
        w.fighters[1].guard = Guard::Bounce;
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 3)]);
        assert_eq!(moved.len(), 2);
        assert_eq!(
            moved[1].end,
            MoveEnd::Out {
                over: Sq::new(0, 2),
                hole: false
            }
        );
        assert!(w.fighters[1].out && !w.fighters[0].out);
    }

    #[test]
    fn unstoppable_goes_through_walls_and_guards() {
        let mut w = world(&[(1, 2), (0, 2)]);
        w.fighters[0].guard = Guard::Brace;
        w.walls.push(WallRun {
            sqs: sqs(&[(2, 2)]),
            until: 9.0,
        });
        let p = Push {
            unstoppable: true,
            past_puller: false,
            ..push(0, 1, Dir::E, 2)
        };
        let moved = slide(&mut w, &[p]);
        assert_eq!(moved[0].path, sqs(&[(1, 2), (2, 2), (3, 2)]));
        assert_eq!(moved[0].end, MoveEnd::Stopped);
        assert_eq!(w.fighters[0].guard, Guard::Brace);
        // It still stops short of a fighter.
        let mut w = world(&[(1, 2), (0, 2), (3, 2)]);
        let p = Push {
            unstoppable: true,
            past_puller: false,
            ..push(0, 1, Dir::E, 2)
        };
        assert_eq!(slide(&mut w, &[p])[0].path, sqs(&[(1, 2), (2, 2)]));
    }

    #[test]
    fn walls_stop_unless_through() {
        let wall = WallRun {
            sqs: sqs(&[(3, 2)]),
            until: 9.0,
        };
        let mut w = world(&[(1, 2), (0, 2)]);
        w.walls.push(wall.clone());
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 3)]);
        assert_eq!(moved[0].path, sqs(&[(1, 2), (2, 2)]));
        assert_eq!(moved[0].end, MoveEnd::Stopped);
        // Through walls it passes the wall square: sent 3, it ends beyond it.
        let mut w = world(&[(1, 2), (0, 2)]);
        w.walls.push(wall);
        let moved = slide(&mut w, &[through(0, 1, Dir::E, 3)]);
        assert_eq!(moved[0].path, sqs(&[(1, 2), (2, 2), (3, 2), (4, 2)]));
        assert_eq!(moved[0].end, MoveEnd::Stopped);
    }

    fn through(who: usize, by: usize, dir: Dir, squares: u8) -> Push {
        Push {
            through_walls: true,
            ..push(who, by, dir, squares)
        }
    }

    fn walled(w: &mut World, list: &[(i8, i8)]) {
        w.walls.push(WallRun {
            sqs: sqs(list),
            until: 9.0,
        });
    }

    #[test]
    fn through_walls_never_ends_on_a_wall() {
        // Its squares run out on a wall square: it ends on the last square before it.
        let mut w = world(&[(1, 2), (0, 2)]);
        walled(&mut w, &[(3, 2)]);
        let moved = slide(&mut w, &[through(0, 1, Dir::E, 2)]);
        assert_eq!(moved[0].path, sqs(&[(1, 2), (2, 2)]));
        assert_eq!(moved[0].end, MoveEnd::Stopped);
        assert_eq!(w.fighters[0].sq, Sq::new(2, 2));
        // Every square it crossed is a wall square: it ends where it started.
        let mut w = world(&[(1, 2), (0, 2)]);
        walled(&mut w, &[(2, 2), (3, 2)]);
        let moved = slide(&mut w, &[through(0, 1, Dir::E, 2)]);
        assert_eq!(moved[0].path, sqs(&[(1, 2)]));
        assert_eq!(w.fighters[0].sq, Sq::new(1, 2));
        // Stopped by a fighter while on a wall square: back to the last square before the wall.
        let mut w = world(&[(1, 2), (0, 2), (3, 2)]);
        walled(&mut w, &[(2, 2)]);
        let moved = slide(&mut w, &[through(0, 1, Dir::E, 3)]);
        assert_eq!(moved[0].path, sqs(&[(1, 2)]));
        assert_eq!(moved[0].end, MoveEnd::Stopped);
        assert_eq!(w.fighters[0].sq, Sq::new(1, 2));
        // Stopped by the LED wall while on a wall square on the back row: back to the row before it.
        let mut w = world(&[(2, 2), (2, 4)]);
        walled(&mut w, &[(2, 0)]);
        let moved = slide(&mut w, &[through(0, 1, Dir::N, 5)]);
        assert_eq!(moved[0].path, sqs(&[(2, 2), (2, 1)]));
        assert_eq!(moved[0].end, MoveEnd::Wall);
        assert_eq!(w.fighters[0].sq, Sq::new(2, 1));
        // A wall square on the front edge with the squares running out on it: not out, back to the square before it.
        let mut w = world(&[(2, 2), (2, 0)]);
        walled(&mut w, &[(2, 4)]);
        let moved = slide(&mut w, &[through(0, 1, Dir::S, 2)]);
        assert_eq!(moved[0].path, sqs(&[(2, 2), (2, 3)]));
        assert!(!w.fighters[0].out);
    }

    #[test]
    fn wet_wall_square_adds_no_square() {
        // A wet wall square on the front edge, its squares running out on it: the wet bonus does not carry it on and out.
        let mut w = world(&[(2, 2), (2, 0)]);
        walled(&mut w, &[(2, 4)]);
        w.wet.insert(Sq::new(2, 4));
        let moved = slide(&mut w, &[through(0, 1, Dir::S, 2)]);
        assert_eq!(moved[0].path, sqs(&[(2, 2), (2, 3)]));
        assert_eq!(moved[0].end, MoveEnd::Stopped);
        assert!(!w.fighters[0].out);
        assert_eq!(w.fighters[0].sq, Sq::new(2, 3));
        // The same for an unstoppable slide.
        let mut w = world(&[(2, 2), (2, 0)]);
        walled(&mut w, &[(2, 4)]);
        w.wet.insert(Sq::new(2, 4));
        let moved = slide(
            &mut w,
            &[Push {
                unstoppable: true,
                past_puller: false,
                ..push(0, 1, Dir::S, 2)
            }],
        );
        assert_eq!(moved[0].path, sqs(&[(2, 2), (2, 3)]));
        assert!(!w.fighters[0].out);
        // A wet square off the wall still adds one: sent 2 through wall (2, 2) and wet (2, 3), it goes on to (2, 4).
        let mut w = world(&[(2, 1), (2, 0)]);
        walled(&mut w, &[(2, 2)]);
        w.wet.insert(Sq::new(2, 3));
        let moved = slide(&mut w, &[through(0, 1, Dir::S, 2)]);
        assert_eq!(moved[0].path, sqs(&[(2, 1), (2, 2), (2, 3), (2, 4)]));
        assert_eq!(w.fighters[0].sq, Sq::new(2, 4));
    }

    #[test]
    fn ties_go_by_fighter_index() {
        // Both 1 square from the pusher, given in reverse: fighter 0 slides first.
        let mut w = world(&[(2, 1), (2, 3), (2, 2)]);
        let moved = slide(&mut w, &[push(1, 2, Dir::S, 1), push(0, 2, Dir::N, 1)]);
        assert_eq!(moved.iter().map(|m| m.who).collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!((w.fighters[0].sq, w.fighters[1].sq), (Sq::new(2, 0), Sq::new(2, 4)));
    }

    #[test]
    fn bounced_pusher_keeps_its_own_guard() {
        // A braced pusher bounced back is held, and keeps its brace.
        let mut w = world(&[(3, 2), (2, 2)]);
        w.fighters[0].guard = Guard::Bounce;
        w.fighters[1].guard = Guard::Brace;
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 2)]);
        assert_eq!(moved[1].path, sqs(&[(2, 2)]));
        assert_eq!(moved[1].end, MoveEnd::Held);
        assert_eq!(w.fighters[1].guard, Guard::Brace);
        // A decoying pusher slips aside, and its decoy is used up.
        let mut w = world(&[(3, 2), (2, 2)]);
        w.fighters[0].guard = Guard::Bounce;
        w.fighters[1].guard = Guard::Decoy;
        let moved = slide(&mut w, &[push(0, 1, Dir::E, 2)]);
        assert_eq!(moved[1].path, sqs(&[(2, 2), (2, 1)]));
        assert_eq!(moved[1].end, MoveEnd::Decoyed);
        assert_eq!(w.fighters[1].guard, Guard::None);
    }
}
