//! Theme: amapiano log drum, a Studio theme (the batch of 2026-11-18; no kit mood behind it). Laid-back, deep and groovy: a bouncing log-drum bass, shakers, jazzy piano chords, airy pads and a soft flute line.
//! Built for F minor; any chord works (the layers voice the chord's tones in their ranges). Both arrangements are
//! layered beds over the Studio themes' [frame](super::fresh): the Classic one a plain cut of the Composed one, with
//! no story cues.

use crate::themes::band;
use bf_sound::music::groove::{Groove, Part, Play, STRAIGHT, line, only, upto};
use bf_sound::music::layers::{ArrangementTable, CRASH, Cue, HAT, KICK, Layer, LayerKind, SNARE};
use bf_sound::polish::BandRoom;
use bf_sound::synth;
use bf_sound::traits::Bed;

use super::balkan_fire::layers::{layer, riser, scaled, seed_of};
use super::fresh::{self, ROOM};
use super::{Preset, Theme};
use crate::cards::ThemeCard;
use crate::error::ContentError;

/// The theme as the registry lists it: no options, no voices of its own.
pub static THEME: Theme = Theme {
    name: "amapiano",
    ported: true,
    card: &CARD,
    options: &[],
    voices: &[crate::themes::band::PIANO, crate::themes::band::FLUTE],
    own_voice: super::no_own_voice,
    classic: |_| classic(),
    composed: Some(|_, c, s| composed(c, s)),
};

/// The chord loops, the first one the preset's.
pub static LOOPS: [&[&str]; 3] = [
    &["Fm7", "Fm7", "Bbm7", "Bbm7", "Dbmaj7", "Dbmaj7", "C7", "C7"],
    &["Fm7", "Bbm7", "Dbmaj7", "C7"],
    &["Fm7", "Ebmaj7", "Dbmaj7", "C7"],
];

/// The tempo range, bpm.
pub const TEMPO: (f64, f64) = (108.0, 116.0);

/// What the interface says about the theme.
pub static CARD: ThemeCard = ThemeCard {
    display: "Amapiano log drum",
    text: "Laid-back, deep and groovy: a bouncing log-drum bass, shakers, jazzy piano chords, airy pads and a soft flute line.",
    key: "F",
    scale: "minor",
    chord_loops: &LOOPS,
    presets: &PRESETS,
    bars: (24, 42),
};

/// The pair the theme was made for, once on each of its loops (no kit config: a Studio theme).
pub static PRESETS: [Preset; 3] = [
    Preset {
        config: "studio/amapiano/1",
        fighters: ["PIANO", "MARIMBA"],
        bpm: 112.0,
        key: "F",
        scale: "minor",
        intro: ["Fm7", "C7"],
        chord_loop: LOOPS[0],
        tail: &[],
    },
    Preset {
        config: "studio/amapiano/2",
        fighters: ["PIANO", "MARIMBA"],
        bpm: 112.0,
        key: "F",
        scale: "minor",
        intro: ["Fm7", "C7"],
        chord_loop: LOOPS[1],
        tail: &[],
    },
    Preset {
        config: "studio/amapiano/3",
        fighters: ["PIANO", "MARIMBA"],
        bpm: 112.0,
        key: "F",
        scale: "minor",
        intro: ["Fm7", "C7"],
        chord_loop: LOOPS[2],
        tail: &[],
    },
];

/// The Composed arrangement's table.
pub const TABLE: ArrangementTable = ArrangementTable {
    fight: &[("drums", 2), ("bass", 2), ("chords", 2), ("pad", 1), ("flute", 2)],
    fill: &["drums"],
    breakdown: &[("flute", 2), ("bass", 1), ("chords", 1)],
    final_exchange: &[("drums", 3), ("bass", 3), ("chords", 3), ("pad", 2), ("flute", 3)],
    ability: &["chords", "drums"],
    victory: &[("drums", 2), ("bass", 2), ("pad", 1), ("flute", 3)],
    build: &[("drums", 3), ("bass", 3), ("chords", 3), ("flute", 3), ("riser", 1)],
};

/// The Classic arrangement's table: the band at one steady level.
pub const PLAIN: ArrangementTable = fresh::plain(
    &[("drums", 2), ("bass", 2), ("chords", 2), ("pad", 1), ("flute", 1)],
    &[("drums", 3), ("bass", 3), ("chords", 3), ("flute", 3), ("riser", 1)],
);

