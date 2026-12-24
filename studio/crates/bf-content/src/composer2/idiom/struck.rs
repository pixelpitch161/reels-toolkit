//! The strikers' sheets: MARIMBA, GLOCKENSPIEL and VIBRAPHONE against their tables of the playing guide, TIMPANI, SNARE
//! DRUM, BASS DRUM and the DRUMS kit against theirs under "Today's drums".
//!
//! A marimba plays the chord under the other fighter's tune, four mallets at once, a vibraphone lets it ring under
//! its pedal and its motor, and the timpani play a bass line on their kettles. A glockenspiel backs with a music box,
//! broken chords under a cloth, and has its tune on the high bars. The three drums have no tune to write:
//! each plays a groove under the other fighter's tune (its [`Kit`]) and a rhythmic phrase on its own turns, bent onto
//! its hits as any tune is. Their strokes keep the balance their voices have (a ghost note is quiet because it is
//! struck softly), so the player does not level them.
//!
//! After Aedan's rule for the organ and the piano (2026-12-03: an instrument plays what sounds like itself), the
//! ways that turn a striker into something else are set aside: a bar's bow and shaft click, the vibraphone's and the
//! timpani's harmonics, the timpani's dead centre, a snare with its snares off, sticks on a bass drum's hoop.

use bf_sound::voice::engine2::play::{Mallet, Mute, Technique};

use super::super::fight_map::Reads;
use super::Fits::{self, LongTune, Peak, PhraseEnd, PhraseStart, Short};
use super::{Backing, Idiom, Kit, Way, on, only};

/// Every striker's sheet.
pub(super) static SHEETS: &[&Idiom] = &[
    &MARIMBA,
    &GLOCKENSPIEL,
    &TIMPANI,
    &DRUMS,
    &SNARE_DRUM,
    &BASS_DRUM,
    &VIBRAPHONE,
];

static MARIMBA: Idiom = Idiom {
    name: "MARIMBA",
    tune: (60, 81),
    top: 96,
    centre: 72,
    // four mallets: three under the hands at once
    backing: Backing::Chords {
        voices: 3,
        spread_ms: 0,
        strum: false,
        under: 0,
    },
    back: (48, 67),
    fastest: 0.05,
    breath: None,
    light: &[
        // soft yarn early, every other phrase; a short note is damped by the hand
        only(Way::Mallet(Mallet::SoftYarn), Fits::Tune),
        on(Way::Stop, Short),
    ],
    middle: &[
        // a long note is rolled, as a marimba holds one
        on(Way::Tech(Technique::Roll), LongTune),
        on(Way::Roll, PhraseStart),
        on(Way::Octave, Peak),
    ],
    heavy: &[
        on(Way::Mallet(Mallet::HardYarn), Fits::Tune),
        on(Way::Tech(Technique::DeadStroke), Short),
        on(Way::Octave, LongTune),
        on(Way::Roll, PhraseEnd),
    ],
    heavy_hit: &[Way::Octave, Way::Roll],
    restrike: 0.7,
    reads: Reads {
        // (the second form's mallet is one, and whatever it finds with it is its ordinary attack)
        plain_hits: &[
            "mallet",
            "whack",
            "burst",
            "clip",
            "backswing",
            "backhand",
            "pat",
            "four",
            "twang",
            "off_rope",
            "slider",
            "rope_slam",
        ],
        lights: &["mallet", "mallet_bounce"],
        // FIVE OCTAVES' mallets keep their own run; TREMOLO is its roll, DEAD STROKE its thud. The second form plays a line
        // of a tune of its own into every whack, and its moves are scenes with their own music: it rests through them
        moves: &[
            ("FIVE OCTAVES", 0.5),
            ("TREMOLO", 1.0),
            ("DEAD STROKE", 0.3),
            ("NO PEEKING", 0.0),
            ("YOUR TURN", 0.0),
            ("GRANDMA'S TURN", 0.0),
            ("EVERYBODY'S TURN", 0.0),
        ],
        sounds: &[],
        beats: &[
            ("mb_bar", 3.9),
            ("mba_start", 6.0),
            // (what is left of the long one)
            ("mba_post", 4.9),
            ("mbb_start", 11.0),
            ("mbc_start", 14.0),
        ],
    },
    aside: &[
        (
            "Where it is struck",
            "left at the player's usual spot: the bar's end is thin, and its middle loses the overtone that makes \
             it a marimba",
        ),
        (
            "Shaft",
            "left out: a dry click with hardly a note in it does not sound like a marimba",
        ),
        (
            "Bowed",
            "left out: a bowed bar is a held whistle, not a marimba's stroke",
        ),
        (
            "Mute Muted",
            "the hand's damping is on the sheet as the short stopped note",
        ),
        ("As short as it goes", "the dead stroke is its short note"),
    ],
};

