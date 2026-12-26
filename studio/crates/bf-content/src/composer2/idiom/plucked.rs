//! The plucked strings' sheets: ACOUSTIC, ELECTRIC, BASS GUITAR, UKULELE and HARP, against "The plucked strings'
//! techniques" of the playing guide.
//!
//! A plucked string has no breath and no bow: a note is struck once and dies away. Its quiet colours are the
//! thumb's round pluck, the palm on the strings and the hand over the neck; how it is plucked gets brighter as the
//! fight goes (flesh, nails, a pick). Its showy ways are slides, bends, harmonics that ring the written note, dead
//! notes, the pluck by the bridge, tremolo picking and the chord rolled under a note. Under the other fighter's
//! tune the guitars and the ukulele strum the chord, the harp rolls it, and the bass guitar plays the bass line.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::super::fight_map::Reads;
use super::Fits::{self, Joined, LongTune, Peak, PhraseEnd, PhraseStart, Run, Short};
use super::{Backing, Idiom, Way, on, only};
use Technique::{Fingers, Nails, Picked, PinchHarmonic, Pop, Slap, Tapped, Thumb};

/// The hand over the neck (round and soft) and by the bridge (thin and bright), as parts of the string from the
/// bridge.
const NECK: Way = Way::At(0.4);
const BRIDGE: Way = Way::At(0.06);

/// Why a technique of the guide stays off a written part, where the reason is the same on several of them.
const WHICH_STRING: (&str, &str) = (
    "Which string",
    "the player's usual string: the same note comes back with the same colour each time",
);
const CLIPPED: (&str, &str) = (
    "As short as it goes",
    "special moves only: the part's shortest notes are the staccato and the dead note",
);

/// Every plucked string's sheet.
pub(super) static SHEETS: &[&Idiom] = &[&ACOUSTIC, &ELECTRIC, &BASS_GUITAR, &UKULELE, &HARP];

static ACOUSTIC: Idiom = Idiom {
    name: "ACOUSTIC",
    tune: (52, 72),
    top: 81,
    centre: 62,
    backing: Backing::Chords {
        voices: 4,
        spread_ms: 13,
        strum: true,
        under: 0,
    },
    back: (45, 64),
    fastest: 0.07,
    breath: None,
    light: &[
        on(Way::Hammer, Joined),
        on(Way::Staccato, Short),
        on(Way::Vibrato(10.0), LongTune),
        only(Way::Pluck(Thumb), Fits::Tune),
        only(Way::Mute(Mute::Muted), Fits::Tune),
        only(NECK, Fits::Tune),
        on(Way::Pluck(Fingers), Fits::Tune),
    ],
    middle: &[
        on(Way::Pluck(Nails), Fits::Tune),
        on(Way::Roll, PhraseStart),
        on(Way::Glide, Joined),
        on(Way::Chime, PhraseEnd),
        on(Way::BendUp(100.0), Peak),
    ],
    heavy: &[
        on(Way::Pluck(Picked), Fits::Tune),
        on(Way::Trem, LongTune),
        on(Way::Dead, Run),
        on(BRIDGE, Short),
        on(Way::Roll, Peak),
        on(Way::Fall(-100.0), PhraseEnd),
    ],
    // the big strum
    heavy_hit: &[Way::Roll, Way::Pluck(Picked)],
    restrike: 0.7,
    reads: Reads {
        // (its second form's: a guitar comes down, is strummed on whoever wears it, and flies into the ropes)
        plain_hits: &["rake", "smash", "strum", "sling", "rope_slam", "toy", "sock"],
        lights: &["rake", "ag_strum"],
        // the second form's show as JUST TUNING, PRESS F and LOST PICK, and make their own room as they come (below)
        moves: &[
            ("CAPO", 0.0),
            ("FINGERPICK", 0.0),
            ("BIG STRUM", 0.0),
            ("JUST TUNING", 0.0),
            ("PRESS F", 0.0),
            ("LOST PICK", 0.0),
        ],
        // BIG STRUM's sweep rings for about a second
        sounds: &[("sweep", 1.2)],
        // FINGERPICK: each whip is a picked note of its own, an eighth long. The second form: the crack of a guitar and
        // the strums on it, the sentence nobody finishes; the peg from THOCK to OK, ONE MORE and PLING; the F, wrong and
        // right; the whole of LOST PICK, for its silence is the point of it
        beats: &[
            ("whip", 0.5),
            ("ag_smash", 0.9),
            ("ag_strum", 0.4),
            ("ag_say", 1.6),
            ("agt_peg", 3.6),
            ("agt_more", 3.2),
            ("agf_fall", 3.6),
            ("agl_go", 14.0),
        ],
    },
    aside: &[WHICH_STRING, CLIPPED],
};

