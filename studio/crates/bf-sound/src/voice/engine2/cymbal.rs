//! The drum kit's cymbals: its hi-hat, ride and crash, made the classic synthesiser way from a recipe (the lead's
//! second fix of Dk8's cymbals, after Aedan's "too loud", "phaser-y" and then "too washed out": the sketch
//! `synth_v2.py` with `recipe_v2.json` and `kind_db.json`, `bars3fix2/sketches/`).
//!
//! Each cymbal is one source: its own set of unrelated tones (from 400-450 Hz up to 18 kHz, no two closer than 0.6%),
//! the same on both sides, plus a little noise that differs between the sides; the hi-hat also its six classic
//! squares, the ride its ping (the bow) or its bell. The source is split into octave bands (125 Hz to 16 kHz), and each
//! band is shaped by its own level over time: four levels, at 4 ms, 0.1 s, 0.8 s and 2.5 s after the hit, straight
//! lines in dB between them (the recipe, fitted so each band's energy over the hit's first 30 ms, to 0.3 s, to 1.5 s
//! and to 3.5 s is a recorded cymbal's; no recorded sound is used). Louder is brighter (the bands over 2 kHz grow a
//! little faster with strength). Each hit is drawn afresh from its seed: numpy's generator, so a seed's hit is the
//! sketch's.
//!
//! **For the DRUMS kit** (which wires these into its part, with its own level for each piece):
//!
//! - [`Cymbal::of_play`] turns a General MIDI drum note and its [`Play`] into the cymbal it strikes (42 the closed
//!   hi-hat, 44 the foot's chick, 46 the open hi-hat; [`Technique::HatClosed`], [`Technique::HatHalf`],
//!   [`Technique::HatOpen`], [`Technique::FootChick`], [`Technique::FootSplash`] ask a hi-hat state on any hi-hat
//!   number; 51 and 59 the ride's bow, 53 or [`Technique::Bell`] its bell; 49, 52, 55 and 57 the crash), or `None`.
//! - [`strength`] is the hit's strength from the note (`vel` plus 0.15 of its accent, at most 1).
//! - [`choke_of`] is when the hit is stopped: an open, half-open or splashed hat by the next hi-hat note (pass its
//!   distance in seconds), any cymbal with [`Mute::Choked`] at the end of its `dur` (a hand grabbing a crash or the
//!   ride; on an open hat the bark, the foot closing it), whichever comes first.
//! - [`hit`]`(cymbal, strength, choke, seed, fs)` is the hit: stereo, `fs` samples a second, already panned as the
//!   sketch places each cymbal (the hi-hat 0.35 right, the ride 0.45 right, the crash 0.4 left), at the recipe's level
//!   with each kind's own level against the others of its cymbal (`KIND_DB`). The kit's balance (each piece's gain,
//!   `gains_db.json`: Aedan picks e or f) is the kit's to apply. [`Cymbal::secs`] is how long a hit is.
//!
//! The sketch gave each hit of a riff the next seed of `default_rng(6).integers(1e6)`; any seed will do (the kit's
//! repeats may take turns among a few).

use std::sync::OnceLock;

use bf_core::dmath::{self, PI};
use bf_core::rng::Generator;

use super::play::{Mute, Play, Technique};
use crate::dsp::{FilterKind, Sos, butter_sos, sosfilt};

/// A cymbal of the kit, as it is struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cymbal {
    /// The hi-hat struck closed: a short "tss".
    HatClosed,
    /// The hi-hat's two cymbals clapped by the foot: a soft chick.
    HatFoot,
    /// The hi-hat struck half open: a longer sizzle.
    HatHalf,
    /// The hi-hat struck open: it rings until the foot closes it.
    HatOpen,
    /// The foot's splash: the hi-hat clapped and let ring open.
    HatSplash,
    /// The ride struck on its bow: a ping and its wash.
    RideBow,
    /// The ride struck on its bell: a clear, ringing bell.
    RideBell,
    /// The crash.
    Crash,
}

/// Which cymbal a kind is of: its tones.
#[derive(Clone, Copy, PartialEq)]
enum Family {
    Hat,
    Ride,
    Crash,
}

impl Cymbal {
    /// Every cymbal and stroke, in the recipe's order.
    pub const ALL: [Cymbal; 8] = [
        Cymbal::HatClosed,
        Cymbal::HatFoot,
        Cymbal::HatHalf,
        Cymbal::HatOpen,
        Cymbal::HatSplash,
        Cymbal::RideBow,
        Cymbal::RideBell,
        Cymbal::Crash,
    ];

    fn idx(self) -> usize {
        self as usize
    }

    fn family(self) -> Family {
        match self {
            Cymbal::RideBow | Cymbal::RideBell => Family::Ride,
            Cymbal::Crash => Family::Crash,
            _ => Family::Hat,
        }
    }

