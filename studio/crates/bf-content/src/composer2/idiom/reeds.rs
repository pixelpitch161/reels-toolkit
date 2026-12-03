//! The reed sheets: the saxophones, the clarinets, the oboe, the bassoons and the bagpipes, against "The reeds'
//! techniques" of the playing guide.

use bf_sound::voice::engine2::play::Technique;

use super::super::fight_map::Reads;
use super::Fits::{self, Joined, LongBacking, LongTune, Peak, PhraseEnd, PhraseStart, Run, Short};
use super::{Backing, Idiom, Way, on, only};
use Technique::{BackTongue, Breath, Flutter, Growl, Shake, Slap, SoftTongue, Subtone};

/// Why a technique of the guide stays off a written part, where the reason is the same on several reeds.
const SUNG: (&str, &str) = (
    "Sung",
    "special moves only: a hummed second pitch is a note the writer has not checked against the other part",
);
const KEY_CLICK: (&str, &str) = (
    "KeyClick",
    "special moves only: a key click has no tone to carry a written pitch through a band",
);
const AIR_TONE: (&str, &str) = (
    "AirTone",
    "special moves only: breath with hardly a note cannot carry a tune or a backing line",
);
const ALTISSIMO: (&str, &str) = (
    "Harmonic",
    "special moves only: the overblown notes over the horn's own top are its moves'; a written line stays under them",
);
const OVERBLOWN: (&str, &str) = (
    "Harmonic",
    "special moves only: the register follows the pitch; an asked-for overblown note is a move's colour",
);
/// The double reeds' own.
const NO_SUBTONE: (&str, &str) = (
    "Subtone",
    "special moves only: a double reed has no single reed for the lip to damp; its quiet is the soft tongue",
);
const NO_SLAP: (&str, &str) = (
    "Slap",
    "special moves only: a double reed has no mouthpiece for the tongue to pull the reed against",
);
const NO_SMEAR: (&str, &str) = (
    "Smear, glide",
    "special moves only: a double reed's keys step from note to note; a slide is its moves' (a crow, a hook's blat)",
);

/// Every reed sheet.
pub(super) static SHEETS: &[&Idiom] = &[
    &SOPRANO_SAX,
    &ALTO_SAX,
    &TENOR_SAX,
    &BARI_SAX,
    &BASS_SAX,
    &CLARINET,
    &BASS_CLARINET,
    &CONTRABASS_CLARINET,
    &OBOE,
    &BASSOON,
    &CONTRABASSOON,
    &BAGPIPES,
];

static SOPRANO_SAX: Idiom = Idiom {
    name: "SOPRANO SAX",
    tune: (60, 77),
    top: 84,
    centre: 69,
    backing: Backing::Held,
    back: (56, 68),
    fastest: 0.08,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-160.0), Peak),
        on(Way::Fall(-350.0), PhraseEnd),
        on(Way::Doit(220.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(15.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-140.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-70.0), LongTune),
        on(Way::Tech(Slap), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-220.0), Way::Fall(-450.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["sting"],
        lights: &["hornet"],
        moves: &[("KICK THE HIVE", 0.45), ("BUZZ OFF", 0.9), ("QUEEN", 1.2)],
        sounds: &[],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, ALTISSIMO],
};

static ALTO_SAX: Idiom = Idiom {
    name: "ALTO SAX",
    tune: (60, 75),
    top: 81,
    centre: 67,
    backing: Backing::Held,
    back: (53, 65),
    fastest: 0.08,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-180.0), Peak),
        on(Way::Fall(-400.0), PhraseEnd),
        on(Way::Doit(250.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(16.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-80.0), LongTune),
        on(Way::Tech(Slap), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-250.0), Way::Fall(-500.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["burn"],
        lights: &["spot"],
        moves: &[("OCTAVE KEY", 0.45), ("ALTISSIMO", 0.45), ("ENCORE", 0.0)],
        sounds: &[("encore", 2.5)],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, ALTISSIMO],
};

static TENOR_SAX: Idiom = Idiom {
    name: "TENOR SAX",
    tune: (46, 63),
    top: 70,
    centre: 55,
    backing: Backing::Held,
    back: (44, 55),
    fastest: 0.09,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-200.0), Peak),
        on(Way::Fall(-450.0), PhraseEnd),
        on(Way::Doit(250.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(17.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-170.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-90.0), LongTune),
        on(Way::Tech(Slap), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-280.0), Way::Fall(-550.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["throw", "honk"],
        lights: &["throw", "pose"],
        moves: &[("WALK THE BAR", 0.0), ("SUBTONE", 0.0), ("STAGE DIVE", 0.0)],
        sounds: &[
            ("hush", 1.5),
            ("subtone", 0.5),
            ("runway", 2.0),
            ("dive", 0.8),
            ("dive_launch", 0.4),
            ("dive_land", 0.6),
        ],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, ALTISSIMO],
};