static ELECTRIC: Idiom = Idiom {
    name: "ELECTRIC",
    tune: (59, 79),
    top: 91,
    centre: 69,
    backing: Backing::Chords {
        voices: 3,
        spread_ms: 8,
        strum: true,
        under: 0,
    },
    back: (45, 64),
    fastest: 0.05,
    breath: None,
    light: &[
        // its plain note is picked
        on(Way::Hammer, Joined),
        on(Way::Staccato, Short),
        on(Way::Vibrato(18.0), LongTune),
        only(Way::Mute(Mute::Muted), Fits::Tune),
        only(Way::Pluck(Fingers), Fits::Tune),
        only(Way::Pluck(Thumb), Fits::Tune),
        only(NECK, Fits::Tune),
        on(Way::Pluck(Picked), Fits::Tune),
    ],
    middle: &[
        on(Way::Glide, Joined),
        on(Way::BendUp(200.0), Peak),
        on(Way::Tech(Tapped), Run),
        on(Way::Chime, PhraseEnd),
        on(Way::Roll, PhraseStart),
    ],
    heavy: &[
        on(Way::Tech(PinchHarmonic), LongTune),
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Trem, LongTune),
        on(Way::Dead, Run),
        on(BRIDGE, Short),
        on(Way::BendUp(100.0), PhraseStart),
    ],
    // a chord slammed and dived
    heavy_hit: &[Way::Roll, Way::Fall(-200.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["bolt"],
        lights: &["bolt"],
        moves: &[("DISTORTION", 0.6), ("TAPPING", 0.0), ("GUITAR SMASH", 0.0)],
        // the smash and its feedback while it lies in pieces
        sounds: &[("smash", 2.2)],
        // TAPPING taps its own notes for a bar
        beats: &[("tapping", 4.0)],
    },
    aside: &[
        (
            "Nails",
            "its strings are steel and picked: the nails are the nylon strings' bright colour",
        ),
        WHICH_STRING,
        CLIPPED,
    ],
};

static BASS_GUITAR: Idiom = Idiom {
    name: "BASS GUITAR",
    tune: (33, 50),
    top: 55,
    centre: 40,
    backing: Backing::BassLine,
    back: (28, 43),
    fastest: 0.09,
    breath: None,
    light: &[
        // its plain note is picked
        on(Way::Hammer, Joined),
        on(Way::Staccato, Short),
        on(Way::Vibrato(8.0), LongTune),
        only(Way::Pluck(Fingers), Fits::Tune),
        only(Way::Pluck(Thumb), Fits::Tune),
        only(Way::Mute(Mute::Muted), Fits::Tune),
        only(NECK, Fits::Tune),
        on(Way::Pluck(Picked), Fits::Tune),
    ],
    middle: &[
        on(Way::Glide, Joined),
        on(Way::Tech(Slap), PhraseStart),
        on(Way::Tech(Pop), Short),
        on(Way::Chime, PhraseEnd),
    ],
    heavy: &[
        on(Way::Tech(Tapped), Run),
        on(Way::Dead, Run),
        on(Way::BendUp(100.0), Peak),
        on(Way::Fall(-200.0), PhraseEnd),
        on(BRIDGE, LongTune),
    ],
    heavy_hit: &[Way::Tech(Slap)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["pick"],
        lights: &["pick"],
        moves: &[("FRET SLIDE", 0.0), ("HEADSTOCK SWING", 0.0), ("SLINGSHOT", 0.0)],
        sounds: &[],
        // the slide up the neck, the headstock's power chord, the string stretched and let go
        beats: &[("fret_slide", 0.5), ("headstock", 1.5), ("slingshot", 2.0)],
    },
    aside: &[
        (
            "Nails",
            "its strings are too heavy for the nails: its bright colour is the pick",
        ),
        WHICH_STRING,
        CLIPPED,
    ],
};

