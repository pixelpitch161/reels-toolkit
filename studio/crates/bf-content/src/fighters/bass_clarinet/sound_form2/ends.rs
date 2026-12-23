//! What the ballerina sounds like around the fight: on the card, in the count, in its last bow and in its long death.
//!
//! The run comes before its name, and its name is the home note. (On the left of the card its name is the first thing in
//! the video, so the run is the last: the video goes round on it.) When it has won it asks once more, comes down, and the
//! home note is its ball on the floor; and at the very end there it is again, as high and as small as it goes. When it
//! has lost, it comes down as slowly as it can, twice, and never gets home.
//!
//! The times of the two ends are those of the picture (`form2/finale.rs`).

use bf_sound::music::{MusicError, hiss};
use bf_sound::voice::engine2::play::Technique::{BackTongue, Flutter, Growl, Normal, Slap};

use super::super::form2::finale;
use super::desk::{Desk, grow, hard, light, seed_at, slur, waver};
use super::tune::{ABOVE, QUESTION, RUN, ask, click, home, low, runs};
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;

/// Its name on the card, at `t`.
pub(super) fn card(d: &mut Desk, t: f64) -> Result<(), MusicError> {
    if t >= d.beat {
        runs(d, t - d.beat, &RUN, 0.25 * d.beat, (0.4, 0.55), t)?;
    }
    // (a frame late when the video begins with it: it loops from a quiet end to here, and a pop on its first sample
    // is a step)
    home(d, if t < 0.03 { t + 0.03 } else { t }, 1.0, 2)
}

/// The last beat of the video, when its name is the first thing in it.
pub(super) fn round_again(d: &mut Desk) -> Result<(), MusicError> {
    let end = d.ctx.show.grid.dur;
    runs(d, end - d.beat, &RUN, 0.25 * d.beat, (0.36, 0.5), end - 0.02)
}

/// The count: a leg, a tutu, a tiara.
pub(super) fn count(d: &mut Desk) -> Result<(), MusicError> {
    let grid = &d.ctx.show.grid;
    let beat = grid.beat;
    let [three, two, one] = [grid.count[0].0, grid.count[1].0, grid.count[2].0];
    let leg = 0.5 * (three + two);
    for (t, by, loud) in [(leg, RUN[1], 0.46), (two, RUN[0], 0.52)] {
        let x = d.reed(&hard(Slap, low(d) + f64::from(by), 0.25 * beat), 0.4 * beat)?;
        d.own(x, t, loud);
    }
    d.fx(body::boink(48.0, 62.0), leg, 0.6);
    click(d, leg + 0.13, 7, 0.5)?;
    d.fx(reed::whump(seed_at(two)), two, 0.9);
    d.fx(body::sand(0.3, 0.6, 0.0, seed_at(two)), two + 0.02, 0.4);
    d.fx(body::air(0.26, 700.0, 2600.0, false, seed_at(one)), one - 0.26, 0.24);
    d.fx(reed::tink(), one, 0.8);
    d.fx(body::silver(86.0), one, 0.6);
    d.fx(body::glass(84.0, 0.4), one, 0.5);
    // the first notes of its tune, and it stands
    for (j, by) in [3, 0].into_iter().enumerate() {
        ask(d, one + (0.5 + 0.25 * j as f64) * beat, by, 0.22 * beat, 0.52)?;
    }
    Ok(())
}