/// The amapiano's own band (sound upgrade, stage 2): a soft four on the floor under sixteenth shakers and the rim
/// on the off-beats, the log drum bouncing a two-bar syncopated figure with its octave jumps, the piano's jazzy
/// chords pushed off the beat and a lazy two-bar flute line, all with a light sixteenth swing.
pub static GROOVE: Groove = Groove {
    swing: 0.55,
    swing16: true,
    push_ms: 3.0,
    vel_spread: 0.1,
    parts: &[
        Part {
            layer: "drums",
            lines: &[
                line(1, Play::Drum(KICK), "x...x...x...x..."),
                upto(1, Play::Drum(HAT), "..o...o...o...o."),
                line(2, Play::Drum(HAT), "goxggoxggoxggoxg"),
                line(2, Play::Drum(SNARE), "...x..x...x..x.."),
                only(3, Play::Drum(SNARE), ".g.......g......").maybe(0.5),
                only(3, Play::Drum(KICK), "..............g.").maybe(0.4),
            ],
            fill: &[],
        },
        Part {
            layer: "bass",
            lines: &[
                upto(1, Play::Root, "x_______..x_____"),
                line(2, Play::Root, "X..x..x.....x...X..x..x...x....."),
                line(2, Play::Octave, "..............x.............x.x."),
                only(3, Play::Fifth, "........g...............g.......").maybe(0.6),
            ],
            fill: &[],
        },
        Part {
            layer: "chords",
            lines: &[
                upto(1, Play::Chord, "x_______..x_____"),
                line(2, Play::Chord, "...x..x...x........x..x...x..x.."),
                only(3, Play::Upper, ".x.......x......").maybe(0.5),
            ],
            fill: &[],
        },
        Part {
            layer: "flute",
            lines: &[
                upto(1, Play::Top, "x_______........"),
                line(2, Play::Top, "x_____..........x___....x_______"),
                line(2, Play::Tone(1), "......x___x_........x_.........."),
                only(3, Play::Tone(2), "...x.......x.x............x...x."),
            ],
            fill: &[],
        },
    ],
    mix: &[("flute", 5.5), ("kit", 1.0), ("logdrum", -2.0), ("pad", 1.5)],
    lows: &["logdrum"],
    room: Some(BandRoom {
        home: band::CLUB,
        buses: &["logdrum", "piano", "pad", "flute"],
    }),
    ..STRAIGHT
};

/// The chords layer through the piano's voice under Composed (Voice Engine 2, stage 7).
const E2_CHORDS: band::Part = band::Part {
    voice: band::PIANO,
    players: band::SOLO,
    ring: 0.3,
    level: 1.0,
    how: band::How::Plain,
};

/// The flute layer through the flute's voice under Composed (Voice Engine 2, stage 7).
const E2_FLUTE: band::Part = band::Part {
    voice: band::FLUTE,
    players: band::SOLO,
    ring: 0.15,
    level: 2.43,
    how: band::How::Plain,
};

/// The layers.
pub fn layers() -> Vec<Layer> {
    vec![
        layer(
            "drums",
            LayerKind::Drums,
            "kit",
            |_, m, _, v| match m {
                KICK => super::brass_house::kick(0.8 * v),
                SNARE => scaled(super::orchestral_drill::rim(v, seed_of(v)), 0.6),
                HAT => super::brass_house::shaker(0.6 * v, seed_of(v)),
                CRASH => scaled(synth::crash(1.4), 0.12 * v),
                _ => Vec::new(),
            },
            0.42,
            0.0,
            (0, 0),
        ),
        layer(
            "bass",
            LayerKind::Bass,
            "logdrum",
            |_, m, d, v| super::fresh::voices::log_drum(m, d, v),
            0.45,
            0.0,
            (33, 45),
        ),
        layer(
            "chords",
            LayerKind::Comp,
            "piano",
            |ctx, m, d, v| {
                band::play(ctx, &E2_CHORDS, &[m], d.clamp(0.15, 0.5), v, || {
                    super::fresh::voices::piano(m, d.clamp(0.15, 0.5), v)
                })
            },
            0.2,
            -0.2,
            (55, 70),
        ),
        layer(
            "pad",
            LayerKind::Pad,
            "pad",
            |_, m, d, v| scaled(super::dark_breakbeat::cold_pad(&[m], d, 2400.0), v),
            0.1,
            0.1,
            (55, 67),
        ),
        layer(
            "flute",
            LayerKind::Arp,
            "flute",
            |ctx, m, d, v| {
                band::play(ctx, &E2_FLUTE, &[m], d.clamp(0.15, 0.5), v, || {
                    super::fresh::voices::breath_flute(m, d.clamp(0.15, 0.5), v)
                })
            },
            0.08,
            0.3,
            (72, 84),
        ),
        riser(),
    ]
}

/// The Classic bed.
///
/// # Errors
/// None in practice (the table names only the theme's layers).
pub fn classic() -> Result<Box<dyn Bed>, ContentError> {
    fresh::bed("amapiano", layers, ROOM, PLAIN, Vec::new(), 0)
}

/// The Composed bed for the fight's story `cues` and the music `seed`.
///
/// # Errors
/// As [`classic`].
pub fn composed(cues: Vec<Cue>, seed: u64) -> Result<Box<dyn Bed>, ContentError> {
    fresh::grooved("amapiano", layers, ROOM, TABLE, cues, seed, &GROOVE)
}
