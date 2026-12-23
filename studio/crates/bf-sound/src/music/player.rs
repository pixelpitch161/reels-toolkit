//! The player of Composer 2: one player for every written fighter. It plays a written part
//! ([`super::written::WrittenPart`]) through the fighter's instrument onto the fighter's bus, note after note in the
//! part's order, so a slur knows the note before it and a one-voice instrument ends a note as the next begins.
//!
//! - **Levels.** Every note is brought to the level of the instrument's plain note ([`note_level`]), measured as
//!   it sounds, so a growl, a muted note, a low note and a high one are all as loud as a plain one; the note's
//!   place in the level window is then its [`WrittenNote::db`] alone. After the fight's notes are on their buses, a slow leveller
//!   ([`level_buses`]) holds whatever still stands more than [`OVER`] dB over the fighter's usual level, special-move
//!   sounds on the fighter's bus included.
//! - **What carries over from the fight.** A fighter's tone still thins and roughens as its health drops (its
//!   `colour` at the note's time; the leader's and the trailer's level change does not carry over), OUT OF TUNE
//!   still detunes the notes that sound while it lasts, and a move that overrides the fighter's line still does: a
//!   written note inside the override's window takes the override's pitch.
//!
//! Nothing here runs under Classic: [`MusicCtx::written`] is `None` there.

use std::sync::Arc;

use bf_core::dmath;

use super::bar::StrikeNote;
use super::shape::slowed;
use super::written::WrittenNote;
use super::{ColourArgs, LineOverride, MusicCtx, MusicError};
use crate::mix::{Mix, Sig};
use crate::traits::{Played, Sound};
use crate::voice::engine2::play::Play;
use crate::{SR, SRF};

/// A written tune note's place on its fighter's bus, before the bus's gain ([`Sound::written_gain`]'s default).
pub const TUNE_GAIN: f64 = 0.36;
/// The strength of the plain note every way of playing is brought to the level of.
pub const PLAIN: f64 = 0.75;
/// The most a note is brought up or down to the plain note's level, dB ([`note_level`]). (12 until the style
/// guides, whose rhythms put a guitar's pinch harmonic on pitches where it wants up to 17, and a choked note and a
/// slapped bass string up to 16.)
pub const REACH: f64 = 18.0;
/// A note that wants this much or more to reach the plain note's level is blown harder first ([`sounded`]), dB.
pub const BLOW: f64 = 12.0;
/// The longest and the shortest stretch a note's level is measured over, seconds.
const LONGEST: f64 = 0.3;
const SHORTEST: f64 = 0.05;
/// The strength a note that will not speak at its own is blown at ([`sounded`]).
const FIRM: f64 = 0.95;
/// How far over a fighter's usual level its bus may stand, dB.
pub const OVER: f64 = 3.0;
/// The victory solo's level over the fight's tune notes, as a factor (the solo stands alone over a lighter band).
pub const SOLO: f64 = 1.2;
/// Under this pitch a note keeps its fundamental as its tone thins (a bass line's `colour`).
const LOW: f64 = 55.0;

/// The leveller's blocks and steps, seconds.
const BLOCK: f64 = 0.4;
const HOP: f64 = 0.05;
const ATTACK: f64 = 0.15;
const RELEASE: f64 = 0.6;

/// How loud a note is to the ear that follows a part: its loudest stretch of `span` seconds (the whole note if it
/// is shorter), RMS. A note that swells counts at its top, a plucked one at its attack.
pub fn loudest(x: &[f64], span: f64) -> f64 {
    let w = ((span.clamp(SHORTEST, LONGEST) * SRF) as usize).min(x.len());
    if w == 0 {
        return 0.0;
    }
    let mut sum: f64 = x[..w].iter().map(|v| v * v).sum();
    let mut most = sum;
    for i in w..x.len() {
        sum += x[i] * x[i] - x[i - w] * x[i - w];
        most = most.max(sum);
    }
    (most.max(0.0) / w as f64).sqrt()
}

