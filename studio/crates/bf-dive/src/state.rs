//! A fight in progress: what never changes in it, what a turn changes, and the questions that the moves, the brains and
//! the turns ask of it.
//!
//! A brain tries every square, move and aim on a copy, so a [`Board`] is small and has nothing on the heap. A copy draws
//! no luck and writes nothing down: only the fight that is really played has a [`Tape`].

use std::cmp::Reverse;
use std::rc::Rc;
use std::sync::Arc;

use crate::fighters::{self, Moves};
use crate::kit::{Kit, Slot};
use crate::lasting::{Stay, Stood};
use crate::list::{List, Squares, best_of};
use crate::moves::{self, Act};
use crate::record::{Guard, Lay};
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
    /// Everyone's four moves, in the order of [`Slot::ALL`].
    pub acts: [[Act; 4]; HEADS],
    /// The same for those who have their new moves: with how they walk before each, and more.
    pub moves: [Option<&'static Moves>; HEADS],
    /// How many squares everyone may still walk after its ability.
    pub runs_on: [u8; HEADS],
    /// How hard everyone hits, 1 the plain strength.
    pub strength: [f64; HEADS],
    /// The health an average hit takes: the numbers in the moves are shares of it.
    pub average: f64,
    /// Always `false` (the old moves still ask for it).
    pub slips: bool,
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
            acts: std::array::from_fn(|i| {
                let key = kits[everyone(i)].key;
                fighters::moves(key).map_or_else(|| moves::acts(key), |m| m.acts)
            }),
            moves: std::array::from_fn(|i| fighters::moves(kits[everyone(i)].key)),
            runs_on: std::array::from_fn(|i| moves::runs_on(kits[everyone(i)].key)),
            strength: std::array::from_fn(|i| strengths[everyone(i)]),
            average: 100.0 * setup.pace,
            slips: false,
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

/// The attack that a shield already stops: it holds for all of its hits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    /// The turn of the attack.
    pub sn: u16,
    /// Whose attack.
    pub by: u8,
    /// What the shield does with it.
    pub guard: Guard,
}

/// Something that somebody else keeps up until its own next turn is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Kept {
    /// Who.
    pub by: u8,
    /// The turn it was put up in.
    pub sn: u16,
}

/// A cable to somebody whom half of every hit hurts too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cable {
    /// The other end.
    pub to: u8,
    /// Who plugged it in, and when.
    pub kept: Kept,
}

/// What a fighter has left, what it is under, and what it remembers.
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

    /// The hits it took in the whole fight.
    pub taken: u16,
    /// The hits it took since its last turn.
    pub since: u16,
    /// How far its ability has built up: notes of the chord, hornets, organ stops.
    pub built: u8,
    /// The Valve combo: on whom, and how many taps.
    pub combo: Option<(u8, u8)>,

    /// Whether it has hit somebody with its move on this turn.
    pub hit: bool,
    /// How much harder this turn's hits are (1: not at all).
    pub strong: f64,
    /// How much harder its next turn's hits will be (1: not at all).
    pub next: f64,
    /// Whether that waits for a turn on which it hits somebody.
    pub strong_waits: bool,
    /// What is left of its hits while it is out of tune, muted or blinded (1: everything).
    pub weak: f64,
    /// For how many more turns, where it is more than one.
    pub weak_for: u8,
    /// Whether that only counts the turns on which it hits somebody.
    pub weak_waits: bool,
    /// Shrunk to half its strength for so many turns.
    pub small: u8,
    /// Red-hot, half again as strong, for so many turns.
    pub hot: u8,
    /// Grown to record size for so many turns.
    pub record: u8,

    /// The shield that is up.
    pub shield: Option<Guard>,
    /// The attack its last shield stops.
    pub held: Option<Held>,
    /// What its bell swallowed: half of it comes back with its next hits.
    pub bank: f64,
    /// Whether that has come back this turn.
    pub paid: bool,
    /// Who holds arches over it: every hit does half.
    pub arch: Option<u8>,
    /// Who keeps it in fog: no hit from further than one square.
    pub fog: Option<u8>,
    /// Folded shut: nothing hurts it.
    pub shut: bool,
    /// Dug in: nothing moves it.
    pub dug: bool,
    /// Whom it holds in its arms: half of every hit on it goes there.
    pub hug: Option<u8>,
    /// It hits whoever comes next to it.
    pub skank: bool,

    /// Burning for so many turns.
    pub burn: u8,
    /// How much a turn of that costs.
    pub burn_cost: f64,
    /// How much its poison costs every turn.
    pub poison: f64,
    /// Whose poison that is.
    pub poison_by: u8,
    /// Under a satellite for so many turns.
    pub sat: u8,
    /// How much a turn of that costs.
    pub sat_cost: f64,
    /// Whom its own queen stings, every turn.
    pub queen: Option<u8>,
    /// How much a sting costs.
    pub queen_cost: f64,
    /// What every step costs it on its next turn.
    pub shiver: f64,

    /// It misses its next turn.
    pub freeze: bool,
    /// It can't walk for so many turns.
    pub stuck: u8,
    /// Who holds it so that it can't: it is free when that one goes out.
    pub held_by: Option<u8>,
    /// One step at most on its next turn.
    pub slow: bool,
    /// Under a hat: it can't hit on its next turn.
    pub hat: bool,
    /// Whom it runs from on its next turn.
    pub scared: Option<u8>,
    /// No special while this is 2 or more; it counts down with its turns.
    pub mute: u8,

    /// In whose spotlight it stands: everybody hits it half again as hard.
    pub mark: Option<Kept>,
    /// Its end of a cable.
    pub cable: Option<Cable>,
    /// Every hit of its side lands twice; the turn that began in.
    pub flam: Option<u16>,
    /// What its side's hits took off everybody since it put its pedal down.
    pub rings: Option<[u16; HEADS]>,
}

