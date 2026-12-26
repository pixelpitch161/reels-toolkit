//! A fight in progress: what never changes in it, what a turn changes, and the questions that the moves, the brains and
//! the turns ask of it.
//!
//! A brain tries every square, move and aim on a copy, so a [`Board`] is small and has nothing on the heap. A copy draws
//! no luck and writes nothing down: only the fight that is really played has a [`Tape`].

use std::cmp::Reverse;
use std::rc::Rc;
use std::sync::Arc;

use crate::fighters;
use crate::kit::Kit;
use crate::lasting::{Stay, Stood};
use crate::list::{List, Squares, best_of};
use crate::memory::Memory;
use crate::moves::Moves;
use crate::setup::Setup;
use crate::stage::{At, Dir, LARGEST, Sq, Stage};
use crate::tape::Tape;

/// The most fighters a fight can have: four a side.
pub(crate) const HEADS: usize = 8;

/// The most squares a stage can have.
pub(crate) const SQUARES: usize = {
    let [(w, h), (wide, low)] = LARGEST;
    let (deep, wide) = (w as usize * h as usize, wide as usize * low as usize);
    if deep > wide { deep } else { wide }
};

/// The longest a row or a way can get.
const LONGEST: usize = 12;

/// Further than any stage goes.
pub(crate) const FAR: u8 = 99;

/// Full health.
pub(crate) const HEALTH: u16 = 1000;

/// In [`Board::who`]: nobody stands there.
const NOBODY: u8 = u8::MAX;

/// Some fighters, in an order that matters.
pub(crate) type Heads = List<HEADS>;

/// Some squares in order: a row, or a way somebody walks.
pub(crate) type Row = List<LONGEST>;

/// What never changes during a fight.
pub(crate) struct Field {
    /// The stage.
    pub stage: Arc<Stage>,
    /// How many fighters there are.
    pub heads: usize,
    /// Everyone's side.
    pub side: [u8; HEADS],
    /// Everyone's kit.
    pub kit: [&'static Kit; HEADS],
    /// Everyone's moves.
    pub moves: [&'static Moves; HEADS],
    /// How hard everyone hits, 1 the plain strength.
    pub strength: [f64; HEADS],
    /// The health an average hit takes: the numbers in the moves are shares of it.
    pub average: f64,
    /// The squares within 0 to 4 squares of every square.
    within: Vec<[Squares; 5]>,
}

impl Field {
    /// The field of a set-up.
    pub fn new(setup: &Setup) -> Field {
        let kits: Vec<&'static Kit> = setup.sides.iter().flatten().copied().collect();
        // (the places nobody has are filled with the last fighter's numbers; nobody asks for them)
        let everyone = |i: usize| i.min(kits.len() - 1);
        let (sides, strengths) = (setup.side_of(), setup.strengths());
        let stage = Arc::clone(&setup.stage);
        let round = |q: At, r: u8| (0..stage.n()).filter(|&t| stage.dist(q, t) <= r).collect();
        let within = (0..stage.n()).map(|q| std::array::from_fn(|r| round(q, r as u8)));
        Field {
            within: within.collect(),
            stage: Arc::clone(&stage),
            heads: kits.len(),
            side: std::array::from_fn(|i| sides[everyone(i)]),
            kit: std::array::from_fn(|i| kits[everyone(i)]),
            moves: std::array::from_fn(|i| fighters::moves(kits[everyone(i)].key)),
            strength: std::array::from_fn(|i| strengths[everyone(i)]),
            average: 100.0 * setup.pace,
        }
    }

    /// The squares within `r` squares of `q`, at most 4.
    pub fn within(&self, q: At, r: u8) -> Squares {
        self.within[q][usize::from(r)]
    }

    /// A square as the record names it.
    pub fn sq(&self, q: At) -> Sq {
        self.stage.sq[q]
    }

    /// Squares as the record names them.
    pub fn sqs(&self, squares: impl IntoIterator<Item = At>) -> Vec<Sq> {
        squares.into_iter().map(|q| self.sq(q)).collect()
    }

    /// How far along `dir` a square lies, compared with the others.
    pub fn along(&self, q: At, dir: Dir) -> i32 {
        let s = self.sq(q);
        i32::from(s.c) * i32::from(dir.dc()) + i32::from(s.r) * i32::from(dir.dr())
    }
}

/// What a fighter has left, and where it is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fighter {
    /// Its health; 0 is out.
    pub hp: u16,
    /// Its square.
    pub at: u8,
    /// The other squares that its body is on just now: who hits one of them hits it.
    pub also: Squares,
    /// Whether it is off the stage for a while: nobody finds it, and nothing hurts it.
    pub away: bool,
    /// Whether it has hit somebody with its move on this turn.
    pub hit: bool,
    /// Whether it misses its next turn.
    pub freeze: bool,
}

/// Everything a turn can change, but for what stays on the stage ([`Stay`]).
#[derive(Clone, Copy)]
pub(crate) struct Board {
    /// The fighters.
    pub fighters: [Fighter; HEADS],
    /// Who stands on every square.
    pub who: [u8; SQUARES],
}

/// Where everybody stood at some moment, and how much health they had.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Snapshot {
    /// Everyone's square.
    pub at: [u8; HEADS],
    /// Everyone's health.
    pub hp: [u16; HEADS],
}

