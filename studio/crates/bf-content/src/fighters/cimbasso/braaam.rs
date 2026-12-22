//! The CIMBASSO's one-shot sounds, blown on its own built horn ([`BrassParts::CI1`]) for its moves: mono, at
//! 48 kHz, peaking at 1, to be placed at a gain of the move's own.

use bf_core::dmath;
use bf_sound::SRF;
use bf_sound::synth;
use bf_sound::voice::engine2::brass::{self, BrassParts};
use bf_sound::voice::engine2::play::{Bend, Play, Swell, Technique, Vibrato};

/// The open horn's fundamental: the highest note it has as a pedal, MIDI.
const PEDAL: f64 = 29.0;

/// The horn with more room over it than its part has: the blast's peaks, which make it brassy, are let through
/// (its part's soft limiter would round them off).
const BLAST: BrassParts = BrassParts {
    full: 14_000.0,
    gain: 1.0 / 14_000.0,
    ..BrassParts::CI1
};

/// How long the horn is let ring after the breath stops, s.
const RING: f64 = 0.4;
/// How hard the players are driven into the soft limit together, and how much of the metal is laid over them at the
/// top of the swell.
const DRIVE: f64 = 3.0;
const METAL: f64 = 0.8;

/// `play` on the horn `p`, as long as it rings; `seed` its breath.
fn blown(p: &BrassParts, play: &Play, seed: u64) -> Vec<f64> {
    let n = (brass::rings_for(p, play, 12.0) * SRF) as usize;
    brass::note(p, play, n, seed, SRF)
}

/// A held note with no vibrato.
fn still(midi: f64, dur: f64, vel: f64) -> Play {
    Play {
        vibrato: Some(Vibrato {
            cents: 0.0,
            hz: 5.0,
            wait: 0.0,
        }),
        ..Play::plain(midi, dur, vel)
    }
}

/// The largest sample of `x`, either way.
fn peak(x: &[f64]) -> f64 {
    x.iter().fold(0.0f64, |p, v| p.max(v.abs()))
}

/// The BRAAAM: the film trailer's blast. MIDI note `midi` (24 to 41, the lower the bigger; F1, 29, and under are the
/// horn's pedal notes) blown for `secs` (0.9 to 1.4 is its own length; it rings on for 0.4 s after them),
/// tongued hard at half its strength and swelled to the loudest the horn goes by six tenths of the way, brassier as it
/// grows. Three players of it: the low note, the same note growled (the dirty edge) and the octave over it (what a
/// phone's speaker hears of it), driven a little together so the loudest of it grinds. `seed` varies the breath.
/// Peaks at 1.
pub fn braaam(midi: f64, secs: f64, seed: u64) -> Vec<f64> {
    let secs = if secs.is_finite() { secs.clamp(0.2, 6.0) } else { 1.0 };
    let grow = Some(Swell {
        from: 0.4,
        to: 1.0,
        over: 0.6 * secs,
    });
    let low = Play {
        accent: 0.6,
        swell: grow,
        technique: if midi <= PEDAL {
            Technique::Harmonic(1)
        } else {
            Technique::Normal
        },
        ..still(midi, secs, 1.0)
    };
    let dirty = Play {
        technique: Technique::Growl,
        ..low.clone()
    };
    let over = Play {
        technique: Technique::Normal,
        ..Play {
            midi: midi + 12.0,
            ..low.clone()
        }
    };
    let players = [(low, 1.0), (dirty, 0.5), (over, 0.6)];
    let ring = secs + RING;
    let mut y = vec![0.0; (ring * SRF) as usize];
    for (j, (play, g)) in players.iter().enumerate() {
        let x = blown(&BLAST, play, seed.wrapping_mul(3).wrapping_add(j as u64));
        for (o, v) in y.iter_mut().zip(&x) {
            *o += g * v;
        }
    }
    // the grind: driven into a soft limit, the metal over 700 Hz coming up with the swell
    let metal = synth::hp(&y, 700.0, 2);
    let top = peak(&y).max(1e-9);
    for (i, (v, m)) in y.iter_mut().zip(&metal).enumerate() {
        let u = synth::clip(i as f64 / SRF / (0.6 * secs), 0.0, 1.0);
        *v = dmath::tanh(DRIVE * (0.7 + 0.3 * u) * (*v + METAL * u * m) / top);
    }
    finished(&synth::hp(&y, 28.0, 2))
}

/// A half-valve smear: the valves half down and the pitch dragged from MIDI `from` to `to` (up or down, a second to
/// an octave and a half) over `secs`, choked, nasal and unsteady, as a big wooden thing creaks; it holds the last
/// pitch a moment and stops. `seed` varies the breath. Peaks at 1.
pub fn smear(from: f64, to: f64, secs: f64, seed: u64) -> Vec<f64> {
    let secs = if secs.is_finite() { secs.clamp(0.05, 6.0) } else { 0.5 };
    let play = Play {
        technique: Technique::HalfValve,
        slur_from: Some(from),
        bend: Some(Bend {
            cents: 0.0,
            at: 0.0,
            over: secs,
        }),
        ..still(to, secs + 0.06, 0.8)
    };
    let mut x = blown(&BrassParts::CI1, &play, seed);
    x.truncate(((secs + RING) * SRF) as usize);
    finished(&x)
}

