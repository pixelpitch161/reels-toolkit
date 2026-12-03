//! The reed sheets, against "The reeds' techniques" of the playing guide.

use bf_sound::voice::engine2::play::Technique;

use super::super::fight_map::Reads;
use super::Fits::{self, Joined, LongBacking, LongTune, Peak, PhraseEnd, PhraseStart, Run, Short};
use super::{Backing, Idiom, Way, on, only};
use Technique::{BackTongue, Breath, Flutter, Growl, Shake, Slap, SoftTongue, Subtone};

/// Every reed sheet.
pub(super) static SHEETS: &[&Idiom] = &[&CLARINET];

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
        (
            "Sung",
            "special moves only: a hummed second pitch is a note the writer has not checked against the other part",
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
            "Harmonic",
            "special moves only: the register follows the pitch; an asked-for register is CLARION's and RHAPSODY's",
        ),
    ],
};