    /// How long a hit is, s (the sketch's).
    pub fn secs(self) -> f64 {
        [0.6, 0.5, 1.6, 3.0, 2.5, 4.0, 4.0, 5.0][self.idx()]
    }

    /// Where the sketch places it, -1 left to 1 right.
    pub fn pan(self) -> f64 {
        match self.family() {
            Family::Hat => 0.35,
            Family::Ride => 0.45,
            Family::Crash => -0.4,
        }
    }

    /// The cymbal General MIDI drum note `gm`, played as `play`, strikes; `None` for a note that is not a cymbal.
    pub fn of_play(gm: i32, play: &Play) -> Option<Cymbal> {
        let hat = match play.technique {
            Technique::HatClosed => Some(Cymbal::HatClosed),
            Technique::HatHalf => Some(Cymbal::HatHalf),
            Technique::HatOpen => Some(Cymbal::HatOpen),
            Technique::FootChick => Some(Cymbal::HatFoot),
            Technique::FootSplash => Some(Cymbal::HatSplash),
            _ => None,
        };
        match gm {
            42 => Some(hat.unwrap_or(Cymbal::HatClosed)),
            44 => Some(hat.unwrap_or(Cymbal::HatFoot)),
            46 => Some(hat.unwrap_or(Cymbal::HatOpen)),
            53 => Some(Cymbal::RideBell),
            51 | 59 if play.technique == Technique::Bell => Some(Cymbal::RideBell),
            51 | 59 => Some(Cymbal::RideBow),
            49 | 52 | 55 | 57 => Some(Cymbal::Crash),
            _ => None,
        }
    }
}

/// A hit's strength from its note: `vel` and 0.15 of its accent, at most 1 (the sketch's).
pub fn strength(play: &Play) -> f64 {
    let v = play.vel + 0.15 * play.accent;
    if v.is_finite() { v.min(1.0) } else { 0.0 }
}

/// When a hit of `c` played as `play` is stopped, s after it: an open, half-open or splashed hat when the next hi-hat
/// note comes (`next_hat` s later, if there is one); any cymbal with [`Mute::Choked`] at the end of its `dur` (a crash
/// or the ride grabbed by a hand, a hat's bark: opened and closed by the foot), or at the next hi-hat note if that
/// comes first.
pub fn choke_of(c: Cymbal, play: &Play, next_hat: Option<f64>) -> Option<f64> {
    let open_hat = matches!(c, Cymbal::HatOpen | Cymbal::HatHalf | Cymbal::HatSplash);
    let by_foot = next_hat.filter(|t| open_hat && t.is_finite());
    let by_hand = Some(play.dur).filter(|t| play.mute == Mute::Choked && t.is_finite());
    match (by_foot, by_hand) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
    .map(|t| t.max(0.0))
}