/// `x` brought to a peak of 1, its first 4 ms and its last 30 ms faded, so it starts and ends without a click.
fn finished(x: &[f64]) -> Vec<f64> {
    let g = 1.0 / peak(x).max(1e-9);
    let n = x.len();
    let (a, z) = (0.004 * SRF, 0.03 * SRF);
    x.iter()
        .enumerate()
        .map(|(i, v)| {
            let edge = (i as f64 / a).min((n - 1 - i) as f64 / z).min(1.0);
            v * g * edge
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The level over `a..b` seconds, dB.
    fn db(x: &[f64], a: f64, b: f64) -> f64 {
        let s = &x[(a * SRF) as usize..((b * SRF) as usize).min(x.len())];
        10.0 * dmath::log10(s.iter().map(|v| v * v).sum::<f64>() / s.len().max(1) as f64 + 1e-30)
    }

    /// The share of the energy over 700 Hz, `a..b` seconds.
    fn metal(x: &[f64], a: f64, b: f64) -> f64 {
        let h = synth::hp(x, 700.0, 2);
        dmath::pow(10.0, (db(&h, a, b) - db(x, a, b)) / 10.0)
    }

    /// The pitch of `s` between MIDI `lo` and `hi`: the first strong peak of its autocorrelation.
    fn midi_of(s: &[f64], lo: f64, hi: f64) -> f64 {
        let hz = |m: f64| 440.0 * dmath::pow(2.0, (m - 69.0) / 12.0);
        let (a, b) = ((SRF / hz(hi)) as usize, (SRF / hz(lo)) as usize);
        let n = s.len() - b - 1;
        let r: Vec<f64> = (a..=b)
            .map(|l| {
                let (x, y) = (&s[..n], &s[l..l + n]);
                let c: f64 = x.iter().zip(y).map(|(p, q)| p * q).sum();
                let e: f64 = x.iter().chain(y).map(|v| v * v).sum();
                2.0 * c / (e + 1e-30)
            })
            .collect();
        let best = r.iter().fold(0.0f64, |m, v| m.max(*v));
        let i = (1..r.len() - 1)
            .find(|&i| r[i] > 0.9 * best && r[i] >= r[i - 1] && r[i] >= r[i + 1])
            .unwrap_or(0);
        69.0 + 12.0 * dmath::log2(SRF / (a + i) as f64 / 440.0)
    }

    /// Starts and ends at nothing, peaks at 1, all finite.
    fn sound(x: &[f64], what: &str) {
        assert!(x.iter().all(|v| v.is_finite()), "{what}");
        assert!((peak(x) - 1.0).abs() < 0.05, "{what}: {}", peak(x));
        assert_eq!((x[0], x[x.len() - 1]), (0.0, 0.0), "{what}");
        // no click at either edge: the steps of the first and last 2 ms are small
        let step = |s: &[f64]| s.windows(2).fold(0.0f64, |m, w| m.max((w[1] - w[0]).abs()));
        let n = (0.002 * SRF) as usize;
        assert!(step(&x[..n]) < 0.02, "{what}: {}", step(&x[..n]));
        assert!(step(&x[x.len() - n..]) < 0.02, "{what}: {}", step(&x[x.len() - n..]));
    }

    #[test]
    fn the_braaam_swells_loud_brassy_and_low() {
        for (m, secs) in [(29.0, 1.2), (34.0, 1.0), (41.0, 0.9)] {
            let x = braaam(m, secs, 1);
            sound(&x, "braaam");
            assert_eq!(x.len(), ((secs + RING) * SRF) as usize);
            let (soft, loud) = (db(&x, 0.05, 0.15), db(&x, 0.65 * secs, 0.95 * secs));
            assert!(loud > soft + 3.0 && loud > -16.0, "{m}: {soft:.1} to {loud:.1} dB");
            let (dull, bright) = (metal(&x, 0.05, 0.15), metal(&x, 0.65 * secs, 0.95 * secs));
            assert!(bright > dull && bright > 0.05, "{m}: {dull:.3} to {bright:.3}");
            let s = &x[(0.6 * secs * SRF) as usize..(0.9 * secs * SRF) as usize];
            let p = midi_of(s, 24.0, 60.0);
            assert!((p - m).abs() < 0.2, "{m}: {p:.2}");
            // it has stopped by its end
            assert!(db(&x, secs + 0.3, secs + 0.4) < loud - 20.0, "{m}");
            assert_ne!(x, braaam(m, secs, 2), "{m}: another breath");
        }
    }

    #[test]
    fn the_smear_goes_from_one_note_to_the_other() {
        for (from, to, secs) in [(36.0, 48.0, 0.6), (55.0, 43.0, 1.0), (58.0, 40.0, 0.8)] {
            let x = smear(from, to, secs, 3);
            sound(&x, "smear");
            let at = |a: f64, b: f64| {
                let s = &x[(a * SRF) as usize..(b * SRF) as usize];
                midi_of(s, f64::min(from, to) - 3.0, f64::max(from, to) + 3.0)
            };
            let (a, z) = (at(0.0, 0.1), at(secs - 0.02, secs + 0.07));
            assert!((a - from).abs() < 1.0, "{from} to {to}: starts on {a:.2}");
            assert!((z - to).abs() < 1.0, "{from} to {to}: ends on {z:.2}");
            assert_ne!(x, smear(from, to, secs, 4), "another breath");
        }
    }
}