static UKULELE: Idiom = Idiom {
    name: "UKULELE",
    tune: (64, 81),
    top: 88,
    centre: 72,
    backing: Backing::Chords {
        voices: 4,
        spread_ms: 10,
        strum: true,
        under: 0,
    },
    back: (60, 76),
    fastest: 0.06,
    breath: None,
    light: &[
        on(Way::Hammer, Joined),
        on(Way::Staccato, Short),
        on(Way::Vibrato(8.0), LongTune),
        only(Way::Pluck(Thumb), Fits::Tune),
        only(Way::Mute(Mute::Muted), Fits::Tune),
        only(NECK, Fits::Tune),
        on(Way::Pluck(Fingers), Fits::Tune),
    ],
    middle: &[
        on(Way::Pluck(Nails), Fits::Tune),
        on(Way::Roll, PhraseStart),
        on(Way::Trem, LongTune),
        on(Way::Glide, Joined),
        on(Way::Chime, PhraseEnd),
    ],
    heavy: &[
        // a felt pick
        on(Way::Pluck(Picked), Fits::Tune),
        on(Way::Dead, Run),
        on(BRIDGE, Short),
        on(Way::BendUp(50.0), Peak),
        on(Way::Roll, Peak),
        on(Way::Fall(-100.0), PhraseEnd),
    ],
    heavy_hit: &[Way::Roll, Way::Pluck(Picked)],
    restrike: 0.7,
    reads: Reads {
        // form 1's waves; form 2's board, its waves' lips, the ropes
        plain_hits: &["surf", "nose", "axe", "falls", "foam", "tail", "rope_slam", "board"],
        lights: &["surf"],
        // (form 2's specials make their own room as they come, below)
        moves: &[
            ("CHUNK", 0.3),
            ("SPEED STRUM", 0.3),
            ("UKE-NADO", 1.0),
            ("FACEPALM", 1.0),
            ("FLOOR IS LAVA", 1.0),
            ("HANG TEN", 1.0),
        ],
        sounds: &[],
        // form 2 plays its fight itself, on the beat: every wave from the paddling to the ropes; the palm tree's four notches,
        // the hand and the coconut; the lava; the whole of HANG TEN
        beats: &[
            ("uk_wave", 6.0),
            ("ukp_start", 9.0),
            ("ukl_start", 12.0),
            ("ukt_start", 21.5),
        ],
    },
    aside: &[WHICH_STRING, CLIPPED],
};

/// A harp's strings are open: no finger stops them.
const OPEN: &str = "a harp's strings are open: no finger stops one to hammer, slide, bend or shake its note";

static HARP: Idiom = Idiom {
    name: "HARP",
    tune: (60, 81),
    top: 93,
    centre: 72,
    backing: Backing::Chords {
        voices: 4,
        spread_ms: 28,
        strum: false,
        under: 0,
    },
    back: (43, 64),
    fastest: 0.07,
    breath: None,
    light: &[
        on(Way::Staccato, Short),
        // etouffe: the palm damps the string
        only(Way::Mute(Mute::Muted), Fits::Tune),
        only(Way::Pluck(Thumb), Fits::Tune),
        only(NECK, Fits::Tune),
        on(Way::Pluck(Fingers), Fits::Tune),
    ],
    middle: &[
        on(Way::Pluck(Nails), Fits::Tune),
        on(Way::Roll, PhraseStart),
        on(Way::Chime, PhraseEnd),
        on(Way::Octave, Peak),
    ],
    heavy: &[
        // pres de la table
        on(BRIDGE, LongTune),
        on(Way::Trem, LongTune),
        on(Way::Roll, Peak),
        on(Way::Dead, Run),
        on(Way::Octave, PhraseEnd),
    ],
    heavy_hit: &[Way::Roll, Way::Octave],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["string", "slap", "slap2"],
        lights: &["string", "hp_slide"],
        // the reworked Harp's (its second form, the harp seal) show as HARP SEAL, SEALED and ORCA-STRA; how long they
        // sound is below, in beats
        moves: &[
            ("PLUCK", 0.6),
            ("ANGEL WINGS", 0.5),
            ("47 STRINGS", 1.6),
            ("HARP SEAL", 1.0),
            ("SEALED", 1.0),
            ("ORCA-STRA", 1.0),
        ],
        sounds: &[],
        // from the slap to the end of the catch's phrase of "Over the Waves"; the bow; the specials, silences and all
        beats: &[
            ("hp_slap", 1.75),
            ("hp_bow", 2.0),
            ("hpb_bend", 8.0),
            ("hpc_start", 12.0),
            ("hpd_start", 16.0),
        ],
    },
    aside: &[
        ("Hammer", OPEN),
        ("Smear, glide", OPEN),
        ("Bend", OPEN),
        ("Vibrato", OPEN),
        ("Picked", "a harp is played with the fingers: a pick is the guitars'"),
        WHICH_STRING,
        CLIPPED,
    ],
};
