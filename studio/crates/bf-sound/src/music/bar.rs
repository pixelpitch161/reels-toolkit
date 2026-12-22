//! Bar Fight's score (design `docs/studio/2026-12-17-bar-fight-design.md` section 7): the music under a match of
//! two-bar turns, and nothing else (no sound effects).
//!
//! The content crate tells the sound about a match as a [`BarScore`], made from the match's turn log (this crate
//! knows nothing of the Bar Fight engine). What plays:
//!
//! - **the opening** (the first bar, under the line-up card): the band's groove, and the turn order, one note per ball
//!   in its side's instrument, then VS by both sides (the composer writes those); its first sounds start
//!   [`SEAM_IN`] in, so nothing starts where the video loops;
//! - **each turn**, two bars: the band keeps its groove through the aim bar and the hit bar, and plays one plain kick
//!   and snare on every hit, friendly fire too. A special's aim bar is stop time instead (hi-hat only), the band
//!   crashes back in on the one and hits with each of the special's hits; the shooter's whole side plays its tune
//!   together, the fanfare. Only the shooter's side plays in a turn;
//! - **a pop** rests the band's groove for a beat and rings like glass (the bed's [`Bed::pop`] chimes), and **a low
//!   sting** marks the moment a side unlocks its low special; the hits, the band's hits and the sting sound through a
//!   rest;
//! - **the K.O.** tape-stops the music; two bars of victory by the whole winning side follow, then the opening groove
//!   up to the last bar, which builds into the opening as boxing's last bar does, so the video loops.
//!
//! The band's part is [`Bed::play_bar_fight`], which the layered beds of the Composed arrangement play
//! (`music/layers.rs`); the sides' parts are Composer 2's written score ([`MusicCtx::written`]), which
//! [`player`] plays as it does in boxing. [`score_bar`] puts the two together.
//!
//! Stage Dive (design `docs/studio/2026-12-17-stage-dive-design.md` section 7) plays the same band under the same
//! score, widened: up to six instruments ([`BarScore::voices`]), the mover's steps and the fighters it sends off
//! ([`BarTurn::steps`], [`DiveNote`]) and the round stings; [`score_dive`] puts its parts together. A Bar Fight's
//! score leaves those fields empty and plays as it did.

use crate::mix::{Mix, Sig};
use crate::music::layers::KICK_CLEAR;
use crate::music::{MusicCtx, MusicError, player, shape};
use crate::score::MIX_ROOM;
use crate::synth;
use crate::traits::{Bed, Sound};
use crate::voice::engine2::play::Play;

/// How long the music takes to sink into silence at the K.O., seconds: the tape stop of the classic beds.
pub const TAPE_STOP: f64 = 0.42;

/// Where the video loops nothing starts: a sound struck on sample 0 begins with a step that the end of the loop
/// does not lead into, a click at the seam. The opening bar's first sounds, the band's and the sides', start this
/// far in, seconds, as boxing's title card starts its first name 4 ms in.
pub const SEAM_IN: f64 = 0.004;

/// A Bar Fight match as its score reads it. Bars count from 0: the opening is bar 0, turn `n` aims in bar `2n - 1`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarScore {
    /// A bar, in seconds: the match's clock, which the show's grid must have.
    pub bar: f64,
    /// The bars of the video.
    pub n_bars: usize,
    /// The turn order the opening plays: each ball's side (0 or 1), in the order the balls take their turns, the
    /// opening side first.
    pub lineup: Vec<u8>,
    /// The turns, in order.
    pub turns: Vec<BarTurn>,
    /// The K.O.: when, in seconds, and the winning side.
    pub ko: Option<(f64, u8)>,
    /// The first of the two victory bars after the K.O.
    pub victory: Option<usize>,
    /// A Stage Dive's instruments (design `docs/studio/2026-12-17-stage-dive-design.md` section 7), by roster name,
    /// each once, up to six: the pair (the show's two fighters) first, then the others in line-up order. Empty in a
    /// Bar Fight.
    pub voices: Vec<String>,
    /// A Stage Dive's round stings: when each round winner's sting starts (beat 3 of its round card's first bar),
    /// and the winner's instrument in [`BarScore::voices`]. Empty in a Bar Fight.
    pub round_stings: Vec<(f64, u8)>,
    /// The match is a Stage Dive ([`score_dive`]), not a Bar Fight.
    pub stage_dive: bool,
}

