//! The ska punk's Composed arrangement (milestone 5, Task 5): the layer engine (`bf_sound::music::layers`) over the
//! theme's own instruments, its classic bed handing over every section the layers do not play.
//!
//! The punk kit, the guitar's choked upstroke skanking on every off-beat, the bubbling organ and the ring ropes
//! plucked as a bass. The fight skanks over driving eighth-note bass; a desperation move leaves the skank and a held
//! root; the final exchange is everything flat out.

use crate::themes::band;
use bf_sound::polish::BandRoom;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bf_sound::music::groove::{Groove, Part, Play, STRAIGHT, line, only, upto};
use bf_sound::music::layers::{
    ArrangementTable, CLAP, CRASH, Cue, HAT, Instrument, KICK, Layer, LayerKind, LayeredBed, SHAKER, SNARE,
};
use bf_sound::music::{MusicCtx, Samples};
use bf_sound::synth;
use bf_sound::traits::Bed;

use super::{kick, organ, ride, rope_pluck, skank, snare, tom};
use crate::ContentError;
use crate::themes::ThemeOptions;

/// The home key and scale.
pub const HOME: (&str, &str) = ("E", "minor");
/// The chord loops: the classic one first, then a punk i - bVI - bIII - bVII and a two-chord i - bVII vamp.
pub const LOOPS: [&[&str]; 3] = [&super::LOOP, &["Em", "C", "G", "D"], &["Em", "D", "Em", "D"]];
/// The tempo range it suits, in BPM.
pub const TEMPOS: (f64, f64) = (136.0, 176.0);

/// Which layers play where.
pub const TABLE: ArrangementTable = ArrangementTable {
    fight: &[("kit", 2), ("bass", 3), ("skank", 2), ("organ", 1)],
    fill: &["kit"],
    breakdown: &[("bass", 1), ("skank", 2)],
    final_exchange: &[("kit", 3), ("bass", 3), ("skank", 3), ("organ", 2)],
    ability: &["skank", "kit"],
    victory: &[("kit", 1), ("bass", 2), ("skank", 2), ("organ", 1)],
    build: &[("kit", 3), ("bass", 3), ("skank", 2), ("organ", 2)],
};

/// The ska punk's own band (sound upgrade, stage 2): a one-drop when it is light, the ska beat with the hats on the
/// off-beats in the fight and the punk double time (the kick on the beat, the snare on the off-beats, the ride on the
/// eighths) flat out; the ropes walking eighths on root, fifth and octave (a held root when alone), the skank on
/// every off-beat (doubled in sixteenths at the top) and the organ's bubble.
pub static GROOVE: Groove = Groove {
    push_ms: 4.0,
    vel_spread: 0.09,
    parts: &[
        Part {
            layer: "kit",
            lines: &[
                upto(1, Play::Drum(KICK), "........X......."),
                upto(1, Play::Drum(SNARE), "........X......."),
                upto(2, Play::Drum(HAT), "o.x.o.x.o.x.o.x."),
                only(2, Play::Drum(KICK), "X.....x.X......."),
                only(2, Play::Drum(SNARE), "....X.......X..."),
                only(3, Play::Drum(KICK), "X...X...X...X..."),
                only(3, Play::Drum(SNARE), "..X...X...X...X."),
                only(3, Play::Drum(SHAKER), "x.x.x.x.x.x.x.x."),
                only(3, Play::Drum(HAT), "..x...x...x...x."),
            ],
            fill: &[
                line(1, Play::Drum(SNARE), "xxxx...."),
                line(1, Play::Drum(CLAP), "....xxxX"),
                line(1, Play::Drum(KICK), "X......."),
            ],
        },
        Part {
            layer: "bass",
            lines: &[
                upto(1, Play::Root, "X_______X_______"),
                only(2, Play::Root, "X..x..x.X..x..x."),
                line(3, Play::Root, "X.x.x...X.x.x..."),
                line(3, Play::Fifth, "......x........."),
                line(3, Play::Octave, "..............x."),
            ],
            fill: &[],
        },
        Part {
            layer: "skank",
            lines: &[
                upto(1, Play::Chord, "....x.......x..."),
                line(2, Play::Chord, "..X...X...X...X."),
                only(3, Play::Chord, "...g...g...g...g"),
            ],
            fill: &[],
        },
        Part {
            layer: "organ",
            lines: &[
                upto(1, Play::Chord, "..x...x...x...x."),
                line(2, Play::Chord, "..xg..xg..xg..xg"),
                only(3, Play::Root, "x.......x......."),
            ],
            fill: &[],
        },
    ],
    mix: &[("skank", 2.5), ("bubble", 2.0), ("kit", -1.0)],
    lows: &["ropes"],
    room: Some(BandRoom {
        home: band::GARAGE,
        buses: &["ropes", "skank", "bubble"],
    }),
    ..STRAIGHT
};

