//! What the Cello of the second form sounds like around the fight: on the card, in the count, when it has won and when it
//! has lost.
//!
//! On the card it does in two beats what it will do all evening: it draws, it is quiet, THUNK. When it wins, the galop
//! comes to its end at last, 1 3 1, and it eats the fruit. When it loses, the string goes, the bow is a cello's bow
//! again, the hat falls down, the fruit rolls over and sits down on it; and then the arrow it shot into the sky comes
//! down, THUNK, into the fruit.
//!
//! The times of the two ends are those of the picture (`form2/finale.rs`), which plays them faster where the end of a
//! fight is short.

use bf_sound::music::{MusicError, hiss};
use bf_sound::synth;
use bf_sound::voice::engine2::play::Play;
use bf_sound::voice::engine2::play::Technique::{Arco, ColLegno, LeftHandPizz, Pizzicato, SnapPizz};

use super::desk::{Desk, dead, grow, hard, light, seed_at, slide, still, thin};
use super::last::dawn;
use super::shot::{thunk, uh_oh};
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;
use crate::fighters::horn::sound::snap;

/// Seconds from the end of the freeze, at the picture's own pace: the fruit is put down in front of it, its three bites,
/// OOPS., the worm's white flag.
const SERVED: f64 = 2.06;
const BITES: [f64; 3] = [2.75, 4.7, 6.7];
const OOPS: f64 = 7.75;
/// The hat of a Cello that lost is on the floor; the fruit leaves the winner's head, sits down on the hat; how long after
/// the first second the arrow comes down.
const HAT: f64 = 0.95;
const LEAVES: f64 = 1.45;
const PLOPS: f64 = 2.95;
const FALLS: f64 = 2.9;

/// How fast an end is played when it has `room` seconds and wants `wants`: 1 at its own pace.
fn squeeze(room: f64, wants: f64) -> f64 {
    ((room - 1.9) / (wants - 1.9)).clamp(0.25, 1.0)
}

/// Its name on the card, at `t`: it draws, it is quiet, THUNK.
pub(super) fn card(d: &mut Desk, t: f64) -> Result<(), MusicError> {
    // (a frame late: the video loops from a quiet end to here, and a pop on its first sample is a step)
    let t = t + 0.03;
    let beat = d.beat;
    let r = d.scale(t, 36)?.at(1);
    let x = d.cello(&hard(SnapPizz, r, 0.5), 0.9)?;
    d.own(x, t, 0.55);
    d.fx(body::wood(50.0), t, 0.45);
    d.fx(body::boom(0.25, 130.0, 50.0, seed_at(t)), t, 0.4);
    dawn(d, t, 0.2 * beat, t + 1.1 * beat, 0.42)?;
    let m = r + if r < 42.0 { 12.0 } else { 0.0 };
    thunk(d, t + 1.5 * beat, m, 0, 0.85)
}

/// Its spike, a knock on every number of the count; on the last one it draws, into FIGHT!.
pub(super) fn count(d: &mut Desk) -> Result<(), MusicError> {
    let grid = &d.ctx.show.grid;
    let beat = grid.beat;
    let r = d.scale(grid.bar, 36)?.at(1);
    for (j, (t, _)) in grid.count.iter().take(3).enumerate() {
        let x = d.cello(&dead(hard(ColLegno, r, 0.2)), 0.3)?;
        d.own(x, *t, 0.36 + 0.05 * j as f64);
        d.fx(body::wood(50.0 + 2.0 * j as f64), *t, 0.4);
        let x = d.cello(&dead(hard(Pizzicato, r + 12.0, 0.15)), 0.3)?;
        d.beside(x, *t, 0.14, d.pan);
    }
    let fight = grid.count[3].0;
    let from = grid.count[2].0 + 0.3 * beat;
    let stop = fight - 0.12 * beat;
    if stop - from > 0.1 {
        let m = d.scale(fight, 48)?.at(5) - 12.0;
        let p = dead(still(grow(light(Arco, m, stop - from, 1.0), 0.1, 1.3)));
        let x = d.cello(&p, stop - from + 0.1)?;
        d.own_until(x, from, 0.36, stop);
    }
    let m = d.scale(fight, 48)?.at(1);
    let x = d.cello(&hard(SnapPizz, m, 0.6), 1.0)?;
    d.own(x, fight, 0.66);
    Ok(())
}

