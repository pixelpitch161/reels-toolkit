//! HOLD STILL as sound, and it is one joke told all fight long: a note that grows and grows and stops dead, half a beat of
//! nothing, THUNK. Then two small plucked notes, always the same two, whatever the Cello does with its hat: "uh-oh".
//!
//! The note it draws and the note of the THUNK are one string, and the bigger the fruit, the lower it is. While the arrow
//! is in, it quivers; the Cello comes running in four even steps up the scale, and the fifth is the POP. An enemy that
//! runs off with it is a tremolo that climbs a half step a beat. A shot that hits nobody has no body in it: the arrow
//! twangs in the wood, the hand stops it, DANG, and the fruit drops into the silence.

use bf_core::event::Event;
use bf_sound::music::{MusicError, bend, vibrato};
use bf_sound::synth;
use bf_sound::voice::engine2::play::Technique::{Arco, ColLegno, Harmonic, LeftHandPizz, Pizzicato, SnapPizz, Tremolo};
use bf_sound::voice::engine2::play::{Play, Vibrato};

use super::desk::{Desk, Mine, dead, first, grow, hard, light, ramp, seed_at, slide, still};
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;

/// What ends whatever a shot has going on: the next one, or a special.
const NEXT: [&str; 5] = ["ce_plant", "ce_wood", "cea_start", "ceb_start", "cec_start"];
/// The hop before the plant, beats: the draw begins with it.
const HOP: f64 = 0.5;
/// The band in the draw, in the silence, and while everybody looks where the arrow went.
const DRAWN: f64 = 0.7;
const HUSHED: f64 = 0.12;
/// Seconds after an arrow hit nobody: it is in the wood; the hand stops it, DANG; the fruit falls off, lands, hops home
/// (the times of the picture).
const STUCK: f64 = 0.09;
const DANG: f64 = 0.35;
const DROPS: f64 = 0.42;
const LANDS: f64 = 0.62;
const AGAIN: f64 = 0.86;
const HOME: f64 = 1.25;

/// The fruit: 0 an apple, 1 a pineapple, 2 a watermelon, 3 a cherry.
fn fruit(e: &Event, i: usize) -> usize {
    e.i(i).clamp(0, 3) as usize
}

/// The note of a shot at the fruit `kind`.
fn pitch(d: &Desk, t: f64, kind: usize) -> Result<f64, MusicError> {
    Ok(match kind {
        1 => d.scale(t, 48)?.at(5) - 12.0,
        2 => d.scale(t, 36)?.at(1),
        3 => d.scale(t, 48)?.at(5),
        _ => d.scale(t, 48)?.at(1),
    })
}

/// The arrow goes in: the snapped string, its wood two octaves up, the ball that takes it, `loud` loud.
pub(super) fn thunk(d: &mut Desk, t: f64, m: f64, kind: usize, loud: f64) -> Result<(), MusicError> {
    let snap = d.cello(&hard(SnapPizz, m, 0.7), 1.3)?;
    d.own(snap, t, loud);
    let shaft = d.cello(&dead(hard(ColLegno, m + 12.0, 0.2)), 0.3)?;
    d.beside(shaft, t, 0.3 * loud, d.pan);
    let (secs, f0, f1) = [
        (0.25, 150.0, 55.0),
        (0.32, 125.0, 46.0),
        (0.42, 105.0, 38.0),
        (0.2, 190.0, 80.0),
    ][kind.min(3)];
    let seed = seed_at(t);
    d.fx(body::boom(secs, f0, f1, seed), t, 0.7 * loud);
    d.fx(reed::whump(seed), t, 0.34 * loud);
    if kind == 2 {
        d.fx(body::splat(seed), t, 0.2 * loud);
    }
    Ok(())
}

