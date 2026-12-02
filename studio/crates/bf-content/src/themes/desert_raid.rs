//! Theme: desert raid, a Studio theme (the batch of 2026-11-18; no kit mood behind it). A sandstorm charge across the dunes: oud-style plucks, frame drums, a snake-charmer reed lead and a driving string ostinato.
//! Built for E harmonic minor; any chord works (the layers voice the chord's tones in their ranges). Both arrangements are
//! layered beds over the Studio themes' [frame](super::fresh): the Classic one a plain cut of the Composed one, with
//! no story cues.

use crate::themes::band;
use bf_sound::music::groove::{Groove, Part, Play, STRAIGHT, line, only, upto};
use bf_sound::music::layers::{ArrangementTable, CRASH, Cue, HAT, KICK, Layer, LayerKind, SNARE};
use bf_sound::polish::BandRoom;
use bf_sound::synth;
use bf_sound::traits::Bed;

use super::balkan_fire::layers::{layer, riser, scaled};
use super::fresh::{self, ROOM};
use super::{Preset, Theme};
use crate::cards::ThemeCard;
use crate::error::ContentError;

/// The theme as the registry lists it: no options, no voices of its own.
pub static THEME: Theme = Theme {
    name: "desert_raid",
    ported: true,
    card: &CARD,
    options: &[],
    voices: &[crate::themes::band::CONTRABASS, crate::themes::band::VIOLA],
    own_voice: super::no_own_voice,
    classic: |_| classic(),
    composed: Some(|_, c, s| composed(c, s)),
};

/// The chord loops, the first one the preset's.
pub static LOOPS: [&[&str]; 3] = [
    &["Em", "Em", "F", "Em", "Em", "Am", "B7", "Em"],
    &["Em", "F", "Em", "B7"],
    &["Em", "Am", "F", "B7"],
];

/// The tempo range, bpm.
pub const TEMPO: (f64, f64) = (112.0, 136.0);

/// What the interface says about the theme.
pub static CARD: ThemeCard = ThemeCard {
    display: "Desert raid",
    text: "A sandstorm charge across the dunes: oud-style plucks, frame drums, a snake-charmer reed lead and a driving string ostinato.",
    key: "E",
    scale: "harmonic minor",
    chord_loops: &LOOPS,
    presets: &PRESETS,
    bars: (24, 42),
};

/// The pair the theme was made for, once on each of its loops (no kit config: a Studio theme).
pub static PRESETS: [Preset; 3] = [
    Preset {
        config: "studio/desert_raid/1",
        fighters: ["OBOE", "SOPRANO SAX"],
        bpm: 124.0,
        key: "E",
        scale: "harmonic minor",
        intro: ["Em", "Em"],
        chord_loop: LOOPS[0],
        tail: &[],
    },
    Preset {
        config: "studio/desert_raid/2",
        fighters: ["OBOE", "SOPRANO SAX"],
        bpm: 124.0,
        key: "E",
        scale: "harmonic minor",
        intro: ["Em", "B7"],
        chord_loop: LOOPS[1],
        tail: &[],
    },
    Preset {
        config: "studio/desert_raid/3",
        fighters: ["OBOE", "SOPRANO SAX"],
        bpm: 124.0,
        key: "E",
        scale: "harmonic minor",
        intro: ["Em", "B7"],
        chord_loop: LOOPS[2],
        tail: &[],
    },
];

/// The Composed arrangement's table.
pub const TABLE: ArrangementTable = ArrangementTable {
    fight: &[("drums", 2), ("bass", 2), ("strings", 2), ("chords", 2), ("reed", 1)],
    fill: &["drums"],
    breakdown: &[("strings", 2), ("bass", 1), ("chords", 1)],
    final_exchange: &[("drums", 3), ("bass", 3), ("strings", 3), ("chords", 3), ("reed", 2)],
    ability: &["chords", "drums"],
    victory: &[("drums", 2), ("bass", 2), ("strings", 3), ("reed", 1)],
    build: &[("drums", 3), ("bass", 3), ("strings", 3), ("chords", 3), ("riser", 1)],
};

/// The Classic arrangement's table: the band at one steady level.
pub const PLAIN: ArrangementTable = fresh::plain(
    &[("drums", 2), ("bass", 2), ("strings", 1), ("chords", 2), ("reed", 1)],
    &[("drums", 3), ("bass", 3), ("strings", 3), ("chords", 3), ("riser", 1)],
);