static GLOCKENSPIEL: Idiom = Idiom {
    name: "GLOCKENSPIEL",
    // F5 to A6: above that a phone makes steel sharp
    tune: (77, 93),
    top: 108,
    centre: 84,
    // a music box under the other's tune
    backing: Backing::Arp,
    back: (77, 89),
    fastest: 0.06,
    breath: None,
    light: &[
        // rubber balls early, every other phrase; a cloth lies on the bars while it backs
        only(Way::Mallet(Mallet::Rubber), Fits::Tune),
        only(Way::Mute(Mute::Muted), Fits::Backing),
        on(Way::Stop, Short),
    ],
    middle: &[
        // steel rings by itself: a roll is for a long note only
        on(Way::Tech(Technique::Roll), LongTune),
        on(Way::Roll, PhraseStart),
        on(Way::Octave, Peak),
        // a hand waved over the last note
        on(Way::Vibrato(20.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Mallet(Mallet::Brass), Fits::Tune),
        on(Way::Octave, LongTune),
        on(Way::Tech(Technique::DeadStroke), Short),
        on(Way::Roll, PhraseEnd),
    ],
    heavy_hit: &[Way::Octave, Way::Roll],
    restrike: 0.6,
    reads: Reads {
        // a phrase's hit; each bar it flies off on the way there rings by itself
        plain_hits: &["ricochet"],
        lights: &["gr_ting"],
        // its specials are scenes of their own, with their own tunes: it rests through them
        moves: &[("MAGIC BELLS", 0.0), ("JOUST", 0.0), ("RING THE BELL", 0.0)],
        sounds: &[],
        beats: &[("gm_start", 9.0), ("gj_start", 10.5), ("gh_start", 9.0)],
    },
    aside: &[
        (
            "Where it is struck",
            "left at the player's usual spot: the bar's end is thin and sharp, and its middle loses the ting",
        ),
        (
            "Shaft",
            "left to its moves: a dry click with hardly a note in it, the ticking of JOUST's clockwork",
        ),
        (
            "Bowed",
            "left out: a bowed bar is a held whistle that takes half a second to speak",
        ),
        (
            "Pedal",
            "its notes ring on by themselves until the chord changes, and the part lifts the pedal there",
        ),
        ("As short as it goes", "the dead stroke is its short note"),
        (
            "Mallets of yarn, felt, wood, the hand",
            "left out: too soft to make steel speak, or a rattle on it",
        ),
    ],
};

static TIMPANI: Idiom = Idiom {
    name: "TIMPANI",
    tune: (40, 52),
    top: 57,
    centre: 45,
    backing: Backing::BassLine,
    back: (38, 52),
    fastest: 0.09,
    breath: None,
    light: &[
        only(Way::Mallet(Mallet::TimpaniSoft), Fits::Tune),
        // the hand stops a short note
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Tech(Technique::Roll), LongTune),
        on(Way::Tech(Technique::Flam), PhraseStart),
        // the pedal lets the note sink at a phrase's end
        on(Way::Fall(-200.0), PhraseEnd),
    ],
    heavy: &[
        on(Way::Mallet(Mallet::TimpaniHard), Fits::Tune),
        on(Way::Tech(Technique::Drag), Peak),
        on(Way::Tech(Technique::DeadStroke), Short),
        on(Way::BendUp(200.0), PhraseStart),
    ],
    // the wooden head: the sharpest knock the kettles have
    heavy_hit: &[Way::Mallet(Mallet::TimpaniWood)],
    restrike: 0.8,
    reads: Reads {
        plain_hits: &["kettle"],
        lights: &["kettle_boom"],
        // PEDAL SLIDE's glissando lasts as long as the slide; FULL SET is a fanfare of five strokes. The second form's
        // specials are scenes of their own, with their own strokes: it rests through them
        moves: &[
            ("PEDAL SLIDE", 1.2),
            ("FULL SET", 0.0),
            ("CROSS-STICKING", 0.0),
            ("HOLY COW", 0.0),
            ("CROP CIRCLE", 0.0),
            ("MOTHERSHIP", 0.0),
        ],
        sounds: &[("pedal_slide", 1.2)],
        beats: &[
            ("full_set", 1.25),
            ("tkb_start", 8.0),
            ("tkc_start", 8.0),
            ("tkd_start", 14.0),
        ],
    },
    aside: &[
        (
            "Where it is struck",
            "left at the normal spot: the centre is a dull thud with hardly a pitch",
        ),
        (
            "Harmonic",
            "left out: the finger at the centre makes the kettle ring an octave up, thin and unlike itself",
        ),
        (
            "Mute Muted",
            "left out: a cloth on the head takes the kettle's ring away",
        ),
        ("As short as it goes", "the dead stroke is its short note"),
        (
            "Two drums at once",
            "left to its interval hits, the timpani's own special sound",
        ),
    ],
};

