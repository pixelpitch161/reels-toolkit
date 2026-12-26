//! What a move is: whom or what it can be aimed at and what it does then, how its fighter walks before it, and what
//! goes along on that walk. The moves themselves stand with their fighters ([`crate::fighters`]).

use crate::kit::Slot;
use crate::stage::{At, Dir};
use crate::state::{Fight, Heads, Row};

/// Whom or what a move is aimed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Aim {
    /// Nobody in particular.
    All,
    /// A fighter.
    Foe(usize),
    /// A direction.
    Way(Dir),
    /// A square.
    Square(At),
    /// A square in a direction, so many squares away.
    Far(Dir, u8),
    /// A direction, and another one after bouncing off the edge.
    Bounce(Dir, Dir),
    /// A fighter, and the way to go with it.
    Dance(usize, Dir),
    /// A fighter, and a square.
    At(usize, At),
    /// Two fighters.
    Pair(usize, usize),
    /// Two squares.
    Spots(At, At),
}

/// A move: what it can be aimed at from where its fighter stands, and what it does.
#[derive(Clone, Copy)]
pub(crate) enum Act {
    /// It is aimed at nobody in particular, and can be played when the first function says so.
    All(fn(&Fight, usize) -> bool, fn(&mut Fight, usize)),
    /// It is aimed at one of these fighters.
    Foe(fn(&Fight, usize) -> Heads, fn(&mut Fight, usize, usize)),
    /// It is aimed in one of the directions that the first function likes.
    Way(fn(&Fight, usize, Dir) -> bool, fn(&mut Fight, usize, Dir)),
    /// It is aimed at one of these squares.
    Square(fn(&Fight, usize) -> Vec<At>, fn(&mut Fight, usize, At)),
    /// It is aimed in a way of its own.
    Own(fn(&Fight, usize) -> Vec<Aim>, fn(&mut Fight, usize, Aim)),
}

impl Act {
    /// Everything it can be aimed at now.
    pub fn aims(&self, fight: &Fight, me: usize) -> Vec<Aim> {
        match *self {
            Act::All(now, _) if now(fight, me) => vec![Aim::All],
            Act::All(..) => Vec::new(),
            Act::Foe(whom, _) => whom(fight, me).into_iter().map(Aim::Foe).collect(),
            Act::Way(there, _) => {
                let ways = Dir::ALL.into_iter().filter(|&dir| there(fight, me, dir));
                ways.map(Aim::Way).collect()
            }
            Act::Square(which, _) => which(fight, me).into_iter().map(Aim::Square).collect(),
            Act::Own(aims, _) => aims(fight, me),
        }
    }

    /// `me` plays it, aimed at `aim`, one of its [`Act::aims`].
    pub fn play(&self, fight: &mut Fight, me: usize, aim: Aim) {
        match (*self, aim) {
            (Act::All(_, play), Aim::All) => play(fight, me),
            (Act::Foe(_, play), Aim::Foe(foe)) => play(fight, me, foe),
            (Act::Way(_, play), Aim::Way(dir)) => play(fight, me, dir),
            (Act::Square(_, play), Aim::Square(q)) => play(fight, me, q),
            (Act::Own(_, play), aim) => play(fight, me, aim),
            (_, aim) => unreachable!("{aim:?} is an aim of another move"),
        }
    }
}

/// Such a move can always be played.
pub(crate) fn always(_: &Fight, _: usize) -> bool {
    true
}

/// How a fighter walks before a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Walk {
    /// How many squares at most (none: as many as it can walk).
    pub most: Option<u8>,
    /// Whether it walks right through everybody.
    pub through: bool,
    /// Whether it gets over gaps.
    pub over: bool,
}

impl Walk {
    /// As always.
    pub const USUAL: Walk = Walk {
        most: None,
        through: false,
        over: false,
    };

    /// Not at all: its move takes all the time there is.
    pub const STILL: Walk = Walk::far(0);