/// Two small plucked notes, 3 and 1: "uh-oh".
pub(super) fn uh_oh(d: &mut Desk, t: f64, loud: f64) -> Result<(), MusicError> {
    let s = d.scale(t, 48)?;
    for (j, step) in [3, 1].into_iter().enumerate() {
        let x = d.cello(&light(LeftHandPizz, s.at(step), 0.25, 0.7), 0.6)?;
        d.own(x, t + 0.25 * d.beat * j as f64, loud);
    }
    Ok(())
}

/// The arrow comes out.
fn pop(d: &mut Desk, t: f64, loud: f64) -> Result<(), MusicError> {
    let s = d.scale(t, 48)?;
    d.fx(body::cork(seed_at(t)), t, 0.62 * loud);
    let x = d.cello(&dead(hard(Pizzicato, s.at(5), 0.15)), 0.3)?;
    d.own(x, t, 0.5 * loud);
    let top = d.cello(&dead(hard(Pizzicato, s.at(5) + 12.0, 0.15)), 0.3)?;
    d.beside(top, t, 0.2 * loud, d.pan);
    Ok(())
}

/// Everything it did that is no special, in the order of the fight.
pub(super) fn play(d: &mut Desk, mine: &Mine) -> Result<(), MusicError> {
    // (the first fruit falls on the enemy's head as the fight begins)
    let mut had = None;
    for (i, e) in mine.0.iter().enumerate() {
        let of = mine.after(i, &NEXT);
        let until = mine.0.get(i + 1 + of.len()).map_or(d.t_ko, |e| e.t);
        match e.kind.as_str() {
            "ce_plant" => {
                let kind = fruit(e, 7);
                if had != Some(kind) {
                    new_fruit(d, had.is_none(), e.f(3), kind);
                }
                had = Some(kind);
                shot(d, e, of, until)?;
            }
            "ce_up" => up(d, e, of)?,
            "ce_down" if e.i(6) == 1 => down(d, e, of, until, had.unwrap_or(0))?,
            "ce_miss" => miss(d, e, had.unwrap_or(0))?,
            "ce_heave" => heave(d, e)?,
            "ce_wood" => wood(d, e)?,
            _ => {}
        }
    }
    Ok(())
}

/// A new fruit lands on the enemy's head.
fn new_fruit(d: &mut Desk, begins: bool, t0: f64, kind: usize) {
    let t = if begins {
        d.ctx.show.grid.t_fight - 0.7 * d.beat
    } else {
        t0 - 0.55 * d.beat
    };
    let m = [67.0, 60.0, 53.0, 79.0][kind];
    d.fx_at(body::boink(m, m - 5.0), t, 0.26, -d.pan);
}

