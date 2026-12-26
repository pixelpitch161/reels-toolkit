//! The brass sheets: TRUMPET, CORNET, FLUGELHORN, HORN, MELLOPHONE, TROMBONE, BASS TRUMPET, BASS
//! TROMBONE, BARITONE HORN, EUPHONIUM, TUBA, SOUSAPHONE, OPHICLEIDE and CIMBASSO, against "The brass and flutes'
//! techniques" of the playing guide.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::super::fight_map::Reads;
use super::Fits::{self, Joined, LongBacking, LongTune, Peak, PhraseEnd, PhraseStart, Run, Short};
use super::{Backing, Idiom, Way, on, only};
use Technique::{BackTongue, Breath, Flutter, Growl, HalfValve, Shake, SoftTongue};

/// Why a technique of the guide stays off a written part, where the reason is the same on several horns.
const NATURAL: (&str, &str) = (
    "Harmonic",
    "special moves only: a rip up the natural notes is a move's; a written line takes the usual fingering",
);
const FINGERING: (&str, &str) = (
    "Fingering",
    "special moves only: an alternate fingering is heard on a repeated pitch, which the writer never writes",
);
const PRACTICE: (&str, &str) = ("Mute Practice", "special moves only: nearly silent by design");
const STOP_MUTE: (&str, &str) = ("Mute StopMute", "special moves only: a horn's colour");
const STOPPED: (&str, &str) = (
    "Mute Stopped",
    "special moves only: the hand in the bell is a horn's technique",
);
const MUTED: (&str, &str) = ("Mute Muted", "the straight mute under its other name");

/// Every brass sheet.
pub(super) static SHEETS: &[&Idiom] = &[
    &TRUMPET,
    &CORNET,
    &FLUGELHORN,
    &HORN,
    &MELLOPHONE,
    &TROMBONE,
    &BASS_TRUMPET,
    &BASS_TROMBONE,
    &BARITONE_HORN,
    &EUPHONIUM,
    &CIMBASSO,
    &TUBA,
    &SOUSAPHONE,
    &OPHICLEIDE,
];

static TRUMPET: Idiom = Idiom {
    name: "TRUMPET",
    tune: (62, 79),
    top: 86,
    centre: 71,
    backing: Backing::Held,
    back: (57, 67),
    fastest: 0.09,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Harmon), Fits::Tune),
        only(Way::Mute(Mute::HarmonStem), Fits::Tune),
        only(Way::Mute(Mute::Straight), Fits::Tune),
        only(Way::Mute(Mute::Cup), Fits::Backing),
    ],
    middle: &[
        on(Way::Tech(Shake), Peak),
        on(Way::Fall(-500.0), PhraseEnd),
        on(Way::Doit(300.0), PhraseEnd),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Vibrato(14.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        only(Way::Wah, LongTune),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Glide, Joined),
        on(Way::Bend(-70.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-600.0)],
    restrike: 0.7,
    reads: Reads {
        // (from the second on: its second form's, THE ROYAL TREATMENT)
        plain_hits: &["piston", "roll", "ta", "taaa", "yank", "whap"],
        lights: &["punch"],
        // (the last three are its second form's: their own events say how long)
        moves: &[
            ("FANFARE", 0.95),
            ("DOUBLE TONGUE", 0.45),
            ("HIGH C", 2.0),
            ("KNIGHTY KNIGHT", 0.3),
            ("GUARD OF HONOR", 0.3),
            ("IF THE CROWN FITS", 0.3),
        ],
        sounds: &[],
        // the second form: the call over the carpet, and then ta, ta, TAAA, or the note that is held for it; the rug that is
        // beaten; the sword, the silence and the BONK; the guards; the great roll, the crown and the last three notes
        beats: &[
            ("tp_start", 2.1),
            ("tp_kick", 3.0),
            ("tp_yank", 2.05),
            ("tp_ta", 1.6),
            ("tp_hold", 2.1),
            ("tp_wrap", 3.6),
            ("tp_log", 1.2),
            ("tpa_start", 7.4),
            ("tpa_heave", 3.7),
            ("tpa_bonk", 1.4),
            ("tpb_start", 9.2),
            ("tpc_start", 16.0),
            ("tpc_in", 6.6),
            ("tpc_knock", 2.6),
        ],
    },
    aside: &[
        (
            "Harmonic",
            "special moves only: FANFARE's call is the natural notes; a written tune takes the usual fingering",
        ),
        (
            "Fingering",
            "special moves only: an alternate fingering is heard on a repeated pitch, which the writer never writes",
        ),
        (
            "Mute Practice",
            "special moves only: a practice mute is built to be nearly silent and would vanish under the band",
        ),
        (
            "Mute StopMute",
            "special moves only: a stopping mute is a horn's colour, kept for a move that wants a far-off trumpet",
        ),
        (
            "Mute Stopped",
            "special moves only: the hand in the bell is a horn's technique",
        ),
        ("Mute Muted", "the straight mute under its other name"),
    ],
};

