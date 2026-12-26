//! The bowed strings' sheets: VIOLIN, VIOLA, CELLO, CONTRABASS and OCTOBASS, against "The bowed strings'
//! techniques" of the playing guide.
//!
//! A bow has no breath to take. Its quiet colours are the mute on the bridge, the bow over the fingerboard and a
//! plucked phrase; its showy ways are the tremolo, the bow by the bridge, the wood of the bow, the snapped string
//! and the slides of the finger. The two basses play the bass line under the other fighter's tune: the contrabass
//! plucks it, as a band's bass walks, and the octobass bows it, as it plays today.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::super::fight_map::Reads;
use super::Fits::{self, Joined, LongBacking, LongTune, Peak, PhraseEnd, PhraseStart, Run, Short};
use super::{Backing, Idiom, Way, on, only};
use Technique::{Arco, ColLegno, ColLegnoTratto, LeftHandPizz, Martele, Pizzicato, Slap, SnapPizz, Spiccato, Tremolo};

/// The bow by the bridge (sul ponticello) and over the fingerboard (sul tasto), as parts of the string from the
/// bridge.
const PONTICELLO: Way = Way::Bow(0.04);
const TASTO: Way = Way::Bow(0.24);

/// Why a technique of the guide stays off a written part, where the reason is the same on several strings.
const HARMONIC: (&str, &str) = (
    "Harmonic",
    "special moves only: it sounds an octave or more over the written note, and the tune keeps out of the top",
);
const WHICH_STRING: (&str, &str) = (
    "Which string",
    "the player's usual string: the same note comes back with the same colour each time",
);
const CLIPPED: (&str, &str) = (
    "As short as it goes",
    "special moves only: the part's shortest notes are the bounced bow and the wood's tick",
);
const CHOKED: (&str, &str) = (
    "Choked",
    "the bounced bow is the part's short note, and it rings free as a player leaves it",
);
const NO_BOUNCE: (&str, &str) = (
    "Spiccato",
    "the bow is too heavy to bounce at the tune's speed: its short notes are damped by the hand",
);
const NO_LEFT_HAND: (&str, &str) = (
    "LeftHandPizz",
    "the strings are too heavy for the stopping hand to pluck inside a run",
);

const NO_SNAP: (&str, &str) = (
    "SnapPizz",
    "the basses' snapped string is the slap: on strings this heavy the bare snap is a crack far over the note",
);

/// Every bowed string's sheet.
pub(super) static SHEETS: &[&Idiom] = &[&VIOLIN, &VIOLA, &CELLO, &CONTRABASS, &OCTOBASS];

static VIOLIN: Idiom = Idiom {
    name: "VIOLIN",
    tune: (62, 81),
    top: 93,
    centre: 72,
    backing: Backing::Held,
    back: (55, 69),
    fastest: 0.06,
    breath: None,
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(Spiccato), Short),
        on(Way::Vibrato(16.0), LongTune),
        only(Way::Mute(Mute::Muted), Fits::Tune),
        only(TASTO, Fits::Tune),
        only(Way::Tech(Pizzicato), Fits::Tune),
    ],
    middle: &[
        on(Way::Tech(Tremolo), LongTune),
        on(Way::Glide, Joined),
        on(Way::Tongue(Martele), PhraseStart),
        on(Way::Tech(ColLegnoTratto), PhraseEnd),
        on(Way::Scoop(-100.0), Peak),
    ],
    heavy: &[
        on(PONTICELLO, LongTune),
        on(Way::Tech(SnapPizz), PhraseStart),
        on(Way::Tech(ColLegno), Short),
        on(Way::Tech(LeftHandPizz), Run),
        on(Way::Fall(-200.0), PhraseEnd),
        on(Way::Bend(-50.0), LongTune),
    ],
    heavy_hit: &[Way::Tech(Tremolo), Way::Scoop(-200.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["blade"],
        lights: &["wall"],
        moves: &[("PIZZICATO", 0.6), ("TREMOLO", 0.3), ("SCREECH", 1.9)],
        sounds: &[],
        beats: &[],
    },
    aside: &[HARMONIC, WHICH_STRING, CLIPPED, CHOKED],
};

