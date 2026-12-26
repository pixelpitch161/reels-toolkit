//! The VIBRAPHONE's sounds for its moves, each one or a few of its own bars as its instrument plays them (Vb1,
//! [`super::voice::ENGINE2`]): a bar laid down, stepped on, struck by the big yarn head, dragged down and let back
//! up, bowed; the dream's shimmer; a chord, a dead stroke, a stopped note, a slipper's step.
//!
//! Every function gives mono samples at [`bf_sound::SRF`] (48 kHz) that start and end in silence and peak under 1 at
//! full strength, ready for `Sig::Mono` on the fighter's bus. A note is a MIDI pitch (its bars go from F3, 53, to F6,
//! 89), a strength `vel` 0 to 1 (louder is brighter), a time in seconds. The same call gives the same samples; a
//! stroke's spot and touch follow from its strength, so two steps asked a hair apart (`vel` 0.60 and 0.61) are two
//! strokes, not a copy.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;
use bf_sound::voice::engine2::play::{Bend, Mallet, Mute, Pedals, Play, Swell, Technique, Vibrato};
use bf_sound::voice::engine2::struck::{self, BarParts, More, Motor, StruckParts, VibesParts};

/// The instrument, and what it has besides its bars.
const VB: StruckParts = StruckParts::VB1;
const VIBES: VibesParts = BarParts::VB1.vibes.expect("a vibraphone");

/// How fast its motor turns by itself, waves a second (a slow one: about two waves a beat).
pub const MOTOR: f64 = VIBES.motor_hz;
/// How deep the waves go in the dream (1: the tubes shut at every wave; the motor's own is under half of that).
const DREAM_WAVE: f64 = 0.85;

/// The most a sound may peak at.
const TOP: f64 = 0.95;

/// A plain stroke with the pedal down.
fn pedalled(midi: f64, vel: f64) -> Play {
    Play {
        pedals: Pedals::SUSTAIN,
        ..Play::plain(midi, 0.05, vel)
    }
}

/// `play` with the pedal coming up `at` seconds in.
fn lifted(play: Play, at: f64) -> Play {
    Play {
        pedals: Pedals {
            lift: Some(at.max(0.0)),
            ..Pedals::SUSTAIN
        },
        ..play
    }
}

/// The motor turning at `waves` a second (0: switched off).
fn motor(waves: f64) -> Motor {
    if waves > 0.0 {
        Motor::steady(waves, VIBES.motor_depth)
    } else {
        Motor::OFF
    }
}

/// The note `play` as repeat `variant`, `more` with it, as long as it rings (at most `longest` seconds).
fn sounded(play: &Play, more: &More, longest: f64, variant: u64) -> Vec<f64> {
    let last = more.strokes.iter().map(|s| s.0).fold(0.0, f64::max);
    let secs = (struck::rings_for(&VB, play, 12.0) + last).min(longest);
    struck::note_with(&VB, play, more, (secs.max(0.05) * SRF) as usize, variant, SRF)
}

/// Adds `y` times `g` onto `x` from `at` seconds in, making room for it.
fn add(x: &mut Vec<f64>, y: &[f64], at: f64, g: f64) {
    let from = (at.max(0.0) * SRF) as usize;
    if x.len() < from + y.len() {
        x.resize(from + y.len(), 0.0);
    }
    for (o, v) in x[from..].iter_mut().zip(y) {
        *o += v * g;
    }
}

/// `x` times `g`, eased in over a quarter of a millisecond, its last samples faded out, and turned down where it would
/// peak over [`TOP`].
fn done(mut x: Vec<f64>, g: f64) -> Vec<f64> {
    let peak = x.iter().fold(0.0f64, |p, v| p.max((v * g).abs()));
    let g = if peak > TOP { g * TOP / peak } else { g };
    let n = x.len();
    let (ease, fade) = ((0.00025 * SRF) as usize, ((0.02 * SRF) as usize).min(n / 2).max(1));
    let part = |i: usize, of: usize| {
        let u = (i as f64 / of as f64).min(1.0);
        u * u * (3.0 - 2.0 * u)
    };
    for (i, v) in x.iter_mut().enumerate() {
        *v *= g * part(i, ease) * part(n - 1 - i, fade);
    }
    x
}

/// A strength 0 to 1 (nothing for one that is not a number).
fn hard(vel: f64) -> f64 {
    if vel.is_finite() { vel.clamp(0.0, 1.0) } else { 0.0 }
}

