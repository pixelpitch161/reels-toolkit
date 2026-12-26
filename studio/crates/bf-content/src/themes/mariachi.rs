//! Theme: mariachi showdown, a Studio theme (the batch of 2026-11-16; no kit mood behind it): a vihuela strumming the chord, a guitarrón on the root, a violin section, bright trumpet stabs and light percussion.
//! Built for G major; any chord works (the layers voice the chord's tones in their ranges). Both
//! arrangements are layered beds over the Studio themes' [frame](super::fresh): the Classic one a plain cut of
//! the Composed one, with no story cues.

use crate::themes::band;
use bf_sound::music::groove::{Groove, Part, Play, STRAIGHT, line, only, upto};
use bf_sound::music::layers::{ArrangementTable, CRASH, Cue, HAT, KICK, Layer, LayerKind, SNARE};
use bf_sound::polish::BandRoom;
use bf_sound::synth;
use bf_sound::traits::Bed;
use bf_sound::voice::engine2::play::Technique;

use super::balkan_fire::layers::{layer, riser, scaled, seed_of};
use super::baroque_storm::strng;
use super::bossa_noir::{kick_felt, pluck, shaker};
use super::fresh::{self, ROOM};
use super::mambo::clave;
use super::villain_march::brass;
use super::{Preset, Theme};
use crate::cards::ThemeCard;
use crate::error::ContentError;

/// The theme as the registry lists it: no options, no voices of its own.
pub static THEME: Theme = Theme {
    name: "mariachi",
    ported: true,
    card: &CARD,
    options: &[],
    voices: &[
        crate::themes::band::ACOUSTIC,
        crate::themes::band::VIOLIN,
        crate::themes::band::TRUMPET,
    ],
    own_voice: super::no_own_voice,
    classic: |_| classic(),
    composed: Some(|_, c, s| composed(c, s)),
};

/// The chord loops, the first one the preset's.
pub static LOOPS: [&[&str]; 3] = [
    &["G", "G", "C", "D7", "G", "G", "D7", "D7"],
    &["G", "Em", "C", "D7"],
    &["G", "C", "D7", "G"],
];

/// The tempo range, bpm.
pub const TEMPO: (f64, f64) = (130.0, 160.0);

/// What the interface says about the theme.
pub static CARD: ThemeCard = ThemeCard {
    display: "Mariachi showdown",
    text: "Sunlit and proud, with a dueling edge: a strummed vihuela, a guitarrón bass, violin swells and bright trumpet stabs.",
    key: "G",
    scale: "major",
    chord_loops: &LOOPS,
    presets: &PRESETS,
    bars: (24, 42),
};

/// The pair the theme was made for, once on each of its loops (no kit config: a Studio theme).
pub static PRESETS: [Preset; 3] = [
    Preset {
        config: "studio/mariachi/1",
        fighters: ["TRUMPET", "MELLOPHONE"],
        bpm: 144.0,
        key: "G",
        scale: "major",
        intro: ["G", "D7"],
        chord_loop: LOOPS[0],
        tail: &[],
    },
    Preset {
        config: "studio/mariachi/2",
        fighters: ["TRUMPET", "MELLOPHONE"],
        bpm: 144.0,
        key: "G",
        scale: "major",
        intro: ["G", "D7"],
        chord_loop: LOOPS[1],
        tail: &[],
    },
    Preset {
        config: "studio/mariachi/3",
        fighters: ["TRUMPET", "MELLOPHONE"],
        bpm: 144.0,
        key: "G",
        scale: "major",
        intro: ["G", "G"],
        chord_loop: LOOPS[2],
        tail: &[],
    },
];

/// The Composed arrangement's table.
pub const TABLE: ArrangementTable = ArrangementTable {
    fight: &[("drums", 1), ("bass", 2), ("vihuela", 2), ("violins", 1), ("chords", 1)],
    fill: &["drums", "vihuela"],
    breakdown: &[("vihuela", 1), ("violins", 2)],
    final_exchange: &[("drums", 2), ("bass", 3), ("vihuela", 3), ("violins", 2), ("chords", 3)],
    ability: &["chords", "drums"],
    victory: &[("drums", 1), ("bass", 2), ("vihuela", 2), ("violins", 3)],
    build: &[
        ("drums", 3),
        ("bass", 3),
        ("vihuela", 3),
        ("violins", 3),
        ("chords", 2),
        ("riser", 1),
    ],
};