static BARI_SAX: Idiom = Idiom {
    name: "BARI SAX",
    tune: (41, 56),
    top: 62,
    centre: 48,
    backing: Backing::Held,
    back: (36, 48),
    fastest: 0.1,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-180.0), Peak),
        on(Way::Fall(-400.0), PhraseEnd),
        on(Way::Doit(220.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(16.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Tech(Slap), Short),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-80.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-450.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["wreck"],
        lights: &["swing"],
        moves: &[("GROWL", 0.6), ("SKANK", 0.3), ("CABLE SNAP", 0.0)],
        sounds: &[("crater", 0.8)],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, ALTISSIMO],
};

static BASS_SAX: Idiom = Idiom {
    name: "BASS SAX",
    tune: (36, 53),
    top: 58,
    centre: 44,
    backing: Backing::BassLine,
    back: (32, 44),
    fastest: 0.12,
    breath: Some(1.5),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-150.0), Peak),
        on(Way::Fall(-350.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(14.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Tech(Slap), Short),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-130.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-70.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-400.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["bumper", "flipper"],
        lights: &["flip", "bumper_toss"],
        moves: &[("FLIPPERS", 0.3), ("MULTIBALL", 0.3), ("TILT", 0.0)],
        sounds: &[("tilt_start", 2.1)],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, ALTISSIMO],
};

static CLARINET: Idiom = Idiom {
    name: "CLARINET",
    tune: (55, 79),
    top: 86,
    centre: 67,
    backing: Backing::Held,
    back: (50, 62),
    fastest: 0.08,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-180.0), Peak),
        on(Way::Fall(-400.0), PhraseEnd),
        on(Way::Doit(250.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(12.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-80.0), LongTune),
        on(Way::Tech(Slap), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-250.0), Way::Fall(-500.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["cut"],
        lights: &["jump"],
        moves: &[("SQUEAK", 0.35), ("CLARION", 0.3), ("RHAPSODY", 2.0)],
        sounds: &[],
    },
    aside: &[
        SUNG,
        KEY_CLICK,
        AIR_TONE,
        (
            "Harmonic",
            "special moves only: the register follows the pitch; an asked-for register is CLARION's and RHAPSODY's",
        ),
    ],
};

static BASS_CLARINET: Idiom = Idiom {
    name: "BASS CLARINET",
    tune: (38, 58),
    top: 65,
    centre: 48,
    backing: Backing::Held,
    back: (35, 47),
    fastest: 0.1,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-160.0), Peak),
        on(Way::Fall(-350.0), PhraseEnd),
        on(Way::Doit(220.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(8.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-140.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-70.0), LongTune),
        on(Way::Tech(Slap), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-220.0), Way::Fall(-450.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["anchor"],
        lights: &["pull"],
        moves: &[("SLAP TONGUE", 0.0), ("MULTIPHONICS", 0.7), ("LIGHTS OUT", 0.0)],
        sounds: &[("snip", 0.3), ("lights_out", 1.7), ("erupt", 0.5)],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, OVERBLOWN],
};

static CONTRABASS_CLARINET: Idiom = Idiom {
    name: "CONTRABASS CLARINET",
    tune: (31, 48),
    top: 55,
    centre: 39,
    backing: Backing::BassLine,
    back: (26, 38),
    fastest: 0.13,
    breath: Some(1.5),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-130.0), Peak),
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(180.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(8.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Tech(Slap), Short),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-120.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-350.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["foghorn", "wall"],
        lights: &["horn"],
        moves: &[("FOG BANK", 0.3), ("MOTORBOAT", 0.45), ("SHIP'S HORN", 0.0)],
        sounds: &[("beam", 1.4)],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, OVERBLOWN],
};