/// A fighter going off the stage in a Stage Dive: it plays one note from the strike, bent down an octave into the
/// landing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DiveNote {
    /// When the push that sends it off is struck, seconds.
    pub t_strike: f64,
    /// When it is seen to land in the crowd (or the hole), seconds.
    pub t_land: f64,
    /// Its instrument in [`BarScore::voices`].
    pub voice: u8,
}

/// One turn of a [`BarScore`]: its aim bar and the hit bar after it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarTurn {
    /// The shooter's side, 0 or 1: the only side that plays in the turn.
    pub side: u8,
    /// The bar it aims in; its shot's hits land in the next.
    pub aim_bar: usize,
    /// The shooter fired a special: its aim bar is stop time, the band hits with each hit and the whole side plays.
    pub special: bool,
    /// When each of its shot's hits lands, in seconds, in order (friendly fire too).
    pub hits: Vec<f64>,
    /// When each ball the turn pops pops, in seconds.
    pub pops: Vec<f64>,
    /// When the glass of each of those rings, seconds, when that is not as it pops (empty: as each pops): a dive of a
    /// Stage Dive rests the band on the grid and rings where it is seen to land.
    pub glass: Vec<f64>,
    /// When a side (either) unlocked its low special in the turn, if one did.
    pub low_sting: Option<f64>,
    /// The turn's place on the technique ramp, 0 to 1: how cool the shooter's riffs are, never how busy.
    pub ramp: f64,
    /// A Stage Dive's mover's instrument in [`BarScore::voices`] (0 in a Bar Fight).
    pub voice: u8,
    /// When each of a Stage Dive mover's steps lands, seconds (empty in a Bar Fight).
    pub steps: Vec<f64>,
    /// The fighters a Stage Dive turn sends off (empty in a Bar Fight).
    pub dives: Vec<DiveNote>,
}

impl BarTurn {
    /// The bar its shot's hits land in.
    pub fn hit_bar(&self) -> usize {
        self.aim_bar + 1
    }

    /// When the glass of its pops rings.
    pub fn rings(&self) -> &[f64] {
        if self.glass.is_empty() { &self.pops } else { &self.glass }
    }
}

/// The score of a Bar Fight: the band's part ([`Bed::play_bar_fight`]) under the sides' written turns, the opening
/// and the fanfares ([`player::play_written`]), each side's level window as in boxing ([`player::level_buses`]), the
/// sides' music tape-stopped at the K.O. as the band's is, then the winning side's victory ([`player::play_solo`]).
/// Music only: none of [`crate::score::score`]'s sound effects (no title card, no crowd, no doors, no pieces).
///
/// A Stage Dive's score ([`BarScore::stage_dive`]) is [`score_dive`]'s with no instruments beyond the pair.
///
/// # Errors
/// The bed has no Bar Fight (a classic bed), `sounds` are not the two sides in order, the K.O. names a side that is
/// not 0 or 1, or a hook of the bed or of a part fails.
pub fn score_bar(ctx: &MusicCtx, bed: &dyn Bed, sounds: [&dyn Sound; 2], score: &BarScore) -> Result<Mix, MusicError> {
    if score.stage_dive {
        return score_dive(ctx, bed, sounds, &[], score);
    }
    const H: &str = "bar fight";
    for (k, s) in sounds.iter().enumerate() {
        if s.k() != k {
            return Err(MusicError::new(
                H,
                format!("part {k} plays side {}: the parts go side A first", s.k()),
            ));
        }
    }
    let winner = match score.ko {
        Some((_, w)) if w > 1 => {
            return Err(MusicError::new(H, format!("the K.O. names side {w}, not 0 or 1")));
        }
        Some((t, w)) => Some((t, usize::from(w))),
        None => None,
    };
    let mut mix = Mix::new(ctx.show.grid.dur + MIX_ROOM);
    if ctx.composed_on() {
        mix = mix.soft_ends();
    }
    bed.play_bar_fight(ctx, &mut mix, score)?;
    player::play_written(ctx, sounds, &mut mix)?;
    mix.settle();
    player::level_buses(ctx, sounds, &mut mix);
    if let Some((t_ko, win)) = winner {
        // the sides' music stops with the band's
        for s in sounds {
            let bus = s.bus(ctx);
            if let Some(x) = mix.bus(&bus).filter(|x| fits_tape_stop(x, t_ko)) {
                let stopped = synth::tape_stop(x, t_ko, TAPE_STOP);
                *mix.bus_mut(&bus) = stopped;
            }
        }
        player::play_solo(ctx, sounds[win], &mut mix)?;
        mix.settle();
    }
    Ok(mix)
}