/// It has won.
pub(super) fn won(d: &mut Desk) -> Result<(), MusicError> {
    let grid = &d.ctx.show.grid;
    let (beat, glide, hs) = (grid.beat, grid.t_glide, d.ctx.show.t_hs);
    let w = finale::won((glide - hs).max(0.3));
    let end = hs + w.home;
    if hs + w.bonk > end {
        return Ok(());
    }
    // the curtain
    let [closes, shut] = w.shut.map(|t| hs + t);
    d.fx_at(
        body::air(shut - closes, 260.0, 900.0, false, seed_at(closes)),
        closes,
        0.3,
        0.0,
    );
    d.fx_at(hiss(0.2, seed_at(shut), 200.0, 1500.0, 0.08)?.to_vec(), shut, 0.2, 0.0);
    // the whole first bar, the answer, and its ball on the floor
    let bonk = hs + w.bonk;
    for &(b, by, long) in QUESTION[0] {
        let t = bonk + (b - 4.0) * beat;
        if t > hs + 0.25 {
            ask(d, t, by, long * beat, 0.46)?;
        }
    }
    runs(d, bonk - beat, &RUN, 0.25 * beat, (0.5, 0.6), bonk)?;
    home(d, bonk, 1.0, 4)?;
    // the solo has begun, on the same clarinet: it waits until the ball is on the floor, and the band steps back
    d.rest(hs + 0.25, (bonk + beat).min(end));
    d.dip_slow(bonk - 3.0 * beat, bonk, 0.5, 0.3 * beat, 0.01);
    d.fx(body::wood(41.0), bonk, 0.5);
    let up = hs + w.up;
    let long = (up - bonk).max(0.2) + 0.5 * beat;
    let p = waver(grow(hard(Growl, low(d) - 12.0, long), 0.9, 0.3), 14.0, 5.5);
    let x = d.reed(&p, long + 0.1)?;
    d.beside_until(x, bonk, 0.3, 0.0, end);
    // roses, more and more of them, until it is a heap
    let [from, to] = w.roses.map(|t| hs + t);
    for j in 0..11 {
        let u = f64::from(j) / 10.0;
        let t = from + (to - from) * (1.0 - (1.0 - u) * (1.0 - 0.35 * u));
        if t < end && (t - bonk).abs() > 0.08 {
            let side = [-0.4, 0.3, -0.1, 0.5, 0.0][j as usize % 5];
            d.fx_at(reed::tink(), t, 0.12 + 0.04 * f64::from(j % 3), side);
            d.fx_at(body::sand(0.1, 0.5, 0.0, seed_at(t)), t, 0.1, side);
        }
    }
    // the last note but one, and home: the smallest there is
    if let Some([out, rose, _]) = w.leg {
        ask(d, hs + out, -1, (rose - out).min(0.8 * beat), 0.4)?;
        d.fx(body::silver(74.0), hs + out, 0.16);
        let (out, rose) = (hs + out, hs + rose);
        if rose < end {
            ask(d, rose, 0, 0.6 * beat, 0.46)?;
        }
        let done = (rose + 0.8 * beat).min(end);
        d.rest(out - 0.1, done);
        d.dip_slow(out - 0.1, done, 0.4, 0.1, 0.2);
    }
    // out it comes, in a new skirt
    if let Some(&[t, _]) = w.dances.first() {
        let t = hs + t;
        d.fx(reed::whump(seed_at(t)), t, 0.4);
        d.fx(body::sand(0.5, 0.6, 0.0, seed_at(t)), t, 0.2);
        d.fx(body::silver(86.0), t + 0.12, 0.3);
        d.fx(reed::tink(), t + 0.12, 0.3);
    }
    // a heap that curtsies
    for [a, z] in w.dances {
        let deep = hs + 0.5 * (a + z);
        if deep < end - 0.1 {
            click(d, hs + a, 7, 0.14)?;
            d.fx(reed::whump(seed_at(deep)), deep, 0.26);
            d.fx(body::sand(0.25, 0.5, 0.0, seed_at(deep)), deep, 0.12);
        }
    }
    Ok(())
}

/// The answer as slowly as it can be played, from `t` to `end`: four notes, each falling into the next.
fn sinks(d: &mut Desk, t: f64, end: f64, loud: f64, cents: f64) -> Result<(), MusicError> {
    let long = (end - t) / RUN.len() as f64;
    if long < 0.06 {
        return Ok(());
    }
    let mut before = None;
    for (j, by) in RUN.into_iter().enumerate() {
        let m = low(d) + f64::from(by);
        let u = j as f64 / 3.0;
        let p = waver(slur(light(Normal, m, 0.97 * long, 0.9 - 0.15 * u), before), cents, 5.0);
        let x = d.reed(&grow(p, 1.0, 0.75), long + 0.06)?;
        d.own_until(x, t + long * j as f64, loud * (1.0 - 0.35 * u), end);
        before = Some(m);
    }
    Ok(())
}