/// The desert raid's own band (sound upgrade, stage 2): the frame drums' maqsum (dum, tek, tek, dum, tek) answered
/// by a saidi in the second bar, with the sticks on the eighths; the low strings on the dums, the strings' driving
/// ostinato in eighths (a pedal on the root in the sixteenths at the top), and the oud on the downbeats and the teks.
pub static GROOVE: Groove = Groove {
    push_ms: 5.0,
    vel_spread: 0.1,
    parts: &[
        Part {
            layer: "drums",
            lines: &[
                line(1, Play::Drum(KICK), "X.......X.......X.....x.X......."),
                line(1, Play::Drum(SNARE), "..x...x.....x.....x.........x..."),
                line(2, Play::Drum(SNARE), "..........g...g....g......g...g.").maybe(0.6),
                line(2, Play::Drum(HAT), "x.o.x.o.x.o.x.o."),
                only(3, Play::Drum(HAT), ".g.g.g.g.g.g.g.g").maybe(0.7),
            ],
            fill: &[
                line(1, Play::Drum(KICK), "X......."),
                line(1, Play::Drum(SNARE), "..xgx.xX"),
            ],
        },
        Part {
            layer: "bass",
            lines: &[
                upto(1, Play::Root, "X_______x_______"),
                only(2, Play::Root, "X.....x.X......."),
                only(2, Play::Fifth, "............x..."),
                only(3, Play::Root, "X.xx..x.X.xx..x."),
                only(3, Play::Fifth, "....x.......x..."),
            ],
            fill: &[],
        },
        Part {
            layer: "strings",
            lines: &[
                line(1, Play::Tone(0), "X.......x.......X..............."),
                line(1, Play::Tone(1), "..o...o...o...o...o.......o...o."),
                line(1, Play::Tone(2), "....x.......x.......x...x...x..."),
                line(1, Play::Tone(3), "......................o........."),
                only(3, Play::Tone(0), ".g.g.g.g.g.g.g.g"),
            ],
            fill: &[],
        },
        Part {
            layer: "chords",
            lines: &[
                upto(1, Play::Chord, "x.......x......."),
                line(2, Play::Chord, "X.......x......."),
                line(2, Play::Tone(2), "..x...x.....x..."),
                only(3, Play::Tone(1), ".o.o.....o.o...o").maybe(0.6),
            ],
            fill: &[],
        },
    ],
    mix: &[("low", 2.0), ("strings", 1.5)],
    room: Some(BandRoom {
        home: band::HALL,
        buses: &["low", "strings", "oud", "reed"],
    }),
    ..STRAIGHT
};

/// The bass layer through the contrabass's voice under Composed (Voice Engine 2, stage 7).
const E2_BASS: band::Part = band::Part {
    voice: band::CONTRABASS,
    players: band::STRINGS,
    ring: 0.25,
    level: 0.375,
    how: band::How::Arco,
};

/// The strings layer through the viola's voice under Composed (Voice Engine 2, stage 7).
const E2_STRINGS: band::Part = band::Part {
    voice: band::VIOLA,
    players: band::STRINGS,
    ring: 0.2,
    level: 1.07,
    how: band::How::Spiccato,
};

/// The layers.
pub fn layers() -> Vec<Layer> {
    vec![
        layer(
            "drums",
            LayerKind::Drums,
            "frame",
            |_, m, _, v| match m {
                KICK => scaled(super::sea_shanty::frame_drum(true), v),
                SNARE => scaled(super::sea_shanty::frame_drum(false), 0.8 * v),
                HAT => scaled(super::balkan_fire::sticks(v), 0.4),
                CRASH => scaled(synth::crash(1.6), 0.15 * v),
                _ => Vec::new(),
            },
            0.5,
            0.0,
            (0, 0),
        ),
        layer(
            "bass",
            LayerKind::Bass,
            "low",
            |ctx, m, d, v| {
                band::play(ctx, &E2_BASS, &[m], d.min(1.0), v, || {
                    super::brass_trailer::strings_low(m, d.min(1.0), v)
                })
            },
            0.4,
            0.0,
            (33, 45),
        ),
        layer(
            "strings",
            LayerKind::Arp,
            "strings",
            |ctx, m, d, v| {
                band::play(ctx, &E2_STRINGS, &[m], d.min(0.2), v, || {
                    scaled(super::baroque_storm::strng(m, d.min(0.2), 2400.0, 0.004, 0.01), v)
                })
            },
            0.16,
            -0.25,
            (52, 67),
        ),
        layer(
            "chords",
            LayerKind::Comp,
            "oud",
            |_, m, d, v| {
                scaled(
                    super::dark_tango::pluck(m, d.clamp(0.1, 0.3), i64::from(m % 4), 0.8, 0.99),
                    v,
                )
            },
            0.22,
            0.25,
            (52, 67),
        ),
        layer(
            "reed",
            LayerKind::Pad,
            "reed",
            |_, m, d, v| scaled(super::dark_tango::reed(m, d.min(1.5), 0.03, 0.6), v),
            0.07,
            0.1,
            (64, 76),
        ),
        riser(),
    ]
}

/// The Classic bed.
///
/// # Errors
/// None in practice (the table names only the theme's layers).
pub fn classic() -> Result<Box<dyn Bed>, ContentError> {
    fresh::bed("desert_raid", layers, ROOM, PLAIN, Vec::new(), 0)
}

/// The Composed bed for the fight's story `cues` and the music `seed`.
///
/// # Errors
/// As [`classic`].
pub fn composed(cues: Vec<Cue>, seed: u64) -> Result<Box<dyn Bed>, ContentError> {
    fresh::grooved("desert_raid", layers, ROOM, TABLE, cues, seed, &GROOVE)
}