/// The poles of the ear's weighting that matter between a dull tone and a bright one, Hz (the A curve's).
const EAR: [f64; 2] = [107.7, 737.9];

/// How bright the note `x` is to the ear: its loudest stretch of `span` seconds as the ear weighs it (the lows
/// turned down as the A curve turns them) over the same as it stands. A sine low on the keyboard is far under a saw
/// on the same note.
pub fn brightness(x: &[f64], span: f64) -> f64 {
    let mut y = x.to_vec();
    for pole in EAR {
        let a = 1.0 / (1.0 + 2.0 * dmath::PI * pole / SRF);
        let (mut before, mut out) = (0.0, 0.0);
        for v in &mut y {
            out = a * (out + *v - before);
            before = *v;
            *v = out;
        }
    }
    let plain = loudest(x, span);
    if plain > 0.0 { loudest(&y, span) / plain } else { 1.0 }
}

/// The factor that brings the note `x` (the voice `name`'s, played as `play`) to the level of the voice's plain
/// note: the note in the middle of its register at [`PLAIN`], [`LONGEST`] s long, as [`MusicCtx::note_played`]
/// plays it. Every note is measured as it sounds ([`loudest`], over its held length), so a growl, a muted note, a
/// low note and a high one all come out as loud as the plain one; the factor is at most [`REACH`] dB either way,
/// and 1 for a silent note. The plain note's level is measured once per voice and kept for the build.
///
/// # Errors
/// `name` is not a voice of this fight, or a voice panicked earlier.
pub fn note_level(ctx: &MusicCtx, name: &str, play: &Play, x: &[f64]) -> Result<f64, MusicError> {
    const H: &str = "note_level";
    let kept = ctx.lock()?.plain.get(name).copied();
    let reference = match kept {
        Some(r) => r,
        None => {
            let (lo, hi) = ctx.voice_of(H, name)?.register();
            let plain = Play::plain(f64::from((lo + hi).div_euclid(2)), LONGEST, PLAIN);
            let r = loudest(&ctx.note_played(name, &plain, LONGEST + 0.3)?, LONGEST);
            ctx.lock()?.plain.insert(name.to_string(), r);
            r
        }
    };
    let this = loudest(x, play.dur);
    let most = dmath::pow(10.0, REACH / 20.0);
    Ok(
        if reference.is_finite() && this.is_finite() && reference > 0.0 && this > 0.0 {
            (reference / this).clamp(1.0 / most, most)
        } else {
            1.0
        },
    )
}

/// The note `play` as a written part's player sounds it in the voice `name`, and the factor that brings it to the
/// plain note's level ([`note_level`]). A note too short to speak at its strength (its factor [`BLOW`] dB or more:
/// a grace note on a slow reed, a low flute's) is blown harder, as a player blows it: the same note at [`FIRM`].
///
/// # Errors
/// As [`MusicCtx::note_played`] and [`note_level`].
pub fn sounded(ctx: &MusicCtx, name: &str, play: &Play, cap: f64) -> Result<(Arc<[f64]>, f64), MusicError> {
    let x = ctx.note_played(name, play, cap)?;
    let level = note_level(ctx, name, play, &x)?;
    if level < dmath::pow(10.0, BLOW / 20.0) || play.vel >= FIRM {
        return Ok((x, level));
    }
    let firm = Play {
        vel: FIRM,
        ..play.clone()
    };
    let x = ctx.note_played(name, &firm, cap)?;
    let level = note_level(ctx, name, &firm, &x)?;
    Ok((x, level))
}

/// The written note `play` (at `t`, ringing `cap` seconds at most) as the part of `s` sounds it, and the factor that
/// levels it: the part's own sound for a written note where it has one ([`Sound::written_note`]), levelled as any
/// note; a part that keeps its voice's own levels (`own_levels`: a drum's strokes) as its voice plays it, at 1;
/// else [`sounded`].
///
/// # Errors
/// As [`sounded`] and the part's own notes.
pub fn part_note(
    ctx: &MusicCtx,
    s: &dyn Sound,
    play: &Play,
    cap: f64,
    t: f64,
    own_levels: bool,
) -> Result<(Arc<[f64]>, f64), MusicError> {
    let pp = &ctx.cfg[s.k()].pp;
    match s.written_note(ctx, play, cap, t) {
        Some(x) => {
            let x = x?;
            let level = note_level(ctx, pp, play, &x)? * s.written_lift(ctx, play, cap, t, &x)?;
            Ok((x, level))
        }
        None if own_levels => Ok((ctx.note_played(pp, play, cap)?, 1.0)),
        None => sounded(ctx, pp, play, cap),
    }
}

