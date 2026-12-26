//! Theme: klezmer freylekh, a Studio theme (the batch of 2026-11-18; no kit mood behind it). A whirling wedding dance that spins ever faster: a wailing clarinet and a violin over an oom-pah accordion, a tuba and a frame drum.
//! Built for D harmonic minor; any chord works (the layers voice the chord's tones in their ranges). Both arrangements are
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
    name: "klezmer",
    ported: true,
    card: &CARD,
    options: &[],
    voices: &[
        crate::themes::band::TUBA,
        crate::themes::band::ACCORDION,
        crate::themes::band::VIOLIN,
        crate::themes::band::CLARINET,
    ],
    own_voice: super::no_own_voice,
    classic: |_| classic(),
    composed: Some(|_, c, s| composed(c, s)),
};

/// The chord loops, the first one the preset's.
pub static LOOPS: [&[&str]; 3] = [
    &["Dm", "Dm", "A7", "A7", "Gm", "Dm", "A7", "Dm"],
    &["Dm", "Gm", "A7", "Dm"],
    &["Dm", "C", "Bb", "A7"],
];

/// The tempo range, bpm.
pub const TEMPO: (f64, f64) = (120.0, 150.0);

/// What the interface says about the theme.
pub static CARD: ThemeCard = ThemeCard {
    display: "Klezmer freylekh",
    text: "A whirling wedding dance that spins ever faster: a wailing clarinet and a violin over an oom-pah accordion, a tuba and a frame drum.",
    key: "D",
    scale: "harmonic minor",
    chord_loops: &LOOPS,
    presets: &PRESETS,
    bars: (24, 42),
};

/// The pair the theme was made for, once on each of its loops (no kit config: a Studio theme).
pub static PRESETS: [Preset; 3] = [
    Preset {
        config: "studio/klezmer/1",
        fighters: ["CLARINET", "VIOLIN"],
        bpm: 136.0,
        key: "D",
        scale: "harmonic minor",
        intro: ["Dm", "Dm"],
        chord_loop: LOOPS[0],
        tail: &[],
    },
    Preset {
        config: "studio/klezmer/2",
        fighters: ["CLARINET", "VIOLIN"],
        bpm: 136.0,
        key: "D",
        scale: "harmonic minor",
        intro: ["Dm", "Dm"],
        chord_loop: LOOPS[1],
        tail: &[],
    },
    Preset {
        config: "studio/klezmer/3",
        fighters: ["CLARINET", "VIOLIN"],
        bpm: 136.0,
        key: "D",
        scale: "harmonic minor",
        intro: ["Dm", "A7"],
        chord_loop: LOOPS[2],
        tail: &[],
    },
];

/// The Composed arrangement's table.
pub const TABLE: ArrangementTable = ArrangementTable {
    fight: &[("drums", 2), ("bass", 2), ("chords", 2), ("fiddle", 2), ("clarinet", 1)],
    fill: &["drums"],
    breakdown: &[("fiddle", 2), ("bass", 1), ("chords", 1)],
    final_exchange: &[("drums", 3), ("bass", 3), ("chords", 3), ("fiddle", 3), ("clarinet", 2)],
    ability: &["chords", "drums"],
    victory: &[("drums", 2), ("bass", 2), ("fiddle", 3), ("clarinet", 1)],
    build: &[("drums", 3), ("bass", 3), ("chords", 3), ("fiddle", 3), ("riser", 1)],
};

/// The Classic arrangement's table: the band at one steady level.
pub const PLAIN: ArrangementTable = fresh::plain(
    &[("drums", 2), ("bass", 2), ("chords", 2), ("fiddle", 1), ("clarinet", 1)],
    &[("drums", 3), ("bass", 3), ("chords", 3), ("fiddle", 3), ("riser", 1)],
);

/// The klezmer's own band (sound upgrade, stage 2): a freylekh in the bulgar's 3-3-2, the tuba's oom on 1 and 3
/// (root and fifth) answered by the accordion on the 3-3-2's off-accents, the frame drum's beat with the bulgar
/// on the rim and a tambourine in eighths, and the fiddle running the chord in the 3-3-2 and then in sixteenths
/// with the same accents.
pub static GROOVE: Groove = Groove {
    push_ms: 5.0,
    vel_spread: 0.1,
    parts: &[
        Part {
            layer: "drums",
            lines: &[
                line(1, Play::Drum(KICK), "X.......X......."),
                upto(1, Play::Drum(SNARE), "....x.......x..."),
                line(2, Play::Drum(SNARE), "...x..x....x..x."),
                line(2, Play::Drum(HAT), "x.x.x.x.x.x.x.x."),
                only(3, Play::Drum(HAT), ".g.g.g.g.g.g.g.g").maybe(0.8),
                only(3, Play::Drum(KICK), "..........................X.X...").maybe(0.6),
            ],
            fill: &[],
        },
        Part {
            layer: "bass",
            lines: &[
                upto(2, Play::Root, "x..............."),
                upto(2, Play::Fifth, "........x......."),
                only(2, Play::Fifth, "..............................g."),
                only(3, Play::Root, "x.....x.x.......x.....x.x......."),
                only(3, Play::Fifth, "...x.......x..x....x.......x..x."),
            ],
            fill: &[],
        },
        Part {
            layer: "chords",
            lines: &[
                upto(1, Play::Chord, "....x.......x..."),
                line(2, Play::Chord, "...x..x....x..x."),
                only(3, Play::Upper, ".......g.......g").maybe(0.6),
            ],
            fill: &[],
        },
        Part {
            layer: "fiddle",
            lines: &[
                upto(2, Play::Tone(0), "X..............................."),
                upto(2, Play::Tone(1), "...x..........x.........X......."),
                upto(2, Play::Tone(2), "......x....x..........x....x...."),
                upto(2, Play::Tone(3), "........X..........x..........x."),
                upto(2, Play::Tone(4), "................X..............."),
                only(3, Play::Tone(0), "X.......X.......X.......X.....x."),
                only(3, Play::Tone(1), ".o.....o.o.....o.o.....o.o...o.o"),
                only(3, Play::Tone(2), "..o...x...o...x...o...x...o.o..."),
                only(3, Play::Tone(3), "...x.o.....x.o.....x.o.....x...."),
                only(3, Play::Tone(4), "....o.......o.......o..........."),
            ],
            fill: &[],
        },
    ],
    mix: &[("accordion", 2.5), ("drum", -1.5), ("fiddle", 6.5), ("tuba", -1.0)],
    lows: &["drum", "tuba"],
    room: Some(BandRoom {
        home: band::DANCE_HALL,
        buses: &["tuba", "accordion", "fiddle", "clarinet"],
    }),
    ..STRAIGHT
};