/// The kit's pieces by their General MIDI numbers.
mod gm {
    pub const KICK: i32 = 36;
    pub const CROSS: i32 = 37;
    pub const SNARE: i32 = 38;
    pub const FLOOR: i32 = 41;
    pub const HAT: i32 = 42;
    pub const LOW: i32 = 45;
    pub const OPEN: i32 = 46;
    pub const HIGH: i32 = 48;
}

/// The DRUMS kit: the kick on one and three and the snare on two and four, as its pulses show them; a cross-stick
/// at first, then the hi-hat between, then ghost notes and a second kick.
static KIT: Kit = Kit {
    grooves: [
        &[
            (0, gm::KICK, 80),
            (4, gm::CROSS, 70),
            (8, gm::KICK, 75),
            (12, gm::CROSS, 70),
        ],
        &[
            (0, gm::KICK, 85),
            (2, gm::HAT, 50),
            (4, gm::SNARE, 75),
            (6, gm::HAT, 50),
            (8, gm::KICK, 80),
            (10, gm::HAT, 50),
            (12, gm::SNARE, 75),
            (14, gm::HAT, 55),
        ],
        &[
            (0, gm::KICK, 90),
            (2, gm::HAT, 55),
            (4, gm::SNARE, 85),
            (6, gm::HAT, 55),
            (7, gm::SNARE, 20),
            (8, gm::KICK, 80),
            (10, gm::KICK, 65),
            (12, gm::SNARE, 85),
            (14, gm::OPEN, 55),
        ],
    ],
    down: gm::KICK,
    back: gm::SNARE,
    fills: &[gm::SNARE, gm::HIGH, gm::LOW, gm::FLOOR],
    tick: gm::HAT,
    leans: [100, 100, 100],
    heavy: Some(gm::SNARE),
    tuned: false,
    solo: false,
    stick: true,
    stroke_ms: None,
};

