//! LAST TRY, HONEST as sound. Plip: a very small apple. Three thumps, each lower, and it is as big as the enemy. The note
//! it draws this time is the dawn that opens the overture, five cellos one over the other; they stop, and there is
//! nothing at all, longer than ever. BULLSEYE!, and here comes the galop that everybody has waited for all fight long. It
//! is cut off one note before its end, the cheer with it.
//!
//! It owes three notes: 1, 2, 3, the ones its tune climbs. After a bar of nothing but a click, a blade and a string they come, twice as slow, each
//! bigger than the last: DUM, the arrow. DUM, the far corner. DUM, the two halves of the apple.
//!
//! The galop is the one of Rossini's overture (1829), from memory; the dawn is a reduction of its opening to the tones of
//! the chord. The galop has its own key, the song's home in major, and stays in it.

use bf_core::event::Event;
use bf_sound::SRF;
use bf_sound::music::{MusicError, roar};
use bf_sound::synth;
use bf_sound::voice::engine2::play::Mute;
use bf_sound::voice::engine2::play::Play;
use bf_sound::voice::engine2::play::Technique::{Arco, ColLegno, Harmonic, Martele, Pizzicato, SnapPizz};

use super::desk::{Desk, claps, dead, first, grow, hard, light, seed_at, still, thin, upto};
use super::shot::thunk;
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;

/// Beats from the start: the five cellos begin to draw, they stop, the arrow is through the apple.
const DAWN: f64 = 3.25;
const HUSH: f64 = 4.75;
const BULL: f64 = 6.0;
/// In the bar of nothing (the times of the picture): the crosshair is on the ball, the arrow comes out of the hat and is
/// held up, the bow is drawn; from then on nothing makes a sound until the first of the three notes.
const LOCKS: f64 = 13.4;
const HAT: (f64, f64) = (13.6, 14.3);
const DRAWS: (f64, f64) = (14.9, 15.55);
const QUIET: f64 = 15.6;
/// The band under the thumps, under the five cellos and the galop.
const SWELLS: f64 = 0.4;
const UNDER: f64 = 0.1;
/// How long after the start the band is back, if the fight goes on: half a bar after the last of the three notes.
const BACK: f64 = 20.0;
/// The galop, a bar of four beats: when each note comes, half steps over home, and whether it is one of the long ones.
const GALOP: [(f64, i32, bool); 12] = [
    (0.0, -5, true),
    (0.5, -5, false),
    (0.75, -5, false),
    (1.0, -5, true),
    (1.5, -5, false),
    (1.75, -5, false),
    (2.0, 0, true),
    (2.5, 2, true),
    (3.0, 4, true),
    (3.5, -5, false),
    (3.75, -5, false),
    (4.0, -5, true),
];
/// The three notes it owes, half steps over home.
const OWED: [i32; 3] = [0, 2, 4];

/// The galop's home: the song's own key, always in the same octave.
pub(super) fn home(d: &Desk) -> f64 {
    f64::from(48 + d.ctx.harmony.key_pc.rem_euclid(12))
}

/// Five cellos, one over the other from `t` on, a quarter of a beat apart, then all of them growing until `end`: the
/// dawn.
pub(super) fn dawn(d: &mut Desk, t: f64, step: f64, end: f64, loud: f64) -> Result<(), MusicError> {
    let s = d.scale(t, 36)?;
    for (j, n) in [1, 5, 8, 10, 12].into_iter().enumerate() {
        let from = t + step * j as f64;
        let secs = end - from;
        if secs < 0.08 {
            break;
        }
        let p = dead(still(grow(light(Arco, s.at(n), secs, 1.0), 0.25, 1.3)));
        let x = d.cello(&p, secs + 0.1)?;
        if j == 3 {
            d.dry_until(x, from, loud, end);
        } else {
            d.beside_until(x, from, 0.6 * loud, 0.25 * (j as f64 - 2.0), end);
        }
    }
    Ok(())
}

