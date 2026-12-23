//! Its ukulele as its player's hands sound it (U6, the instrument its voice plays under Composed): one string, four of them
//! rolled, a chunk, a tremolo, a harmonic, a string let down or pulled up.
//!
//! Every function gives mono samples at [`SRF`] that start and end in silence; the same call gives the same samples.

use bf_sound::SRF;
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Technique};
use bf_sound::voice::engine2::plucked::{self, PluckedParts};

const UK: PluckedParts = PluckedParts::U6;
/// How long a note may ring at most, seconds.
const LONGEST: f64 = 3.0;

/// The four open strings in the order the hand crosses them (G C E A, the G over the C), as MIDI pitches.
pub(super) type Four = [f64; 4];

pub(super) fn add(x: &mut Vec<f64>, y: &[f64], at: f64, g: f64) {
    let from = (at.max(0.0) * SRF) as usize;
    if x.len() < from + y.len() {
        x.resize(from + y.len(), 0.0);
    }
    for (o, v) in x[from..].iter_mut().zip(y) {
        *o += v * g;
    }
}

/// `x` up to `secs`, its last `fade` seconds of that faded out: a hand on the strings.
pub(super) fn upto(mut x: Vec<f64>, secs: f64, fade: f64) -> Vec<f64> {
    let n = (secs.max(0.0) * SRF) as usize;
    if n < x.len() {
        x.truncate(n);
        for (i, v) in x.iter_mut().enumerate() {
            let u = ((n - 1 - i) as f64 / SRF / fade.max(1e-4)).min(1.0);
            *v *= u * u * (3.0 - 2.0 * u);
        }
    }
    x
}

fn sounded(play: &Play, longest: f64, variant: u64) -> Vec<f64> {
    let secs = plucked::rings_for(&UK, play, longest).clamp(0.05, longest);
    plucked::note(&UK, play, (secs * SRF) as usize, variant, SRF)
}

/// String `j`, open at `midi`, plucked `hard` (0 to 1) with `how`, held for `ring` seconds.
pub(super) fn pick(midi: f64, j: usize, hard: f64, ring: f64, how: Technique, variant: u64) -> Vec<f64> {
    let play = Play {
        technique: how,
        string: u8::try_from(j).ok(),
        accent: (hard - 0.8).max(0.0) * 3.0,
        ..Play::plain(midi, ring, hard)
    };
    sounded(&play, (ring + 0.25).min(LONGEST), variant)
}

/// The strings of `chord` one after another, `gap` seconds apart, from the G down to the A, or back `up`.
pub(super) fn roll(chord: &Four, hard: f64, gap: f64, up: bool, ring: f64, variant: u64) -> Vec<f64> {
    let how = if hard > 0.6 {
        Technique::Nails
    } else {
        Technique::Fingers
    };
    let mut x = Vec::new();
    for i in 0..4 {
        let j = if up { 3 - i } else { i };
        // (the hand is fastest in the middle of its way, and an up stroke hardly reaches the last string)
        let g = if up {
            [1.0, 0.9, 0.75, 0.55][i]
        } else {
            [0.85, 0.95, 1.0, 1.0][i]
        };
        let y = pick(
            chord[j],
            j,
            hard * (0.94 + 0.02 * i as f64),
            ring,
            how,
            variant + i as u64,
        );
        add(&mut x, &y, gap * i as f64, 0.5 * g);
    }
    x
}

/// A chunk: the side of the hand comes down with the stroke, and all that is left of the chord is a click.
pub(super) fn chunk(chord: &Four, hard: f64, variant: u64) -> Vec<f64> {
    let mut x = Vec::new();
    for (j, m) in chord.iter().enumerate() {
        let play = Play {
            mute: Mute::Choked,
            technique: Technique::Nails,
            string: u8::try_from(j).ok(),
            ..Play::plain(*m, 0.02, hard)
        };
        add(&mut x, &sounded(&play, 0.14, variant + j as u64), 0.004 * j as f64, 0.5);
    }
    x
}

