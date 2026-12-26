//! Stage Dive's score (design `docs/studio/2026-12-23-stage-dive-full-health-design.md` section 7): the music under a
//! fight of one-bar turns, and nothing else (no sound effects, no crowd).
//!
//! The content crate tells the sound about a match as a [`DiveScore`], made from the match's log (this crate knows
//! nothing of the engine). What plays:
//!
//! - **the opening** (the first bar, under the line-up card): the band's groove, and one note a fighter in its own
//!   instrument;
//! - **each turn** is three beats of walking and the big beat, the one of the next bar, where the hit lands
//!   ([`DiveTurn`]). Only its fighter plays the tune: the composer wrote it from the steps and the hits. The band keeps
//!   its groove and hits with the big beat, and lightly with the hits around it;
//! - **a special** gets a crash of the band on its big beat, hardest for an LV3 and a LOW ([`Force`]). The band plays on
//!   under the walk to nearly all of them ([`Walk`]): under some of the hardest only the drums and the bass do, and a few
//!   times a match it stops, with only the hi-hat to keep time ([`DiveScore::stops`]);
//! - **whoever goes out** plays one note of its own that falls an octave until the crowd catches it ([`Fall`]); the
//!   band's groove rests for that beat, and glass rings where it lands;
//! - **the last knock-out** gets the whole band's hit, and the tape stops with it; the last one falls over the silence.
//!   Two bars of victory by the winners still standing follow, then the opening groove up to the last bar, which builds
//!   into the opening, so the video loops.
//!
//! The band's part is [`Bed::play_dive`], which the layered beds of the Composed arrangement play (`music/layers.rs`);
//! the fighters' parts are Composer 2's written score ([`MusicCtx::written`]). [`score_dive`] puts them together.

use crate::mix::{Mix, Sig};
use crate::music::{MusicCtx, MusicError, player, shape};
use crate::score::MIX_ROOM;
use crate::synth;
use crate::traits::{Bed, Sound};
use crate::voice::engine2::play::Play;

/// How many beats before its big beat a turn starts: its fighter walks on them.
pub const WALK: f64 = 3.0;

/// How long the music takes to sink into silence at the last knock-out, seconds: the tape stop of the classic beds.
pub const TAPE_STOP: f64 = 0.42;

/// What a turn brings on its big beat, from the softest to the hardest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Force {
    /// Nothing: its fighter only walked, or was knocked out on the way.
    #[default]
    Nothing,
    /// An ability that hurts nobody, or a move that something spoilt.
    Soft,
    /// An ability that hits: a plain kick and snare.
    Plain,
    /// An LV2: the band crashes.
    Strong,
    /// An LV3 or a LOW: the hardest of all, by the whole band.
    Hard,
}

/// What the band does while a turn's fighter walks (Aedan, Dec 25, 2026: too many attacks cut out the music; sometimes, or
/// some of the instruments, is fine).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Walk {
    /// It plays on.
    #[default]
    PlaysOn,
    /// Only its drums and its bass play on.
    Thins,
    /// It stops, and only the hi-hat counts.
    Stops,
    /// It plays on, and then holds its breath for the last beat before the hit ([`Hush`]).
    Hushes,
}

/// A special that is told by a moment of silence: the beat before its hit. It comes out of the same few stops as every
/// other one ([`STOPS`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hush {
    /// None.
    #[default]
    No,
    /// Nothing is heard at all.
    Silent,
    /// One small tink in the middle of it.
    Tink,
}

/// How long a [`Hush`] is, beats.
pub const HUSH: f64 = 1.0;

/// How often in a match the band stops for a walk at the most, and how many bars lie between two at the least.
pub const STOPS: usize = 3;
pub const STOPS_APART: usize = 8;
/// How many bars lie between a walk under which the band thins out and the one before that it gave way to.
pub const THINS_APART: usize = 4;

/// One turn that has a bar of its own. Its times are in seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiveTurn {
    /// The bar of the video whose one is its big beat. It starts [`WALK`] beats before.
    pub bar: usize,
    /// Its fighter's side.
    pub side: u8,
    /// Its fighter's instrument in [`DiveScore::voices`]: the only one that plays the tune in it.
    pub voice: u8,
    /// What it brings on the big beat.
    pub force: Force,
    /// Whether its hit falls out of a silence.
    pub hush: Hush,
    /// When each step of its fighter lands, in order (after the hit too, for one that runs on).
    pub steps: Vec<f64>,
    /// When its hits land, in order, one entry a moment: those that build up to the big beat, the big beat's own, and
    /// those that play on after it.
    pub hits: Vec<f64>,
    /// When its own fighter is knocked out in it, if it is.
    pub out: Option<f64>,
    /// How far the fight has come for the riffs, 0 to 1: how cool they are, never how busy or how high.
    pub ramp: f64,
    /// One of the last turns before the last knock-out: the coolest riffs.
    pub cool: bool,
}

