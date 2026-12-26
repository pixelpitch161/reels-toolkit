//! TAKE A BOW as sound: two notes that mean "bow!" without a word (5, 8, louder every time), and then five cellos at once, because the bow
//! that comes is as big as five. The down-bow is loud at once, the up-bow comes out of nothing, as they are on a string;
//! the storm out of the overture runs in both.
//!
//! The last stroke begins like the others, and there the whole joke lies: it passes over the enemy's head, and the sound
//! is cut off with it. Nothing, for nearly two beats, in which only the enemy says something, proud, in its own voice.
//! WHACK.
//!
//! The storm is a reduction of Rossini's (1829): the tones of the chord, each with its neighbour under it, as fast as
//! they go.

use bf_core::event::Event;
use bf_core::py::round_nd;
use bf_sound::music::{MusicError, hiss};
use bf_sound::synth;
use bf_sound::voice::engine2::play::Play;
use bf_sound::voice::engine2::play::Technique::{Arco, ColLegno, LeftHandPizz, Martele, SnapPizz, Spiccato};

use super::desk::{Desk, dead, first, grow, hard, light, seed_at, upto};
use super::shot::uh_oh;
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;

/// Beats from the start: the first call to bow, the first stroke; a stroke is one beat, and there is one every other beat.
const CALL: f64 = 2.0;
const STROKE: f64 = 3.0;
/// The part of a beat after which the last stroke is over the enemy's head: it stops there.
const PASSES: f64 = 0.25;
/// The last blow, beats after the stroke that did not hit.
const WHACK: f64 = 2.0;
/// The band under the lesson.
const LESSON: f64 = 0.45;

/// The call to bow: 5, 8, the `i`th time.
fn call(d: &mut Desk, t: f64, i: usize) -> Result<(), MusicError> {
    let s = d.scale(t, 36)?;
    let loud = [0.55, 0.68, 0.82, 0.95][i.min(3)];
    for (j, step) in [5, 8].into_iter().enumerate() {
        let at = t + 0.5 * d.beat * j as f64;
        let dur = if j == 0 { 0.3 } else { 0.42 } * d.beat;
        let x = d.cello(&hard(Martele, s.at(step), dur), dur + 0.15)?;
        d.own(x, at, loud);
        let x = d.cello(&hard(Martele, s.at(step) + 12.0, dur), dur + 0.15)?;
        d.beside(x, at, 0.28 * loud, d.pan);
    }
    // the whole crowd goes down, the clothes rustle
    let t = t + 0.5 * d.beat;
    d.fx_at(hiss(0.5, seed_at(t), 300.0, 1800.0, 0.2)?, t, 0.2, 0.0);
    d.fx_at(reed::whump(seed_at(t)), t + 0.1, 0.16, 0.0);
    Ok(())
}

/// One stroke of the giant bow from `t` on, cut off at `end`. `up` is an up-bow, `way` where it goes: -1 left, 1 right.
fn stroke(d: &mut Desk, t: f64, up: bool, way: f64, end: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    if t > end - 0.02 {
        return Ok(());
    }
    let s = d.scale(t, 36)?;
    let (from, to) = if up { (0.2, 1.4) } else { (1.3, 0.9) };
    for (j, step) in [12, 8, 5, 1, 10].into_iter().enumerate() {
        let p = Play {
            accent: if up { 0.3 } else { 1.0 },
            position: Some(0.06),
            ..grow(light(Arco, s.at(step), beat, 1.0), from, to)
        };
        let x = d.cello(&p, beat + 0.12)?;
        if j == 0 {
            d.own_until(x, t, 0.4, end);
        } else {
            let pan = way * (0.15 * j as f64 - 0.4);
            d.beside_until(x, t, 0.42, pan, end);
        }
    }
    // the storm: down with a down-bow, up with an up-bow
    let mut run = Vec::new();
    for step in [8, 5, 3, 1] {
        run.extend([s.at(step) + 12.0, s.at(step) + 11.0]);
    }
    if up {
        run.reverse();
    }
    for (j, m) in run.into_iter().enumerate() {
        let at = t + j as f64 * beat / 8.0;
        let x = d.cello(&light(Spiccato, m, beat / 8.0, 0.9), beat / 8.0 + 0.08)?;
        d.beside_until(x, at, 0.16 + 0.012 * j as f64, 0.0, end);
    }
    let secs = (end - t).min(beat);
    let rosin = upto(body::scratch(0.95 * beat, seed_at(t)), secs, 0.012);
    d.fx(rosin, t, 0.3);
    let wind = upto(synth::whoosh(beat, 120.0, 900.0, true, seed_at(t)), secs, 0.012);
    d.fx_across(wind, t, 0.6, -0.6 * way, 0.6 * way);
    Ok(())
}