static DRUMS: Idiom = Idiom {
    name: "DRUMS",
    // (a kit has no tune: its phrases move over the pieces of its `Kit`)
    tune: (36, 48),
    top: 57,
    centre: 38,
    backing: Backing::Groove(&KIT),
    back: (36, 46),
    fastest: 0.05,
    breath: None,
    light: &[],
    middle: &[
        on(Way::Tech(Technique::Flam), PhraseStart),
        on(Way::Tech(Technique::Drag), Peak),
    ],
    heavy: &[
        on(Way::Tech(Technique::Roll), LongTune),
        on(Way::Tech(Technique::Flam), PhraseEnd),
    ],
    heavy_hit: &[Way::Tech(Technique::Rimshot)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["pulse"],
        lights: &[],
        // DRUM ROLL is a bar of sixteenths into a crash; CRASH CYMBAL rings under the part; DOUBLE KICK's whoosh
        // leads to its stomp. The other three are its second form's (the wind-up drummer, whose part plays its groove itself)
        moves: &[
            ("DRUM ROLL", 1.8),
            ("CRASH CYMBAL", 0.0),
            ("DOUBLE KICK", 0.0),
            ("HEAD EMPTY", 4.1),
            ("HAT TRICK", 6.5),
            ("ROUND OF APPLAUSE", 8.7),
        ],
        sounds: &[("slam", 0.6)],
        beats: &[],
    },
    aside: &[
        (
            "Rolls on the snare",
            "left to DRUM ROLL, the kit's own special move; a long note of a phrase is rolled on the drum it falls on",
        ),
        ("CrossStick", "in the first groove as the kit's cross-stick piece"),
        ("HatClosed", "in the grooves as the kit's closed hi-hat"),
        ("HatOpen", "in the last groove, before the bar line"),
        (
            "HatHalf, FootChick, FootSplash, Bell, the ride",
            "left out for now: the kit keeps time on its closed hi-hat, as its pulses do on the beat",
        ),
        (
            "Brushes, felt mallets, the hand, snares off",
            "left out: the kit is played with sticks, snares on, all fight",
        ),
        ("DeadStroke, muffled, choked", "left out: the kit's drums ring"),
    ],
};

/// The snare drum's head.
const HEAD: i32 = 72;

/// The SNARE DRUM's grooves: the backbeat, then eighths with ghost notes, then sixteenths.
static SNARE_KIT: Kit = Kit {
    grooves: [
        &[(0, HEAD, 45), (4, HEAD, 80), (8, HEAD, 45), (12, HEAD, 80)],
        &[
            (0, HEAD, 50),
            (2, HEAD, 20),
            (4, HEAD, 85),
            (6, HEAD, 20),
            (8, HEAD, 50),
            (10, HEAD, 20),
            (12, HEAD, 85),
            (14, HEAD, 25),
        ],
        &[
            (0, HEAD, 55),
            (2, HEAD, 25),
            (3, HEAD, 20),
            (4, HEAD, 90),
            (6, HEAD, 25),
            (7, HEAD, 20),
            (8, HEAD, 55),
            (10, HEAD, 25),
            (11, HEAD, 20),
            (12, HEAD, 90),
            (14, HEAD, 30),
            (15, HEAD, 25),
        ],
    ],
    down: HEAD,
    back: HEAD,
    fills: &[HEAD],
    // a snare has no kick: the low strokes are taps, the time-keeping ones ghost notes
    tick: HEAD,
    leans: [60, 100, 50],
    heavy: None,
    tuned: false,
    solo: true,
    stick: false,
    // its voice rolls a plain note held over 0.3 s
    stroke_ms: Some(250),
};

static SNARE_DRUM: Idiom = Idiom {
    name: "SNARE DRUM",
    tune: (67, 79),
    top: 84,
    centre: HEAD,
    backing: Backing::Groove(&SNARE_KIT),
    back: (67, 79),
    fastest: 0.04,
    breath: None,
    light: &[
        // early on, every other groove on the cross-stick and every other phrase with brushes
        only(Way::Tech(Technique::CrossStick), Fits::Backing),
        only(Way::Mallet(Mallet::Brush), Fits::Tune),
    ],
    middle: &[
        on(Way::Tech(Technique::Flam), PhraseStart),
        on(Way::Tech(Technique::PressRoll), LongTune),
        on(Way::Tech(Technique::Drag), Peak),
    ],
    heavy: &[
        on(Way::Tech(Technique::OpenRoll), LongTune),
        on(Way::Tech(Technique::Rimshot), PhraseEnd),
        on(Way::Tech(Technique::DeadStroke), Short),
    ],
    heavy_hit: &[Way::Tech(Technique::Rimshot)],
    restrike: 0.8,
    reads: Reads {
        plain_hits: &["stick"],
        lights: &[],
        // BUZZ ROLL's press roll lasts as long as its disc; FLAM lies under the part; RIMSHOT's crack comes with the
        // next stroke
        moves: &[("BUZZ ROLL", 1.0), ("FLAM", 0.0), ("RIMSHOT", 0.6)],
        sounds: &[],
        beats: &[],
    },
    aside: &[
        (
            "Roll",
            "the written sixteenths are single strokes already: a roll of them is what a busy phrase is",
        ),
        (
            "SnaresOff",
            "left out: with its snares off the drum rings like a high tom, not a snare",
        ),
        ("BrushSweep", "left out: the brushes tap, as the sticks do"),
        (
            "Where it is struck",
            "left at the usual spot: the edge is thin and rings",
        ),
        ("Mute Muted", "left out: a hand on the head takes the crack away"),
        ("As short as it goes", "the dead stroke is its short note"),
        (
            "Felt mallets, the hand",
            "left out: round with no click, unlike a snare",
        ),
    ],
};

