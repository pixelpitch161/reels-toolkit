//! A file for every fighter: how its four moves look.

/// What every file of drawings needs.
mod prelude {
    pub use bf_core::dmath;
    pub use bf_dive::kit::Slot;
    pub use bf_picture::boxlook::{Ball, Solid};
    pub use bf_picture::camera::V3;
    pub use bf_picture::dive::air::P3;
    pub use bf_picture::dive::cue::{Dir, Sq};
    pub use bf_picture::dive::fx::{
        Fx, MID, Place, Tool, WHITE, along, along_path, angle, behind, bump, dist, ei, eo, lerp, polar, seg, up,
    };
    pub use bf_picture::dive::geo::Geo;
    pub use bf_picture::dive::moves::{Art, Body, Played, Scene, Stay, Told};
    pub use bf_picture::dive::pen::{INK, mix};

    pub use crate::shapes::*;
}

use bf_picture::dive::moves::Art;

/// Everybody's files, and the roster keys they are for.
macro_rules! fighters {
    ($($file:ident $key:literal,)*) => {
        $(mod $file;)*

        /// The drawings of the fighter with the roster key `key`, if it has some.
        pub fn art(key: &str) -> Option<&'static Art> {
            match key {
                $($key => Some(&$file::ART),)*
                _ => None,
            }
        }
    };
}

fighters! {
    trumpet "TRUMPET",
    cornet "CORNET",
    flugelhorn "FLUGELHORN",
    bass_trumpet "BASS TRUMPET",
    mellophone "MELLOPHONE",
    french_horn "HORN",
    trombone "TROMBONE",
    tuba "TUBA",
    euphonium "EUPHONIUM",
    baritone_horn "BARITONE HORN",
    sousaphone "SOUSAPHONE",
    ophicleide "OPHICLEIDE",
    flute "FLUTE",
    piccolo "PICCOLO",
    clarinet "CLARINET",
    bass_clarinet "BASS CLARINET",
    contrabass_clarinet "CONTRABASS CLARINET",
    oboe "OBOE",
    english_horn "ENGLISH HORN",
    bassoon "BASSOON",
    contrabassoon "CONTRABASSOON",
    bagpipes "BAGPIPES",
    soprano_sax "SOPRANO SAX",
    alto_sax "ALTO SAX",
    tenor_sax "TENOR SAX",
    bari_sax "BARI SAX",
    bass_sax "BASS SAX",
    soprillo_sax "SOPRILLO SAX",
    sub_contrabass_sax "SUB-CONTRABASS SAX",
    violin "VIOLIN",
    viola "VIOLA",
    cello "CELLO",
    contrabass "CONTRABASS",
    octobass "OCTOBASS",
    harp "HARP",
    ukulele "UKULELE",
    acoustic_guitar "ACOUSTIC",
    electric_guitar "ELECTRIC",
    bass_guitar "BASS GUITAR",
    drums "DRUMS",
    snare_drum "SNARE DRUM",
    bass_drum "BASS DRUM",
    timpani "TIMPANI",
    marimba "MARIMBA",
    piano "PIANO",
    organ "ORGAN",
    accordion "ACCORDION",
    synth "SYNTH",
    turntables "TURNTABLES",
    voice "VOICE",
    bass_recorder "BASS RECORDER",
    contra_alto_clarinet "CONTRA-ALTO CLARINET",
    cimbasso "CIMBASSO",
    bass_flute "BASS FLUTE",
    bass_trombone "BASS TROMBONE",
    alto_clarinet "ALTO CLARINET",
    sarrusophone "SARRUSOPHONE",
    glockenspiel "GLOCKENSPIEL",
    bass_oboe "BASS OBOE",
    vibraphone "VIBRAPHONE",
}