    /// So many squares at most, however far it walks otherwise.
    pub const fn far(most: u8) -> Walk {
        Walk {
            most: Some(most),
            ..Walk::USUAL
        }
    }

    /// The same right through everybody.
    pub const fn through(self) -> Walk {
        Walk { through: true, ..self }
    }

    /// The same over gaps, too.
    pub const fn over(self) -> Walk {
        Walk { over: true, ..self }
    }
}

/// What happens on every step of a walk that is a part of the move itself: `me`, aiming at `aim`, got from one square
/// to the next.
pub(crate) type Along = fn(&mut Fight, usize, Aim, At, At);

/// The ways `me` can go before a move, with so many steps at most, where those are not simply the shortest ones to
/// every square: each ends where it plays the move.
pub(crate) type Ways = fn(&Fight, usize, u8) -> Vec<Row>;

/// The four moves of a fighter.
pub(crate) struct Moves {
    /// What they do, in the order of [`Slot::ALL`].
    acts: [Act; 4],
    /// How it walks before each.
    walks: [Walk; 4],
    /// The ways it goes before each, where it has its own.
    ways: [Option<Ways>; 4],
    /// What goes along on that walk. Such a move is aimed before the walk, not after it.
    along: [Option<Along>; 4],
    /// How many beats before the big one a move begins, when it has walked so many squares first: by then it has to
    /// have arrived.
    lead: fn(Slot, u8) -> f64,
}

impl Moves {
    /// Its ability, LV2, LV3 and LOW, each after an ordinary walk.
    pub const fn new(acts: [Act; 4]) -> Moves {
        Moves {
            acts,
            walks: [Walk::USUAL; 4],
            ways: [None; 4],
            along: [None; 4],
            lead: |_, _| 0.0,
        }
    }

    /// Its move in `slot` comes after a walk of its own kind.
    pub const fn walk(mut self, slot: Slot, walk: Walk) -> Moves {
        self.walks[slot as usize] = walk;
        self
    }

    /// Before its move in `slot`, which has a walk of its own kind, it goes one of these ways and no other.
    pub const fn ways(mut self, slot: Slot, ways: Ways) -> Moves {
        self.ways[slot as usize] = Some(ways);
        self
    }

    /// Something goes along on the walk before its move in `slot`.
    pub const fn along(mut self, slot: Slot, along: Along) -> Moves {
        self.along[slot as usize] = Some(along);
        self
    }

    /// Some of its moves begin before the big beat.
    pub const fn lead(mut self, lead: fn(Slot, u8) -> f64) -> Moves {
        self.lead = lead;
        self
    }
}

impl Fight {
    /// A move of `me`.
    pub fn act(&self, me: usize, slot: Slot) -> Act {
        self.field.moves[me].acts[slot as usize]
    }

    /// `me` plays its move in `slot`, aimed at `aim`, up to where it goes out over that, if it does.
    pub fn play(&mut self, me: usize, slot: Slot, aim: Aim) {
        self.now.hitting = true;
        self.act(me, slot).play(self, me, aim);
        self.now.hitting = false;
        self.take_back();
    }

    /// How `me` walks before its move in `slot`.
    pub fn walk_before(&self, me: usize, slot: Slot) -> Walk {
        self.field.moves[me].walks[slot as usize]
    }

    /// The ways `me` goes before its move in `slot`, if it has its own.
    pub fn own_ways(&self, me: usize, slot: Slot) -> Option<Ways> {
        self.field.moves[me].ways[slot as usize]
    }

    /// What goes along when `me` walks before its move in `slot`.
    pub fn goes_along(&self, me: usize, slot: Slot) -> Option<Along> {
        self.field.moves[me].along[slot as usize]
    }

    /// How many beats before the big one the move of `me` in `slot` begins, when it has walked `steps` squares first.
    pub fn lead(&self, me: usize, slot: Slot, steps: u8) -> f64 {
        (self.field.moves[me].lead)(slot, steps)
    }
}