/// The pitch a line override gives at `t`, if `t` is inside one of the windows and the override sounds there.
fn override_at(windows: &[LineOverride], t: f64, beat: f64) -> Option<i32> {
    for w in windows {
        if w.t0 - 1e-6 <= t && t < w.t1 {
            let mut cur = None;
            for &(bt, m, _) in &w.notes {
                if w.tz + bt * beat <= t + 1e-6 {
                    cur = m;
                }
            }
            if cur.is_some() {
                return cur;
            }
        }
    }
    None
}

/// Plays `notes` in fighter `s`'s voice onto `bus`. In the fight, a note takes what the fight does to it (a line
/// override's pitch, OUT OF TUNE, the tone of the fighter's health); the solo plays as written.
#[allow(clippy::too_many_arguments)]
fn play_part(
    ctx: &MusicCtx,
    s: &dyn Sound,
    notes: &[WrittenNote],
    bus: &str,
    pan: f64,
    gain: f64,
    fight: bool,
    own_levels: bool,
    mix: &mut Mix,
) -> Played {
    let name = s.name(ctx);
    let one = ctx.one_voice(name);
    let windows = if fight { ctx.line_overrides(name)? } else { Vec::new() };
    let beat = ctx.show.grid.beat;
    // a Voice Engine 2 voice plays any pitch; the others (the synth, the decks, the drums) only whole keys, so a note
    // a part of a semitone flat is the key's own, slowed down
    let between_keys = ctx.engine2_of(&ctx.cfg[s.k()].pp).is_some();
    for n in notes {
        let mut play = n.play.clone();
        let mut flat = 0.0;
        if fight {
            if let Some(m) = override_at(&windows, n.t, beat) {
                // the override's note, as the part would play it there
                let moved = f64::from(m) - play.midi;
                play.midi = f64::from(m);
                play.slur_from = play.slur_from.map(|f| f + moved);
            }
            // OUT OF TUNE: flat by up to a quarter-tone, in twentieths of its depth so equal notes stay equal
            flat = 0.5 * (s.detune(ctx, n.t)? * 20.0).round() / 20.0;
            if flat > 0.0 && between_keys {
                play.midi -= flat;
                play.slur_from = play.slur_from.map(|f| f - flat);
            }
        }
        let (mut x, level) = part_note(ctx, s, &play, n.cap, n.t, own_levels)?;
        if flat > 0.0 && !between_keys && !x.is_empty() {
            x = slowed(&x, flat)?.into();
        }
        let sig = if fight {
            let args = ColourArgs {
                low: play.midi < LOW,
                ..s.colour_args()
            };
            s.colour(ctx, &x, n.t, 1.0, &args)?.0
        } else {
            x.to_vec()
        };
        let g = gain * level * dmath::pow(10.0, n.db / 20.0);
        mix.note(bus, &Sig::Mono(sig), n.t, g, pan, one);
    }
    Ok(())
}

/// Plays every written fighter's part from FIGHT! to the K.O. onto its bus. The score calls it after the fighters'
/// own parts (their special-move sounds and effects) and before the buses settle.
///
/// # Errors
/// As [`MusicCtx::note_played`] and [`Sound::colour`].
pub fn play_written(ctx: &MusicCtx, sounds: [&dyn Sound; 2], mix: &mut Mix) -> Played {
    let Some(written) = &ctx.written else {
        return Ok(());
    };
    for s in sounds {
        if let Some(part) = written.parts.get(s.name(ctx)) {
            play_part(
                ctx,
                s,
                &part.notes,
                &s.bus(ctx),
                s.written_pan(),
                s.written_gain(),
                true,
                part.own_levels,
                mix,
            )?;
        }
    }
    Ok(())
}