static TUBA: Idiom = Idiom {
    name: "TUBA",
    tune: (41, 53),
    top: 58,
    centre: 48,
    backing: Backing::BassLine,
    back: (33, 46),
    fastest: 0.14,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongTune),
        on(Way::Swell, LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Straight), Fits::Tune),
    ],
    middle: &[
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Scoop(-120.0), PhraseStart),
        on(Way::Vibrato(10.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Glide, Joined),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-400.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["gulp", "spit", "cannon"],
        lights: &["oom", "pah"],
        moves: &[("OOMPAH", 0.6), ("BRASS WALL", 1.5), ("SUBSONIC", 2.6)],
        sounds: &[],
        beats: &[],
    },
    aside: &[
        (
            "Harmonic",
            "special moves only: OOMPAH's rip runs up the natural notes; a written line takes the usual fingering",
        ),
        (
            "Fingering",
            "special moves only: an alternate fingering is heard on a repeated pitch, which the writer never writes",
        ),
        (
            "Mute Cup",
            "special moves only: a tuba player carries a straight mute at most",
        ),
        ("Mute Harmon", "special moves only: as the cup mute"),
        ("Mute HarmonStem", "special moves only: as the cup mute"),
        ("Plunger", "special moves only: no plunger covers a tuba's bell"),
        ("Mute Practice", "special moves only: nearly silent by design"),
        ("Mute StopMute", "special moves only: a horn's colour"),
        (
            "Mute Stopped",
            "special moves only: the hand in the bell is a horn's technique",
        ),
        ("Mute Muted", "the straight mute under its other name"),
    ],
};

/// The jazz cornet: the plunger is its voice, so the wah stays once the ramp has brought it in.
static CORNET: Idiom = Idiom {
    name: "CORNET",
    tune: (58, 74),
    top: 79,
    centre: 66,
    backing: Backing::Held,
    back: (55, 65),
    fastest: 0.085,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Cup), Fits::Tune),
        only(Way::Mute(Mute::Straight), Fits::Backing),
    ],
    middle: &[
        on(Way::Wah, LongTune),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Fall(-450.0), PhraseEnd),
        on(Way::Doit(300.0), PhraseEnd),
        on(Way::Vibrato(16.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Tech(Shake), Peak),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Glide, Joined),
        on(Way::Bend(-70.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-500.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["wah", "plunger"],
        lights: &["plunger"],
        moves: &[("WA-WA", 0.9), ("DERBY HAT", 0.5), ("STOP-TIME", 0.0)],
        sounds: &[("stop", 0.25), ("break", 0.45)],
        beats: &[],
    },
    aside: &[
        NATURAL,
        FINGERING,
        (
            "Mute Harmon",
            "special moves only: this cornet's colours are the cup and the plunger; a harmon would hide them",
        ),
        ("Mute HarmonStem", "special moves only: as the harmon"),
        PRACTICE,
        STOP_MUTE,
        STOPPED,
        MUTED,
    ],
};

