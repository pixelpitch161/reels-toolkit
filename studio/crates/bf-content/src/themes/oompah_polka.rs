//! Theme: oompah polka, a Studio theme (the batch of 2026-11-18; no kit mood behind it). Cheeky, bouncy beer-hall fun: a tuba oom, an accordion pah, clarinet runs and a trumpet tune over a snare.
//! Built for Bb major; any chord works (the layers voice the chord's tones in their ranges). Both arrangements are
//! layered beds over the Studio themes' [frame](super::fresh): the Classic one a plain cut of the Composed one, with
//! no story cues.

use crate::themes::band;
use bf_sound::music::groove::{Groove, Part, Play, STRAIGHT, line, only, upto};
use bf_sound::music::layers::{ArrangementTable, CRASH, Cue, HAT, KICK, Layer, LayerKind, SNARE};
use bf_sound::polish::BandRoom;
use bf_sound::synth;
use bf_sound::traits::Bed;
use bf_sound::voice::engine2::play::Register;

use super::balkan_fire::layers::{layer, riser, scaled, seed_of};
use super::fresh::{self, ROOM};
use super::{Preset, Theme};
use crate::cards::ThemeCard;
use crate::error::ContentError;

/// The theme as the registry lists it: no options, no voices of its own.
pub static THEME: Theme = Theme {
    name: "oompah_polka",
    ported: true,
    card: &CARD,
    options: &[],
    voices: &[
        crate::themes::band::TUBA,
        crate::themes::band::ACCORDION,
        crate::themes::band::CLARINET,
        crate::themes::band::TRUMPET,
    ],
    own_voice: super::no_own_voice,
    classic: |_| classic(),
    composed: Some(|_, c, s| composed(c, s)),
};

/// The chord loops, the first one the preset's.
pub static LOOPS: [&[&str]; 3] = [
    &["Bb", "Bb", "F7", "F7", "F7", "F7", "Bb", "Bb"],
    &["Bb", "Eb", "F7", "Bb"],
    &["Bb", "F7", "Bb", "F7"],
];

/// The tempo range, bpm.
pub const TEMPO: (f64, f64) = (116.0, 140.0);

/// What the interface says about the theme.
pub static CARD: ThemeCard = ThemeCard {
    display: "Oompah polka",
    text: "Cheeky, bouncy beer-hall fun: a tuba oom, an accordion pah, clarinet runs and a trumpet tune over a snare.",
    key: "Bb",
    scale: "major",
    chord_loops: &LOOPS,
    presets: &PRESETS,
    bars: (24, 42),
};

/// The pair the theme was made for, once on each of its loops (no kit config: a Studio theme).
pub static PRESETS: [Preset; 3] = [
    Preset {
        config: "studio/oompah_polka/1",
        fighters: ["TUBA", "ACCORDION"],
        bpm: 128.0,
        key: "Bb",
        scale: "major",
        intro: ["Bb", "Bb"],
        chord_loop: LOOPS[0],
        tail: &[],
    },
    Preset {
        config: "studio/oompah_polka/2",
        fighters: ["TUBA", "ACCORDION"],
        bpm: 128.0,
        key: "Bb",
        scale: "major",
        intro: ["Bb", "Bb"],
        chord_loop: LOOPS[1],
        tail: &[],
    },
    Preset {
        config: "studio/oompah_polka/3",
        fighters: ["TUBA", "ACCORDION"],
        bpm: 128.0,
        key: "Bb",
        scale: "major",
        intro: ["Bb", "F7"],
        chord_loop: LOOPS[2],
        tail: &[],
    },
];