/// The bass layer through the tuba's voice under Composed (Voice Engine 2, stage 7).
const E2_BASS: band::Part = band::Part {
    voice: band::TUBA,
    players: band::SOLO,
    ring: 0.12,
    level: 1.22,
    how: band::How::Plain,
};

/// The chords layer through the accordion's voice under Composed (Voice Engine 2, stage 7).
const E2_CHORDS: band::Part = band::Part {
    voice: band::ACCORDION,
    players: band::SOLO,
    ring: 0.12,
    level: 0.762,
    how: band::How::Reeds(Register::Musette),
};

/// The fiddle layer through the violin's voice under Composed (Voice Engine 2, stage 7).
const E2_FIDDLE: band::Part = band::Part {
    voice: band::VIOLIN,
    players: band::SOLO,
    ring: 0.25,
    level: 0.461,
    how: band::How::Plain,
};

/// The clarinet layer through the clarinet's voice under Composed (Voice Engine 2, stage 7).
const E2_CLARINET: band::Part = band::Part {
    voice: band::CLARINET,
    players: band::SOLO,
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
            "drum",
            |_, m, _, v| match m {
                KICK => scaled(super::sea_shanty::frame_drum(true), v),
                SNARE => scaled(super::sea_shanty::frame_drum(false), 0.8 * v),
                HAT => scaled(super::big_top::tambourine(v, seed_of(v)), 0.4 * v),
                CRASH => scaled(synth::crash(1.0), 0.12 * v),
                _ => Vec::new(),
            },
            0.5,
            0.0,
            (0, 0),
        ),
        layer(
            "bass",
            LayerKind::Bass,
            "tuba",
            |ctx, m, d, v| {
                band::play(ctx, &E2_BASS, &[m], d.clamp(0.12, 0.35), v, || {
                    scaled(
                        super::villain_march::brass(&[m], d.clamp(0.12, 0.35), 0.01, 900.0, 0.6),
                        v,
                    )
                })
            },
            0.35,
            0.0,
            (33, 45),
        ),
        layer(
            "chords",
            LayerKind::Comp,
            "accordion",
            |ctx, m, d, v| {
                band::play(ctx, &E2_CHORDS, &[m], d.clamp(0.08, 0.2), v, || {
                    scaled(
                        super::balkan_fire::reed(
                            &[m],
                            d.clamp(0.08, 0.2),
                            0.005,
                            0.05,
                            2200.0,
                            super::balkan_fire::MUSETTE,
                        ),
                        v,
                    )
                })
            },
            0.14,
            -0.25,
            (55, 69),
        ),
        layer(
            "fiddle",
            LayerKind::Arp,
            "fiddle",
            |ctx, m, d, v| {
                band::play(ctx, &E2_FIDDLE, &[m], d.clamp(0.1, 0.3), v, || {
                    scaled(
                        super::baroque_storm::strng(m, d.clamp(0.1, 0.3), 3000.0, 0.006, 0.02),
                        v,
                    )
                })
            },
            0.16,
            0.3,
            (67, 81),
        ),
        layer(
            "clarinet",
            LayerKind::Pad,
            "clarinet",
            |ctx, m, d, v| {
                band::play(ctx, &E2_CLARINET, &[m], d.min(1.5), v, || {
                    scaled(super::dark_tango::reed(m, d.min(1.5), 0.04, 0.3), v)
                })
            },
            0.07,
            0.1,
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
    fresh::bed("klezmer", layers, ROOM, PLAIN, Vec::new(), 0)
}

/// The Composed bed for the fight's story `cues` and the music `seed`.
///
/// # Errors
/// As [`classic`].
pub fn composed(cues: Vec<Cue>, seed: u64) -> Result<Box<dyn Bed>, ContentError> {
    fresh::grooved("klezmer", layers, ROOM, TABLE, cues, seed, &GROOVE)
}
