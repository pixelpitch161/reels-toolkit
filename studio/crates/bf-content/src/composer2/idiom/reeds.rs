//! The reed sheets: the saxophones, the clarinets, the oboe, the English horn, the bassoons, the sarrusophone and the bagpipes, against "The reeds'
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
    &SOPRILLO_SAX,
    &ALTO_SAX,
    &TENOR_SAX,
    &BARI_SAX,
    &BASS_SAX,
    &SUB_CONTRABASS_SAX,
    &CLARINET,
    &ALTO_CLARINET,
    &BASS_CLARINET,
    &CONTRA_ALTO_CLARINET,
    &CONTRABASS_CLARINET,
    &OBOE,
    &ENGLISH_HORN,
    &BASS_OBOE,
    &BASSOON,
    &CONTRABASSOON,
    &SARRUSOPHONE,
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
        beats: &[],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, ALTISSIMO],
};

/// The smallest horn there is: everything on it is quick and light, it takes little air (a breath every three
/// bars), its runs are the fastest in the band, and bends are small because there is no tube to bend.
static SOPRILLO_SAX: Idiom = Idiom {
    name: "SOPRILLO SAX",
    tune: (72, 87),
    top: 92,
    centre: 79,
    backing: Backing::Held,
    back: (68, 80),
    fastest: 0.07,
    breath: Some(3.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-90.0), Peak),
        on(Way::Fall(-250.0), PhraseEnd),
        on(Way::Doit(180.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(12.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Scoop(-80.0), PhraseStart),
        on(Way::Tech(Growl), LongTune),
        on(Way::Bend(-40.0), LongTune),
        on(Way::Tech(Slap), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Scoop(-120.0), Way::Fall(-300.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["jab", "ring", "spring"],
        lights: &["fx_lap", "fx_blink"],
        moves: &[("YOUR OWN SIZE", 0.5), ("SMALL WORLD", 0.5), ("33 CENTIMETRES", 0.3)],
        sounds: &[],
        beats: &[("tiny", 8.0)],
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
        // the reworked Alto's (its second form) show as CONSTELLATION, SATELLITE and LAST DANCE
        moves: &[
            ("OCTAVE KEY", 0.45),
            ("ALTISSIMO", 0.45),
            ("ENCORE", 0.0),
            ("CONSTELLATION", 0.45),
            ("SATELLITE", 0.45),
            ("LAST DANCE", 0.0),
        ],
        sounds: &[("encore", 2.5)],
        beats: &[],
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
        // the first form's crowd; the second form's goose, whose blows are `whack` and whose looks and pulls are light
        plain_hits: &["throw", "honk", "whack", "pop", "bar"],
        lights: &["throw", "pose", "tn_stare", "tn_pop"],
        // the second form's show as MY KIDS!, DO NOT FEED and MINE NOW
        moves: &[
            ("WALK THE BAR", 0.0),
            ("SUBTONE", 0.0),
            ("STAGE DIVE", 0.0),
            ("MY KIDS!", 0.0),
            ("DO NOT FEED", 0.0),
            ("MINE NOW", 0.0),
        ],
        sounds: &[
            ("hush", 1.5),
            ("subtone", 0.5),
            ("runway", 2.0),
            ("dive", 0.8),
            ("dive_launch", 0.4),
            ("dive_land", 0.6),
            // the goose's own great honks, and the bar that comes off its screws
            ("tn_bang", 0.5),
            ("tn_ram", 0.5),
            ("tn_scatter", 0.7),
            ("tn_rip", 0.5),
            ("tn_letgo", 0.5),
        ],
        beats: &[],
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
        beats: &[],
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
        beats: &[],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, ALTISSIMO],
};

/// The lowest horn there is: everything takes a great deal of air and a moment to speak, so it plays few, long notes
/// (a breath every bar) and its runs are slow.
static SUB_CONTRABASS_SAX: Idiom = Idiom {
    name: "SUB-CONTRABASS SAX",
    tune: (24, 41),
    top: 46,
    centre: 32,
    backing: Backing::BassLine,
    back: (20, 32),
    fastest: 0.18,
    breath: Some(1.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-120.0), Peak),
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(150.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(12.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Tech(Slap), Short),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-100.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-400.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["front", "timber", "stomp", "hum"],
        lights: &["fx_aim", "fx_timber"],
        moves: &[("13 METRES", 0.0), ("WORLD RECORD", 0.5), ("164 YEARS", 0.0)],
        sounds: &[("built", 1.2)],
        beats: &[("far", 6.0), ("years", 6.0)],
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
        beats: &[],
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

static ALTO_CLARINET: Idiom = Idiom {
    name: "ALTO CLARINET",
    tune: (46, 70),
    top: 77,
    centre: 57,
    // the clarinet's own way to accompany: broken chords in its low register
    backing: Backing::Arp,
    back: (43, 55),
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
        on(Way::Scoop(-170.0), Peak),
        on(Way::Fall(-380.0), PhraseEnd),
        on(Way::Doit(230.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(10.0), LongTune),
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
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-240.0), Way::Fall(-480.0)],
    restrike: 0.65,
    reads: Reads {
        plain_hits: &["whack", "plop", "snap", "castors", "footrest", "sofa"],
        lights: &["ac_wind"],
        // its specials are tunes of their own (the written line rests from the first note of each to its last), and
        // begin a while after they are called
        moves: &[("MUSICAL CHAIRS", 0.3), ("CHAIR REACTION", 0.3), ("FIRST CHAIR", 0.3)],
        sounds: &[],
        beats: &[
            // (where its own figures sound, so it is never two clarinets at once)
            ("ac_whack", 0.25),
            ("ac_plop", 0.25),
            ("ac_out", 0.5),
            ("ac_music", 5.0),
            ("ac_whump", 0.5),
            ("ac_boot", 0.5),
            ("ac_clang", 0.5),
            ("ac_tip", 1.0),
            ("ac_lean", 0.5),
            ("ac_crash", 0.75),
            ("ac_giant", 10.0),
            ("ac_thud", 0.5),
        ],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, OVERBLOWN],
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
        // (from "toe" on: THE PRIMA BALLERINA, its second form)
        plain_hits: &[
            "anchor", "toe", "twirl", "frill", "bcrope", "tock", "leap", "bow", "pratfall",
        ],
        lights: &["pull"],
        moves: &[
            ("SLAP TONGUE", 0.0),
            ("MULTIPHONICS", 0.7),
            ("LIGHTS OUT", 0.0),
            ("CATCH ME", 0.0),
            ("TOUGH NUT", 0.0),
            ("TIMBER", 0.0),
        ],
        sounds: &[("snip", 0.3), ("erupt", 0.5)],
        // the second form has a tune of its own: from its toe to the enemy's note on its sole; its specials are music
        // from their first beat to their last
        beats: &[
            ("lights_out", 4.0),
            ("bc_tok", 3.0),
            ("bc_hit", 2.25),
            ("bc_tock", 0.5),
            ("bc_miss", 1.5),
            ("bcc_start", 9.0),
            ("bcn_start", 8.5),
            ("bct_start", 18.0),
        ],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, OVERBLOWN],
};

/// The contra-alto: a bass player with a dry tongue. It slaps its short notes once the fight has warmed up (its lowest
/// notes are heard by their pop), walks the bass line under the other fighter's tune, and rests where its specials play
/// for laughs: the quiet before the magnet drags it in, and the jammed shredder.
static CONTRA_ALTO_CLARINET: Idiom = Idiom {
    name: "CONTRA-ALTO CLARINET",
    tune: (36, 54),
    top: 61,
    centre: 44,
    backing: Backing::BassLine,
    back: (30, 43),
    fastest: 0.115,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), LongBacking),
    ],
    middle: &[
        on(Way::Tech(Slap), Short),
        on(Way::Scoop(-150.0), Peak),
        on(Way::Fall(-330.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(8.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-130.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-65.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Slap), Way::Tech(Growl), Way::Fall(-400.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["clip", "yank", "yankland"],
        lights: &["ca_wind"],
        moves: &[
            ("TAKE A NUMBER", 0.0),
            ("PULLED INTO A MEETING", 0.0),
            ("NO PAPERCLIPS", 0.0),
        ],
        sounds: &[("cs_stamp", 0.45), ("cp_slap", 0.8)],
        // the flight, the clang and the tiptoe; the belt; and from the crunch to the slap
        beats: &[("cm_fly", 3.6), ("cp_lip", 0.5), ("cp_ride", 4.0)],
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
        plain_hits: &["foghorn", "wall", "bomp", "rope_trip", "rope_slam"],
        lights: &["horn"],
        // the reworked Contrabass Clarinet's (its second form, the tugboat) show as OH BUOY, SHIP AHOY and BIGGER BOAT
        moves: &[
            ("FOG BANK", 0.3),
            ("MOTORBOAT", 0.45),
            ("SHIP'S HORN", 0.0),
            ("OH BUOY", 0.9),
            ("SHIP AHOY", 0.9),
            ("BIGGER BOAT", 0.9),
        ],
        sounds: &[("beam", 1.4)],
        // a shove is a line of "Drunken Sailor", from its toots to the rope; the buoy's bell and the clock; the kraken, its
        // silence and the toot that is too big; the ship from the five toots to the last one
        beats: &[
            ("kc_toot", 4.0),
            ("kcm_start", 3.5),
            ("kcm_touch", 2.0),
            ("kcm_boom", 2.0),
            ("kcf_start", 4.2),
            ("kcf_slap", 1.0),
            ("kcf_grab", 1.2),
            ("kcf_slam", 2.2),
            ("kcf_fling", 2.0),
            ("kcs_start", 15.6),
        ],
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
        sounds: &[],
        beats: &[("endless", 4.0)],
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

static ENGLISH_HORN: Idiom = Idiom {
    name: "ENGLISH HORN",
    tune: (60, 74),
    top: 81,
    centre: 67,
    backing: Backing::Held,
    back: (55, 65),
    fastest: 0.09,
    breath: Some(3.0),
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
        on(Way::Scoop(-100.0), Peak),
        on(Way::Fall(-200.0), PhraseEnd),
        on(Way::Doit(100.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-50.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    // (as the oboe: no flutter on the hit's short note, it takes longer to speak than the note lasts)
    heavy_hit: &[Way::Scoop(-200.0), Way::Fall(-300.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["swan"],
        lights: &["glide"],
        moves: &[
            ("RIVER OF TUONELA", 0.0),
            ("STILL WATER", 0.0),
            ("NEITHER ENGLISH NOR A HORN", 0.0),
        ],
        sounds: &[("still_burst", 0.6), ("alto_oboe", 1.2)],
        beats: &[("river", 3.0), ("still", 2.0), ("neither", 4.5)],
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
            "special moves only: a growl chokes a double reed; its roughness is the flutter (its squawk is a move's)",
        ),
    ],
};

static BASS_OBOE: Idiom = Idiom {
    name: "BASS OBOE",
    tune: (52, 69),
    top: 77,
    centre: 59,
    backing: Backing::Held,
    back: (47, 57),
    fastest: 0.10,
    breath: Some(2.5),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        // (its long tune notes start softly too, while the fight is still quiet)
        only(Way::Tongue(SoftTongue), LongTune),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Tongue(BackTongue), Run),
        on(Way::Scoop(-100.0), Peak),
        on(Way::Fall(-200.0), PhraseEnd),
        on(Way::Doit(100.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-50.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    // (as the oboe: no flutter on the hit's short note, it takes longer to speak than the note lasts)
    heavy_hit: &[Way::Scoop(-200.0), Way::Fall(-300.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["hand", "clap", "boink"],
        lights: &["bo_tick"],
        moves: &[("THE WORKS", 0.0), ("HAPPY RETURNS", 0.0), ("THE LAST GRAIN", 0.0)],
        sounds: &[],
        beats: &[("bow_start", 6.0), ("bor_start", 7.0), ("bog_start", 9.0)],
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
            "Vibrato",
            "every held note has the player's own already, slow and late; the one a sheet asks for is faster and sooner",
        ),
        (
            "Growl",
            "special moves only: a growl chokes a double reed; its roughness is the flutter (its squawk is a move's)",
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
        sounds: &[],
        beats: &[("mountain", 8.0)],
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
        plain_hits: &["pipe", "clank"],
        lights: &["pipe"],
        // the reworked Contrabassoon's (its second form, the plumber) show as FISHBOWL, THERE'S YOUR PROBLEM and ROYAL FLUSH
        moves: &[
            ("WATER KEY", 0.5),
            ("HOT PIPES", 0.7),
            ("FIVE AND A HALF METRES", 1.0),
            ("FISHBOWL", 1.0),
            ("THERE'S YOUR PROBLEM", 1.0),
            ("ROYAL FLUSH", 1.0),
        ],
        sounds: &[],
        // a job's five notes are a line of their own; the Trout, and the wrench after it; the pipe from the first bend to the
        // BANG; the waltz, the silence after it and the SPLASH
        beats: &[
            ("cf_job", 4.4),
            ("cf_pop", 1.0),
            ("cfa_start", 12.0),
            ("cfb_start", 9.0),
            ("cfc_start", 16.5),
        ],
    },
    aside: &[NO_SUBTONE, NO_SLAP, NO_SMEAR, SUNG, KEY_CLICK, AIR_TONE, OVERBLOWN],
};

/// A bassoon's reed in a saxophone's body, and the sheet has both sides: it prowls and stomps on the beat (softly
/// tongued only while the fight is quiet, hard and dry once it heats up), and as Bechet did on it in 1924 it slaps,
/// smears and growls, which its wide cone, its saxophone's keys and its other, single-reed mouthpiece all allow. It
/// speaks at once for something so low, so it bites sooner than the contrabassoon, and a heavy hit gets the honk: a
/// growl scooped up into and dropped off the end.
static SARRUSOPHONE: Idiom = Idiom {
    name: "SARRUSOPHONE",
    tune: (31, 49),
    top: 58,
    centre: 39,
    backing: Backing::BassLine,
    back: (25, 37),
    fastest: 0.12,
    breath: Some(1.5),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Stop, Short),
        only(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        only(Way::Tech(Subtone), LongBacking),
        on(Way::Swell, LongBacking),
    ],
    middle: &[
        on(Way::Tech(Slap), Short),
        on(Way::Scoop(-160.0), Peak),
        on(Way::Fall(-400.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Vibrato(15.0), LongTune),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Sforzando, LongBacking),
        on(Way::Scoop(-180.0), PhraseStart),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-80.0), LongTune),
        on(Way::Doit(250.0), PhraseEnd),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-220.0), Way::Fall(-500.0)],
    restrike: 0.75,
    reads: Reads {
        plain_hits: &["chomp", "tail", "twang"],
        lights: &["sx_stomp"],
        moves: &[("BABY TEETH", 0.0), ("STUCK IN AMBER", 0.0), ("METEOR SNACK", 0.0)],
        sounds: &[("sx_pop", 0.4), ("sx_burst", 0.6), ("sx_crunch", 0.5)],
        // the egg's drum roll, the tug of war, the drool, the turn into the bat, the wait for the meteor, a heart and
        // a ROAR
        beats: &[
            ("sx_egg", 1.1),
            ("sx_tug", 1.4),
            ("sx_drool", 1.2),
            ("sx_turn", 1.0),
            ("sx_plant", 1.0),
            ("sx_thump", 0.8),
            ("sx_roar", 2.0),
        ],
    },
    aside: &[SUNG, KEY_CLICK, AIR_TONE, OVERBLOWN],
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
        beats: &[],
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
