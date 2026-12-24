//! The keyboards' sheets: PIANO and ORGAN against "The piano's techniques" and "The organ's techniques" of the
//! playing guide, and ACCORDION against the reeds' rows it has and its own.
//!
//! A piano has its hammers and three pedals: the tune's long notes ring under the sustain pedal, its quiet colour is
//! the soft pedal, and its showy ways are the chord rolled under a note and the octave. An organ plays on the
//! church organ Aedan picked (the grand chorus, O8) and nothing else; its ways are the swell box and the octave
//! couplers. An accordion's are its registers, from two reeds to the master, and the bellows shake. Under the other
//! fighter's tune all three play the chord in the style's rhythm.
//!
//! Aedan, 2026-12-03, on the stage 4 page: "I'd like the Organ to only play with the Church Organ sound and any
//! techniques related to it. Its other techniques don't sound like an organ. Same goes for Piano, don't have it
//! play the notes plucked inside the piano." So the organ's other sets of stops, its crescendo (which brings the
//! stops in one by one) and its tremulant are set aside, and so is every way of playing a piano with a hand inside
//! it: the plucked string, the harmonic and the hand-muted string.

use bf_sound::voice::engine2::play::{Register, Technique};

use super::super::fight_map::Reads;
use super::Fits::{self, Joined, LongBacking, LongTune, Peak, PhraseEnd, PhraseStart, Short};
use super::{Backing, Idiom, Way, on, only};

/// Every keyboard's sheet.
pub(super) static SHEETS: &[&Idiom] = &[&PIANO, &ORGAN, &ACCORDION];

/// A keyboard's chord: three notes under the hands at once.
const HANDS: Backing = Backing::Chords {
    voices: 3,
    spread_ms: 0,
    strum: false,
    under: 0,
};

static PIANO: Idiom = Idiom {
    name: "PIANO",
    tune: (60, 81),
    top: 96,
    centre: 71,
    // its chords sit 2 dB further under (Aedan, 2026-12-03: the chords were too loud and the single notes too
    // quiet): three low strings struck together and held ring heavier than one note of the tune
    backing: Backing::Chords {
        voices: 3,
        spread_ms: 0,
        strum: false,
        under: 2,
    },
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
    ],
    middle: &[on(Way::Roll, PhraseStart), on(Way::Octave, Peak)],
    heavy: &[
        on(Way::Octave, LongTune),
        on(Way::Roll, PhraseEnd),
        // the dampers land hard
        on(Way::Stop, Short),
    ],
    heavy_hit: &[Way::Octave, Way::Roll],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["key"],
        lights: &["roll"],
        // SUSTAIN rings under the part; the glissando is a beat long; 88 KEYS is the cluster and the run down. The second
        // form brings a tune of its own and plays nothing else (`fighters/piano/sound/form2.rs`): from the moment its teeth
        // unfold it is written nothing, for as long as a fight can be
        moves: &[
            ("SUSTAIN", 0.0),
            ("GLISSANDO", 0.5),
            ("88 KEYS", 1.6),
            ("CHOPSTICKS", 8.0),
            ("INSIDE JOB", 6.0),
            ("RIGHT NOTE", 8.0),
        ],
        sounds: &[],
        beats: &[("pn_open", 400.0)],
    },
    aside: &[
        (
            "Plucked",
            "left out (Aedan, 2026-12-03): a string plucked inside the piano does not sound like a piano",
        ),
        (
            "Harmonic",
            "left out with the plucked string: a finger on the string inside the piano",
        ),
        (
            "Mute Muted",
            "left out with the plucked string: a hand on the strings inside the piano",
        ),
    ],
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
        // the swell box opens through a long note of the tune and through a held chord under the other's
        on(Way::Box, LongTune),
        on(Way::Box, LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[on(Way::Coupler, Peak), on(Way::Octave, PhraseStart)],
    heavy: &[on(Way::Octave, LongTune), on(Way::Coupler, PhraseEnd)],
    // both couplers at once
    heavy_hit: &[Way::Coupler, Way::Octave],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["pipe"],
        lights: &["line"],
        // CATHEDRAL's held chord and PULL ALL STOPS' climb are two beats; TOCCATA is its run, then the stomp
        moves: &[("CATHEDRAL", 1.0), ("PULL ALL STOPS", 1.0), ("TOCCATA", 1.6)],
        sounds: &[("slam", 0.8)],
        beats: &[],
    },
    aside: &[
        (
            "Registration",
            "left out (Aedan, 2026-12-03): the written part keeps to the church organ he picked, the grand chorus; \
             the flutes, the strings and the reed stops do not sound like it",
        ),
        (
            "Crescendo, diminuendo",
            "left out with the other stops: the crescendo brings the stops in one by one, so a note starts on a \
             flute alone",
        ),
        (
            "Vibrato",
            "left out with the other stops: the tremulant belongs to the soft solo stops, not to the full chorus",
        ),
    ],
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
        // form 1's bites; form 2's claps and what it plays on him
        plain_hits: &["bite", "fold", "spring", "tune", "snap"],
        lights: &["bite"],
        // (form 2's specials make the rest of their room as they come, below)
        moves: &[
            ("POLKA", 0.0),
            ("SQUEEZEBOX", 0.5),
            ("FULL BELLOWS", 0.0),
            ("PAPER DOLLS", 1.0),
            ("DOWNSTAIRS", 1.0),
            ("THE BIG SQUEEZE", 1.0),
        ],
        // FULL BELLOWS: the blast of every reed
        sounds: &[("clamp_snap", 0.8)],
        // and the beat-long inhale before it; form 2 plays the lines of a song of its own: a squeeze and the rest of its line,
        // a miss, the tune to the rope that is its last note; the row of dolls, the stairs, the squeeze of the whole video
        beats: &[
            ("clamp", 1.0),
            ("acc_open", 2.0),
            ("acc_clap", 2.0),
            ("acc_miss", 1.5),
            ("acc_play", 5.0),
            ("accb_start", 8.4),
            ("accc_start", 8.4),
            ("accd_start", 13.0),
        ],
    },
    aside: &[(
        "AirTone",
        "special moves only: the air button sounds the bellows alone, with no reed and no note",
    )],
};
