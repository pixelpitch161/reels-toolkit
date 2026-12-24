//! The fighters, a file each: its kit, its four moves, and what those leave on the stage.
//!
//! Nobody's move does what somebody else's does (`docs/studio/stage-dive/moves.csv`). A fighter's file holds
//! - its [`Kit`]: names, texts, and how far it walks and reaches;
//! - its [`Moves`]: a function for every move ([`Act`]), how it walks before one, and what goes along on its way;
//! - its `Own`: everything that a move of it leaves on the stage, with what that does later ([`Lasts`]).
//!
//! Shares are parts of an average hit, and `me` is the fighter who plays the move. A hit, a push or a sign does nothing to
//! somebody who is out, so the moves only ask about that where it changes something else.

use crate::kit::{Kit, Slot};
use crate::kits::OLD;
use crate::lasting::Lasts;
use crate::list::Squares;
use crate::moves::{Act, Aim};
use crate::stage::At;
use crate::state::{Fight, Heads, Row};

/// What every fighter's file needs.
#[allow(unused_imports)]
mod prelude {
    pub(super) use super::{Moves, Own as All, Walk};
    pub(super) use crate::kit::{Kit, Move, Size, Slot};
    pub(super) use crate::lasting::{Blow, Floor, It, Lasts, Limits, Say, Span, Takes, say};
    pub(super) use crate::list::{List, Squares, best_of};
    pub(super) use crate::moves::{Act, Aim, always};
    pub(super) use crate::record::{Cause, Guard, How, Sign, Way, What};
    pub(super) use crate::stage::{At, Dir};
    pub(super) use crate::state::{FAR, Fight, HEADS, Heads, Line, Row, SQUARES};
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

/// What happens on every step of a walk that is a part of the move itself: `me`, aiming at `aim`, got from one square to the
/// next.
pub(crate) type Along = fn(&mut Fight, usize, Aim, At, At);

/// The ways `me` can go before a move, with so many steps at most, where those are not simply the shortest ones to every
/// square: each ends where it plays the move.
pub(crate) type Ways = fn(&Fight, usize, u8) -> Vec<Row>;

/// The four moves of a fighter.
pub(crate) struct Moves {
    /// What they do, in the order of [`Slot::ALL`].
    pub acts: [Act; 4],
    /// How it walks before each.
    pub walks: [Walk; 4],
    /// The ways it goes before each, where it has its own.
    pub ways: [Option<Ways>; 4],
    /// What goes along on that walk. Such a move is aimed before the walk, not after it.
    pub along: [Option<Along>; 4],
    /// How many beats before the big one a move begins, when it has walked so many squares first: by then it has to have
    /// arrived.
    pub lead: fn(Slot, u8) -> f64,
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

#[cfg(test)]
pub(crate) mod testing;

/// Everybody's files.
macro_rules! fighters {
    ($($file:ident $name:ident,)*) => {
        $(mod $file;)*

        /// What some fighter's move leaves on the stage.
        #[derive(Clone, Copy, Debug)]
        pub(crate) enum Own {
            $($name($file::Own),)*
        }

        impl Own {
            /// What it does.
            pub fn lasts(&self) -> &dyn Lasts {
                match self {
                    $(Own::$name(own) => own,)*
                }
            }
        }

        $(impl From<$file::Own> for Own {
            fn from(own: $file::Own) -> Own {
                Own::$name(own)
            }
        })*

        /// Every fighter that has Stage Dive moves, in the roster's order of families.
        pub static KITS: [Kit; 49] = rebuilt([$($file::KIT),*], [$($file::MOVES.is_some()),*]);

        static MOVES: [Option<Moves>; 49] = [$($file::MOVES),*];
    };
}

fighters! {
    trumpet Trumpet,
    cornet Cornet,
    flugelhorn Flugelhorn,
    bass_trumpet BassTrumpet,
    mellophone Mellophone,
    french_horn FrenchHorn,
    trombone Trombone,
    tuba Tuba,
    euphonium Euphonium,
    baritone_horn BaritoneHorn,
    sousaphone Sousaphone,
    ophicleide Ophicleide,
    flute Flute,
    piccolo Piccolo,
    clarinet Clarinet,
    bass_clarinet BassClarinet,
    contrabass_clarinet ContrabassClarinet,
    oboe Oboe,
    english_horn EnglishHorn,
    bassoon Bassoon,
    contrabassoon Contrabassoon,
    bagpipes Bagpipes,
    soprano_sax SopranoSax,
    alto_sax AltoSax,
    tenor_sax TenorSax,
    bari_sax BariSax,
    bass_sax BassSax,
    soprillo_sax SoprilloSax,
    sub_contrabass_sax SubContrabassSax,
    violin Violin,
    viola Viola,
    cello Cello,
    contrabass Contrabass,
    octobass Octobass,
    harp Harp,
    ukulele Ukulele,
    acoustic_guitar AcousticGuitar,
    electric_guitar ElectricGuitar,
    bass_guitar BassGuitar,
    drums Drums,
    snare_drum SnareDrum,
    bass_drum BassDrum,
    timpani Timpani,
    marimba Marimba,
    piano Piano,
    organ Organ,
    accordion Accordion,
    synth Synth,
    turntables Turntables,
}

/// The kits of those who have their new moves, and the old ones of the others.
const fn rebuilt(new: [Kit; 49], has: [bool; 49]) -> [Kit; 49] {
    let (mut all, mut i) = (OLD, 0);
    while i < all.len() {
        if has[i] {
            all[i] = new[i];
        }
        i += 1;
    }
    all
}

/// Whether a fighter has its new moves, by its roster key: those tell the picture of all they do themselves.
pub fn has_new_moves(key: &str) -> bool {
    moves(key).is_some()
}

/// The moves of a fighter by its roster key, if it has its new ones.
pub(crate) fn moves(key: &str) -> Option<&'static Moves> {
    let place = KITS.iter().position(|k| k.key == key)?;
    MOVES[place].as_ref()
}

impl Fight {
    /// How `me` walks before its move in `slot`.
    pub fn walk_before(&self, me: usize, slot: Slot) -> Walk {
        match self.field.moves[me] {
            Some(moves) => moves.walks[slot as usize],
            None if self.still(me, slot) => Walk::STILL,
            None => Walk::USUAL,
        }
    }

    /// The ways `me` goes before its move in `slot`, if it has its own.
    pub fn own_ways(&self, me: usize, slot: Slot) -> Option<Ways> {
        self.field.moves[me]?.ways[slot as usize]
    }

    /// What goes along when `me` walks before its move in `slot`.
    pub fn goes_along(&self, me: usize, slot: Slot) -> Option<Along> {
        self.field.moves[me]?.along[slot as usize]
    }

    /// `me` hits every foe on any of `squares`, the nearest first: once each, unless something that stays on the stage says
    /// more ([`Lasts::times`]). Whom.
    pub fn hit_on(&mut self, me: usize, squares: Squares, share: f64) -> Heads {
        let foes = self.foes_on(me, squares);
        for foe in foes {
            for _ in 0..self.times(foe, squares) {
                self.hit(me, foe, share);
            }
        }
        foes
    }
}