/// Each band's level (dB) at 4 ms, 0.1 s, 0.8 s and 2.5 s after the hit, for each kind in [`Cymbal::ALL`]'s order,
/// bands 125 Hz to 16 kHz (`recipe_v2.json`).
#[rustfmt::skip]
const RECIPE: [[[f64; 4]; 8]; 8] = [
    // closed
    [
        [-0.39628010849826245, 1.7091918660590668, -60.23591688694293, 3.7542407152376143],
        [-13.17614299050868, -26.028797029211947, -92.36900424732549, 6.598648030526448],
        [-10.491892053412183, -27.481463070879233, -83.84790635768094, 14.41082825579749],
        [-20.698239905424526, -37.50822410178681, -89.94701192781383, 10.343355203279643],
        [-18.682638245853667, -20.806754785240447, -97.00340645279445, 12.071509738483257],
        [-5.97698167742815, -13.413117672705367, -89.02982933741932, 17.710966095255827],
        [-2.819231896397818, -6.699137567473525, -99.70549908522383, 16.81678263693381],
        [0.6803207890052193, -5.140460311819187, -123.02805831948255, 5.391345506536737],
    ],
    // foot
    [
        [6.0, 9.865463582856373, -82.54682785668469, 6.594815010791024],
        [5.236970183647287, -24.271852637354208, -58.84391555879993, 19.02962735240537],
        [-25.81329427781719, -56.07435680707835, -89.77930931703781, 12.87062933750235],
        [-25.283517395698574, -44.16715417278667, -91.98861649789659, 5.3531106291150365],
        [-14.355754450758619, -41.18426459989898, -89.9931991373533, 6.0395087250651045],
        [-7.560505893935766, -37.997529455645086, -81.434302547963, 10.127234681272313],
        [-4.668253177122374, -25.61651244307598, -98.82296122925786, 8.776739123200059],
        [0.32671398555306014, -31.187205221833445, -118.64203276614329, -0.7281383911258743],
    ],
    // half
    [
        [-4.982856140144424, -3.535460582719821, -62.356910773553665, -4.445956111335873],
        [-23.302594422926884, -26.19654907714347, -59.08672799328462, -82.6228383174984],
        [-11.281667483870828, -21.183796671463696, -71.55767883049303, -100.68383975504535],
        [-22.760477105290466, -24.53020342194024, -79.84362456579584, -96.50447059205052],
        [-19.91090877329776, -17.124635137433696, -78.52788035092722, -93.24261915604266],
        [-5.6394366093024635, -6.268926335038969, -69.01096726421349, -90.87729824535813],
        [-3.0542800617940933, -3.755887526933045, -71.91015395469373, -97.61820528302506],
        [0.7136139874238836, -3.737811887520268, -77.76931352772044, -89.73605086135015],
    ],
    // open
    [
        [-6.9858677152787445, 0.4581478453811975, -33.821523565645634, -35.20444331076702],
        [-7.558417105204617, -62.51818566689729, -76.26992178173234, -101.38128055222901],
        [-8.321060625324503, -10.903972587735458, -32.66026600896372, -61.34093771242588],
        [-22.390951910895982, -22.179641999053683, -33.900591227541526, -78.7541233995069],
        [-12.186926724211117, -12.886979401235516, -24.671173099040068, -57.79067147926466],
        [-4.449369144061175, -3.413951661739054, -16.95982475589218, -54.65185137191108],
        [-2.2874186101513008, -2.8928849189240258, -18.089031229609102, -53.121654632896146],
        [1.4703676254849185, -5.997155254135206, -20.777801822421875, -59.09313183575169],
    ],
    // splash
    [
        [-7.024377421483389, 3.0310876309525816, -58.25432416766368, -51.62650712568748],
        [-7.905040842910195, -61.3916716169879, -91.12493100591061, -121.01441421162667],
        [-7.9099862894341975, -9.786596026857675, -51.43896212651916, -83.56051350333502],
        [-21.873638640987554, -20.45461314687135, -50.37389224732515, -101.81257058154807],
        [-12.482541713469606, -11.015457083715607, -41.4066035581579, -81.40342279393029],
        [-4.1986626967904765, -1.8348219263527992, -33.67545483688842, -78.32542385190911],
        [-2.521261108338706, -1.1436420694190688, -35.43742360924698, -76.35395325840133],
        [1.594987952961607, -4.571735074606361, -38.307477294472335, -81.93534906313023],
    ],
    // bow
    [
        [6.0, -96.9598239018525, -103.1192996942111, -96.34436979192446],
        [6.0, 20.97160279310638, 11.90722932618233, 4.866519213776573],
        [-10.104568365014618, -12.093279531273833, -29.165558426608676, -35.041846858703074],
        [-10.659852863534, -21.318175982599012, -20.906813595432087, -25.755018389148088],
        [-7.626088931300164, -4.728180036606326, -18.111369729605073, -32.126662421537745],
        [0.0, -9.557900669347982, -27.67430769852693, -41.9525872782836],
        [-1.7703660076665075, -7.881133110799996, -37.87769421203285, -80.2520869912964],
        [0.31979024267272277, -22.73119078511092, -76.08411749003648, -59.67670317315678],
    ],
    // bell
    [
        [-43.77858872978713, -109.13952092821307, -117.72475168258111, -71.47933078212007],
        [6.0, 9.76358276590588, -1.1382513078528942, -16.413078548349354],
        [-20.809128293680796, -50.11441632976614, -54.929890852491084, -51.54888799814078],
        [-12.890640740307541, -24.117364319712365, -26.009114683414452, -36.71517517013427],
        [-16.919074489149153, -24.038155469635807, -31.538604872655082, -43.998514709611975],
        [0.0, -10.019403820262221, -32.35545851191716, -57.499385846086625],
        [-6.1891165649218305, -25.19184058731724, -64.90815728245562, -109.6648561479134],
        [-1.3303031599556283, -29.820079488501733, -69.87151149332934, -67.41711412259403],
    ],
    // crash
    [
        [6.0, -56.57629705795867, -53.24792690181535, -30.846528675277014],
        [6.0, 20.814811143974715, 6.01598769865756, 2.413117888219095],
        [-3.246526409213312, -14.882351339112052, -15.230803744259473, -26.11917966267921],
        [-15.24440698692491, -9.209228492612072, -15.165639265417123, -19.86870576610549],
        [-7.02335867860408, -7.769407749054948, -12.428628031190899, -22.45852309983702],
        [-0.9168190388502949, -6.025615828731577, -13.62357930215794, -25.192740883830485],
        [-4.18554584284162, -7.401463211599395, -31.440168728889837, -72.72815151700576],
        [1.5918454525969565, -21.69672217440102, -60.84697810717102, -86.93835805479394],
    ],
];

/// Each kind's level against the others of its cymbal, dB (`kind_db.json`, set so the hi-hat's states and the ride's
/// bow and bell sit as a drummer's do).
const KIND_DB: [f64; 8] = [0.0, -0.01, -0.38, -2.02, -2.89, 0.0, 7.73, 0.0];

