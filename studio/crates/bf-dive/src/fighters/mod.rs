//! The fighters, a file each: its kit, its four moves, and what those leave on the stage.
//!
//! Nobody's move does what somebody else's does (`docs/studio/stage-dive/moves.csv`). A fighter's file holds
//! - its [`Kit`]: names, texts, and how far it walks and reaches;
//! - its [`Moves`]: a function for every move ([`Act`]), how it walks before one, and what goes along on its way;
//! - its `Own`: everything that a move of it leaves on the stage, with what that does later ([`Lasts`]).
//!
//! Shares are parts of an average hit, and `me` is the fighter who plays the move. A hit or a push does nothing to
//! somebody who is out, so the moves only ask about that where it changes something else.

use crate::kit::{Kit, kit_at};
use crate::lasting::Lasts;
use crate::list::Squares;
use crate::moves::Moves;
use crate::state::{Fight, Heads};

/// What every fighter's file needs.
mod prelude {
    pub(super) use super::Own as All;
    pub(super) use crate::kit::{Kit, Move, Size, Slot};
    pub(super) use crate::lasting::{Blow, Floor, It, Lasts, Limits, Say, Span, Takes, say};
    pub(super) use crate::list::{List, Squares, best_of};
    pub(super) use crate::moves::{Act, Aim, Moves, Walk, always};
    pub(super) use crate::record::{Cause, How, Way, What};
    pub(super) use crate::stage::{At, Dir};
    pub(super) use crate::state::{FAR, Fight, HEADS, Heads, Line, Row, SQUARES};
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

        /// Every fighter that has Stage Dive moves, in the roster's order of families; the Mic and the ten
        /// fighters of December 22 stand behind the others.
        pub static KITS: [Kit; 60] = [$($file::KIT),*];

        /// Their moves, in the same order.
        static MOVES: [Moves; 60] = [$($file::MOVES),*];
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
    voice Voice,
    bass_recorder BassRecorder,
    contra_alto_clarinet ContraAltoClarinet,
    cimbasso Cimbasso,
    bass_flute BassFlute,
    bass_trombone BassTrombone,
    alto_clarinet AltoClarinet,
    sarrusophone Sarrusophone,
    glockenspiel Glockenspiel,
    bass_oboe BassOboe,
    vibraphone Vibraphone,
}

/// The moves of a fighter that has a kit here, by its roster key.
pub(crate) fn moves(key: &str) -> &'static Moves {
    let place = kit_at(key).unwrap_or_else(|| panic!("{key} is a fighter with moves"));
    &MOVES[place]
}

impl Fight {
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