static OBOE: Idiom = Idiom {
    name: "OBOE",
    tune: (67, 81),
    top: 88,
    centre: 74,
    backing: Backing::Held,
    back: (60, 72),
    fastest: 0.08,
    breath: Some(3.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Vibrato(16.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Scoop(-100.0), Peak),
        on(Way::Fall(-250.0), PhraseEnd),
        on(Way::Doit(150.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-120.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-50.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    // (no flutter on the hit's short note: an oboe's flutter takes longer to speak than the note lasts)
    heavy_hit: &[Way::Scoop(-200.0), Way::Fall(-300.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["sting", "tune"],
        lights: &["tune"],
        moves: &[("DOUBLE REED", 0.3), ("ENDLESS NOTE", 0.0), ("ILL WIND", 0.9)],
        sounds: &[("endless", 1.8)],
    },
    aside: &[
        NO_SUBTONE,
        NO_SLAP,
        NO_SMEAR,
        SUNG,
        KEY_CLICK,
        AIR_TONE,
        OVERBLOWN,
        (
            "Growl",
            "special moves only: a growl chokes an oboe's small reed; its roughness is the flutter",
        ),
    ],
};

static BASSOON: Idiom = Idiom {
    name: "BASSOON",
    tune: (43, 62),
    top: 70,
    centre: 52,
    backing: Backing::Held,
    back: (36, 48),
    fastest: 0.09,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Vibrato(15.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Scoop(-130.0), Peak),
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(180.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Growl), LongTune),
        on(Way::Scoop(-130.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-400.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["stomp"],
        lights: &["hop"],
        moves: &[("STACCATO", 0.45), ("BOCAL HOOK", 0.3), ("MOUNTAIN KING", 0.0)],
        sounds: &[("mountain", 3.5)],
    },
    aside: &[NO_SUBTONE, NO_SLAP, NO_SMEAR, SUNG, KEY_CLICK, AIR_TONE, OVERBLOWN],
};

static CONTRABASSOON: Idiom = Idiom {
    name: "CONTRABASSOON",
    tune: (34, 50),
    top: 55,
    centre: 41,
    backing: Backing::BassLine,
    back: (26, 38),
    fastest: 0.13,
    breath: Some(1.5),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Vibrato(12.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Scoop(-110.0), Peak),
        on(Way::Fall(-250.0), PhraseEnd),
        on(Way::Doit(150.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Growl), LongTune),
        on(Way::Scoop(-110.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-50.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-350.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["pipe"],
        lights: &["pipe"],
        moves: &[("WATER KEY", 0.5), ("HOT PIPES", 0.7), ("FIVE AND A HALF METRES", 1.0)],
        sounds: &[],
    },
    aside: &[NO_SUBTONE, NO_SLAP, NO_SMEAR, SUNG, KEY_CLICK, AIR_TONE, OVERBLOWN],
};

static BAGPIPES: Idiom = Idiom {
    name: "BAGPIPES",
    // the chanter's nine notes, low G to high A: the tune has them all, and the drones sound under every one
    // (a plain note has the piper's high-G grace in front of it, a slurred one none)
    tune: (67, 81),
    top: 81,
    centre: 74,
    backing: Backing::Held,
    back: (67, 76),
    fastest: 0.07,
    breath: None,
    light: &[on(Way::Slur, Joined)],
    middle: &[on(Way::Glide, Joined), on(Way::Vibrato(10.0), LongTune)],
    heavy: &[on(Way::Bend(-60.0), LongTune), on(Way::Scoop(-100.0), PhraseStart)],
    heavy_hit: &[Way::Scoop(-200.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["flight", "bodyslam"],
        lights: &["release"],
        moves: &[("WAR CRY", 1.3), ("HIGHLAND FLING", 1.0), ("BAG BURST", 1.8)],
        sounds: &[],
    },
    aside: &[
        (
            "BackTongue",
            "the tongue never touches a bagpipe's reed: every start is the fingers'",
        ),
        ("SoftTongue", "as the \"k\" tongue"),
        ("Breath", "the bag never stops the air: no note starts on the breath"),
        ("Tongue stop", "as the \"k\" tongue: a note ends when the fingers move"),
        (
            "Crescendo, diminuendo",
            "the bag holds one pressure: the chanter has one loudness",
        ),
        ("Sforzando", "as the crescendo"),
        (
            "Fall",
            "special moves only: the pitch drops only as the bag empties, which is BAG BURST's",
        ),
        ("Doit", "as the fall"),
        (
            "Growl",
            "no throat or lip is on the reed: the piper's mouth is on the blowpipe",
        ),
        ("Flutter", "as the growl"),
        ("Subtone", "as the growl"),
        ("Slap", "as the growl"),
        ("Shake", "as the growl"),
        ("Sung", "as the growl"),
        ("AirTone", "as the growl"),
        ("KeyClick", "a chanter has no keys"),
        ("Harmonic", "a chanter does not overblow: it has its nine notes"),
    ],
};