static VIOLA: Idiom = Idiom {
    name: "VIOLA",
    tune: (53, 72),
    top: 84,
    centre: 62,
    backing: Backing::Held,
    back: (48, 62),
    fastest: 0.07,
    breath: None,
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(Spiccato), Short),
        on(Way::Vibrato(14.0), LongTune),
        only(TASTO, Fits::Tune),
        only(Way::Mute(Mute::Muted), Fits::Tune),
        only(Way::Tech(Pizzicato), Fits::Tune),
    ],
    middle: &[
        on(Way::Glide, Joined),
        on(Way::Tech(Tremolo), LongTune),
        on(Way::Tongue(Martele), PhraseStart),
        on(PONTICELLO, Peak),
        on(Way::Tech(ColLegnoTratto), PhraseEnd),
    ],
    heavy: &[
        on(Way::Tech(ColLegno), Short),
        on(Way::Tech(LeftHandPizz), Run),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Fall(-200.0), PhraseEnd),
        on(Way::Bend(-50.0), LongTune),
    ],
    heavy_hit: &[Way::Tech(SnapPizz)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["note"],
        lights: &["rest"],
        moves: &[
            ("COUNTING RESTS", 0.0),
            ("DOUBLE STOP", 0.0),
            ("MELODY AT LAST", 0.0),
            ("VIOLA JOKE", 1.2),
        ],
        sounds: &[],
        // MELODY AT LAST: its lead is two bars long
        beats: &[("melody", 8.0)],
    },
    aside: &[HARMONIC, WHICH_STRING, CLIPPED, CHOKED],
};

static CELLO: Idiom = Idiom {
    name: "CELLO",
    tune: (52, 69),
    top: 79,
    centre: 60,
    backing: Backing::Held,
    back: (40, 55),
    fastest: 0.08,
    breath: None,
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(Spiccato), Short),
        on(Way::Vibrato(16.0), LongTune),
        only(Way::Tech(Pizzicato), Fits::Tune),
        only(Way::Mute(Mute::Muted), Fits::Tune),
        only(TASTO, Fits::Tune),
    ],
    middle: &[
        on(Way::Glide, Joined),
        on(Way::Tongue(Martele), PhraseStart),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Tech(Tremolo), LongTune),
    ],
    heavy: &[
        on(PONTICELLO, LongTune),
        on(Way::Tech(SnapPizz), PhraseStart),
        on(Way::Tech(ColLegno), Short),
        on(Way::Tech(LeftHandPizz), Run),
        on(Way::Tech(ColLegnoTratto), PhraseEnd),
        on(Way::Bend(-60.0), LongTune),
    ],
    heavy_hit: &[Way::Tech(Tremolo), Way::Fall(-300.0)],
    restrike: 0.7,
    reads: Reads {
        // (from "arrow" on: WILLIAM TELL, its second form, whose hits are all its shots)
        plain_hits: &[
            "throw",
            "ropeslam",
            "grab",
            "arrow",
            "nail",
            "quiver",
            "mine",
            "arrow_down",
            "wood",
        ],
        lights: &["rush"],
        moves: &[
            ("THE EMBRACE", 0.0),
            ("VIBRATO", 0.0),
            ("PRELUDE", 0.0),
            ("SWAN SONG", 0.0),
            ("LOVE AT FIRST SHOT", 0.0),
            ("TAKE A BOW", 0.0),
            ("LAST TRY, HONEST", 0.0),
        ],
        sounds: &[],
        // The Swan's phrase is twelve beats; VIBRATO shakes for eight; each note-wave of PRELUDE is a sixteenth of
        // Bach's figure, a bar of them; the second form draws a note, is quiet and lets go, runs after its arrow, and
        // its specials are music from their first beat to their last
        beats: &[
            ("swan", 12.0),
            ("vibrato", 8.0),
            ("prelude", 4.0),
            ("prelude_note", 0.5),
            ("ce_plant", 2.5),
            ("ce_thunk", 2.0),
            ("ce_caught", 2.0),
            ("ce_miss", 3.0),
            ("ce_heave", 0.5),
            ("ce_up", 3.0),
            ("ce_shadow", 0.5),
            ("ce_down", 2.0),
            ("ce_wood", 0.75),
            ("cea_start", 2.0),
            ("cea_heart", 8.0),
            ("cea_kiss", 4.0),
            ("ceb_start", 3.0),
            ("ceb_call", 2.0),
            ("ceb_over", 3.0),
            ("ceb_whack", 1.0),
            ("cec_start", 17.5),
        ],
    },
    aside: &[HARMONIC, WHICH_STRING, CLIPPED, CHOKED],
};