/// A bar laid down on its cords (about 0.3 s): a clack of metal as its first end lands and a lighter one as the other
/// follows, with just enough of its note, choked, to hear which bar it is.
pub fn road_bar(midi: f64, vel: f64) -> Vec<f64> {
    let vel = hard(vel);
    let dead = |mallet: Mallet, position: f64, v: f64| Play {
        technique: Technique::DeadStroke,
        mallet: Some(mallet),
        position: Some(position),
        ..Play::plain(midi, 0.0, v)
    };
    let still = More {
        motor: Some(Motor::OFF),
        ..More::default()
    };
    let mut x = sounded(&dead(Mallet::Rubber, 0.5, vel), &still, 0.35, 0);
    let other = sounded(&dead(Mallet::Rubber, 1.0, 0.6 * vel), &still, 0.3, 1);
    add(&mut x, &other, 0.022, 0.8);
    // the metal's own rattle against the bar beside it: the mallet's shaft on its edge
    let edge = Play {
        technique: Technique::Shaft,
        mute: Mute::Clipped,
        ..Play::plain(midi, 0.0, vel)
    };
    add(&mut x, &sounded(&edge, &still, 0.2, 2), 0.0, 2.5);
    add(&mut x, &sounded(&edge, &still, 0.2, 3), 0.022, 1.6);
    done(x, 1.6)
}

/// A bar stepped on: struck with the pedal down and the motor turning, ringing `ring_seconds` before the felt stops it
/// (its tail is about 0.2 s more).
pub fn step(midi: f64, vel: f64, ring_seconds: f64) -> Vec<f64> {
    chord(&[midi], vel, ring_seconds, MOTOR)
}

/// The big yarn head: a deep, round, fat "whump", and the chord of `midi`, its fifth and its octave let ring under
/// it for about two and a half seconds. The head is so big and soft that it wakes only the bars' own notes: never a
/// crack, however hard. ([`smack_of`] for a head not yet full-grown.)
pub fn smack(midi: f64, vel: f64) -> Vec<f64> {
    smack_of(midi, vel, 1.0)
}

/// [`smack`] with a head of size `head`, 0 (an ordinary mallet) to 1 (full-grown): a bigger one is softer, rounder and
/// deeper.
pub fn smack_of(midi: f64, vel: f64, head: f64) -> Vec<f64> {
    smack_on(&[midi, midi + 7.0, midi + 12.0], vel, head)
}

/// [`smack_of`] on the bars `notes`, the first the loudest (a chord whose fifth is not seven half steps over its root).
pub fn smack_on(notes: &[f64], vel: f64, head: f64) -> Vec<f64> {
    let (vel, head) = (hard(vel), hard(head));
    let shared = More {
        motor: Some(motor(MOTOR)),
        ..More::default()
    };
    let mallet = if head < 0.34 {
        Mallet::MediumYarn
    } else {
        Mallet::SoftYarn
    };
    let mut x = Vec::new();
    for (i, midi) in notes.iter().enumerate() {
        // (the middle of the bar: its overtone stays out of it)
        let bar = Play {
            mallet: Some(mallet),
            position: Some(0.35 * (1.0 - head)),
            ..lifted(pedalled(*midi, vel), 2.3)
        };
        let g = [1.0, 0.62, 0.55].get(i).copied().unwrap_or(0.5);
        add(&mut x, &sounded(&bar, &shared, 3.0, i as u64), 0.0, g);
    }
    // the head's highs swallowed by its yarn
    let round = 2600.0 - 1700.0 * head;
    if !x.is_empty() {
        x = synth::lp(&x, round, 2);
    }
    add(&mut x, &whump(vel, head, 0.5), 0.0, 0.55 + 0.45 * head);
    done(x, 0.85)
}