/// The Composed arrangement's table.
pub const TABLE: ArrangementTable = ArrangementTable {
    fight: &[
        ("drums", 2),
        ("bass", 2),
        ("chords", 2),
        ("clarinet", 2),
        ("trumpet", 1),
    ],
    fill: &["drums"],
    breakdown: &[("clarinet", 2), ("bass", 1), ("chords", 1)],
    final_exchange: &[
        ("drums", 3),
        ("bass", 3),
        ("chords", 3),
        ("clarinet", 3),
        ("trumpet", 2),
    ],
    ability: &["chords", "drums"],
    victory: &[("drums", 2), ("bass", 2), ("clarinet", 3), ("trumpet", 1)],
    build: &[("drums", 3), ("bass", 3), ("chords", 3), ("clarinet", 3), ("riser", 1)],
};

/// The Classic arrangement's table: the band at one steady level.
pub const PLAIN: ArrangementTable = fresh::plain(
    &[
        ("drums", 2),
        ("bass", 2),
        ("chords", 2),
        ("clarinet", 1),
        ("trumpet", 1),
    ],
    &[("drums", 3), ("bass", 3), ("chords", 3), ("clarinet", 3), ("riser", 1)],
);

/// The oompah polka's own band (sound upgrade, stage 2): the polka in two, the tuba's oom on every beat (root and
/// fifth) and the accordion's pah on every off-beat, the bass drum with the tuba and the snare with the accordion
/// (a drag into the next bar when it opens up), a tambourine in eighths, and the clarinet running the chord in
/// eighths, then in sixteenths, a two-bar run up and back.
pub static GROOVE: Groove = Groove {
    push_ms: 5.0,
    vel_spread: 0.1,
    parts: &[
        Part {
            layer: "drums",
            lines: &[
                upto(1, Play::Drum(KICK), "X.......X......."),
                line(2, Play::Drum(KICK), "X...x...X...x..."),
                line(1, Play::Drum(SNARE), "..x...x...x...x."),
                line(2, Play::Drum(HAT), "x.x.x.x.x.x.x.x."),
                only(3, Play::Drum(SNARE), "...g.......g...........g....ggx.").maybe(0.8),
            ],
            fill: &[],
        },
        Part {
            layer: "bass",
            lines: &[
                upto(1, Play::Root, "x..............."),
                upto(1, Play::Fifth, "........x......."),
                line(2, Play::Root, "X.......X......."),
                line(2, Play::Fifth, "....x.......x..."),
                only(3, Play::Third, "..............................x."),
            ],
            fill: &[],
        },
        Part {
            layer: "chords",
            lines: &[
                upto(1, Play::Chord, "..x.......x....."),
                line(2, Play::Chord, "..x...x...x...x."),
                only(3, Play::Upper, "...g.......g....").maybe(0.6),
            ],
            fill: &[],
        },
        Part {
            layer: "clarinet",
            lines: &[
                upto(1, Play::Tone(0), "x..............."),
                upto(1, Play::Tone(1), "....x..........."),
                upto(1, Play::Tone(2), "........x......."),
                upto(1, Play::Tone(3), "............x..."),
                line(2, Play::Tone(0), "X...............X..............."),
                line(2, Play::Tone(1), "..x...........x.....x..........."),
                line(2, Play::Tone(2), "....x.......x.....x.....X......."),
                line(2, Play::Tone(3), "......x...x...........x.....x..."),
                line(2, Play::Tone(4), "........X.................x...x."),
                only(3, Play::Tone(0), "...............o................"),
                only(3, Play::Tone(1), ".o...........o...o.............."),
                only(3, Play::Tone(2), "...o.......o.......o...........o"),
                only(3, Play::Tone(3), ".....o...o...........o...o...o.."),
                only(3, Play::Tone(4), ".......o...............o...o...."),
            ],
            fill: &[],
        },
    ],
    mix: &[("clarinet", 0.5), ("trumpet", 1.5)],
    room: Some(BandRoom {
        home: band::DANCE_HALL,
        buses: &["tuba", "accordion", "clarinet", "trumpet"],
    }),
    ..STRAIGHT
};

/// The bass layer through the tuba's voice under Composed (Voice Engine 2, stage 7).
const E2_BASS: band::Part = band::Part {
    voice: band::TUBA,
    players: band::SOLO,
    ring: 0.12,
    level: 1.0,
    how: band::How::Plain,
};