/// The move that began with `e`; `of` is what came of it, `until` when the next thing begins.
pub(super) fn play(d: &mut Desk, e: &Event, of: &[&Event], until: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let t0 = e.f(3);
    let at = |b: f64| t0 + b * beat;
    let mut way = if e.f(5) < 0.0 { 1.0 } else { -1.0 };
    let end = first(of, "ceb_end").map_or(until, |e| e.t).min(until).min(d.t_ko);
    d.rest(t0 - 0.05, end.max(t0) + 0.2);
    let whack = first(of, "ceb_whack");
    // the Cello gets it: the enemy was not there for the stroke
    let slipped = whack.is_some_and(|e| e.i(3) == 1);
    let strokes = if slipped { 1 } else { e.i(4).clamp(1, 3) as usize };
    // it throws its bow away and tips over
    d.fx(
        synth::whoosh(0.35, 400.0, 3500.0, true, seed_at(t0)),
        at(0.5) - 0.05,
        0.24,
    );
    let r = d.scale(t0, 36)?.at(1);
    let x = d.cello(&hard(ColLegno, r, 0.3), 0.5)?;
    d.own(x, t0, 0.8);
    d.fx(body::wood(40.0), t0, 0.5);
    d.fx(body::boom(0.3, 130.0, 50.0, seed_at(t0)), t0, 0.5);
    if at(1.0) < end {
        d.fx(reed::whump(seed_at(at(1.0))), at(1.0), 0.32);
    }
    for (i, e) in of.iter().filter(|e| e.kind == "ceb_call").enumerate() {
        let planned = at(CALL + 2.0 * i as f64);
        call(d, if (planned - e.t).abs() < 0.06 { planned } else { e.t }, i)?;
    }
    // the enemy stays up: one small note, and nobody answers
    if at(STROKE) < end {
        let s = d.scale(at(2.75), 48)?;
        let x = d.cello(&light(LeftHandPizz, s.at(7), 0.2, 0.7), 0.4)?;
        d.beside(x, at(2.75), 0.12, -d.pan);
    }
    for i in 0..strokes {
        let t = at(STROKE + 2.0 * i as f64);
        stroke(d, t, i % 2 == 1, way, end.min(t + beat))?;
        way = -way;
    }
    for e in of.iter().filter(|e| e.kind == "ceb_touch") {
        d.fx_at(body::boom(0.2, 160.0, 65.0, seed_at(e.t)), e.t, 0.42, -d.pan);
        d.fx_at(reed::whump(seed_at(e.t)), e.t, 0.34, -d.pan);
    }
    for e in of.iter().filter(|e| e.kind == "ceb_rope" && e.i(3) != 9) {
        d.fx_at(
            body::creak(0.45 * beat, 40.0, 14.0, 420.0, seed_at(e.t)),
            e.t,
            0.24,
            0.0,
        );
        d.fx_at(body::boom(0.18, 180.0, 80.0, seed_at(e.t)), e.t, 0.4, 0.0);
    }
    if slipped {
        return stands_up(d, t0, whack.map_or(end, |e| e.t), end);
    }
    // the stroke that finds nobody; and the hole after it
    let obeys = at(STROKE + 2.0 * strokes as f64);
    let blow = whack.map_or(obeys + WHACK * beat, |e| e.t);
    d.dip_slow(at(1.0), obeys.min(end), LESSON, beat, 0.02);
    if obeys >= end {
        return Ok(());
    }
    let stop = (obeys + PASSES * beat).min(end);
    stroke(d, obeys, strokes % 2 == 1, way, stop)?;
    d.dip_slow(obeys + 0.05, stop, LESSON, 0.02, 0.004);
    d.dip(stop, blow.min(end), 0.0);
    if let Some(e) = first(of, "ceb_proud") {
        proud(d, e.t, blow.min(end))?;
    }
    match whack {
        Some(e) => hits(d, e.t, 1.0),
        None => Ok(()),
    }
}