/// Plays the winner's written victory solo onto the solo bus, up to the reassemble. Nothing for a winner the
/// composer did not write, or one that plays its own ([`Sound::own_solo`]).
///
/// # Errors
/// As [`MusicCtx::note_played`].
pub fn play_solo(ctx: &MusicCtx, winner: &dyn Sound, mix: &mut Mix) -> Played {
    if winner.own_solo(ctx) {
        return Ok(());
    }
    play_solo_on(ctx, winner, "solo", 0.0, mix)
}

/// Plays `s`'s written victory solo onto `bus` at `pan`, up to the reassemble, as [`play_solo`] plays the winner's
/// onto the solo bus (a Stage Dive's winning side plays its victory each instrument on its own bus). Nothing for a
/// part the composer wrote no solo for.
///
/// # Errors
/// As [`MusicCtx::note_played`].
pub fn play_solo_on(ctx: &MusicCtx, s: &dyn Sound, bus: &str, pan: f64, mix: &mut Mix) -> Played {
    let Some(part) = ctx.written.as_ref().and_then(|w| w.parts.get(s.name(ctx))) else {
        return Ok(());
    };
    let end = ctx.show.grid.t_reassemble - 0.05;
    let notes: Vec<WrittenNote> = part.solo.iter().filter(|n| n.t <= end).cloned().collect();
    play_part(
        ctx,
        s,
        &notes,
        bus,
        pan,
        s.written_gain() * SOLO,
        false,
        part.own_levels,
        mix,
    )
}

/// Plays what fighter `s` strikes at the blows of a Bar Fight onto `bus`, as written: no line override, no detuning
/// and no thinning of a tired fighter reaches a strike.
///
/// # Errors
/// As [`MusicCtx::note_played`].
pub fn play_strikes(ctx: &MusicCtx, s: &dyn Sound, notes: &[StrikeNote], bus: &str, mix: &mut Mix) -> Played {
    let own_levels = ctx
        .written
        .as_ref()
        .and_then(|w| w.parts.get(s.name(ctx)))
        .is_some_and(|p| p.own_levels);
    for n in notes {
        let pan = (s.written_pan() + n.pan).clamp(-1.0, 1.0);
        let note = std::slice::from_ref(&n.note);
        play_part(ctx, s, note, bus, pan, s.written_gain(), false, own_levels, mix)?;
    }
    Ok(())
}

/// Plays `notes` in the voice `pp` of the instrument `name` (a Stage Dive's instrument beyond the pair, which has no
/// part of its own) onto the bus `at.0` at pan `at.1` and gain `at.2`: each note levelled as [`sounded`] levels it
/// (at its voice's own level when `own_levels`: a drum's strokes), at its `db`, one note at a time where `name` sounds
/// one at a time. Played as written: nothing of the fight's treatment (no line override, no detune, no health's
/// tone, which a Stage Dive has none of).
///
/// # Errors
/// As [`sounded`].
pub fn play_voice(
    ctx: &MusicCtx,
    name: &str,
    pp: &str,
    notes: &[WrittenNote],
    at: (&str, f64, f64),
    own_levels: bool,
    mix: &mut Mix,
) -> Played {
    let (bus, pan, gain) = at;
    let one = ctx.one_voice(name);
    for n in notes {
        let (x, level) = if own_levels {
            (ctx.note_played(pp, &n.play, n.cap)?, 1.0)
        } else {
            sounded(ctx, pp, &n.play, n.cap)?
        };
        let g = gain * level * dmath::pow(10.0, n.db / 20.0);
        mix.note(bus, &Sig::Mono(x.to_vec()), n.t, g, pan, one);
    }
    Ok(())
}

