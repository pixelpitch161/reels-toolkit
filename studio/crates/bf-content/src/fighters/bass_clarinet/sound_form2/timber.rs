//! TIMBER as sound. The band goes with the light. High up, on the tip of a tree, it asks the first bar of the tune once
//! more, and this time the last note of the bar is there, and the one after it. Then nothing: the home note is owed.
//!
//! Round the ropes the notes go down with the enemy, twice; the trunk stops them. And then the tree leans, and all by
//! itself the long run comes down, eight notes. The tree is the home note.

use bf_core::event::Event;
use bf_sound::music::{MusicError, roar};
use bf_sound::voice::engine2::play::Technique::{Growl, Normal, Slap};

use super::desk::{Desk, first, grow, hard, light, seed_at, slur, waver};
use super::toe::near;
use super::tune::{ABOVE, RUN, ask, high, home, low};
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;

/// The first bar of the tune with nothing cut off, on the jumps 1, 2 and 3: beat, half steps over the high home, beats
/// held.
const BAR: [&[(f64, i32, f64)]; 3] = [&[(0.0, 3, 0.5), (0.5, 0, 0.5)], &[(0.0, 3, 1.0)], &[(0.0, 2, 1.0)]];
/// The note the ribbon catches on; the ones it goes round the ropes with.
const CATCHES: i32 = -1;
const ROPES: [i32; 4] = [-2, -3, -4, -5];
/// How far from the middle of the ring a sound is as far to the side as it goes, in ring units, and how far that is.
const WIDE: f64 = 3.0;
const SIDE: f64 = 0.6;

fn side(x: f64) -> f64 {
    (x / WIDE).clamp(-1.0, 1.0) * SIDE
}

pub(super) fn play(d: &mut Desk, e: &Event, of: &[&Event], end: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let t0 = of
        .iter()
        .filter(|e| e.kind == "bct_wait")
        .map(|e| e.f(3))
        .next_back()
        .unwrap_or(e.f(3));
    let start = e.f(3).min(t0);
    let at = |b: f64| t0 + b * beat;
    let crash = first(of, "bct_crash").map(|e| near(at(14.0), e.t));
    let over = crash.unwrap_or(at(14.0)).min(end);
    d.dip(start, over, 0.0);
    d.rest(start, (over + 4.0 * beat).min(end));
    // the light; the pot
    d.fx(body::wood(60.0), start, 0.26);
    let mut t = start + 2.0 * beat;
    while t < t0 - 0.5 * beat && t < end {
        // (it waits for the enemy)
        d.fx(reed::tink(), t, 0.16);
        t += 2.0 * beat;
    }
    for e in of.iter().filter(|e| e.kind == "bct_grow" && e.t < end) {
        let which = e.i(3).clamp(1, 3);
        let t = near(at(which as f64), e.t);
        for &(b, by, long) in BAR[which as usize - 1] {
            ask(d, t + b * beat, by, long * beat, 0.42)?;
        }
        let seed = seed_at(t);
        d.fx_at(body::whoomp(seed), t, 0.26 + 0.05 * which as f64, 0.0);
        d.fx_at(body::boom(0.22, 90.0, 170.0 + 20.0 * which as f64, seed), t, 0.3, 0.0);
    }
    let caught = first(of, "bct_catch").filter(|e| e.t < end);
    if let Some(c) = caught {
        // chopped: the whole ring waits for the next one
        let t = near(at(4.0), c.t);
        let p = grow(light(Normal, high(d) + f64::from(CATCHES), beat, 0.9), 0.7, 1.1);
        let x = d.reed(&p, 1.1 * beat)?;
        d.dry_until(x, t, 0.42, (t + beat).min(over));
        d.fx(body::glass(high(d) + 24.0 + f64::from(CATCHES), 0.45), t, 0.22);
        d.fx(body::sand(0.3 * beat, 0.2, 0.9, seed_at(t)), t - 0.3 * beat, 0.16);
        if c.i(3) == 1 {
            d.fx_at(reed::snap(0.6, seed_at(t)), t, 0.36, side(c.f(4)));
        }
    }
    whirl(d, t0, of, over)?;
    if let Some(e) = first(of, "bct_thwack").filter(|e| e.t < end) {
        let t = near(at(12.0), e.t);
        let x = d.reed(&hard(Slap, low(d) - 5.0, 0.4 * beat), 0.7 * beat)?;
        d.own(x, t, 0.84);
        d.fx(body::wood(40.0), t, 0.6);
        d.fx(reed::whump(seed_at(t)), t, 0.45);
        d.fx(body::boom(0.2, 150.0, 70.0, seed_at(t)), t, 0.5);
    }
    if let Some(e) = first(of, "bct_lean").filter(|e| e.t < end) {
        leans(d, near(at(12.0), e.t), over)?;
    }
    if let (Some(t), Some(e)) = (crash.filter(|&t| t <= end + 0.01), first(of, "bct_crash")) {
        falls(d, t, e, end)?;
    }
    Ok(())
}