/// The move that began with `e`; `of` is what came of it, `until` when the next thing begins.
pub(super) fn play(d: &mut Desk, e: &Event, of: &[&Event], until: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let t0 = e.f(3);
    let at = |b: f64| t0 + b * beat;
    let over = first(of, "cec_end").map_or(until, |e| e.t).min(until).min(d.t_ko);
    // plip
    let r = d.scale(t0, 36)?.at(1);
    let x = d.cello(&light(Harmonic(4), r, 0.2, 0.8), 0.4)?;
    d.own(x, t0, 0.17);
    for e in of.iter().filter(|e| e.kind == "cec_press") {
        press(d, e.t, e.i(3).clamp(0, 2) as usize)?;
    }
    // five cellos draw
    let hush = at(HUSH).min(over);
    if at(DAWN) < hush {
        dawn(d, at(DAWN), 0.25 * beat, hush, 0.5)?;
        let secs = hush - at(3.0);
        d.fx_until(
            body::creak(secs + 0.2, 6.0, 40.0, 220.0, seed_at(t0)),
            at(3.0),
            0.2,
            hush,
        );
    }
    let bull = first(of, "cec_bull").map(|e| e.t);
    let galop = bull.map_or(over, |t| if (t - at(BULL)).abs() < 0.06 { at(BULL) } else { t });
    d.dip_slow(t0 + 0.5 * beat, hush, SWELLS, beat, 0.01);
    d.dip(hush, galop, 0.0);
    if bull.is_none() {
        d.rest(t0 - 0.05, over + 0.1);
        return Ok(());
    }
    bullseye(d, galop)?;
    let cut = first(of, "cec_cut").map_or(over, |e| e.t.min(at(11.9))).max(galop);
    gallops(d, galop, cut)?;
    d.dip_slow(galop + 0.01, cut, UNDER, 0.005, 0.004);
    if cut >= over {
        d.rest(t0 - 0.05, over + 0.1);
        return Ok(());
    }
    // the enemy comes down from its last hop, and hears itself do it
    if at(12.0) < over {
        d.fx_at(body::wood(76.0), at(12.0), 0.09, -d.pan);
    }
    second_arrow(d, &at, over);
    let dums: Vec<(f64, i64)> = of
        .iter()
        .filter(|e| e.kind == "cec_dum")
        .map(|e| (e.t, e.i(3)))
        .collect();
    for (i, &(t, n)) in dums.iter().enumerate() {
        let next = dums.get(i + 1).map_or(f64::MAX, |d| d.0);
        dum(d, t, n.clamp(0, 2) as usize, next)?;
    }
    // (the last of the three is a note in major; the band comes back when it has rung out)
    let third = dums.iter().any(|&(_, n)| n >= 2);
    let back = if third { at(BACK) } else { over.max(cut) };
    d.dip(cut, back.min(d.t_ko.max(cut)), 0.0);
    d.rest(t0 - 0.05, back);
    Ok(())
}

/// In the bar of nothing: the crosshair clicks on to the ball, the blade comes out of the hat, the bow is drawn. `at`: the
/// time of a beat.
fn second_arrow(d: &mut Desk, at: &impl Fn(f64) -> f64, over: f64) {
    let seed = seed_at(at(LOCKS));
    let sounds = [
        (LOCKS, body::wood(88.0), 0.2, -d.pan),
        (LOCKS + 0.12, body::wood(83.0), 0.16, -d.pan),
        (
            HAT.0,
            synth::whoosh(at(HAT.1) - at(HAT.0), 1500.0, 7000.0, true, seed),
            0.24,
            d.pan,
        ),
        (HAT.1, body::glass(98.0, 0.7), 0.26, d.pan),
        (
            DRAWS.0,
            body::creak(at(DRAWS.1) - at(DRAWS.0), 8.0, 50.0, 260.0, seed),
            0.24,
            d.pan,
        ),
    ];
    for (b, x, loud, pan) in sounds {
        if at(b) < over {
            let x = upto(x, at(QUIET).min(over) - at(b), 0.02);
            d.fx_at(x, at(b), loud, pan);
        }
    }
}

/// The apple swells, for the `i`th time: a thump, lower each time.
fn press(d: &mut Desk, t: f64, i: usize) -> Result<(), MusicError> {
    let m = match i {
        0 => d.scale(t, 48)?.at(5) - 12.0,
        1 => d.scale(t, 36)?.at(3),
        _ => d.scale(t, 36)?.at(1),
    };
    let x = d.cello(&hard(SnapPizz, m, 0.5), 0.9)?;
    d.own(x, t, [0.4, 0.55, 0.75][i]);
    let (secs, f0, f1) = [(0.25, 150.0, 60.0), (0.32, 125.0, 48.0), (0.45, 105.0, 38.0)][i];
    d.fx_at(
        body::boom(secs, f0, f1, seed_at(t)),
        t,
        [0.45, 0.6, 0.8][i],
        -0.5 * d.pan,
    );
    // (its skin stretches)
    d.fx_at(
        body::boink(50.0 - 5.0 * i as f64, 57.0 - 5.0 * i as f64),
        t + 0.03,
        0.2,
        -d.pan,
    );
    if i == 2 {
        d.fx_at(reed::whump(seed_at(t)), t, 0.5, -d.pan);
    }
    Ok(())
}

