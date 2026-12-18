//! A pipe organ's working parts, around its recipe (`docs/studio/voice-engine-2-instruments.md`, "Organ").
//!
//! - **Registration**: an ordinary note plays the main chorus (the loud recording). A swell brings the stops in: the
//!   note starts on the quiet recording and moves to the loud one tone by tone, which is how an organist builds up.
//! - **Wind**: the pipes speak on wind from one bellows, which wavers a hair, slowly, for every pipe at once; a big
//!   chord draws enough wind to sag its pitch and level a little.
//! - **Speech**: a pipe speaks within a few hundredths of a second (a big pedal pipe takes about twice as long). The
//!   recordings take up to a second to reach their full level because the church's echo builds up under them; the
//!   note is lifted to its full level within the pipe's own speech, its tone as recorded.
//! - **Stop**: when the key comes up the pallet closes and the pipes stop within a few hundredths of a second. The
//!   church's own echo after it is left out; the organ's light room of its own comes after (`space`).

use bf_core::dmath;

use super::play::{Mute, Play};
use super::player::{self, Carry, Shaping};
use super::recipe::RecipeSet;

/// The organ's settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrganParts {
    /// How far the wind's waver moves the pitch, cents either way.
    pub wind_cents: f64,
    /// How far it moves the level, dB either way.
    pub wind_db: f64,
    /// About how fast it wavers, Hz.
    pub wind_hz: f64,
    /// How far a big chord sags the pitch at most, cents.
    pub sag_cents: f64,
    /// The pipes' stop, its time constant kept between these, seconds.
    pub release: (f64, f64),
    /// How long a manual pipe takes to speak, seconds: the note is at its full level by then (twice as long two
    /// octaves under middle C, in between in between).
    pub speak: f64,
}

/// How far the speech lifts a note at most, dB.
const LIFT_MOST: f64 = 30.0;

/// The speech time at `midi` for a manual pipe's `speak`.
fn speak_at(speak: f64, midi: f64) -> f64 {
    speak * (1.0 + ((60.0 - midi) / 24.0).clamp(0.0, 1.0))
}

/// The whole note's level on the recipe's grid, dB (its overtones' powers summed), the corners blended in dB.
fn level_curve(set: &RecipeSet, midi: f64, strength: f64) -> Vec<f64> {
    let c = set.nearest(midi, strength);
    let mut out = vec![0.0; set.grid.len()];
    for (i, w) in c.iter() {
        let n = &set.notes[i];
        for (j, o) in out.iter_mut().enumerate() {
            let p: f64 = n
                .partials
                .iter()
                .map(|q| f64::from(q.level_at(j)))
                .filter(|v| v.is_finite())
                .map(|v| dmath::exp(v * std::f64::consts::LN_10 / 10.0))
                .sum();
            *o += w * 10.0 * dmath::log10(p.max(1e-30));
        }
    }
    out
}

/// The lift that brings the note at `midi` and `strength` to its full level within `speak` seconds, dB on the
/// recipe's grid: the full level is its mean from 0.5 to 2 s; the lift lasts until the recording gets within 1 dB
/// of it, and is never more than [`LIFT_MOST`].
fn lift_curve(set: &RecipeSet, midi: f64, strength: f64, speak: f64) -> Vec<f64> {
    let l = level_curve(set, midi, strength);
    let g = &set.grid;
    let held: Vec<f64> = g
        .iter()
        .zip(&l)
        .filter(|(t, _)| (0.5..=2.0).contains(*t))
        .map(|(_, v)| *v)
        .collect();
    let mut lift = vec![0.0; g.len()];
    if held.is_empty() {
        return lift;
    }
    let full = held.iter().sum::<f64>() / held.len() as f64;
    for (j, (&t, &v)) in g.iter().zip(&l).enumerate() {
        if v >= full - 1.0 {
            break;
        }
        let want = full + 20.0 * dmath::log10((t / speak).clamp(1e-3, 1.0));
        lift[j] = (want - v).clamp(0.0, LIFT_MOST);
    }
    lift
}