/// The anchors of a band's level over time, s.
const ANCH: [f64; 4] = [0.004, 0.1, 0.8, 2.5];
/// The octave bands' centres, Hz.
const OCT: [f64; 8] = [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16_000.0];
/// The hi-hat's six classic squares (the third 1% low, so no two overtones meet within 3 Hz), Hz.
const METAL_HH: [f64; 6] = [205.3, 304.4, 366.0, 522.7, 540.0, 800.0];
/// The ride's ping (on its bow) and its bell: a few clear tones in its tone set, Hz.
const PING_BOW: [f64; 6] = [2140.0, 2890.0, 3770.0, 4690.0, 5930.0, 7310.0];
const PING_BELL: [f64; 8] = [412.0, 780.0, 1170.0, 1590.0, 2440.0, 3310.0, 4870.0, 6230.0];
/// The time a hit takes to reach its level, s.
const ATTACK: f64 = 0.0004;
/// How long a choke takes, s.
const CHOKE_FADE: f64 = 0.03;

/// `count` unrelated tones from `lo` to `hi` Hz, a geometric row each moved at random by up to 0.45 of its step,
/// none within 0.6% of the one under it (numpy's draw of `seed`, as the sketch's `partials`).
fn partials(lo: f64, hi: f64, count: usize, seed: u64) -> Vec<f64> {
    let mut r = Generator::new(seed);
    let (a, b) = (dmath::log10(lo), dmath::log10(hi));
    let step = (b - a) / (count - 1) as f64;
    let mut f: Vec<f64> = (0..count)
        .map(|i| {
            let g = if i == 0 {
                lo
            } else if i == count - 1 {
                hi
            } else {
                dmath::pow(10.0, i as f64 * step + a)
            };
            g * dmath::exp(r.uniform(-0.45, 0.45) * dmath::ln(hi / lo) / count as f64)
        })
        .collect();
    f.sort_by(f64::total_cmp);
    let mut keep = vec![f[0]];
    for &v in &f[1..] {
        if v / keep[keep.len() - 1] > 1.006 {
            keep.push(v);
        }
    }
    keep
}

/// Each cymbal's own tones (the hi-hat's, the ride's, the crash's), drawn once.
fn tone_set(f: Family) -> &'static [f64] {
    static SETS: OnceLock<[Vec<f64>; 3]> = OnceLock::new();
    let s = SETS.get_or_init(|| {
        [
            partials(450.0, 18_000.0, 420, 101),
            partials(450.0, 18_000.0, 560, 202),
            partials(400.0, 18_000.0, 700, 303),
        ]
    });
    match f {
        Family::Hat => &s[0],
        Family::Ride => &s[1],
        Family::Crash => &s[2],
    }
}

/// Adds `scale` times the sum of `amps[k] sin(2 pi freqs[k] i / fs + phases[k])` to `out`: each tone a turning
/// phasor, set afresh every 1,024 samples.
fn add_tones(out: &mut [f64], freqs: &[f64], amps: &[f64], phases: &[f64], scale: f64, fs: f64) {
    const LANES: usize = 8;
    const RESET: usize = 1024;
    let k = freqs.len().div_ceil(LANES) * LANES;
    let pad = |v: &[f64]| {
        let mut p = v.to_vec();
        p.resize(k, 0.0);
        p
    };
    let w: Vec<f64> = pad(&freqs.iter().map(|f| 2.0 * PI * f / fs).collect::<Vec<f64>>());
    let a: Vec<f64> = pad(&amps.iter().map(|a| a * scale).collect::<Vec<f64>>());
    let ph = pad(phases);
    let (cw, sw): (Vec<f64>, Vec<f64>) = w.iter().map(|w| (dmath::cos(*w), dmath::sin(*w))).unzip();
    let mut c = vec![0.0; k];
    let mut s = vec![0.0; k];
    for (start, block) in out.chunks_mut(RESET).enumerate().map(|(b, x)| (b * RESET, x)) {
        for j in 0..k {
            let arg = w[j] * start as f64 + ph[j];
            c[j] = dmath::cos(arg);
            s[j] = dmath::sin(arg);
        }
        for o in block.iter_mut() {
            let mut acc = [0.0f64; LANES];
            for (((cc, ss), (cwc, swc)), ac) in c
                .as_chunks_mut::<LANES>()
                .0
                .iter_mut()
                .zip(s.as_chunks_mut::<LANES>().0.iter_mut())
                .zip(cw.as_chunks::<LANES>().0.iter().zip(sw.as_chunks::<LANES>().0))
                .zip(a.as_chunks::<LANES>().0)
            {
                for l in 0..LANES {
                    acc[l] += ac[l] * ss[l];
                    let (x, y) = (cc[l], ss[l]);
                    cc[l] = x * cwc[l] - y * swc[l];
                    ss[l] = x * swc[l] + y * cwc[l];
                }
            }
            *o += acc.iter().sum::<f64>();
        }
    }
}