/// The arrow goes through the apple, and the house is up.
fn bullseye(d: &mut Desk, t: f64) -> Result<(), MusicError> {
    let low = home(d) - 5.0;
    thunk(d, t, low, 2, 1.0)?;
    d.fx(body::boom(0.5, 120.0, 36.0, seed_at(t) + 3), t, 0.6);
    d.fx(body::splat(seed_at(t) + 1), t, 0.45);
    d.fx_at(synth::crash(1.2), t, 0.3, 0.0);
    Ok(())
}

/// The galop from `t` until everything is cut off at `cut`, the last cheer with it.
fn gallops(d: &mut Desk, t: f64, cut: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let h = home(d);
    // (a cheer dies away: the second one keeps it up until the cut)
    let long = 16.0 * beat;
    for (j, from) in [0.0, 2.0, 4.0].into_iter().enumerate() {
        let x = roar(long, seed_at(t) + 7 * j as u64)?;
        let from = t + from * beat;
        let x = upto(x, cut.min(d.t_ko) - from, super::desk::CHOP);
        let pan = [0.0, -0.4, 0.4][j];
        d.fx_at(x, from, [1.0, 0.65, 0.75][j], pan);
    }
    let mut notes = Vec::new();
    for bar in 0..2 {
        for &(b, by, long) in &GALOP[..11] {
            notes.push((4.0 * f64::from(bar) + b, by, long));
        }
    }
    for (b, by, long) in notes {
        let from = t + b * beat;
        if from > cut - 0.03 {
            break;
        }
        // (the first one is under the THUNK already)
        let m = h + f64::from(by);
        let (dur, vel, accent, loud) = if long {
            (0.42 * beat, 0.97, 0.8, 0.64)
        } else {
            (0.2 * beat, 0.75, 0.25, 0.47)
        };
        let short = |technique, m: f64| Play {
            mute: Mute::Clipped,
            accent,
            ..light(technique, m, dur, vel)
        };
        let x = d.cello(&short(Martele, m), dur + 0.12)?;
        d.beside_until(x.clone(), from, 1.15 * loud, d.pan, cut);
        d.own_until(x, from, 0.45 * loud, cut);
        let x = d.cello(&short(Martele, m + 12.0), dur + 0.12)?;
        d.beside_until(x, from, 1.1 * loud, -0.35, cut);
        let x = d.cello(&dead(light(Pizzicato, m + 24.0, dur, vel)), dur + 0.12)?;
        d.beside_until(x, from, 0.45 * loud, 0.35, cut);
        // the horse
        let hoof = body::wood(if long { 64.0 } else { 69.0 });
        d.fx_until(hoof, from, if long { 0.26 } else { 0.18 }, cut);
    }
    // oom-pah
    let mut j = 0;
    loop {
        let from = t + 0.5 * f64::from(j) * beat;
        if from > cut - 0.03 {
            break;
        }
        if j % 2 == 0 {
            // (on the 5 while the tune is on it, home when it climbs)
            let climbs = (j / 2) % 4 >= 2;
            let m = if climbs { h - 12.0 } else { (h - 17.0).max(36.0) };
            let m = if !climbs && h - 17.0 < 36.0 { h - 5.0 } else { m };
            let x = d.cello(&dead(hard(Pizzicato, m, 0.3 * beat)), 0.35 * beat)?;
            d.beside_until(x, from, 0.62, 0.1, cut);
            d.fx_until(body::boom(0.16, 130.0, 55.0, seed_at(from)), from, 0.54, cut);
            if j >= 2 {
                d.fx_until(claps(j as u64), from, 0.5, cut);
            }
        } else {
            for m in [h + 4.0, h + 7.0] {
                let x = d.cello(&dead(light(Pizzicato, m, 0.2 * beat, 0.8)), 0.3 * beat)?;
                d.beside_until(x, from, 0.19, -0.1, cut);
            }
            d.fx_until(synth::snare(0.05), from, 0.2, cut);
        }
        j += 1;
    }
    Ok(())
}