/// The BASS DRUM's grooves on the chord's root (its pieces count semitones from it): every beat, as it has always
/// played, one and three the harder; then a pickup into one and into three; then pickups through the bar.
static BASS_KIT: Kit = Kit {
    grooves: [
        &[(0, 0, 80), (4, 0, 60), (8, 0, 75), (12, 0, 60)],
        &[(0, 0, 80), (4, 0, 60), (7, 0, 45), (8, 0, 75), (12, 0, 60), (15, 0, 45)],
        &[
            (0, 0, 85),
            (4, 0, 60),
            (7, 0, 45),
            (8, 0, 80),
            (10, 0, 50),
            (12, 0, 60),
            (14, 0, 50),
            (15, 0, 45),
        ],
    ],
    down: 0,
    back: 0,
    fills: &[0],
    // a bass drum keeps the low strokes and the backbeat, and leaves the time-keeping to the others
    tick: 0,
    leans: [100, 75, 0],
    heavy: None,
    tuned: true,
    solo: true,
    stick: false,
    stroke_ms: None,
};

static BASS_DRUM: Idiom = Idiom {
    name: "BASS DRUM",
    tune: (31, 43),
    top: 60,
    centre: 36,
    backing: Backing::Groove(&BASS_KIT),
    back: (31, 43),
    fastest: 0.09,
    breath: None,
    light: &[only(Way::Mallet(Mallet::TimpaniSoft), Fits::Tune)],
    middle: &[
        on(Way::Tech(Technique::Flam), PhraseStart),
        on(Way::Tech(Technique::PressRoll), LongTune),
    ],
    heavy: &[
        on(Way::Mallet(Mallet::MarchingBass), Fits::Tune),
        on(Way::Tech(Technique::Drag), Peak),
        on(Way::Tech(Technique::DeadStroke), Short),
    ],
    // a full stroke is the drum's BOOM: the heavy hit needs no more than its strength
    heavy_hit: &[],
    restrike: 0.8,
    reads: Reads {
        plain_hits: &["roll", "trap", "kick", "net", "post", "wide", "bicycle", "bonk"],
        lights: &[],
        // HEARTBEAT is two booms; DRUM ROLL thunders for its bar; 1812 OVERTURE's cannons play its hymn. (Its second form: how
        // long FOUL PLAY, DRUM HEAD and SUDDEN DEATH last is in beats, below)
        moves: &[
            ("HEARTBEAT", 0.6),
            ("DRUM ROLL", 2.0),
            ("1812 OVERTURE", 3.0),
            ("FOUL PLAY", 0.0),
            ("DRUM HEAD", 0.0),
            ("SUDDEN DEATH", 0.0),
        ],
        sounds: &[],
        // the second form is the groove itself: tip-tap, DOOM, the KICK, and what comes of it
        beats: &[
            ("bd_tap", 3.0),
            ("bd_slide", 3.0),
            ("bdf_start", 7.0),
            ("bdh_start", 8.0),
            ("bds_start", 15.0),
        ],
    },
    aside: &[
        (
            "Roll",
            "left to DRUM ROLL, its own special move, whose roll swells into the BOOM",
        ),
        ("OpenRoll", "left out: the press roll is its held note"),
        (
            "Where it is struck",
            "left at the usual spot: the centre is dull and short",
        ),
        (
            "Rimshot, CrossStick, the brushes",
            "left out: a stick on the hoop is a click, not a bass drum",
        ),
        ("Mute Muted", "left out: a hand on the head takes the boom away"),
        ("As short as it goes", "the dead stroke is its short note"),
        (
            "Kick beaters, wood, yarn, the hand",
            "left out: the felt mallets are its sound; the soft and the marching felt are on the sheet",
        ),
    ],
};