static CONTRABASS: Idiom = Idiom {
    name: "CONTRABASS",
    tune: (33, 50),
    top: 57,
    centre: 40,
    backing: Backing::BassLine,
    back: (28, 43),
    fastest: 0.12,
    breath: None,
    light: &[
        // the tune is bowed; the bass line under the other fighter's tune is plucked, as a band's bass walks
        on(Way::Tongue(Arco), Fits::Tune),
        on(Way::Slur, Joined),
        on(Way::Stop, Short),
        on(Way::Swell, LongTune),
        on(Way::Vibrato(10.0), LongTune),
        only(Way::Tech(Pizzicato), Fits::Tune),
        only(Way::Mute(Mute::Muted), Fits::Tune),
        only(TASTO, Fits::Tune),
    ],
    middle: &[
        on(Way::Glide, Joined),
        on(Way::Tech(Tremolo), LongTune),
        on(Way::Tongue(Martele), PhraseStart),
        on(Way::Scoop(-100.0), PhraseStart),
    ],
    heavy: &[
        on(PONTICELLO, LongTune),
        on(Way::Tech(ColLegno), Short),
        on(Way::Tech(ColLegnoTratto), PhraseEnd),
        on(Way::Fall(-200.0), PhraseEnd),
        on(Way::Bend(-50.0), LongTune),
    ],
    heavy_hit: &[Way::Tech(Slap)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["step"],
        lights: &["step"],
        moves: &[
            ("WALKING BASS", 0.0),
            ("SLAP BASS", 0.35),
            ("DOUBLE TIME", 0.0),
            ("THE ELEPHANT", 0.0),
        ],
        sounds: &[],
        // THE ELEPHANT's waltz tune is nine and a half beats
        beats: &[("stampede", 9.5)],
    },
    aside: &[HARMONIC, WHICH_STRING, CLIPPED, NO_BOUNCE, NO_LEFT_HAND, NO_SNAP],
};

static OCTOBASS: Idiom = Idiom {
    name: "OCTOBASS",
    tune: (24, 41),
    top: 46,
    centre: 31,
    backing: Backing::BassLine,
    back: (22, 36),
    fastest: 0.2,
    breath: None,
    light: &[
        // every note is bowed, the bass line too: one long bow a note, as it plays today
        on(Way::Tongue(Arco), Fits::Tune),
        on(Way::Tongue(Arco), Fits::Backing),
        on(Way::Slur, Joined),
        on(Way::Stop, Short),
        on(Way::Swell, LongTune),
        on(Way::Vibrato(8.0), LongTune),
        only(Way::Mute(Mute::Muted), Fits::Tune),
        only(TASTO, Fits::Tune),
        only(Way::Tech(Pizzicato), Fits::Tune),
    ],
    middle: &[
        on(Way::Glide, Joined),
        on(Way::Tech(Tremolo), LongTune),
        on(Way::Tongue(Martele), PhraseStart),
        on(Way::Scoop(-80.0), PhraseStart),
    ],
    heavy: &[
        on(PONTICELLO, LongTune),
        on(Way::Tech(Slap), Short),
        on(Way::Tech(ColLegno), Short),
        on(Way::Tech(ColLegnoTratto), PhraseEnd),
        on(Way::Fall(-150.0), PhraseEnd),
        on(Way::Bend(-40.0), LongTune),
    ],
    // a heavy bow that slides into the note and off it: a groan
    heavy_hit: &[Way::Scoop(-150.0), Way::Fall(-200.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["lever"],
        lights: &["pedal_set"],
        moves: &[("FOOT PEDAL", 0.3), ("SEVEN LEVERS", 0.3), ("BELOW HEARING", 0.0)],
        // BELOW HEARING: the hush while its ring rolls out (at the longest), then the boom
        sounds: &[("below_start", 3.5), ("below_hit", 1.2)],
        beats: &[],
    },
    aside: &[HARMONIC, WHICH_STRING, CLIPPED, NO_BOUNCE, NO_LEFT_HAND, NO_SNAP],
};