/// One shot from the hop on: `of` is what came of it, `until` when the next thing begins.
fn shot(d: &mut Desk, e: &Event, of: &[&Event], until: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let (t0, hush, hits) = (e.f(3), e.f(8), e.f(9));
    let blind = e.i(10) == 1;
    let kind = fruit(e, 7);
    let m = pitch(d, hits, kind)?;
    let from = t0 - HOP * beat;
    // the draw stops when the line locks; or something else ends it
    let lock = first(of, "ce_lock").map(|e| if (e.t - hush).abs() < 0.06 { hush } else { e.t });
    let off = of
        .iter()
        .find(|e| matches!(e.kind.as_str(), "ce_up" | "ce_off" | "ce_miss"));
    let stop = lock
        .unwrap_or(f64::MAX)
        .min(off.map_or(f64::MAX, |e| e.t))
        .min(until)
        .min(d.t_ko);
    d.rest(from, stop);
    spike(d, t0, stop)?;
    draw(d, m, from, stop, blind)?;
    if blind {
        // it shows off: a run up to the blindfold
        let s = d.scale(from, 48)?;
        for j in 0..4 {
            let t = from - (1.0 - 0.25 * j as f64) * beat;
            let x = d.cello(&light(Pizzicato, s.at(5 + j), 0.2, 0.75), 0.5)?;
            d.own(x, t, 0.26);
        }
    }
    d.dip_slow(from, stop, DRAWN, 0.4 * beat, 0.01);
    let Some(lock) = lock.filter(|&l| l <= stop + 1e-9) else {
        return Ok(());
    };
    // when it really hits (the last line it locked), or where the arrow ends up when it hits nobody
    let aimed = of.iter().rev().find(|e| e.kind == "ce_loose").map(|e| e.f(7));
    let end = of
        .iter()
        .find(|e| matches!(e.kind.as_str(), "ce_thunk" | "ce_miss" | "ce_blocked"));
    let hit = end.map_or(until, |e| match aimed {
        Some(a) if (a - e.t).abs() < 0.06 => a,
        _ => e.t,
    });
    let hit = hit.min(d.t_ko);
    d.rest(lock, hit);
    if hit - lock > 0.8 * beat {
        // the enemy was not where it should have been, and everybody holds their breath: an empty strong beat, and
        // once the wood of the bow creaks
        d.dip(lock, hit, 0.0);
        let t = hit - 0.5 * beat;
        d.fx(body::creak(0.1, 8.0, 8.0, 300.0, seed_at(t)), t, 0.07);
    } else {
        d.dip(lock, hit, HUSHED);
    }
    let Some(thunked) = end.filter(|e| e.kind == "ce_thunk") else {
        return Ok(());
    };
    thunk(d, hit, m, kind, 1.0)?;
    d.fx(
        reed::squeak((0.4 * beat).clamp(0.05, 0.4), 900.0, 500.0),
        hit + 0.1 * beat,
        0.12,
    );
    uh_oh(d, hit + 0.5 * beat, 0.26)?;
    d.dip_slow(hit + 0.4 * beat, hit + beat, 0.6, 0.05, 0.12);
    let pops = first(of, "ce_pop");
    let gone = first(of, "ce_off").map_or(until, |e| e.t).max(hit);
    let end = pops.map_or(gone, |e| e.t);
    d.rest(hit, end + 0.3 * beat);
    if thunked.i(10) == 1 {
        nailed(d, m, hit, first(of, "ce_nail"), end, pops)?;
    } else {
        runaway(d, m, hit, end, of)?;
    }
    match pops {
        Some(e) => lands(d, e, of),
        None => Ok(()),
    }
}

/// TOK: the spike goes into the floor.
fn spike(d: &mut Desk, t0: f64, stop: f64) -> Result<(), MusicError> {
    if t0 >= stop {
        return Ok(());
    }
    let r = d.scale(t0, 36)?.at(1);
    let x = d.cello(&dead(hard(ColLegno, r, 0.2)), 0.3)?;
    d.beside(x, t0, 0.24, d.pan);
    d.fx(body::wood(55.0), t0, 0.42);
    Ok(())
}

/// It draws: one note from nothing to everything, no vibrato in it, and the bow creaks. It stops dead at `stop`.
fn draw(d: &mut Desk, m: f64, from: f64, stop: f64, blind: bool) -> Result<(), MusicError> {
    let secs = stop - from;
    if secs < 0.12 {
        return Ok(());
    }
    let mut p = dead(still(grow(light(Arco, m, secs, 1.0), 0.1, 1.3)));
    if blind {
        // (it reels, with the scarf over its eyes)
        p.vibrato = Some(Vibrato {
            cents: 150.0,
            hz: 3.0,
            wait: 0.0,
        });
        d.fx_until(
            synth::whoosh(secs.max(0.3), 300.0, 1200.0, true, seed_at(from)),
            from,
            0.1,
            stop,
        );
    }
    let x = d.cello(&p, secs + 0.1)?;
    d.dry_until(x, from, 0.72, stop);
    // the same an octave up, for whoever has no bass
    p.midi += 12.0;
    let x = d.cello(&p, secs + 0.1)?;
    d.beside_until(x, from, 0.42, d.pan, stop);
    let x = body::creak(secs + 0.2, 8.0, 34.0, 300.0, seed_at(from));
    d.fx_until(x, from, 0.13, stop);
    Ok(())
}