/// The cymbal's source over its first `m` of `n` samples, for each side: its tones (and the hi-hat's squares, the
/// ride's ping or bell), at a level of 1, plus each side's own noise; numpy's draws in the sketch's order.
fn source(c: Cymbal, n: usize, m: usize, rng: &mut Generator, fs: f64) -> [Vec<f64>; 2] {
    let fam = c.family();
    let set = tone_set(fam);
    let nyq = 0.5 * fs;
    let mut ton = vec![0.0; m];
    // the tones: their phases, then their strengths; each at its level over the sum of their powers
    let ph: Vec<f64> = set.iter().map(|_| rng.uniform(0.0, 2.0 * PI)).collect();
    let amp: Vec<f64> = set.iter().map(|_| rng.uniform(0.6, 1.0)).collect();
    let below = |f: &f64| *f < nyq;
    let keep = |v: &[f64]| -> Vec<f64> { v.iter().zip(set).filter(|(_, f)| below(f)).map(|(x, _)| *x).collect() };
    let (fk, ak, pk) = (keep(set), keep(&amp), keep(&ph));
    let mut tone_scale = 1.0 / (0.5 * amp.iter().map(|a| a * a).sum::<f64>()).sqrt();
    // the source's power, its parts' summed
    let mut pow = 1.0;
    if fam == Family::Hat {
        // 0.6 of the tones and 0.55 of the squares (each an odd row of overtones to 20 kHz, its phases a multiple of
        // the first), each at a level of 1
        tone_scale *= 0.6;
        let (mut f, mut a, mut p) = (vec![], vec![], vec![]);
        let mut sq = 0.0;
        for base in METAL_HH {
            let base = base * 1.7;
            let phase = rng.uniform(0.0, 2.0 * PI);
            let mut k = 1.0;
            while k * base < 20_000.0 {
                if k * base < nyq {
                    f.push(k * base);
                    a.push(1.0 / k);
                    p.push(k * phase);
                }
                sq += 0.5 / (k * k);
                k += 2.0;
            }
        }
        add_tones(&mut ton, &f, &a, &p, 0.55 / sq.sqrt(), fs);
        pow = 0.36 + 0.3025;
    }
    add_tones(&mut ton, &fk, &ak, &pk, tone_scale, fs);
    let ping: &[f64] = match c {
        Cymbal::RideBow => &PING_BOW,
        Cymbal::RideBell => &PING_BELL,
        _ => &[],
    };
    if !ping.is_empty() {
        let g = if c == Cymbal::RideBell { 0.8 } else { 0.45 };
        let pp: Vec<f64> = ping.iter().map(|_| rng.uniform(0.0, 2.0 * PI)).collect();
        let ones = vec![1.0; ping.len()];
        let kept: Vec<f64> = ping.iter().copied().filter(below).collect();
        add_tones(
            &mut ton,
            &kept,
            &ones[..kept.len()],
            &pp[..kept.len()],
            g / (0.5 * ping.len() as f64).sqrt(),
            fs,
        );
        pow += g * g;
    }
    // the whole at a level of 1 (the sum of its parts' powers: the sketch measured it over the hit, the same to
    // 0.02 dB), then each side's own noise (all of a side's draws, so the other side's are the sketch's)
    let norm = 1.0 / pow.sqrt();
    let noise = match fam {
        Family::Hat => 0.35,
        Family::Ride => 0.12,
        Family::Crash => 0.15,
    };
    let mut side = || {
        let z: Vec<f64> = (0..n).map(|_| rng.standard_normal()).collect();
        ton.iter()
            .zip(&z)
            .map(|(t, z)| t * norm + noise * z)
            .collect::<Vec<f64>>()
    };
    let l = side();
    let r = side();
    [l, r]
}

/// The octave bands' filters at `fs` (fourth-order Butterworth band-passes an octave wide, the top one held under
/// 23.5 kHz and under half the rate), and the 150 Hz high-pass after them.
fn filters(fs: f64) -> (Vec<Sos>, Sos) {
    let bands = OCT
        .iter()
        .map(|&fc| {
            let hi = (fc * std::f64::consts::SQRT_2).min(23_500.0).min(0.49 * fs);
            butter_sos(FilterKind::Bp, &[fc / std::f64::consts::SQRT_2, hi], 4, fs)
        })
        .collect();
    (bands, butter_sos(FilterKind::Hp, &[150.0], 2, fs))
}

