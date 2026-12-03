//! The electronic fighters' sheets: SYNTH and TURNTABLES. Neither has a Voice Engine 2 instrument, so their written
//! notes are plain notes in the voices they have, and their ways of playing are the ones made of notes: a short
//! note, the octave under, a chord under a tune note, a note struck again and again.
//!
//! The synth keeps what it is known by: under the other fighter's tune it plays the chord as an arpeggio, and each
//! written note has the waveform of its level (sine, square, saw), as its own notes had. The turntables play stabs,
//! one for a tune note and a chord of them under the other fighter's tune; the scratches stay the decks' own (they
//! are the floor's motion).

use super::super::fight_map::Reads;
use super::Fits::{LongTune, Peak, PhraseEnd, PhraseStart, Short};
use super::{Backing, Idiom, Way, on};

/// Both electronic fighters' sheets.
pub(super) static SHEETS: &[&Idiom] = &[&SYNTH, &TURNTABLES];

static SYNTH: Idiom = Idiom {
    name: "SYNTH",
    tune: (67, 81),
    top: 89,
    centre: 74,
    backing: Backing::Arp,
    back: (55, 72),
    fastest: 0.05,
    breath: None,
    light: &[on(Way::Staccato, Short)],
    middle: &[on(Way::Octave, PhraseStart), on(Way::Roll, Peak)],
    heavy: &[on(Way::Trem, LongTune), on(Way::Octave, PhraseEnd)],
    heavy_hit: &[Way::Octave, Way::Roll],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["plug"],
        lights: &[],
        // LFO's wobble is on the bass; WHITE NOISE's blast lies under the part
        moves: &[("LFO", 0.0), ("SAWTOOTH", 0.0), ("WHITE NOISE", 0.8)],
        sounds: &[],
        // SAWTOOTH is the synth's own for the four beats its arms lash: the sweep, and a supersaw stab on every cut
        beats: &[("lash", 4.0)],
    },
    aside: &[],
};

static TURNTABLES: Idiom = Idiom {
    name: "TURNTABLES",
    tune: (57, 76),
    top: 84,
    centre: 65,
    backing: Backing::Chords {
        voices: 3,
        spread_ms: 0,
        strum: false,
        under: 0,
    },
    back: (48, 67),
    fastest: 0.06,
    breath: None,
    // a stab is short: every tune note that has air after it is cut
    light: &[on(Way::Staccato, Short)],
    middle: &[on(Way::Roll, PhraseStart), on(Way::Octave, Peak)],
    // the crossfader chops a held stab
    heavy: &[on(Way::Trem, LongTune), on(Way::Roll, PhraseEnd)],
    heavy_hit: &[Way::Octave, Way::Roll],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["scratch"],
        lights: &[],
        // SCRATCH is a scribble; REWIND a backspin; BASS DROP's whoosh leads to its drop
        moves: &[("SCRATCH", 0.4), ("REWIND", 0.8), ("BASS DROP", 0.0)],
        sounds: &[("slam", 0.8)],
        beats: &[],
    },
    aside: &[],
};