/// The soft blow itself: a push of air sinking from about a fifth over 100 Hz to under 60 Hz, eased in over a few
/// milliseconds, and the yarn's puff; all of it gone after `secs`.
fn whump(vel: f64, head: f64, secs: f64) -> Vec<f64> {
    let n = (secs * SRF) as usize;
    let (top, low) = (175.0 - 25.0 * head, 62.0 - 8.0 * head);
    let puff = synth::lp(&synth::noise(51, n), 420.0 - 120.0 * head, 2);
    let mut ph = 0.0;
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            ph += (low + (top - low) * dmath::exp(-t / 0.045)) / SRF;
            let rise = synth::clip(t / (0.003 + 0.004 * head), 0.0, 1.0);
            let rise = rise * rise * (3.0 - 2.0 * rise);
            let body = dmath::sin(TAU * ph) * dmath::exp(-t / (0.07 + 0.04 * head));
            let left = 1.0 - i as f64 / n as f64;
            rise * vel * left * left * (0.62 * body + 0.5 * puff[i] * dmath::exp(-t / 0.03))
        })
        .collect()
}

/// A sheep on a head: a hard mallet strikes the bar and is dragged on it at once, so the note sinks a half step and
/// springs back up, all within a quarter of a second (half a beat), then rings on a little (0.8 s in all).
pub fn boing(midi: f64) -> Vec<f64> {
    // (written a half step under its bar and bent up at both ends: down to the written note, back up to the bar's)
    let bend = |at: f64, over: f64| Some(Bend { cents: 100.0, at, over });
    let play = Play {
        mallet: Some(Mallet::HardYarn),
        scoop: bend(0.015, 0.085),
        bend: bend(0.12, 0.1),
        ..lifted(pedalled(midi - 1.0, 0.85), 0.6)
    };
    let still = More {
        motor: Some(Motor::OFF),
        ..More::default()
    };
    done(sounded(&play, &still, 0.95, 0), 2.0)
}

/// The home note a half step flat and sagging: the bar struck true, then dragged down a half step over `over` seconds
/// and left there (about a second in all). What the one that misses hears on its own head.
pub fn sag(midi: f64, vel: f64, over: f64) -> Vec<f64> {
    let over = over.clamp(0.05, 2.0);
    let play = Play {
        mallet: Some(Mallet::HardYarn),
        bend: Some(Bend {
            cents: -100.0,
            at: 0.08,
            over,
        }),
        ..lifted(pedalled(midi, hard(vel)), over + 0.55)
    };
    let still = More {
        motor: Some(Motor::OFF),
        ..More::default()
    };
    done(sounded(&play, &still, over + 1.0, 0), 1.7)
}

/// One long stroke of the bow, up the bar's edge: it speaks out of nothing after a quarter of a second, swells to its
/// end at `seconds` (its loudest moment) and rings on about a second. At `midi` 72 or under it sings; a higher bar
/// only whistles.
pub fn bowed(midi: f64, seconds: f64) -> Vec<f64> {
    bowed_at(midi, seconds, MOTOR)
}

/// [`bowed`] with the motor at `waves` a second (0: switched off, a dead straight tone).
pub fn bowed_at(midi: f64, seconds: f64, waves: f64) -> Vec<f64> {
    let seconds = seconds.clamp(0.3, 10.0);
    let play = Play {
        technique: Technique::Bowed,
        swell: Some(Swell {
            from: 0.2,
            to: 1.0,
            over: seconds,
        }),
        // (the pedal half way up: the felt lets the bar go on for a second)
        pedals: Pedals {
            sustain: 0.45,
            ..Pedals::UP
        },
        ..Play::plain(midi, seconds, 0.9)
    };
    let more = More {
        motor: Some(motor(waves)),
        ..More::default()
    };
    done(sounded(&play, &more, seconds + 1.2, 0), 2.2)
}

/// The motor of [`shimmer`]: at a standstill as it starts, its discs open, then one wave a beat and, from the third
/// beat on, two (a beat is four of the steps). The ring waves with it: [`Motor::open`] at a time from the shimmer's
/// start is 1 at the top of a wave, 0 at its bottom.
pub fn shimmer_motor(step_seconds: f64) -> Motor {
    let beat = 4.0 * step_seconds.max(0.02);
    Motor {
        at: 0.0,
        depth: DREAM_WAVE,
        from: 0.0,
        to: 2.0 / beat,
        wait: 0.0,
        over: 3.0 * beat,
    }
}

/// The dream coming over: a trill of two pairs of bars that stays on one whole-tone chord (C4 and F#4 against E4 and
/// A#4, a pair every `step_seconds`), the pedal down so that it all rings together, soft mallets, while the motor
/// starts from a standstill ([`shimmer_motor`]) and, over its second half, the whole chord melts a half step down. It
/// lasts `seconds`; then the pedal comes up (0.3 s more).
pub fn shimmer(seconds: f64, step_seconds: f64) -> Vec<f64> {
    shimmer_at(0.0, seconds, step_seconds)
}

