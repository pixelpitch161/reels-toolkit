//! CATCH ME as sound. The first time it leaps, and is caught: everything is quiet while a major scale sinks step by step
//! with the enemy's knees. On the last note but one the knees go straight again; it stays there, as proud as anything.
//! Then nothing. Then the home note, flat on the floor.
//!
//! The second time it holds up the enemy: one long note, higher and higher spirits, which a bouquet cuts off. It looks at
//! the flowers. It looks at the enemy. The run, and the home note.

use bf_core::event::Event;
use bf_sound::music::MusicError;
use bf_sound::voice::engine2::play::Technique::{Flutter, Normal, Slap, SoftTongue};

use super::desk::{Desk, first, grow, hard, light, seed_at, slur};
use super::toe::near;
use super::tune::{RUN, click, high, home, low, runs};
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;

/// The major scale over the low home that sinks with the knees: what is played at each buckle.
const SINKS: [&[i32]; 3] = [&[11, 9], &[7, 5], &[4]];
/// The note the enemy has it on when it is caught; and when the knees are straight again.
const CAUGHT: i32 = 12;
const PROUD: i32 = 2;

pub(super) fn play(d: &mut Desk, e: &Event, of: &[&Event], end: f64) -> Result<(), MusicError> {
    if e.i(4) == 1 {
        lifts(d, e.f(3), of, end)
    } else {
        leaps(d, e.f(3), of, end)
    }
}

/// The band while it walks, whoever has notes and the drums.
const WALKS: (f64, f64) = (0.35, 0.6);

/// Its steps at the beats `beats` after `t0`: a key and the floor.
fn steps(d: &mut Desk, t0: f64, beats: &[f64], end: f64, loud: f64) -> Result<(), MusicError> {
    for (j, b) in beats.iter().enumerate() {
        let t = t0 + b * d.beat;
        if t < end {
            click(d, t, if j % 2 == 0 { 0 } else { 7 }, loud)?;
            d.fx(body::wood(55.0), t, loud);
            d.fx(body::boom(0.1, 210.0, 105.0, seed_at(t)), t, 0.7 * loud);
        }
    }
    Ok(())
}

fn leaps(d: &mut Desk, t0: f64, of: &[&Event], end: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let at = |b: f64| t0 + b * beat;
    steps(d, t0, &[0.0, 0.5, 1.0, 1.5, 2.0, 2.25, 2.5, 2.75], end, 0.95)?;
    // off
    let caught = first(of, "bcc_catch").filter(|e| e.t < end);
    let t4 = caught.map_or(at(4.0), |e| near(at(4.0), e.t)).min(end);
    d.listen(t0, t4, WALKS, 0.3 * beat, 0.01);
    if at(3.0) < end {
        let x = d.reed(&hard(Slap, low(d) + f64::from(RUN[0]), 0.4 * beat), 0.6 * beat)?;
        d.own(x, at(3.0), 0.52);
        d.fx_until(body::air(beat, 300.0, 2500.0, true, seed_at(t0)), at(3.0), 0.4, t4);
    }
    let Some(caught) = caught else {
        d.rest(t0, end.min(at(4.0)));
        return Ok(());
    };
    if caught.i(3) == 0 {
        return slips(d, t0, t4, of, end);
    }
    // everything holds its breath
    let splat = first(of, "bcc_splat").map(|e| near(at(8.0), e.t));
    let over = splat.unwrap_or(at(8.0)).min(end);
    d.dip(t4, over, 0.0);
    d.rest(t0, (over + 1.5 * beat).min(end));
    let sinks: Vec<(usize, f64)> = of
        .iter()
        .filter(|e| e.kind == "bcc_sink" && e.t < over)
        .map(|e| (e.i(3).clamp(0, 3) as usize, e.t))
        .collect();
    let next = |t: f64| sinks.iter().map(|s| s.1).find(|&s| s > t + 0.01).unwrap_or(over);
    let m = low(d);
    let p = grow(light(Normal, m + f64::from(CAUGHT), beat, 0.75), 0.8, 1.0);
    let x = d.reed(&p, 1.1 * beat)?;
    let up = next(t4).min(t4 + beat);
    d.own_until(x, t4, 0.4, up);
    d.fx(body::silver(high(d) + 24.0), t4, 0.16);
    let mut before = m + f64::from(CAUGHT);
    for &(which, t) in &sinks {
        let Some(notes) = SINKS.get(which) else {
            // up again: this is where it could end
            let p = grow(light(Flutter, m + f64::from(PROUD), beat, 0.95), 0.6, 1.2);
            let x = d.reed(&p, 1.05 * beat)?;
            d.dry_until(x, t, 0.5, over.min(t + beat));
            continue;
        };
        let long = 0.5 * beat / notes.len() as f64;
        for (j, &by) in notes.iter().enumerate() {
            let m = m + f64::from(by);
            let x = d.reed(&slur(light(Normal, m, 0.96 * long, 0.85), Some(before)), long + 0.05)?;
            d.own_until(x, t + long * j as f64, 0.4, over);
            before = m;
        }
        d.fx_at(reed::creak(0.4 * beat, 12.0, 30.0), t, 0.13, -d.pan);
    }
    let Some(t) = splat.filter(|&t| t <= end + 0.01) else {
        return Ok(());
    };
    home(d, t, 1.15, 4)?;
    d.dip_slow(t, (t + 0.4 * beat).min(end), 0.5, 0.001, 0.1);
    d.fx(body::splat(seed_at(t)), t, 0.55);
    // it steps off, offended; the enemy is itself again
    steps(d, t, &[0.5, 0.75], end, 0.5)?;
    if t + beat < end {
        d.fx_at(body::boink(55.0, 67.0), t + beat, 0.34, -d.pan);
    }
    Ok(())
}