/// The wind's waver at `t` seconds into a note, -1 to 1: three slow sines, the same for every note, so notes that
/// start together waver together.
pub fn waver(t: f64, hz: f64) -> f64 {
    let a = dmath::sin(dmath::TAU * 0.76 * hz * t + 0.4);
    let b = dmath::sin(dmath::TAU * 1.01 * hz * t + 2.1);
    let c = dmath::sin(dmath::TAU * 1.61 * hz * t + 4.4);
    (0.5 * a + 0.3 * b + 0.2 * c).clamp(-1.0, 1.0)
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The note `play` on the organ of `set`, `len` samples long.
pub fn note(set: &RecipeSet, p: &OrganParts, play: &Play, len: usize, variant: u64) -> Vec<f64> {
    let top = set.layers.last().map_or(1.0, |l| l.strength);
    let swell = play.swell;
    let strength = move |t: f64| match swell {
        Some(s) if s.over > 0.0 => s.from + (s.to - s.from) * smooth(t / s.over),
        Some(s) => s.to,
        None => top,
    };
    let sag = if play.together >= 3 {
        p.sag_cents.min(0.8 * f64::from(play.together - 2))
    } else {
        0.0
    };
    let (wc, wd, wh) = (p.wind_cents, p.wind_db, p.wind_hz);
    let pitch = move |t: f64| wc * waver(t, wh) - sag * smooth(t / 0.06);
    let vel_db = 20.0 * dmath::log10(play.vel.max(0.01));
    let sag_db = if sag > 0.0 { 0.3 } else { 0.0 };
    let lift = lift_curve(set, play.midi, strength(0.0), speak_at(p.speak, play.midi));
    let grid = &set.grid;
    let lifted = move |t: f64| {
        let j = grid.partition_point(|&v| v <= t);
        match (j.checked_sub(1), grid.get(j)) {
            (Some(a), Some(&tb)) => {
                let ta = grid[a];
                let f = ((t - ta) / (tb - ta).max(1e-9)).clamp(0.0, 1.0);
                lift[a] + (lift[j] - lift[a]) * f
            }
            _ => 0.0,
        }
    };
    let level = move |t: f64| vel_db + lifted(t) + wd * waver(t + 0.37, wh) - sag_db * smooth(t / 0.06);
    let tilt = |_: f64| 0.0;
    let noise = |_: f64| 0.0;
    let c = set.nearest(play.midi, top);
    let recorded: f64 = c.iter().map(|(i, w)| w * set.notes[i].release).sum();
    let tau = match play.mute {
        Mute::Clipped | Mute::Choked => p.release.0,
        _ => recorded.clamp(p.release.0, p.release.1),
    };
    let sh = Shaping {
        strength: &strength,
        pitch_cents: &pitch,
        level_db: &level,
        tilt_db: &tilt,
        noise_db: &noise,
        stop: Some((play.dur.max(0.0), tau)),
        carry: Carry::Steady,
    };
    let seed = 0x0e9a_0000 + (play.midi * 100.0).round() as u64;
    player::render(set, play.midi, &sh, len, variant, seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARTS: OrganParts = OrganParts {
        wind_cents: 1.5,
        wind_db: 0.25,
        wind_hz: 0.7,
        sag_cents: 4.0,
        release: (0.03, 0.12),
        speak: 0.06,
    };

    #[test]
    fn the_wind_wavers_slowly_and_together() {
        let t: Vec<f64> = (0..200).map(|i| f64::from(i) * 0.01).collect();
        let a: Vec<f64> = t.iter().map(|&s| waver(s, 0.7)).collect();
        assert!(a.iter().all(|v| v.abs() <= 1.0));
        // slow: it moves less than a tenth of its range in 10 ms
        assert!(a.windows(2).all(|w| (w[1] - w[0]).abs() < 0.2));
        // a hair: under 2 cents
        let cents = PARTS.wind_cents;
        assert!(cents < 2.0, "{cents}");
    }
}