/// A Stage Dive instrument beyond the pair (a mixed pair's second instruments, a Free For All's third to sixth): its
/// voice is one of the context's theme voices ([`MusicCtx::theme_voices`]), so its notes share the build's one cache,
/// gains and noise with every other note, and it plays its written part on a bus of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct OtherVoice {
    /// Its fighter's roster name: its place in [`BarScore::voices`] and its written part's key.
    pub name: String,
    /// Its Pixel Pitch voice (the roster's `pp`).
    pub pp: String,
    /// The bus it plays on.
    pub bus: String,
    /// Where its notes sit in the stereo picture, -1 to 1.
    pub pan: f64,
    /// Its written notes' gain on the bus, as a part's [`Sound::written_gain`].
    pub gain: f64,
}

/// The score of a Stage Dive (design `docs/studio/2026-12-17-stage-dive-design.md` section 7): Bar Fight's band
/// ([`Bed::play_bar_fight`]: the groove, stop time in a special's first bar, a kick and snare on every push, a beat's
/// rest and the glass on every dive, the low sting, the tape stop and the victory groove) under the written parts of
/// every instrument in the line-up: the pair's ([`player::play_written`]) and the `others`'
/// ([`player::play_voice`]), each on its own bus; each falling fighter's note bent down an octave from the strike
/// into the landing ([`dive_note`]); each instrument levelled from the first turn to the K.O. and tape-stopped there
/// with the band; then the winning side's victory, each instrument on its own bus. Music only.
///
/// # Errors
/// The bed has no Bar Fight, `sounds` are not the pair in order, [`BarScore::voices`] are not the pair and then
/// `others`, a turn names a voice past them, or a hook of the bed or of a part fails.
pub fn score_dive(
    ctx: &MusicCtx,
    bed: &dyn Bed,
    sounds: [&dyn Sound; 2],
    others: &[OtherVoice],
    score: &BarScore,
) -> Result<Mix, MusicError> {
    const H: &str = "stage dive";
    for (k, s) in sounds.iter().enumerate() {
        if s.k() != k {
            return Err(MusicError::new(
                H,
                format!("part {k} plays side {}: the pair's parts go side A first", s.k()),
            ));
        }
    }
    let names: Vec<&str> = sounds
        .iter()
        .map(|s| s.name(ctx))
        .chain(others.iter().map(|o| o.name.as_str()))
        .collect();
    if score.voices.iter().map(String::as_str).ne(names.iter().copied()) {
        return Err(MusicError::new(
            H,
            format!(
                "the match's instruments are {:?}, the score's {names:?}: the pair first, then the others",
                score.voices
            ),
        ));
    }
    let n = names.len();
    if let Some(v) = score
        .turns
        .iter()
        .flat_map(|t| std::iter::once(t.voice).chain(t.dives.iter().map(|d| d.voice)))
        .chain(score.round_stings.iter().map(|&(_, v)| v))
        .find(|&v| usize::from(v) >= n)
    {
        return Err(MusicError::new(H, format!("the match names instrument {v} of {n}")));
    }
    // each instrument's voice, bus, pan and gain
    let seat = |v: usize| -> (String, String, f64, f64) {
        match sounds.get(v) {
            Some(s) => (ctx.cfg[v].pp.clone(), s.bus(ctx), s.written_pan(), s.written_gain()),
            None => {
                let o = &others[v - 2];
                (o.pp.clone(), o.bus.clone(), o.pan, o.gain)
            }
        }
    };
    let mut mix = Mix::new(ctx.show.grid.dur + MIX_ROOM);
    if ctx.composed_on() {
        mix = mix.soft_ends();
    }
    bed.play_bar_fight(ctx, &mut mix, score)?;
    let t_ko = score.ko.map(|(t, _)| t);
    if let Some(ko) = t_ko {
        // the band drops the pops at the K.O. and tape-stops its effects bus there; the tape stop is music only, so
        // the K.O. dive's glass rings whole where it lands (Ruling 58)
        let (glass, gain) = glass_of(bed);
        for turn in &score.turns {
            for &p in turn.rings().iter().filter(|&&p| p >= ko - KICK_CLEAR) {
                mix.place("fx", &Sig::Mono(glass.clone()), p, gain, 0.0);
            }
        }
    }
    player::play_written(ctx, sounds, &mut mix)?;
    let written = ctx.written.as_ref();
    for o in others {
        if let Some(part) = written.and_then(|w| w.parts.get(&o.name)) {
            let at = (o.bus.as_str(), o.pan, o.gain);
            player::play_voice(ctx, &o.name, &o.pp, &part.notes, at, part.own_levels, &mut mix)?;
        }
    }
    for d in score.turns.iter().flat_map(|t| &t.dives) {
        if t_ko.is_some_and(|ko| d.t_strike >= ko) {
            continue;
        }
        let v = usize::from(d.voice);
        let (pp, bus, pan, gain) = seat(v);
        let (x, level) = dive_note(ctx, &pp, d)?;
        mix.note(
            &bus,
            &Sig::Mono(x),
            d.t_strike,
            gain * level,
            pan,
            ctx.one_voice(names[v]),
        );
    }
    mix.settle();
    player::level_buses(ctx, sounds, &mut mix);
    let (t0, t1) = (ctx.show.grid.t_fight, ctx.show.t_ko);
    for o in others {
        if mix.bus(&o.bus).is_some() {
            player::level(mix.bus_mut(&o.bus), t0, t1);
        }
    }
    if let Some(ko) = t_ko {
        // every instrument's music stops with the band's
        for v in 0..n {
            let bus = seat(v).1;
            if let Some(x) = mix.bus(&bus).filter(|x| fits_tape_stop(x, ko)) {
                let stopped = synth::tape_stop(x, ko, TAPE_STOP);
                *mix.bus_mut(&bus) = stopped;
            }
        }
        // the winning side's victory, each instrument on its own bus
        for (k, s) in sounds.iter().enumerate() {
            player::play_solo_on(ctx, *s, &seat(k).1, s.written_pan(), &mut mix)?;
        }
        for o in others {
            if let Some(part) = written.and_then(|w| w.parts.get(&o.name)) {
                let end = ctx.show.grid.t_reassemble - 0.05;
                let solo: Vec<_> = part.solo.iter().filter(|n| n.t <= end).cloned().collect();
                let at = (o.bus.as_str(), o.pan, o.gain * player::SOLO);
                player::play_voice(ctx, &o.name, &o.pp, &solo, at, part.own_levels, &mut mix)?;
            }
        }
        mix.settle();
    }
    Ok(mix)
}

