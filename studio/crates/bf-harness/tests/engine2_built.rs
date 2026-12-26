//! Voice Engine 2's built voices (`docs/studio/2026-11-26-voice-engine-2-design.md`, "Revision: built engines"):
//! PIANO on the struck-string engine and ORGAN on the pipe engine, as the Composed arrangement plays them, held to
//! what Aedan picked by ear (P16 and O8, 2026-11-26) and to the real instruments' range.
//!
//! - The piano's riff (the listening rounds' own) has its octave bands inside the range of four real pianos (VCSL
//!   Steinway B, Splendid Grand, Salamander, Headroom), each measured the same way, give or take 1.5 dB.
//! - The riff's tune an octave up keeps its energy over 4 kHz low: the high notes Aedan heard as "very
//!   synthesized" (P12) had 9.5 dB under the whole there, the real Steinway 32.6, P16 27.2.
//! - The organ's riff keeps O8's balance as built (within 2 dB of each band).
//! - ACOUSTIC, ELECTRIC, BASS GUITAR, UKULELE and HARP on the plucked-string engine (A6, E2, B3, U6, H3,
//!   2026-11-27): each one's riff of the listening rounds (`tests/reference/plucked_riffs.txt`, written from the
//!   sketch's own) keeps the sketch's octave bands within 2 dB, through its amp where it has one.
//! - VIOLIN, VIOLA, CELLO, CONTRABASS and OCTOBASS on the bowed-string engine (Vn3, Va3, Vc1, Cb1, Oc2,
//!   2026-11-27): each one's riff of the bowed rounds (`tests/reference/bowed_riffs.txt`, the sketch's own) keeps
//!   the sketch's octave bands within 2 dB.
//! - SOPRANO SAX, ALTO SAX, TENOR SAX, BARI SAX, CLARINET, BASS CLARINET, CONTRABASS CLARINET, OBOE, BASSOON,
//!   CONTRABASSOON, BAGPIPES and ACCORDION on the reed engine (Ss2, As2, Ts2, Bs2, Cl1, Bc1, Cc1, Ob1, Bn1, Cf2, Bp1,
//!   Ac1, 2026-11-27): each one's riff of the reed rounds (`tests/reference/reed_riffs.txt`, the sketch's own) keeps
//!   the sketch's octave bands within 2 dB, but where the sketch's whole lines carry the bore from note to note
//!   ([`REED_HISTORY`]).
//! - TRUMPET, CORNET, FLUGELHORN, HORN, MELLOPHONE, TROMBONE, EUPHONIUM, TUBA and SOUSAPHONE on the brass engine,
//!   FLUTE and PICCOLO on the flute engine (Tp1, Co1, Fh1, Hn1, Me1, Tb1, Eu1, Tu1, Su1, Fl1, Pc1, 2026-11-27): each
//!   one's riff of the brass and flutes round (`tests/reference/wind_riffs.txt`, the sketch's own) keeps the sketch's
//!   octave bands as heard (after its limiter, mutes and hand, dry) within 2 dB.
//! - MARIMBA on the struck-body engine (Mc, the marimba round 2, 2026-12-02): the riff of the bars and drums round
//!   (`tests/reference/struck_riffs.txt`, the sketch's own, code Ma1: the riff Aedan picked Ma1 on) keeps the octave
//!   bands the round's Mc build gave it within 2 dB.
//! - OPHICLEIDE, BARITONE HORN, BASS TRUMPET, CIMBASSO and BASS TROMBONE on the brass engine, BASS SAX, ENGLISH HORN,
//!   SUB-CONTRABASS SAX, SOPRILLO SAX and CONTRA-ALTO CLARINET on the reed engine, BASS FLUTE on the flute engine (Op1,
//!   Bh1, Bx1, stage 6f, and Eh1, Sx1, So1, Bt1, Ci1, Ca1, Bf1 and Bn1, built without a listening round, for Aedan to
//!   pick by ear): each plays its pick, in tune across its fighter's
//!   register, and every technique its instrument has sounds and changes the note.
//! - SARRUSOPHONE on the reed engine (Sr1, built without a listening round, for Aedan to judge by ear): the same.
//! - BASS OBOE on the reed engine (Hb1, built without a listening round, for Aedan to judge by ear): the same.
//! - VOICE on the sung engine (Vo1, the Voice's build of 2026-12-18, built without a listening round, for Aedan to
//!   judge by ear): it sings its plain note in tune across its fighter's register (within its own wander), every
//!   technique a singer has sounds and changes the note, and the vowels sit where the chart puts them.
//! - VIBRAPHONE on the struck-body engine (Vb1, December 22, 2026, built without a listening round): it plays its three
//!   octaves in tune, rings far longer than the marimba, its motor waves the note (and stands still when it is
//!   asked to), its pedal lets the bar ring, and every technique a vibraphonist has sounds and changes the note.
//! - BASS RECORDER on the flute engine (Rc1, the Bass Recorder's build of 2026-12-22, built without a listening round,
//!   for Aedan to judge by ear): in tune across its fighter's register, every technique a recorder player has sounds
//!   and changes the note, its low notes speak in time, and it is rounder than the flute (a recorder's breath cannot
//!   push the edge as hard as a flute player's lips).
//! - GLOCKENSPIEL on the struck engine (Gk1, the Glockenspiel's build of 2026-12-22, built without a listening round,
//!   for Aedan to judge by ear): its riff keeps the balance it was built with, it rings in tune across its fighter's
//!   register, every technique a glockenspiel player has sounds and changes the note, and it stays out of the band
//!   where a phone's speaker makes steel sharp.
//! - Every voice's repeats differ, as a player's do.

use bf_sound::SRF;
use bf_sound::dsp::fft::Fft;
use bf_sound::voice::engine2::play::Vibrato;
use bf_sound::voice::engine2::play::{Bend, Mallet, Mute, Pedals, Play, Register, Swell, Technique};
use bf_sound::voice::engine2::{self, Instrument, Parts, amp};

fn instrument(name: &str) -> &'static Instrument {
    bf_content::fighters::voice(name)
        .and_then(|v| v.engine2())
        .unwrap_or_else(|| panic!("{name} has no engine 2 instrument"))
}

/// An eighth at 132 beats a minute, and a quarter at 100: the riffs' units.
const E: f64 = 60.0 / 132.0 / 2.0;
const O: f64 = 60.0 / 100.0 / 2.0;

/// A note of a riff: start, MIDI, held, velocity, how many start with it.
type Note = (f64, f64, f64, f64, u8);

/// The piano riff of the listening rounds: a bass line under a tune, a held chord at the end.
fn piano_riff() -> Vec<Note> {
    let mut n = Vec::new();
    let mut t = 0.25;
    let mel: [(f64, f64, f64); 17] = [
        (67.0, 1.0, 0.8),
        (75.0, 1.0, 0.65),
        (74.0, 1.0, 0.6),
        (72.0, 1.0, 0.62),
        (67.0, 2.0, 0.75),
        (70.0, 1.0, 0.6),
        (72.0, 1.0, 0.62),
        (74.0, 1.0, 0.66),
        (75.0, 1.0, 0.7),
        (77.0, 1.0, 0.72),
        (74.0, 1.0, 0.62),
        (79.0, 4.0, 0.85),
        (72.0, 1.0, 0.7),
        (72.0, 1.0, 0.55),
        (72.0, 1.0, 0.62),
        (70.0, 1.0, 0.58),
        (67.0, 2.0, 0.7),
    ];
    n.push((t, 48.0, 8.0 * E * 0.95, 0.7, 2));
    n.push((t + 8.0 * E, 55.0, 8.0 * E * 0.95, 0.62, 1));
    n.push((t + 16.0 * E, 51.0, 8.0 * E * 0.95, 0.66, 1));
    for (m, l, v) in mel {
        n.push((t, m, l * E * 0.9, v, 1));
        t += l * E;
    }
    t += E;
    for (m, v) in [(48.0, 0.75), (55.0, 0.62), (63.0, 0.66), (67.0, 0.7), (72.0, 0.74)] {
        n.push((t, m, 2.2, v, 5));
    }
    n
}

/// The riff's tune an octave up, ending on a high held chord: where the high notes are heard on their own.
fn high_tune() -> Vec<Note> {
    let mut n: Vec<Note> = piano_riff()
        .into_iter()
        .filter(|&(_, m, d, _, _)| d < 4.0 * E && m >= 60.0)
        .map(|(t, m, d, v, _)| (t, m + 12.0, d, v, 1))
        .collect();
    let t = n.iter().map(|x| x.0).fold(0.0, f64::max) + 2.0 * E;
    for (m, v) in [(72.0, 0.66), (79.0, 0.66), (84.0, 0.7), (87.0, 0.7), (91.0, 0.74)] {
        n.push((t, m, 2.2, v, 5));
    }
    n
}

/// The organ riff of the listening rounds: a run, a falling line, a big chord with the pedal.
fn organ_riff() -> Vec<Note> {
    let mut n = Vec::new();
    let mut t = 0.25;
    for m in [60.0, 63.0, 67.0, 72.0, 75.0, 72.0, 67.0, 63.0] {
        n.push((t, m, O / 2.0 * 0.92, 0.8, 1));
        t += O / 2.0;
    }
    for (m, l) in [
        (70.0, 1.0),
        (68.0, 1.0),
        (67.0, 1.0),
        (65.0, 1.0),
        (63.0, 1.0),
        (62.0, 1.0),
        (60.0, 2.0),
    ] {
        n.push((t, m, l * O * 0.95, 0.8, 1));
        t += l * O;
    }
    t += O * 0.5;
    for m in [36.0, 48.0, 51.0, 55.0, 60.0] {
        n.push((t, m, 2.6, 0.8, 5));
    }
    n
}

/// The riff on `inst`, mono and dry, each note as long as it rings, a key's repeats taking turns.
fn play(inst: &Instrument, notes: &[Note]) -> Vec<f64> {
    let mut out = vec![0.0; (20.0 * SRF) as usize];
    let mut seen = std::collections::BTreeMap::new();
    for &(t, m, d, v, together) in notes {
        let turn = seen.entry(m as i64).or_insert(0u64);
        let x = engine2::play(
            inst,
            &Play {
                together,
                ..Play::plain(m, d, v)
            },
            0.0,
            *turn % 3,
        );
        *turn += 1;
        let s = (t * SRF) as usize;
        for (o, y) in out.iter_mut().skip(s).zip(&x) {
            *o += y;
        }
    }
    let end = out.iter().rposition(|v| v.abs() > 1e-9).map_or(0, |i| i + 1);
    out.truncate(end);
    out
}