/// The arrow in it hangs in the ropes and quivers, until the Cello has run up and pulls: four even steps.
fn nailed(
    d: &mut Desk,
    m: f64,
    hit: f64,
    nail: Option<&Event>,
    end: f64,
    pops: Option<&Event>,
) -> Result<(), MusicError> {
    let beat = d.beat;
    // (the string of the THUNK rings on; its waver comes in a moment later, so that the blow is not doubled)
    let ring = (end - hit).max(0.1);
    let x = d.cello(&hard(SnapPizz, m, ring), ring + 0.1)?;
    let mut x = ramp(vibrato(&x, 0.8, 5.0, -0.2)?, 1.0, 3.0);
    let fade = 0.12 * beat * bf_sound::SRF;
    for (i, v) in x.iter_mut().enumerate() {
        *v *= (i as f64 / fade).min(1.0);
    }
    d.own_until(x, hit, 0.15, end);
    if let Some(e) = nail {
        d.fx_at(
            body::creak(0.4 * beat, 40.0, 12.0, 420.0, seed_at(e.t)),
            e.t,
            0.2,
            -d.pan,
        );
        d.fx_at(body::wood(43.0), e.t, 0.3, -d.pan);
    }
    let Some(e) = pops else {
        return Ok(());
    };
    let s = d.scale(e.t - 0.1, 48)?;
    for j in 0..4 {
        let t = e.t - (1.0 - 0.25 * j as f64) * beat;
        if t < hit + 0.9 * beat {
            continue;
        }
        let x = d.cello(&dead(light(ColLegno, s.at(1 + j), 0.1, 0.8)), 0.2)?;
        d.own(x, t, 0.16 + 0.03 * j as f64);
        d.fx(body::wood(60.0 + 2.0 * j as f64), t, 0.12);
    }
    Ok(())
}

/// The arrow in it runs about, and the Cello after it: a tremolo, a half step up each beat.
fn runaway(d: &mut Desk, m: f64, hit: f64, end: f64, of: &[&Event]) -> Result<(), MusicError> {
    let beat = d.beat;
    let caught = first(of, "ce_caught").map_or(end, |e| e.t);
    for j in 0..8 {
        let t = hit + (1.0 + j as f64) * beat;
        if t > end - 0.1 * beat {
            break;
        }
        // (it is louder once the Cello hangs on the other end)
        let loud = if t + 0.5 * beat < caught { 0.24 } else { 0.36 };
        let p = grow(light(Tremolo, m + 12.0 + j as f64, beat, 0.85), 0.5, 1.0);
        let x = d.cello(&p, beat + 0.05)?;
        d.own_until(x, t, loud, end.min(t + beat));
    }
    let from = hit + beat;
    if end > from + 0.1 {
        let x = body::creak(end - from, 30.0, 60.0, 900.0, seed_at(from));
        d.fx_until(x, from, 0.16, end);
    }
    for (j, e) in of.iter().filter(|e| e.kind == "ce_tick").enumerate() {
        d.fx_at(body::boink(62.0 + 2.0 * j as f64, 57.0), e.t, 0.16, -d.pan);
    }
    Ok(())
}

/// It has its arrow back, flies off with it and lands on its back (unless something catches it on the way).
fn lands(d: &mut Desk, e: &Event, of: &[&Event]) -> Result<(), MusicError> {
    pop(d, e.t, if e.i(7) == 1 { 1.0 } else { 1.12 })?;
    let lands = e.f(10);
    let caught = of.iter().any(|o| o.kind == "ce_off" && o.t >= e.t && o.t < lands);
    if lands > e.t + 0.1 && !caught {
        let r = d.scale(e.t, 48)?.at(8);
        let from = e.t + 0.12;
        let over = lands - from;
        let x = d.cello(&slide(light(Pizzicato, r, over, 0.8), -1200.0, over), over + 0.05)?;
        d.own_until(x, from, 0.24, lands);
        d.fx(reed::whump(seed_at(lands)), lands, 0.34);
    }
    Ok(())
}

