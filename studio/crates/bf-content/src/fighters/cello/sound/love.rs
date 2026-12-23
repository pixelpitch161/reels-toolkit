//! LOVE AT FIRST SHOT as sound: the shepherd's call out of the overture is its love theme, played with all the vibrato the
//! Cello has. The enemy skips to it, and the SMACK cuts it off in the middle. It sings again, higher, and the BONK cuts it
//! off. The third time it only runs: the steps get faster and faster, and there is no blow. They just stop, the enemy is
//! gone over the ropes, and for a whole beat nobody plays. Then it climbs back in, its heart cracks, and PLONK.
//!
//! The call is a reduction of Rossini's (1829), three quick notes and a long one on the tones of the chord.

use bf_core::event::Event;
use bf_sound::music::MusicError;
use bf_sound::synth;
use bf_sound::voice::engine2::play::Technique::{Arco, ColLegno, Harmonic, LeftHandPizz, Pizzicato, SnapPizz, Tremolo};
use bf_sound::voice::engine2::play::Vibrato;

use super::desk::{Desk, dead, first, grow, hard, light, seed_at};
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;
use crate::fighters::horn::sound::boing;
use crate::fighters::shared::slap::{DUR, slap};

/// Beats from the start (the picture's): the skip begins, the slap, the bounce, the post leans away and the enemy is out,
/// it climbs back, its heart cracks three times, and it is on its head.
const SKIPS: f64 = 0.5;
const SLAP: f64 = 2.0;
const BONK: f64 = 4.0;
const RUNS: f64 = 4.9;
const OVER: f64 = 5.75;
const CLIMBS: f64 = 7.0;
const CRACKS: [f64; 3] = [7.52, 7.64, 7.76];
const PLONK: f64 = 8.0;
/// The kiss, when the post is the one in love.
const KISS: f64 = 3.0;
/// The band while the two of them are at it.
const TENDER: f64 = 0.5;

/// The call from `t` on, `up` chord tones higher each time, until something cuts it off at `end`. (Its steps are the 1, the
/// 3 and the 5 of the chord, and so on up.)
fn call(d: &mut Desk, t: f64, up: usize, end: f64, loud: f64) -> Result<(), MusicError> {
    let s = d.scale(t, 48)?;
    let tone = |i: usize| s.at([1, 3, 5][(i + up) % 3] + 7 * ((i + up) / 3));
    let long = (end - t - d.beat).max(0.5 * d.beat);
    for (at, i, secs) in [
        (0.0, 1, 0.33),
        (0.33, 0, 0.33),
        (0.67, 1, 0.33),
        (1.0, 2, long / d.beat),
    ] {
        let from = t + at * d.beat;
        if from > end - 0.05 {
            break;
        }
        let mut p = light(Arco, tone(i), secs * d.beat, 0.85);
        p.vibrato = Some(Vibrato {
            cents: 34.0,
            hz: 5.6,
            wait: 0.0,
        });
        let x = d.cello(&grow(p.clone(), 0.55, 1.0), secs * d.beat + 0.25)?;
        d.own_until(x, from, loud, end);
        // the shepherd far away answers an octave up
        p.midi += 12.0;
        let x = d.cello(&grow(p, 0.3, 0.8), secs * d.beat + 0.25)?;
        d.beside_until(x, from, 0.24 * loud, -d.pan, end);
    }
    Ok(())
}

/// The arrow with the heart on its point is off, and a heart opens: in the enemy, or in the post.
fn falls_in_love(d: &mut Desk, t: f64) -> Result<(), MusicError> {
    let s = d.scale(t, 36)?;
    d.fx(body::cork(seed_at(t)), t, 0.4);
    for (j, n) in [3, 4].into_iter().enumerate() {
        let p = grow(light(Harmonic(n), s.at(1), 0.6 * d.beat, 0.8), 0.2, 0.9);
        let x = d.cello(&p, 0.6 * d.beat + 0.2)?;
        d.beside(x, t + 0.08 * j as f64, 0.13, -d.pan);
    }
    Ok(())
}