/// The share of `x`'s power in each of `edges`' bands, dB against the power from the first edge to the last
/// (Welch's average of 8192-sample periodic Hann windows, half overlapping, each less its mean: `scipy.signal.welch`
/// as the listening rounds measured).
fn bands(x: &[f64], edges: &[f64]) -> Vec<f64> {
    const N: usize = 8192;
    let fft = Fft::new(N);
    let mut p = vec![0.0; N / 2 + 1];
    let mut start = 0;
    while start + N <= x.len() {
        let seg = &x[start..start + N];
        let mean = seg.iter().sum::<f64>() / N as f64;
        let mut re: Vec<f64> = seg
            .iter()
            .enumerate()
            .map(|(i, v)| (v - mean) * (0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / N as f64).cos()))
            .collect();
        let mut im = vec![0.0; N];
        fft.forward(&mut re, &mut im);
        for (k, q) in p.iter_mut().enumerate() {
            *q += re[k] * re[k] + im[k] * im[k];
        }
        start += N / 2;
    }
    let hz = |k: usize| k as f64 * SRF / N as f64;
    let sum = |lo: f64, hi: f64| {
        p.iter()
            .enumerate()
            .filter(|(k, _)| (lo..hi).contains(&hz(*k)))
            .map(|(_, q)| q)
            .sum::<f64>()
    };
    let total = sum(edges[0], edges[edges.len() - 1]).max(1e-300);
    edges
        .windows(2)
        .map(|w| 10.0 * (sum(w[0], w[1]) / total).log10())
        .collect()
}

/// The piano bands' edges, and the four real pianos' range in each (their riffs, the listening rounds' measure).
const PIANO_EDGES: [f64; 9] = [60.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16_000.0];
const REAL_LOW: [f64; 8] = [-23.95, -11.21, -7.78, -3.71, -15.77, -23.52, -35.75, -58.09];
const REAL_HIGH: [f64; 8] = [-18.62, -8.73, -3.76, -1.90, -10.46, -15.22, -24.01, -43.10];
/// How far outside the real range a band may lie, dB.
const PIANO_MARGIN: f64 = 1.5;

#[test]
fn the_fighters_play_their_built_engines() {
    assert!(matches!(instrument("PIANO").parts, Parts::Strings(_)));
    assert!(matches!(instrument("ORGAN").parts, Parts::Pipes(_)));
    for (_, name, _) in PLUCKED {
        assert!(matches!(instrument(name).parts, Parts::Plucked(_)), "{name}");
    }
    for (_, name, _) in BOWED {
        assert!(matches!(instrument(name).parts, Parts::Bowed(_)), "{name}");
        assert_eq!(instrument(name).space.amp, None, "{name}");
    }
    for (_, name, _) in REEDS {
        assert!(matches!(instrument(name).parts, Parts::Reed(_)), "{name}");
        assert_eq!(instrument(name).space.amp, None, "{name}");
    }
    for (code, name, _) in WINDS {
        match &instrument(name).parts {
            Parts::Brass(b) => assert_eq!(b.name, code, "{name}"),
            Parts::Flute(f) => assert_eq!(f.name, code, "{name}"),
            _ => panic!("{name} plays neither wind engine"),
        }
        assert_eq!(instrument(name).space.amp, None, "{name}");
    }
    for (_, name, _) in STRUCK {
        assert!(matches!(instrument(name).parts, Parts::Struck(_)), "{name}");
        assert_eq!(instrument(name).space.amp, None, "{name}");
    }
    for name in ["PIANO", "ORGAN"]
        .into_iter()
        .chain(PLUCKED.map(|p| p.1))
        .chain(BOWED.map(|p| p.1))
        .chain(REEDS.map(|p| p.1))
        .chain(WINDS.map(|p| p.1))
        .chain(STRUCK.map(|p| p.1))
    {
        assert!(!instrument(name).parts.has_recipe(), "{name}");
    }
    // the electric and the bass play through their amps, the rest through none
    assert_eq!(instrument("ELECTRIC").space.amp, Some(amp::Amp::HIGH_GAIN));
    assert_eq!(instrument("BASS GUITAR").space.amp, Some(amp::Amp::BASS_GRIT));
    for name in ["ACOUSTIC", "UKULELE", "HARP", "PIANO", "ORGAN"] {
        assert_eq!(instrument(name).space.amp, None, "{name}");
    }
}

#[test]
fn the_piano_riff_sits_inside_the_real_pianos() {
    let b = bands(&play(instrument("PIANO"), &piano_riff()), &PIANO_EDGES);
    for (i, v) in b.iter().enumerate() {
        assert!(
            *v > REAL_LOW[i] - PIANO_MARGIN && *v < REAL_HIGH[i] + PIANO_MARGIN,
            "band {} to {} Hz: {v:.2} dB, the real pianos {} to {}",
            PIANO_EDGES[i],
            PIANO_EDGES[i + 1],
            REAL_LOW[i],
            REAL_HIGH[i]
        );
    }
}

#[test]
fn the_high_notes_are_not_too_bright() {
    let b = bands(&play(instrument("PIANO"), &high_tune()), &[60.0, 4000.0, 16_000.0]);
    assert!(b[1] < -20.0 && b[1] > -38.0, "over 4 kHz: {:.2} dB", b[1]);
}

/// The organ's bands' edges, and O8 as built (2026-11-26), each band within [`ORGAN_MARGIN`].
const ORGAN_EDGES: [f64; 10] = [
    31.25, 62.5, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16_000.0,
];
const O8_BUILT: [f64; 9] = [-14.22, -8.48, -7.40, -6.31, -7.96, -8.15, -11.42, -17.28, -35.90];
const ORGAN_MARGIN: f64 = 2.0;

#[test]
fn the_organ_riff_keeps_o8s_balance() {
    let b = bands(&play(instrument("ORGAN"), &organ_riff()), &ORGAN_EDGES);
    for (i, v) in b.iter().enumerate() {
        assert!(
            (v - O8_BUILT[i]).abs() < ORGAN_MARGIN,
            "band {} to {} Hz: {v:.2} dB, O8 {}",
            ORGAN_EDGES[i],
            ORGAN_EDGES[i + 1],
            O8_BUILT[i]
        );
    }
}

/// The plucked riffs: the sketch's code, the fighter, and the sketch's own bands (its riff dry, mono; the acoustic's
/// and the ukulele's two microphones' powers averaged) over [`ORGAN_EDGES`].
const PLUCKED: [(&str, &str, [f64; 9]); 5] = [
    ("A6", "ACOUSTIC", SKETCH[0]),
    ("E2", "ELECTRIC", SKETCH[1]),
    ("B3", "BASS GUITAR", SKETCH[2]),
    ("U6", "UKULELE", SKETCH[3]),
    ("H3", "HARP", SKETCH[4]),
];
#[rustfmt::skip]
const SKETCH: [[f64; 9]; 5] = [
    [-43.22, -8.63, -4.47, -6.99, -11.16, -9.00, -10.63, -17.91, -32.93],
    [-35.26, -17.24, -10.98, -6.49, -6.37, -5.70, -7.83, -19.27, -42.94],
    [-10.32, -3.50, -6.93, -9.85, -10.36, -12.96, -19.75, -33.13, -66.98],
    [-94.38, -59.20, -27.83, -2.85, -4.92, -10.35, -12.15, -23.07, -44.99],
    [-56.15, -26.02, -11.99, -5.47, -2.78, -9.47, -20.08, -48.81, -84.12],
];
/// A band this far under the whole is too quiet to hold to the sketch (a ukulele's lowest octaves).
const QUIET: f64 = -45.0;
const PLUCKED_MARGIN: f64 = 2.0;

/// The riff `code` of `tests/reference/plucked_riffs.txt` on `inst`, mono and dry, each note as long as it rings, a
/// pitch's repeats taking turns, through the instrument's amp if it has one. A line is the code, then the note's
/// start, MIDI, held length, velocity, `pick` or `fingers`, `open`, `palm` or `dead`, a bend's cents, start and
/// length, a vibrato's cents, rate and wait, and the pitch it slides from (`-` for none).
fn plucked_riff(inst: &Instrument, code: &str) -> Vec<f64> {
    let text = include_str!("reference/plucked_riffs.txt");
    let mut out = vec![0.0; (20.0 * SRF) as usize];
    let mut seen = std::collections::BTreeMap::new();
    for line in text.lines().filter(|l| l.split_whitespace().next() == Some(code)) {
        let w: Vec<&str> = line.split_whitespace().collect();
        let num = |i: usize| -> Option<f64> { (w[i] != "-").then(|| w[i].parse().expect("a number")) };
        let at = |i: usize| num(i).expect("a value");
        let play = Play {
            technique: if w[5] == "pick" {
                Technique::Picked
            } else {
                Technique::Fingers
            },
            mute: match w[6] {
                "palm" => Mute::Muted,
                "dead" => Mute::Choked,
                _ => Mute::Open,
            },
            bend: num(7).map(|cents| Bend {
                cents,
                at: at(8),
                over: at(9),
            }),
            vibrato: num(10).map(|cents| Vibrato {
                cents,
                hz: at(11),
                wait: at(12),
            }),
            slur_from: num(13),
            ..Play::plain(at(2), at(3), at(4))
        };
        let turn = seen.entry(play.midi as i64).or_insert(0u64);
        let x = engine2::play(inst, &play, 0.0, *turn % 3);
        *turn += 1;
        let s = (at(1) * SRF) as usize;
        for (o, y) in out.iter_mut().skip(s).zip(&x) {
            *o += y;
        }
    }
    let end = out.iter().rposition(|v| v.abs() > 1e-9).map_or(0, |i| i + 1);
    out.truncate(end);
    match &inst.space.amp {
        Some(a) => {
            let both: Vec<[f64; 2]> = out.iter().map(|&v| [v, v]).collect();
            amp::on_bus(&both, a, SRF).iter().map(|f| f[0]).collect()
        }
        None => out,
    }
}