impl Fighter {
    /// A fresh one on `at`.
    const fn on(at: u8) -> Fighter {
        Fighter {
            hp: HEALTH,
            at,
            also: Squares::NONE,
            away: false,
            taken: 0,
            since: 0,
            built: 0,
            combo: None,
            hit: false,
            strong: 1.0,
            next: 1.0,
            strong_waits: false,
            weak: 1.0,
            weak_for: 0,
            weak_waits: false,
            small: 0,
            hot: 0,
            record: 0,
            shield: None,
            held: None,
            bank: 0.0,
            paid: false,
            arch: None,
            fog: None,
            shut: false,
            dug: false,
            hug: None,
            skank: false,
            burn: 0,
            burn_cost: 0.0,
            poison: 0.0,
            poison_by: 0,
            sat: 0,
            sat_cost: 0.0,
            queen: None,
            queen_cost: 0.0,
            shiver: 0.0,
            freeze: false,
            stuck: 0,
            held_by: None,
            slow: false,
            hat: false,
            scared: None,
            mute: 0,
            mark: None,
            cable: None,
            flam: None,
            rings: None,
        }
    }
}

/// What lies on a square.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Laid {
    /// What.
    pub what: Lay,
    /// Whose: it only hurts the others.
    pub by: u8,
    /// The turn it is gone in.
    pub until: u16,
}

/// Everything a turn can change, but for what is set up ([`Thing`]).
#[derive(Clone, Copy)]
pub(crate) struct Board {
    /// The fighters.
    pub fighters: [Fighter; HEADS],
    /// Who stands on every square.
    pub who: [u8; SQUARES],
    /// The turn in which the wall on every square is gone.
    pub wall: [u16; SQUARES],
    /// The turn in which the hole in every square is closed.
    pub hole: [u16; SQUARES],
    /// What lies on every square.
    pub laid: [Option<Laid>; SQUARES],
}

/// Something set up that goes off, or goes on, later.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Thing {
    /// What.
    pub kind: ThingKind,
    /// Whose.
    pub by: u8,
    /// How hard it hits, as a share of an average hit.
    pub share: f64,
    /// Its number on the tape.
    pub id: u16,
}

/// What can be set up.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ThingKind {
    /// A plunger that pops off somebody.
    Pop { on: u8 },
    /// A chord round somebody that resolves on it and everyone next to it.
    Chord { on: u8 },
    /// A snake round somebody that squeezes three times, and how often it has.
    Coil { on: u8, squeezed: u8 },
    /// A row (none: the whole stage) that sounds again once turn `until` is over.
    Echo { row: Option<Row>, until: u16 },
    /// A row that hurts whoever is in it after everybody else's turn.
    Beam { row: Row },
    /// The same for whoever is within two squares of its fighter.
    Buzz,
    /// Three by three squares that burst.
    Pool { at: u8 },
    /// Three rows that light up now and get hit later.
    Years { squares: Squares },
    /// A kettle that booms once more.
    Kettle { at: u8, slid: bool },
    /// Hornets that sting whoever starts a turn within two squares.
    Hive { at: u8, until: u16 },
    /// A waterspout that wanders after the nearest foe.
    Spout { at: u8, until: u16 },
    /// Its fighter springs open and throws back whoever is next to it.
    Spring,
}