/// The turn before this one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Past {
    /// Its number.
    pub sn: u16,
    /// Whose it was.
    pub who: u8,
    /// How everybody stood when it started.
    pub before: Snapshot,
    /// The same after its walk, right before its move.
    pub walked: Snapshot,
    /// The same when it was over.
    pub after: Snapshot,
}

/// The number that a hit showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Number {
    /// How much health it took.
    pub d: u16,
    /// The square of the one it was for.
    pub at: u8,
}

/// What the turn that is being played brings with it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Now {
    /// Its number, missed turns counted.
    pub sn: u16,
    /// Whether the move of the fighter whose turn it is is being played: nothing else can end a fight.
    pub hitting: bool,
    /// Whether only one side stands: nothing hurts anybody any more.
    pub won: bool,
    /// The beat its big one is on, in the fight's own time.
    pub hit: f64,
    /// How many of its beats have gone by for what stays on the stage.
    pub beats: u8,
    /// How many squares it walked first.
    pub steps: u8,
    /// How many beats before the big one it took the last of those steps.
    pub stepped: f64,
    /// Until when nobody sets out, in the fight's own time ([`Fight::holds`]).
    pub held: f64,
    /// Where it stood before its walk.
    pub start: u8,
    /// The squares it walked over, one after the other, with the last one.
    pub path: Row,
    /// Who is walking just now.
    pub walks: Option<u8>,
    /// Whether that one walks right through everybody.
    pub through: bool,
    /// Whether something has ended its walk.
    pub halted: bool,
    /// The square it has been told to walk to ([`crate::play::Given`]).
    pub wish: Option<u8>,
    /// Somebody makes it run, from the first beat of its turn on: how many beats lie between two of its steps.
    pub runs: Option<f64>,
    /// What the last hit of all took.
    pub number: Option<Number>,
}

/// How a row runs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    len: u8,
    floor: bool,
}

impl Line {
    /// Through the air for `len` squares: over gaps, up to a fence.
    pub const fn flies(len: u8) -> Line {
        Line { len, floor: false }
    }

    /// Along the floor for `len` squares: up to a gap or a fence.
    pub const fn runs(len: u8) -> Line {
        Line { len, floor: true }
    }
}

/// A fight in progress, or a copy of it in somebody's head.
pub(crate) struct Fight {
    /// What never changes.
    pub field: Rc<Field>,
    /// What does.
    pub board: Board,
    /// What stays on the stage and acts in everybody's turns, the oldest first.
    pub stays: Vec<Stay>,
    /// What that does to the squares.
    pub stood: Stood,
    /// How many of those there were so far.
    pub came: u32,
    /// The turn being played.
    pub now: Now,
    /// The one before it, unless that one was missed.
    pub last: Option<Rc<Past>>,
    /// Everybody's last walk, and all the hits so far.
    pub memory: Rc<Memory>,
    /// Luck, time and the log; none in a head.
    pub tape: Option<Box<Tape>>,
    /// The fight as it stood when the one whose move is being played went out over it.
    aside: Option<Box<Aside>>,
}

/// What of a [`Fight`] the rest of a move can't change any more. The move doesn't know that its fighter is out and is
/// played to its end, but only in thought.
struct Aside {
    board: Board,
    stays: Vec<Stay>,
    stood: Stood,
    tape: Option<Box<Tape>>,
}

/// The straight distance between two squares, `x` columns and `y` rows apart.
pub(crate) fn straight(x: i8, y: i8) -> f64 {
    let (x, y) = (f64::from(x), f64::from(y));
    (x * x + y * y).sqrt()
}