#[test]
fn the_plucked_riffs_keep_the_sketches_balance() {
    for (code, name, sketch) in PLUCKED {
        let x = plucked_riff(instrument(name), code);
        assert!(x.len() > (5.0 * SRF) as usize, "{name}");
        let b = bands(&x, &ORGAN_EDGES);
        for (i, v) in b.iter().enumerate() {
            if sketch[i] < QUIET {
                continue;
            }
            assert!(
                (v - sketch[i]).abs() < PLUCKED_MARGIN,
                "{name} ({code}), band {} to {} Hz: {v:.2} dB, the sketch {}",
                ORGAN_EDGES[i],
                ORGAN_EDGES[i + 1],
                sketch[i]
            );
        }
    }
}

/// The bowed riffs: the sketch's code, the fighter, and the sketch's own bands (its riff through the sketch's body,
/// the two microphones' powers averaged) over [`ORGAN_EDGES`].
const BOWED: [(&str, &str, [f64; 9]); 5] = [
    ("Vn3", "VIOLIN", BOWED_SKETCH[0]),
    ("Va3", "VIOLA", BOWED_SKETCH[1]),
    ("Vc1", "CELLO", BOWED_SKETCH[2]),
    ("Cb1", "CONTRABASS", BOWED_SKETCH[3]),
    ("Oc2", "OCTOBASS", BOWED_SKETCH[4]),
];
#[rustfmt::skip]
const BOWED_SKETCH: [[f64; 9]; 5] = [
    [-83.09, -65.68, -42.68, -22.17, -4.08, -4.72, -6.64, -13.31, -28.46],
    [-67.73, -37.31, -11.89, -7.79, -3.50, -6.42, -10.57, -22.28, -38.82],
    [-40.30, -5.95, -2.51, -9.57, -14.67, -15.96, -18.79, -26.42, -41.43],
    [-6.76, -3.45, -6.69, -11.86, -14.41, -17.04, -27.80, -43.69, -56.30],
    [-1.50, -6.14, -15.67, -19.03, -21.40, -27.61, -40.15, -55.45, -67.37],
];

/// The riff `code` of `tests/reference/bowed_riffs.txt` on `inst`, mono and dry, each note as long as it rings, a
/// pitch's repeats taking turns. A line is the code, then the note's start, MIDI, held length and velocity, then the
/// sketch's asks: `tech=` (pizz, snap, lh, slap, spicc, legno, tratto, trem, harm, harm3, arco), `acc=` an accent,
/// `tie=1`, `slur=` the pitch it is slurred from, `str=` a string, `end=stop` a martele, `swell=` from,to,over.
fn bowed_riff(inst: &Instrument, code: &str) -> Vec<f64> {
    let text = include_str!("reference/bowed_riffs.txt");
    let mut out = vec![0.0; (20.0 * SRF) as usize];
    let mut seen = std::collections::BTreeMap::new();
    for line in text.lines().filter(|l| l.split_whitespace().next() == Some(code)) {
        let w: Vec<&str> = line.split_whitespace().collect();
        let at = |i: usize| -> f64 { w[i].parse().expect("a number") };
        let mut play = Play::plain(at(2), at(3), at(4));
        for kv in &w[5..] {
            let (k, v) = kv.split_once('=').expect("a key=value");
            let num = || -> f64 { v.parse().expect("a number") };
            match k {
                "tech" => {
                    play.technique = match v {
                        "pizz" => Technique::Pizzicato,
                        "snap" => Technique::SnapPizz,
                        "lh" => Technique::LeftHandPizz,
                        "slap" => Technique::Slap,
                        "spicc" => Technique::Spiccato,
                        "legno" => Technique::ColLegno,
                        "tratto" => Technique::ColLegnoTratto,
                        "trem" => Technique::Tremolo,
                        "harm" => Technique::Harmonic(2),
                        "harm3" => Technique::Harmonic(3),
                        "arco" => Technique::Arco,
                        other => panic!("a technique {other:?}"),
                    }
                }
                "acc" => play.accent = num(),
                "tie" => play.tie = v == "1",
                "slur" => play.slur_from = Some(num()),
                "str" => play.string = Some(num() as u8),
                "end" if v == "stop" => play.technique = Technique::Martele,
                "swell" => {
                    let q: Vec<f64> = v.split(',').map(|x| x.parse().expect("a number")).collect();
                    play.swell = Some(Swell {
                        from: q[0],
                        to: q[1],
                        over: q[2],
                    });
                }
                other => panic!("an ask {other:?}"),
            }
        }
        let turn = seen.entry(play.midi as i64).or_insert(0u64);
        let x = engine2::play(inst, &play, 0.0, *turn % 3);
        *turn += 1;
        let s = (at(1) * SRF) as usize;
        for (o, y) in out.iter_mut().skip(s).zip(&x) {
            *o += y;
        }
    }
    let end = out.iter().rposition(|v| v.abs() > 1e-9).map_or(0, |i| i + 1);
    out.truncate(end);
    out
}

#[test]
fn the_bowed_riffs_keep_the_sketches_balance() {
    for (code, name, sketch) in BOWED {
        let x = bowed_riff(instrument(name), code);
        assert!(x.len() > (5.0 * SRF) as usize, "{name}");
        let b = bands(&x, &ORGAN_EDGES);
        for (i, v) in b.iter().enumerate() {
            if sketch[i] < QUIET {
                continue;
            }
            assert!(
                (v - sketch[i]).abs() < PLUCKED_MARGIN,
                "{name} ({code}), band {} to {} Hz: {v:.2} dB, the sketch {}",
                ORGAN_EDGES[i],
                ORGAN_EDGES[i + 1],
                sketch[i]
            );
        }
    }
}

/// The reed riffs: the sketch's code, the fighter, and the sketch's own bands (its riff as the sketch played it, every
/// part of a line through one bore, dry) over [`ORGAN_EDGES`].
const REEDS: [(&str, &str, [f64; 9]); 12] = [
    ("Ss2", "SOPRANO SAX", REED_SKETCH[0]),
    ("As2", "ALTO SAX", REED_SKETCH[1]),
    ("Ts2", "TENOR SAX", REED_SKETCH[2]),
    ("Bs2", "BARI SAX", REED_SKETCH[3]),
    ("Cl1", "CLARINET", REED_SKETCH[4]),
    ("Bc1", "BASS CLARINET", REED_SKETCH[5]),
    ("Cc1", "CONTRABASS CLARINET", REED_SKETCH[6]),
    ("Ob1", "OBOE", REED_SKETCH[7]),
    ("Bn1", "BASSOON", REED_SKETCH[8]),
    ("Cf2", "CONTRABASSOON", REED_SKETCH[9]),
    ("Bp1", "BAGPIPES", REED_SKETCH[10]),
    ("Ac1", "ACCORDION", REED_SKETCH[11]),
];
#[rustfmt::skip]
const REED_SKETCH: [[f64; 9]; 12] = [
    [-67.59, -61.04, -51.40, -14.10, -4.16, -3.08, -10.94, -23.60, -34.30],
    [-63.51, -56.76, -21.96, -5.77, -2.57, -8.61, -14.46, -28.77, -32.85],
    [-62.70, -31.61, -16.12, -5.41, -2.35, -10.70, -17.40, -30.70, -32.15],
    [-35.69, -13.29, -5.27, -3.79, -7.19, -14.07, -21.98, -30.80, -30.01],
    [-63.25, -55.98, -14.38, -7.98, -2.91, -5.51, -19.68, -34.58, -35.64],
    [-40.16, -25.61, -10.36, -3.49, -4.18, -11.29, -29.64, -35.51, -31.69],
    [-27.43, -12.29, -8.54, -2.53, -6.36, -20.24, -38.01, -39.41, -35.70],
    [-64.50, -58.26, -33.01, -15.78, -3.03, -3.39, -17.95, -32.35, -39.27],
    [-42.56, -23.26, -12.10, -1.64, -6.65, -15.30, -28.67, -38.53, -40.46],
    [-20.86, -11.13, -5.14, -3.27, -9.30, -17.27, -33.03, -36.02, -33.78],
    [-80.49, -17.17, -9.96, -10.89, -3.36, -5.65, -12.11, -25.46, -38.55],
    [-43.40, -10.27, -9.45, -9.05, -5.98, -4.97, -10.99, -19.48, -21.85],
];

/// Where the reed riffs' bands lie further from the sketch's than [`PLUCKED_MARGIN`]: the code, the band (by its
/// place in [`ORGAN_EDGES`]) and how far, dB. The sketch plays a riff as whole lines, one bore through every note,
/// and the low bassoons' and the tenor's later notes take over the swing the bore had (a fuller fundamental, a
/// little louder); the app plays every note on its own, as the line's first note starts (the port's ruling: the
/// bassoon's bands under 250 Hz 7 to 9 dB under the sketch's, the contrabassoon's 7 to 14, and its top 6 to 7, the
/// tenor's 62 to 125 Hz 3.7). Each is the measured distance and a dB more.
const REED_HISTORY: [(&str, usize, f64); 12] = [
    ("Ts2", 1, 4.75),
    ("Bn1", 0, 9.7),
    ("Bn1", 1, 8.2),
    ("Bn1", 2, 8.7),
    ("Cf2", 0, 15.2),
    ("Cf2", 1, 12.8),
    ("Cf2", 2, 8.3),
    ("Cf2", 3, 3.6),
    ("Cf2", 4, 3.3),
    ("Cf2", 6, 4.0),
    ("Cf2", 7, 7.3),
    ("Cf2", 8, 8.4),
];

