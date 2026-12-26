//! Theme: flamenco fury, a Studio theme (the batch of 2026-11-18; no kit mood behind it). Fiery and proud: furious nylon-guitar strums, storms of handclaps, a cajón, stamping feet and a singing violin.
//! Built for A minor; any chord works (the layers voice the chord's tones in their ranges). Both arrangements are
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
    name: "flamenco",
    ported: true,
    card: &CARD,
    options: &[],
    voices: &[crate::themes::band::ACOUSTIC, crate::themes::band::VIOLIN],
    own_voice: super::no_own_voice,
    classic: |_| classic(),
    composed: Some(|_, c, s| composed(c, s)),
};

/// The chord loops, the first one the preset's.
pub static LOOPS: [&[&str]; 3] = [
    &["Am", "G", "F", "E", "Am", "G", "F", "E"],
    &["Am", "G", "F", "E"],
    &["Dm", "C", "Bb", "A"],
];

/// The tempo range, bpm.
pub const TEMPO: (f64, f64) = (126.0, 156.0);

/// What the interface says about the theme.
pub static CARD: ThemeCard = ThemeCard {
    display: "Flamenco fury",
    text: "Fiery and proud: furious nylon-guitar strums, storms of handclaps, a cajón, stamping feet and a singing violin.",
    key: "A",
    scale: "minor",
    chord_loops: &LOOPS,
    presets: &PRESETS,
    bars: (24, 42),
};

/// The pair the theme was made for, once on each of its loops (no kit config: a Studio theme).
pub static PRESETS: [Preset; 3] = [
    Preset {
        config: "studio/flamenco/1",
        fighters: ["ACOUSTIC", "VIOLIN"],
        bpm: 140.0,
        key: "A",
        scale: "minor",
        intro: ["Am", "E"],
        chord_loop: LOOPS[0],
        tail: &[],
    },
    Preset {
        config: "studio/flamenco/2",
        fighters: ["ACOUSTIC", "VIOLIN"],
        bpm: 140.0,
        key: "A",
        scale: "minor",
        intro: ["Am", "E"],
        chord_loop: LOOPS[1],
        tail: &[],
    },
    Preset {
        config: "studio/flamenco/3",
        fighters: ["ACOUSTIC", "VIOLIN"],
        bpm: 140.0,
        key: "A",
        scale: "minor",
        intro: ["Dm", "A"],
        chord_loop: LOOPS[2],
        tail: &[],
    },
];

/// The Composed arrangement's table.
pub const TABLE: ArrangementTable = ArrangementTable {
    fight: &[("drums", 2), ("palmas", 1), ("bass", 2), ("chords", 2), ("violin", 2)],
    fill: &["drums", "palmas"],
    breakdown: &[("violin", 2), ("bass", 1), ("chords", 1)],
    final_exchange: &[("drums", 3), ("palmas", 3), ("bass", 3), ("chords", 3), ("violin", 3)],
    ability: &["chords", "drums"],
    victory: &[("drums", 2), ("palmas", 2), ("bass", 2), ("violin", 3)],
    build: &[
        ("drums", 3),
        ("palmas", 3),
        ("bass", 3),
        ("chords", 3),
        ("violin", 3),
        ("riser", 1),
    ],
};

/// The Classic arrangement's table: the band at one steady level.
pub const PLAIN: ArrangementTable = fresh::plain(
    &[("drums", 2), ("palmas", 1), ("bass", 2), ("chords", 2), ("violin", 1)],
    &[
        ("drums", 3),
        ("palmas", 3),
        ("bass", 3),
        ("chords", 3),
        ("violin", 3),
        ("riser", 1),
    ],
);

/// The flamenco's own band (sound upgrade, stage 2): a rumba flamenca, the cajón's bass on 1, the and of 2 and 3
/// with its pushes, claps on 2 and 4 and the palmas on the contratiempo (the off-beats) over stamping feet, the
/// bass on the cajón's figure, the guitar's rumba strum (accents on 1, the and of 2 and 3, rasgueado flicks at
/// full fury) and the violin singing a two-bar phrase over it.
pub static GROOVE: Groove = Groove {
    push_ms: 5.0,
    vel_spread: 0.12,
    parts: &[
        Part {
            layer: "drums",
            lines: &[
                upto(1, Play::Drum(KICK), "X.......X......."),
                line(2, Play::Drum(KICK), "X..o..x.X..o..x."),
                line(1, Play::Drum(SNARE), "....x.......x..."),
                line(2, Play::Drum(HAT), "..g...g...g...g."),
                only(3, Play::Drum(HAT), ".g.g.g.g.g.g.g.g").maybe(0.8),
            ],
            fill: &[],
        },
        Part {
            layer: "palmas",
            lines: &[
                upto(2, Play::Drum(CLAP), "..x...x...x...x."),
                line(2, Play::Drum(SHAKER), "x.......x......."),
                only(3, Play::Drum(CLAP), "..X.x.X...X.x.X."),
                only(3, Play::Drum(SHAKER), "....x.......x..."),
            ],
            fill: &[],
        },
        Part {
            layer: "bass",
            lines: &[
                upto(1, Play::Root, "x.......x......."),
                line(2, Play::Root, "x.....x.x......."),
                line(2, Play::Fifth, "..............x."),
                only(3, Play::Octave, "...g.......g....").maybe(0.5),
            ],
            fill: &[],
        },
        Part {
            layer: "chords",
            lines: &[
                upto(1, Play::Chord, "X.......X......."),
                upto(1, Play::Upper, "......x.......x."),
                line(2, Play::Chord, "X..x..X.X..x..X."),
                line(2, Play::Upper, "..g.......g....."),
                only(3, Play::Upper, ".g...g...g..gg.g").maybe(0.7),
            ],
            fill: &[],
        },
        Part {
            layer: "violin",
            lines: &[
                upto(1, Play::Top, "x_______x_______"),
                line(2, Play::Tone(0), "x_......................x_______"),
                line(2, Play::Tone(1), "..x_................x___........"),
                line(2, Play::Tone(2), "....x___......o_..x_............"),
                line(2, Play::Top, "........X_____..x_.............."),
                only(3, Play::Tone(3), "...........g...............g....").maybe(0.6),
            ],
            fill: &[],
        },
    ],
    mix: &[("bass", -1.0), ("cajon", 2.5), ("guitar", -3.0), ("palmas", 5.5)],
    room: Some(BandRoom {
        home: band::CLUB,
        buses: &["bass", "guitar", "violin"],
    }),
    ..STRAIGHT
};