impl ThingKind {
    /// The fighter it sits on, if it sits on one.
    pub fn on(self) -> Option<usize> {
        match self {
            ThingKind::Pop { on } | ThingKind::Chord { on } | ThingKind::Coil { on, .. } => Some(usize::from(on)),
            _ => None,
        }
    }

    /// Whether it goes off once, at the start of its fighter's next turn.
    pub fn goes_off_at_its_turn(self) -> bool {
        matches!(
            self,
            ThingKind::Pop { .. }
                | ThingKind::Chord { .. }
                | ThingKind::Pool { .. }
                | ThingKind::Years { .. }
                | ThingKind::Kettle { .. }
                | ThingKind::Spring
        )
    }
}

/// Where everybody stood and how much health they had at the start of a turn.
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
    /// How it was one round ago.
    pub before: Snapshot,
    /// The last special the other sides fired that somebody can play after them: whose, and which.
    pub heard: Option<(usize, Slot)>,
    /// Every side's last hit, as a share of an average one (0: none yet).
    pub last_hit: [f64; HEADS],
    /// What the last hit of all took.
    pub number: Option<Number>,
}

/// How a row runs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    len: u8,
    through: bool,
    floor: bool,
}

impl Line {
    /// Through the air for `len` squares: over gaps, up to a wall.
    pub const fn flies(len: u8) -> Line {
        Line {
            len,
            through: false,
            floor: false,
        }
    }

    /// Along the floor for `len` squares: up to a gap or a wall.
    pub const fn runs(len: u8) -> Line {
        Line {
            len,
            through: false,
            floor: true,
        }
    }

    /// Right across the stage, through walls too.
    pub const PIERCES: Line = Line {
        len: FAR,
        through: true,
        floor: false,
    };
}

/// A fight in progress, or a copy of it in somebody's head.
pub(crate) struct Fight {
    /// What never changes.
    pub field: Rc<Field>,
    /// What does.
    pub board: Board,
    /// What is set up, the oldest first.
    pub things: Vec<Thing>,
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
    /// While something is handed on (a bat back, a cable), nothing is handed on from there.
    pub busy: bool,
    /// Luck, time and the log; none in a head.
    pub tape: Option<Box<Tape>>,
    /// The fight as it stood when the one whose move is being played went out over it.
    aside: Option<Box<Aside>>,
}