/// The flugelhorn: played open and warm, so no mute is placed; its showy ways are the soft ones.
static FLUGELHORN: Idiom = Idiom {
    name: "FLUGELHORN",
    tune: (55, 72),
    top: 77,
    centre: 64,
    backing: Backing::Held,
    back: (52, 62),
    fastest: 0.1,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Vibrato(16.0), LongTune),
        on(Way::Scoop(-120.0), PhraseStart),
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Tech(Growl), LongTune),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-400.0)],
    restrike: 0.6,
    reads: Reads {
        // the first form's claps; the second form's lamp
        plain_hits: &["wingbeat", "key", "bonk", "wing", "pop"],
        lights: &["clap"],
        moves: &[
            ("FLANKING CALL", 0.5),
            ("FEATHER SHOWER", 0.9),
            ("TAKE WING", 0.0),
            ("LOOSE THREAD", 1.0),
            ("GLOW UP", 1.0),
            ("BIG LAMP", 1.0),
        ],
        sounds: &[("take_wing", 0.45), ("wing_clap", 1.1)],
        // the moth has a tune of its own: a line of it to every lamp, a verse to every special
        beats: &[
            ("fh_click", 4.0),
            ("fh_pop", 2.6),
            ("fha_start", 8.8),
            ("fhb_start", 8.6),
            ("fhc_start", 17.0),
        ],
    },
    aside: &[
        NATURAL,
        FINGERING,
        (
            "Mute Straight",
            "special moves only: a flugelhorn is played open; its dark tone is the point of it",
        ),
        ("Mute Cup", "special moves only: as the straight mute"),
        ("Mute Harmon", "special moves only: as the straight mute"),
        ("Mute HarmonStem", "special moves only: as the straight mute"),
        ("Plunger", "special moves only: as the straight mute"),
        PRACTICE,
        STOP_MUTE,
        STOPPED,
        MUTED,
    ],
};

/// The horn: the hand in the bell is its own quiet colour, lip trills and rips its showy ones.
static HORN: Idiom = Idiom {
    name: "HORN",
    tune: (56, 72),
    top: 77,
    centre: 65,
    backing: Backing::Held,
    back: (50, 62),
    fastest: 0.11,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Stopped), Fits::Backing),
        only(Way::Mute(Mute::Straight), Fits::Tune),
    ],
    middle: &[
        on(Way::Glide, Joined),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Fall(-400.0), PhraseEnd),
        on(Way::Doit(250.0), PhraseEnd),
        on(Way::Vibrato(8.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Shake), Peak),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Growl), LongTune),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-500.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["echo"],
        lights: &["echo_call"],
        // FINAL FLICK is shown as FLASHOVER in the reworked Horn's fights (its second form)
        moves: &[
            ("STOPPED HORN", 0.65),
            ("HORN RIP", 0.9),
            ("FINAL FLICK", 0.45),
            ("FLASHOVER", 0.45),
        ],
        sounds: &[("flick", 0.3)],
        beats: &[],
    },
    aside: &[
        NATURAL,
        FINGERING,
        ("Mute Cup", "special moves only: no cup mute is made for a horn"),
        ("Mute Harmon", "special moves only: as the cup mute"),
        ("Mute HarmonStem", "special moves only: as the cup mute"),
        (
            "Plunger",
            "special moves only: the hand does a plunger's work in a horn's bell",
        ),
        PRACTICE,
        (
            "Mute StopMute",
            "special moves only: on the written part the hand stops the horn",
        ),
        MUTED,
    ],
};

/// The mellophone: a marching horn, bright, with falls off the top of a phrase.
static MELLOPHONE: Idiom = Idiom {
    name: "MELLOPHONE",
    tune: (57, 74),
    top: 81,
    centre: 65,
    backing: Backing::Held,
    back: (53, 64),
    fastest: 0.1,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Straight), Fits::Backing),
    ],
    middle: &[
        on(Way::Fall(-500.0), PhraseEnd),
        on(Way::Doit(300.0), PhraseEnd),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Vibrato(10.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Tech(Shake), Peak),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Glide, Joined),
        on(Way::Bend(-70.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-600.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["slapback"],
        lights: &["slap"],
        // STADIUM ECHO holds a top note on every lap for as long as it echoes
        moves: &[("HORNS UP", 0.0), ("PRESS BOX", 1.0), ("STADIUM ECHO", 0.0)],
        sounds: &[],
        beats: &[("stadium_echo", 8.0)],
    },
    aside: &[
        NATURAL,
        FINGERING,
        (
            "Mute Cup",
            "special moves only: a marching horn carries a straight mute at most",
        ),
        ("Mute Harmon", "special moves only: as the cup mute"),
        ("Mute HarmonStem", "special moves only: as the cup mute"),
        ("Plunger", "special moves only: as the cup mute"),
        PRACTICE,
        STOP_MUTE,
        STOPPED,
        MUTED,
    ],
};