/// The riff `code` of `tests/reference/reed_riffs.txt` on `inst`, mono and dry, each note as long as it rings, a
/// pitch's repeats taking turns, each at its line's level. A line is the code, then the note's start, MIDI, held
/// length and velocity, then the sketch's asks: `tech=` (breath, click, growl, flutter, subtone, slap, air, trem, back,
/// soft, shake, sung<n>, harm<n>), `acc=` an accent, `tie=1`, `slur=` the pitch it is slurred from, `mute=choke` or
/// `mute=clip` a stop on the tongue, `swell=` from,to,over, `vib=` cents,hz,wait (0 for none), `bend=` and `scoop=`
/// cents,at,over, `glide=` a slur's glide over that long, `bank=` an accordion's register (one, two, musette, low,
/// oct, master, bass, chord; the bagpipe's drones are its bass), `gain=` the line's level.
fn reed_riff(inst: &Instrument, code: &str) -> Vec<f64> {
    let text = include_str!("reference/reed_riffs.txt");
    let mut out = vec![0.0; (20.0 * SRF) as usize];
    let mut seen = std::collections::BTreeMap::new();
    for line in text.lines().filter(|l| l.split_whitespace().next() == Some(code)) {
        let w: Vec<&str> = line.split_whitespace().collect();
        let at = |i: usize| -> f64 { w[i].parse().expect("a number") };
        let mut play = Play::plain(at(2), at(3), at(4));
        let mut gain = 1.0;
        for kv in &w[5..] {
            let (k, v) = kv.split_once('=').expect("a key=value");
            let num = || -> f64 { v.parse().expect("a number") };
            let list = || -> Vec<f64> { v.split(',').map(|x| x.parse().expect("a number")).collect() };
            match k {
                "tech" => {
                    play.technique = match v {
                        "breath" => Technique::Breath,
                        "click" => Technique::KeyClick,
                        "growl" => Technique::Growl,
                        "flutter" => Technique::Flutter,
                        "subtone" => Technique::Subtone,
                        "slap" => Technique::Slap,
                        "air" => Technique::AirTone,
                        "trem" => Technique::Tremolo,
                        "back" => Technique::BackTongue,
                        "soft" => Technique::SoftTongue,
                        "shake" => Technique::Shake,
                        t if t.starts_with("sung") => Technique::Sung(t[4..].parse().expect("a number")),
                        t if t.starts_with("harm") => Technique::Harmonic(t[4..].parse().expect("a number")),
                        other => panic!("a technique {other:?}"),
                    }
                }
                "acc" => play.accent = num(),
                "tie" => play.tie = v == "1",
                "slur" => play.slur_from = Some(num()),
                "mute" if v == "choke" => play.mute = Mute::Choked,
                "mute" if v == "clip" => play.mute = Mute::Clipped,
                "swell" => {
                    let q = list();
                    play.swell = Some(Swell {
                        from: q[0],
                        to: q[1],
                        over: q[2],
                    });
                }
                "vib" => {
                    let q = list();
                    play.vibrato = Some(Vibrato {
                        cents: q[0],
                        hz: *q.get(1).unwrap_or(&5.0),
                        wait: *q.get(2).unwrap_or(&0.3),
                    });
                }
                "bend" | "scoop" => {
                    let q = list();
                    let b = Some(Bend {
                        cents: q[0],
                        at: q[1],
                        over: q[2],
                    });
                    if k == "bend" {
                        play.bend = b;
                    } else {
                        play.scoop = b;
                    }
                }
                "glide" => {
                    play.bend = Some(Bend {
                        cents: 0.0,
                        at: 0.0,
                        over: num(),
                    })
                }
                "bank" => {
                    play.register = Some(match v {
                        "one" => Register::One,
                        "two" => Register::Two,
                        "musette" => Register::Musette,
                        "low" => Register::Low,
                        "oct" => Register::Octave,
                        "master" => Register::Master,
                        "bass" => Register::Bass,
                        "chord" => Register::Chord,
                        other => panic!("a bank {other:?}"),
                    })
                }
                "gain" => gain = num(),
                other => panic!("an ask {other:?}"),
            }
        }
        let turn = seen.entry(play.midi as i64).or_insert(0u64);
        let x = engine2::play(inst, &play, 0.0, *turn % 3);
        *turn += 1;
        let s = (at(1) * SRF) as usize;
        for (o, y) in out.iter_mut().skip(s).zip(&x) {
            *o += gain * y;
        }
    }
    let end = out.iter().rposition(|v| v.abs() > 1e-9).map_or(0, |i| i + 1);
    out.truncate(end);
    out
}

#[test]
fn the_reed_riffs_keep_the_sketches_balance() {
    for (code, name, sketch) in REEDS {
        let x = reed_riff(instrument(name), code);
        assert!(x.len() > (5.0 * SRF) as usize, "{name}");
        let b = bands(&x, &ORGAN_EDGES);
        for (i, v) in b.iter().enumerate() {
            if sketch[i] < QUIET {
                continue;
            }
            let margin = REED_HISTORY
                .iter()
                .find(|(c, band, _)| *c == code && *band == i)
                .map_or(PLUCKED_MARGIN, |h| h.2);
            assert!(
                (v - sketch[i]).abs() < margin,
                "{name} ({code}), band {} to {} Hz: {v:.2} dB, the sketch {}",
                ORGAN_EDGES[i],
                ORGAN_EDGES[i + 1],
                sketch[i]
            );
        }
    }
}

/// The brass and flutes' riffs: the sketch's code, the fighter, and the sketch's own bands (its riff as heard: through
/// its pulse limiter, mutes and hand, dry) over [`ORGAN_EDGES`].
const WINDS: [(&str, &str, [f64; 9]); 11] = [
    ("Tp1", "TRUMPET", WINDS_SKETCH[0]),
    ("Co1", "CORNET", WINDS_SKETCH[1]),
    ("Fh1", "FLUGELHORN", WINDS_SKETCH[2]),
    ("Hn1", "HORN", WINDS_SKETCH[3]),
    ("Me1", "MELLOPHONE", WINDS_SKETCH[4]),
    ("Tb1", "TROMBONE", WINDS_SKETCH[5]),
    ("Eu1", "EUPHONIUM", WINDS_SKETCH[6]),
    ("Tu1", "TUBA", WINDS_SKETCH[7]),
    ("Su1", "SOUSAPHONE", WINDS_SKETCH[8]),
    ("Fl1", "FLUTE", WINDS_SKETCH[9]),
    ("Pc1", "PICCOLO", WINDS_SKETCH[10]),
];
#[rustfmt::skip]
const WINDS_SKETCH: [[f64; 9]; 11] = [
    [-90.43, -80.41, -67.65, -19.57, -2.12, -6.77, -9.21, -14.26, -21.65],
    [-66.96, -62.48, -47.00, -7.93, -2.01, -7.60, -15.42, -22.07, -32.21],
    [-83.71, -72.64, -39.71, -4.41, -2.49, -11.48, -25.76, -37.77, -51.86],
    [-53.79, -48.50, -14.23, -2.22, -5.77, -10.84, -18.36, -32.18, -51.73],
    [-78.45, -66.68, -55.07, -11.85, -2.60, -6.21, -9.58, -15.01, -23.60],
    [-42.03, -24.57, -8.20, -3.44, -5.17, -11.55, -18.12, -25.98, -34.84],
    [-58.14, -22.26, -7.71, -3.24, -5.17, -13.57, -25.57, -39.14, -54.68],
    [-20.02, -8.77, -4.65, -3.30, -13.75, -24.40, -32.69, -41.19, -48.76],
    [-19.16, -8.34, -4.89, -3.27, -13.94, -23.41, -30.77, -38.28, -45.33],
    [-72.78, -64.52, -54.41, -26.15, -5.45, -1.82, -13.59, -20.02, -28.42],
    [-86.01, -76.74, -67.61, -58.75, -12.99, -3.79, -2.97, -16.02, -25.88],
];

/// The riff `code` of `tests/reference/wind_riffs.txt` on `inst`, mono and dry, each note as long as it rings, a
/// pitch's repeats taking turns. A line is the code, then the note's start, MIDI, held length and velocity, then the
/// sketch's asks: `tech=` (back, soft, breath, shake, flutter, growl, half, whistle, jet, click, air, harm<n>,
/// sung<n>), `str=` the fingering, `acc=` an accent, `tie=1`, `slur=` the pitch it is slurred from, `bend=`,
/// `scoop=` cents,at,over, `swell=`, `expr=` from,to,over, `vib=` cents,hz,wait, `mute=` (straight, cup, harmon,
/// stem, plunger, practice, stopped, stopmute, muted, choked, clipped).
fn wind_riff(inst: &Instrument, code: &str) -> Vec<f64> {
    let text = include_str!("reference/wind_riffs.txt");
    let mut out = vec![0.0; (20.0 * SRF) as usize];
    let mut seen = std::collections::BTreeMap::new();
    for line in text.lines().filter(|l| l.split_whitespace().next() == Some(code)) {
        let w: Vec<&str> = line.split_whitespace().collect();
        let at = |i: usize| -> f64 { w[i].parse().expect("a number") };
        let mut play = Play::plain(at(2), at(3), at(4));
        for kv in &w[5..] {
            let (k, v) = kv.split_once('=').expect("a key=value");
            let num = || -> f64 { v.parse().expect("a number") };
            let three = || -> Vec<f64> { v.split(',').map(|x| x.parse().expect("a number")).collect() };
            match k {
                "tech" => {
                    play.technique = match v {
                        "back" => Technique::BackTongue,
                        "soft" => Technique::SoftTongue,
                        "breath" => Technique::Breath,
                        "shake" => Technique::Shake,
                        "flutter" => Technique::Flutter,
                        "growl" => Technique::Growl,
                        "half" => Technique::HalfValve,
                        "whistle" => Technique::WhistleTone,
                        "jet" => Technique::JetWhistle,
                        "click" => Technique::KeyClick,
                        "air" => Technique::AirTone,
                        t if t.starts_with("harm") => Technique::Harmonic(t[4..].parse().expect("a harmonic")),
                        t if t.starts_with("sung") => Technique::Sung(t[4..].parse().expect("an interval")),
                        other => panic!("a technique {other:?}"),
                    }
                }
                "str" => play.string = Some(num() as u8),
                "acc" => play.accent = num(),
                "tie" => play.tie = v == "1",
                "slur" => play.slur_from = Some(num()),
                "bend" | "scoop" => {
                    let q = three();
                    let b = Some(Bend {
                        cents: q[0],
                        at: q[1],
                        over: q[2],
                    });
                    if k == "bend" {
                        play.bend = b;
                    } else {
                        play.scoop = b;
                    }
                }
                "swell" | "expr" => {
                    let q = three();
                    let s = Some(Swell {
                        from: q[0],
                        to: q[1],
                        over: q[2],
                    });
                    if k == "swell" {
                        play.swell = s;
                    } else {
                        play.expression = s;
                    }
                }
                "vib" => {
                    let q = three();
                    play.vibrato = Some(Vibrato {
                        cents: q[0],
                        hz: q[1],
                        wait: q[2],
                    });
                }
                "mute" => {
                    play.mute = match v {
                        "straight" => Mute::Straight,
                        "muted" => Mute::Muted,
                        "cup" => Mute::Cup,
                        "harmon" => Mute::Harmon,
                        "stem" => Mute::HarmonStem,
                        "plunger" => Mute::Plunger,
                        "practice" => Mute::Practice,
                        "stopped" => Mute::Stopped,
                        "stopmute" => Mute::StopMute,
                        "choked" => Mute::Choked,
                        "clipped" => Mute::Clipped,
                        other => panic!("a mute {other:?}"),
                    }
                }
                other => panic!("an ask {other:?}"),
            }
        }
        let turn = seen.entry(play.midi as i64).or_insert(0u64);
        let x = engine2::play(inst, &play, 0.0, *turn % 3);
        *turn += 1;
        let s = (at(1) * SRF) as usize;
        for (o, y) in out.iter_mut().skip(s).zip(&x) {
            *o += y;
        }
    }
    let end = out.iter().rposition(|v| v.abs() > 1e-9).map_or(0, |i| i + 1);
    out.truncate(end);
    out
}