/// A palm-damped string.
pub(super) fn muted(midi: f64, j: usize, hard: f64, variant: u64) -> Vec<f64> {
    let play = Play {
        mute: Mute::Muted,
        technique: Technique::Thumb,
        string: u8::try_from(j).ok(),
        ..Play::plain(midi, 0.08, hard)
    };
    sounded(&play, 0.3, variant)
}

/// String `j` picked down and up, `every` so many seconds, for `secs`, from `soft` to `hard`, and then a hand on it: the only
/// way this small thing holds a note.
pub(super) fn tremolo(midi: f64, j: usize, secs: f64, every: f64, soft: f64, hard: f64, variant: u64) -> Vec<f64> {
    let n = (secs / every).round().max(1.0) as usize;
    let mut x = Vec::new();
    for i in 0..n {
        let u = i as f64 / n as f64;
        let v = soft + (hard - soft) * u;
        let light = if i % 2 == 0 { 1.0 } else { 0.8 };
        let y = pick(midi, j, v * light, 2.5 * every, Technique::Fingers, variant + i as u64);
        add(&mut x, &y, every * i as f64, 0.35 + 0.65 * u);
    }
    upto(x, secs, 0.012)
}

/// A finger laid on the middle of string `j` as it is plucked: an octave up, thin and round, and gone.
pub(super) fn harmonic(midi: f64, j: usize, hard: f64, ring: f64) -> Vec<f64> {
    let play = Play {
        technique: Technique::Harmonic(2),
        string: u8::try_from(j).ok(),
        ..Play::plain(midi, ring, hard)
    };
    sounded(&play, ring + 0.3, 5)
}

/// String `j` is plucked and its finger slides: `steps` half steps down (up: less than 0) over `over` seconds, after `wait`.
pub(super) fn slide(midi: f64, j: usize, hard: f64, wait: f64, over: f64, steps: f64) -> Vec<f64> {
    let play = Play {
        technique: Technique::Nails,
        string: u8::try_from(j).ok(),
        bend: Some(Bend {
            cents: -100.0 * steps,
            at: wait,
            over,
        }),
        ..Play::plain(midi, wait + over + 0.8, hard)
    };
    sounded(&play, wait + over + 1.0, 9)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPEN: Four = [67.0, 60.0, 64.0, 69.0];

    fn rms(x: &[f64]) -> f64 {
        (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt()
    }

    #[test]
    fn everything_sounds_ends_quietly_and_is_the_same_twice() {
        let all: [fn() -> Vec<f64>; 7] = [
            || pick(67.0, 0, 0.8, 0.4, Technique::Nails, 1),
            || roll(&OPEN, 0.9, 0.012, false, 0.6, 1),
            || roll(&OPEN, 0.5, 0.010, true, 0.3, 1),
            || chunk(&OPEN, 0.9, 1),
            || tremolo(60.0, 1, 0.8, 0.07, 0.3, 0.8, 1),
            || harmonic(69.0, 3, 0.5, 0.8),
            || slide(69.0, 3, 0.9, 0.1, 0.4, 5.0),
        ];
        for (i, f) in all.iter().enumerate() {
            let x = f();
            assert!(x.iter().all(|v| v.is_finite()), "{i}");
            assert!(rms(&x) > 1e-4, "{i} is silent: {}", rms(&x));
            assert!(x.last().is_some_and(|v| v.abs() < 1e-2), "{i} stops short");
            assert_eq!(x, f(), "{i}");
        }
    }

    /// A chunk is over before a sixteenth is; a tremolo is stopped where it is told to.
    #[test]
    fn hands_stop_strings() {
        assert!(chunk(&OPEN, 0.9, 1).len() < (0.17 * SRF) as usize);
        assert_eq!(tremolo(60.0, 1, 0.8, 0.07, 0.3, 0.8, 1).len(), (0.8 * SRF) as usize);
    }
}
