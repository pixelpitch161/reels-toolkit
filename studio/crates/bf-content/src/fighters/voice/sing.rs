//! The VOICE's sung words for its moves (the karaoke's lyrics, the backing singers' DOO and WOP, WORD STEPS'
//! scale), built the way a voice works: the vocal folds buzz (a glottal pulse train, a breath of air through them, a
//! scoop up into the note and a vibrato that blooms on a held one), and the throat and mouth shape the buzz (four
//! resonances, the formants, in a cascade as the vocal tract has them) into a consonant that glides into its vowel.
//! [`sing`] sings one syllable.

use bf_core::dmath::{self, PI, TAU};
use bf_sound::SRF;

/// A shape of the throat and mouth: four formants (Hz).
type Shape = [f64; 4];

// vowels, as a singer opens them (a mezzo's formants, a little wide)
const A: Shape = [760.0, 1150.0, 2500.0, 3350.0];
const AH: Shape = [700.0, 1080.0, 2550.0, 3400.0];
const E: Shape = [560.0, 1820.0, 2500.0, 3400.0];
const EI: Shape = [380.0, 2150.0, 2800.0, 3500.0];
const I: Shape = [300.0, 2250.0, 2950.0, 3550.0];
const O: Shape = [480.0, 820.0, 2600.0, 3350.0];
const OU: Shape = [380.0, 720.0, 2500.0, 3300.0];
const U: Shape = [330.0, 850.0, 2300.0, 3300.0];
// consonants' shapes: L, W, the lips closed (B), the tongue at the teeth (D)
const L: Shape = [380.0, 1250.0, 2650.0, 3300.0];
const W: Shape = [300.0, 620.0, 2250.0, 3250.0];
const LIPS: Shape = [260.0, 900.0, 2200.0, 3200.0];
const TEETH: Shape = [280.0, 1700.0, 2700.0, 3300.0];

/// How a syllable starts.
#[derive(Clone, Copy, PartialEq)]
enum Onset {
    /// Straight into the voice (L, Y, W: voiced, the shape glides).
    Voiced,
    /// A breath through the shape first (H).
    Breath,
    /// A little burst of air as the closure opens (B, D).
    Burst,
}

/// A syllable: how it starts, the shape it starts from, its vowel, and the vowel it turns toward at its end.
struct Syl {
    onset: Onset,
    from: Shape,
    vowel: Shape,
    to: Option<Shape>,
}

fn syl(word: &str) -> Syl {
    let w: String = word.chars().filter(char::is_ascii_alphabetic).collect();
    let s = |onset, from, vowel, to| Syl { onset, from, vowel, to };
    match w.as_str() {
        "LA" => s(Onset::Voiced, L, A, None),
        "OH" => s(Onset::Voiced, O, O, Some(OU)),
        "OOH" => s(Onset::Voiced, U, U, None),
        "YEAH" => s(Onset::Voiced, I, E, Some(A)),
        "HEY" => s(Onset::Breath, E, E, Some(EI)),
        "DOO" => s(Onset::Burst, TEETH, U, None),
        "BE" => s(Onset::Burst, LIPS, I, None),
        "WAH" => s(Onset::Voiced, W, AH, None),
        "WOO" => s(Onset::Voiced, W, U, None),
        // DOO-WOP's: the backing singers' WOP (shut by the lips), their SH-BOOM (a hiss, then a hummed close), the
        // bass's BOM
        "WOP" => s(Onset::Voiced, W, AH, Some(LIPS)),
        "SHBOOM" => s(Onset::Breath, TEETH, U, Some(LIPS)),
        "BOM" => s(Onset::Burst, LIPS, O, Some(LIPS)),
        // WORD STEPS' scale: DO RE MI FA SO LA TI DO (LA above; M hummed through closed lips, F and S a breath
        // through the teeth, R a voiced glide)
        "DO" => s(Onset::Burst, TEETH, O, Some(OU)),
        "RE" => s(Onset::Voiced, L, EI, None),
        "MI" => s(Onset::Voiced, LIPS, I, None),
        "FA" => s(Onset::Breath, TEETH, A, None),
        "SO" => s(Onset::Breath, TEETH, O, Some(OU)),
        "TI" => s(Onset::Burst, TEETH, I, None),
        _ => s(Onset::Voiced, AH, AH, None),
    }
}

/// A two-pole resonance (a formant) whose frequency may move every sample.
#[derive(Default)]
struct Res {
    y1: f64,
    y2: f64,
}