/// Six beats round and round: the ropes, or, if the ribbon has nobody, the baubles it throws.
fn whirl(d: &mut Desk, t0: f64, of: &[&Event], over: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let hits: Vec<(f64, usize, f64)> = of
        .iter()
        .filter(|e| e.kind == "bct_rope" && e.t < over)
        .map(|e| {
            let i = e.i(3).clamp(0, 7) as usize;
            let b = if i < 4 { 6.0 + i as f64 } else { 8.0 + 0.5 * i as f64 };
            (near(t0 + b * beat, e.t), i, side(e.f(4)))
        })
        .collect();
    for &(t, i, pan) in &hits {
        let (long, by, loud) = if i < 4 {
            (0.8 * beat, ROPES[i], 0.56)
        } else {
            (0.4 * beat, ROPES[i - 4] - 12, 0.7)
        };
        let p = waver(hard(Slap, high(d) + f64::from(by), long), 60.0, 7.0);
        let x = d.reed(&p, long + 0.08)?;
        d.own_at(x, t, loud, pan);
        let seed = seed_at(t);
        d.fx_at(body::boom(0.18, 170.0, 80.0, seed), t, 0.42, pan);
        d.fx_at(body::creak(0.3 * beat, 44.0, 16.0, 420.0, seed), t, 0.15, pan);
        // the ring goes round once from rope to rope and back
        let turn = if i < 4 { beat } else { 0.5 * beat };
        let x = body::air(turn, 260.0, 900.0, true, seed);
        d.fx_until(x, t, 0.14, over);
    }
    for e in of.iter().filter(|e| e.kind == "bct_bauble" && e.t < over) {
        let i = e.i(3).clamp(0, 5) as usize;
        let by = if i < 4 { ROPES[i] } else { ROPES[i - 4] - 12 };
        let x = d.reed(&hard(Slap, high(d) + f64::from(by), 0.5 * beat), 0.7 * beat)?;
        d.own(x, near(t0 + (6.0 + i as f64) * beat, e.t), 0.48);
        let lands = e.f(8);
        if lands < over {
            d.fx_at(body::glass(79.0 - i as f64, 0.3), lands, 0.3, side(e.f(6)));
        }
    }
    Ok(())
}

/// The tree leans from `t` on, and lies at `over`: eight notes, all alone.
fn leans(d: &mut Desk, t: f64, over: f64) -> Result<(), MusicError> {
    let steps: Vec<i32> = ABOVE.iter().chain(&RUN).copied().collect();
    // (the trunk is still ringing on the first of them)
    let long = (0.25 * d.beat).min((over - t).max(0.1) / steps.len() as f64);
    let from = over.min(t + long * steps.len() as f64) - long * steps.len() as f64;
    let m = low(d);
    let mut before = None;
    for (j, by) in steps.into_iter().enumerate() {
        let at = from + long * j as f64;
        if at > over - 0.03 {
            break;
        }
        let n = m + f64::from(by);
        let u = j as f64 / 7.0;
        let x = d.reed(
            &slur(light(Normal, n, 0.97 * long, 0.75 + 0.25 * u), before),
            long + 0.05,
        )?;
        d.own_until(x, at, 0.26 + 0.44 * u * u, over);
        before = Some(n);
    }
    let x = reed::creak((over - t).max(0.1), 6.0, 40.0);
    d.fx_until(x, t, 0.22, over);
    Ok(())
}

/// The tree lies.
fn falls(d: &mut Desk, t: f64, e: &Event, end: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let pan = side(e.f(3));
    let seed = seed_at(t);
    if e.i(5) == 1 {
        home(d, t, 1.0, 4)?;
        let x = d.reed(&hard(Growl, low(d) - 12.0, 1.4 * beat), 1.5 * beat)?;
        d.own(x, t, 0.5);
        d.fx_at(body::boom(0.6, 110.0, 36.0, seed), t, 0.85, 0.0);
        let cheer = roar(1.6, seed)?;
        d.fx_at(cheer.to_vec(), t, 0.3, 0.0);
    } else {
        d.fx_at(reed::whump(seed), t, 0.75, pan);
        d.fx_at(body::boom(0.5, 100.0, 40.0, seed), t, 0.6, 0.5 * pan);
    }
    // needles
    d.fx_at(body::sand(1.1, 0.9, 0.0, seed), t, 0.34, pan);
    for (b, m, at) in [
        (0.5, 79.0, 0.5),
        (0.67, 84.0, -0.4),
        (0.83, 76.0, 0.1),
        (1.5, 81.0, -0.6),
    ] {
        if t + b * beat < end {
            d.fx_at(body::glass(m, 0.3), t + b * beat, 0.24, at);
        }
    }
    // it stays quiet for two beats more, and comes back on a one
    d.dip_slow(t + 0.02, (t + 2.0 * beat).min(end), 0.0, 0.01, 0.1 * beat);
    d.dip_slow(t + 2.0 * beat, (t + 4.0 * beat).min(end), 0.4, 0.01, 0.1 * beat);
    Ok(())
}