/// The mariachi's own band (sound upgrade, stage 2): the felt kick on 1 and 3 and the clave on 2 and 4 over the
/// shaker's eighths, the guitarrón's oom on the root and the fifth (walking through the octave and the third at the
/// top), the vihuela's pah on 2 and 4 and the off-beats with a rasgueo for the fill, and the trumpets' tutti punches
/// in a two-bar call.
pub static GROOVE: Groove = Groove {
    push_ms: 5.0,
    vel_spread: 0.09,
    parts: &[
        Part {
            layer: "drums",
            lines: &[
                line(1, Play::Drum(KICK), "x.......x......."),
                line(1, Play::Drum(SNARE), "....x.......x..."),
                upto(1, Play::Drum(HAT), "..o...o...o...o."),
                line(2, Play::Drum(HAT), "o.x.o.x.o.x.o.x."),
                only(3, Play::Drum(HAT), ".g.g.g.g.g.g.g.g").maybe(0.6),
                only(3, Play::Drum(KICK), "......o.........").maybe(0.5),
            ],
            fill: &[
                line(1, Play::Drum(SNARE), "x..x..x."),
                line(1, Play::Drum(KICK), "....x..."),
            ],
        },
        Part {
            layer: "bass",
            lines: &[
                line(1, Play::Root, "x_.............."),
                line(1, Play::Fifth, "........x_......"),
                only(3, Play::Octave, "....o...........").maybe(0.6),
                only(3, Play::Third, "............x..."),
            ],
            fill: &[],
        },
        Part {
            layer: "vihuela",
            lines: &[
                upto(1, Play::Chord, "....x.......x..."),
                line(2, Play::Chord, "..x...x...x...x."),
                line(2, Play::Upper, "...g.......g....").maybe(0.6),
                only(3, Play::Upper, "x...x...x...x..."),
            ],
            fill: &[line(1, Play::Chord, "x.xxx.xX")],
        },
        Part {
            layer: "chords",
            lines: &[
                upto(1, Play::Chord, "x.........x....."),
                line(2, Play::Chord, "X.....x.....x...x...x.x.....X___"),
                only(3, Play::Upper, "...x.......x....").maybe(0.5),
            ],
            fill: &[],
        },
    ],
    room: Some(BandRoom {
        home: band::STREET,
        buses: &["guitarron", "vihuela", "violins", "trumpets"],
    }),
    ..STRAIGHT
};

/// The Classic arrangement's table: the band at one steady level.
pub const PLAIN: ArrangementTable = fresh::plain(
    &[("drums", 1), ("bass", 2), ("vihuela", 2), ("chords", 1)],
    &[
        ("drums", 3),
        ("bass", 3),
        ("vihuela", 3),
        ("violins", 3),
        ("chords", 2),
        ("riser", 1),
    ],
);

/// The vihuela layer through the acoustic's voice under Composed (Voice Engine 2, stage 7).
const E2_VIHUELA: band::Part = band::Part {
    voice: band::ACOUSTIC,
    players: band::SOLO,
    ring: 0.3,
    level: 1.0,
    how: band::How::Pluck(Technique::Nails),
};

/// The violins layer through the violin's voice under Composed (Voice Engine 2, stage 7).
const E2_VIOLINS: band::Part = band::Part {
    voice: band::VIOLIN,
    players: band::STRINGS,
    ring: 0.25,
    level: 0.573,
    how: band::How::Plain,
};

/// The chords layer through the trumpet's voice under Composed (Voice Engine 2, stage 7).
const E2_CHORDS: band::Part = band::Part {
    voice: band::TRUMPET,
    players: band::PAIR,
    ring: 0.15,
    level: 1.07,
    how: band::How::Plain,
};

/// The layers.
pub fn layers() -> Vec<Layer> {
    vec![
        layer(
            "drums",
            LayerKind::Drums,
            "perc",
            |_, m, _, v| match m {
                KICK => scaled(kick_felt(), v),
                SNARE => scaled(clave(), 0.5 * v),
                HAT => scaled(shaker(seed_of(v), v > 0.5), 0.6 * v),
                CRASH => scaled(synth::crash(1.0), 0.15 * v),
                _ => Vec::new(),
            },
            0.6,
            0.0,
            (0, 0),
        ),
        layer(
            "bass",
            LayerKind::Bass,
            "guitarron",
            |_, m, d, v| scaled(pluck(m, d.clamp(0.2, 0.6), 1, 0.4, 0.995), v),
            0.7,
            0.0,
            (40, 52),
        ),
        layer(
            "vihuela",
            LayerKind::Comp,
            "vihuela",
            |ctx, m, d, v| {
                band::play(ctx, &E2_VIHUELA, &[m], d.clamp(0.1, 0.25), v, || {
                    scaled(pluck(m, d.clamp(0.1, 0.25), i64::from(m % 3), 0.8, 0.992), v)
                })
            },
            0.22,
            -0.3,
            (59, 72),
        ),
        layer(
            "violins",
            LayerKind::Pad,
            "violins",
            |ctx, m, d, v| {
                band::play(ctx, &E2_VIOLINS, &[m], d, v, || {
                    scaled(strng(m, d, 1800.0, 0.004, 0.08), v)
                })
            },
            0.15,
            0.3,
            (67, 79),
        ),
        layer(
            "chords",
            LayerKind::Comp,
            "trumpets",
            |ctx, m, d, v| {
                band::play(ctx, &E2_CHORDS, &[m], d.clamp(0.12, 0.3), v, || {
                    scaled(brass(&[m], d.clamp(0.12, 0.3), 0.01, 3000.0, 1.0), v)
                })
            },
            0.12,
            0.15,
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
    fresh::bed("mariachi", layers, ROOM, PLAIN, Vec::new(), 0)
}

/// The Composed bed for the fight's story `cues` and the music `seed`.
///
/// # Errors
/// As [`classic`].
pub fn composed(cues: Vec<Cue>, seed: u64) -> Result<Box<dyn Bed>, ContentError> {
    fresh::grooved("mariachi", layers, ROOM, TABLE, cues, seed, &GROOVE)
}
