//! The voice's sheet: the VOICE, a pop singer. Its tune is sung on "ah", its held backing notes are "oo" pads and
//! hums, as backing singers' are; it slides between joined notes, scoops into phrases and lets their ends fall,
//! with a vibrato on its long notes; the falsetto, the belt, the rasp, the shake and the fry come in as the fight
//! heats up. Its karaoke words are its own part's (`fighters::voice::sound`): the written line lands with them, goes
//! on over its backing singers' DOO and WOP as a lead singer's does, and rests while it sings up its scale steps.

use bf_sound::voice::engine2::play::Technique;

use super::super::fight_map::Reads;
use super::Fits::{self, Joined, LongBacking, LongTune, Peak, PhraseEnd, PhraseStart, Run, Short};
use super::{Backing, Idiom, Way, on, only};
use Technique::{BackTongue, Belt, Breath, Falsetto, Fry, Growl, Hum, Shake, SoftTongue};

/// The singers' sheets.
pub(super) static SHEETS: &[&Idiom] = &[&VOICE];

static VOICE: Idiom = Idiom {
    name: "VOICE",
    tune: (57, 74),
    top: 79,
    centre: 64,
    backing: Backing::Held,
    back: (55, 67),
    fastest: 0.1,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Stop, Short),
        on(Way::Tongue(SoftTongue), Short),
        only(Way::Vowel(0.0), Fits::Backing),
        only(Way::Tech(Hum), LongBacking),
        only(Way::Tongue(Breath), PhraseStart),
    ],
    middle: &[
        on(Way::Scoop(-200.0), PhraseStart),
        on(Way::Glide, Joined),
        on(Way::Vibrato(30.0), LongTune),
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Tongue(BackTongue), Run),
        on(Way::Tech(Falsetto), Peak),
    ],
    heavy: &[
        on(Way::Tech(Belt), Peak),
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Shake), PhraseEnd),
        on(Way::Tech(Fry), PhraseStart),
        on(Way::Wah, LongTune),
        on(Way::Bend(-80.0), LongTune),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Belt), Way::Scoop(-300.0), Way::Fall(-500.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["lyric", "slam", "burn"],
        lights: &["vk_land"],
        moves: &[("DOO-WOP", 0.0), ("WORD STEPS", 0.0), ("MIC DROP", 0.4)],
        sounds: &[("vq_drop", 1.2)],
        // the scale, from its first step to the high DO's end
        beats: &[("vw_start", 10.0)],
    },
    aside: &[
        (
            "AirTone",
            "special moves only: a whisper carries no pitch through a band",
        ),
        (
            "Flutter",
            "special moves only: a rolled R is a word's sound, not a line's",
        ),
        (
            "Harmonic",
            "special moves only: overtone singing's whistle over a drone is a solo's colour, not a line's",
        ),
    ],
};
