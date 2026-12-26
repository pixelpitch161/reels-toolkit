//! Theme: thrash attack, a Studio theme (the batch of 2026-11-18; no kit mood behind it). Fast and furious: palm-muted chugging guitars, a driven bass and double-kick drums under crashing cymbals.
//! Built for E minor; any chord works (the layers voice the chord's tones in their ranges). Both arrangements are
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
    name: "thrash_attack",
    ported: true,
    card: &CARD,
    options: &[],
    voices: &[crate::themes::band::BASS_GUITAR, crate::themes::band::ELECTRIC],
    own_voice: super::no_own_voice,
    classic: |_| classic(),
    composed: Some(|_, c, s| composed(c, s)),
};

/// The chord loops, the first one the preset's.
pub static LOOPS: [&[&str]; 3] = [
    &["Em", "Em", "C", "D", "Em", "Em", "Bb", "B"],
    &["Em", "C", "D", "B"],
    &["Em", "G", "F", "Em"],
];

/// The tempo range, bpm.
pub const TEMPO: (f64, f64) = (150.0, 172.0);

/// What the interface says about the theme.
pub static CARD: ThemeCard = ThemeCard {
    display: "Thrash attack",
    text: "Fast and furious: palm-muted chugging guitars, a driven bass and double-kick drums under crashing cymbals.",
    key: "E",
    scale: "minor",
    chord_loops: &LOOPS,
    presets: &PRESETS,
    bars: (24, 44),
};

/// The pair the theme was made for, once on each of its loops (no kit config: a Studio theme).
pub static PRESETS: [Preset; 3] = [
    Preset {
        config: "studio/thrash_attack/1",
        fighters: ["ELECTRIC", "DRUMS"],
        bpm: 164.0,
        key: "E",
        scale: "minor",
        intro: ["Em", "B"],
        chord_loop: LOOPS[0],
        tail: &[],
    },
    Preset {
        config: "studio/thrash_attack/2",
        fighters: ["ELECTRIC", "DRUMS"],
        bpm: 164.0,
        key: "E",
        scale: "minor",
        intro: ["Em", "B"],
        chord_loop: LOOPS[1],
        tail: &[],
    },
    Preset {
        config: "studio/thrash_attack/3",
        fighters: ["ELECTRIC", "DRUMS"],
        bpm: 164.0,
        key: "E",
        scale: "minor",
        intro: ["Em", "Em"],
        chord_loop: LOOPS[2],
        tail: &[],
    },
];

/// The Composed arrangement's table.
pub const TABLE: ArrangementTable = ArrangementTable {
    fight: &[("drums", 2), ("double", 1), ("bass", 2), ("chug", 2), ("chords", 2)],
    fill: &["drums", "double"],
    breakdown: &[("chug", 2), ("bass", 1), ("chords", 1)],
    final_exchange: &[("drums", 3), ("double", 3), ("bass", 3), ("chug", 3), ("chords", 3)],
    ability: &["chords", "drums"],
    victory: &[("drums", 2), ("double", 2), ("bass", 2), ("chug", 3)],
    build: &[
        ("drums", 3),
        ("double", 3),
        ("bass", 3),
        ("chug", 3),
        ("chords", 3),
        ("riser", 1),
    ],
};

/// The Classic arrangement's table: the band at one steady level.
pub const PLAIN: ArrangementTable = fresh::plain(
    &[("drums", 2), ("double", 1), ("bass", 2), ("chug", 1), ("chords", 2)],
    &[
        ("drums", 3),
        ("double", 3),
        ("bass", 3),
        ("chug", 3),
        ("chords", 3),
        ("riser", 1),
    ],
);

/// The thrash attack's own band (sound upgrade, stage 2): the thrash skank beat (the kick on the beat, the snare on
/// every off-beat) with the hats on the eighths and a backbeat when it is light, the double kicks galloping and then
/// rolling sixteenths, the palm-muted chug in gallops and sixteenths with the fifth on its accents, the bass locked
/// to it, and the open power chords slashing on a three-three-two.
pub static GROOVE: Groove = Groove {
    push_ms: 3.0,
    vel_spread: 0.08,
    parts: &[
        Part {
            layer: "drums",
            lines: &[
                upto(1, Play::Drum(KICK), "X.......X......."),
                upto(1, Play::Drum(SNARE), "....X.......X..."),
                line(1, Play::Drum(HAT), "x.x.x.x.x.x.x.x."),
                line(2, Play::Drum(KICK), "X...X...X...X..."),
                line(2, Play::Drum(SNARE), "..X...X...X...X."),
                only(3, Play::Drum(CRASH), "X...............................").maybe(0.6),
                only(3, Play::Drum(SNARE), "...............g").maybe(0.5),
            ],
            fill: &[
                line(1, Play::Drum(SNARE), "xxxxXxXX"),
                line(1, Play::Drum(KICK), "X.X.X.X."),
            ],
        },
        Part {
            layer: "double",
            lines: &[
                upto(1, Play::Drum(CLAP), "X.xx....X.xx...."),
                only(2, Play::Drum(CLAP), "X.xxX.xxX.xxX.xx"),
                only(3, Play::Drum(CLAP), "x.x.x.x.x.x.x.x."),
                only(3, Play::Drum(SHAKER), ".x.x.x.x.x.x.x.x"),
            ],
            fill: &[line(1, Play::Drum(CLAP), "x.x.xxxx")],
        },
        Part {
            layer: "bass",
            lines: &[
                upto(1, Play::Root, "X_______X_______"),
                only(2, Play::Root, "X.xxX.xxX.xxX.x."),
                only(3, Play::Root, "XxxxXxxxXxxxXx.x"),
            ],
            fill: &[],
        },
        Part {
            layer: "chug",
            lines: &[
                upto(1, Play::Root, "X.xx....X.xx...."),
                only(2, Play::Root, "X.xxX.xxX.xxX.xx"),
                line(3, Play::Root, "XxxxXxxxXxxxXx.xXxxxXxxxXxxxX.X."),
                line(2, Play::Fifth, "X.......X......."),
            ],
            fill: &[],
        },
        Part {
            layer: "chords",
            lines: &[
                upto(1, Play::Chord, "X_______________"),
                line(2, Play::Chord, "X_.X_.X_........"),
                only(3, Play::Chord, "........X_.X_.X."),
            ],
            fill: &[],
        },
    ],
    mix: &[("bass", -2.0), ("guitar2", 6.5), ("guitar", 1.5), ("kit", -1.0)],
    lows: &["bass"],
    room: Some(BandRoom {
        home: band::GARAGE,
        buses: &["bass", "guitar", "guitar2"],
    }),
    rigs: &[("bass", band::BASS_AMP), ("guitar", band::AMP), ("guitar2", band::AMP)],
    ..STRAIGHT
};