/// The safety net of the level window: on each written fighter's bus, from FIGHT! to the K.O., whatever stands more
/// than [`OVER`] dB over the bus's usual level is turned down to it, slowly (see [`level`]). The score calls it
/// when everything the fight puts on the fighters' buses is there and settled.
pub fn level_buses(ctx: &MusicCtx, sounds: [&dyn Sound; 2], mix: &mut Mix) {
    let Some(written) = &ctx.written else { return };
    let (t0, t1) = (ctx.show.grid.t_fight, ctx.show.t_ko);
    for s in sounds {
        let bus = s.bus(ctx);
        if written.parts.contains_key(s.name(ctx)) && mix.bus(&bus).is_some() {
            level(mix.bus_mut(&bus), t0, t1);
        }
    }
}

/// The leveller: the bus's level in [`BLOCK`]-second blocks every [`HOP`] seconds from `t0` to `t1`; its usual level
/// is the median of the blocks that sound; a block more than [`OVER`] dB over it is turned down to that, the gain
/// falling over [`ATTACK`] seconds and coming back over [`RELEASE`]. A bus that never stands over is left exactly
/// as it is. Returns the lowest gain it applied (1 where it changed nothing).
pub fn level(bus: &mut [[f64; 2]], t0: f64, t1: f64) -> f64 {
    let (hop, half) = ((HOP * SRF) as usize, (BLOCK * SRF / 2.0) as usize);
    let i0 = ((t0.max(0.0) * SRF) as usize).min(bus.len());
    // a second past the end: the last notes ring out under the gain they started with
    let i1 = (((t1 + 1.0).max(0.0) * SRF) as usize).min(bus.len());
    if i1 <= i0 + hop {
        return 1.0;
    }
    // the power, summed up, so every block's level is two look-ups
    let (a, z) = (i0.saturating_sub(half), (i1 + half).min(bus.len()));
    let mut sums = Vec::with_capacity(z - a + 1);
    let mut total = 0.0;
    sums.push(0.0);
    for f in &bus[a..z] {
        total += (f[0] * f[0] + f[1] * f[1]) / 2.0;
        sums.push(total);
    }
    let hops = (i1 - i0) / hop + 1;
    let levels: Vec<f64> = (0..hops)
        .map(|h| {
            let c = i0 + h * hop;
            let (lo, hi) = (c.saturating_sub(half).max(a), (c + half).min(z));
            ((sums[hi - a] - sums[lo - a]) / (hi - lo).max(1) as f64)
                .max(0.0)
                .sqrt()
        })
        .collect();
    let mut sounding: Vec<f64> = levels.iter().copied().filter(|l| *l > 1e-5).collect();
    if sounding.is_empty() {
        return 1.0;
    }
    sounding.sort_by(f64::total_cmp);
    let top = sounding[sounding.len() / 2] * dmath::pow(10.0, OVER / 20.0);
    if levels.iter().all(|l| *l <= top) {
        return 1.0;
    }
    let (down, up) = (1.0 - dmath::exp(-HOP / ATTACK), 1.0 - dmath::exp(-HOP / RELEASE));
    let mut g = 1.0f64;
    let mut gains: Vec<f64> = levels
        .iter()
        .map(|l| {
            let want = if *l > top { top / l } else { 1.0 };
            g += (want - g) * if want < g { down } else { up };
            g
        })
        .collect();
    // back to the bus's own level by the end of the span
    let tail = ((0.3 / HOP) as usize).min(gains.len());
    let n = gains.len();
    for (j, g) in gains[n - tail..].iter_mut().enumerate() {
        let k = (j + 1) as f64 / tail as f64;
        *g += (1.0 - *g) * k;
    }
    let lowest = gains.iter().copied().fold(1.0, f64::min);
    for (i, f) in bus[i0..i1].iter_mut().enumerate() {
        let (h, r) = (i / hop, (i % hop) as f64 / hop as f64);
        let g = gains[h.min(n - 1)] * (1.0 - r) + gains[(h + 1).min(n - 1)] * r;
        f[0] *= g;
        f[1] *= g;
    }
    lowest
}

