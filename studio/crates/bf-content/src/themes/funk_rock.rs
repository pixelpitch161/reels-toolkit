//! Theme: funk rock strut, a Studio theme (the batch of 2026-11-18; no kit mood behind it). Strutting and tight: a slap bass, a wah guitar and a punchy kit under short, sharp horn-section stabs.
//! Built for E dorian; any chord works (the layers voice the chord's tones in their ranges). Both arrangements are
//! layered beds over the Studio themes' [frame](super::fresh): the Classic one a plain cut of the Composed one, with
//! no story cues.

use crate::themes::band;
use bf_sound::music::groove::{Groove, Part, Play, STRAIGHT, line, only, upto};
use bf_sound::music::layers::{ArrangementTable, CLAP, CRASH, Cue, HAT, KICK, Layer, LayerKind, SHAKER, SNARE};
use bf_sound::polish::BandRoom;
use bf_sound::synth;
use bf_sound::traits::Bed;
use bf_sound::voice::engine2::play::Technique;

use super::balkan_fire::layers::{layer, riser, scaled, seed_of};
use super::fresh::{self, ROOM};
use super::{Preset, Theme};
use crate::cards::ThemeCard;
use crate::error::ContentError;

/// The theme as the registry lists it: no options, no voices of its own.
pub static THEME: Theme = Theme {
    name: "funk_rock",
    ported: true,
    card: &CARD,
    options: &[],
    voices: &[
        crate::themes::band::BASS_GUITAR,
        crate::themes::band::ELECTRIC,
        crate::themes::band::TRUMPET,
    ],
    own_voice: super::no_own_voice,
    classic: |_| classic(),
    composed: Some(|_, c, s| composed(c, s)),
};

/// The chord loops, the first one the preset's.
pub static LOOPS: [&[&str]; 3] = [
    &["E7", "E7", "E7", "E7", "A7", "A7", "E7", "B7"],
    &["E7", "A7", "E7", "B7"],
    &["Em7", "A7", "Em7", "A7"],
];

/// The tempo range, bpm.
pub const TEMPO: (f64, f64) = (104.0, 118.0);

/// What the interface says about the theme.
pub static CARD: ThemeCard = ThemeCard {
    display: "Funk rock strut",
    text: "Strutting and tight: a slap bass, a wah guitar and a punchy kit under short, sharp horn-section stabs.",
    key: "E",
    scale: "dorian",
    chord_loops: &LOOPS,
    presets: &PRESETS,
    bars: (24, 42),
};

/// The pair the theme was made for, once on each of its loops (no kit config: a Studio theme).
pub static PRESETS: [Preset; 3] = [
    Preset {
        config: "studio/funk_rock/1",
        fighters: ["TENOR SAX", "TROMBONE"],
        bpm: 110.0,
        key: "E",
        scale: "dorian",
        intro: ["E7", "B7"],
        chord_loop: LOOPS[0],
        tail: &[],
    },
    Preset {
        config: "studio/funk_rock/2",
        fighters: ["TENOR SAX", "TROMBONE"],
        bpm: 110.0,
        key: "E",
        scale: "dorian",
        intro: ["E7", "B7"],
        chord_loop: LOOPS[1],
        tail: &[],
    },
    Preset {
        config: "studio/funk_rock/3",
        fighters: ["TENOR SAX", "TROMBONE"],
        bpm: 110.0,
        key: "E",
        scale: "dorian",
        intro: ["Em7", "A7"],
        chord_loop: LOOPS[2],
        tail: &[],
    },
];

/// The Composed arrangement's table.
pub const TABLE: ArrangementTable = ArrangementTable {
    fight: &[("drums", 2), ("tamb", 1), ("bass", 2), ("wah", 2), ("chords", 2)],
    fill: &["drums", "tamb"],
    breakdown: &[("wah", 2), ("bass", 1), ("chords", 1)],
    final_exchange: &[("drums", 3), ("tamb", 3), ("bass", 3), ("wah", 3), ("chords", 3)],
    ability: &["chords", "drums"],
    victory: &[("drums", 2), ("tamb", 2), ("bass", 2), ("wah", 3)],
    build: &[
        ("drums", 3),
        ("tamb", 3),
        ("bass", 3),
        ("wah", 3),
        ("chords", 3),
        ("riser", 1),
    ],
};

/// The Classic arrangement's table: the band at one steady level.
pub const PLAIN: ArrangementTable = fresh::plain(
    &[("drums", 2), ("tamb", 1), ("bass", 2), ("wah", 1), ("chords", 2)],
    &[
        ("drums", 3),
        ("tamb", 3),
        ("bass", 3),
        ("wah", 3),
        ("chords", 3),
        ("riser", 1),
    ],
);