/// Somebody who goes out: it plays one note of its own, bent down an octave until the crowd catches it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fall {
    /// When it is knocked out, seconds.
    pub t: f64,
    /// When the crowd catches it, seconds.
    pub land: f64,
    /// Its instrument in [`DiveScore::voices`].
    pub voice: u8,
    /// How many of its instrument go out at that same moment before it: each takes another note of the chord.
    pub nth: u8,
}

/// A Stage Dive as its score reads it. Times are in seconds and bars count from 0, the line-up card's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiveScore {
    /// A bar, in seconds: the match's clock, which the show's grid must have.
    pub bar: f64,
    /// The bars of the video.
    pub n_bars: usize,
    /// The instruments by roster name, each once, up to eight: the pair (the show's two fighters) first, then the
    /// others in line-up order.
    pub voices: Vec<String>,
    /// Everybody's side and instrument in the order the opening plays them: the side that starts first; a Free For
    /// All's fighters in turn order.
    pub lineup: Vec<(u8, u8)>,
    /// The turns that have a bar, in order.
    pub turns: Vec<DiveTurn>,
    /// When something that a fighter has left on the stage hits somebody by itself (a bomb, a cobra), and whose
    /// instrument.
    pub booms: Vec<(f64, u8)>,
    /// Everybody who goes out, in order.
    pub falls: Vec<Fall>,
    /// The last knock-out: the music stops with it.
    pub ko: f64,
    /// The first of the two victory bars.
    pub victory: usize,
    /// The instruments of the winners still standing, the leader's first, and how many of them play each.
    pub winners: Vec<(u8, u8)>,
}

impl DiveScore {
    /// A beat, in seconds.
    pub fn beat(&self) -> f64 {
        self.bar / 4.0
    }

    /// When turn `t`'s hit lands: its big beat.
    pub fn big_beat(&self, t: &DiveTurn) -> f64 {
        t.bar as f64 * self.bar
    }

    /// When turn `t` starts.
    pub fn start(&self, t: &DiveTurn) -> f64 {
        self.big_beat(t) - WALK * self.beat()
    }

    /// What the band does under the walk of each of the turns: it only ever gives way to an LV3 or a LOW. Those that are
    /// told by a silence come first; the others get what is left of the stops.
    pub fn walks(&self) -> Vec<Walk> {
        let far = |last: Option<usize>, bar: usize, apart: usize| last.is_none_or(|b| bar >= b + apart);
        let mut hushed: Vec<usize> = Vec::new();
        for t in self
            .turns
            .iter()
            .filter(|t| t.force == Force::Hard && t.hush != Hush::No)
        {
            if hushed.len() < STOPS && far(hushed.last().copied(), t.bar, THINS_APART) {
                hushed.push(t.bar);
            }
        }
        let (mut stops, mut stopped, mut gave) = (hushed.len(), None, None);
        self.turns
            .iter()
            .map(|t| {
                if t.force < Force::Hard {
                    Walk::PlaysOn
                } else if hushed.contains(&t.bar) {
                    (stopped, gave) = (Some(t.bar), Some(t.bar));
                    Walk::Hushes
                } else if stops < STOPS
                    && far(stopped, t.bar, STOPS_APART)
                    && hushed.iter().all(|h| h.abs_diff(t.bar) >= STOPS_APART)
                {
                    stops += 1;
                    (stopped, gave) = (Some(t.bar), Some(t.bar));
                    Walk::Stops
                } else if far(gave, t.bar, THINS_APART) {
                    gave = Some(t.bar);
                    Walk::Thins
                } else {
                    Walk::PlaysOn
                }
            })
            .collect()
    }

    /// The walks under which the band does `what`, from `from` of each turn to its hit.
    fn under(&self, what: Walk, from: impl Fn(&DiveTurn) -> f64) -> Vec<(f64, f64)> {
        let turns = self.turns.iter().zip(self.walks());
        turns
            .filter(|(_, w)| *w == what)
            .map(|(t, _)| (from(t), self.big_beat(t)))
            .collect()
    }

    /// Where the band stops for a special, from the start of its turn to its hit.
    pub fn stops(&self) -> Vec<(f64, f64)> {
        self.under(Walk::Stops, |t| self.start(t))
    }

    /// Where it holds its breath before a special's hit.
    pub fn hushes(&self) -> Vec<(f64, f64)> {
        self.under(Walk::Hushes, |t| self.big_beat(t) - HUSH * self.beat())
    }