static VIBRAPHONE: Idiom = Idiom {
    name: "VIBRAPHONE",
    tune: (60, 84),
    top: 89,
    centre: 72,
    // four mallets, the pedal down: three bars ring together under the other's tune, as heavy as a piano's chord
    backing: Backing::Chords {
        voices: 3,
        spread_ms: 0,
        strum: false,
        under: 2,
    },
    back: (53, 72),
    fastest: 0.05,
    breath: None,
    light: &[
        // cool: the motor slow, the long notes and the chords ringing, soft mallets every other phrase
        on(Way::Motor(3.6), Fits::Tune),
        on(Way::Pedal(1.0), LongTune),
        on(Way::Pedal(1.0), Fits::Backing),
        only(Way::Mallet(Mallet::SoftYarn), Fits::Tune),
        // a short note is stopped by the other mallet
        on(Way::Stop, Short),
    ],
    middle: &[
        on(Way::Motor(4.6), Fits::Tune),
        on(Way::Roll, PhraseStart),
        // a hard mallet dragged on the ringing bar: the phrase's last note sinks a half step
        on(Way::Bend(-100.0), PhraseEnd),
        on(Way::Octave, Peak),
    ],
    heavy: &[
        on(Way::Motor(6.0), Fits::Tune),
        on(Way::Mallet(Mallet::HardYarn), Fits::Tune),
        on(Way::Tech(Technique::DeadStroke), Short),
        on(Way::Octave, LongTune),
        on(Way::Roll, PhraseEnd),
        // struck bent and let up into the note
        on(Way::BendUp(100.0), PhraseStart),
    ],
    // four hard mallets at once (no octave: under the low chords the instrument has no bar for it)
    heavy_hit: &[Way::Mallet(Mallet::HardYarn), Way::Roll],
    restrike: 0.7,
    reads: Reads {
        // SLEEPWALK: a step on a bar of the road, the SMACK and the ropes after it, the jab as it fetches its cap
        plain_hits: &["walkstep", "smack", "rope_slam", "jab"],
        lights: &[],
        // the sheep's boings, the plate's strokes and the dream's tune make their own room as they come (below)
        moves: &[("COUNTING SHEEP", 1.0), ("VIBE CHECK", 1.0), ("SWEET DREAMS", 1.0)],
        sounds: &[],
        // the road's phrase from its first bar to the SMACK, and the flight that plays it backwards to the ropes; the
        // sheep and the wolf's leap, the bite and its shakes, the trot home and the pat; the whole plate, whose three
        // long notes are a line of their own, and its verdict; the whole dream, for its two silences are part of the
        // joke
        beats: &[
            ("vb_road", 4.0),
            ("vb_smack", 2.0),
            ("vs_start", 6.0),
            ("vs_bite", 2.0),
            ("vb_fetch", 2.5),
            ("vp_start", 10.0),
            ("vp_verdict", 2.0),
            ("vb_tune", 14.0),
        ],
    },
    aside: &[
        (
            "Half pedal",
            "left out: the felt is off the bars or on them; half way it only blurs the note into the next chord",
        ),
        (
            "Where it is struck",
            "left at the player's usual spot: the bar's end is thin, and its middle loses the overtone that makes it \
             ring like metal",
        ),
        (
            "Roll",
            "left out: a marimba must roll to hold a note; a vibraphone's bar rings on by itself, and waves",
        ),
        (
            "Shaft",
            "left out: a dry click with hardly a note in it does not sound like a vibraphone",
        ),
        (
            "Bowed",
            "left to VIBE CHECK, its own special move: in a line the bow speaks too late, and swells like a glass",
        ),
        (
            "Harmonic",
            "left out: two octaves over the note, thin and unlike itself",
        ),
        (
            "Mute Muted",
            "the hand's damping is on the sheet as the short stopped note",
        ),
        ("As short as it goes", "the dead stroke is its short note"),
        ("Scoop", "on the sheet as the bend let up into a phrase's first note"),
        (
            "Flam",
            "left out: on bars a stroke before the beat is a grace note, which the line already has",
        ),
        ("Drag", "left out with the flam"),
    ],
};