impl Fight {
    /// Everybody on their start squares, before the first turn.
    pub fn new(setup: &Setup, tape: Tape) -> Fight {
        let field = Field::new(setup);
        let start = |i: usize| {
            let q = setup.squares.get(i).and_then(|&s| field.stage.find(s));
            q.map_or(0, |q| q as u8)
        };
        let mut board = Board {
            fighters: std::array::from_fn(|i| Fighter {
                hp: HEALTH,
                at: start(i),
                also: Squares::NONE,
                away: false,
                hit: false,
                freeze: false,
            }),
            who: [NOBODY; SQUARES],
        };
        for i in 0..field.heads {
            board.who[usize::from(board.fighters[i].at)] = i as u8;
        }
        Fight {
            field: Rc::new(field),
            board,
            stays: Vec::new(),
            stood: Stood::default(),
            came: 0,
            now: Now {
                sn: 0,
                hitting: false,
                won: false,
                hit: 0.0,
                beats: 0,
                steps: 0,
                stepped: 0.0,
                held: 0.0,
                start: 0,
                path: Row::new(),
                walks: None,
                through: false,
                halted: false,
                wish: None,
                runs: None,
                number: None,
            },
            last: None,
            memory: Rc::default(),
            tape: Some(Box::new(tape)),
            aside: None,
        }
    }

    /// A copy to think with.
    pub fn imagined(&self) -> Fight {
        Fight {
            field: Rc::clone(&self.field),
            board: self.board,
            stays: self.stays.clone(),
            stood: self.stood,
            came: self.came,
            now: self.now,
            last: self.last.clone(),
            memory: Rc::clone(&self.memory),
            tape: None,
            aside: None,
        }
    }

    /// Makes this copy the same as `other` again.
    pub fn think_again(&mut self, other: &Fight) {
        self.board = other.board;
        self.stays.clone_from(&other.stays);
        (self.stood, self.came) = (other.stood, other.came);
        self.now = other.now;
        self.last.clone_from(&other.last);
        self.aside = None;
    }

    /// The one whose move is being played is out: from here on the move is only played in thought.
    pub fn set_aside(&mut self) {
        if self.aside.is_none() {
            self.aside = Some(Box::new(Aside {
                board: self.board,
                stays: self.stays.clone(),
                stood: self.stood,
                tape: self.tape.take(),
            }));
        }
    }

    /// The move is over: what it only did in thought is forgotten.
    pub fn take_back(&mut self) {
        if let Some(aside) = self.aside.take() {
            (self.board, self.tape) = (aside.board, aside.tape);
            (self.stays, self.stood) = (aside.stays, aside.stood);
            self.on_time();
        }
    }

    /// Whether this fight is really played, not only thought through.
    pub fn is_real(&self) -> bool {
        self.tape.is_some()
    }