/// The skank through the electric's voice, choked, under Composed (Voice Engine 2, stage 7).
const E2_SKANK: band::Part = band::Part {
    voice: band::ELECTRIC,
    players: band::SOLO,
    ring: 0.03,
    level: 1.64,
    how: band::How::Choked,
};

/// The layers.
pub fn layers() -> Vec<Layer> {
    let (k, s, h, crash, rd, t) = (
        kick(),
        snare(),
        synth::hat(0.03, false),
        synth::crash(1.4),
        ride(1),
        tom(45),
    );
    let kit = sound(move |_, m, _| {
        Ok(match m {
            KICK => scaled(&k, 0.42),
            SNARE => scaled(&s, 0.36),
            HAT => scaled(&h, 0.13),
            CRASH => scaled(&crash, 0.07),
            CLAP => scaled(&t, 0.22),
            SHAKER => scaled(&rd, 0.08),
            _ => Vec::new(),
        })
    });
    let bass = sound(|_, m, dur| Ok(rope_pluck(m, dur.clamp(0.2, 0.6), 1.0, 7)));
    let up = band::instrument(|ctx, m, _, v| {
        band::play(ctx, &E2_SKANK, &[m], 0.07, v, || {
            band::times(skank(&[m], 1.0, m.unsigned_abs().into()), v)
        })
    });
    let org = sound(|_, m, dur| Ok(organ(&[m], dur, 1.0)));
    vec![
        layer("kit", LayerKind::Drums, kit, "kit", 1.0, 0.0, (0, 0)),
        layer("bass", LayerKind::Bass, bass, "ropes", 0.135, 0.0, (40, 51)),
        layer("skank", LayerKind::Comp, up, "skank", 0.37, -0.35, (59, 71)),
        layer("organ", LayerKind::Pad, org, "bubble", 0.06, 0.35, (52, 67)),
    ]
}

/// The Composed bed for the fight's `options`, its story `cues` and its music seed.
///
/// # Errors
/// The classic bed refuses the options.
pub fn composed(options: &ThemeOptions, cues: Vec<Cue>, seed: u64) -> Result<Box<dyn Bed>, ContentError> {
    let classic = (super::THEME.classic)(options)?;
    Ok(Box::new(
        LayeredBed::new(classic, layers(), TABLE, cues, seed)?.with_groove(&GROOVE)?,
    ))
}

/// One of the bed's sounds: `make(ctx, note, seconds)` at full velocity, made once per note and length and scaled
/// by each strike's velocity.
struct Sound<F> {
    make: F,
    made: Mutex<Made>,
}

/// The sounds made so far, by note and length in milliseconds.
type Made = BTreeMap<(i32, i64), Arc<[f64]>>;

impl<F: Fn(&MusicCtx, i32, f64) -> Samples + Send + Sync> Instrument for Sound<F> {
    fn strike(&self, ctx: &MusicCtx, midi: i32, dur: f64, vel: f64) -> Samples {
        let key = (midi, (dur * 1e3).round() as i64);
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        let x = match made.get(&key) {
            Some(x) => x.clone(),
            None => {
                let x: Arc<[f64]> = (self.make)(ctx, midi, dur)?.into();
                made.insert(key, x.clone());
                x
            }
        };
        Ok(x.iter().map(|v| v * vel).collect())
    }
}

fn sound(make: impl Fn(&MusicCtx, i32, f64) -> Samples + Send + Sync + 'static) -> Arc<dyn Instrument> {
    Arc::new(Sound {
        make,
        made: Mutex::new(BTreeMap::new()),
    })
}

/// A layer on bus `bus` (one of the classic bed's, whose level it keeps).
fn layer(
    name: &'static str,
    kind: LayerKind,
    inst: Arc<dyn Instrument>,
    bus: &'static str,
    gain: f64,
    pan: f64,
    range: (i32, i32),
) -> Layer {
    Layer {
        name,
        kind,
        inst,
        bus,
        bus_mix: (1.0, 0.2),
        gain,
        pan,
        range,
    }
}

fn scaled(x: &[f64], g: f64) -> Vec<f64> {
    x.iter().map(|v| v * g).collect()
}