/// Its pieces fly together again: the run, backwards. It is going up on its toe already.
pub(super) fn again(d: &mut Desk) -> Result<(), MusicError> {
    let grid = &d.ctx.show.grid;
    let (t, room) = (grid.t_reassemble, grid.t_glide - grid.t_reassemble);
    let notes: Vec<i32> = ABOVE.iter().chain(&RUN).rev().copied().collect();
    for (j, by) in notes.iter().enumerate() {
        let at = d.ctx.q16(t + room * j as f64 / notes.len() as f64);
        let x = d.reed(&light(BackTongue, low(d) + f64::from(*by), 0.12, 0.7), 0.18)?;
        d.own(x, at, 0.2);
    }
    Ok(())
}

/// It has lost, and takes its time over it.
pub(super) fn lost(d: &mut Desk) -> Result<(), MusicError> {
    let grid = &d.ctx.show.grid;
    let hs = d.ctx.show.t_hs;
    let l = finale::lost((grid.t_reassemble - hs).max(0.2), (grid.t_glide - hs).max(0.3));
    let at = |t: f64| hs + t;
    // a plate of its skirt, another one, another one
    for j in 0..4 {
        let t = at(l.plates[0] + (l.plates[1] - l.plates[0]) * f64::from(j) / 3.0);
        d.fx(body::wood(57.0 - 3.0 * f64::from(j)), t, 0.4);
        d.fx(body::sand(0.12, 0.5, 0.0, seed_at(t)), t, 0.14);
    }
    match l.first {
        Some([dead, up, over]) => {
            sinks(d, at(l.plates[0]), at(dead), 0.6, 20.0)?;
            d.dip_slow(at(l.plates[0]), at(dead) + 0.1, 0.4, 0.1, 0.1);
            d.fx(reed::whump(seed_at(at(dead))), at(dead), 0.4);
            // no. Not here
            d.fx(reed::creak(0.45 * (over - up), 8.0, 34.0), at(up), 0.24);
            for u in [0.5, 0.68, 0.86] {
                click(d, at(up + (over - up) * u), 7, 0.22)?;
            }
            sinks(d, at(over), at(l.flat), 0.56, 45.0)?;
            // (the winner has begun to play. It is not over yet)
            d.dip_slow(at(up), at(l.flat), 0.5, 0.2, 0.05);
        }
        None => {
            sinks(d, at(l.plates[0]), at(l.flat), 0.6, 30.0)?;
            d.dip_slow(at(l.plates[0]), at(l.flat) + 0.1, 0.4, 0.1, 0.1);
        }
    }
    d.fx(reed::whump(seed_at(at(l.flat))), at(l.flat), 0.5);
    // the leg, and the last note but one: it trembles, and that is where it ends
    let (leg, fallen) = (at(l.leg), at(l.fallen));
    let long = fallen - leg;
    if long > 0.12 {
        let p = waver(
            grow(light(Flutter, low(d) + f64::from(RUN[3]), long, 0.85), 0.5, 1.0),
            35.0,
            6.5,
        );
        let x = d.reed(&p, long + 0.05)?;
        d.own_until(x, leg, 0.5, fallen);
        d.dip_slow(leg, fallen + 0.2, 0.4, 0.15, 0.1);
    }
    d.fx(body::sand(0.2, 0.7, 0.0, seed_at(at(l.catch))), at(l.catch), 0.2);
    for j in 0..3 {
        d.fx(
            reed::tink(),
            at(l.catch) + 0.08 * f64::from(j),
            0.26 - 0.06 * f64::from(j),
        );
    }
    d.fx(reed::whump(seed_at(fallen)), fallen, 0.46);
    // and only now the glass
    d.fx(body::cracks(0.2, 6, seed_at(at(l.crack))), at(l.crack), 0.36);
    d.fx(body::shatter(seed_at(at(l.breaks))), at(l.breaks), 0.6);
    d.dip_slow(at(l.crack) - 0.02, at(l.breaks) + 0.3, 0.35, 0.02, 0.2);
    // the leg is not done: the last note but one again, and down
    for [a, b] in l.encores {
        let (a, down) = (at(a), at(a + 0.82 * (b - a)));
        let long = down - a;
        let p = waver(
            grow(light(Flutter, low(d) + f64::from(RUN[3]), long, 0.7), 0.4, 1.0),
            35.0,
            6.5,
        );
        let x = d.reed(&p, long + 0.05)?;
        d.own_until(x, a, 0.3, down);
        d.fx(reed::whump(seed_at(down)), down, 0.36);
        d.fx(reed::tink(), down + 0.05, 0.14);
    }
    Ok(())
}