/// [`shimmer`] moved `by` half steps, into the key of the fight (at most half an octave: the bars it is made for).
pub fn shimmer_at(by: f64, seconds: f64, step_seconds: f64) -> Vec<f64> {
    let by = if by.is_finite() { by.clamp(-6.0, 6.0) } else { 0.0 };
    let step_s = step_seconds.max(0.02);
    let seconds = seconds.clamp(step_s, 11.0);
    let steps = ((seconds / step_s - 1e-6).ceil() as usize).max(1);
    let turning = Some(shimmer_motor(step_s));
    let mut x = Vec::new();
    for (i, (midi, pair)) in [(60.0, 0), (66.0, 0), (64.0, 1), (70.0, 1)].into_iter().enumerate() {
        // each bar's strokes: it comes in softly and grows a little to its middle, every other pair a hair lighter
        let strokes: Vec<(f64, f64)> = (0..steps)
            .filter(|k| k % 2 == pair)
            .map(|k| {
                let u = k as f64 / steps as f64;
                let beat = if k % 4 == 0 { 1.0 } else { 0.88 };
                (k as f64 * step_s, (0.42 + 0.3 * (2.0 * u).min(1.0)) * beat)
            })
            .collect();
        let play = Play {
            mallet: Some(Mallet::SoftYarn),
            bend: Some(Bend {
                cents: -100.0,
                at: 0.5 * seconds,
                over: 0.45 * seconds,
            }),
            ..lifted(pedalled(midi + by, 0.6), seconds)
        };
        let more = More {
            motor: turning,
            strokes: &strokes,
        };
        add(&mut x, &sounded(&play, &more, seconds + 0.35, i as u64), 0.0, 1.0);
    }
    done(x, 0.95)
}

/// The bars `notes` struck once, softly, and held under the pedal for `seconds` while the motor runs down from `waves`
/// a second to a standstill: a chord that stops breathing. Then the felt comes down (0.45 s more).
pub fn hold(notes: &[f64], seconds: f64, waves: f64) -> Vec<f64> {
    let seconds = seconds.clamp(0.1, 11.0);
    let more = More {
        motor: Some(Motor {
            to: 0.0,
            over: seconds,
            ..Motor::steady(waves.clamp(0.0, 12.0), DREAM_WAVE)
        }),
        ..More::default()
    };
    let mut x = Vec::new();
    for (i, m) in notes.iter().enumerate() {
        let play = Play {
            mallet: Some(Mallet::SoftYarn),
            ..lifted(pedalled(*m, 0.55), seconds)
        };
        add(&mut x, &sounded(&play, &more, seconds + 0.45, i as u64), 0.0, 1.0);
    }
    done(x, 2.2 / (notes.len().max(1) as f64).sqrt())
}

/// The bars `notes` struck together (four mallets: up to four of them) at `vel`, the pedal down for `ring_seconds`,
/// the motor at `waves` a second ([`MOTOR`]: its own; 0: switched off). The chord is as loud as one bar struck alone.
pub fn chord(notes: &[f64], vel: f64, ring_seconds: f64, waves: f64) -> Vec<f64> {
    let ring = ring_seconds.clamp(0.05, 11.0);
    let more = More {
        motor: Some(motor(waves)),
        ..More::default()
    };
    let mut x = Vec::new();
    for (i, m) in notes.iter().enumerate() {
        let play = lifted(pedalled(*m, hard(vel)), ring);
        add(&mut x, &sounded(&play, &more, ring + 0.45, i as u64), 0.0, 1.0);
    }
    done(x, 2.0 / (notes.len().max(1) as f64).sqrt())
}

/// A dead stroke: the hard mallet pressed into the bar and left there, a short metal "tock" with its note (0.25 s).
pub fn dead(midi: f64, vel: f64) -> Vec<f64> {
    let play = Play {
        technique: Technique::DeadStroke,
        mallet: Some(Mallet::HardYarn),
        ..Play::plain(midi, 0.0, hard(vel))
    };
    done(sounded(&play, &More::default(), 0.3, 0), 2.0)
}