/// Something hit it while it drew: the arrow is off, straight up. It comes down again.
fn up(d: &mut Desk, e: &Event, of: &[&Event]) -> Result<(), MusicError> {
    let (t, lands) = (e.t, e.f(5));
    let r = d.scale(t, 48)?.at(1);
    d.fx(body::boink(r, r + 24.0), t, 0.42);
    d.fx(synth::whoosh(0.4, 500.0, 5000.0, true, seed_at(t)), t, 0.36);
    // (thrown off before it is down: nothing whistles)
    let down = first(of, "ce_down").map(|e| e.t);
    d.rest(t - 0.05, down.unwrap_or(t + 0.5 * d.beat));
    if lands - t < 1.2 * d.beat || down.is_none() {
        return Ok(());
    }
    let (from, stop) = (lands - d.beat, lands - 0.25 * d.beat);
    let low = d.scale(from, 36)?.at(1);
    let x = d.cello(&grow(light(Harmonic(4), low, d.beat, 0.8), 0.2, 1.0), d.beat + 0.05)?;
    let x = bend(&x, -12.0, 0.0, d.beat)?;
    d.beside_until(x, from, 0.2, d.pan, stop);
    let x = synth::whoosh(d.beat, 700.0, 4000.0, false, seed_at(from));
    d.fx_until(x, from, 0.16, stop);
    d.dip(stop, lands, HUSHED);
    Ok(())
}

/// The arrow comes down on somebody: on the enemy, and it is off with it; or through its own hat.
fn down(d: &mut Desk, e: &Event, of: &[&Event], until: f64, kind: usize) -> Result<(), MusicError> {
    let t = e.t;
    let m = pitch(d, t, kind)?;
    if e.i(5) == 1 {
        d.fx(body::rip(0.15, seed_at(t)), t, 0.4);
        thunk(d, t, m, 0, 0.62)?;
        d.dip(t + 0.05, t + 0.5 * d.beat, HUSHED);
        return dang(d, t + 0.5 * d.beat, 0.4);
    }
    thunk(d, t, m, kind, 1.0)?;
    uh_oh(d, t + 0.5 * d.beat, 0.26)?;
    let pops = first(of, "ce_pop");
    let end = pops.map_or(first(of, "ce_off").map_or(until, |e| e.t).max(t), |e| e.t);
    d.rest(t, end + 0.3 * d.beat);
    runaway(d, m, t, end, of)?;
    match pops {
        Some(e) => lands(d, e, of),
        None => Ok(()),
    }
}

/// One dry, low note, and nothing more to say.
fn dang(d: &mut Desk, t: f64, loud: f64) -> Result<(), MusicError> {
    let r = d.scale(t, 36)?.at(1);
    let x = d.cello(&dead(hard(Pizzicato, r, 0.16)), 0.3)?;
    d.own(x, t, loud);
    let x = d.cello(&dead(hard(Pizzicato, r + 12.0, 0.16)), 0.3)?;
    d.beside(x, t, 0.35 * loud, d.pan);
    Ok(())
}