/// A bus's level over a span of seconds, as the leveller hears it (both channels' power, averaged).
pub fn bus_level(bus: &[[f64; 2]], t0: f64, t1: f64) -> f64 {
    let (a, z) = (
        ((t0 * SRF) as usize).min(bus.len()),
        ((t1 * SRF) as usize).min(bus.len()),
    );
    if z <= a {
        return 0.0;
    }
    let power: f64 = bus[a..z].iter().map(|f| (f[0] * f[0] + f[1] * f[1]) / 2.0).sum();
    (power / (z - a) as f64).sqrt()
}

const _: () = assert!(SR == 48000);

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use bf_core::recording::Array;

    use super::*;

    #[test]
    fn a_low_sine_is_duller_to_the_ear_than_a_high_one() {
        let tone = |hz: f64| -> Vec<f64> {
            (0..(0.3 * SRF) as usize)
                .map(|i| dmath::sin(2.0 * dmath::PI * hz * i as f64 / SRF))
                .collect()
        };
        let (low, high) = (brightness(&tone(200.0), 0.3), brightness(&tone(1600.0), 0.3));
        assert!(low < 0.5 * high, "{low} against {high}");
        assert!(high > 0.8 && high <= 1.0, "{high}");
        assert!((brightness(&[0.0; 100], 0.1) - 1.0).abs() < 1e-12);
    }
    use crate::music::testkit::{context, episode};
    use crate::music::written::{NoteKind, Written, WrittenPart};
    use crate::traits::BaseSound;

    fn note(t: f64, midi: f64, dur: f64, vel: f64, db: f64) -> WrittenNote {
        WrittenNote {
            t,
            play: Play::plain(midi, dur, vel),
            cap: dur + 0.25,
            db,
            kind: NoteKind::Tune,
            showy: false,
        }
    }

    fn written(name: &str, notes: Vec<WrittenNote>, solo: Vec<WrittenNote>) -> Written {
        Written {
            parts: BTreeMap::from([(
                name.to_string(),
                WrittenPart {
                    notes,
                    solo,
                    own_levels: false,
                },
            )]),
            ..Written::default()
        }
    }

    #[test]
    fn a_part_plays_the_same_twice_and_only_the_written_fighter() {
        let ep = episode();
        let t = ep.show.grid.t_fight + 1.0;
        let build = || {
            let (mut ctx, voices) = context(&ep);
            ctx.written = Some(written(
                "FLUTE",
                vec![note(t, 67.0, 0.2, 0.75, 0.0), note(t + 0.3, 69.0, 0.2, 0.9, 1.5)],
                Vec::new(),
            ));
            let mut mix = Mix::new(ep.show.grid.dur);
            let (a, b) = (BaseSound { k: 0 }, BaseSound { k: 1 });
            play_written(&ctx, [&a, &b], &mut mix).unwrap();
            mix.settle();
            assert!(voices[1].calls().is_empty(), "the TROMBONE is not written");
            assert!(ctx.writes("FLUTE") && !ctx.writes("TROMBONE"));
            mix
        };
        let (one, two) = (build(), build());
        assert_eq!(one.bus_names(), ["flute"]);
        assert_eq!(one.bus("flute"), two.bus("flute"));
        let bus = one.bus("flute").unwrap();
        // both notes sound, the second 1.5 dB over the first: the strength is levelled out, the level is `db`
        let (l1, l2) = (bus_level(bus, t + 0.02, t + 0.18), bus_level(bus, t + 0.32, t + 0.48));
        assert!(l1 > 1e-3);
        assert!(
            (20.0 * dmath::log10(l2 / l1) - 1.5).abs() < 0.3,
            "{}",
            20.0 * dmath::log10(l2 / l1)
        );
        // to its own side
        let (l, r): (f64, f64) = bus[((t + 0.1) * SRF) as usize..][..2000]
            .iter()
            .fold((0.0, 0.0), |(l, r), f| (l + f[0].abs(), r + f[1].abs()));
        assert!(l > r);
    }

    #[test]
    fn nothing_plays_without_a_written_score() {
        let ep = episode();
        let (ctx, voices) = context(&ep);
        let mut mix = Mix::new(ep.show.grid.dur);
        let (a, b) = (BaseSound { k: 0 }, BaseSound { k: 1 });
        play_written(&ctx, [&a, &b], &mut mix).unwrap();
        play_solo(&ctx, &b, &mut mix).unwrap();
        level_buses(&ctx, [&a, &b], &mut mix);
        assert!(mix.bus_names().is_empty() && voices.iter().all(|v| v.calls().is_empty()));
    }

    #[test]
    fn every_note_is_brought_to_the_plain_notes_level() {
        let ep = episode();
        let (ctx, _) = context(&ep);
        let (lo, hi) = ctx.voice_of("test", "FLUTE").unwrap().register();
        let plain = Play::plain(f64::from((lo + hi).div_euclid(2)), 0.3, PLAIN);
        let x = ctx.note_played("FLUTE", &plain, 0.6).unwrap();
        assert!((note_level(&ctx, "FLUTE", &plain, &x).unwrap() - 1.0).abs() < 1e-9);
        // a note 6 dB quieter comes up twice, whatever its pitch and its length say
        let half: Vec<f64> = x.iter().map(|v| v / 2.0).collect();
        let other = Play::plain(72.0, 0.2, 0.4);
        assert!((note_level(&ctx, "FLUTE", &other, &half).unwrap() - 2.0).abs() < 0.2);
        // at most REACH dB, and a silent note is left alone
        let faint: Vec<f64> = x.iter().map(|v| v / 100.0).collect();
        let most = dmath::pow(10.0, REACH / 20.0);
        assert!((note_level(&ctx, "FLUTE", &plain, &faint).unwrap() - most).abs() < 1e-9);
        assert_eq!(note_level(&ctx, "FLUTE", &plain, &[0.0; 4000]).unwrap(), 1.0);
        assert!(note_level(&ctx, "KAZOO", &plain, &x).is_err());
        // a swell counts at its top: its loudest stretch, not its mean
        let mut swell = vec![0.01; 20_000];
        swell.extend(std::iter::repeat_n(0.5, 20_000));
        assert!((loudest(&swell, 0.3) - 0.5).abs() < 1e-9);
        assert!((loudest(&swell[..100], 0.3) - 0.01).abs() < 1e-9);
    }

    #[test]
    fn an_override_and_out_of_tune_reach_the_written_notes() {
        let ep = episode();
        let (mut ctx, voices) = context(&ep);
        let t = ep.show.grid.t_fight + 2.0;
        ctx.written = Some(written(
            "TROMBONE",
            vec![note(t, 55.0, 0.2, 0.75, 0.0), note(t + 1.0, 57.0, 0.2, 0.75, 0.0)],
            Vec::new(),
        ));
        // the second note falls inside an override that plays MIDI 50 there
        ctx.line_override(1, t + 0.9, t + 1.5, t + 0.9, &[(0.0, Some(50), 1.0)])
            .unwrap();
        let mut mix = Mix::new(ep.show.grid.dur);
        let (a, b) = (BaseSound { k: 0 }, BaseSound { k: 1 });
        play_written(&ctx, [&a, &b], &mut mix).unwrap();
        let played: Vec<f64> = voices[1].calls().iter().map(|c| c.0).filter(|m| *m != 56.0).collect();
        assert!(
            played.contains(&55.0) && played.contains(&50.0) && !played.contains(&57.0),
            "{played:?}"
        );
    }

    /// OUT OF TUNE is up to a quarter-tone flat for every fighter: a voice that sounds whole notes only (the synth's,
    /// the drums', the decks') plays the written note slowed down, where it went a whole semitone flat.
    #[test]
    fn out_of_tune_is_a_part_of_a_semitone_on_a_voice_of_whole_notes() {
        let ep = episode();
        let t = ep.show.grid.t_fight + 2.0;
        // the TROMBONE is out of tune at a depth of 0.5 all fight
        let mut rec = ep.rec.clone();
        let frames = rec.frames();
        rec.arrays.insert(
            "DET".into(),
            Array::F64 {
                shape: vec![frames, 2, 2],
                data: [0.0, 0.0, 1.0, 0.5].repeat(frames),
            },
        );
        let (base, voices) = context(&ep);
        let mut ctx = MusicCtx::new(&ep.show, &rec, &ep.ff, base.cfg, base.voices.clone(), Vec::new()).unwrap();
        ctx.written = Some(written("TROMBONE", vec![note(t, 67.0, 1.0, 0.75, 0.0)], Vec::new()));
        let mut mix = Mix::new(ep.show.grid.dur);
        play_written(&ctx, [&BaseSound { k: 0 }, &BaseSound { k: 1 }], &mut mix).unwrap();
        mix.settle();
        assert!(voices[1].calls().iter().any(|c| c.0 == 67.0), "{:?}", voices[1].calls());
        // its pitch, from the whole turns of the wave in 0.8 s of it
        let bus = mix.bus("trombone").unwrap();
        let span = &bus[((t + 0.1) * SRF) as usize..][..(0.8 * SRF) as usize];
        let ups: Vec<usize> = (1..span.len())
            .filter(|&i| span[i - 1][0] < 0.0 && span[i][0] >= 0.0)
            .collect();
        let hz = (ups.len() - 1) as f64 * SRF / (ups[ups.len() - 1] - ups[0]) as f64;
        let midi = 69.0 + 12.0 * dmath::log10(hz / 440.0) / dmath::log10(2.0);
        assert!((midi - 66.75).abs() < 0.03, "{midi}");
    }

    #[test]
    fn the_solo_goes_to_the_solo_bus_until_the_reassemble() {
        let ep = episode();
        let (mut ctx, _) = context(&ep);
        let (t, late) = (ep.show.t_solo, ep.show.grid.t_reassemble + 0.2);
        ctx.written = Some(written(
            "TROMBONE",
            Vec::new(),
            vec![note(t, 55.0, 0.3, 0.75, 0.0), note(late, 57.0, 0.3, 0.75, 0.0)],
        ));
        let mut mix = Mix::new(ep.show.grid.dur);
        play_solo(&ctx, &BaseSound { k: 1 }, &mut mix).unwrap();
        mix.settle();
        let bus = mix.bus("solo").unwrap();
        assert!(bus_level(bus, t, t + 0.3) > 1e-3);
        assert_eq!(bus_level(bus, late, late + 0.5), 0.0);
    }

    #[test]
    fn the_leveller_holds_a_burst_and_leaves_the_rest() {
        let tone = |amp: f64, n: usize| -> Vec<[f64; 2]> {
            (0..n)
                .map(|i| {
                    let v = amp * dmath::sin(2.0 * std::f64::consts::PI * 440.0 * i as f64 / SRF);
                    [v, v]
                })
                .collect()
        };
        // 30 s at one level: untouched, sample for sample
        let steady = tone(0.1, 30 * SR);
        let mut bus = steady.clone();
        assert_eq!(level(&mut bus, 2.0, 28.0), 1.0);
        assert_eq!(bus, steady);
        // a burst 9 dB over for two seconds: held to 3 dB over
        let mut bus = steady.clone();
        let over = dmath::pow(10.0, 9.0 / 20.0);
        for f in &mut bus[10 * SR..12 * SR] {
            f[0] *= over;
            f[1] *= over;
        }
        let lowest = level(&mut bus, 2.0, 28.0);
        assert!(lowest < 0.56 && lowest > 0.45, "{lowest}");
        let usual = bus_level(&bus, 5.0, 8.0);
        let burst = 20.0 * dmath::log10(bus_level(&bus, 11.0, 11.9) / usual);
        assert!(burst > 2.0 && burst < 3.3, "{burst} dB over");
        // and back to its own level after it
        assert!((bus_level(&bus, 16.0, 18.0) / usual - 1.0).abs() < 0.01);
        assert_eq!(bus[3 * SR], steady[3 * SR]);
        // outside the span nothing changes
        assert_eq!(bus[..2 * SR], steady[..2 * SR]);
    }
}