/// How far a falling fighter's note bends, semitones: down an octave.
pub const DIVE_BEND: f64 = -12.0;

/// How long a falling fighter's note rings on after it lands, seconds.
const DIVE_RING: f64 = 0.15;

/// The note a fighter going off plays in the voice `pp` ([`DiveNote`]), and the factor that brings it to its plain
/// note's level ([`player::sounded`]): the chord tone at the strike nearest the middle of the voice's register,
/// held from the strike to the landing and bent down [`DIVE_BEND`] semitones over that time (the bend is made on the
/// note's samples, so every voice bends alike), ringing [`DIVE_RING`] seconds past the landing.
///
/// # Errors
/// `pp` is not a voice of this fight, the chord has no tones in the register, or the voice fails.
pub fn dive_note(ctx: &MusicCtx, pp: &str, d: &DiveNote) -> Result<(Vec<f64>, f64), MusicError> {
    let (lo, hi) = ctx.voice_of("dive note", pp)?.register();
    let middle = (lo + hi).div_euclid(2);
    let chord = ctx.harmony.chord_at(d.t_strike + 1e-6);
    let tones = ctx
        .harmony
        .chord_tones(lo, hi, chord)
        .map_err(|e| MusicError::new("dive note", e.to_string()))?;
    let midi = tones
        .into_iter()
        .min_by_key(|&m| ((m - middle).abs(), m))
        .unwrap_or(middle);
    let fall = (d.t_land - d.t_strike).max(0.05);
    let play = Play::plain(f64::from(midi), fall, 0.8);
    let (x, level) = player::sounded(ctx, pp, &play, fall + DIVE_RING)?;
    Ok((bend_down(&x, fall)?, level))
}