/// The chords layer through the accordion's voice under Composed (Voice Engine 2, stage 7).
const E2_CHORDS: band::Part = band::Part {
    voice: band::ACCORDION,
    players: band::SOLO,
    ring: 0.12,
    level: 1.0,
    how: band::How::Reeds(Register::Musette),
};

/// The clarinet layer through the clarinet's voice under Composed (Voice Engine 2, stage 7).
const E2_CLARINET: band::Part = band::Part {
    voice: band::CLARINET,
    players: band::SOLO,
    ring: 0.15,
    level: 1.27,
    how: band::How::Plain,
};

/// The trumpet layer through the trumpet's voice under Composed (Voice Engine 2, stage 7).
const E2_TRUMPET: band::Part = band::Part {
    voice: band::TRUMPET,
    players: band::PAIR,
    ring: 0.15,
    level: 1.0,
    how: band::How::Plain,
};

/// The layers.
pub fn layers() -> Vec<Layer> {
    vec![
        layer(
            "drums",
            LayerKind::Drums,
            "drums",
            |_, m, _, v| match m {
                KICK => scaled(super::big_top::bass_drum(v), 1.0),
                SNARE => scaled(super::big_top::snare(v), 0.8),
                HAT => scaled(super::big_top::tambourine(v, seed_of(v)), 0.3 * v),
                CRASH => scaled(synth::crash(1.2), 0.2 * v),
                _ => Vec::new(),
            },
            0.45,
            0.0,
            (0, 0),
        ),
        layer(
            "bass",
            LayerKind::Bass,
            "tuba",
            |ctx, m, d, v| {
                band::play(ctx, &E2_BASS, &[m], d.clamp(0.12, 0.3), v, || {
                    scaled(
                        super::villain_march::brass(&[m], d.clamp(0.12, 0.3), 0.01, 800.0, 0.5),
                        v,
                    )
                })
            },
            0.4,
            0.0,
            (34, 46),
        ),
        layer(
            "chords",
            LayerKind::Comp,
            "accordion",
            |ctx, m, d, v| {
                band::play(ctx, &E2_CHORDS, &[m], d.clamp(0.08, 0.18), v, || {
                    scaled(
                        super::balkan_fire::reed(
                            &[m],
                            d.clamp(0.08, 0.18),
                            0.005,
                            0.04,
                            2400.0,
                            super::balkan_fire::MUSETTE,
                        ),
                        v,
                    )
                })
            },
            0.15,
            -0.25,
            (55, 69),
        ),
        layer(
            "clarinet",
            LayerKind::Arp,
            "clarinet",
            |ctx, m, d, v| {
                band::play(ctx, &E2_CLARINET, &[m], d.clamp(0.1, 0.25), v, || {
                    scaled(super::dark_tango::reed(m, d.clamp(0.1, 0.25), 0.01, 0.2), v)
                })
            },
            0.12,
            0.3,
            (67, 82),
        ),
        layer(
            "trumpet",
            LayerKind::Pad,
            "trumpet",
            |ctx, m, d, v| {
                band::play(ctx, &E2_TRUMPET, &[m], d.min(1.5), v, || {
                    scaled(super::villain_march::brass(&[m], d.min(1.5), 0.02, 2800.0, 0.9), v)
                })
            },
            0.05,
            0.15,
            (62, 74),
        ),
        riser(),
    ]
}

/// The Classic bed.
///
/// # Errors
/// None in practice (the table names only the theme's layers).
pub fn classic() -> Result<Box<dyn Bed>, ContentError> {
    fresh::bed("oompah_polka", layers, ROOM, PLAIN, Vec::new(), 0)
}

/// The Composed bed for the fight's story `cues` and the music `seed`.
///
/// # Errors
/// As [`classic`].
pub fn composed(cues: Vec<Cue>, seed: u64) -> Result<Box<dyn Bed>, ContentError> {
    fresh::grooved("oompah_polka", layers, ROOM, TABLE, cues, seed, &GROOVE)
}
