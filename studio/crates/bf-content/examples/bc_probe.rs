//! Throwaway: single notes of the bass clarinet's reed, as raw f32 files.
use bf_content::fighters::bass_clarinet::voice::ENGINE2;
use bf_sound::voice::engine2::play::{Mute, Play, Swell, Technique as T};
fn w(name: &str, x: &[f64]) {
    let b: Vec<u8> = x.iter().flat_map(|v| (*v as f32).to_le_bytes()).collect();
    std::fs::write(format!("/tmp/band/probe/{name}.f32"), b).unwrap();
}
fn main() {
    let note = |t: T, m: f64, dur: f64, vel: f64, acc: f64, cap: f64| {
        bf_sound::voice::engine2::play(
            &ENGINE2,
            &Play {
                technique: t,
                accent: acc,
                ..Play::plain(m, dur, vel)
            },
            cap,
            0,
        )
    };
    for (n, t) in [
        ("plain", T::Normal),
        ("h3", T::Harmonic(3)),
        ("h5", T::Harmonic(5)),
        ("soft", T::SoftTongue),
        ("click", T::KeyClick),
        ("sub", T::Subtone),
        ("slap", T::Slap),
        ("growl", T::Growl),
        ("flutter", T::Flutter),
    ] {
        for m in [36, 40, 43, 47, 48, 52, 55, 59, 60, 63, 67, 71, 74] {
            w(&format!("n_{n}_{m}"), &note(t, f64::from(m), 0.4, 0.8, 0.0, 0.7));
        }
    }
    // the run: four notes of a quarter beat and the landing
    let q = 60.0 / 140.0 / 4.0;
    let steps = [7.0, 5.0, 3.0, 2.0];
    for b in [48.0, 53.0, 59.0] {
        for (n, t, tie, len) in [
            ("normal", T::Normal, false, 0.95),
            ("short", T::Normal, false, 0.6),
            ("soft", T::SoftTongue, false, 0.95),
            ("slur", T::Normal, true, 1.0),
            ("back", T::BackTongue, false, 0.8),
            ("slapped", T::Slap, false, 0.9),
        ] {
            let mut out = vec![0.0; (q * 6.0 * 48000.0) as usize];
            for (j, s) in steps.iter().enumerate() {
                let p = Play {
                    technique: t,
                    slur_from: (tie && j > 0).then(|| b + steps[j - 1]),
                    tie: tie && j < 3,
                    mute: if n == "short" { Mute::Clipped } else { Mute::Open },
                    ..Play::plain(b + s, q * len, 0.85)
                };
                let x = bf_sound::voice::engine2::play(&ENGINE2, &p, q * len + 0.06, 0);
                let at = (j as f64 * q * 48000.0) as usize;
                for (i, v) in x.iter().enumerate() {
                    if at + i < out.len() {
                        out[at + i] += v;
                    }
                }
            }
            w(&format!("run_{n}_{b}"), &out);
        }
    }
    let _ = Swell {
        from: 0.0,
        to: 1.0,
        over: 1.0,
    };
}
