//! The keyboards' sheets: PIANO and ORGAN against "The piano's techniques" and "The organ's techniques" of the
//! playing guide, and ACCORDION against the reeds' rows it has and its own.
//!
//! A piano has its hammers and three pedals: the tune's long notes ring under the sustain pedal, its quiet colours
//! are the soft pedal and a hand on the strings, and its showy ways are the chord rolled under a note, the octave
//! and the string plucked inside. An organ's colour is its registration, which grows with the fight from the
//! flutes to the chorus; its showy ways are the reed stops and the octave coupler. An accordion's are its
//! registers, from two reeds to the master, and the bellows shake. Under the other fighter's tune all three play
//! the chord in the style's rhythm.

use bf_sound::voice::engine2::play::{Mute, Register, Technique};

use super::super::fight_map::Reads;
use super::Fits::{self, Joined, LongBacking, LongTune, Peak, PhraseEnd, PhraseStart, Short};
use super::{Backing, Idiom, Set, Way, on, only};

/// Every keyboard's sheet.
pub(super) static SHEETS: &[&Idiom] = &[&PIANO, &ORGAN, &ACCORDION];

/// A keyboard's chord: three notes under the hands at once.
const HANDS: Backing = Backing::Chords {
    voices: 3,
    spread_ms: 0,
    strum: false,
};

static PIANO: Idiom = Idiom {
    name: "PIANO",
    tune: (60, 81),
    top: 96,
    centre: 71,
    backing: HANDS,
    back: (45, 64),
    fastest: 0.05,
    breath: None,
    light: &[
        // a phrase's last note dies under a half pedal; the other long notes ring on to the next
        on(Way::Pedal(0.5), PhraseEnd),
        on(Way::Pedal(1.0), LongTune),
        on(Way::Staccato, Short),
        // the chords are held by the middle pedal: nothing rings along
        on(Way::Sostenuto, Fits::Backing),
        only(Way::Soft, Fits::Tune),
        only(Way::Mute(Mute::Muted), Fits::Tune),
    ],
    middle: &[
        on(Way::Roll, PhraseStart),
        on(Way::Tech(Technique::Plucked), Short),
        on(Way::Chime, PhraseEnd),
    ],
    heavy: &[
        on(Way::Octave, LongTune),
        on(Way::Roll, Peak),
        // the dampers land hard
        on(Way::Stop, Short),
    ],
    heavy_hit: &[Way::Octave, Way::Roll],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["key"],
        lights: &["roll"],
        // SUSTAIN rings under the part; the glissando is a beat long; 88 KEYS is the cluster and the run down
        moves: &[("SUSTAIN", 0.0), ("GLISSANDO", 0.5), ("88 KEYS", 1.6)],
        sounds: &[],
        beats: &[],
    },
    aside: &[],
};

static ORGAN: Idiom = Idiom {
    name: "ORGAN",
    tune: (55, 74),
    top: 84,
    centre: 64,
    backing: HANDS,
    back: (43, 62),
    fastest: 0.07,
    breath: None,
    light: &[
        on(Way::Stops(Set::Flutes), Fits::Tune),
        on(Way::Stops(Set::Soft), Fits::Backing),
        only(Way::Stops(Set::Strings), Fits::Tune),
        only(Way::Stops(Set::Soft), Fits::Tune),
        on(Way::Swell, LongTune),
        on(Way::Box, LongBacking),
        // the tremulant
        on(Way::Vibrato(8.0), LongTune),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Stops(Set::Principal), Fits::Tune),
        on(Way::Stops(Set::Flutes), Fits::Backing),
        on(Way::Stops(Set::Trumpet), PhraseStart),
        on(Way::Coupler, Peak),
    ],
    heavy: &[
        on(Way::Stops(Set::Chorus), Fits::Tune),
        on(Way::Stops(Set::Principal), Fits::Backing),
        on(Way::Stops(Set::Full), LongTune),
        on(Way::Stops(Set::Oboe), PhraseEnd),
    ],
    heavy_hit: &[Way::Stops(Set::Full), Way::Coupler],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["pipe"],
        lights: &["line"],
        // CATHEDRAL's held chord and PULL ALL STOPS' climb are two beats; TOCCATA is its run, then the stomp
        moves: &[("CATHEDRAL", 1.0), ("PULL ALL STOPS", 1.0), ("TOCCATA", 1.6)],
        sounds: &[("slam", 0.8)],
        beats: &[],
    },
    aside: &[],
};

static ACCORDION: Idiom = Idiom {
    name: "ACCORDION",
    tune: (64, 81),
    top: 89,
    centre: 72,
    backing: HANDS,
    back: (52, 69),
    fastest: 0.06,
    // the bellows turn without a rest
    breath: None,
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongTune),
        on(Way::Stop, Short),
        // the bellows' wobble
        on(Way::Vibrato(20.0), LongTune),
        on(Way::Reg(Register::Two), Fits::Tune),
        only(Way::Reg(Register::One), Fits::Tune),
        // the left hand's chord buttons
        on(Way::Reg(Register::Chord), Fits::Backing),
    ],
    middle: &[
        on(Way::Reg(Register::Musette), Fits::Tune),
        on(Way::Sforzando, PhraseStart),
        // the bellows shake
        on(Way::Tech(Technique::Tremolo), LongTune),
        on(Way::Bend(-40.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Reg(Register::Master), Fits::Tune),
        on(Way::Octave, Peak),
        on(Way::Bend(-60.0), LongTune),
    ],
    heavy_hit: &[Way::Tech(Technique::Tremolo), Way::Reg(Register::Master)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["bite"],
        lights: &["bite"],
        moves: &[("POLKA", 0.0), ("SQUEEZEBOX", 0.5), ("FULL BELLOWS", 0.0)],
        // FULL BELLOWS: the blast of every reed
        sounds: &[("clamp_snap", 0.8)],
        // and the beat-long inhale before it
        beats: &[("clamp", 1.0)],
    },
    aside: &[(
        "AirTone",
        "special moves only: the air button sounds the bellows alone, with no reed and no note",
    )],
};