#[test]
fn the_wind_riffs_keep_the_sketches_balance() {
    for (code, name, sketch) in WINDS {
        let x = wind_riff(instrument(name), code);
        assert!(x.len() > (5.0 * SRF) as usize, "{name}");
        let b = bands(&x, &ORGAN_EDGES);
        for (i, v) in b.iter().enumerate() {
            if sketch[i] < QUIET {
                continue;
            }
            assert!(
                (v - sketch[i]).abs() < PLUCKED_MARGIN,
                "{name} ({code}), band {} to {} Hz: {v:.2} dB, the sketch {}",
                ORGAN_EDGES[i],
                ORGAN_EDGES[i + 1],
                sketch[i]
            );
        }
    }
}

/// The struck riffs: the riff's code in the file, the fighter, and the bands it is held to over [`ORGAN_EDGES`]: the
/// marimba round 2's build of Mc (its scratch build with Mc's switches, `ve2_riff STRUCK` on the riff, each note as
/// repeat = its line number, dry). The sketch's own Ma1 gave -44.08, -9.39, -5.83, -4.89, -5.93, -14.03, -23.16,
/// -57.80, -88.47: Mc has more of its low bars' third and less of the high bars' overtones. The glockenspiel had no
/// round: its riff is its fighter's own playing, held to the balance it was built with.
const STRUCK: [(&str, &str, [f64; 9]); 2] = [
    ("Ma1", "MARIMBA", STRUCK_ROUND[0]),
    ("Gk1", "GLOCKENSPIEL", STRUCK_ROUND[1]),
];
#[rustfmt::skip]
const STRUCK_ROUND: [[f64; 9]; 2] = [
    [-48.77, -10.71, -5.29, -4.56, -5.98, -17.95, -30.09, -47.71, -59.21],
    [-64.48, -55.99, -45.85, -19.87, -4.84, -1.85, -22.87, -26.37, -45.95],
];

/// The riff `code` of `tests/reference/struck_riffs.txt` on `inst`, mono and dry, each note as long as it rings and
/// as the sketch's note of its number in the riff (its repeat). A line is the code, then the note's start, MIDI, held
/// length and velocity, then the sketch's asks: `tech=` (centre, edge, roll, dead), `mute=` (muted, choked),
/// `mallet=` (rubber, brass), `acc=` an accent, `swell=` from,to,over.
fn struck_riff(inst: &Instrument, code: &str) -> Vec<f64> {
    let text = include_str!("reference/struck_riffs.txt");
    let mut out = vec![0.0; (20.0 * SRF) as usize];
    for (idx, line) in text
        .lines()
        .filter(|l| l.split_whitespace().next() == Some(code))
        .enumerate()
    {
        let w: Vec<&str> = line.split_whitespace().collect();
        let at = |i: usize| -> f64 { w[i].parse().expect("a number") };
        let mut play = Play::plain(at(2), at(3), at(4));
        for kv in &w[5..] {
            let (k, v) = kv.split_once('=').expect("a key=value");
            match (k, v) {
                ("tech", "centre") => play.position = Some(0.0),
                ("tech", "edge") => play.position = Some(1.0),
                ("tech", "roll") => play.technique = Technique::Roll,
                ("tech", "dead") => play.technique = Technique::DeadStroke,
                ("mute", "muted") => play.mute = Mute::Muted,
                ("mute", "choked") => play.mute = Mute::Choked,
                ("mallet", "rubber") => play.mallet = Some(Mallet::Rubber),
                ("mallet", "brass") => play.mallet = Some(Mallet::Brass),
                ("acc", _) => play.accent = v.parse().expect("a number"),
                ("swell", _) => {
                    let q: Vec<f64> = v.split(',').map(|x| x.parse().expect("a number")).collect();
                    play.swell = Some(Swell {
                        from: q[0],
                        to: q[1],
                        over: q[2],
                    });
                }
                other => panic!("an ask {other:?}"),
            }
        }
        let x = engine2::play(inst, &play, 0.0, idx as u64);
        let s = (at(1) * SRF) as usize;
        for (o, y) in out.iter_mut().skip(s).zip(&x) {
            *o += y;
        }
    }
    let end = out.iter().rposition(|v| v.abs() > 1e-9).map_or(0, |i| i + 1);
    out.truncate(end);
    out
}

#[test]
fn the_struck_riffs_keep_the_rounds_balance() {
    for (code, name, round) in STRUCK {
        let x = struck_riff(instrument(name), code);
        assert!(x.len() > (5.0 * SRF) as usize, "{name}");
        let b = bands(&x, &ORGAN_EDGES);
        for (i, v) in b.iter().enumerate() {
            if round[i] < QUIET {
                continue;
            }
            assert!(
                (v - round[i]).abs() < PLUCKED_MARGIN,
                "{name} (riff {code}), band {} to {} Hz: {v:.2} dB, the round {}",
                ORGAN_EDGES[i],
                ORGAN_EDGES[i + 1],
                round[i]
            );
        }
    }
}

#[test]
fn repeats_differ_and_the_same_note_is_the_same() {
    for name in ["PIANO", "ORGAN"]
        .into_iter()
        .chain(PLUCKED.map(|p| p.1))
        .chain(BOWED.map(|p| p.1))
        .chain(REEDS.map(|p| p.1))
        .chain(WINDS.map(|p| p.1))
        .chain(STRUCK.map(|p| p.1))
        .chain(["VIBRAPHONE"])
    {
        let inst = instrument(name);
        let note = |variant| engine2::play(inst, &Play::plain(62.0, 0.4, 0.7), 0.8, variant);
        assert_eq!(note(0), note(0), "{name}");
        assert_ne!(note(0), note(1), "{name}");
        assert!(note(0).iter().all(|v| v.is_finite()), "{name}");
    }
}

/// The stage 6f fighters and the ones since: the pick's code, the fighter, its register (the roster's).
const NEW: [(&str, &str, (i32, i32)); 14] = [
    ("Op1", "OPHICLEIDE", (36, 67)),
    ("Bh1", "BARITONE HORN", (43, 70)),
    ("Bx1", "BASS SAX", (32, 58)),
    ("Eh1", "ENGLISH HORN", (52, 77)),
    ("Sx1", "SUB-CONTRABASS SAX", (20, 46)),
    ("So1", "SOPRILLO SAX", (68, 94)),
    ("Bt1", "BASS TRUMPET", (40, 70)),
    ("Ca1", "CONTRA-ALTO CLARINET", (30, 64)),
    ("Ci1", "CIMBASSO", (29, 65)),
    ("Bf1", "BASS FLUTE", (48, 79)),
    ("Bn1", "BASS TROMBONE", (34, 65)),
    ("Acl1", "ALTO CLARINET", (43, 72)),
    ("Sr1", "SARRUSOPHONE", (25, 58)),
    ("Hb1", "BASS OBOE", (47, 77)),
];

#[test]
fn the_new_fighters_play_their_built_engines() {
    for (code, name, _) in NEW {
        let inst = instrument(name);
        match &inst.parts {
            Parts::Brass(b) => assert_eq!(b.name, code, "{name}"),
            Parts::Flute(f) => assert_eq!(f.name, code, "{name}"),
            Parts::Reed(r) => {
                let want = match code {
                    "Eh1" => engine2::reed::ReedParts::EH1,
                    "Sx1" => engine2::reed::ReedParts::SX1,
                    "So1" => engine2::reed::ReedParts::SO1,
                    "Ca1" => engine2::reed::ReedParts::CA1,
                    "Acl1" => engine2::reed::ReedParts::ACL1,
                    "Sr1" => engine2::reed::ReedParts::SR1,
                    "Hb1" => engine2::reed::ReedParts::HB1,
                    _ => engine2::reed::ReedParts::BX1,
                };
                assert_eq!(*r, want, "{name}");
            }
            _ => panic!("{name} plays neither the brass, the reed nor the flute engine"),
        }
        assert_eq!(inst.space.amp, None, "{name}");
        assert!(!inst.parts.has_recipe(), "{name}");
        let n = engine2::play(inst, &Play::plain(62.0, 0.4, 0.7), 0.8, 0);
        assert_eq!(n, engine2::play(inst, &Play::plain(62.0, 0.4, 0.7), 0.8, 0), "{name}");
        assert_ne!(n, engine2::play(inst, &Play::plain(62.0, 0.4, 0.7), 0.8, 1), "{name}");
    }
}

/// The Hann-windowed power of the component at `f` over `a..b` seconds of `x`, dB.
fn power_at(x: &[f64], f: f64, a: f64, b: f64) -> f64 {
    let s = &x[(a * SRF) as usize..((b * SRF) as usize).min(x.len())];
    let w = std::f64::consts::TAU * f / SRF;
    let n = s.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, v) in s.iter().enumerate() {
        let i = i as f64;
        let hann = 0.5 - 0.5 * bf_core::dmath::cos(std::f64::consts::TAU * i / n);
        re += v * hann * bf_core::dmath::cos(w * i);
        im += v * hann * bf_core::dmath::sin(w * i);
    }
    10.0 * bf_core::dmath::log10((re * re + im * im).max(1e-30))
}

/// How far a note near MIDI `m` sounds from it over `a..b` seconds, cents: the strongest frequency within 4% of the
/// harmonic nearest 400 Hz, in half-cent steps.
fn cents_off(x: &[f64], m: f64, a: f64, b: f64) -> f64 {
    let f0 = 440.0 * bf_core::dmath::pow(2.0, (m - 69.0) / 12.0);
    let h = (400.0 / f0).round().max(1.0);
    let (mut best, mut at, mut g) = (f64::MIN, 0.0, h * f0 * 0.96);
    while g <= h * f0 * 1.04 {
        let p = power_at(x, g, a, b);
        if p > best {
            best = p;
            at = g;
        }
        g *= 1.0 + 0.5 / 1731.0;
    }
    1200.0 * bf_core::dmath::log2(at / (h * f0))
}