/// The move that began with `e`; `of` is what came of it, `until` when the next thing begins.
pub(super) fn play(d: &mut Desk, e: &Event, of: &[&Event], until: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let t0 = e.f(3);
    let at = |b: f64| t0 + b * beat;
    let end = first(of, "cea_end").map_or(until, |e| e.t).min(until).min(d.t_ko);
    d.rest(t0 - 0.05, end.max(t0) + 0.2);
    // from the hip
    let s = d.scale(t0, 48)?;
    let x = d.cello(&hard(Pizzicato, s.at(5) - 12.0, 0.4), 0.7)?;
    d.own(x, t0, 0.42);
    d.fx(body::cork(seed_at(t0)), t0, 0.22);
    d.fx(
        synth::whoosh((e.f(9) - t0).max(0.1), 900.0, 5000.0, true, seed_at(t0)),
        t0,
        0.2,
    );
    if let Some(kiss) = first(of, "cea_kiss") {
        return kissed(d, t0, kiss, end);
    }
    let Some(heart) = first(of, "cea_heart") else {
        return Ok(());
    };
    falls_in_love(d, heart.t)?;
    let blow = |n: i64| of.iter().find(|e| e.kind == "cea_hit" && e.i(3) == n).map(|e| e.t);
    // it skips to its love, and is slapped away
    let slapped = blow(0);
    let stop = slapped.unwrap_or(end).min(end);
    call(d, at(SKIPS), 0, stop, 0.4)?;
    skips(d, at(SKIPS), stop, 0.5)?;
    d.dip_slow(at(SKIPS), stop, TENDER, 0.3 * beat, 0.01);
    let Some(t) = slapped else {
        return Ok(());
    };
    smack(d, t)?;
    // a longer run, a note higher, and it bounces off
    let bounced = blow(1);
    let stop = bounced.unwrap_or(end).min(end);
    call(d, at(SLAP + 0.5), 1, stop, 0.45)?;
    skips(d, at(SLAP + 0.5), stop, 0.5)?;
    d.dip_slow(at(SLAP + 0.5), stop, TENDER, 0.2 * beat, 0.01);
    let Some(t) = bounced else {
        return Ok(());
    };
    bonk(d, t)?;
    // the longest run of all; and the post is not there
    let out = first(of, "cea_out")
        .map_or(at(OVER), |e| e.t.max(at(OVER) - 0.1))
        .min(end);
    runs(d, at(RUNS), out)?;
    d.dip_slow(at(BONK + 0.5), out, TENDER, 0.2 * beat, 0.01);
    if end <= out + 1e-6 {
        return Ok(());
    }
    let x = synth::whoosh((0.7 * beat).max(0.2), 400.0, 3000.0, false, seed_at(out));
    d.fx_across(x, out, 0.36, 0.0, 0.7);
    let back = at(CLIMBS).min(end);
    d.dip(out + 0.25 * beat, back, 0.0);
    // (somewhere behind the front row)
    if at(6.5) < end {
        d.fx_at(reed::whump(seed_at(out)), at(6.5), 0.09, 0.7);
    }
    climbs(d, t0, end)?;
    match first(of, "cea_plonk") {
        Some(e) => plonk(d, e.t),
        None => Ok(()),
    }
}

/// Its feet, a small step on every half beat.
fn skips(d: &mut Desk, from: f64, end: f64, step: f64) -> Result<(), MusicError> {
    for j in 0..8 {
        let t = from + (0.25 + j as f64 * step) * d.beat;
        if t > end - 0.1 * d.beat {
            break;
        }
        d.fx_at(body::wood(67.0 + f64::from(j % 2) * 5.0), t, 0.16, -d.pan);
    }
    Ok(())
}

/// SMACK.
fn smack(d: &mut Desk, t: f64) -> Result<(), MusicError> {
    let r = d.scale(t, 36)?.at(1);
    d.fx(slap(synth::mtof(r + 12.0), 1.0, DUR), t, 0.95);
    d.fx(synth::clap(), t, 0.85);
    d.fx(body::boom(0.2, 160.0, 70.0, seed_at(t)), t, 0.6);
    let x = d.cello(&hard(SnapPizz, r, 0.5), 0.9)?;
    d.own(x, t, 0.9);
    Ok(())
}

/// BONK, and the post trembles.
fn bonk(d: &mut Desk, t: f64) -> Result<(), MusicError> {
    let r = d.scale(t, 36)?.at(1);
    let x = d.cello(&hard(ColLegno, r, 0.5), 0.8)?;
    d.own(x, t, 0.95);
    let x = d.cello(&hard(SnapPizz, r, 0.5), 0.8)?;
    d.beside(x, t, 0.35, d.pan);
    d.fx(boing(seed_at(t)), t + 0.02, 0.8);
    d.fx(body::wood(43.0), t, 0.8);
    d.fx(body::boom(0.3, 140.0, 55.0, seed_at(t)), t, 0.95);
    Ok(())
}

