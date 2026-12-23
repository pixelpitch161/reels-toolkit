//! Composer 2, stage 5 (the struck and the electronic fighters): MARIMBA, GLOCKENSPIEL, VIBRAPHONE, TIMPANI, DRUMS,
//! SNARE DRUM, BASS DRUM, SYNTH and TURNTABLES are written by the new composer under the Composed arrangement. The drums groove under the
//! other fighter's tune and play phrases of strokes on their own turns, at the levels their own voices give the
//! strokes; the synth backs with an arpeggio. Each one's fight here is simulated, built whole and held to the rules
//! of the pilot (`written/mod.rs`).

mod written;

written::fights! {
    marimba: "MARIMBA" v "TIMPANI",
    glockenspiel: "GLOCKENSPIEL" v "TUBA",
    timpani: "TIMPANI" v "MARIMBA",
    vibraphone: "VIBRAPHONE" v "MARIMBA",
    drums: "DRUMS" v "SNARE DRUM",
    snare_drum: "SNARE DRUM" v "BASS DRUM",
    bass_drum: "BASS DRUM" v "TUBA",
    synth: "SYNTH" v "ELECTRIC",
    turntables: "TURNTABLES" v "DRUMS",
}