/// A held note with no vibrato.
fn still(m: f64, d: f64, v: f64) -> Play {
    Play {
        vibrato: Some(Vibrato {
            cents: 0.0,
            hz: 5.0,
            wait: 0.0,
        }),
        ..Play::plain(m, d, v)
    }
}

#[test]
fn the_new_fighters_are_in_tune_across_their_registers() {
    for (code, name, (lo, hi)) in NEW {
        let inst = instrument(name);
        // the reed's ear holds a note within a few cents as it wanders (the reeds' own test allows 12)
        let allowed = if matches!(code, "Bx1" | "Eh1" | "Sx1" | "So1" | "Ca1" | "Sr1" | "Hb1") {
            12.0
        } else {
            3.0
        };
        let mut ms: Vec<i32> = (lo..=hi).step_by(3).collect();
        ms.push(hi);
        for m in ms {
            let x = engine2::play(inst, &still(f64::from(m), 1.0, 0.7), 1.2, 0);
            let c = cents_off(&x, f64::from(m), 0.4, 0.9);
            assert!(c.abs() < allowed, "{name} {m}: {c:.2} cents");
        }
    }
}

/// Every way of playing a note that the stage 6f instruments have, beside the plain note `base`.
fn asks(code: &str, base: &Play) -> Vec<(&'static str, Play)> {
    let bend = |cents: f64, at: f64, over: f64| Some(Bend { cents, at, over });
    let tech = |technique: Technique| Play {
        technique,
        ..base.clone()
    };
    let mute = |mute: Mute| Play { mute, ..base.clone() };
    let mut v: Vec<(&str, Play)> = vec![
        (
            "accent",
            Play {
                accent: 1.0,
                ..base.clone()
            },
        ),
        ("back tongue (double and triple tonguing)", tech(Technique::BackTongue)),
        ("soft tongue", tech(Technique::SoftTongue)),
        ("breath start", tech(Technique::Breath)),
        ("shake", tech(Technique::Shake)),
        ("flutter", tech(Technique::Flutter)),
        ("growl", tech(Technique::Growl)),
        (
            "scoop",
            Play {
                scoop: bend(-300.0, 0.0, 0.12),
                ..base.clone()
            },
        ),
        (
            "fall",
            Play {
                bend: bend(-700.0, 0.4, 0.2),
                ..base.clone()
            },
        ),
        (
            "doit",
            Play {
                bend: bend(500.0, 0.4, 0.2),
                ..base.clone()
            },
        ),
        (
            "bend",
            Play {
                bend: bend(-100.0, 0.1, 0.3),
                ..base.clone()
            },
        ),
        (
            "wide vibrato",
            Play {
                vibrato: Some(Vibrato {
                    cents: 35.0,
                    hz: 5.5,
                    wait: 0.0,
                }),
                ..base.clone()
            },
        ),
        (
            "no vibrato",
            Play {
                vibrato: Some(Vibrato {
                    cents: 0.0,
                    hz: 5.0,
                    wait: 0.0,
                }),
                ..base.clone()
            },
        ),
        (
            "swell",
            Play {
                swell: Some(Swell {
                    from: 0.3,
                    to: 1.0,
                    over: 0.5,
                }),
                ..base.clone()
            },
        ),
        (
            "sforzando",
            Play {
                swell: Some(Swell {
                    from: 1.6,
                    to: 0.5,
                    over: 0.2,
                }),
                ..base.clone()
            },
        ),
        (
            "slur",
            Play {
                slur_from: Some(base.midi - 2.0),
                ..base.clone()
            },
        ),
        (
            "tie",
            Play {
                tie: true,
                ..base.clone()
            },
        ),
        ("tongue stop", mute(Mute::Choked)),
        ("clipped", mute(Mute::Clipped)),
    ];
    if code == "Ca1" {
        // a clarinet's plain note has none to leave out
        v.retain(|(what, _)| *what != "no vibrato");
    }
    match code {
        "Op1" | "Bh1" | "Bt1" | "Ci1" | "Bn1" => {
            v.push(("half valve (a half-opened key)", tech(Technique::HalfValve)));
            v.push((
                "glide",
                Play {
                    slur_from: Some(base.midi - 3.0),
                    bend: bend(0.0, 0.0, 0.2),
                    ..base.clone()
                },
            ));
        }
        _ => {
            v.push(("key click", tech(Technique::KeyClick)));
            // a double reed has no single reed for the lip to damp or the tongue to slap (the sarrusophone is also
            // played with a single-reed mouthpiece, and has both), a recorder has no reed; a flute's slap is its
            // tongue ram
            if !matches!(code, "Eh1" | "Rc1" | "Bf1" | "Hb1") {
                v.push(("subtone", tech(Technique::Subtone)));
            }
            if !matches!(code, "Eh1" | "Hb1") {
                v.push(("slap", tech(Technique::Slap)));
            }
            v.push(("air tone", tech(Technique::AirTone)));
            v.push(("sung", tech(Technique::Sung(7))));
            // (a clarinet's tube sounds its odd harmonics only; the sarrusophone's middle note is on its 2nd already)
            let nth = if matches!(code, "Ca1" | "Sr1") { 3 } else { 2 };
            v.push(("harmonic", tech(Technique::Harmonic(nth))));
            if code == "Bf1" {
                v.push(("whistle tone", tech(Technique::WhistleTone)));
                v.push(("jet whistle", tech(Technique::JetWhistle)));
            }
        }
    }
    if code == "Op1" {
        v.push(("key click", tech(Technique::KeyClick)));
    }
    if code == "Sr1" {
        v.push((
            "smear",
            Play {
                slur_from: Some(base.midi - 3.0),
                bend: bend(0.0, 0.0, 0.2),
                ..base.clone()
            },
        ));
        v.push((
            "honk",
            Play {
                technique: Technique::Growl,
                accent: 1.0,
                vel: 1.0,
                scoop: bend(-150.0, 0.03, 0.07),
                ..base.clone()
            },
        ));
    }
    if code == "Bf1" {
        // the flutes' "k" is their "t" (as the round's flute tongued it), and a flute has no lip shake and no growl
        // but the one it sings
        v.retain(|(what, _)| !matches!(*what, "shake" | "growl") && !what.starts_with("back tongue"));
        // (this note is a 2nd harmonic as it is, in the flute's second octave)
        v.push(("3rd harmonic", tech(Technique::Harmonic(3))));
        v.retain(|(what, _)| *what != "harmonic");
    }
    if matches!(code, "Bh1" | "Bt1" | "Ci1" | "Bn1") {
        for (what, m) in [
            ("straight mute", Mute::Straight),
            ("cup mute", Mute::Cup),
            ("practice mute", Mute::Practice),
            ("harmon mute", Mute::Harmon),
            ("harmon with its stem", Mute::HarmonStem),
            ("plunger", Mute::Plunger),
        ] {
            v.push((what, mute(m)));
        }
    }
    v
}