/// One of the three notes it owes, `i` = 0 to 2, stopped dead before the next one: each bigger than the last, by who
/// plays along.
fn dum(d: &mut Desk, t: f64, i: usize, next: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let h = home(d) + f64::from(OWED[i]);
    let last = i == 2;
    let stop = if last { f64::MAX } else { (t + 0.6 * beat).min(next) };
    let chop = |x: Vec<f64>| if last { x } else { upto(x, stop - t, 0.02) };
    let secs = if last { 1.6 } else { 0.9 };
    let grown = [0.54, 0.7, 1.0][i];
    // (the string and the bow at once, an octave apart; the low one is as low as it goes)
    let low = if h - 12.0 < 36.0 { h } else { h - 12.0 };
    let x = d.cello(&hard(SnapPizz, h, 0.8), secs)?;
    d.own(chop(x), t, grown);
    let x = d.cello(&hard(SnapPizz, low, 0.8), secs)?;
    d.beside(chop(x), t, 0.32 * grown, 0.0);
    let bowed = if last { 1.0 } else { 0.55 } * beat;
    let x = d.cello(&hard(Martele, low, bowed), bowed + 0.3)?;
    d.beside(chop(x), t, 0.26 * grown, -0.2);
    let x = d.cello(&hard(Martele, h + 12.0, bowed), bowed + 0.3)?;
    d.beside(chop(x), t, 0.18 * grown, 0.2);
    let x = d.cello(&dead(hard(ColLegno, h + 12.0, 0.2)), 0.3)?;
    d.beside(x, t, 0.24 * grown, d.pan);
    let seed = seed_at(t);
    let (len, f0, f1) = [(0.3, 150.0, 50.0), (0.38, 135.0, 45.0), (0.55, 120.0, 36.0)][i];
    d.fx_at(body::boom(len, f0, f1, seed), t, grown, 0.0);
    match i {
        0 => d.fx(reed::whump(seed), t, 0.4),
        1 => {
            // the far corner takes it: the ropes, all three
            d.fx_at(body::wood(43.0), t, 0.5, -d.pan);
            let x = body::creak(0.5 * beat, 46.0, 16.0, 400.0, seed);
            d.fx_at(x, t + 0.03, 0.3, -d.pan);
        }
        _ => {
            // the halves of the apple, like two cymbals; and the house
            for (j, step) in [0, 4, 7, 12, 16].into_iter().enumerate() {
                // (a major chord on home, its 3 on top: the note it owes)
                let m = home(d) - 12.0 + f64::from(step);
                let m = if m < 36.0 { m + 12.0 } else { m };
                let p = Play {
                    accent: 1.0,
                    ..grow(light(Arco, m, 2.0 * beat, 1.0), 1.3, 0.35)
                };
                let x = d.cello(&p, 2.0 * beat + 0.4)?;
                d.beside(x, t, 0.66, 0.25 * (j as f64 - 2.0));
            }
            d.fx_at(body::splat(seed), t, 1.0, 0.0);
            d.fx_at(body::boom(0.7, 90.0, 30.0, seed + 5), t, 0.8, 0.0);
            d.fx_at(body::crunch(0.35, seed), t, 0.7, 0.0);
            d.fx_at(thin(&synth::crash(1.4), 900.0), t, 0.95, 0.0);
            d.fx_at(synth::clap(), t, 0.5, 0.0);
            let mut x = roar(6.0 * beat, seed)?;
            let n = x.len() as f64;
            for (i, v) in x.iter_mut().enumerate() {
                *v *= (i as f64 / (0.12 * SRF)).min(1.0) * (1.0 - i as f64 / n);
            }
            d.fx_at(x, t, 0.55, 0.0);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bar the galop is cut in stops before the note it is on its way to, and the three notes it owes are the ones
    /// that climb in its first bar.
    #[test]
    fn the_notes_it_owes_are_the_tunes_own() {
        let climb: Vec<i32> = GALOP
            .iter()
            .filter(|n| (2.0..3.5).contains(&n.0))
            .map(|n| n.1)
            .collect();
        assert_eq!(climb, OWED);
        assert!(GALOP.windows(2).all(|w| w[0].0 < w[1].0));
    }
}
