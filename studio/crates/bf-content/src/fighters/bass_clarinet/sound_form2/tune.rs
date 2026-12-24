//! What it plays: the question, the answer, and the low home note.
//!
//! The question is the celesta's tune from the Dance of the Sugar Plum Fairy (Tchaikovsky, 1892), written down from memory
//! and moved to the song's key: four bars of four beats, one for each attack. Its horn has no patience for the last beat
//! of a bar, where it comes in with its answer; so the note that belongs there is missing, and it is the enemy who plays
//! it, with its face, on the held shoe. The answer is our own: the bass clarinet's in the ballet runs down there too, on
//! other notes.

use bf_sound::music::MusicError;
use bf_sound::voice::engine2::play::Technique::{BackTongue, Growl, KeyClick, Normal, Slap};
use bf_sound::voice::engine2::play::{Mute, Play};
use bf_sound::voice::pp;

use super::desk::{Desk, hard, light, seed_at, slur};
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;
use crate::fighters::shared::slap::{DUR, slap};

/// A bar of the question: the beat of each note from the bar's first, half steps over home, beats held.
type Bar = &'static [(f64, i32, f64)];

/// The question, without the last beat of each bar.
pub(super) const QUESTION: [Bar; 4] = [
    &[(1.0, 3, 0.5), (1.5, 0, 0.5), (2.0, 3, 1.0)],
    &[(0.0, -1, 1.0), (1.0, 0, 1.0), (2.0, -2, 0.5), (2.5, -2, 0.5)],
    &[
        (0.0, -3, 0.5),
        (0.5, -3, 0.5),
        (1.0, -3, 1.0),
        (2.0, -4, 0.5),
        (2.5, -4, 0.5),
    ],
    &[
        (0.0, -5, 0.5),
        (0.5, 0, 0.5),
        (1.0, -4, 0.5),
        (1.5, 0, 0.5),
        (2.0, -5, 1.0),
    ],
];
/// The note its answer cuts off in each bar. (In the last bar the run belongs where it is; there it is the bar's last note
/// once more.)
pub(super) const CUT_OFF: [i32; 4] = [2, -2, -4, -5];
/// The answer, half steps over the low home: 5, 4, 3, 2 of the minor scale, and what the longest run has before them.
pub(super) const RUN: [i32; 4] = [7, 5, 3, 2];
pub(super) const ABOVE: [i32; 4] = [14, 12, 10, 8];
/// The answer to three turns: two notes for each.
pub(super) const LONGER: [i32; 6] = [10, 8, 7, 5, 3, 2];

/// The home of the question, of the answer, and the low one under it.
pub(super) fn high(d: &Desk) -> f64 {
    d.home(60)
}

pub(super) fn low(d: &Desk) -> f64 {
    d.home(48)
}

/// One note of the question, `by` half steps from its home, `secs` long: a small reed, and a celesta two octaves up.
pub(super) fn ask(d: &mut Desk, t: f64, by: i32, secs: f64, loud: f64) -> Result<(), MusicError> {
    let m = high(d) + f64::from(by);
    let p = Play {
        mute: Mute::Clipped,
        ..light(BackTongue, m, 0.8 * secs, 0.8)
    };
    let x = d.reed(&p, secs + 0.05)?;
    d.own(x, t, loud);
    d.fx(body::glass(m + 24.0, 0.45), t, 0.6 * loud);
    Ok(())
}

/// The keys under its fingers, a click; its feet are the same sound.
pub(super) fn click(d: &mut Desk, t: f64, by: i32, loud: f64) -> Result<(), MusicError> {
    let x = d.reed(&light(KeyClick, low(d) + f64::from(by), 0.08, 0.9), 0.12)?;
    d.beside(x, t, loud, d.pan);
    Ok(())
}

/// Notes `secs` apart, `steps` half steps over the low home, slurred, growing from `from` to `to`, all of it over at `end`.
pub(super) fn runs(
    d: &mut Desk,
    t: f64,
    steps: &[i32],
    secs: f64,
    (from, to): (f64, f64),
    end: f64,
) -> Result<(), MusicError> {
    let home = low(d);
    let mut before = None;
    for (j, &by) in steps.iter().enumerate() {
        let at = t + secs * j as f64;
        if at > end - 0.03 {
            break;
        }
        let m = home + f64::from(by);
        let u = j as f64 / (steps.len().max(2) - 1) as f64;
        let x = d.reed(&slur(light(Normal, m, 0.96 * secs, 0.9), before), secs + 0.05)?;
        d.own_until(x, at, from + (to - from) * u, end);
        before = Some(m);
    }
    Ok(())
}

/// The low home note, as fat as anything gets: the slapped reed, the growl an octave under it, and two drums tuned to the
/// same two notes, for the chest and for the floor. `deep`, from 1 to 4, is how long the floor goes on: as many layers as
/// its tutu has.
pub(super) fn home(d: &mut Desk, t: f64, loud: f64, deep: i64) -> Result<(), MusicError> {
    let m = low(d);
    let beat = d.beat;
    let seed = seed_at(t);
    let x = d.reed(&hard(Slap, m, 0.6 * beat), 0.6 * beat + 0.15)?;
    d.own(x, t, loud);
    let x = d.reed(&hard(Growl, m - 12.0, 0.7 * beat), 0.7 * beat + 0.15)?;
    d.beside(x, t, 0.8 * loud, 0.0);
    // (a slap is short: this is what is left of it when the slap is over)
    let x = d.reed(&hard(Growl, m, 0.6 * beat), 0.6 * beat + 0.15)?;
    d.beside(x, t, 0.5 * loud, d.pan);
    d.fx(pp::to_48k(&slap(pp::midi_hz(m), 1.0, DUR)), t, 0.6 * loud);
    let deep = deep.clamp(1, 4) as f64;
    let chest = pp::midi_hz(m);
    d.fx_at(body::boom(0.4, 2.0 * chest, chest, seed), t, 0.75 * loud, 0.0);
    let floor = pp::midi_hz(m - 12.0);
    d.fx_at(
        body::boom(0.3 + 0.09 * deep, 2.4 * floor, floor, seed + 1),
        t,
        0.95 * loud,
        0.0,
    );
    d.fx(reed::whump(seed), t, 0.35 * loud);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every bar has room for the answer in its last beat, and its notes do not overlap.
    #[test]
    fn the_question_leaves_the_last_beat_free() {
        for bar in QUESTION {
            assert!(bar.windows(2).all(|n| n[0].0 + n[0].2 <= n[1].0 + 1e-9));
            assert!(bar.last().is_some_and(|n| n.0 + n.2 <= 3.0 + 1e-9));
        }
    }

    /// The answer only goes down, and stops one step over home: the shoe is the last note.
    #[test]
    fn the_run_never_gets_home_by_itself() {
        let long: Vec<i32> = ABOVE.iter().chain(&RUN).copied().collect();
        assert!(long.windows(2).all(|n| n[0] > n[1]));
        assert!(long.iter().all(|&n| n > 0));
    }
}