/// The trombone: the slide is its voice, so the glide comes in at the middle level and stays; it has no valves
/// to half press.
static TROMBONE: Idiom = Idiom {
    name: "TROMBONE",
    tune: (46, 63),
    top: 68,
    centre: 55,
    backing: Backing::Held,
    back: (41, 53),
    fastest: 0.12,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Cup), Fits::Backing),
        only(Way::Mute(Mute::Straight), Fits::Tune),
    ],
    middle: &[
        on(Way::Glide, Joined),
        on(Way::Scoop(-200.0), PhraseStart),
        on(Way::Fall(-600.0), PhraseEnd),
        on(Way::Doit(300.0), PhraseEnd),
        on(Way::Vibrato(12.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        only(Way::Wah, LongTune),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-100.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-400.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["blade", "splat", "bonk", "rope_slam", "clip"],
        lights: &["thrust"],
        // (LOOK DOWN and JUST PAINT are its second form's: their own events say how long)
        moves: &[
            ("SAD TROMBONE", 1.5),
            ("POWER SLIDE", 0.5),
            ("PEDAL TONE", 1.0),
            ("LOOK DOWN", 0.3),
            ("JUST PAINT", 0.3),
        ],
        sounds: &[("slam", 0.5)],
        // the second form, THE ARTIST: from the wrong turn to the BONK, and the growl the enemy flies on; what a plate
        // says; the sad face; the hole, the fall and the THUD; the canvas and the train
        beats: &[
            ("tb_wind", 2.98),
            ("tb_look", 1.05),
            ("tb_bonk", 1.6),
            ("tb_says", 1.2),
            ("tba_start", 8.2),
            ("tbb_start", 4.6),
            ("tbb_under", 3.0),
            ("tbb_oh", 3.2),
            ("tbb_fall", 2.0),
            ("tbb_pull", 2.1),
            ("tbb_thud", 1.6),
            ("tbc_start", 15.8),
        ],
    },
    aside: &[
        (
            "HalfValve",
            "special moves only: a slide trombone has no valves to half press",
        ),
        NATURAL,
        FINGERING,
        (
            "Mute Harmon",
            "special moves only: its colours are the cup, the straight and the plunger",
        ),
        ("Mute HarmonStem", "special moves only: as the harmon"),
        PRACTICE,
        STOP_MUTE,
        STOPPED,
        MUTED,
    ],
};

/// The bass trumpet: a trumpet an octave down, the trombone's length of tube on valves. Its lines are calls, played
/// straight and bright: a hard tongue, a narrow vibrato only on its longest notes, and the shake and the growl kept
/// for the peaks.
static BASS_TRUMPET: Idiom = Idiom {
    name: "BASS TRUMPET",
    tune: (46, 63),
    top: 70,
    centre: 55,
    backing: Backing::Held,
    back: (41, 52),
    fastest: 0.11,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Stop, Short),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        only(Way::Mute(Mute::Straight), Fits::Tune),
        only(Way::Mute(Mute::Cup), Fits::Backing),
    ],
    middle: &[
        on(Way::Tongue(BackTongue), Run),
        on(Way::Scoop(-100.0), PhraseStart),
        on(Way::Fall(-400.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Vibrato(8.0), LongTune),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Glide, Joined),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-300.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["chain", "throw"],
        lights: &["bt_throw"],
        moves: &[
            ("VALKYRIE RIDE", 0.3),
            ("SHIELD CHARGE", 0.3),
            ("SPLITTING THE ANVIL", 0.5),
        ],
        sounds: &[("bk_lane", 0.75), ("bs_lock", 0.4), ("bs_go", 0.6), ("ba_split", 0.8)],
        beats: &[],
    },
    aside: &[
        NATURAL,
        FINGERING,
        (
            "Mute Harmon",
            "special moves only: a bass trumpet player carries a trombone's straight and cup mutes",
        ),
        ("Mute HarmonStem", "special moves only: as the harmon"),
        ("Plunger", "special moves only: as the harmon"),
        PRACTICE,
        ("Mute StopMute", "this horn plays it as the open horn"),
        ("Mute Stopped", "this horn plays it as the open horn"),
        MUTED,
    ],
};

