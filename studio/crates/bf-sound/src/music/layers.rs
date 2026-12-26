//! The layer engine of the Composed arrangement: the pieces every theme's layered bed is made of, so a theme's
//! arrangement is a data table and not new code.
//!
//! - An [`Instrument`] is one of the theme's own sounds (its kit, its bass, its organ, ...): it strikes a note.
//! - A [`Layer`] is a pattern generator ([`LayerKind`]: drum groove, bass, chord comp, pad, arp, percussion) on one
//!   instrument, with density levels 1 to 3 (0 is silent).
//! - An [`ArrangementTable`] says, for each part of the song and each story moment, which layers play and how
//!   densely: a fill at each lead change, a breakdown at a desperation move, every layer in for the final
//!   exchange, a band hit under each captioned ability, the victory section and the build into frame 0. The K.O.
//!   bar tape-stops: what would play after the K.O. is dropped and the last beat before it sinks in pitch.
//! - A [`LayeredBed`] implements [`Bed`] from a table and the theme's classic bed, to which it hands every section
//!   it does not change (the title, the count-in, FIGHT!, the K.O. hit, the stinger, the bars after the K.O., the
//!   clashes and the hooks such as `boom` and `hit`).
//!
//! The story moments come in as [`Cue`]s, one per moment on the sixteenth grid. They are made from the story
//! signal (`StorySignal::from(ctx)`, `music/signal.rs`) when the Composed mode is wired into the build.
//!
//! Everything is deterministic: the only variation is drawn from the music seed, the bar and the layer.

use std::sync::Arc;

use crate::mix::{Mix, Sig};
use crate::music::bar::{BarScore, SEAM_IN};
use crate::music::dive::{DiveScore, DiveTurn, Force, HUSH, Hush, TAPE_STOP, Walk, fits_tape_stop};
use crate::music::groove::Groove;
use crate::music::signal::{MomentKind, Phase, StorySignal};
use crate::music::{MusicCtx, MusicError, Samples};
use crate::synth;
use crate::traits::{Bed, BedHook, Played};

mod bar;

/// General MIDI drum numbers a drum or percussion [`Instrument`] is struck with.
pub const KICK: i32 = 36;
pub const SNARE: i32 = 38;
pub const CLAP: i32 = 39;
pub const HAT: i32 = 42;
pub const CRASH: i32 = 49;
pub const SHAKER: i32 = 70;

/// The highest density level.
pub const MAX_DENSITY: u8 = 3;
/// How long before the K.O. the band's last kick on a heavy hit may fall, seconds.
pub const KICK_CLEAR: f64 = 0.05;

/// One of the theme's own sounds.
pub trait Instrument: Send + Sync {
    /// One note: MIDI note `midi` (a drum number for a kit) held `dur` seconds at velocity `vel` (0 to 1).
    fn strike(&self, ctx: &MusicCtx, midi: i32, dur: f64, vel: f64) -> Samples;
}

/// What a layer plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    /// Kick, snare and hats.
    Drums,
    /// The chord's root, and at the top density its other tones.
    Bass,
    /// Chord stabs.
    Comp,
    /// The chord held through the bar.
    Pad,
    /// The chord's tones one after another.
    Arp,
    /// Shaker and clap.
    Perc,
}

impl LayerKind {
    fn tonal(self) -> bool {
        !matches!(self, LayerKind::Drums | LayerKind::Perc)
    }
}

/// A layer of the arrangement.
#[derive(Clone)]
pub struct Layer {
    /// Its name in the [`ArrangementTable`].
    pub name: &'static str,
    pub kind: LayerKind,
    pub inst: Arc<dyn Instrument>,
    /// The bus it plays on, and that bus's `(gain, reverb send)` in the master.
    pub bus: &'static str,
    pub bus_mix: (f64, f64),
    /// The gain and pan each note is placed with.
    pub gain: f64,
    pub pan: f64,
    /// The lowest and highest MIDI note a tonal layer plays.
    pub range: (i32, i32),
}

/// Layer names and their density levels.
pub type Levels = &'static [(&'static str, u8)];

/// Which layers play where. Every name must be one of the bed's layers.
#[derive(Clone, Copy, Debug)]
pub struct ArrangementTable {
    /// From FIGHT! to the K.O.
    pub fight: Levels,
    /// The layers that play their fill in a bar with a lead change (one that is silent there comes in at 2).
    pub fill: &'static [&'static str],
    /// The only layers in a bar with a desperation move.
    pub breakdown: Levels,
    /// The layers of the final exchange (all of them, as a rule).
    pub final_exchange: Levels,
    /// The layers that play a band hit under each captioned ability.
    pub ability: &'static [&'static str],
    /// Under the winner's solo.
    pub victory: Levels,
    /// The last bar, the build into frame 0.
    pub build: Levels,
}

/// A story moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CueKind {
    LeadChange,
    Ability,
    Desperation,
    FinalExchange,
}

/// A story moment in bar `bar` on sixteenth `s16` (0 to 15) of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cue {
    pub bar: usize,
    pub s16: u32,
    pub kind: CueKind,
}

/// The part of the song a bar is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Fight,
    Victory,
    Build,
}

/// What one bar plays: each sounding layer (by its index in the bed) and its density, whether the fill plays, and
/// the sixteenths of the band hits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarPlan {
    pub layers: Vec<(usize, u8)>,
    pub fill: Vec<usize>,
    pub hits: Vec<(usize, u32)>,
}

/// One note of a pattern: its sixteenth, note, length in sixteenths and velocity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub s16: f64,
    pub midi: i32,
    pub len: f64,
    pub vel: f64,
}