    /// Where only the band's drums and bass play, from the start of a special's turn to its hit.
    pub fn thins(&self) -> Vec<(f64, f64)> {
        self.under(Walk::Thins, |t| self.start(t))
    }

    /// Everywhere the band's groove is still before the last knock-out: the [`DiveScore::stops`] and the
    /// [`DiveScore::hushes`], and the beat somebody goes out on, from the sixteenth after it.
    pub fn rests(&self) -> Vec<(f64, f64)> {
        let beat = self.beat();
        let mut rests = self.stops();
        rests.extend(self.hushes());
        rests.extend(self.falls.iter().map(|f| (f.t + beat / 4.0, f.t + beat)));
        rests
    }
}

/// An instrument beyond the pair: its voice is one of the context's theme voices ([`MusicCtx::theme_voices`]), so its
/// notes share the build's one cache, gains and noise with every other note, and it plays its written part on a bus of
/// its own.
#[derive(Clone, Debug, PartialEq)]
pub struct OtherVoice {
    /// Its fighter's roster name: its place in [`DiveScore::voices`] and its written part's key.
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

/// The score of a Stage Dive (see the module notes): the band ([`Bed::play_dive`]) under the written part of every
/// instrument, the pair's ([`player::play_written`]) and the `others`' ([`player::play_voice`]), each on its own bus,
/// levelled from the first turn to the last knock-out and tape-stopped there with the band; then, untouched by the tape,
/// everybody's falling note and glass, and the victory.
///
/// # Errors
/// The bed plays boxing only, `sounds` are not the pair in order, [`DiveScore::voices`] are not the pair and then
/// `others`, the match names an instrument past them, or a hook of the bed or of a part fails.
pub fn score_dive(
    ctx: &MusicCtx,
    bed: &dyn Bed,
    sounds: [&dyn Sound; 2],
    others: &[OtherVoice],
    score: &DiveScore,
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
    let named = (score.turns.iter().map(|t| t.voice))
        .chain(score.falls.iter().map(|f| f.voice))
        .chain(score.booms.iter().map(|b| b.1))
        .chain(score.lineup.iter().map(|f| f.1))
        .chain(score.winners.iter().map(|w| w.0));
    if let Some(v) = named.into_iter().find(|&v| usize::from(v) >= n) {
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
    bed.play_dive(ctx, &mut mix, score)?;
    player::play_written(ctx, sounds, &mut mix)?;
    let written = ctx.written.as_ref();
    for o in others {
        if let Some(part) = written.and_then(|w| w.parts.get(&o.name)) {
            let at = (o.bus.as_str(), o.pan, o.gain);
            player::play_voice(ctx, &o.name, &o.pp, &part.notes, at, part.own_levels, &mut mix)?;
        }
    }
    mix.settle();
    player::level_buses(ctx, sounds, &mut mix);
    let (t0, t1) = (ctx.show.grid.t_fight, ctx.show.t_ko);
    for o in others {
        if mix.bus(&o.bus).is_some() {
            player::level(mix.bus_mut(&o.bus), t0, t1);
        }
    }
    // every instrument's music stops with the band's
    for v in 0..n {
        let bus = seat(v).1;
        if let Some(x) = mix.bus(&bus).filter(|x| fits_tape_stop(x, score.ko)) {
            let stopped = synth::tape_stop(x, score.ko, TAPE_STOP);
            *mix.bus_mut(&bus) = stopped;
        }
    }
    // whoever goes out falls to its end, tape or no tape: two of one instrument are two players, so neither note
    // ends the other
    let (glass, glass_gain) = glass_of(bed);
    for f in &score.falls {
        let (pp, bus, pan, gain) = seat(usize::from(f.voice));
        let (x, level) = fall_note(ctx, &pp, f)?;
        mix.place(&bus, &Sig::Mono(x), f.t, gain * level, pan);
        mix.place("fx", &Sig::Mono(glass.clone()), f.land, glass_gain, 0.0);
    }
    // the winners' victory, each instrument on its own bus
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
    Ok(mix)
}

/// Whether a tape stop at `t` fits in the bus `x` ([`synth::tape_stop`] panics where it would run past the end).
pub fn fits_tape_stop(x: &[[f64; 2]], t: f64) -> bool {
    t >= 0.0 && (t + TAPE_STOP) * crate::SRF + 2.0 < x.len() as f64
}

/// The glass a fall rings on the effects bus where it ends, from the bed's [`Bed::pop`] chimes, and its gain:
/// `A.chime(p_lo, 0.5) + A.chime(p_hi, 0.5) * 0.5`, as the loser's pop in boxing.
fn glass_of(bed: &dyn Bed) -> (Vec<f64>, f64) {
    let (lo, hi, gain) = bed.pop();
    let glass = synth::chime(lo, 0.5)
        .iter()
        .zip(synth::chime(hi, 0.5))
        .map(|(l, h)| l + h * 0.5)
        .collect();
    (glass, gain)
}

/// How far a falling note bends, semitones: down an octave.
pub const FALL_BEND: f64 = -12.0;

/// How long a falling note rings on after the crowd catches its fighter, seconds.
const FALL_RING: f64 = 0.15;

/// The note a fighter going out plays in the voice `pp` ([`Fall`]), and the factor that brings it to its plain note's
/// level ([`player::sounded`]): a chord tone near the middle of the voice's register, held until the crowd catches it
/// and bent down [`FALL_BEND`] semitones over that time (the bend is made on the note's samples, so every voice bends
/// alike), ringing a little past it.
///
/// # Errors
/// `pp` is not a voice of this fight, the chord has no tones in the register, or the voice fails.
pub fn fall_note(ctx: &MusicCtx, pp: &str, f: &Fall) -> Result<(Vec<f64>, f64), MusicError> {
    let (lo, hi) = ctx.voice_of("falling note", pp)?.register();
    let middle = (lo + hi).div_euclid(2);
    let chord = ctx.harmony.chord_at(f.t + 1e-6);
    let mut tones = ctx
        .harmony
        .chord_tones(lo, hi, chord)
        .map_err(|e| MusicError::new("falling note", e.to_string()))?;
    tones.sort_by_key(|&m| ((m - middle).abs(), m));
    let midi = if tones.is_empty() {
        middle
    } else {
        tones[usize::from(f.nth) % tones.len()]
    };
    let fall = (f.land - f.t).max(0.05);
    let play = Play::plain(f64::from(midi), fall, 0.8);
    let (x, level) = player::sounded(ctx, pp, &play, fall + FALL_RING)?;
    Ok((bend_down(&x, fall)?, level))
}

/// `x` bent down [`FALL_BEND`] semitones over its first `fall` seconds, then held there.
///
/// # Errors
/// `x` is empty.
pub fn bend_down(x: &[f64], fall: f64) -> Result<Vec<f64>, MusicError> {
    shape::bend(x, FALL_BEND, 0.0, fall)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Most specials leave the band playing: only an LV3 or a LOW ever takes some of it away, all of it a few times a
    /// match and far apart.
    #[test]
    fn the_band_stops_rarely() {
        let match_of = |force: Force| DiveScore {
            bar: 2.0,
            turns: (1..31)
                .map(|bar| DiveTurn {
                    bar,
                    force,
                    ..DiveTurn::default()
                })
                .collect(),
            ..DiveScore::default()
        };
        for soft in [Force::Nothing, Force::Soft, Force::Plain, Force::Strong] {
            assert!(match_of(soft).walks().iter().all(|w| *w == Walk::PlaysOn), "{soft:?}");
        }
        let hard = match_of(Force::Hard);
        let stops: Vec<f64> = hard.stops().iter().map(|s| s.1 / hard.bar).collect();
        assert_eq!(stops, [1.0, 9.0, 17.0]);
        let thins: Vec<f64> = hard.thins().iter().map(|s| s.1 / hard.bar).collect();
        assert_eq!(thins, [5.0, 13.0, 21.0, 25.0, 29.0]);
        assert_eq!(hard.rests(), hard.stops());
    }

    /// A special that falls out of a silence gets it, for one beat, wherever it is in the match, and it is one of the few
    /// stops there are.
    #[test]
    fn a_hush_is_one_of_the_few_stops() {
        let mut m = DiveScore {
            bar: 2.0,
            turns: (1..31)
                .map(|bar| DiveTurn {
                    bar,
                    force: Force::Hard,
                    ..DiveTurn::default()
                })
                .collect(),
            ..DiveScore::default()
        };
        m.turns[3].hush = Hush::Silent;
        m.turns[4].hush = Hush::Tink;
        m.turns[19].hush = Hush::Tink;
        assert_eq!(m.hushes(), [(7.5, 8.0), (39.5, 40.0)]);
        assert_eq!(m.stops(), [(22.5, 24.0)]);
        assert_eq!(m.rests().len(), STOPS);
        assert_eq!(m.walks()[4], Walk::PlaysOn);
        m.turns[3].force = Force::Strong;
        assert_eq!(m.hushes(), [(9.5, 10.0), (39.5, 40.0)]);
    }
}