/// Steps, faster and faster, and under them a string that wants it too. It just stops.
fn runs(d: &mut Desk, from: f64, out: f64) -> Result<(), MusicError> {
    let secs = out - from;
    if secs < 0.1 {
        return Ok(());
    }
    let s = d.scale(from, 36)?;
    let (mut u, mut step, mut j) = (0.0, 0.2, 0);
    while u < 1.0 {
        let x = d.cello(&dead(light(ColLegno, s.at(5) + 12.0, 0.06, 0.9)), 0.15)?;
        d.own(x, from + u * secs, 0.2 + 0.25 * u);
        d.fx(body::wood(62.0 + 12.0 * u), from + u * secs, 0.14 + 0.2 * u);
        u += step;
        step = (step * 0.84_f64).max(0.05);
        j += 1;
        if j > 40 {
            break;
        }
    }
    for (m, loud) in [(s.at(5), 0.24), (s.at(5) + 12.0, 0.13)] {
        let x = d.cello(&grow(light(Tremolo, m, secs, 1.0), 0.15, 1.3), secs + 0.1)?;
        d.beside_until(x, from, loud, d.pan, out);
    }
    Ok(())
}

/// Very small, over the ropes, two scrapes; and its big heart cracks.
fn climbs(d: &mut Desk, t0: f64, end: f64) -> Result<(), MusicError> {
    let at = |b: f64, beat: f64| t0 + b * beat;
    let beat = d.beat;
    let s = d.scale(at(CLIMBS, beat), 48)?;
    for (j, step) in [1, 2].into_iter().enumerate() {
        let t = at(CLIMBS + 0.25 * j as f64, beat);
        if t < end {
            let x = d.cello(&light(LeftHandPizz, s.at(step), 0.2, 0.7), 0.5)?;
            d.own(x, t, 0.22);
            d.fx_at(body::creak(0.12, 20.0, 40.0, 700.0, seed_at(t)), t, 0.1, -d.pan);
        }
    }
    // the band waits for it, and everybody hears the heart crack
    let from = at(CRACKS[0], beat);
    d.dip(at(CLIMBS, beat), (from - 0.02).min(end), 0.25);
    if from < end {
        d.dip(from - 0.02, at(PLONK, beat).min(end), 0.1);
    }
    for (j, b) in CRACKS.into_iter().enumerate() {
        let t = at(b, beat);
        if t < end {
            let x = body::cracks(0.07, 2 + j, seed_at(t));
            d.fx_at(x, t, 0.3 + 0.1 * j as f64, -d.pan);
        }
    }
    Ok(())
}

/// PLONK: the heart is on its head, and is many small ones.
fn plonk(d: &mut Desk, t: f64) -> Result<(), MusicError> {
    let s = d.scale(t, 36)?;
    let x = d.cello(&hard(SnapPizz, s.at(1), 0.8), 1.4)?;
    d.own(x, t, 1.0);
    let x = d.cello(&dead(hard(ColLegno, s.at(8), 0.2)), 0.3)?;
    d.beside(x, t, 0.28, d.pan);
    d.fx(body::boom(0.35, 120.0, 45.0, seed_at(t)), t, 1.0);
    d.fx(reed::whump(seed_at(t)), t, 0.6);
    for (j, step) in [10, 12, 15].into_iter().enumerate() {
        let x = d.cello(&light(LeftHandPizz, s.at(step), 0.15, 0.6), 0.4)?;
        d.beside(x, t + 0.17 + 0.05 * j as f64, 0.1, -d.pan);
    }
    Ok(())
}

/// The post is the one in love: it leans over, and its lips are quick.
fn kissed(d: &mut Desk, t0: f64, kiss: &Event, end: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let when = kiss.f(4);
    falls_in_love(d, kiss.t)?;
    let stop = when.min(end);
    call(d, t0 + beat, 0, stop - 0.25 * beat, 0.4)?;
    d.dip_slow(t0 + SKIPS * beat, stop - 0.25 * beat, TENDER, 0.3 * beat, 0.01);
    d.dip(stop - 0.25 * beat, stop, 0.1);
    if when > end + 1e-6 || t0 + KISS * beat > end + 0.05 {
        return Ok(());
    }
    // mwah: a cork drawn backwards into a cork
    let into = body::reversed(body::cork(seed_at(when)));
    let secs = into.len() as f64 / bf_sound::SRF;
    d.fx(into, when - secs, 0.5);
    d.fx(body::cork(seed_at(when) + 1), when, 0.55);
    if kiss.i(3) == 2 {
        // (nobody is there)
        return Ok(());
    }
    d.fx(reed::whump(seed_at(when)), when, 0.5);
    let s = d.scale(when, 48)?;
    let x = d.cello(&dead(hard(Pizzicato, s.at(1), 0.2)), 0.35)?;
    d.own(x, when, 0.6);
    for (j, step) in [3, 5].into_iter().enumerate() {
        let t = when + (0.5 + 0.33 * j as f64) * beat;
        let x = d.cello(&light(Arco, s.at(step), 0.3 * beat, 0.6), 0.5)?;
        d.own_until(x, t, 0.22, end);
    }
    Ok(())
}