/// The enemy stands up, the only one who does, and is proud of it: 5, 8, in its own voice.
fn proud(d: &mut Desk, t: f64, end: f64) -> Result<(), MusicError> {
    let foe = 1 - d.k;
    let s = d.scale(t, 48)?;
    let (lo, hi) = d.ctx.voices[foe].register();
    // the octave in which it has both notes, or sticks out the least
    let (a, b) = (s.at(5), s.at(8));
    let out = |by: f64| (f64::from(lo) - a - by).max(0.0) + (b + by - f64::from(hi)).max(0.0);
    let by = [0.0, 12.0, -12.0, 24.0, -24.0, 36.0]
        .into_iter()
        .fold(0.0, |best, by| if out(by) < out(best) - 1e-9 { by } else { best });
    let pp = d.ctx.cfg[foe].pp.clone();
    let step = ((end - t) / 2.2).clamp(0.05, 0.25 * d.beat);
    for (j, m) in [a, b].into_iter().enumerate() {
        let from = t + step * j as f64;
        let dur = if j == 0 { 0.8 * step } else { (end - from) * 0.6 };
        let dur = round_nd(dur.max(0.05), 2);
        let x = d.ctx.note(&pp, m + by, dur, dur + 0.1, 0.85)?.to_vec();
        d.foe(upto(x, end - from - 0.06, 0.02), from, 0.3);
    }
    Ok(())
}

/// WHACK.
fn hits(d: &mut Desk, t: f64, loud: f64) -> Result<(), MusicError> {
    let s = d.scale(t, 36)?;
    let x = d.cello(&hard(SnapPizz, s.at(1), 0.8), 1.4)?;
    d.own(x, t, loud);
    let x = d.cello(&hard(Martele, s.at(1), 0.25), 0.5)?;
    d.beside(x, t, 0.3 * loud, d.pan);
    let x = d.cello(&dead(hard(ColLegno, s.at(8), 0.2)), 0.3)?;
    d.beside(x, t, 0.32 * loud, d.pan);
    d.fx(synth::clap(), t, 0.55 * loud);
    d.fx(body::wood(45.0), t, 0.5 * loud);
    d.fx(body::boom(0.45, 150.0, 42.0, seed_at(t)), t, 0.85 * loud);
    Ok(())
}

/// Nobody was there. The Cello straightens up to see why ("?"), it is quiet, and here the bow comes back.
fn stands_up(d: &mut Desk, t0: f64, blow: f64, end: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    d.dip_slow(t0 + beat, t0 + (STROKE + 1.0) * beat, LESSON, beat, 0.1);
    let s = d.scale(blow, 48)?;
    for (j, step) in [5, 6].into_iter().enumerate() {
        let t = blow - (1.75 - 0.25 * j as f64) * beat;
        let x = d.cello(&light(LeftHandPizz, s.at(step), 0.25, 0.7), 0.5)?;
        d.own(x, t, 0.26);
    }
    d.dip(blow - beat, blow.min(end), 0.0);
    hits(d, blow, 0.85)?;
    uh_oh(d, blow + 0.75 * beat, 0.3)
}