/// `x` bent down [`DIVE_BEND`] semitones over its first `fall` seconds, then held there.
///
/// # Errors
/// `x` is empty.
pub fn bend_down(x: &[f64], fall: f64) -> Result<Vec<f64>, MusicError> {
    shape::bend(x, DIVE_BEND, 0.0, fall)
}

/// The glass a pop (a Stage Dive's dive) rings on the effects bus, from the bed's [`Bed::pop`] chimes, and its gain:
/// `A.chime(p_lo, 0.5) + A.chime(p_hi, 0.5) * 0.5`, as the loser's pop in boxing.
pub fn glass_of(bed: &dyn Bed) -> (Vec<f64>, f64) {
    let (lo, hi, gain) = bed.pop();
    let glass = synth::chime(lo, 0.5)
        .iter()
        .zip(synth::chime(hi, 0.5))
        .map(|(l, h)| l + h * 0.5)
        .collect();
    (glass, gain)
}

/// Whether a tape stop at `t` fits in the bus `x` ([`synth::tape_stop`] panics where it would run past the end).
pub fn fits_tape_stop(x: &[[f64; 2]], t: f64) -> bool {
    t >= 0.0 && (t + TAPE_STOP) * crate::SRF + 2.0 < x.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::testkit::{TestBed, context, episode};
    use crate::traits::BaseSound;

    /// A score of one turn, no K.O.
    fn one_turn(bar: f64, n_bars: usize) -> BarScore {
        BarScore {
            bar,
            n_bars,
            lineup: vec![0, 1],
            turns: vec![BarTurn {
                side: 0,
                aim_bar: 1,
                ..BarTurn::default()
            }],
            ..BarScore::default()
        }
    }

    /// A band that plays boxing only is refused in plain words, never a panic; so are parts out of order.
    #[test]
    fn a_classic_band_has_no_bar_fight() {
        let ep = episode();
        let (ctx, _) = context(&ep);
        let grid = &ctx.show.grid;
        let score = one_turn(grid.bar, grid.n_bars);
        let bed = TestBed::new((2.0, 0.5, 0.2));
        let (a, b) = (BaseSound { k: 0 }, BaseSound { k: 1 });
        let said = score_bar(&ctx, &bed, [&a, &b], &score)
            .expect_err("a classic band")
            .to_string();
        assert!(said.contains("Bar Fight"), "{said}");
        let said = score_bar(&ctx, &bed, [&b, &a], &score)
            .expect_err("out of order")
            .to_string();
        assert!(said.contains("side A first"), "{said}");
    }
}