/// It won: the last three notes of the galop, 1 3 1, on the chord the band is on; and later it eats.
pub(super) fn won(d: &mut Desk, tw: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let s = d.scale(tw, 48)?;
    for (j, step) in [1, 3, 1].into_iter().enumerate() {
        let t = tw + 0.5 * beat * j as f64;
        let last = j == 2;
        let ring = if last { 1.2 } else { 0.4 * beat };
        for (m, loud) in [(s.at(step), 0.34), (s.at(step) + 12.0, 0.17)] {
            let x = d.cello(&hard(SnapPizz, m, ring), ring + 0.2)?;
            d.beside(x, t, loud, 0.0);
        }
        if last {
            let x = d.cello(&hard(SnapPizz, s.at(1) - 12.0, 0.8), 1.4)?;
            d.beside(x, t, 0.34, 0.0);
            d.fx(body::boom(0.3, 130.0, 48.0, seed_at(t)), t, 0.5);
        }
    }
    let grid = &d.ctx.show.grid;
    let hs = d.ctx.show.t_hs;
    let q = squeeze(grid.t_glide - hs - 0.3, 8.9);
    let at = |x: f64| hs + 2.0 + (x - 2.0) * q;
    let last = grid.t_glide;
    // (it does not eat a cherry: there is a small apple for it, or nothing to hear)
    d.fx(body::boink(60.0, 55.0), hs + SERVED, 0.22);
    for (j, b) in BITES.into_iter().enumerate() {
        let t = at(b);
        if t > last || (j == 1 && q < 0.55) {
            continue;
        }
        d.fx(body::crunch(0.35, seed_at(t)), t, 0.62);
        // it chews
        for i in 0..3 {
            let t = t + 0.36 + 0.2 * f64::from(i);
            d.fx(
                thin(&body::crunch(0.1, seed_at(t)), 700.0),
                t,
                0.13 - 0.03 * f64::from(i),
            );
        }
        // the worm has some too
        if j == 0 && q > 0.55 {
            for u in [1.15, 1.6] {
                let t = at(b) + u * q;
                d.fx(thin(&body::crunch(0.12, seed_at(t)), 1400.0), t, 0.15);
            }
        }
    }
    let t = at(OOPS);
    if t + 0.3 < last {
        let s = d.scale(t, 48)?;
        for (j, step) in [3, 1].into_iter().enumerate() {
            let x = d.cello(&light(LeftHandPizz, s.at(step), 0.25, 0.7), 0.6)?;
            d.beside(x, t + 0.25 * beat * j as f64, 0.18, 0.0);
        }
    }
    Ok(())
}

/// It lost.
pub(super) fn lost(d: &mut Desk) -> Result<(), MusicError> {
    let t = d.ctx.show.t_hs;
    let q = squeeze(d.ctx.show.grid.t_reassemble - t, 5.6);
    let at = |x: f64| t + 1.0 + (x - 1.0) * q;
    let s = d.scale(t, 48)?;
    // the string goes, and the bow springs straight
    let x = d.cello(&hard(SnapPizz, s.at(8), 0.5), 0.8)?;
    d.own(x, t, 0.9);
    d.fx(snap(seed_at(t)), t, 0.62);
    let over = HAT - 0.1;
    let p = Play {
        accent: 0.7,
        ..slide(grow(light(Arco, s.at(1), over, 1.0), 1.0, 0.2), -1200.0, over)
    };
    let x = d.cello(&p, over + 0.05)?;
    d.own_until(x, t + 0.05, 0.42, t + HAT);
    // its hat
    let down = t + HAT;
    d.fx(hiss(0.3, seed_at(down), 300.0, 1800.0, 0.1)?, down, 0.2);
    d.fx(reed::whump(seed_at(down)), down, 0.24);
    // the fruit leaves the winner, rolls over and sits down on it
    let (leaves, plops) = (at(LEAVES), at(PLOPS));
    let long = plops - leaves;
    d.fx_at(body::boink(55.0, 62.0), leaves, 0.2, -d.pan);
    let (floor, hops) = (leaves + 0.27 * long, plops - 0.26 * long);
    d.fx_at(reed::whump(seed_at(floor)), floor, 0.2, -d.pan);
    for j in 0..4 {
        let u = f64::from(j) / 4.0;
        d.fx_at(
            body::wood(53.0 - f64::from(j)),
            floor + (0.12 + u) * (hops - floor),
            0.16,
            -d.pan * (1.0 - 2.0 * u),
        );
    }
    d.fx(body::boink(50.0, 60.0), hops, 0.2);
    d.fx(body::boink(55.0, 43.0), plops, 0.42);
    d.fx(body::splat(seed_at(plops)), plops, 0.24);
    // out of the sky, at last: it has hit the fruit
    let falls = t + 1.0 + FALLS * q;
    let x = synth::whoosh(0.4, 700.0, 5000.0, false, seed_at(falls));
    d.fx_until(x, falls - 0.42, 0.3, falls - 0.04);
    let m = d.scale(falls, 48)?.at(1);
    thunk(d, falls, m, 0, 0.7)?;
    let x = d.cello(&dead(light(ColLegno, m + 24.0, 0.1, 0.9)), 0.2)?;
    d.beside(x, falls + 0.12, 0.12, d.pan);
    d.fx(body::silver(88.0), falls + 0.12, 0.26);
    if q > 0.6 {
        uh_oh(d, falls + 0.75 * d.beat, 0.24)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_end_is_played_faster_and_never_backwards() {
        assert_eq!(squeeze(100.0, 8.9), 1.0);
        assert_eq!(squeeze(0.0, 8.9), 0.25);
        assert!(BITES.windows(2).all(|w| w[0] < w[1]) && OOPS > BITES[2]);
    }
}