/// It hit nobody. The arrow twangs in the wood; the hand stops it; DANG; and only now the fruit falls down.
fn miss(d: &mut Desk, e: &Event, kind: usize) -> Result<(), MusicError> {
    let t = e.t;
    let s = d.scale(t, 36)?;
    let dry = d.cello(&dead(hard(SnapPizz, s.at(1) + 12.0, 0.12)), 0.25)?;
    d.own(dry, t, 0.42);
    d.fx_across(
        synth::whoosh(0.25, 800.0, 5000.0, false, seed_at(t)),
        t,
        0.4,
        d.pan,
        -d.pan,
    );
    let stuck = t + STUCK;
    let stop = t + DANG - 0.04;
    for (technique, m, loud) in [(SnapPizz, s.at(1), 0.62), (ColLegno, s.at(5), 0.3)] {
        let x = d.cello(&hard(technique, m, 0.5), 0.6)?;
        d.own_until(vibrato(&x, 0.8, 7.0, -0.2)?, stuck, loud, stop);
    }
    d.fx_at(body::wood(43.0), stuck, 0.45, -d.pan);
    d.fx_at(body::boom(0.2, 170.0, 70.0, seed_at(t)), stuck, 0.3, -d.pan);
    d.dip(t + 0.02, stop, HUSHED);
    d.dip(stop, t + LANDS, 0.0);
    d.dip_slow(t + LANDS, t + AGAIN, 0.35, 0.02, 0.25);
    d.rest(t, t + HOME);
    dang(d, t + DANG, 0.45)?;
    let far = -d.pan;
    let m = [67.0, 60.0, 53.0, 79.0][kind];
    d.fx_at(body::boink(m + 5.0, m - 7.0), t + DROPS, 0.2, far);
    d.fx_at(reed::whump(seed_at(t + LANDS)), t + LANDS, 0.26, far);
    d.fx_at(reed::whump(seed_at(t + AGAIN)), t + AGAIN, 0.12, far);
    d.fx_at(body::boink(m - 5.0, m + 7.0), t + AGAIN + 0.03, 0.16, far);
    d.fx_at(body::wood(m + 12.0), t + HOME, 0.2, far);
    Ok(())
}

/// It pulls at the arrow in the wood: twice for nothing, and it is out.
fn heave(d: &mut Desk, e: &Event) -> Result<(), MusicError> {
    let t = e.t;
    let s = d.scale(t, 36)?;
    let half = 0.42 * d.beat;
    let j = e.i(3);
    d.rest(t - 0.03, t + 0.5 * d.beat);
    if j >= 2 {
        d.fx(body::cork(seed_at(t)), t, 0.5);
        let x = d.cello(&dead(hard(Pizzicato, s.at(8), 0.15)), 0.3)?;
        d.own(x, t, 0.42);
        return Ok(());
    }
    let m = s.at(if j <= 0 { 5 } else { 6 });
    let p = Play {
        accent: 0.6,
        ..slide(light(Arco, m, half, 0.95), 100.0, 0.6 * half)
    };
    let x = d.cello(&p, half + 0.05)?;
    d.own_until(x, t, 0.35, t + half);
    d.fx(body::creak(half, 14.0, 34.0, 500.0, seed_at(t)), t, 0.16);
    Ok(())
}

/// Too close: the wood of the bow, TOCK, TOCK.
fn wood(d: &mut Desk, e: &Event) -> Result<(), MusicError> {
    let t = e.t;
    let second = e.i(3) >= 1;
    if e.i(8) != 1 {
        d.fx(synth::whoosh(0.18, 700.0, 3500.0, true, seed_at(t)), t, 0.34);
        return Ok(());
    }
    let s = d.scale(t, 48)?;
    d.rest(t, t + 0.4 * d.beat);
    let (step, loud) = if second { (1, 0.85) } else { (5, 0.7) };
    let x = d.cello(&hard(ColLegno, s.at(step), 0.3), 0.5)?;
    d.own(x, t, loud);
    d.fx(body::wood(if second { 50.0 } else { 57.0 }), t, 0.5);
    d.fx(body::boom(0.18, 170.0, 80.0, seed_at(t)), t, 0.4 * loud);
    if second {
        let at = t + 0.5 * d.beat;
        let x = d.cello(&light(LeftHandPizz, s.at(8), 0.2, 0.6), 0.5)?;
        d.own(x, at, 0.22);
    }
    Ok(())
}