impl Res {
    fn run(&mut self, x: f64, f: f64, bw: f64) -> f64 {
        let c = -dmath::exp(-TAU * bw / SRF);
        let b = 2.0 * dmath::exp(-PI * bw / SRF) * dmath::cos(TAU * f / SRF);
        let a = 1.0 - b - c;
        let y = a * x + b * self.y1 + c * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

fn lerp(a: Shape, b: Shape, u: f64) -> Shape {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}

fn smooth(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// A small, steady noise from a seed (xorshift), -1 to 1.
struct Noise(u64);

impl Noise {
    fn next(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

/// The syllable `word` sung on MIDI note `m` for `dur` seconds (its release rings on after), at velocity `vel`
/// (0 to 1). `seed` varies the breath and the vibrato's start. Peak about `vel`.
pub fn sing(m: f64, dur: f64, word: &str, vel: f64, seed: u64) -> Vec<f64> {
    let sy = syl(word);
    let rel = 0.12;
    let n = ((dur + rel) * SRF) as usize;
    let f0 = 440.0 * dmath::pow(2.0, (m - 69.0) / 12.0);
    let mut noise = Noise(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let vib_ph = (seed % 97) as f64 / 97.0 * TAU;
    let mut res: [Res; 4] = Default::default();
    let bw = [85.0, 105.0, 150.0, 230.0];
    // the consonant: how long the shape takes to open into the vowel, and the breath or burst before the voice
    let (glide, pre) = match sy.onset {
        Onset::Voiced => (0.07, 0.0),
        Onset::Breath => (0.05, 0.06),
        Onset::Burst => (0.045, 0.012),
    };
    let mut ph = 0.0;
    let mut tilt = 0.0;
    let mut out = Vec::with_capacity(n);
    let mut peak: f64 = 1e-9;
    for j in 0..n {
        let t = j as f64 / SRF;
        // the pitch: a scoop up into the note, then a vibrato that blooms if the note is held
        let scoop = -0.45 * (1.0 - smooth((t - pre) / 0.08));
        let depth = 0.32 * smooth((t - 0.22) / 0.3);
        let cents = scoop + depth * dmath::sin(TAU * 5.6 * t + vib_ph) + 0.03 * noise.next();
        let f = f0 * dmath::pow(2.0, cents / 12.0);
        // the folds: a falling saw (the buzz), its top end softened as a glottal pulse's is
        let voiced = t >= pre;
        let mut x = 0.0;
        if voiced {
            ph += f / SRF;
            if ph >= 1.0 {
                ph -= 1.0;
            }
            x = 1.0 - 2.0 * ph;
            // a little breath riding on the buzz
            x += 0.05 * noise.next();
        }
        tilt += (x - tilt) * 0.35;
        let mut src = tilt;
        match sy.onset {
            Onset::Breath if t < pre => src = 0.35 * noise.next(),
            Onset::Burst if t < pre => src = 0.6 * noise.next() * (1.0 - t / pre),
            _ => {}
        }
        // the shape: from the consonant into the vowel, and toward the end vowel over the note's last third
        let mut shape = lerp(sy.from, sy.vowel, smooth((t - pre) / glide));
        if let Some(to) = sy.to {
            shape = lerp(shape, to, smooth((t - dur * 0.55) / (dur * 0.4).max(0.05)));
        }
        let mut y = src;
        for (i, r) in res.iter_mut().enumerate() {
            y = r.run(y, shape[i].min(SRF * 0.45), bw[i]);
        }
        // the loudness: the consonant softer, a quick swell into the vowel, the release
        let open = match sy.onset {
            Onset::Voiced => 0.45 + 0.55 * smooth((t - 0.015) / glide),
            Onset::Breath => {
                if t < pre {
                    0.5
                } else {
                    0.6 + 0.4 * smooth((t - pre) / 0.04)
                }
            }
            Onset::Burst => {
                if t < pre {
                    1.0
                } else {
                    0.55 + 0.45 * smooth((t - pre) / 0.03)
                }
            }
        };
        let att = smooth(t / 0.012);
        let end = if t > dur {
            dmath::exp(-(t - dur) / (rel * 0.35))
        } else {
            1.0
        };
        let v = y * open * att * end;
        peak = peak.max(v.abs());
        out.push(v);
    }
    let g = vel / peak;
    for v in &mut out {
        *v *= g;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every word of the lyrics sings: finite, as loud as asked, and as long as asked plus its release.
    #[test]
    fn every_word_sings() {
        for w in [
            "LA", "OH", "OOH", "YEAH", "HEY", "DOO", "BE", "WAH", "WOO", "OH!", "HEY!", "WOO!", "WOP", "SH-BOOM!",
            "BOM",
        ] {
            let x = sing(67.0, 0.4, w, 0.8, 7);
            assert_eq!(x.len(), ((0.4 + 0.12) * SRF) as usize);
            assert!(x.iter().all(|v| v.is_finite()));
            let peak = x.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            assert!((peak - 0.8).abs() < 1e-6, "{w}: {peak}");
        }
    }
}
