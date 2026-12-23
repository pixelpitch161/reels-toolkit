//! The stands: everybody at once, each a throat of their own ([`super::tools::throat`]) with a pitch and a place of their own.

use bf_core::dmath;
use bf_sound::SRF;

use super::tools::{Mouth, Word, dice, len, throat};

/// Left and right.
pub(super) type Wide = Vec<[f64; 2]>;

/// "oh", "l", "eh", "ooh".
const O: Mouth = [470.0, 860.0, 2500.0];
const L: Mouth = [350.0, 1150.0, 2600.0];
const E: Mouth = [500.0, 1900.0, 2600.0];
const U: Mouth = [330.0, 760.0, 2300.0];

/// How many different throats a crowd is made of: the rest are the same ones from somewhere else, a moment later.
const THROATS: usize = 12;

/// `n` people saying what `word` says for one of them (its number and four dice), the late ones up to `late` seconds late.
fn everybody(n: usize, late: f64, seed: u64, word: impl Fn(usize, &[f64]) -> Vec<f64>) -> Wide {
    let own: Vec<Vec<f64>> = (0..n.min(THROATS))
        .map(|j| word(j, &dice(seed + 100 * j as u64, 4)))
        .collect();
    let long = own.iter().map(Vec::len).max().unwrap_or(0);
    let mut out = vec![[0.0; 2]; long + len(late)];
    for j in 0..n {
        let d = dice(seed + 7 + 31 * j as u64, 3);
        let from = (late * d[0] * d[0] * SRF) as usize;
        let (pan, g) = (2.0 * d[1] - 1.0, 0.5 + 0.5 * d[2]);
        let Some(x) = own.get(j % THROATS) else {
            break;
        };
        for (o, v) in out[from..].iter_mut().zip(x) {
            o[0] += v * g * (1.0 - 0.8 * pan);
            o[1] += v * g * (1.0 + 0.8 * pan);
        }
    }
    let top = out.iter().flatten().fold(1e-9f64, |m, v| m.max(v.abs()));
    out.iter_mut().flatten().for_each(|v| *v /= top);
    out
}

/// Two thirds of them low, the rest high.
fn pitch(j: usize, d: f64) -> f64 {
    if j % 3 == 2 { 215.0 + 90.0 * d } else { 118.0 + 72.0 * d }
}

/// "O-LÉ!": the LÉ begins `o` seconds in and lasts `le`.
pub(super) fn ole(n: usize, o: f64, le: f64, seed: u64) -> Wide {
    everybody(n, 0.05, seed, |j, d| {
        let f = pitch(j, d[0]);
        let secs = o + le * (0.85 + 0.3 * d[1]);
        let at = o / secs;
        throat(
            &Word {
                secs,
                hz: &[(0.0, 0.8 * f), (at, 0.95 * f), (at + 0.16, 1.32 * f), (1.0, 0.86 * f)],
                mouth: &[(0.0, O), (0.7 * at, O), (0.95 * at, L), (at + 0.07, E), (1.0, E)],
                loud: &[
                    (0.0, 0.0),
                    (0.25 * at, 0.55),
                    (0.8 * at, 0.5),
                    (0.95 * at, 0.25),
                    (at + 0.05, 1.0),
                    (0.7, 0.7),
                    (1.0, 0.0),
                ],
                breath: 0.6,
                rough: 0.03,
                top: 3600.0,
            },
            seed + 1000 + j as u64,
        )
    })
}

/// "OOOH!": up, and down again over `secs`.
pub(super) fn ooh(n: usize, secs: f64, seed: u64) -> Wide {
    everybody(n, 0.1, seed, |j, d| {
        let f = pitch(j, d[0]);
        throat(
            &Word {
                secs: secs * (0.8 + 0.2 * d[1]),
                hz: &[(0.0, 0.95 * f), (0.18, 1.4 * f), (0.5, 1.25 * f), (1.0, 0.8 * f)],
                mouth: &[(0.0, U), (0.3, O), (1.0, U)],
                loud: &[(0.0, 0.0), (0.12, 1.0), (0.45, 0.7), (1.0, 0.0)],
                breath: 0.8,
                rough: 0.03,
                top: 3600.0,
            },
            seed + 2000 + j as u64,
        )
    })
}

/// Everybody is moved: "awww", down.
pub(super) fn aww(n: usize, secs: f64, seed: u64) -> Wide {
    everybody(n, 0.12, seed, |j, d| {
        let f = 1.25 * pitch(j, d[0]);
        throat(
            &Word {
                secs: secs * (0.8 + 0.2 * d[1]),
                hz: &[(0.0, f), (0.25, 1.15 * f), (1.0, 0.74 * f)],
                mouth: &[(0.0, [640.0, 1100.0, 2500.0]), (0.4, O), (1.0, U)],
                loud: &[(0.0, 0.0), (0.2, 1.0), (0.6, 0.6), (1.0, 0.0)],
                breath: 0.7,
                rough: 0.02,
                top: 3600.0,
            },
            seed + 3000 + j as u64,
        )
    })
}

/// They laugh: "ha ha ha ha", `ha` seconds from one to the next.
pub(super) fn laugh(n: usize, ha: f64, seed: u64) -> Wide {
    let times = 5;
    everybody(n, 0.2, seed, |j, d| {
        let f = 1.2 * pitch(j, d[0]);
        let step = ha * (0.85 + 0.3 * d[1]);
        let one = throat(
            &Word {
                secs: 0.72 * step,
                hz: &[(0.0, 1.1 * f), (1.0, 0.9 * f)],
                mouth: &[(0.0, [700.0, 1250.0, 2600.0])],
                loud: &[(0.0, 0.2), (0.15, 1.0), (1.0, 0.0)],
                breath: 1.0,
                rough: 0.02,
                top: 3600.0,
            },
            seed + 4000 + j as u64,
        );
        let mut x = Vec::new();
        for i in 0..times {
            super::tools::lay(&mut x, &one, step * f64::from(i), dmath::pow(0.82, f64::from(i)));
        }
        x
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They all say it, from everywhere, and the LÉ is louder than the O and begins when it should.
    #[test]
    fn the_stands_say_ole_together() {
        let (o, le) = (0.18, 0.6);
        let x = ole(24, o, le, 5);
        assert!(x.iter().flatten().all(|v| v.is_finite()));
        let rms = |a: f64, b: f64, c: usize| {
            let y = &x[(a * SRF) as usize..(b * SRF) as usize];
            (y.iter().map(|v| v[c] * v[c]).sum::<f64>() / y.len() as f64).sqrt()
        };
        for c in 0..2 {
            assert!(rms(o + 0.05, o + 0.25, c) > 1.5 * rms(0.02, o - 0.02, c), "ear {c}");
        }
        assert!(x[0][0].abs() < 0.01 && x[x.len() - 1][1].abs() < 0.01);
        for y in [ooh(18, 0.9, 3), aww(14, 0.9, 3), laugh(16, 0.17, 3)] {
            let top = y.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!((top - 1.0).abs() < 1e-9);
        }
    }
}