/// Nobody is there to catch it: a long way on its face.
fn slips(d: &mut Desk, t0: f64, t4: f64, of: &[&Event], end: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let lands = (t4 + 0.5 * beat).min(end);
    d.dip(t4, lands, 0.0);
    d.rest(t0, (t4 + 2.0 * beat).min(end));
    if t4 + 0.5 * beat >= end {
        return Ok(());
    }
    d.fx(reed::whump(seed_at(lands)), lands, 0.6);
    let there = first(of, "bcc_skid")
        .map_or(lands + 1.5 * beat, |e| e.f(7))
        .clamp(lands + 0.3 * beat, lands + 3.0 * beat);
    d.fx_until(reed::squeak(there - lands, 900.0, 350.0), lands, 0.34, end);
    if there < end && first(of, "bcc_skid").is_some_and(|e| e.i(8) == 1) {
        d.fx(body::boink(48.0, 55.0), there, 0.34);
    }
    Ok(())
}

fn lifts(d: &mut Desk, t0: f64, of: &[&Event], end: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let at = |b: f64| t0 + b * beat;
    let m = low(d);
    steps(d, t0, &[0.0, 0.5, 1.0, 1.5], end, 0.85)?;
    let worked = first(of, "bcc_catch").is_some_and(|e| e.i(3) == 1);
    // up, and prouder and prouder
    let flowers = at(4.0).min(end);
    d.listen(t0, at(2.0).min(end), WALKS, 0.3 * beat, 0.01);
    d.listen(at(2.0), flowers, (0.3, 0.5), 0.1 * beat, 0.01);
    let five = m + f64::from(RUN[0]);
    if at(2.0) < end {
        let x = d.reed(&grow(light(SoftTongue, five, 1.02 * beat, 0.9), 0.35, 0.8), 1.1 * beat)?;
        d.own_until(x, at(2.0), 0.4, at(3.0).min(end));
        d.fx_until(body::air(beat, 260.0, 900.0, true, seed_at(t0)), at(2.0), 0.16, end);
    }
    if at(3.0) < end {
        let x = d.reed(&grow(light(Flutter, five, beat, 1.0), 0.8, 1.3), 1.1 * beat)?;
        d.dry_until(x, at(3.0), 0.46, flowers);
    }
    if at(4.0) < end {
        d.fx(body::air(0.3, 800.0, 3000.0, false, seed_at(flowers)), flowers, 0.32);
        d.fx(body::sand(0.25, 0.6, 0.0, seed_at(flowers)), flowers, 0.24);
        for j in 0..3 {
            d.fx(reed::tink(), flowers + 0.09 * f64::from(j), 0.3 - 0.07 * f64::from(j));
        }
    }
    if !worked {
        // (there was never anybody up there)
        d.dip(flowers + 0.02, (flowers + beat).min(end), 0.0);
        d.rest(t0, (flowers + 1.5 * beat).min(end));
        if at(5.0) < end {
            click(d, at(5.0), 0, 0.5)?;
        }
        return Ok(());
    }
    let bonk = first(of, "bcc_bonk").map(|e| near(at(7.0), e.t));
    let over = bonk.unwrap_or(at(7.0)).min(end);
    d.dip(at(4.25), over, 0.0);
    d.rest(t0, (over + 1.5 * beat).min(end));
    // the flowers; the enemy
    for (b, by) in [(5.0, 0), (5.5, 7)] {
        if at(b) < end {
            click(d, at(b), by, 0.55)?;
        }
    }
    let go = first(of, "bcc_go").map_or(at(6.0), |e| near(at(6.0), e.t));
    runs(
        d,
        go,
        &RUN,
        0.25 * (over - go).clamp(0.2, 1.5 * beat),
        (0.36, 0.5),
        over,
    )?;
    let Some(t) = bonk.filter(|&t| t <= end + 0.01) else {
        return Ok(());
    };
    home(d, t, 1.1, 4)?;
    d.dip_slow(t, (t + 0.4 * beat).min(end), 0.5, 0.001, 0.1);
    d.fx(body::wood(43.0), t, 0.5);
    Ok(())
}
