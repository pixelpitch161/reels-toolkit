//! The flute sheets: FLUTE, PICCOLO, BASS RECORDER and BASS FLUTE, against the flutes' rows of "The brass and flutes'
//! techniques" of the playing guide.

use bf_sound::voice::engine2::play::Technique;

use super::super::fight_map::Reads;
use super::Fits::{self, Joined, LongBacking, LongTune, Peak, PhraseEnd, PhraseStart, Run, Short};
use super::{Backing, Idiom, Way, on, only};
use Technique::{BackTongue, Breath, Flattement, Flutter, SoftTongue};

/// Why a technique of the guide stays off a flute's written part.
const ASIDE: &[(&str, &str)] = &[
    (
        "Harmonic",
        "special moves only: an overblown lower fingering is hollow and weak, a colour for a move, not a line",
    ),
    (
        "WhistleTone",
        "special moves only: a whistle tone is nearly silent and its pitch wanders; a band covers it",
    ),
    (
        "JetWhistle",
        "special moves only: a jet whistle is a rush of air with no pitch to write",
    ),
    (
        "KeyClick",
        "special moves only: a key click has no tone to carry a written pitch through a band",
    ),
    (
        "AirTone",
        "special moves only: breath with hardly a note cannot carry a tune or a backing line",
    ),
    (
        "Sung",
        "special moves only: a sung second pitch is a note the writer has not checked against the other part",
    ),
    (
        "Slap",
        "special moves only: a tongue ram is a thump under the written pitch, not a note of the line",
    ),
];

/// Every flute sheet.
pub(super) static SHEETS: &[&Idiom] = &[&FLUTE, &PICCOLO, &BASS_RECORDER, &BASS_FLUTE];

static FLUTE: Idiom = Idiom {
    name: "FLUTE",
    tune: (67, 84),
    top: 91,
    centre: 76,
    backing: Backing::Held,
    back: (62, 74),
    fastest: 0.07,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Vibrato(14.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Scoop(-120.0), Peak),
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Glide, Joined),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-400.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["fang"],
        lights: &["strike"],
        moves: &[("FLUTTER TONGUE", 0.5), ("SNAKE DANCE", 0.45), ("PICCOLO", 1.7)],
        sounds: &[],
        beats: &[],
    },
    aside: ASIDE,
};

static PICCOLO: Idiom = Idiom {
    name: "PICCOLO",
    // the piccolo's tune sits in its low and middle octaves: its top is piercing, and stays for its own moves
    tune: (74, 89),
    top: 98,
    centre: 81,
    backing: Backing::Held,
    back: (74, 84),
    fastest: 0.07,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Tongue(BackTongue), Run),
        on(Way::Vibrato(10.0), LongTune),
        on(Way::Scoop(-100.0), Peak),
        on(Way::Fall(-250.0), PhraseEnd),
        on(Way::Doit(150.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Glide, Joined),
        on(Way::Bend(-50.0), LongTune),
        on(Way::Scoop(-120.0), PhraseStart),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-300.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["needle"],
        lights: &["needle"],
        moves: &[("TRILL", 0.45), ("OVER THE BAND", 1.8), ("GLASS SHATTER", 0.6)],
        sounds: &[],
        beats: &[],
    },
    aside: ASIDE,
};

/// Why a technique stays off the recorder's written part: the flutes' reasons, and its own spat "t".
const RECORDER_ASIDE: &[(&str, &str)] = &[
    ASIDE[0],
    ASIDE[1],
    ASIDE[2],
    ASIDE[3],
    ASIDE[4],
    ASIDE[5],
    ASIDE[6],
    (
        "Sputato",
        "special moves only: a spat t has hardly a note behind it to write",
    ),
];

/// The second recorder of a consort: Hot Cross Buns is the fighter's own (its part plays it, in time with its takes), and the
/// written line goes under it, low and mostly by step, in the warm bottom octave where a bass recorder lives.
static BASS_RECORDER: Idiom = Idiom {
    name: "BASS RECORDER",
    tune: (55, 70),
    top: 77,
    centre: 62,
    backing: Backing::Held,
    back: (53, 65),
    fastest: 0.09,
    breath: Some(1.8),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[
        // a recorder's vibrato is a finger at the edge of a hole
        on(Way::Tech(Flattement), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Scoop(-90.0), Peak),
        on(Way::Fall(-200.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Vibrato(9.0), LongTune),
        // the fingers shaded off the holes one by one
        on(Way::Glide, Joined),
        on(Way::Bend(-50.0), LongTune),
        on(Way::Doit(150.0), PhraseEnd),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-300.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["take", "slap", "giant"],
        lights: &["br_note"],
        moves: &[("STUCK ON REPEAT", 0.0), ("BAD EDIT", 0.0), ("GREATEST HITS", 0.0)],
        sounds: &[],
        // each special is the tune gone wrong, from its first beat to the note that ends it
        beats: &[("bl_start", 7.5), ("be_start", 7.0), ("bg_start", 12.0)],
    },
    aside: RECORDER_ASIDE,
};

/// The bass flute: slow to speak and never in a hurry, so its lines creep. It scoops in from a semitone below, slurs
/// and glides, sags off the ends of its phrases, breathes aloud every two bars and lets a late vibrato into its long
/// notes; it tongues little, and nothing low and fast. Its tune sits in its second octave, where a band lets it be
/// heard; in the bottom one it tiptoes along under somebody else's tune, a bass line on soft feet.
static BASS_FLUTE: Idiom = Idiom {
    name: "BASS FLUTE",
    tune: (60, 76),
    top: 81,
    centre: 67,
    backing: Backing::BassLine,
    back: (48, 62),
    fastest: 0.13,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), PhraseStart),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Vibrato(16.0), LongTune),
        on(Way::Scoop(-100.0), PhraseStart),
        on(Way::Glide, Joined),
        on(Way::Fall(-200.0), PhraseEnd),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Scoop(-150.0), Peak),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Bend(-90.0), LongTune),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-300.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["pop", "bigpop", "bump"],
        lights: &["bf_tok", "bf_catch"],
        moves: &[("JUST YOU", 0.0), ("UP AND AWAY", 0.0), ("ONE DROP", 0.0)],
        sounds: &[("bf_catch", 0.32), ("bf_wring", 0.7), ("bf_down", 1.5)],
        // the thunder; the flight, from the ground to the bow; the storm, from the low note to the bloom
        beats: &[("bf_cloud", 3.0), ("bf_up", 12.0), ("bf_low", 12.0)],
    },
    aside: ASIDE,
};