/// The bass trombone: the bottom of the trombone choir. It walks the bass, smooth on the slide, soft and dark most of
/// the way; its smears, falls and the plunger come in as the fight warms up, and the blare (growl, flutter, sforzando)
/// is kept for the hardest bars. Its row of stones, its hymn, its tower and its silence are its own: the written part
/// rests under them.
static BASS_TROMBONE: Idiom = Idiom {
    name: "BASS TROMBONE",
    tune: (41, 58),
    top: 64,
    centre: 49,
    backing: Backing::BassLine,
    back: (34, 46),
    fastest: 0.14,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Cup), Fits::Backing),
        only(Way::Mute(Mute::Straight), Fits::Tune),
    ],
    middle: &[
        on(Way::Glide, Joined),
        on(Way::Scoop(-250.0), PhraseStart),
        on(Way::Fall(-700.0), PhraseEnd),
        on(Way::Doit(250.0), PhraseEnd),
        on(Way::Vibrato(8.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        only(Way::Wah, LongTune),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-100.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-700.0)],
    restrike: 0.65,
    reads: Reads {
        plain_hits: &["tombstone", "doorstep"],
        lights: &["gs_lock"],
        moves: &[("CONDOLENCES.", 0.3), ("MIND THE STEP.", 0.3), ("LAST LAUGH!", 0.5)],
        sounds: &[],
        // the walk down to the slab (the slab's own hit is the written part's to mark, over its pedal); the hymn and the
        // landing, then bump by bump to the clap; the tower to its last blast; the silence and the slam
        beats: &[
            ("gs_tap", 0.95),
            ("gs_wreath", 2.4),
            ("gs_bump", 1.0),
            ("gs_mon", 7.9),
            ("gs_laugh", 9.5),
        ],
    },
    aside: &[
        (
            "HalfValve",
            "special moves only: its two valves are there for the low notes; its smears are the slide's",
        ),
        NATURAL,
        FINGERING,
        (
            "Mute Harmon",
            "special moves only: its colours are the cup, the straight and the plunger",
        ),
        ("Mute HarmonStem", "special moves only: as the harmon"),
        PRACTICE,
        STOP_MUTE,
        STOPPED,
        MUTED,
    ],
};

/// The baritone horn: a tenor voice of the band. Its closed triangle keeps its own whole chord over the written
/// note of the hit.
static BARITONE_HORN: Idiom = Idiom {
    name: "BARITONE HORN",
    tune: (48, 65),
    top: 70,
    centre: 57,
    backing: Backing::Held,
    back: (46, 56),
    fastest: 0.11,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Swell, LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Straight), Fits::Tune),
        only(Way::Mute(Mute::Cup), Fits::Backing),
    ],
    middle: &[
        on(Way::Vibrato(12.0), LongTune),
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Scoop(-120.0), PhraseStart),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Glide, Joined),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-400.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["chord", "yank", "crash", "dong", "whirl"],
        lights: &["cap_land"],
        moves: &[
            ("INVERSION", 0.0),
            ("SUSPENSION", 0.0),
            ("NOT A EUPHONIUM", 0.0),
            ("POINT TAKEN", 0.0),
            ("LOVE AT FIRST SIGHT", 0.0),
            ("THE ROSE", 0.0),
        ],
        sounds: &[("suspend", 1.2), ("resolve", 0.7), ("rope_start", 3.0)],
        beats: &[
            ("bh_call", 2.0),
            ("bh_lock", 2.5),
            ("bhp_start", 7.0),
            ("bhl_start", 9.0),
            ("bhr_start", 10.5),
        ],
    },
    aside: &[
        NATURAL,
        FINGERING,
        (
            "Mute Harmon",
            "special moves only: a band baritone carries a straight or a cup mute",
        ),
        ("Mute HarmonStem", "special moves only: as the harmon"),
        ("Plunger", "special moves only: as the harmon"),
        PRACTICE,
        ("Mute StopMute", "this horn plays it as the open horn"),
        ("Mute Stopped", "this horn plays it as the open horn"),
        MUTED,
    ],
};