#[test]
fn every_technique_of_the_new_fighters_sounds_and_changes_the_note() {
    for (code, name, (lo, hi)) in NEW {
        let inst = instrument(name);
        let m = f64::from((lo + hi) / 2);
        let base = Play::plain(m, 0.6, 0.7);
        let plain = engine2::play(inst, &base, 1.0, 0);
        let rms = |x: &[f64]| (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt();
        let level = rms(&plain);
        for (what, play) in asks(code, &base) {
            let x = engine2::play(inst, &play, 1.0, 0);
            assert!(x.iter().all(|v| v.is_finite()), "{name} {what}");
            assert!(rms(&x) > level * 0.003, "{name} {what}: silent");
            let diff: Vec<f64> = x.iter().zip(&plain).map(|(a, b)| a - b).collect();
            assert!(rms(&diff) > 0.02 * level, "{name} {what}: the same as the plain note");
        }
        // a natural note asked for (another than the player's own for the pitch: the ophicleide's C4 on its 3rd
        // with five keys open, not the whole tube's 4th; the baritone's A flat on its 5th with all three valves; the
        // cimbasso's on its 6th, where its player takes the 5th)
        if !matches!(code, "Bx1" | "Eh1" | "Sx1" | "So1" | "Ca1" | "Bf1" | "Sr1" | "Hb1") {
            let (m, n) = match code {
                "Op1" => (60.0, 3),
                "Ci1" => (56.0, 6),
                _ => (56.0, 5),
            };
            let own = engine2::play(inst, &Play::plain(m, 0.6, 0.7), 1.0, 0);
            let asked = Play {
                technique: Technique::Harmonic(n),
                ..Play::plain(m, 0.6, 0.7)
            };
            let x = engine2::play(inst, &asked, 1.0, 0);
            let diff: Vec<f64> = x.iter().zip(&own).map(|(a, b)| a - b).collect();
            assert!(
                x.iter().all(|v| v.is_finite()) && rms(&diff) > 0.02 * rms(&own),
                "{name} natural note"
            );
        }
        // and the pedal note, under the register
        let pedal = Play {
            technique: Technique::Harmonic(1),
            ..Play::plain(f64::from(lo), 0.6, 0.7)
        };
        if !matches!(code, "Bx1" | "Eh1" | "Sx1" | "So1" | "Ca1" | "Bf1" | "Sr1" | "Hb1") {
            let x = engine2::play(inst, &pedal, 1.0, 0);
            assert!(
                x.iter().all(|v| v.is_finite()) && rms(&x) > level * 0.003,
                "{name} pedal"
            );
        }
    }
}

/// The VOICE's ways of singing a note, beside the plain note `base`.
fn sung_asks(base: &Play) -> Vec<(&'static str, Play)> {
    let bend = |cents: f64, at: f64, over: f64| Some(Bend { cents, at, over });
    let tech = |technique: Technique| Play {
        technique,
        ..base.clone()
    };
    let mute = |mute: Mute| Play { mute, ..base.clone() };
    vec![
        (
            "glottal attack",
            Play {
                accent: 1.0,
                ..base.clone()
            },
        ),
        ("breath start", tech(Technique::Breath)),
        ("la", tech(Technique::SoftTongue)),
        ("ga", tech(Technique::BackTongue)),
        ("falsetto", tech(Technique::Falsetto)),
        ("belt", tech(Technique::Belt)),
        ("hum", tech(Technique::Hum)),
        ("fry", tech(Technique::Fry)),
        ("whisper", tech(Technique::AirTone)),
        ("rasp", tech(Technique::Growl)),
        ("rolled R", tech(Technique::Flutter)),
        ("gospel shake", tech(Technique::Shake)),
        ("overtone singing", tech(Technique::Harmonic(8))),
        (
            "scoop",
            Play {
                scoop: bend(-300.0, 0.0, 0.12),
                ..base.clone()
            },
        ),
        (
            "fall",
            Play {
                bend: bend(-700.0, 0.4, 0.2),
                ..base.clone()
            },
        ),
        (
            "doit",
            Play {
                bend: bend(500.0, 0.4, 0.2),
                ..base.clone()
            },
        ),
        (
            "bend",
            Play {
                bend: bend(-100.0, 0.1, 0.3),
                ..base.clone()
            },
        ),
        (
            "glide",
            Play {
                slur_from: Some(base.midi - 3.0),
                bend: bend(0.0, 0.0, 0.2),
                ..base.clone()
            },
        ),
        (
            "slur",
            Play {
                slur_from: Some(base.midi - 2.0),
                ..base.clone()
            },
        ),
        (
            "tie",
            Play {
                tie: true,
                ..base.clone()
            },
        ),
        (
            "wide vibrato",
            Play {
                vibrato: Some(Vibrato {
                    cents: 60.0,
                    hz: 5.5,
                    wait: 0.0,
                }),
                ..base.clone()
            },
        ),
        (
            "no vibrato",
            Play {
                vibrato: Some(Vibrato {
                    cents: 0.0,
                    hz: 5.0,
                    wait: 0.0,
                }),
                ..base.clone()
            },
        ),
        (
            "swell",
            Play {
                swell: Some(Swell {
                    from: 0.3,
                    to: 1.0,
                    over: 0.5,
                }),
                ..base.clone()
            },
        ),
        (
            "sforzando",
            Play {
                swell: Some(Swell {
                    from: 1.6,
                    to: 0.5,
                    over: 0.2,
                }),
                ..base.clone()
            },
        ),
        (
            "oo",
            Play {
                position: Some(0.0),
                ..base.clone()
            },
        ),
        (
            "ee",
            Play {
                position: Some(1.0),
                ..base.clone()
            },
        ),
        (
            "sung wah",
            Play {
                mute: Mute::Plunger,
                expression: Some(Swell {
                    from: 0.0,
                    to: 1.0,
                    over: 0.15,
                }),
                ..base.clone()
            },
        ),
        ("glottal stop", mute(Mute::Choked)),
        ("clipped", mute(Mute::Clipped)),
    ]
}

#[test]
fn the_voice_sings_on_the_sung_engine_in_tune() {
    let inst = instrument("VOICE");
    assert_eq!(inst.parts, Parts::Sung(engine2::sung::SungParts::VO1));
    assert_eq!(inst.space.amp, None);
    assert!(!inst.parts.has_recipe());
    let n = engine2::play(inst, &Play::plain(67.0, 0.4, 0.7), 0.8, 0);
    assert_eq!(n, engine2::play(inst, &Play::plain(67.0, 0.4, 0.7), 0.8, 0));
    assert_ne!(n, engine2::play(inst, &Play::plain(67.0, 0.4, 0.7), 0.8, 1));
    // a singer's pitch wanders a few cents as it holds a note (5 at most), and no further
    let (lo, hi) = (55, 79);
    let mut ms: Vec<i32> = (lo..=hi).step_by(3).collect();
    ms.push(hi);
    for m in ms {
        let x = engine2::play(inst, &still(f64::from(m), 1.0, 0.7), 1.2, 0);
        let c = cents_off(&x, f64::from(m), 0.4, 0.9);
        assert!(c.abs() < 6.0, "VOICE {m}: {c:.2} cents");
    }
}

#[test]
fn every_technique_of_the_voice_sounds_and_changes_the_note() {
    let inst = instrument("VOICE");
    let base = Play::plain(67.0, 0.6, 0.7);
    let plain = engine2::play(inst, &base, 1.0, 0);
    let rms = |x: &[f64]| (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt();
    let level = rms(&plain);
    for (what, play) in sung_asks(&base) {
        let x = engine2::play(inst, &play, 1.0, 0);
        assert!(x.iter().all(|v| v.is_finite()), "VOICE {what}");
        assert!(rms(&x) > level * 0.003, "VOICE {what}: silent");
        let diff: Vec<f64> = x.iter().zip(&plain).map(|(a, b)| a - b).collect();
        assert!(rms(&diff) > 0.02 * level, "VOICE {what}: the same as the plain note");
    }
}

/// The vowels sit where the chart puts them: "ee" carries its energy high (its second formant over 2 kHz), "oo" low
/// (both under 1 kHz), "ah" between; a hum is darker than any of them.
#[test]
fn the_voice_vowels_sit_where_the_chart_puts_them() {
    let inst = instrument("VOICE");
    let share = |play: &Play| {
        let x = engine2::play(inst, play, 1.0, 0);
        // how much of the energy is high: a first difference's against the whole
        let d: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
        let e = |y: &[f64]| y.iter().map(|s| s * s).sum::<f64>();
        e(&d) / e(&x)
    };
    let at = |v: f64| Play {
        position: Some(v),
        ..Play::plain(62.0, 0.6, 0.7)
    };
    let (oo, ah, ee) = (share(&at(0.0)), share(&at(0.5)), share(&at(1.0)));
    let hum = share(&Play {
        technique: Technique::Hum,
        ..Play::plain(62.0, 0.6, 0.7)
    });
    assert!(oo < ah && ah < ee, "{oo} {ah} {ee}");
    assert!(hum < oo, "{hum} {oo}");
}

/// The VIBRAPHONE's ways of playing a note, beside the plain note `base`.
fn vibes_asks(base: &Play) -> Vec<(&'static str, Play)> {
    let bend = |cents: f64| {
        Some(Bend {
            cents,
            at: 0.15,
            over: 0.25,
        })
    };
    let motor = |cents: f64, hz: f64| Play {
        vibrato: Some(Vibrato { cents, hz, wait: 0.0 }),
        ..base.clone()
    };
    let pedal = |sustain: f64, lift: Option<f64>| Play {
        pedals: Pedals {
            sustain,
            lift,
            ..Pedals::UP
        },
        ..base.clone()
    };
    let tech = |technique: Technique| Play {
        technique,
        ..base.clone()
    };
    let mallet = |m: Mallet| Play {
        mallet: Some(m),
        ..base.clone()
    };
    let mute = |mute: Mute| Play { mute, ..base.clone() };
    let at = |position: f64| Play {
        position: Some(position),
        ..base.clone()
    };
    vec![
        (
            "accent",
            Play {
                accent: 1.0,
                ..base.clone()
            },
        ),
        ("motor off", motor(0.0, 5.0)),
        ("motor deep and fast", motor(25.0, 7.0)),
        ("motor slow", motor(10.0, 3.0)),
        ("pedal down", pedal(1.0, None)),
        ("pedal down, up later", pedal(1.0, Some(0.9))),
        ("half pedal", pedal(0.5, None)),
        ("dead stroke", tech(Technique::DeadStroke)),
        ("roll", tech(Technique::Roll)),
        ("flam", tech(Technique::Flam)),
        ("drag", tech(Technique::Drag)),
        ("bowed", tech(Technique::Bowed)),
        ("harmonic", tech(Technique::Harmonic(4))),
        ("shaft", tech(Technique::Shaft)),
        ("stopped by a mallet", mute(Mute::Choked)),
        ("clipped", mute(Mute::Clipped)),
        ("a hand on the bar", mute(Mute::Muted)),
        (
            "bend",
            Play {
                bend: bend(-100.0),
                ..base.clone()
            },
        ),
        (
            "bend let up",
            Play {
                bend: bend(100.0),
                ..base.clone()
            },
        ),
        (
            "scoop",
            Play {
                scoop: bend(-100.0),
                ..base.clone()
            },
        ),
        ("soft mallets", mallet(Mallet::SoftYarn)),
        ("hard mallets", mallet(Mallet::HardYarn)),
        ("the bar's middle", at(0.0)),
        ("the bar's end", at(1.0)),
    ]
}

#[test]
fn the_vibraphone_plays_its_bars_in_tune_and_lets_them_ring() {
    let inst = instrument("VIBRAPHONE");
    assert_eq!(inst.parts, Parts::Struck(engine2::struck::StruckParts::VB1));
    assert_eq!(inst.space.amp, None);
    assert!(!inst.parts.has_recipe());
    let (lo, hi) = (53, 89);
    for m in (lo..=hi).step_by(4) {
        let rung = Play {
            pedals: Pedals::SUSTAIN,
            ..still(f64::from(m), 0.5, 0.7)
        };
        let x = engine2::play(inst, &rung, 2.5, 0);
        // (a bar has no second harmonic: its pitch is its fundamental's)
        let f = bf_sound::synth::mtof(f64::from(m));
        let c = (-60..=60)
            .map(|c| 0.5 * f64::from(c))
            .max_by(|a, b| {
                let p = |c: f64| power_at(&x, f * bf_core::dmath::pow(2.0, c / 1200.0), 0.3, 1.5);
                p(*a).total_cmp(&p(*b))
            })
            .unwrap();
        assert!(c.abs() < 3.0, "VIBRAPHONE {m}: {c:.2} cents");
        // two seconds on it still sings (the marimba's bar has long died away)
        let fell = |x: &[f64]| power_at(x, f, 0.2, 0.5) - power_at(x, f, 1.9, 2.2);
        let marimba = engine2::play(instrument("MARIMBA"), &rung, 2.5, 0);
        assert!(fell(&x) < 45.0, "VIBRAPHONE {m}: {:.1} dB", fell(&x));
        assert!(fell(&marimba) > fell(&x) + 8.0, "VIBRAPHONE {m}");
    }
}

#[test]
fn every_technique_of_the_vibraphone_sounds_and_changes_the_note() {
    let inst = instrument("VIBRAPHONE");
    let base = Play::plain(65.0, 0.6, 0.7);
    let plain = engine2::play(inst, &base, 1.4, 0);
    let rms = |x: &[f64]| (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt();
    let level = rms(&plain);
    for (what, play) in vibes_asks(&base) {
        let x = engine2::play(inst, &play, 1.4, 0);
        assert!(x.iter().all(|v| v.is_finite()), "VIBRAPHONE {what}");
        assert!(rms(&x) > level * 0.02, "VIBRAPHONE {what}: silent");
        let diff: Vec<f64> = x.iter().zip(&plain).map(|(a, b)| a - b).collect();
        assert!(
            rms(&diff) > 0.02 * level,
            "VIBRAPHONE {what}: the same as the plain note"
        );
    }
}

/// The motor waves the note as often a second as it is asked, the deeper the more cents, and stands still at none.
#[test]
fn the_vibraphones_motor_waves_as_it_is_asked() {
    let inst = instrument("VIBRAPHONE");
    let f = bf_sound::synth::mtof(65.0);
    // the note's strength every 20 ms from 0.6 to 2.6 s, dB
    let line = |cents: f64, hz: f64| -> Vec<f64> {
        let play = Play {
            pedals: Pedals::SUSTAIN,
            vibrato: Some(Vibrato { cents, hz, wait: 0.0 }),
            ..Play::plain(65.0, 0.5, 0.7)
        };
        let x = engine2::play(inst, &play, 3.0, 0);
        (0..100)
            .map(|i| 0.6 + 0.02 * f64::from(i))
            .map(|t| power_at(&x, f, t - 0.03, t + 0.03))
            .collect()
    };
    let still = line(0.0, 0.0);
    let waves = |cents: f64, hz: f64| -> (f64, usize) {
        let d: Vec<f64> = line(cents, hz).iter().zip(&still).map(|(a, b)| a - b).collect();
        let (lo, hi) = d.iter().fold((f64::MAX, f64::MIN), |m, v| (m.0.min(*v), m.1.max(*v)));
        let mid = d.iter().sum::<f64>() / d.len() as f64;
        (hi - lo, d.windows(2).filter(|w| w[0] < mid && w[1] >= mid).count())
    };
    let ((gentle, a), (deep, b), (_, c)) = (waves(10.0, 4.5), waves(25.0, 4.5), waves(10.0, 3.0));
    assert!(gentle > 2.0 && deep > gentle + 2.0, "{gentle} {deep}");
    assert!(
        (8..=10).contains(&a) && (8..=10).contains(&b) && (5..=7).contains(&c),
        "{a} {b} {c}"
    );
}

#[test]
fn the_recorder_plays_on_the_flute_engine_in_tune() {
    let inst = instrument("BASS RECORDER");
    assert_eq!(inst.parts, Parts::Flute(engine2::flute::FluteParts::RC1));
    assert_eq!(inst.space.amp, None);
    let n = engine2::play(inst, &Play::plain(60.0, 0.4, 0.7), 0.8, 0);
    assert_eq!(n, engine2::play(inst, &Play::plain(60.0, 0.4, 0.7), 0.8, 0));
    assert_ne!(n, engine2::play(inst, &Play::plain(60.0, 0.4, 0.7), 0.8, 1));
    let (lo, hi) = (53, 77);
    let mut ms: Vec<i32> = (lo..=hi).step_by(3).collect();
    ms.push(hi);
    for m in ms {
        for v in [0.45, 0.9] {
            let x = engine2::play(inst, &still(f64::from(m), 1.0, v), 1.2, 0);
            let c = cents_off(&x, f64::from(m), 0.4, 0.9);
            assert!(c.abs() < 4.0, "BASS RECORDER {m} at {v}: {c:.2} cents");
        }
    }
}

#[test]
fn every_technique_of_the_recorder_sounds_and_changes_the_note() {
    let inst = instrument("BASS RECORDER");
    let base = Play::plain(62.0, 0.6, 0.7);
    let plain = engine2::play(inst, &base, 1.0, 0);
    let rms = |x: &[f64]| (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt();
    let level = rms(&plain);
    let tech = |technique: Technique| Play {
        technique,
        ..base.clone()
    };
    let mut all = asks("Rc1", &base);
    // (a lip shake and a throat growl need lips or a reed; a recorder player sings into it instead)
    all.retain(|(what, _)| !matches!(*what, "shake" | "growl"));
    all.extend([
        ("finger vibrato", tech(Technique::Flattement)),
        ("spat t", tech(Technique::Sputato)),
        ("whistle tone", tech(Technique::WhistleTone)),
        ("jet whistle", tech(Technique::JetWhistle)),
        ("overblown", tech(Technique::Harmonic(3))),
        (
            "glide",
            Play {
                slur_from: Some(base.midi - 3.0),
                bend: Some(Bend {
                    cents: 0.0,
                    at: 0.0,
                    over: 0.2,
                }),
                ..base.clone()
            },
        ),
    ]);
    for (what, play) in all {
        let x = engine2::play(inst, &play, 1.0, 0);
        assert!(x.iter().all(|v| v.is_finite()), "BASS RECORDER {what}");
        assert!(rms(&x) > level * 0.003, "BASS RECORDER {what}: silent");
        let diff: Vec<f64> = x.iter().zip(&plain).map(|(a, b)| a - b).collect();
        assert!(
            rms(&diff) > 0.02 * level,
            "BASS RECORDER {what}: the same as the plain note"
        );
    }
}

/// Its low notes speak in time (the tune is on the beat), and it is rounder than the flute at the same pitch.
#[test]
fn the_recorder_speaks_in_time_and_is_rounder_than_the_flute() {
    let rec = instrument("BASS RECORDER");
    let rms = |x: &[f64]| (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt();
    for m in [53.0, 60.0, 67.0] {
        let x = engine2::play(rec, &still(m, 0.8, 0.8), 1.0, 0);
        let at = |a: f64, b: f64| rms(&x[(a * SRF) as usize..(b * SRF) as usize]);
        assert!(at(0.07, 0.11) > 0.45 * at(0.4, 0.6), "BASS RECORDER {m} speaks late");
    }
    // the first overtones against the note itself
    let edge = |inst: &Instrument| {
        let x = engine2::play(inst, &still(72.0, 1.0, 0.8), 1.2, 0);
        let f = 440.0 * 2f64.powf((72.0 - 69.0) / 12.0);
        let own = power_at(&x, f, 0.4, 0.9);
        (2..=5).map(|h| power_at(&x, f64::from(h) * f, 0.4, 0.9)).sum::<f64>() / own
    };
    let (r, f) = (edge(rec), edge(instrument("FLUTE")));
    assert!(r < f, "the recorder's overtones {r:.3}, the flute's {f:.3}");
}

#[test]
fn the_glockenspiel_rings_in_tune_across_its_register() {
    let inst = instrument("GLOCKENSPIEL");
    assert_eq!(inst.parts, Parts::Struck(engine2::struck::StruckParts::GK1));
    assert_eq!(inst.space.amp, None);
    let (lo, hi) = bf_content::fighters::voice("GLOCKENSPIEL").expect("a voice").register();
    let mut ms: Vec<i32> = (lo..=hi).step_by(4).collect();
    ms.push(hi);
    for m in ms {
        for v in [0.45, 0.9] {
            let x = engine2::play(inst, &Play::plain(f64::from(m), 1.2, v), 1.4, 0);
            let c = cents_off(&x, f64::from(m), 0.3, 1.1);
            assert!(c.abs() < 4.0, "GLOCKENSPIEL {m} at {v}: {c:.2} cents");
        }
    }
}

#[test]
fn every_technique_of_the_glockenspiel_sounds_and_changes_the_note() {
    let inst = instrument("GLOCKENSPIEL");
    let base = Play::plain(84.0, 0.4, 0.7);
    let plain = engine2::play(inst, &base, 1.6, 0);
    let rms = |x: &[f64]| (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt();
    let level = rms(&plain);
    let tech = |technique: Technique| Play {
        technique,
        ..base.clone()
    };
    let mute = |mute: Mute| Play { mute, ..base.clone() };
    let mallet = |m: Mallet| Play {
        mallet: Some(m),
        ..base.clone()
    };
    let mut all = vec![
        ("roll", tech(Technique::Roll)),
        ("dead stroke", tech(Technique::DeadStroke)),
        ("shaft", tech(Technique::Shaft)),
        ("bowed", tech(Technique::Bowed)),
        ("cloth", mute(Mute::Muted)),
        ("hand", mute(Mute::Choked)),
        ("clipped", mute(Mute::Clipped)),
        (
            "pedal",
            Play {
                pedals: Pedals {
                    lift: Some(0.5),
                    ..Pedals::SUSTAIN
                },
                ..base.clone()
            },
        ),
        (
            "a hand waved",
            Play {
                vibrato: Some(Vibrato {
                    cents: 30.0,
                    hz: 5.0,
                    wait: 0.0,
                }),
                ..base.clone()
            },
        ),
        (
            "accent",
            Play {
                accent: 1.0,
                ..base.clone()
            },
        ),
    ];
    all.extend(
        [("the bar's middle", 0.0), ("the bar's end", 1.0)].map(|(what, position)| {
            let play = Play {
                position: Some(position),
                ..base.clone()
            };
            (what, play)
        }),
    );
    all.extend(
        [
            ("rubber", Mallet::Rubber),
            ("brass", Mallet::Brass),
            ("yarn", Mallet::MediumYarn),
            ("a finger", Mallet::Hand),
        ]
        .map(|(what, m)| (what, mallet(m))),
    );
    for (what, play) in all {
        let x = engine2::play(inst, &play, 1.6, 0);
        assert!(x.iter().all(|v| v.is_finite()), "GLOCKENSPIEL {what}");
        assert!(rms(&x) > level * 0.003, "GLOCKENSPIEL {what}: silent");
        let n = x.len().min(plain.len());
        let diff: Vec<f64> = x[..n].iter().zip(&plain).map(|(a, b)| a - b).collect();
        assert!(
            x.len() != plain.len() || rms(&diff) > 0.02 * level,
            "GLOCKENSPIEL {what}: the same as the plain note"
        );
    }
}

/// Struck as hard as it goes with the hardest ball, on the highest note its tune takes, it keeps most of its sound under
/// the band where a phone's speaker makes steel sharp (2.5 to 8 kHz).
#[test]
fn the_glockenspiel_is_not_shrill() {
    let inst = instrument("GLOCKENSPIEL");
    for (m, mallet) in [(77.0, None), (93.0, None), (93.0, Some(Mallet::Brass))] {
        let play = Play {
            mallet,
            ..Play::plain(m, 1.0, 1.0)
        };
        let x = engine2::play(inst, &play, 1.4, 0);
        let b = bands(&x, &[100.0, 2500.0, 8000.0]);
        assert!(b[1] < b[0] - 10.0, "GLOCKENSPIEL {m} {mallet:?}: {b:?}");
    }
}
