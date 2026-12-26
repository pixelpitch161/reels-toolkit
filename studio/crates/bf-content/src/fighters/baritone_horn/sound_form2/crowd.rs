//! The stands: everybody at once, each a throat of their own ([`super::tools::throat`]) with a pitch and a place of their own.
//! They clap, gasp and laugh; they never say a word.

use bf_core::dmath;
use bf_sound::SRF;

use super::tools::{Mouth, Word, click, dice, lay, len, throat};

/// Left and right.
pub(super) type Wide = Vec<[f64; 2]>;

/// "oh", "ooh".
const O: Mouth = [470.0, 860.0, 2500.0];
const U: Mouth = [330.0, 760.0, 2300.0];

/// How many different throats a crowd is made of: the rest are the same ones from somewhere else, a moment later.
const THROATS: usize = 12;

/// `n` people doing what `word` does for one of them (its number and four dice), the late ones up to `late` seconds late.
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

/// They clap: `n` pairs of hands, the first time all at once, then each at a pace of its own, fewer and fewer, for `secs`.
/// (Nobody says a word: no fighter's moves have anybody speak.)
pub(super) fn applause(n: usize, secs: f64, seed: u64) -> Wide {
    everybody(n, 0.05, seed, |j, d| {
        let own = seed + 5000 + 40 * j as u64;
        let pace = 0.12 + 0.07 * d[0];
        let mut x = vec![0.0; len(secs)];
        let mut t = 0.0;
        for i in 0..40 {
            let u = t / secs;
            if u > 0.75 + 0.2 * d[1] {
                break;
            }
            // (flat hands and hollow ones)
            let (lo, hi) = (420.0 + 380.0 * d[2], 1700.0 + 1300.0 * d[3]);
            let one = click(lo, hi, 0.009, own + i);
            lay(&mut x, &one, t, if i == 0 { 1.0 } else { 0.62 * (1.0 - u) });
            t += pace * (0.9 + 0.2 * dice(own + 20 + i, 1)[0]);
        }
        x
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
            lay(&mut x, &one, step * f64::from(i), dmath::pow(0.82, f64::from(i)));
        }
        x
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They clap together once, from everywhere, and it dies away by itself.
    #[test]
    fn the_stands_clap() {
        let x = applause(24, 0.8, 5);
        assert!(x.iter().flatten().all(|v| v.is_finite()));
        let rms = |a: f64, b: f64, c: usize| {
            let y = &x[(a * SRF) as usize..(b * SRF) as usize];
            (y.iter().map(|v| v[c] * v[c]).sum::<f64>() / y.len() as f64).sqrt()
        };
        for c in 0..2 {
            assert!(rms(0.0, 0.08, c) > 1.5 * rms(0.2, 0.4, c), "ear {c}");
            assert!(rms(0.2, 0.4, c) > 1.5 * rms(0.7, 0.8, c), "ear {c}");
        }
        assert!(x[x.len() - 1][1].abs() < 0.01);
        for y in [ooh(18, 0.9, 3), aww(14, 0.9, 3), laugh(16, 0.17, 3)] {
            let top = y.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!((top - 1.0).abs() < 1e-9);
        }
    }
}