/// The euphonium: the band's singing tenor, a wide vibrato on its long notes.
static EUPHONIUM: Idiom = Idiom {
    name: "EUPHONIUM",
    tune: (54, 67),
    top: 72,
    centre: 60,
    backing: Backing::Held,
    back: (46, 58),
    fastest: 0.11,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Swell, LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Straight), Fits::Tune),
    ],
    middle: &[
        on(Way::Vibrato(14.0), LongTune),
        on(Way::Scoop(-120.0), PhraseStart),
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Glide, Joined),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-400.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["shell"],
        lights: &["mortar"],
        moves: &[("IDENTITY CRISIS", 0.8), ("MARCHING ORDERS", 0.9), ("NOT A TUBA", 0.0)],
        sounds: &[("barrage", 1.5), ("slam", 0.5), ("switch", 0.4)],
        // the reworked Euphonium's: the marching band's oom-pah, the call until it changes places, the big one's
        // pedal and its landing
        beats: &[("band", 4.0), ("switch_call", 2.5), ("big_one", 4.0), ("big_boom", 1.2)],
    },
    aside: &[
        NATURAL,
        FINGERING,
        (
            "Mute Cup",
            "special moves only: a euphonium player carries a straight mute at most",
        ),
        ("Mute Harmon", "special moves only: as the cup mute"),
        ("Mute HarmonStem", "special moves only: as the cup mute"),
        ("Plunger", "special moves only: no plunger covers a euphonium's bell"),
        PRACTICE,
        STOP_MUTE,
        STOPPED,
        MUTED,
    ],
};

/// The sousaphone: the marching bass. No mute is made for its bell.
static SOUSAPHONE: Idiom = Idiom {
    name: "SOUSAPHONE",
    tune: (38, 51),
    top: 56,
    centre: 45,
    backing: Backing::BassLine,
    back: (31, 43),
    fastest: 0.15,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongTune),
        on(Way::Swell, LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Scoop(-120.0), PhraseStart),
        on(Way::Vibrato(8.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Glide, Joined),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-300.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["trample", "blast"],
        lights: &["drill_step"],
        moves: &[("HORN FLASH", 0.8), ("COMPANY FRONT", 0.0), ("DOUBLE TIME", 0.0)],
        sounds: &[("company_front", 3.0)],
        beats: &[],
    },
    aside: &[
        NATURAL,
        FINGERING,
        (
            "Mute Straight",
            "special moves only: no mute is made for a sousaphone's bell",
        ),
        ("Mute Cup", "special moves only: as the straight mute"),
        ("Mute Harmon", "special moves only: as the straight mute"),
        ("Mute HarmonStem", "special moves only: as the straight mute"),
        ("Plunger", "special moves only: as the straight mute"),
        PRACTICE,
        STOP_MUTE,
        STOPPED,
        MUTED,
    ],
};

/// The ophicleide: a keyed bass horn. It takes no mute, and the clap of its keys is its bite's own sound.
static OPHICLEIDE: Idiom = Idiom {
    name: "OPHICLEIDE",
    tune: (43, 60),
    top: 67,
    centre: 52,
    backing: Backing::BassLine,
    back: (36, 48),
    fastest: 0.13,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongTune),
        on(Way::Swell, LongBacking),
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Vibrato(8.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Glide, Joined),
        on(Way::Bend(-80.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-400.0)],
    restrike: 0.6,
    reads: Reads {
        // (the bite, the crack and the rest are its second form's WHIPLASH)
        plain_hits: &["clap", "husk", "bite", "crack", "rip", "spin", "double", "back"],
        lights: &["clap"],
        // the reworked Ophicleide's (its second form, the most famous snake in the world) show as FORBIDDEN FRUIT,
        // SNAKE and BAD HAIR DAY; how long they sound is below, in beats
        moves: &[
            ("SHED SKIN", 0.4),
            ("CONSTRICT", 0.0),
            ("THE SERPENT", 0.0),
            ("FORBIDDEN FRUIT", 1.0),
            ("SNAKE", 1.0),
            ("BAD HAIR DAY", 1.0),
        ],
        sounds: &[
            ("coil", 0.8),
            ("squeeze", 0.4),
            ("uncoil", 0.25),
            ("serpent_rise", 1.0),
            ("serpent_go", 3.4),
        ],
        // from the rattle to the slam, the horn's whole run and the crack; when it plays dead; the specials, silences
        // and all (an apple begins, and from where the snake points at the enemy it goes on), Medusa's crumbling too
        beats: &[
            ("op_lock", 2.5),
            ("op_dead", 2.0),
            ("opa_start", 6.0),
            ("opa_point", 4.0),
            ("opb_start", 14.0),
            ("opc_start", 16.0),
        ],
    },
    aside: &[
        NATURAL,
        FINGERING,
        (
            "KeyClick",
            "special moves only: the clap of the keys is its bite's own sound, made beside the written part",
        ),
        ("Mute Straight", "it takes no mute: any mute plays the open horn"),
        ("Mute Cup", "as the straight mute"),
        ("Mute Harmon", "as the straight mute"),
        ("Mute HarmonStem", "as the straight mute"),
        ("Plunger", "as the straight mute"),
        ("Mute Practice", "as the straight mute"),
        ("Mute StopMute", "as the straight mute"),
        ("Mute Stopped", "as the straight mute"),
        MUTED,
    ],
};