    /// How everybody stands now.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            at: self.board.fighters.map(|x| x.at),
            hp: self.board.fighters.map(|x| x.hp),
        }
    }

    // ---- fighters

    /// Everything about fighter `v`.
    pub fn of(&self, v: usize) -> &Fighter {
        &self.board.fighters[v]
    }

    /// The same, to change.
    pub fn of_mut(&mut self, v: usize) -> &mut Fighter {
        &mut self.board.fighters[v]
    }

    /// The square of `v` (where it was last, when it is out).
    pub fn at(&self, v: usize) -> At {
        usize::from(self.board.fighters[v].at)
    }

    /// Its health.
    pub fn hp(&self, v: usize) -> u16 {
        self.board.fighters[v].hp
    }

    /// Whether it is still in the fight.
    pub fn alive(&self, v: usize) -> bool {
        self.board.fighters[v].hp > 0
    }

    /// Whether two are on different sides.
    pub fn against(&self, a: usize, b: usize) -> bool {
        self.field.side[a] != self.field.side[b]
    }

    /// Everyone still in the fight.
    pub fn living(&self) -> Heads {
        (0..self.field.heads).filter(|&v| self.alive(v)).collect()
    }

    /// Everyone still in the fight and on the stage: not those who are off it for a while.
    pub fn there(&self) -> Heads {
        self.living().only(|v| !self.of(v).away)
    }

    /// Everyone on the other sides, in line-up order.
    pub fn foes(&self, me: usize) -> Heads {
        self.there().only(|v| self.against(me, v))
    }

    /// Everyone on its own side, itself too, in line-up order.
    pub fn mates(&self, me: usize) -> Heads {
        self.there().only(|v| !self.against(me, v))
    }

    /// Whether the fight would be over if `v` went out.
    pub fn over_without(&self, v: usize) -> bool {
        let rest = self.living().only(|w| w != v);
        rest.first()
            .is_none_or(|a| rest.into_iter().all(|b| !self.against(a, b)))
    }

    /// The nearest foe of `me`, of two as near the one with less health.
    pub fn nearest(&self, me: usize) -> Option<usize> {
        self.near(me, FAR).first()
    }

    /// The foes within `r` squares of `from`, the nearest first, of two as near the one with less health.
    pub fn near_to(&self, me: usize, from: At, r: u8) -> Heads {
        self.foes(me)
            .only(|v| self.far(from, v) <= r)
            .sorted_by(|v| (self.far(from, v), self.hp(v)))
    }

    /// The foes within `r` squares of `me`, in the same order.
    pub fn near(&self, me: usize, r: u8) -> Heads {
        self.near_to(me, self.at(me), r)
    }

    /// The foe with the least health.
    pub fn weakest(&self, me: usize) -> Option<usize> {
        self.foes(me).into_iter().min_by_key(|&v| self.hp(v))
    }

    /// The foes in a row from `from` towards `dir`, the first of them first.
    pub fn in_row_from(&self, me: usize, from: At, dir: Dir, line: Line) -> Heads {
        let there = self.row(from, dir, line).into_iter().filter_map(|q| self.who(q));
        self.each_once(there.filter(|&v| self.against(me, v)))
    }

    /// The same ones, but nobody twice.
    fn each_once(&self, some: impl Iterator<Item = usize>) -> Heads {
        let mut heads = Heads::new();
        for v in some {
            if !heads.has(v) {
                heads.push(v);
            }
        }
        heads
    }

    /// The foes on any of these squares, the nearest to `me` first.
    pub fn foes_on(&self, me: usize, squares: Squares) -> Heads {
        self.foes(me)
            .only(|v| !self.body(v).both(squares).none())
            .sorted_by(|v| self.apart(me, v))
    }

    /// The foes in a row from `me` towards `dir`, the first of them first.
    pub fn in_row(&self, me: usize, dir: Dir, line: Line) -> Heads {
        self.in_row_from(me, self.at(me), dir, line)
    }

    /// Those of `some` that lie furthest towards `dir` first: the ones who have to move out of the way of the others.
    pub fn furthest_first(&self, some: Heads, dir: Dir) -> Heads {
        some.sorted_by(|v| Reverse(self.field.along(self.at(v), dir)))
    }

    // ---- squares

    /// Squares between two squares, as a king walks.
    pub fn dist(&self, a: At, b: At) -> u8 {
        self.field.stage.dist(a, b)
    }

    /// All the squares that the body of `v` is on: its own one, and for a while others too.
    pub fn body(&self, v: usize) -> Squares {
        self.of(v).also.and(Squares::just(self.at(v)))
    }

    /// Squares between `q` and fighter `v`.
    pub fn far(&self, q: At, v: usize) -> u8 {
        let near = self.dist(q, self.at(v));
        self.of(v).also.fold(near, |least, t| least.min(self.dist(q, t)))
    }

    /// Squares between two fighters.
    pub fn apart(&self, a: usize, b: usize) -> u8 {
        let near = self.far(self.at(a), b);
        self.of(a).also.fold(near, |least, t| least.min(self.far(t, b)))
    }

    /// How far the ability of `v` reaches.
    pub fn reach(&self, v: usize) -> u8 {
        self.field.kit[v].reach
    }

    /// The direction from one fighter towards another.
    pub fn toward(&self, a: usize, b: usize) -> Dir {
        self.field.stage.dir_to(self.at(a), self.at(b))
    }

    /// How far apart two squares are in a straight line.
    pub fn straight(&self, a: At, b: At) -> f64 {
        let (a, b) = (self.field.sq(a), self.field.sq(b));
        straight(a.c - b.c, a.r - b.r)
    }

    /// Who stands on `q`.
    pub fn who(&self, q: At) -> Option<usize> {
        let v = self.board.who[q];
        (v != NOBODY).then_some(usize::from(v))
    }

    /// Puts `v` down on `q`, or takes it off the board, in the list of who stands where.
    pub fn stand(&mut self, q: At, v: Option<usize>) {
        self.board.who[q] = v.map_or(NOBODY, |v| v as u8);
    }

    /// Whether nobody can get onto `q`, even if nobody stands there: something that stays on the stage is in the way.
    pub fn shut(&self, q: At) -> bool {
        self.stood.shut.has(q)
    }

    /// The same for `v`, whom something may stop that lets the other side pass.
    pub fn shut_to(&self, q: At, v: usize) -> bool {
        self.shut(q) || self.stood.to[usize::from(self.field.side[v])].has(q)
    }

    /// Whether somebody could be put on `q`, whoever it is.
    pub fn free(&self, q: At) -> bool {
        self.board.who[q] == NOBODY && !self.shut(q) && !self.stood.to.iter().any(|to| to.has(q))
    }

    /// The square one step from `q` towards `dir`, if there is floor or a bridge and no fence between them.
    pub fn step(&self, q: At, dir: Dir) -> Option<At> {
        self.field.stage.step(q, dir).filter(|&t| !self.parted(q, t))
    }

    /// Whether something that stays on the stage keeps everybody and everything from getting from `a` to `b`.
    pub fn parted(&self, a: At, b: At) -> bool {
        self.stood.fences.iter().any(|f| f.has(a) != f.has(b))
    }

    /// The free squares within `r` squares of `q`, without itself.
    pub fn spots(&self, q: At, r: u8) -> Squares {
        let there = |&t: &At| t != q && self.dist(q, t) <= r && self.free(t) && !self.parted(q, t);
        (0..self.field.stage.n()).filter(there).collect()
    }

    /// All squares within `r` squares of `q`, itself too, whoever or whatever is there.
    pub fn round_about(&self, q: At, r: u8) -> Squares {
        if r <= 4 {
            return self.field.within(q, r);
        }
        (0..self.field.stage.n()).filter(|&t| self.dist(q, t) <= r).collect()
    }

    /// The free square next to `q` that is nearest to `from`.
    pub fn beside(&self, q: At, from: At) -> Option<At> {
        best_of(self.spots(q, 1), |t| {
            -f64::from(self.dist(t, from)) - 0.1 * self.straight(t, from)
        })
    }

    /// The square one step from `v` towards `dir`, if there is floor or a bridge.
    pub fn ahead(&self, v: usize, dir: Dir) -> Option<At> {
        self.step(self.at(v), dir)
    }

    /// The squares in a row from `from` towards `dir`, without `from`.
    pub fn row(&self, from: At, dir: Dir, line: Line) -> Row {
        let mut row = Row::new();
        let mut last = 0;
        for &(q, i) in self.field.stage.ray(from, dir) {
            if i > line.len || line.floor && i > last + 1 || self.parted(from, q) {
                break;
            }
            row.push(q);
            last = i;
        }
        row
    }

    /// The next square on the shortest way over the floor from `from` to the nearest of `to`, for something that walks
    /// by itself: round everything that nobody gets onto, and round `avoid`. Of ways as short, the one that keeps
    /// nearest to it. None when it is there already, or when no way leads there.
    pub fn next_on_way(&self, from: At, to: Squares, avoid: Squares) -> Option<At> {
        let mut steps = [FAR; SQUARES];
        let mut line = List::<SQUARES>::new();
        for q in to {
            steps[q] = 0;
            line.push(q);
        }
        let mut i = 0;
        while let Some(s) = line.get(i) {
            i += 1;
            for t in Dir::ALL.into_iter().filter_map(|dir| self.step(s, dir)) {
                if steps[t] == FAR && (t == from || !self.shut(t) && !avoid.has(t)) {
                    steps[t] = steps[s] + 1;
                    line.push(t);
                }
            }
        }
        let left = steps[from];
        let next = Dir::ALL.into_iter().filter_map(|dir| self.step(from, dir));
        let next = next.filter(|&t| left != FAR && steps[t] < left);
        let far = |t: At| to.map(|q| self.straight(t, q)).fold(f64::INFINITY, f64::min);
        best_of(next, |t| -far(t))
    }

    // ---- time

    /// How many turns a round has: one of everybody still in the fight.
    pub fn round(&self) -> u16 {
        self.living().len().max(2) as u16
    }

    /// The turn that comes `n` rounds after this one.
    pub fn rounds(&self, n: u16) -> u16 {
        self.now.sn + n * self.round()
    }
}