/// A band's gain over its first `m` samples: straight lines in dB through the four anchors (before the first, its
/// level; after the last, the last slope carried on), times the hit's attack. Each line a constant ratio a sample,
/// set afresh at each anchor and every 4,096 samples.
fn envelope(lv: &[f64; 4], m: usize, fs: f64) -> Vec<f64> {
    let slope = (lv[3] - lv[2]) / (ANCH[3] - ANCH[2]);
    let db_at = |t: f64| {
        if t <= ANCH[0] {
            lv[0]
        } else if t >= ANCH[3] {
            lv[3] + slope * (t - ANCH[3])
        } else {
            let s = (1..4).find(|&s| t <= ANCH[s]).unwrap_or(3);
            lv[s - 1] + (lv[s] - lv[s - 1]) * (t - ANCH[s - 1]) / (ANCH[s] - ANCH[s - 1])
        }
    };
    let gain = |db: f64| dmath::pow(10.0, db / 20.0);
    let mut out = vec![0.0; m];
    let mut i = 0;
    while i < m {
        let t = i as f64 / fs;
        // to the next anchor (or 4,096 samples on)
        let next = ANCH
            .iter()
            .map(|a| (a * fs).ceil() as usize)
            .find(|&a| a > i)
            .unwrap_or(usize::MAX);
        let end = next.min(i + 4096).min(m);
        let g0 = gain(db_at(t));
        let step = if end > i + 1 {
            let t1 = (end - 1) as f64 / fs;
            dmath::pow(gain(db_at(t1)) / g0, 1.0 / (end - 1 - i) as f64)
        } else {
            1.0
        };
        let mut g = g0;
        for (j, o) in out[i..end].iter_mut().enumerate() {
            let tj = (i + j) as f64 / fs;
            *o = g * (tj / ATTACK).min(1.0);
            g *= step;
        }
        i = end;
    }
    out
}