/// The cimbasso: a contrabass trombone on valves, and the bass of the fight. Its part is a bass line of short, brassy
/// stabs and long notes that swell or are struck and drop away; on its own turns it leads, in long legato leaps the
/// valves make easy. The tongue is good for sixteenths up to about 130 beats a minute, and past that hardly at all
/// (the double tongue is slow to speak on so big a mouthpiece, so it waits for the heavy level). It uses a lot of air:
/// it breathes sooner than the tuba. The flutter comes easily to it, so that is its showy sound, with the half-valve
/// smear; the pedal note swelled into a blast is its moves' own.
static CIMBASSO: Idiom = Idiom {
    name: "CIMBASSO",
    tune: (37, 55),
    top: 65,
    centre: 45,
    backing: Backing::BassLine,
    back: (29, 42),
    fastest: 0.12,
    breath: Some(1.5),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Stop, Short),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        only(Way::Mute(Mute::Straight), Fits::Tune),
        only(Way::Mute(Mute::Cup), Fits::Backing),
    ],
    middle: &[
        on(Way::Sforzando, LongBacking),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Fall(-400.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Vibrato(7.0), LongTune),
    ],
    heavy: &[
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Glide, Joined),
        on(Way::Tech(Growl), LongTune),
        on(Way::Bend(-80.0), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-400.0)],
    restrike: 0.8,
    reads: Reads {
        plain_hits: &["house", "shutter"],
        lights: &["cs_up"],
        moves: &[("MIND THE GLASS", 0.3), ("WRONG DOOR", 0.6), ("FULL HOUSE", 0.4)],
        // (a blast is its own low note: the written part keeps out of its way)
        sounds: &[
            ("cg_dash", 0.3),
            ("cg_crash", 0.7),
            ("cd_bat", 0.3),
            ("cd_lit", 0.3),
            ("ch_storey", 0.3),
        ],
        beats: &[("cs_blow", 1.4), ("cs_toot", 0.8), ("cd_slam", 1.4), ("ch_blow", 3.0)],
    },
    aside: &[
        (
            "Harmonic",
            "special moves only: the pedal is the blast of its moves; a written line takes the usual fingering",
        ),
        FINGERING,
        (
            "Mute Harmon",
            "special moves only: a cimbasso player carries a contrabass trombone's straight and cup mutes",
        ),
        ("Mute HarmonStem", "special moves only: as the harmon"),
        ("Plunger", "special moves only: as the harmon"),
        PRACTICE,
        ("Mute StopMute", "this horn plays it as the open horn"),
        ("Mute Stopped", "this horn plays it as the open horn"),
        MUTED,
    ],
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighters::cimbasso::voice::REGISTER;

    /// What the list's tests ask of a sheet (`the_ranges_hold_together`,
    /// `every_technique_of_the_playing_guide_is_on_the_sheet`), of the CIMBASSO's while it waits for its fighter.
    #[test]
    fn the_cimbassos_sheet_is_ready_for_its_fighter() {
        let i = &CIMBASSO;
        assert!(i.uses().all(|(level, u)| !u.way.showy() || level >= 1));
        for level in [1, 2] {
            assert!(i.uses().any(|(l, u)| l == level && u.way.showy()), "level {level}");
        }
        assert!(
            i.uses()
                .all(|(level, u)| !matches!(u.way, Way::Mute(_)) || (level == 0 && u.only))
        );
        assert!(REGISTER.0 - 5 <= i.tune.0 && i.top == REGISTER.1 && i.back.0 == REGISTER.0);
        assert!(i.tune.1 - i.tune.0 >= 12 && i.top - i.tune.1 >= 5);
        assert!((i.tune.0..=i.tune.1).contains(&i.centre));
        assert!(i.back.1 - i.back.0 >= 9 && i.back.1 <= i.tune.1);
        // every technique the tuba's sheet names is on this one too: the brass rows of the playing guide
        let named = i.named();
        for row in TUBA.named() {
            assert!(named.contains(&row), "{row} is not on the sheet");
        }
    }
}