/// A number in `[0, 1)` from the seed, the bar, the layer and a salt (splitmix64).
fn draw(seed: u64, bar: usize, layer: usize, salt: u64) -> f64 {
    let mut z = seed
        ^ (bar as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (layer as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ salt.wrapping_mul(0x94D0_49BB_1331_11EB);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

fn hit(s16: u32, midi: i32, len: f64, vel: f64) -> Hit {
    Hit {
        s16: s16 as f64,
        midi,
        len,
        vel,
    }
}

/// The pattern of a layer of kind `kind` at density `d` (1 to 3) over the chord tones `tones` (lowest first; empty
/// for drums), with the fill in its last beat when `fill`. `r(salt)` draws the bar's variation.
pub fn pattern(kind: LayerKind, d: u8, tones: &[i32], fill: bool, r: &dyn Fn(u64) -> f64) -> Vec<Hit> {
    let d = d.min(MAX_DENSITY);
    let mut out = Vec::new();
    if d == 0 {
        return out;
    }
    let root = tones.first().copied().unwrap_or(0);
    let chord: Vec<i32> = tones.iter().copied().take(4).collect();
    match kind {
        LayerKind::Drums => {
            out.extend([hit(0, KICK, 2.0, 0.9), hit(8, KICK, 2.0, 0.85)]);
            out.extend([hit(4, SNARE, 2.0, 0.8), hit(12, SNARE, 2.0, 0.8)]);
            if d >= 2 {
                out.extend(
                    (0..16)
                        .step_by(2)
                        .map(|s| hit(s, HAT, 1.0, if s % 4 == 0 { 0.55 } else { 0.45 })),
                );
            }
            if d >= 3 {
                out.extend((1..16).step_by(2).map(|s| hit(s, HAT, 1.0, 0.3)));
                out.push(hit(if r(1) < 0.5 { 10 } else { 6 }, KICK, 2.0, 0.7));
            }
            if fill {
                out.retain(|h| h.s16 < 12.0);
                out.push(hit(12, KICK, 2.0, 0.85));
                out.extend((12..16).map(|s| hit(s, SNARE, 1.0, 0.5 + 0.12 * (s - 12) as f64)));
            }
        }
        LayerKind::Perc => {
            if d >= 2 {
                out.extend((0..16).map(|s| hit(s, SHAKER, 1.0, if s % 2 == 1 { 0.4 } else { 0.25 })));
            } else {
                out.extend([2, 6, 10, 14].map(|s| hit(s, SHAKER, 1.0, 0.4)));
            }
            if d >= 3 {
                out.extend([hit(4, CLAP, 1.0, 0.7), hit(12, CLAP, 1.0, 0.7)]);
            }
            if fill {
                out.retain(|h| h.s16 < 12.0);
                out.extend((12..16).map(|s| hit(s, CLAP, 1.0, 0.45 + 0.1 * (s - 12) as f64)));
            }
        }
        _ if tones.is_empty() => {}
        LayerKind::Bass => match d {
            1 => out.push(hit(0, root, 15.0, 0.8)),
            2 => {
                let second = if r(2) < 0.5 {
                    root
                } else {
                    *chord.last().unwrap_or(&root)
                };
                out.extend([hit(0, root, 6.0, 0.8), hit(8, second, 6.0, 0.75)]);
            }
            _ => {
                for s in (0..16).step_by(2) {
                    let m = if (s == 6 || s == 14) && chord.len() > 1 {
                        chord[1 + (r(s as u64) * (chord.len() - 1) as f64) as usize]
                    } else {
                        root
                    };
                    out.push(hit(s, m, 1.8, if s % 4 == 0 { 0.85 } else { 0.7 }));
                }
            }
        },
        LayerKind::Comp => {
            let mut at: Vec<u32> = if d == 1 { vec![4, 12] } else { vec![2, 6, 10, 14] };
            if d >= 3 {
                at.push(if r(3) < 0.5 { 7 } else { 15 });
            }
            let len = if d == 1 { 2.0 } else { 1.5 };
            for s in at {
                out.extend(chord.iter().map(|&m| hit(s, m, len, 0.6)));
            }
        }
        LayerKind::Pad => {
            let vel = [0.3, 0.45, 0.6][d as usize - 1];
            out.extend(chord.iter().map(|&m| hit(0, m, 16.0, vel)));
        }
        LayerKind::Arp => {
            let step = [4, 2, 1][d as usize - 1];
            let down = r(4) < 0.5;
            for (i, s) in (0..16).step_by(step).enumerate() {
                let j = i % chord.len();
                let m = if down { chord[chord.len() - 1 - j] } else { chord[j] };
                out.push(hit(s, m, step as f64, if s % 4 == 0 { 0.6 } else { 0.45 }));
            }
        }
    }
    out
}

/// A band hit on sixteenth `s16`: crash and kick on a kit, a clap on percussion, the whole chord on the others.
pub fn band_hit(kind: LayerKind, tones: &[i32], s16: u32) -> Vec<Hit> {
    match kind {
        LayerKind::Drums => vec![hit(s16, CRASH, 8.0, 1.0), hit(s16, KICK, 2.0, 1.0)],
        LayerKind::Perc => vec![hit(s16, CLAP, 1.0, 1.0)],
        _ => tones.iter().take(4).map(|&m| hit(s16, m, 3.0, 0.9)).collect(),
    }
}

/// The lowest notes of the band, under the hardest hits of a Stage Dive ([`Blow::Whole`]): a kick on a kit, a bass's
/// root and every other tonal layer's lowest chord tone held for a beat; nothing on percussion.
fn low_sting(kind: LayerKind, tones: &[i32]) -> Vec<Hit> {
    let low = match kind {
        LayerKind::Drums => return vec![hit(0, KICK, 2.0, 1.0)],
        LayerKind::Perc => return Vec::new(),
        LayerKind::Bass => tones.first(),
        _ => tones.iter().min(),
    };
    low.map(|&m| vec![hit(0, m, 4.0, 0.95)]).unwrap_or_default()
}

/// A note of a Stage Dive's groove written at `at` (its place on the groove's swung grid) and sounding at `t` (where
/// the groove's push moves it, a few ms either way), held `dur` seconds, against where the band stands still (`rests`,
/// `[from, to)` each): none where it is written in a rest, else held from `t` at most up to the next rest (none where
/// that leaves it under a sample). The rest is judged where the note is written, so a push takes no note into a rest or
/// out of one: none written on its first instant sounds a hair early, and every note written where it ends sounds.
fn rested(at: f64, t: f64, dur: f64, rests: &[(f64, f64)]) -> Option<f64> {
    let mut dur = dur;
    for &(from, to) in rests {
        if from - 1e-6 <= at && at < to - 1e-6 {
            return None;
        }
        if at < from {
            dur = dur.min(from - t);
        }
    }
    (dur * crate::SRF >= 1.0).then_some(dur)
}

/// The story signal's moments as the cues a layered bed listens to: each lead change, captioned ability and
/// desperation move where it lands, and a final-exchange cue on the first sixteenth of every bar of the final
/// exchange (and where it starts), so every layer is in for all of it.
pub fn cues(signal: &StorySignal) -> Vec<Cue> {
    let mut out: Vec<Cue> = signal
        .moments
        .iter()
        .filter_map(|m| {
            let kind = match m.kind {
                MomentKind::LeadChange { .. } => CueKind::LeadChange,
                MomentKind::Ability { .. } => CueKind::Ability,
                MomentKind::Desperation { .. } => CueKind::Desperation,
                MomentKind::FinalExchange => CueKind::FinalExchange,
                _ => return None,
            };
            Some(Cue {
                bar: m.bar,
                s16: (m.step % 16) as u32,
                kind,
            })
        })
        .collect();
    for b in signal.bars.iter().filter(|b| b.phase == Phase::FinalExchange) {
        if !out.iter().any(|c| c.bar == b.bar && c.kind == CueKind::FinalExchange) {
            out.push(Cue {
                bar: b.bar,
                s16: 0,
                kind: CueKind::FinalExchange,
            });
        }
    }
    out
}

/// `tones` (lowest first) with the chord's lowest root first and the others after it in order, so a bass starts
/// on the root (an inverted range would otherwise start it on the third or fifth). Unchanged when the range holds
/// no root or the chord does not parse.
pub fn root_first(mut tones: Vec<i32>, chord: &str) -> Vec<i32> {
    let Ok(root) = bf_core::harmony::parse_chord(chord).map(|c| c.pcs()[0]) else {
        return tones;
    };
    if let Some(i) = tones.iter().position(|m| m.rem_euclid(12) == root.rem_euclid(12)) {
        let r = tones.remove(i);
        tones.insert(0, r);
    }
    tones
}

/// The Composed arrangement of a theme: its layers and table over its classic bed.
pub struct LayeredBed {
    classic: Box<dyn Bed>,
    layers: Vec<Layer>,
    table: ArrangementTable,
    cues: Vec<Cue>,
    seed: u64,
    buses: Vec<(&'static str, (f64, f64))>,
    /// The theme's own patterns and balance (Composed only; sound upgrade, stage 2).
    groove: Option<&'static Groove>,
}

impl LayeredBed {
    /// A layered bed over `classic`.
    ///
    /// # Errors
    /// The table names a layer that is not in `layers`, or a density over [`MAX_DENSITY`].
    pub fn new(
        classic: Box<dyn Bed>,
        layers: Vec<Layer>,
        table: ArrangementTable,
        cues: Vec<Cue>,
        seed: u64,
    ) -> Result<LayeredBed, MusicError> {
        let known = |n: &str| layers.iter().any(|l| l.name == n);
        let levels = [
            table.fight,
            table.breakdown,
            table.final_exchange,
            table.victory,
            table.build,
        ];
        for &(n, d) in levels.iter().flat_map(|l| l.iter()) {
            if !known(n) {
                return Err(MusicError::new(
                    "layers",
                    format!("the table names a layer `{n}` the bed lacks"),
                ));
            }
            if d > MAX_DENSITY {
                return Err(MusicError::new(
                    "layers",
                    format!("`{n}` at density {d}, over {MAX_DENSITY}"),
                ));
            }
        }
        if let Some(n) = table.fill.iter().chain(table.ability).find(|n| !known(n)) {
            return Err(MusicError::new(
                "layers",
                format!("the table names a layer `{n}` the bed lacks"),
            ));
        }
        let mut buses = classic.buses().to_vec();
        for l in &layers {
            if !buses.iter().any(|(b, _)| *b == l.bus) {
                buses.push((l.bus, l.bus_mix));
            }
        }
        Ok(LayeredBed {
            classic,
            layers,
            table,
            cues,
            seed,
            buses,
            groove: None,
        })
    }

    /// The bed with the theme's own patterns, swing and balance (C4 and M6 of the sound upgrade). Only a
    /// Composed arrangement is given one.
    ///
    /// # Errors
    /// The groove is badly written for these layers ([`Groove::check`]), or it names a bus the bed lacks.
    pub fn with_groove(mut self, groove: &'static Groove) -> Result<LayeredBed, MusicError> {
        let layers: Vec<(&str, LayerKind)> = self.layers.iter().map(|l| (l.name, l.kind)).collect();
        groove.check(&layers).map_err(|e| MusicError::new("groove", e))?;
        let levels = groove.mix.iter().map(|(b, _)| ("a level", *b));
        let lows = groove.lows.iter().map(|b| ("overtones", *b));
        let room = groove.room.iter().flat_map(|r| r.buses.iter().map(|b| ("a room", *b)));
        let rigs = groove.rigs.iter().map(|(b, _)| ("a rig", *b));
        let mut named = levels.chain(lows).chain(room).chain(rigs);
        if let Some((what, b)) = named.find(|(_, b)| !self.buses.iter().any(|(n, _)| n == b)) {
            return Err(MusicError::new(
                "groove",
                format!("{what} for the bus `{b}`, which the bed lacks"),
            ));
        }
        drop(named);
        self.groove = Some(groove);
        Ok(self)
    }

    /// The layers' names and kinds.
    pub fn layer_kinds(&self) -> Vec<(&'static str, LayerKind)> {
        self.layers.iter().map(|l| (l.name, l.kind)).collect()
    }

    fn index(&self, name: &str) -> usize {
        self.layers.iter().position(|l| l.name == name).expect("checked in new")
    }

    /// What bar `bar` of section `section` plays.
    pub fn plan(&self, section: Section, bar: usize) -> BarPlan {
        let cues: Vec<&Cue> = self.cues.iter().filter(|c| c.bar == bar).collect();
        let has = |k: CueKind| cues.iter().any(|c| c.kind == k);
        let t = &self.table;
        let levels = match section {
            Section::Fight if has(CueKind::FinalExchange) => t.final_exchange,
            Section::Fight if has(CueKind::Desperation) => t.breakdown,
            Section::Fight => t.fight,
            Section::Victory => t.victory,
            Section::Build => t.build,
        };
        let mut layers: Vec<(usize, u8)> = levels
            .iter()
            .filter(|(_, d)| *d > 0)
            .map(|&(n, d)| (self.index(n), d))
            .collect();
        let mut fill = Vec::new();
        let mut hits = Vec::new();
        if section == Section::Fight {
            if has(CueKind::LeadChange) {
                for n in t.fill {
                    let i = self.index(n);
                    if !layers.iter().any(|(j, _)| *j == i) {
                        layers.push((i, 2));
                    }
                    fill.push(i);
                }
            }
            for c in cues.iter().filter(|c| c.kind == CueKind::Ability) {
                hits.extend(t.ability.iter().map(|n| (self.index(n), c.s16.min(15))));
            }
        }
        BarPlan { layers, fill, hits }
    }

    /// Plays bar `bar` of `section` into `mix`; nothing at or after `stop` (the K.O.), and the last beat before
    /// it sinks in pitch.
    fn play_bar(&self, ctx: &MusicCtx, mix: &mut Mix, section: Section, bar: usize, stop: Option<f64>) -> Played {
        let grid = &ctx.show.grid;
        let t0 = grid.bar_t(bar as f64);
        let plan = self.plan(section, bar);
        let chord = ctx.harmony.chord_at(t0 + 1e-6).to_string();
        // C6 (sound upgrade): a true low instrument in the bass role is the bass from FIGHT! to the K.O., and the
        // band's own bass layers stay silent there.
        // Composer 2: where the song plan says bar by bar (a written fighter with a bass line takes turns with the
        // tune), the band's bass plays in the bars the fighter does not.
        let by_bar = ctx
            .written
            .as_ref()
            .map(|w| w.band_bass.as_slice())
            .filter(|b| !b.is_empty());
        let hand_bass = section == Section::Fight
            && match by_bar {
                Some(plays) => !plays.get(bar).copied().unwrap_or(true),
                None => ctx.polish.as_ref().is_some_and(|p| p.hand_bass),
            };
        // Composer 2: the band's layer on a bus a written fighter comps on rests through the fight
        let rests = |bus: &str| {
            section == Section::Fight
                && ctx
                    .written
                    .as_ref()
                    .is_some_and(|w| w.band_rests.iter().any(|b| b == bus))
        };
        for (i, layer) in self.layers.iter().enumerate() {
            if hand_bass && layer.kind == LayerKind::Bass {
                continue;
            }
            if rests(layer.bus) {
                continue;
            }
            let tones = self.tones(ctx, layer, &chord)?;
            let mut notes = Vec::new();
            if let Some(&(_, d)) = plan.layers.iter().find(|(j, _)| *j == i) {
                notes = self.groove_hits(i, d, &tones, plan.fill.contains(&i), bar);
            }
            // the band hits land exactly on their sixteenth, the pattern's notes with the groove's feel
            let played = notes.len();
            for &(_, s) in plan.hits.iter().filter(|(j, _)| *j == i) {
                notes.extend(band_hit(layer.kind, &tones, s));
            }
            for (n, h) in notes.into_iter().enumerate() {
                let (t, vel) = if n < played {
                    self.felt(ctx, t0, bar, i, n, &h)
                } else {
                    (t0 + h.s16 * grid.s16, h.vel)
                };
                self.play_note(ctx, mix, i, (t, h.midi, h.len * grid.s16, vel), stop)?;
            }
        }
        if section == Section::Fight {
            self.kicks(ctx, mix, t0, &chord, stop)?;
        }
        Ok(())
    }

    /// The chord tones `layer` plays `chord` with in its range (moved by the groove's lift), lowest first and a bass's
    /// root first; none for a kit or percussion.
    fn tones(&self, ctx: &MusicCtx, layer: &Layer, chord: &str) -> Result<Vec<i32>, MusicError> {
        if !layer.kind.tonal() {
            return Ok(Vec::new());
        }
        let lift = self.groove.map_or(0, |g| g.lift_of(layer.name));
        let (lo, hi) = (layer.range.0 + lift, layer.range.1 + lift);
        let tones = ctx
            .harmony
            .chord_tones(lo, hi, chord)
            .map_err(|e| MusicError::new("layers", e.to_string()))?;
        Ok(if layer.kind == LayerKind::Bass {
            root_first(tones, chord)
        } else {
            tones
        })
    }

    /// Layer `i`'s pattern in bar `bar` at density `d` over `tones`, with its fill when `fill`: the theme's groove's
    /// part where the bed has one, else the shared [`pattern`].
    fn groove_hits(&self, i: usize, d: u8, tones: &[i32], fill: bool, bar: usize) -> Vec<Hit> {
        let layer = &self.layers[i];
        let r = |salt: u64| draw(self.seed, bar, i, salt);
        match self.groove.and_then(|g| g.part(layer.name)) {
            Some(part) => part.hits(layer.kind, d, tones, fill, bar, &r),
            None => pattern(layer.kind, d, tones, fill, &r),
        }
    }

    /// When the `n`th note `h` of layer `i`'s pattern in bar `bar` (from `t0`) sounds and how hard: on its sixteenth,
    /// or with the groove's swing, push and spread where the bed has one.
    fn felt(&self, ctx: &MusicCtx, t0: f64, bar: usize, i: usize, n: usize, h: &Hit) -> (f64, f64) {
        let s16 = ctx.show.grid.s16;
        let (mut t, mut vel) = (t0 + h.s16 * s16, h.vel);
        if let Some(g) = self.groove {
            let jitter = |salt: u64| 2.0 * draw(self.seed, bar, i, salt + 2 * n as u64) - 1.0;
            t = t0 + g.swung(h.s16) * s16 + jitter(10_000) * g.push_ms / 1000.0;
            vel = (vel * (1.0 + jitter(10_001) * g.vel_spread)).clamp(0.0, 1.0);
            t = t.max(0.0);
        }
        (t, vel)
    }

    /// Layer `i` strikes `(t, midi, dur, vel)` (seconds, note, seconds, velocity) into `mix`. With a K.O. at `stop`:
    /// nothing at or after it, and the last beat before it sinks in pitch (a tonal layer) and in level.
    fn play_note(
        &self,
        ctx: &MusicCtx,
        mix: &mut Mix,
        i: usize,
        note: (f64, i32, f64, f64),
        stop: Option<f64>,
    ) -> Played {
        let layer = &self.layers[i];
        let beat = ctx.show.grid.beat;
        let (t, mut midi, mut dur, mut vel) = note;
        if let Some(ko) = stop {
            // nothing at the K.O., and no note so close before it that it would be under a sample long
            // (a filter on an empty note panics; found on dark_disco's strings, sound upgrade)
            if t >= ko || (ko - t) * crate::SRF < 1.0 {
                return Ok(());
            }
            dur = dur.min(ko - t);
            let sink = (t - (ko - beat)) / beat;
            if sink > 0.0 {
                if layer.kind.tonal() {
                    midi -= (sink * 7.0).round() as i32;
                }
                vel *= 1.0 - 0.5 * sink;
            }
        }
        let gain = layer.gain * self.groove.map_or(1.0, |g| g.bus_gain(layer.bus));
        let x = layer.inst.strike(ctx, midi, dur, vel)?;
        mix.place(layer.bus, &Sig::Mono(x), t, gain, layer.pan);
        Ok(())
    }

    /// Composer 2 (H7): the band kicks every heavy hit of the bar from `t0` on the hit's exact time: its drummer
    /// with a kick and a choked crash, a band without a kit with its percussion's clap, else with the chord.
    /// Nothing at the K.O. (the band's own K.O. hit is its kick there), and nothing without a written score.
    fn kicks(&self, ctx: &MusicCtx, mix: &mut Mix, t0: f64, chord: &str, stop: Option<f64>) -> Played {
        let Some(written) = &ctx.written else {
            return Ok(());
        };
        let grid = &ctx.show.grid;
        let of = |kind: LayerKind| self.layers.iter().find(|l| l.kind == kind);
        let Some(layer) = of(LayerKind::Drums)
            .or_else(|| of(LayerKind::Perc))
            .or_else(|| of(LayerKind::Comp))
            .or_else(|| of(LayerKind::Pad))
        else {
            return Ok(());
        };
        let gain = layer.gain * self.groove.map_or(1.0, |g| g.bus_gain(layer.bus));
        for &t in written.kicks.iter().filter(|t| t0 <= **t && **t < t0 + grid.bar) {
            if stop.is_some_and(|ko| t >= ko - KICK_CLEAR) {
                continue;
            }
            let notes: Vec<(i32, f64, f64)> = match layer.kind {
                LayerKind::Drums => vec![(KICK, 2.0, 1.0), (CRASH, 2.0, 0.8)],
                LayerKind::Perc => vec![(CLAP, 1.0, 1.0)],
                _ => {
                    let lift = self.groove.map_or(0, |g| g.lift_of(layer.name));
                    ctx.harmony
                        .chord_tones(layer.range.0 + lift, layer.range.1 + lift, chord)
                        .map_err(|e| MusicError::new("layers", e.to_string()))?
                        .into_iter()
                        .take(4)
                        .map(|m| (m, 2.0, 0.9))
                        .collect()
                }
            };
            for (midi, len, vel) in notes {
                let mut dur = len * grid.s16;
                if let Some(ko) = stop {
                    dur = dur.min(ko - t);
                }
                let x = layer.inst.strike(ctx, midi, dur, vel)?;
                mix.place(layer.bus, &Sig::Mono(x), t, gain, layer.pan);
            }
        }
        Ok(())
    }
}

/// What a Stage Dive's band is made of: which layer keeps time and which one strikes, and a moment of several layers.
impl LayeredBed {
    /// The layer that keeps time while the band stops, and the note it keeps it with: the kit's hi-hat, else the
    /// percussion's shaker.
    fn hat_layer(&self) -> Option<(usize, i32)> {
        let of = |kind: LayerKind, hat: i32| self.layers.iter().position(|l| l.kind == kind).map(|i| (i, hat));
        of(LayerKind::Drums, HAT).or_else(|| of(LayerKind::Perc, SHAKER))
    }

    /// The layer that plays every hit, as [`LayeredBed::kicks`] picks it: the kit (a kick and a snare), else the
    /// percussion (a clap), else the comp or the pad (the chord).
    fn hit_layer(&self) -> Option<usize> {
        let of = |kind: LayerKind| self.layers.iter().position(|l| l.kind == kind);
        of(LayerKind::Drums)
            .or_else(|| of(LayerKind::Perc))
            .or_else(|| of(LayerKind::Comp))
            .or_else(|| of(LayerKind::Pad))
    }

    /// The layers `layers` play `notes` (from each one's kind and its chord tones at `t`) exactly at `t`.
    fn play_moment(
        &self,
        ctx: &MusicCtx,
        mix: &mut Mix,
        t: f64,
        layers: &[usize],
        notes: fn(LayerKind, &[i32]) -> Vec<Hit>,
        stop: Option<f64>,
    ) -> Played {
        let s16 = ctx.show.grid.s16;
        let chord = ctx.harmony.chord_at(t + 1e-6).to_string();
        for &i in layers {
            let layer = &self.layers[i];
            for h in notes(layer.kind, &self.tones(ctx, layer, &chord)?) {
                self.play_note(ctx, mix, i, (t, h.midi, h.len * s16, h.vel), stop)?;
            }
        }
        Ok(())
    }
}

/// How the band takes part in a hit of a Stage Dive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Blow {
    /// A hit beside the big beat (a second flame, a drum roll): a kick of its own, softer.
    Light,
    /// An ability on the big beat: a plain kick and snare.
    Plain,
    /// An LV2, or somebody goes out: the layers that play boxing's band hits crash in with them.
    Crash,
    /// An LV3, a LOW, and the last knock-out: the whole band, down to its lowest notes.
    Whole,
}

/// The fewest beats between two of the band's own strokes round one big beat, up to a beat after it and later: hits that
/// follow each other faster are the fighter's alone, and later the next fighter is walking, so the band only marks beats.
const BLOW_GAP: [f64; 2] = [0.5, 1.0];

/// When the band strikes with the hits of `turn` and how hard, in time order: with the big beat as its [`Force`] says,
/// lightly with the hits around it no closer than [`BLOW_GAP`], and harder where somebody goes out.
fn blows(score: &DiveScore, turn: &DiveTurn) -> Vec<(f64, Blow)> {
    let (beat, one) = (score.beat(), score.big_beat(turn));
    let same = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let out = |t: f64| score.falls.iter().any(|f| same(f.t, t));
    // what the big beat brings, if the music gets there
    let lands = turn.hits.iter().any(|&h| same(h, one));
    let big = match turn.force {
        Force::Hard => Some(Blow::Whole),
        Force::Strong => Some(Blow::Crash),
        _ if lands => Some(Blow::Plain),
        _ => None,
    };
    let mut at: Vec<(f64, Blow)> = big.map(|b| (one, b)).into_iter().collect();
    // somebody goes out: whatever is near it gives way
    for &h in &turn.hits {
        if out(h) && !same(h, one) {
            at.push((h, Blow::Crash));
        }
    }
    // the hits on the beats first, then those on the half beats, then the rest
    let mut light = turn.hits.clone();
    let odd = |h: f64| {
        let beats = (h - one) / beat;
        [1.0, 2.0]
            .iter()
            .filter(|&&k| !same((beats * k).round(), beats * k))
            .count()
    };
    light.sort_by_key(|&h| odd(h));
    for h in light {
        let gap = BLOW_GAP[usize::from(h > one + beat + 1e-6)] * beat - 1e-6;
        if at.iter().all(|a| (a.0 - h).abs() >= gap) {
            at.push((h, Blow::Light));
        }
    }
    for a in &mut at {
        if same(a.0, score.ko) {
            a.1 = Blow::Whole;
        } else if out(a.0) {
            a.1 = a.1.max(Blow::Crash);
        }
    }
    at.retain(|a| a.0 <= score.ko + 1e-6);
    at.sort_by(|a, b| a.0.total_cmp(&b.0));
    at
}

/// Stage Dive ([`crate::music::dive`]): the band's part under a match ([`Bed::play_dive`]).
impl LayeredBed {
    /// Bar `bar` of `section`'s groove, in the groove's feel: no note written in one of `still` (where the band stands
    /// still) and none ringing into one ([`rested`]), nor in one of `thin` but the drums' and the bass's, none from the last knock-out at `ko` on, and none sooner than
    /// [`SEAM_IN`], where the video loops.
    fn play_dive_bar(
        &self,
        ctx: &MusicCtx,
        mix: &mut Mix,
        bar: usize,
        section: Section,
        [still, thin]: [&[(f64, f64)]; 2],
        ko: f64,
    ) -> Played {
        let grid = &ctx.show.grid;
        let t0 = grid.bar_t(bar as f64);
        let chord = ctx.harmony.chord_at(t0 + 1e-6).to_string();
        let plan = self.plan(section, bar);
        for (i, layer) in self.layers.iter().enumerate() {
            let Some(&(_, d)) = plan.layers.iter().find(|(j, _)| *j == i) else {
                continue;
            };
            let tones = self.tones(ctx, layer, &chord)?;
            for (n, h) in self.groove_hits(i, d, &tones, false, bar).into_iter().enumerate() {
                let (t, vel) = self.felt(ctx, t0, bar, i, n, &h);
                // where the note is written, before the groove's push
                let at = t0 + self.swung(h.s16) * grid.s16;
                if at >= ko - 1e-6 {
                    continue;
                }
                let t = t.max(SEAM_IN);
                let Some(dur) = rested(at, t, h.len * grid.s16, still) else {
                    continue;
                };
                let chords = layer.kind.tonal() && layer.kind != LayerKind::Bass;
                let left = if chords { rested(at, t, dur, thin) } else { Some(dur) };
                if let Some(dur) = left {
                    self.play_note(ctx, mix, i, (t, h.midi, dur, vel), None)?;
                }
            }
        }
        Ok(())
    }

    /// What keeps time while the band stops for the special of `turn`: the hi-hat of the fight's own groove (plain eighths
    /// where it has none). A band with neither a kit nor percussion is silent.
    fn play_count(&self, ctx: &MusicCtx, mix: &mut Mix, score: &DiveScore, turn: &DiveTurn) -> Played {
        let Some((i, hat)) = self.hat_layer() else {
            return Ok(());
        };
        let grid = &ctx.show.grid;
        let Some(bar) = turn.bar.checked_sub(1) else {
            return Ok(());
        };
        let t0 = grid.bar_t(bar as f64);
        let plan = self.plan(Section::Fight, bar);
        let d = plan.layers.iter().find(|(j, _)| *j == i).map_or(1, |&(_, d)| d);
        let mut hats = self.groove_hits(i, d, &[], false, bar);
        hats.retain(|h| h.midi == hat);
        if hats.is_empty() {
            let vel = |s: u32| if s.is_multiple_of(4) { 0.55 } else { 0.45 };
            hats = (0..16).step_by(2).map(|s| hit(s, hat, 1.0, vel(s))).collect();
        }
        for (n, h) in hats.into_iter().enumerate() {
            let at = t0 + self.swung(h.s16) * grid.s16;
            if score.start(turn) - 1e-6 <= at && at < score.big_beat(turn).min(score.ko) - 1e-6 {
                let (t, vel) = self.felt(ctx, t0, bar, i, n, &h);
                self.play_note(ctx, mix, i, (t, h.midi, h.len * grid.s16, vel), None)?;
            }
        }
        Ok(())
    }

    /// The one small sound in the silence before the hit of `turn`: what keeps time in this band, once, on the half beat.
    fn play_tink(&self, ctx: &MusicCtx, mix: &mut Mix, score: &DiveScore, turn: &DiveTurn) -> Played {
        let Some((i, hat)) = self.hat_layer() else {
            return Ok(());
        };
        let t = score.big_beat(turn) - score.beat() * HUSH / 2.0;
        if t < score.ko - 1e-6 {
            self.play_note(ctx, mix, i, (t, hat, ctx.show.grid.s16, 0.5), None)?;
        }
        Ok(())
    }

    /// The band strikes at `t` as hard as `blow` says ([`Blow`]), exactly on time: a kick and a snare (a clap, or the
    /// chord, in a band without a kit), and for the harder ones its layers' band hits and its lowest notes.
    fn play_blow(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64, blow: Blow) -> Played {
        let s16 = ctx.show.grid.s16;
        if let Some(i) = self.hit_layer() {
            let layer = &self.layers[i];
            let light = blow == Blow::Light;
            let notes: Vec<(i32, f64, f64)> = match layer.kind {
                LayerKind::Drums if light => vec![(KICK, 2.0, 0.75)],
                LayerKind::Drums => vec![(KICK, 2.0, 1.0), (SNARE, 2.0, 0.9)],
                LayerKind::Perc => vec![(CLAP, 1.0, if light { 0.6 } else { 1.0 })],
                _ => {
                    let chord = ctx.harmony.chord_at(t + 1e-6).to_string();
                    let vel = if light { 0.6 } else { 0.9 };
                    let tones = self.tones(ctx, layer, &chord)?;
                    tones.into_iter().take(4).map(|m| (m, 2.0, vel)).collect()
                }
            };
            for (midi, len, vel) in notes {
                self.play_note(ctx, mix, i, (t, midi, len * s16, vel), None)?;
            }
        }
        if blow < Blow::Crash {
            return Ok(());
        }
        let mut layers: Vec<usize> = self.table.ability.iter().map(|n| self.index(n)).collect();
        if blow == Blow::Whole {
            let bar = ((t + 1e-6) / ctx.show.grid.bar).floor().max(0.0) as usize;
            let groove: Vec<usize> = self.plan(Section::Fight, bar).layers.iter().map(|&(i, _)| i).collect();
            self.play_moment(ctx, mix, t, &groove, low_sting, None)?;
            layers.extend(groove);
            layers.sort_unstable();
            layers.dedup();
        }
        self.play_moment(ctx, mix, t, &layers, |kind, tones| band_hit(kind, tones, 0), None)
    }
}

impl Bed for LayeredBed {
    fn hooks(&self) -> &'static [BedHook] {
        self.classic.hooks()
    }
    fn buses(&self) -> &[(&'static str, (f64, f64))] {
        &self.buses
    }
    fn reverb(&self) -> (f64, f64, f64) {
        self.classic.reverb()
    }
    fn comp(&self) -> (f64, f64) {
        self.classic.comp()
    }
    fn roar_gain(&self) -> f64 {
        self.classic.roar_gain()
    }
    fn doors_gain(&self) -> f64 {
        self.classic.doors_gain()
    }
    fn landing(&self) -> (f64, f64) {
        self.classic.landing()
    }
    fn pop(&self) -> (f64, f64, f64) {
        self.classic.pop()
    }
    fn boom(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64, g: f64) -> Played {
        self.classic.boom(ctx, mix, t, g)
    }
    fn hit(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64, chord: &str, g: f64, ring: f64) -> Played {
        self.classic.hit(ctx, mix, t, chord, g, ring)
    }
    fn press_roll(&self, ctx: &MusicCtx, mix: &mut Mix, t0: f64, t1: f64, g0: f64, g1: f64) -> Played {
        self.classic.press_roll(ctx, mix, t0, t1, g0, g1)
    }
    fn erupt(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        self.classic.erupt(ctx, mix, t)
    }
    fn trailer_hit(
        &self,
        ctx: &MusicCtx,
        mix: &mut Mix,
        t: f64,
        taiko_g: f64,
        seed: i64,
        braam: Option<f64>,
        braam_g: f64,
    ) -> Played {
        self.classic.trailer_hit(ctx, mix, t, taiko_g, seed, braam, braam_g)
    }
    fn has_pit(&self) -> bool {
        self.classic.has_pit()
    }
    fn band_lows(&self) -> &'static [&'static str] {
        self.groove.map_or(&[], |g| g.lows)
    }
    fn rhythm(&self) -> Vec<&'static str> {
        // (a bus the kit shares with others is the kit's)
        let plays = |bus: &str| {
            let on = || self.layers.iter().filter(|l| l.bus == bus).map(|l| l.kind);
            on().any(|k| !k.tonal()) || (on().next().is_some() && on().all(|k| k == LayerKind::Bass))
        };
        self.buses.iter().map(|(b, _)| *b).filter(|b| plays(b)).collect()
    }
    fn band_room(&self) -> Option<crate::polish::BandRoom> {
        self.groove.and_then(|g| g.room)
    }
    fn band_rigs(&self) -> &'static [(&'static str, crate::voice::engine2::space::Space)] {
        self.groove.map_or(&[], |g| g.rigs)
    }
    fn has_groove(&self) -> bool {
        self.groove.is_some()
    }
    fn swung(&self, s16: f64) -> f64 {
        self.groove.map_or(s16, |g| g.swung(s16))
    }
    fn timp(&self, m: i32) -> Samples {
        self.classic.timp(m)
    }
    fn marimba(&self, m: i32) -> Samples {
        self.classic.marimba(m)
    }
    fn clash(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        self.classic.clash(ctx, mix, t)
    }
    fn title(&self, ctx: &MusicCtx, mix: &mut Mix, times: [f64; 3]) -> Played {
        self.classic.title(ctx, mix, times)
    }
    fn vs(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        self.classic.vs(ctx, mix, t)
    }
    fn title_rest(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        self.classic.title_rest(ctx, mix)
    }
    fn count_in(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        self.classic.count_in(ctx, mix)
    }
    fn fight_start(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        self.classic.fight_start(ctx, mix)
    }
    /// The layers from FIGHT! up to the K.O. in bar `bar_ko`, which tape-stops at the K.O.
    fn fight(&self, ctx: &MusicCtx, mix: &mut Mix, bar_ko: usize) -> Played {
        for b in ctx.show.grid.fight_bar..=bar_ko {
            let stop = (b == bar_ko).then_some(ctx.show.t_ko);
            self.play_bar(ctx, mix, Section::Fight, b, stop)?;
        }
        Ok(())
    }
    fn ko(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        self.classic.ko(ctx, mix)
    }
    fn stinger(&self, ctx: &MusicCtx, mix: &mut Mix, tw: f64) -> Played {
        self.classic.stinger(ctx, mix, tw)
    }
    fn after_ko(&self, ctx: &MusicCtx, mix: &mut Mix, bar_ko: usize, tw: f64, t_solo: f64) -> Played {
        self.classic.after_ko(ctx, mix, bar_ko, tw, t_solo)
    }
    /// The victory layers from bar `b_solo` up to the last bar.
    fn victory(&self, ctx: &MusicCtx, mix: &mut Mix, b_solo: usize) -> Played {
        for b in b_solo..ctx.show.grid.n_bars.saturating_sub(1) {
            self.play_bar(ctx, mix, Section::Victory, b, None)?;
        }
        Ok(())
    }
    /// The classic bed's build into frame 0 (its riser and roll), with the build layers in the last bar, up to the
    /// seam.
    fn last_bars(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        self.classic.last_bars(ctx, mix)?;
        let grid = &ctx.show.grid;
        self.play_bar(ctx, mix, Section::Build, grid.n_bars.saturating_sub(1), Some(grid.dur))
    }
    fn drummer(&self, ctx: &MusicCtx) -> Result<Vec<Vec<f64>>, MusicError> {
        self.kick_and_snare(ctx)
    }
    fn rising(&self, ctx: &MusicCtx, t: f64, dur: f64) -> Result<Vec<Vec<f64>>, MusicError> {
        self.three_rising(ctx, t, dur)
    }
    fn play_bar_fight(&self, ctx: &MusicCtx, mix: &mut Mix, score: &BarScore) -> Played {
        self.play_match(ctx, mix, score)
    }
    /// Stage Dive: the fight's groove from the opening to the last knock-out, with each turn's hits ([`Blow`]). A few
    /// times it stops for a special from the start of the turn to its hit, with only its hi-hat to keep time, or goes on
    /// with its drums and bass alone ([`DiveScore::walks`]), and it rests a beat after everybody who goes out, a moment after they are hit, so the hit still sounds. The last knock-out gets the
    /// whole band's hit, and every bus tape-stops with it. Then the victory layers for the two victory bars and the
    /// fight's groove again up to the last bar, which is boxing's last bar (the bed's build into frame 0), so the end
    /// runs straight back into the opening groove.
    fn play_dive(&self, ctx: &MusicCtx, mix: &mut Mix, score: &DiveScore) -> Played {
        let grid = &ctx.show.grid;
        if (grid.bar - score.bar).abs() > 1e-9 || grid.n_bars != score.n_bars {
            return Err(MusicError::new(
                "stage dive",
                format!(
                    "the match has {} bars of {:.4} s, the show {} of {:.4} s",
                    score.n_bars, score.bar, grid.n_bars, grid.bar
                ),
            ));
        }
        let ko = score.ko;
        let (still, thin) = (score.rests(), score.thins());
        let last = score.n_bars.saturating_sub(1);
        for bar in 0..last {
            if grid.bar_t(bar as f64) >= ko - 1e-9 {
                break;
            }
            self.play_dive_bar(ctx, mix, bar, Section::Fight, [&still, &thin], ko)?;
        }
        for (turn, walk) in score.turns.iter().zip(score.walks()) {
            match walk {
                Walk::Stops => self.play_count(ctx, mix, score, turn)?,
                Walk::Hushes if turn.hush == Hush::Tink => self.play_tink(ctx, mix, score, turn)?,
                _ => {}
            }
            for (t, blow) in blows(score, turn) {
                self.play_blow(ctx, mix, t, blow)?;
            }
        }
        let mut buses: Vec<&str> = self.buses.iter().map(|(bus, _)| *bus).collect();
        if !buses.contains(&"fx") {
            buses.push("fx");
        }
        for bus in buses {
            if let Some(x) = mix.bus(bus).filter(|x| fits_tape_stop(x, ko)) {
                let stopped = synth::tape_stop(x, ko, TAPE_STOP);
                *mix.bus_mut(bus) = stopped;
            }
        }
        for bar in score.victory..last {
            let section = if bar < score.victory + 2 {
                Section::Victory
            } else {
                Section::Fight
            };
            self.play_dive_bar(ctx, mix, bar, section, [&[], &[]], f64::INFINITY)?;
        }
        self.last_bars(ctx, mix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::dive::Fall;
    use crate::music::testkit::{TestBed, context, episode};

    /// A toy instrument: a few samples that carry the note and the velocity.
    struct Toy;

    impl Instrument for Toy {
        fn strike(&self, _: &MusicCtx, midi: i32, _: f64, vel: f64) -> Samples {
            Ok(vec![midi as f64 * vel / 100.0; 4])
        }
    }

    fn layer(name: &'static str, kind: LayerKind) -> Layer {
        Layer {
            name,
            kind,
            inst: Arc::new(Toy),
            bus: name,
            bus_mix: (1.0, 0.1),
            gain: 1.0,
            pan: 0.0,
            range: (36, 60),
        }
    }

    const TABLE: ArrangementTable = ArrangementTable {
        fight: &[("drums", 2), ("bass", 1)],
        fill: &["drums"],
        breakdown: &[("bass", 1)],
        final_exchange: &[("drums", 3), ("bass", 3)],
        ability: &["bass"],
        victory: &[("bass", 2)],
        build: &[("drums", 3)],
    };

    fn bed(cues: Vec<Cue>, seed: u64) -> LayeredBed {
        let layers = vec![layer("drums", LayerKind::Drums), layer("bass", LayerKind::Bass)];
        LayeredBed::new(Box::new(TestBed::new((2.0, 0.5, 0.2))), layers, TABLE, cues, seed).unwrap()
    }

    fn cue(bar: usize, s16: u32, kind: CueKind) -> Cue {
        Cue { bar, s16, kind }
    }

    /// A level, overtones, a room or a rig for a bus the bed has not got does nothing: a groove that names one is
    /// badly written.
    #[test]
    fn a_groove_names_only_buses_the_bed_has() {
        use crate::music::groove::STRAIGHT;
        use crate::polish::BandRoom;
        use crate::voice::engine2::space::{Home, Space};
        const HOME: Home = Home {
            length: 0.8,
            under: 17.0,
            hp: 250.0,
        };
        const RIG: Space = Space {
            width: 0.0,
            tilt: 0.0,
            home: None,
            amp: None,
        };
        static GOOD: Groove = Groove {
            mix: &[("bass", -2.0), ("drums", 1.0)],
            lows: &["bass"],
            room: Some(BandRoom {
                home: HOME,
                buses: &["bass"],
            }),
            rigs: &[("bass", RIG)],
            ..STRAIGHT
        };
        static BAD: [(&str, Groove); 4] = [
            (
                "a level",
                Groove {
                    mix: &[("bass", -2.0), ("kit", 1.0)],
                    ..STRAIGHT
                },
            ),
            (
                "overtones",
                Groove {
                    lows: &["kit"],
                    ..STRAIGHT
                },
            ),
            (
                "a room",
                Groove {
                    room: Some(BandRoom {
                        home: HOME,
                        buses: &["bass", "kit"],
                    }),
                    ..STRAIGHT
                },
            ),
            (
                "a rig",
                Groove {
                    rigs: &[("kit", RIG)],
                    ..STRAIGHT
                },
            ),
        ];
        assert!(bed(vec![], 0).with_groove(&GOOD).is_ok());
        for (what, groove) in &BAD {
            let said = bed(vec![], 0)
                .with_groove(groove)
                .err()
                .unwrap_or_else(|| panic!("{what} for a bus the bed lacks is taken"))
                .to_string();
            assert!(said.contains(what) && said.contains("`kit`"), "{what}: {said}");
        }
    }

    /// Whether bus `bus` has sound in bar `b`.
    fn sounds(ctx: &MusicCtx, mix: &Mix, bus: &str, b: usize) -> bool {
        let grid = &ctx.show.grid;
        let (i0, i1) = (
            (grid.bar_t(b as f64) * crate::SRF) as usize,
            (grid.bar_t(b as f64 + 1.0) * crate::SRF) as usize,
        );
        mix.bus(bus).is_some_and(|x| x[i0..i1].iter().any(|f| f[0] != 0.0))
    }

    #[test]
    fn the_right_layers_sound_in_the_right_bars() {
        let ep = episode();
        let (ctx, _) = context(&ep);
        let fb = ctx.show.grid.fight_bar;
        let bed = bed(
            vec![
                cue(fb + 2, 0, CueKind::Desperation),
                cue(fb + 3, 8, CueKind::FinalExchange),
            ],
            7,
        );
        assert_eq!(bed.plan(Section::Fight, fb).layers, [(0, 2), (1, 1)]);
        assert_eq!(bed.plan(Section::Fight, fb + 2).layers, [(1, 1)]);
        assert_eq!(bed.plan(Section::Fight, fb + 3).layers, [(0, 3), (1, 3)]);
        assert_eq!(bed.plan(Section::Victory, 0).layers, [(1, 2)]);
        let mut mix = Mix::new(ctx.show.grid.dur);
        bed.fight(&ctx, &mut mix, fb + 4).unwrap();
        assert!(sounds(&ctx, &mix, "drums", fb) && sounds(&ctx, &mix, "bass", fb));
        assert!(!sounds(&ctx, &mix, "drums", fb + 2) && sounds(&ctx, &mix, "bass", fb + 2));
        assert!(!sounds(&ctx, &mix, "drums", fb + 5));
        // the layers' buses join the classic bed's
        let names: Vec<&str> = bed.buses().iter().map(|(n, _)| *n).collect();
        assert_eq!(names, ["drums", "fx", "bass"]);
    }

    #[test]
    fn a_lead_change_adds_a_fill_and_an_ability_a_band_hit() {
        let ep = episode();
        let (ctx, _) = context(&ep);
        let fb = ctx.show.grid.fight_bar;
        let bed = bed(
            vec![cue(fb + 1, 4, CueKind::LeadChange), cue(fb + 1, 6, CueKind::Ability)],
            7,
        );
        let plain = bed.plan(Section::Fight, fb);
        let lead = bed.plan(Section::Fight, fb + 1);
        assert!(plain.fill.is_empty() && plain.hits.is_empty());
        assert_eq!((lead.fill.as_slice(), lead.hits.as_slice()), (&[0][..], &[(1, 6)][..]));
        let r = |_: u64| 0.0;
        let snares = |fill| {
            pattern(LayerKind::Drums, 2, &[], fill, &r)
                .iter()
                .filter(|h| h.midi == SNARE && h.s16 >= 12.0)
                .count()
        };
        assert_eq!((snares(false), snares(true)), (1, 4));
    }

    #[test]
    fn the_same_seed_gives_the_same_samples() {
        let ep = episode();
        let (ctx, _) = context(&ep);
        let fb = ctx.show.grid.fight_bar;
        let render = |seed| {
            let bed = bed(vec![cue(fb + 1, 0, CueKind::FinalExchange)], seed);
            let mut mix = Mix::new(ctx.show.grid.dur);
            bed.fight(&ctx, &mut mix, fb + 3).unwrap();
            bed.last_bars(&ctx, &mut mix).unwrap();
            (mix.bus("drums").unwrap().to_vec(), mix.bus("bass").unwrap().to_vec())
        };
        assert_eq!(render(11), render(11));
    }

    #[test]
    fn a_bass_starts_on_the_root_and_the_final_exchange_is_cued_bar_by_bar() {
        // C major from E2 up: the root comes first, the rest keep their order
        assert_eq!(root_first(vec![40, 43, 48, 52], "C"), [48, 40, 43, 52]);
        assert_eq!(root_first(vec![40, 43], "C"), [40, 43]);
        let ep = episode();
        let (ctx, _) = context(&ep);
        let sig = StorySignal::from(&ctx).unwrap();
        let cs = cues(&sig);
        for b in sig.bars.iter().filter(|b| b.phase == Phase::FinalExchange) {
            assert!(
                cs.iter().any(|c| c.bar == b.bar && c.kind == CueKind::FinalExchange),
                "bar {}",
                b.bar
            );
        }
        assert!(cs.iter().all(|c| c.s16 < 16));
    }

    #[test]
    fn a_table_naming_a_missing_layer_is_refused() {
        let table = ArrangementTable {
            ability: &["horns"],
            ..TABLE
        };
        let r = LayeredBed::new(Box::new(TestBed::new((2.0, 0.5, 0.2))), vec![], table, vec![], 0);
        assert!(r.is_err());
    }

    /// The band's strokes round a Stage Dive's big beat (a bar of 2 s, the big beat at 4 s): as hard as the move, light
    /// with the hits around it and never closer than half a beat, only on the beats once the next fighter walks, a
    /// crash where somebody goes out, and the whole band for the last knock-out, with nothing after it.
    #[test]
    fn a_stage_dives_band_marks_the_hits_without_a_machine_gun() {
        let score = |falls: &[f64], ko: f64| DiveScore {
            bar: 2.0,
            falls: falls.iter().map(|&t| Fall { t, ..Fall::default() }).collect(),
            ko,
            ..DiveScore::default()
        };
        let turn = |force: Force, hits: &[f64]| DiveTurn {
            bar: 2,
            force,
            hits: hits.to_vec(),
            ..DiveTurn::default()
        };
        let all = |falls: &[f64], ko: f64, force: Force, hits: &[f64]| blows(&score(falls, ko), &turn(force, hits));
        // a plain hit, a walk, a special whose hit misses the big beat
        assert_eq!(all(&[], 50.0, Force::Plain, &[4.0]), [(4.0, Blow::Plain)]);
        assert_eq!(all(&[], 50.0, Force::Nothing, &[]), []);
        assert_eq!(all(&[], 50.0, Force::Strong, &[]), [(4.0, Blow::Crash)]);
        // six taps a sixteenth apart (0.125 s) and one two beats after the first: a light stroke on every half beat
        let taps: Vec<f64> = (0..6).map(|i| 4.0 + 0.125 * f64::from(i)).chain([5.0]).collect();
        assert_eq!(
            all(&[], 50.0, Force::Hard, &taps),
            [
                (4.0, Blow::Whole),
                (4.25, Blow::Light),
                (4.5, Blow::Light),
                (5.0, Blow::Light)
            ]
        );
        // hits that build up to it, and somebody out with the second hit
        assert_eq!(
            all(&[4.25], 50.0, Force::Plain, &[3.0, 3.5, 4.0, 4.25]),
            [
                (3.0, Blow::Light),
                (3.5, Blow::Light),
                (4.0, Blow::Plain),
                (4.25, Blow::Crash)
            ]
        );
        // the last knock-out on the hit before the big beat: the music stops there
        assert_eq!(
            all(&[3.5], 3.5, Force::Plain, &[3.0, 3.5, 4.0]),
            [(3.0, Blow::Light), (3.5, Blow::Whole)]
        );
    }
}