/// One hit of cymbal `c` at strength `vel` (0 to 1), stopped `choke_at` s after it (see [`choke_of`]), as the take
/// drawn from `seed`: stereo, `fs` samples a second, [`Cymbal::secs`] long (or to the end of its choke), panned and
/// levelled as the sketch's.
pub fn hit(c: Cymbal, vel: f64, choke_at: Option<f64>, seed: u64, fs: f64) -> Vec<[f64; 2]> {
    let vel = if vel.is_finite() { vel.clamp(0.0, 1.0) } else { 0.0 };
    let n = (c.secs() * fs) as usize;
    // a choke: the sound fades to nothing over 30 ms (squared) and is not made past it
    let choke = choke_at
        .filter(|t| t.is_finite())
        .map(|t| ((t.max(0.0) * fs) as usize).min(n));
    let fade = (CHOKE_FADE * fs) as usize;
    let m = choke.map_or(n, |i| (i + fade).min(n));
    let mut rng = Generator::new(seed);
    let src = source(c, n, m, &mut rng, fs);
    let (bands, hp) = filters(fs);
    let rec = &RECIPE[c.idx()];
    let mut out = [vec![0.0; m], vec![0.0; m]];
    for (j, sos) in bands.iter().enumerate() {
        // louder is brighter: the bands over 2 kHz grow a little faster with strength
        let bright = dmath::pow(vel / 0.7, 0.35 * j.saturating_sub(4) as f64);
        let env = envelope(&rec[j], m, fs);
        for (o, s) in out.iter_mut().zip(&src) {
            let y = sosfilt(sos, &s[..m]);
            for ((o, y), e) in o.iter_mut().zip(&y).zip(&env) {
                *o += y * e * bright;
            }
        }
    }
    let level = dmath::pow(10.0, KIND_DB[c.idx()] / 20.0) * dmath::pow(vel, 1.3);
    let pan = c.pan();
    let gains = [(0.5 * (1.0 - pan)).sqrt(), (0.5 * (1.0 + pan)).sqrt()];
    let sides: Vec<Vec<f64>> = out
        .iter()
        .zip(gains)
        .map(|(o, g)| {
            let mut y = sosfilt(&hp, o);
            if let Some(i) = choke {
                let k = fade.min(m - i);
                for (q, v) in y[i..].iter_mut().enumerate() {
                    let r = match q {
                        _ if q >= k => 0.0,
                        _ if k == 1 => 1.0,
                        _ => 1.0 - q as f64 / (k - 1) as f64,
                    };
                    *v *= r * r;
                }
            }
            y.iter().map(|v| v * level * g).collect()
        })
        .collect();
    sides[0].iter().zip(&sides[1]).map(|(l, r)| [*l, *r]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f64 = 48_000.0;

    /// The energy of side `c` (or both, for `None`) over `a..b` seconds, dB.
    fn db(x: &[[f64; 2]], c: Option<usize>, a: f64, b: f64, fs: f64) -> f64 {
        let s = &x[((a * fs) as usize).min(x.len())..((b * fs) as usize).min(x.len())];
        let e: f64 = s
            .iter()
            .map(|v| match c {
                Some(c) => v[c] * v[c],
                None => v[0] * v[0] + v[1] * v[1],
            })
            .sum();
        10.0 * dmath::log10(e / s.len().max(1) as f64 + 1e-30)
    }

    /// The energy over `a..b` seconds of the band from `lo` to `hi` Hz, dB.
    fn band(x: &[[f64; 2]], lo: f64, hi: f64, a: f64, b: f64, fs: f64) -> f64 {
        let mid: Vec<f64> = x.iter().map(|v| 0.5 * (v[0] + v[1])).collect();
        let y = sosfilt(&butter_sos(FilterKind::Bp, &[lo, hi], 4, fs), &mid);
        let s = &y[((a * fs) as usize).min(y.len())..((b * fs) as usize).min(y.len())];
        10.0 * dmath::log10(s.iter().map(|v| v * v).sum::<f64>() / s.len().max(1) as f64 + 1e-30)
    }

    #[test]
    fn every_cymbal_is_finite_as_long_as_its_kind_and_on_its_side() {
        for c in Cymbal::ALL {
            let x = hit(c, 0.7, None, 5, FS);
            assert_eq!(x.len(), (c.secs() * FS) as usize, "{c:?}");
            assert!(x.iter().all(|v| v[0].is_finite() && v[1].is_finite()), "{c:?}");
            let side = db(&x, Some(1), 0.0, 0.3, FS) - db(&x, Some(0), 0.0, 0.3, FS);
            let want = 10.0 * dmath::log10((1.0 + c.pan()) / (1.0 - c.pan()));
            assert!((side - want).abs() < 0.5, "{c:?}: right {side} dB over left");
            let peak = x.iter().fold(0.0f64, |m, v| m.max(v[0].abs()).max(v[1].abs()));
            assert!(peak > 0.05 && peak < 4.0, "{c:?}: peak {peak}");
        }
    }

    #[test]
    fn a_closed_hat_is_short_an_open_one_rings_and_the_ride_and_crash_longer() {
        let fall = |c: Cymbal| {
            let x = hit(c, 0.7, None, 5, FS);
            db(&x, None, 0.0, 0.1, FS) - db(&x, None, 0.4, 0.5, FS)
        };
        let (closed, open, ride, crash) = (
            fall(Cymbal::HatClosed),
            fall(Cymbal::HatOpen),
            fall(Cymbal::RideBow),
            fall(Cymbal::Crash),
        );
        assert!(closed > open + 20.0, "closed {closed}, open {open}");
        assert!(
            open > 0.0 && ride < open + 10.0 && crash < open + 10.0,
            "{open} {ride} {crash}"
        );
    }

    #[test]
    fn a_choke_stops_the_hit_without_a_click() {
        for (c, at) in [(Cymbal::HatOpen, 0.25), (Cymbal::Crash, 0.4)] {
            let x = hit(c, 0.9, Some(at), 21, FS);
            assert_eq!(x.len(), ((at * FS) as usize + (CHOKE_FADE * FS) as usize), "{c:?}");
            let free = hit(c, 0.9, None, 21, FS);
            let i = (at * FS) as usize;
            assert!(
                x[..i].iter().zip(&free).all(|(a, b)| a == b),
                "{c:?}: the same until the choke"
            );
            // the fade's steps are no bigger than the ringing's own
            let step = |s: &[[f64; 2]]| s.windows(2).fold(0.0f64, |m, w| m.max((w[1][0] - w[0][0]).abs()));
            assert!(step(&x[i..]) <= step(&x[i - 1440..i]) * 1.01, "{c:?}");
            assert!(
                x[x.len() - 1][0].abs() < 1e-6 && x[x.len() - 1][1].abs() < 1e-6,
                "{c:?}"
            );
        }
    }

    #[test]
    fn louder_is_brighter_and_louder() {
        for c in [Cymbal::HatClosed, Cymbal::RideBow, Cymbal::Crash] {
            let soft = hit(c, 0.4, None, 7, FS);
            let hard = hit(c, 1.0, None, 7, FS);
            let top = |x: &[[f64; 2]]| band(x, 5657.0, 22_627.0, 0.0, 0.1, FS) - band(x, 1414.0, 2828.0, 0.0, 0.1, FS);
            assert!(top(&hard) > top(&soft) + 1.5, "{c:?}: {} vs {}", top(&hard), top(&soft));
            assert!(
                db(&hard, None, 0.0, 0.1, FS) > db(&soft, None, 0.0, 0.1, FS) + 9.0,
                "{c:?}"
            );
        }
    }

    #[test]
    fn a_seed_is_one_take_and_another_seed_another() {
        let a = hit(Cymbal::RideBell, 0.7, None, 3, FS);
        assert_eq!(a, hit(Cymbal::RideBell, 0.7, None, 3, FS));
        assert_ne!(a, hit(Cymbal::RideBell, 0.7, None, 4, FS));
        let (x, y) = (
            hit(Cymbal::Crash, 0.7, None, 3, FS),
            hit(Cymbal::Crash, 0.7, None, 4, FS),
        );
        assert!((db(&x, None, 0.0, 2.0, FS) - db(&y, None, 0.0, 2.0, FS)).abs() < 1.0);
    }

    #[test]
    fn at_another_rate_a_hit_is_the_same_cymbal() {
        for c in [Cymbal::HatClosed, Cymbal::HatOpen, Cymbal::Crash] {
            let a = hit(c, 0.7, None, 5, FS);
            let b = hit(c, 0.7, None, 5, 44_100.0);
            assert_eq!(b.len(), (c.secs() * 44_100.0) as usize);
            assert!(b.iter().all(|v| v[0].is_finite() && v[1].is_finite()));
            for (lo, hi) in [(707.0, 1414.0), (2828.0, 5657.0)] {
                let d = band(&a, lo, hi, 0.0, 0.3, FS) - band(&b, lo, hi, 0.0, 0.3, 44_100.0);
                assert!(d.abs() < 1.0, "{c:?} {lo} Hz: {d} dB");
            }
        }
    }

    #[test]
    fn odd_asks_stay_finite() {
        for (vel, choke) in [
            (f64::NAN, None),
            (2.0, None),
            (-1.0, None),
            (0.7, Some(-1.0)),
            (0.7, Some(99.0)),
            (0.7, Some(f64::NAN)),
        ] {
            for c in [Cymbal::HatOpen, Cymbal::Crash] {
                let x = hit(c, vel, choke, 1, 32_000.0);
                assert!(
                    x.iter()
                        .all(|v| v[0].is_finite() && v[1].is_finite() && v[0].abs() < 4.0),
                    "{c:?} {vel} {choke:?}"
                );
            }
        }
        assert!(
            hit(Cymbal::HatClosed, 0.0, None, 1, FS)
                .iter()
                .all(|v| v[0] == 0.0 && v[1] == 0.0)
        );
    }

    #[test]
    fn the_kit_finds_its_cymbal_strength_and_choke() {
        let p = |t: Technique| Play {
            technique: t,
            ..Play::plain(42.0, 0.5, 0.6)
        };
        assert_eq!(Cymbal::of_play(42, &p(Technique::Normal)), Some(Cymbal::HatClosed));
        assert_eq!(Cymbal::of_play(44, &p(Technique::Normal)), Some(Cymbal::HatFoot));
        assert_eq!(Cymbal::of_play(46, &p(Technique::Normal)), Some(Cymbal::HatOpen));
        assert_eq!(Cymbal::of_play(42, &p(Technique::HatHalf)), Some(Cymbal::HatHalf));
        assert_eq!(Cymbal::of_play(44, &p(Technique::FootSplash)), Some(Cymbal::HatSplash));
        assert_eq!(Cymbal::of_play(46, &p(Technique::HatClosed)), Some(Cymbal::HatClosed));
        assert_eq!(Cymbal::of_play(51, &p(Technique::Normal)), Some(Cymbal::RideBow));
        assert_eq!(Cymbal::of_play(59, &p(Technique::Bell)), Some(Cymbal::RideBell));
        assert_eq!(Cymbal::of_play(53, &p(Technique::Normal)), Some(Cymbal::RideBell));
        for gm in [49, 52, 55, 57] {
            assert_eq!(Cymbal::of_play(gm, &p(Technique::Normal)), Some(Cymbal::Crash));
        }
        assert_eq!(Cymbal::of_play(38, &p(Technique::Normal)), None);
        let acc = Play {
            accent: 1.0,
            ..Play::plain(42.0, 0.5, 0.9)
        };
        assert!((strength(&acc) - 1.0).abs() < 1e-12 && (strength(&p(Technique::Normal)) - 0.6).abs() < 1e-12);
        let choked = Play {
            mute: Mute::Choked,
            ..Play::plain(49.0, 0.4, 0.9)
        };
        assert_eq!(choke_of(Cymbal::Crash, &choked, Some(0.1)), Some(0.4));
        assert_eq!(choke_of(Cymbal::Crash, &p(Technique::Normal), Some(0.1)), None);
        assert_eq!(choke_of(Cymbal::HatOpen, &p(Technique::Normal), Some(0.25)), Some(0.25));
        assert_eq!(choke_of(Cymbal::HatClosed, &p(Technique::Normal), Some(0.25)), None);
        // a bark: the open hat closed by the foot at its length, or at the next hi-hat note if sooner; the ride grabbed
        let bark = Play {
            mute: Mute::Choked,
            ..Play::plain(46.0, 0.2, 0.8)
        };
        assert_eq!(choke_of(Cymbal::HatOpen, &bark, None), Some(0.2));
        assert_eq!(choke_of(Cymbal::HatOpen, &bark, Some(0.1)), Some(0.1));
        assert_eq!(choke_of(Cymbal::RideBow, &bark, Some(0.1)), Some(0.2));
    }
}