/// The bass layer through the acoustic's voice under Composed (Voice Engine 2, stage 7).
const E2_BASS: band::Part = band::Part {
    voice: band::ACOUSTIC,
    players: band::SOLO,
    ring: 0.4,
    level: 1.21,
    how: band::How::Pluck(Technique::Thumb),
};

/// The chords layer through the acoustic's voice under Composed (Voice Engine 2, stage 7).
const E2_CHORDS: band::Part = band::Part {
    voice: band::ACOUSTIC,
    players: band::SOLO,
    ring: 0.3,
    level: 1.53,
    how: band::How::Pluck(Technique::Nails),
};

/// The violin layer through the violin's voice under Composed (Voice Engine 2, stage 7).
const E2_VIOLIN: band::Part = band::Part {
    voice: band::VIOLIN,
    players: band::SOLO,
    ring: 0.25,
    level: 1.0,
    how: band::How::Plain,
};

/// The layers.
pub fn layers() -> Vec<Layer> {
    vec![
        layer(
            "drums",
            LayerKind::Drums,
            "cajon",
            |_, m, _, v| match m {
                KICK => scaled(super::stadium_rock::cajon(), v),
                SNARE => scaled(super::sea_shanty::gang_clap_hands(), 0.6 * v),
                HAT => scaled(super::stadium_rock::stick(), 0.3 * v),
                CRASH => scaled(synth::crash(1.0), 0.08 * v),
                _ => Vec::new(),
            },
            0.5,
            0.0,
            (0, 0),
        ),
        layer(
            "palmas",
            LayerKind::Perc,
            "palmas",
            |_, m, _, v| match m {
                CLAP => scaled(super::sea_shanty::gang_clap_hands(), v),
                SHAKER => scaled(super::sea_shanty::stomp(v, seed_of(v)), 0.8),
                _ => Vec::new(),
            },
            0.4,
            0.2,
            (0, 0),
        ),
        layer(
            "bass",
            LayerKind::Bass,
            "bass",
            |ctx, m, d, v| {
                band::play(ctx, &E2_BASS, &[m], d.clamp(0.2, 0.5), v, || {
                    scaled(super::bossa_noir::pluck(m, d.clamp(0.2, 0.5), 1, 0.4, 0.995), v)
                })
            },
            0.6,
            0.0,
            (40, 52),
        ),
        layer(
            "chords",
            LayerKind::Comp,
            "guitar",
            |ctx, m, d, v| {
                band::play(ctx, &E2_CHORDS, &[m], d.clamp(0.06, 0.18), v, || {
                    scaled(
                        super::dark_tango::pluck(m, d.clamp(0.06, 0.18), i64::from(m % 4), 0.95, 0.99),
                        v,
                    )
                })
            },
            0.28,
            -0.25,
            (52, 67),
        ),
        layer(
            "violin",
            LayerKind::Arp,
            "violin",
            |ctx, m, d, v| {
                band::play(ctx, &E2_VIOLIN, &[m], d.clamp(0.15, 0.5), v, || {
                    scaled(
                        super::baroque_storm::strng(m, d.clamp(0.15, 0.5), 2600.0, 0.007, 0.03),
                        v,
                    )
                })
            },
            0.14,
            0.3,
            (64, 79),
        ),
        riser(),
    ]
}

/// The Classic bed.
///
/// # Errors
/// None in practice (the table names only the theme's layers).
pub fn classic() -> Result<Box<dyn Bed>, ContentError> {
    fresh::bed("flamenco", layers, ROOM, PLAIN, Vec::new(), 0)
}

/// The Composed bed for the fight's story `cues` and the music `seed`.
///
/// # Errors
/// As [`classic`].
pub fn composed(cues: Vec<Cue>, seed: u64) -> Result<Box<dyn Bed>, ContentError> {
    fresh::grooved("flamenco", layers, ROOM, TABLE, cues, seed, &GROOVE)
}
