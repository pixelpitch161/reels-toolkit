//! Composer 2, stage 4 (the plucked strings and the keyboards): ACOUSTIC, ELECTRIC, BASS GUITAR, UKULELE, HARP,
//! PIANO, ORGAN and ACCORDION are written by the new composer under the Composed arrangement, and all but the bass
//! guitar play chords under the other fighter's tune. Each one's fight here is simulated, built whole and held to
//! the rules of the pilot (`written/mod.rs`).

mod written;

written::fights! {
    acoustic: "ACOUSTIC" v "VIOLIN",
    electric: "ELECTRIC" v "BASS GUITAR",
    bass_guitar: "BASS GUITAR" v "ELECTRIC",
    ukulele: "UKULELE" v "HARP",
    harp: "HARP" v "FLUTE",
    piano: "PIANO" v "TRUMPET",
    organ: "ORGAN" v "PIANO",
    accordion: "ACCORDION" v "CLARINET",
}