/// The bass layer through the bass guitar's voice under Composed (Voice Engine 2, stage 7).
const E2_BASS: band::Part = band::Part {
    voice: band::BASS_GUITAR,
    players: band::SOLO,
    ring: 0.25,
    level: 2.2,
    how: band::How::Pluck(Technique::Picked),
};

/// The chug layer through the electric's voice under Composed (Voice Engine 2, stage 7).
const E2_CHUG: band::Part = band::Part {
    voice: band::ELECTRIC,
    players: band::SOLO,
    ring: 0.1,
    level: 0.412,
    how: band::How::Muted,
};

/// The chords layer through the electric's voice under Composed (Voice Engine 2, stage 7).
const E2_CHORDS: band::Part = band::Part {
    voice: band::ELECTRIC,
    players: band::SOLO,
    ring: 0.12,
    level: 0.308,
    how: band::How::Pluck(Technique::Picked),
};

/// The layers.
pub fn layers() -> Vec<Layer> {
    vec![
        layer(
            "drums",
            LayerKind::Drums,
            "kit",
            |_, m, _, v| match m {
                KICK => scaled(super::prog_duel::kick(), v),
                SNARE => scaled(super::prog_duel::snare(seed_of(v)), 0.8 * v),
                HAT => scaled(super::prog_duel::hat(false), 0.4 * v),
                CRASH => scaled(synth::crash(1.4), 0.3 * v),
                _ => Vec::new(),
            },
            0.45,
            0.0,
            (0, 0),
        ),
        layer(
            "double",
            LayerKind::Perc,
            "kit",
            |_, m, _, v| match m {
                CLAP => scaled(super::prog_duel::kick(), 0.6 * v),
                SHAKER => scaled(super::prog_duel::kick(), 0.4 * v),
                _ => Vec::new(),
            },
            0.3,
            0.0,
            (0, 0),
        ),
        layer(
            "bass",
            LayerKind::Bass,
            "bass",
            |ctx, m, d, v| {
                band::play(ctx, &E2_BASS, &[m], d.clamp(0.08, 0.3), v, || {
                    super::prog_duel::bass_note(m, d.clamp(0.08, 0.3), v, 0.9)
                })
            },
            0.28,
            0.0,
            (28, 40),
        ),
        layer(
            "chug",
            LayerKind::Bass,
            "guitar",
            |ctx, m, d, v| {
                band::play(ctx, &E2_CHUG, &[m, m + 7, m + 12], d.clamp(0.06, 0.2), v, || {
                    scaled(super::stadium_rock::pgtr(m, d.clamp(0.06, 0.2), true, false), v)
                })
            },
            0.6,
            -0.25,
            (40, 52),
        ),
        layer(
            "chords",
            LayerKind::Comp,
            "guitar2",
            |ctx, m, d, v| {
                band::play(
                    ctx,
                    &E2_CHORDS,
                    &[m, m + 7, m + 12, m + 19],
                    d.clamp(0.1, 0.4),
                    v,
                    || scaled(super::stadium_rock::pgtr(m, d.clamp(0.1, 0.4), false, true), v),
                )
            },
            0.18,
            0.25,
            (40, 52),
        ),
        riser(),
    ]
}

/// The Classic bed.
///
/// # Errors
/// None in practice (the table names only the theme's layers).
pub fn classic() -> Result<Box<dyn Bed>, ContentError> {
    fresh::bed("thrash_attack", layers, ROOM, PLAIN, Vec::new(), 0)
}

/// The Composed bed for the fight's story `cues` and the music `seed`.
///
/// # Errors
/// As [`classic`].
pub fn composed(cues: Vec<Cue>, seed: u64) -> Result<Box<dyn Bed>, ContentError> {
    fresh::grooved("thrash_attack", layers, ROOM, TABLE, cues, seed, &GROOVE)
}