/// The funk rock's own band (sound upgrade, stage 2), on a light sixteenth swing: a syncopated kick under a hard
/// backbeat with ghost notes and sixteenth hats, the tambourine on the off-beats and the sixteenths, the slap bass
/// (thumb on the root, the octave popped), the wah guitar scratching sixteenths and short horn stabs off the beat.
pub static GROOVE: Groove = Groove {
    swing: 0.56,
    swing16: true,
    push_ms: 5.0,
    vel_spread: 0.1,
    parts: &[
        Part {
            layer: "drums",
            lines: &[
                upto(1, Play::Drum(KICK), "X.........X....."),
                line(1, Play::Drum(SNARE), "....X.......X..."),
                upto(1, Play::Drum(HAT), "x...x...x...x..."),
                line(2, Play::Drum(KICK), "X..x..x...X..x.."),
                line(2, Play::Drum(SNARE), ".......g.g.....g").maybe(0.8),
                line(2, Play::Drum(HAT), "x.o.x.o.x.o.x.o."),
                only(3, Play::Drum(HAT), ".g.g.g.g.g.g.g.g"),
                only(3, Play::Drum(KICK), "...........x....").maybe(0.5),
            ],
            fill: &[
                line(1, Play::Drum(SNARE), "x.gxX.xX"),
                line(1, Play::Drum(KICK), "X.....x."),
            ],
        },
        Part {
            layer: "tamb",
            lines: &[
                upto(1, Play::Drum(SHAKER), "..x...x...x...x."),
                line(2, Play::Drum(SHAKER), "x.xgx.xgx.xgx.xg"),
                line(2, Play::Drum(CLAP), "....X.......X..."),
                only(3, Play::Drum(SHAKER), ".g...g...g...g.."),
            ],
            fill: &[],
        },
        Part {
            layer: "bass",
            lines: &[
                upto(1, Play::Root, "X_.....x..X_...."),
                line(2, Play::Root, "X.....x...X..x.."),
                line(2, Play::Octave, "...X.......X...."),
                only(3, Play::Root, "..g.....g......."),
                only(3, Play::Octave, ".......x.......x").maybe(0.6),
            ],
            fill: &[],
        },
        Part {
            layer: "wah",
            lines: &[
                upto(1, Play::Upper, "..x...x...x...x."),
                line(2, Play::Upper, "x.gx..gxx.gx..gx"),
                line(2, Play::Root, "....x.......x..."),
                only(3, Play::Upper, ".g...g...g...g.."),
            ],
            fill: &[],
        },
        Part {
            layer: "chords",
            lines: &[
                upto(1, Play::Chord, "......X.......x."),
                line(2, Play::Chord, "...X..x.......X....X..x...x.X..."),
                only(3, Play::Chord, "..........X....x").maybe(0.6),
            ],
            fill: &[],
        },
    ],
    mix: &[("bass", -2.0), ("horns", 6.0), ("guitar", 5.0), ("kit", -1.5)],
    lows: &["bass"],
    room: Some(BandRoom {
        home: band::GARAGE,
        buses: &["bass", "guitar", "horns"],
    }),
    rigs: &[("bass", band::BASS_AMP), ("guitar", band::AMP)],
    ..STRAIGHT
};

/// The bass layer through the bass guitar's voice under Composed (Voice Engine 2, stage 7).
const E2_BASS: band::Part = band::Part {
    voice: band::BASS_GUITAR,
    players: band::SOLO,
    ring: 0.25,
    level: 0.379,
    how: band::How::Pluck(Technique::Slap),
};

/// The wah layer through the electric's voice under Composed (Voice Engine 2, stage 7).
const E2_WAH: band::Part = band::Part {
    voice: band::ELECTRIC,
    players: band::SOLO,
    ring: 0.1,
    level: 0.457,
    how: band::How::Muted,
};

/// The chords layer through the trumpet's voice under Composed (Voice Engine 2, stage 7).
const E2_CHORDS: band::Part = band::Part {
    voice: band::TRUMPET,
    players: band::BRASS,
    ring: 0.12,
    level: 1.32,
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
                KICK => scaled(super::stadium_rock::kick(), v),
                SNARE => scaled(super::stadium_rock::snare(), 0.8 * v),
                HAT => scaled(synth::hat(0.04, false), 0.5 * v),
                CRASH => scaled(synth::crash(1.2), 0.2 * v),
                _ => Vec::new(),
            },
            0.45,
            0.0,
            (0, 0),
        ),
        layer(
            "tamb",
            LayerKind::Perc,
            "perc",
            |_, m, _, v| match m {
                CLAP => scaled(super::second_line::clap(seed_of(v) as i64), 0.6 * v),
                SHAKER => scaled(super::stadium_rock::tamb(), 0.6 * v),
                _ => Vec::new(),
            },
            0.4,
            0.25,
            (0, 0),
        ),
        layer(
            "bass",
            LayerKind::Bass,
            "bass",
            |ctx, m, d, v| {
                band::play(ctx, &E2_BASS, &[m], d.clamp(0.08, 0.3), v, || {
                    super::fresh::voices::slap(m, d.clamp(0.08, 0.3), v)
                })
            },
            0.42,
            0.0,
            (28, 43),
        ),
        layer(
            "wah",
            LayerKind::Arp,
            "guitar",
            |ctx, m, d, v| {
                band::play(ctx, &E2_WAH, &[m, m + 7, m + 12], d.clamp(0.05, 0.12), v, || {
                    scaled(super::stadium_rock::pgtr(m, d.clamp(0.05, 0.12), true, false), v)
                })
            },
            0.2,
            -0.3,
            (52, 64),
        ),
        layer(
            "chords",
            LayerKind::Comp,
            "horns",
            |ctx, m, d, v| {
                band::play(ctx, &E2_CHORDS, &[m], d.clamp(0.08, 0.18), v, || {
                    scaled(
                        super::villain_march::brass(&[m], d.clamp(0.08, 0.18), 0.006, 3000.0, 1.2),
                        v,
                    )
                })
            },
            0.14,
            0.25,
            (58, 72),
        ),
        riser(),
    ]
}

/// The Classic bed.
///
/// # Errors
/// None in practice (the table names only the theme's layers).
pub fn classic() -> Result<Box<dyn Bed>, ContentError> {
    fresh::bed("funk_rock", layers, ROOM, PLAIN, Vec::new(), 0)
}

/// The Composed bed for the fight's story `cues` and the music `seed`.
///
/// # Errors
/// As [`classic`].
pub fn composed(cues: Vec<Cue>, seed: u64) -> Result<Box<dyn Bed>, ContentError> {
    fresh::grooved("funk_rock", layers, ROOM, TABLE, cues, seed, &GROOVE)
}