/// A note struck and stopped after `seconds` by the other mallet pressed on the bar (0.15 s more).
pub fn choke(midi: f64, vel: f64, seconds: f64) -> Vec<f64> {
    let seconds = seconds.clamp(0.02, 10.0);
    let play = Play {
        dur: seconds,
        mute: Mute::Choked,
        ..pedalled(midi, hard(vel))
    };
    done(sounded(&play, &More::default(), seconds + 0.25, 0), 2.0)
}

/// A wool slipper's step on a bar: a very soft dead stroke, half a note and half a pat (0.2 s).
pub fn slipper(midi: f64) -> Vec<f64> {
    let play = Play {
        technique: Technique::DeadStroke,
        mallet: Some(Mallet::SoftYarn),
        position: Some(0.0),
        vibrato: Some(Vibrato {
            cents: 0.0,
            hz: 0.0,
            wait: 0.0,
        }),
        ..Play::plain(midi, 0.0, 0.5)
    };
    let mut x = sounded(&play, &More::default(), 0.25, 0);
    add(&mut x, &whump(0.16, 0.3, 0.18), 0.0, 1.0);
    done(x, 1.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How strong `f` is over `a..b` seconds (a Hann window's sum), dB.
    fn at(x: &[f64], f: f64, a: f64, b: f64) -> f64 {
        let s = &x[((a * SRF) as usize).min(x.len())..((b * SRF) as usize).min(x.len())];
        let n = s.len() as f64;
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in s.iter().enumerate() {
            let w = 0.5 - 0.5 * dmath::cos(TAU * i as f64 / n);
            let ph = TAU * f * i as f64 / SRF;
            re += v * w * dmath::cos(ph);
            im += v * w * dmath::sin(ph);
        }
        10.0 * dmath::log10(((re * re + im * im) / (n * n)).max(1e-30))
    }

    /// How far from `midi` its strongest pitch is over `a..b` seconds, from a little over a half step under it to a
    /// little under one over it, cents.
    fn cents(x: &[f64], midi: f64, a: f64, b: f64) -> f64 {
        (-65..=40)
            .map(|c| f64::from(c) * 2.0)
            .map(|c| (c, at(x, synth::mtof(midi + c / 100.0), a, b)))
            .fold((0.0, f64::MIN), |m, v| if v.1 > m.1 { v } else { m })
            .0
    }

    fn level(x: &[f64], a: f64, b: f64) -> f64 {
        let s = &x[((a * SRF) as usize).min(x.len())..((b * SRF) as usize).min(x.len())];
        10.0 * dmath::log10((s.iter().map(|v| v * v).sum::<f64>() / s.len().max(1) as f64).max(1e-30))
    }

    /// Finite, heard, under 1, from silence to silence.
    fn whole(what: &str, x: &[f64]) {
        assert!(x.iter().all(|v| v.is_finite()), "{what}");
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        assert!((0.12..1.0).contains(&peak), "{what}: peaks at {peak}");
        assert!(
            level(x, 0.0, 0.15) > -34.0 || what.starts_with("bowed"),
            "{what}: faint"
        );
        assert!(x[0].abs() < 0.01, "{what}: starts at {}", x[0]);
        assert!(x[x.len() - 1].abs() < 1e-6, "{what}: ends at {}", x[x.len() - 1]);
        // and it has nearly died away by itself before the last samples' fade
        let end = x.len() as f64 / SRF;
        let last = x[((end - 0.04) * SRF) as usize..]
            .iter()
            .fold(0.0f64, |p, v| p.max(v.abs()));
        assert!(last < 0.05 * peak, "{what}: still at {last} of {peak} as it ends");
        let mean = x.iter().sum::<f64>() / x.len() as f64;
        assert!(mean.abs() < 0.003, "{what}: off centre by {mean}");
    }

    #[test]
    fn every_sound_is_whole_and_heard() {
        for m in [55.0, 60.0, 66.0, 72.0, 78.0] {
            for vel in [0.6, 1.0] {
                whole(&format!("road_bar {m} {vel}"), &road_bar(m, vel));
                whole(&format!("step {m} {vel}"), &step(m, vel, 0.8));
                whole(&format!("smack {m} {vel}"), &smack(m, vel));
                whole(&format!("smack_of {m} {vel}"), &smack_of(m, vel, 0.3));
                whole(&format!("dead {m} {vel}"), &dead(m, vel));
                whole(&format!("choke {m} {vel}"), &choke(m, vel, 0.12));
                whole(&format!("sag {m} {vel}"), &sag(m, vel, 0.4));
                whole(
                    &format!("chord {m} {vel}"),
                    &chord(&[m, m + 4.0, m + 7.0, m + 9.0], vel, 2.0, MOTOR),
                );
            }
            whole(&format!("boing {m}"), &boing(m));
            whole(&format!("bowed {m}"), &bowed(m, 0.7));
            whole(&format!("slipper {m}"), &slipper(m));
        }
        whole("shimmer", &shimmer(1.68, 0.105));
        whole("a long shimmer", &shimmer(3.0, 0.125));
        whole("a shimmer in another key", &shimmer_at(-6.0, 1.68, 0.105));
        whole("a chord held", &hold(&[55.0, 58.0, 62.0, 65.0], 0.9, 6.0));
        whole("a smack with no fifth", &smack_on(&[55.0, 67.0], 0.95, 0.8));
    }

    #[test]
    fn odd_asks_stay_whole() {
        for x in [
            road_bar(60.0, f64::NAN),
            step(60.0, 7.0, -1.0),
            chord(&[], 0.8, 1.0, MOTOR),
            chord(&[60.0], 0.8, f64::INFINITY, 99.0),
            bowed(60.0, 0.0),
            shimmer(0.0, 0.0),
            shimmer_at(f64::NAN, 0.5, 0.1),
            shimmer_at(99.0, 0.5, 0.1),
            hold(&[], 1.0, 6.0),
            hold(&[60.0], 0.0, 99.0),
            smack_on(&[], 1.0, 1.0),
            choke(60.0, 0.8, 0.0),
        ] {
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 1.0));
        }
    }

    #[test]
    fn a_boing_sinks_a_half_step_and_springs_back() {
        for m in [60.0, 67.0, 72.0] {
            let x = boing(m);
            let (low, back) = (cents(&x, m, 0.085, 0.135), cents(&x, m, 0.3, 0.5));
            assert!((-104.0..=-70.0).contains(&low), "{m}: sinks {low} cents");
            assert!(back.abs() <= 4.0, "{m}: back at {back} cents");
        }
    }

    #[test]
    fn a_sagging_note_starts_true_and_ends_a_half_step_under() {
        let x = sag(60.0, 0.9, 0.4);
        assert!(cents(&x, 60.0, 0.0, 0.1).abs() <= 8.0);
        let low = cents(&x, 60.0, 0.55, 0.9);
        assert!((-104.0..=-94.0).contains(&low), "{low} cents");
    }

    #[test]
    fn a_bow_stroke_swells_to_its_end_and_rings_on_a_second() {
        for m in [60.0, 64.0, 67.0] {
            let x = bowed(m, 0.7);
            let l = |a: f64, b: f64| level(&x, a, b);
            assert!(l(0.5, 0.7) > l(0.25, 0.4) + 3.0, "{m}: swells");
            assert!(l(0.0, 0.05) < l(0.6, 0.7) - 25.0, "{m}: from nothing");
            assert!(l(1.1, 1.3) > l(0.6, 0.7) - 40.0, "{m}: rings on");
            assert!(x.len() as f64 / SRF > 1.6);
        }
    }

    #[test]
    fn the_big_head_is_rounder_than_a_mallet_and_never_a_crack() {
        // how much of it is over 2 kHz, against the whole
        let high = |x: &[f64]| level(&synth::hp(x, 2000.0, 4), 0.0, 0.1) - level(x, 0.0, 0.1);
        let (small, big, plain) = (
            high(&smack_of(60.0, 1.0, 0.0)),
            high(&smack(60.0, 1.0)),
            high(&step(60.0, 1.0, 2.0)),
        );
        assert!(big < small - 6.0 && big < plain - 6.0, "{big} {small} {plain}");
        assert!(big < -40.0, "{big}");
        // its root, its fifth and its octave ring on
        let x = smack(60.0, 0.9);
        for m in [60.0, 67.0, 72.0] {
            let own = at(&x, synth::mtof(m), 0.6, 1.4);
            let beside = at(&x, synth::mtof(m + 1.5), 0.6, 1.4);
            assert!(own > beside + 25.0, "{m}: {own} dB, beside it {beside}");
        }
    }

    #[test]
    fn the_shimmer_stays_on_its_chord_waves_and_melts() {
        let (secs, step_s) = (1.68, 0.105);
        let x = shimmer(secs, step_s);
        for m in [60.0, 64.0, 66.0, 70.0] {
            // (0.7 s of a note struck every fifth of a second under a turning motor tells its pitch to some 8 cents)
            let first = cents(&x, m, 0.1, 0.8);
            assert!(first.abs() <= 8.0, "{m}: {first} cents");
            let low = cents(&x, m, 1.6, 1.75);
            assert!((-110.0..=-85.0).contains(&low), "{m}: {low} cents");
        }
        // the motor: from a standstill to one wave a beat to two
        let motor = shimmer_motor(step_s);
        let beat = 4.0 * step_s;
        let rate = |t: f64| (motor.waves(t + 1e-4) - motor.waves(t)) / 1e-4 * beat;
        assert!(rate(0.0) < 0.01 && (rate(1.5 * beat) - 1.0).abs() < 0.01 && (rate(3.5 * beat) - 2.0).abs() < 0.01);
        assert_eq!(motor.open(0.0), 1.0);
    }

    #[test]
    fn a_shimmer_moves_into_the_key_and_a_smack_plays_the_bars_it_is_given() {
        let x = shimmer_at(2.0, 1.68, 0.105);
        for m in [62.0, 66.0, 68.0, 72.0] {
            // (as close as a trill under a turning motor tells it)
            let first = cents(&x, m, 0.1, 0.8);
            assert!(first.abs() <= 12.0, "{m}: {first} cents");
        }
        assert_eq!(shimmer_at(0.0, 0.5, 0.1), shimmer(0.5, 0.1));
        assert_eq!(smack_on(&[60.0, 67.0, 72.0], 0.9, 1.0), smack(60.0, 0.9));
        let x = smack_on(&[60.0, 72.0], 0.9, 1.0);
        assert!(at(&x, synth::mtof(67.0), 0.6, 1.4) < at(&x, synth::mtof(60.0), 0.6, 1.4) - 40.0);
    }

    #[test]
    fn a_held_chords_motor_runs_down() {
        // how far its level swings in a fifth of a second: under the running motor, and as it has nearly stopped
        let x = hold(&[60.0], 2.0, 6.0);
        let spread = |a: f64| {
            let l: Vec<f64> = (0..10)
                .map(|i| level(&x, a + 0.02 * f64::from(i), a + 0.02 * f64::from(i + 1)))
                .collect();
            l.iter().copied().fold(f64::MIN, f64::max) - l.iter().copied().fold(f64::MAX, f64::min)
        };
        assert!(spread(0.1) > spread(1.8) + 4.0, "{} {}", spread(0.1), spread(1.8));
    }

    #[test]
    fn the_motor_waves_a_chord_and_stands_still_when_it_is_off() {
        let spread = |x: &[f64]| {
            let l: Vec<f64> = (0..30)
                .map(|i| {
                    at(
                        x,
                        synth::mtof(60.0),
                        0.6 + 0.02 * f64::from(i),
                        0.7 + 0.02 * f64::from(i),
                    )
                })
                .collect();
            l.iter().copied().fold(f64::MIN, f64::max) - l.iter().copied().fold(f64::MAX, f64::min)
        };
        let (on, off) = (
            spread(&chord(&[60.0], 0.7, 2.0, MOTOR)),
            spread(&chord(&[60.0], 0.7, 2.0, 0.0)),
        );
        // (a still bar only fades: 4 dB in the 0.6 s)
        assert!(on > off + 1.5 && off < 5.0, "on {on} dB, off {off} dB");
    }

    #[test]
    fn a_step_rings_as_long_as_asked_and_a_dead_one_does_not() {
        let x = step(62.0, 0.7, 1.0);
        assert!(level(&x, 0.8, 1.0) > level(&x, 0.0, 0.2) - 15.0);
        assert!(level(&x, 1.3, 1.4) < level(&x, 0.8, 1.0) - 30.0);
        for x in [dead(62.0, 0.7), road_bar(62.0, 0.7), slipper(62.0)] {
            assert!(level(&x, 0.18, 0.2) < level(&x, 0.0, 0.05) - 25.0);
        }
        // two strengths a hair apart are two strokes
        assert_ne!(dead(62.0, 0.60), dead(62.0, 0.61));
        assert_eq!(dead(62.0, 0.60), dead(62.0, 0.60));
    }
}