/// What of a [`Fight`] the rest of a move can't change any more. The move doesn't know that its fighter is out and is
/// played to its end, but only in thought.
struct Aside {
    board: Board,
    things: Vec<Thing>,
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
            fighters: std::array::from_fn(|i| Fighter::on(start(i))),
            who: [NOBODY; SQUARES],
            wall: [0; SQUARES],
            hole: [0; SQUARES],
            laid: [None; SQUARES],
        };
        for i in 0..field.heads {
            board.who[usize::from(board.fighters[i].at)] = i as u8;
        }
        let mut fight = Fight {
            field: Rc::new(field),
            board,
            things: Vec::new(),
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
                start: 0,
                path: Row::new(),
                walks: None,
                through: false,
                halted: false,
                wish: None,
                before: Snapshot {
                    at: [0; HEADS],
                    hp: [0; HEADS],
                },
                heard: None,
                last_hit: [0.0; HEADS],
                number: None,
            },
            last: None,
            busy: false,
            tape: Some(Box::new(tape)),
            aside: None,
        };
        fight.now.before = fight.snapshot();
        fight
    }

    /// A copy to think with.
    pub fn imagined(&self) -> Fight {
        Fight {
            field: Rc::clone(&self.field),
            board: self.board,
            things: self.things.clone(),
            stays: self.stays.clone(),
            stood: self.stood,
            came: self.came,
            now: self.now,
            last: self.last.clone(),
            busy: false,
            tape: None,
            aside: None,
        }
    }

    /// Makes this copy the same as `other` again.
    pub fn think_again(&mut self, other: &Fight) {
        self.board = other.board;
        self.things.clone_from(&other.things);
        self.stays.clone_from(&other.stays);
        (self.stood, self.came) = (other.stood, other.came);
        self.now = other.now;
        self.last.clone_from(&other.last);
        self.busy = false;
        self.aside = None;
    }

    /// The one whose move is being played is out: from here on the move is only played in thought.
    pub fn set_aside(&mut self) {
        if self.aside.is_none() {
            self.aside = Some(Box::new(Aside {
                board: self.board,
                things: self.things.clone(),
                stays: self.stays.clone(),
                stood: self.stood,
                tape: self.tape.take(),
            }));
        }
    }

    /// The move is over: what it only did in thought is forgotten.
    pub fn take_back(&mut self) {
        if let Some(aside) = self.aside.take() {
            (self.board, self.things, self.tape) = (aside.board, aside.things, aside.tape);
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

    /// The one on its side whose turn comes next after its own (itself, when it is alone).
    pub fn next_mate(&self, me: usize) -> usize {
        let heads = self.field.heads;
        (1..=heads)
            .map(|k| (me + k) % heads)
            .find(|&v| self.alive(v) && !self.against(me, v))
            .unwrap_or(me)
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

    /// The mates within `r` squares of `me`, itself too, in line-up order.
    pub fn mates_near(&self, me: usize, r: u8) -> Heads {
        self.mates(me).only(|v| self.apart(me, v) <= r)
    }

    /// The foe with the least health.
    pub fn weakest(&self, me: usize) -> Option<usize> {
        self.foes(me).into_iter().min_by_key(|&v| self.hp(v))
    }

    /// The foes in front of `me`, towards `dir` and an eighth of a circle to either side, within `r` squares.
    pub fn fan(&self, me: usize, dir: Dir, r: u8) -> Heads {
        self.near(me, r).only(|v| self.toward(me, v).apart(dir) <= 1)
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

    /// The foes in the row towards `dir` and the ones beside it, `len` squares far, the nearest first; `both`: the other
    /// way too.
    pub fn in_three_rows(&self, me: usize, dir: Dir, len: u8, both: bool) -> Heads {
        let from = self.at(me);
        self.foes(me)
            .only(|v| self.beside_row(from, self.at(v), dir, len, both))
            .sorted_by(|v| self.dist(from, self.at(v)))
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
        let grown = self.of(v).record > 0;
        self.field.kit[v].reach + u8::from(grown)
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

    /// Whether a wall stands on `q`.
    pub fn walled(&self, q: At) -> bool {
        self.board.wall[q] > self.now.sn
    }

    /// Whether the floor is broken at `q`.
    pub fn broken(&self, q: At) -> bool {
        self.board.hole[q] > self.now.sn
    }

    /// What lies on `q` just now.
    pub fn lies(&self, q: At) -> Option<Laid> {
        self.board.laid[q].filter(|l| l.until > self.now.sn)
    }

    /// Whether nobody can get onto `q`, even if nobody stands there: a wall, a hole, a bumper, or something that stays
    /// on the stage and stands there.
    pub fn shut(&self, q: At) -> bool {
        self.walled(q)
            || self.broken(q)
            || self.stood.shut.has(q)
            || self.lies(q).is_some_and(|l| l.what == Lay::Bumper)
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
            if i > line.len || line.floor && i > last + 1 || !line.through && (self.walled(q) || self.parted(from, q)) {
                break;
            }
            row.push(q);
            last = i;
        }
        row
    }

    /// Whether `q` lies in the row from `from` towards `dir` or in one of the two beside it, at most `len` squares away.
    fn beside_row(&self, from: At, q: At, dir: Dir, len: u8, both: bool) -> bool {
        let (a, b) = (self.field.sq(from), self.field.sq(q));
        let (x, y) = (i32::from(b.c - a.c), i32::from(b.r - a.r));
        let (dx, dy) = (i32::from(dir.dc()), i32::from(dir.dr()));
        let (along, across) = (x * dx + y * dy, x * dy - y * dx);
        // (a diagonal's steps count two each, along it)
        let far = i32::from(len) * if dir.slant() { 2 } else { 1 };
        across.abs() <= 1 && (both || along > 0) && along.abs() <= far
    }

    /// The squares of three rows next to each other from `me` towards `dir`, `len` squares far; `both`: the other way too.
    pub fn three_rows(&self, me: usize, dir: Dir, len: u8, both: bool) -> Squares {
        let from = self.at(me);
        let all = (0..self.field.stage.n()).filter(|&q| q != from && self.beside_row(from, q, dir, len, both));
        all.collect()
    }
}
