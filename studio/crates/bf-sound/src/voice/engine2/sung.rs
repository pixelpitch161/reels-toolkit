//! The sung voice: a singer built from how a voice works (the VOICE, Vo1).
//!
//! The breath from the lungs sets the vocal folds buzzing: they part and snap shut once a period, and the puffs of
//! air they let through are the source, a buzz whose overtones fall away the more gently the folds close (a soft or
//! breathy voice is dark, a pressed or loud one bright), with a breath of air riding on each opening, a hair of
//! difference from one period to the next (jitter and shimmer) and the pitch wandering a few cents, as a singer's
//! does. The buzz is built from its overtones, each one under the top of hearing, so the high notes stay clean.
//!
//! The throat and mouth shape the buzz: five resonances (the formants) in a cascade, as the vocal tract has them,
//! whose places make the vowel. A trained voice gathers the third to fifth into a ring near 3 kHz that carries over a
//! band (the singer's formant), and on a note over its first formant the singer opens the mouth to bring that
//! formant up to the pitch (formant tuning), so the top of the voice keeps its strength.
//!
//! Every technique a singer has is one note's business here: the onsets (a balanced start, a glottal attack, a
//! breath, an "l", a "g"), a breathy voice, a whisper, falsetto, belting, a hum, a vocal fry into the note, a rasp,
//! a rolled R, a gospel shake, overtone singing, scoops, falls, doits, bends and slides, the singer's own vibrato, a
//! sung wah, a glottal stop. The vowel is the note's `position`, along the edge of the vowel chart from a closed
//! "oo" (0) through "oh", "ah" (0.5, a plain note's) and "eh" to "ee" (1).

use bf_core::dmath::{self, PI, TAU};

use super::brass::{CHOKED, Shape, held, joins, knee, seed, swells, unit, vib_of};
use super::play::{Mute, Play, Technique};

/// A singer's parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SungParts {
    /// The build's code (`Vo1`).
    pub name: &'static str,
    /// The vocal tract's length against the vowel tables' (a voice between a tenor's and a mezzo's): over 1 a
    /// shorter tract, every formant higher.
    pub tract: f64,
    /// The breath through the folds on a plain note, 0 to 1.
    pub air: f64,
    /// The singer's ring: how closely the third to fifth formants gather near 3 kHz, 0 (a speaking voice) to 1.
    pub ring: f64,
    /// The singer's own vibrato on a held note: cents either way, times a second, how long after the start.
    pub vib: (f64, f64, f64),
    /// Where the voice turns from chest to head (MIDI): over it the folds thin, lighter and a little darker.
    pub head: f64,
    /// How long the voice takes to stop when the note ends, seconds.
    pub rel: f64,
    /// The level the engine plays at.
    pub gain: f64,
    /// Where the soft limiter tops out.
    pub full: f64,
}

impl SungParts {
    /// Vo1, the VOICE: a pop singer's voice between a tenor's and a mezzo's, a little air in it, a moderate ring,
    /// a vibrato that blooms on held notes.
    pub const VO1: SungParts = SungParts {
        name: "Vo1",
        tract: 1.0,
        air: 0.1,
        ring: 0.55,
        vib: (30.0, 5.6, 0.28),
        head: 70.0,
        rel: 0.1,
        gain: 0.3,
        full: 1.0,
    };
}

/// A shape of the throat and mouth: five formants, Hz.
type Tract = [f64; 5];

// the vowels along the chart's edge, as a voice between a tenor's and a mezzo's opens them
const U: Tract = [330.0, 850.0, 2350.0, 3300.0, 3900.0];
const O: Tract = [480.0, 820.0, 2550.0, 3350.0, 3950.0];
const A: Tract = [760.0, 1150.0, 2550.0, 3400.0, 4000.0];
const E: Tract = [560.0, 1850.0, 2550.0, 3450.0, 4050.0];
const I: Tract = [300.0, 2250.0, 2950.0, 3550.0, 4100.0];
/// The vowel line: closed "oo" to "ee".
const LINE: [Tract; 5] = [U, O, A, E, I];
// the consonants' shapes: the tongue at the ridge for an "l", the back of the tongue at the palate for a "g" (its
// second and third formants pinched together)
const L: Tract = [380.0, 1250.0, 2650.0, 3300.0, 3900.0];
const G: Tract = [300.0, 1900.0, 2150.0, 3300.0, 3900.0];
/// The lips shut, the sound through the nose: a hum's murmur.
const HUM: Tract = [260.0, 1100.0, 2300.0, 3200.0, 4000.0];
/// Each formant's bandwidth, Hz, on an open voice; a hum's (the nose damps the higher ones).
const BW: Tract = [80.0, 95.0, 140.0, 180.0, 230.0];
const HUM_BW: Tract = [70.0, 300.0, 350.0, 400.0, 450.0];
/// Where the ring gathers the third to fifth formants, Hz.
const RING: [f64; 3] = [2700.0, 3000.0, 3350.0];

/// How fast the buzz's overtones fall, as a power of their number (a flow derivative's 1 less a little: the folds'
/// closing is sharp, and the first overtones of a pulse stand together before the fall sets in).
const SLOPE: f64 = 0.75;
/// The highest overtone built, Hz (the tract has little over it).
const TOP: f64 = 11_000.0;
/// A slur's carry from the note before, s, when no glide is asked for.
const CARRY: f64 = 0.07;
/// How long the tract rings on after the folds stop, s.
const TAIL: f64 = 0.04;
/// A vocal fry's creak before the note, s.
const FRY: f64 = 0.16;
/// The breath of an aspirated start ("h"), s.
const H_PRE: f64 = 0.06;
/// A "g": the closure, then its burst, s.
const G_SHUT: f64 = 0.018;
const G_BURST: f64 = 0.012;
/// How many samples the formants and the overtones' weights hold between updates.
const BLOCK: usize = 32;

/// How long the note `play` rings on the singer `p` with no length asked for, seconds, at most `longest`.
pub fn rings_for(p: &SungParts, play: &Play, longest: f64) -> f64 {
    let dur = held(play);
    let ring = if play.tie {
        dur + 0.012
    } else if play.mute == Mute::Choked {
        dur + CHOKED + TAIL
    } else {
        dur + p.rel + TAIL
    };
    ring.clamp(0.05, longest.max(0.05))
}

/// A small, steady noise from a seed (xorshift), -1 to 1.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

/// A two-pole resonance with unit gain at 0 Hz (a cascade of them is the tract), its coefficients set per block.
#[derive(Clone, Copy, Default)]
struct Res {
    a: f64,
    b: f64,
    c: f64,
    y1: f64,
    y2: f64,
}

impl Res {
    fn set(&mut self, f: f64, bw: f64, fs: f64) {
        let f = f.clamp(50.0, 0.45 * fs);
        self.c = -dmath::exp(-TAU * bw / fs);
        self.b = 2.0 * dmath::exp(-PI * bw / fs) * dmath::cos(TAU * f / fs);
        self.a = 1.0 - self.b - self.c;
    }

    fn run(&mut self, x: f64) -> f64 {
        let y = self.a * x + self.b * self.y1 + self.c * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

fn smooth(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn mix(a: Tract, b: Tract, u: f64) -> Tract {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}

/// The vowel at `v` along the line, 0 ("oo") to 1 ("ee").
fn vowel(v: f64) -> Tract {
    let x = v.clamp(0.0, 1.0) * 4.0;
    let i = (x as usize).min(3);
    mix(LINE[i], LINE[i + 1], x - i as f64)
}

/// A strength shape's value `t` seconds into the note (1 with none).
fn shaped(s: Shape, t: f64) -> f64 {
    match s {
        Some((from, to, over)) => from + (to - from) * smooth(t / over),
        None => 1.0,
    }
}

/// How the folds and the breath are set for a technique.
#[derive(Clone, Copy)]
struct Folds {
    /// How much louder the first overtone is than a pressed voice's (the folds open longer): 1 pressed, 3 breathy.
    open: f64,
    /// The brightness: the overtones' roll-off corner, as a part of the usual.
    bright: f64,
    /// The breath through the folds, added to the singer's own.
    air: f64,
    /// The ring, as a part of the singer's own.
    ring: f64,
    /// The level, as a part of the usual.
    level: f64,
}

fn folds(t: Technique) -> Folds {
    let f = |open, bright, air, ring, level| Folds {
        open,
        bright,
        air,
        ring,
        level,
    };
    match t {
        Technique::Breath => f(2.2, 0.6, 0.35, 0.6, 0.85),
        Technique::Falsetto => f(3.2, 0.42, 0.18, 0.3, 0.7),
        Technique::Belt => f(0.8, 1.7, -0.06, 2.0, 1.2),
        Technique::Growl => f(1.0, 1.35, 0.12, 1.3, 1.1),
        Technique::Hum => f(1.8, 0.8, 0.0, 0.0, 0.55),
        Technique::AirTone => f(1.0, 1.0, 0.0, 0.3, 0.0),
        _ => f(1.4, 1.0, 0.0, 1.0, 1.0),
    }
}

/// The magnitude of a two-pole resonance at `f` Hz (frequency `fc`, bandwidth `bw`), 1 at 0 Hz.
fn res_gain(f: f64, fc: f64, bw: f64) -> f64 {
    let (sg, om, w) = (PI * bw, TAU * fc, TAU * f);
    (sg * sg + om * om) / ((sg * sg + (w - om) * (w - om)).sqrt() * (sg * sg + (w + om) * (w + om)).sqrt())
}

/// The tract's higher resonances, past the five that make the vowel (a tube's odd quarter waves, wide): they keep
/// the top of the voice from falling away, as a cascade cut at five would.
const HIGH: [(f64, f64); 4] = [(4950.0, 300.0), (5850.0, 350.0), (6750.0, 400.0), (7650.0, 450.0)];

/// The note `play` sung by `p`: `len` samples at sample rate `fs`, as repeat `variant` (each repeat with its own
/// breath, vibrato and vowel's tint).
///
/// The buzz is the sum of its overtones, each weighed by the folds (a pulse's falling overtones, rolled off over a
/// corner that rises with strength, the first overtone louder the longer the folds stay open) and by the tract's
/// response at its frequency; the breath, the whisper, the consonants' bursts and the fry's claps run through the
/// same resonances as a filter.
pub fn note(p: &SungParts, play: &Play, len: usize, variant: u64, fs: f64) -> Vec<f64> {
    if len == 0 {
        return Vec::new();
    }
    let n = len.min((rings_for(p, play, f64::INFINITY) * fs) as usize + 1);
    let mut rng = Rng::new(seed(variant, play.midi));
    let m = play.midi.clamp(0.0, 127.0);
    let d = held(play);
    let tech = play.technique;
    let fo = folds(tech);
    let slur = play.slur_from.filter(|s| s.is_finite());
    let accent = unit(play.accent);
    let vel = unit(play.vel);
    let (sfz, cresc, expr) = swells(play);
    let head = m > p.head;
    // the singer's own vibrato, a little different each repeat; falsetto's lighter and quicker
    let own = {
        let (c, hz, w) = p.vib;
        let (c, hz) = if tech == Technique::Falsetto {
            (c * 0.8, hz * 1.08)
        } else {
            (c, hz)
        };
        (
            c * (1.0 + 0.12 * rng.next()),
            hz * (1.0 + 0.04 * rng.next()),
            w * (1.0 + 0.2 * rng.next()),
        )
    };
    let vib = vib_of(play, own);
    let vib_ph = PI * (1.0 + rng.next());
    // the pitch's wander: two slow drifts with phases of their own
    let (dr1, dr2) = (PI * (1.0 + rng.next()), PI * (1.0 + rng.next()));
    // the vowel: the asked one, or the plain "ah" with a tint of its own
    let tint = 0.04 * rng.next();
    let base_vowel = play.position.filter(|v| v.is_finite()).unwrap_or(0.5 + tint);
    // overtone singing: the harmonic the mouth whistles
    let overtone = match tech {
        Technique::Harmonic(k) => Some(f64::from(k.clamp(2, 16))),
        _ => None,
    };
    // the glide from the note before: as asked (a bend of 0 cents) or the singer's carry
    let glide = match play.bend {
        Some(b) if b.cents == 0.0 && b.over.is_finite() => b.over.max(0.005),
        _ => CARRY,
    };
    let bend = play
        .bend
        .filter(|b| b.cents != 0.0 && b.cents.is_finite() && b.at.is_finite() && b.over.is_finite());
    let scoop = play
        .scoop
        .filter(|b| b.cents.is_finite() && b.at.is_finite() && b.over.is_finite());
    // a fall or a doit of more than a semitone and a half runs out of breath
    let dies = bend.filter(|b| b.cents.abs() > 150.0);
    // louder up the voice, as a singer's is
    let lift = dmath::pow(10.0, (m - 64.0) * 0.2 / 20.0);
    let whisper = tech == Technique::AirTone;

    let mut out = vec![0.0; len];
    let mut res = [Res::default(); 5];
    // the overtones' weights at the block's start and end
    let mut w0: Vec<f64> = Vec::new();
    let mut w1: Vec<f64> = Vec::new();
    let mut norm = 0.0;
    let mut ph = 0.0f64;
    let mut half = 0.0f64;
    let mut jit = 0.0;
    let mut shim = 0.0;
    let mut rough = 0.0;
    let (mut hp_x, mut hp_y) = (0.0, 0.0);
    let (mut out_x, mut out_y) = (0.0, 0.0);
    let mut fry_next = 0.0;
    let mut fry_alt = false;
    let hp_a = dmath::exp(-TAU * 900.0 / fs);
    let out_a = dmath::exp(-TAU * 70.0 / fs);
    let rough_a = dmath::exp(-TAU * 40.0 / fs);
    let norm_a = 1.0 - dmath::exp(-(BLOCK as f64) / (0.04 * fs));
    let mut air_now = 0.0;
    for (i, slot) in out.iter_mut().enumerate().take(n) {
        let t = i as f64 / fs;
        // the pitch, in semitones from the note
        let mut off = 0.0;
        if let Some(s) = slur {
            off += (s.clamp(0.0, 127.0) - m) * (1.0 - smooth(t / glide));
        }
        if let Some(b) = scoop {
            off += b.cents / 100.0 * (1.0 - smooth((t - b.at) / b.over.max(1e-3)));
        }
        if let Some(b) = bend {
            off += b.cents / 100.0 * smooth((t - b.at) / b.over.max(1e-3));
        }
        if tech == Technique::Fry {
            // the creak gives way to the voice coming up from under the note
            off -= 1.0 - smooth((t - FRY) / 0.08);
        }
        if tech == Technique::Shake && t > 0.15 {
            // a gospel shake: up to the note a whole tone over and back, quick
            let u = 0.5 - 0.5 * dmath::cos(TAU * 6.5 * (t - 0.15));
            off += 2.0 * smooth(smooth(u)) * smooth((t - 0.15) / 0.1);
        }
        if let Some((c, hz, wait)) = vib {
            off += c / 100.0 * smooth((t - wait) / 0.35) * dmath::sin(TAU * hz * t + vib_ph);
        }
        off += 0.03 * dmath::sin(TAU * 0.7 * t + dr1) + 0.02 * dmath::sin(TAU * 1.9 * t + dr2);
        let f0 = 440.0 * dmath::pow(2.0, (m + off - 69.0) / 12.0) * (1.0 + jit);

        // the strength over the note
        let mut s = vel * shaped(sfz, t) * shaped(cresc, t) * shaped(expr, t);
        s *= 1.0 + 0.35 * accent * dmath::exp(-t / 0.05);
        if let Some(b) = dies {
            s *= 1.0 - smooth((t - b.at) / (1.2 * b.over.max(1e-3)));
        }
        let s = s.max(0.0);

        // the shape of the mouth and the folds' settings, once a block
        let u = (i % BLOCK) as f64 / BLOCK as f64;
        if i % BLOCK == 0 {
            let tb = (i + BLOCK) as f64 / fs;
            let mut vw = base_vowel;
            if play.mute == Mute::Plunger {
                // a sung wah: the mouth from "oo" to "ah" and back as the opening asks (shut with none)
                let o = match play.expression {
                    Some(e) if e.from.is_finite() && e.to.is_finite() && e.over.is_finite() => {
                        let u = (tb / e.over.max(0.02)) % 2.0;
                        let tri = if u < 1.0 { u } else { 2.0 - u };
                        unit(e.from) + (unit(e.to) - unit(e.from)) * smooth(tri)
                    }
                    _ => 0.0,
                };
                vw = 0.5 * o;
            }
            let mut fr = vowel(vw);
            let mut bw = BW;
            // the onsets' shapes gliding into the vowel
            match tech {
                Technique::SoftTongue => fr = mix(L, fr, smooth(tb / 0.07)),
                Technique::BackTongue => fr = mix(G, fr, smooth((tb - G_SHUT - G_BURST) / 0.045)),
                Technique::Hum => {
                    fr = HUM;
                    bw = HUM_BW;
                }
                _ => {}
            }
            if tech == Technique::Flutter {
                // the tongue's tip at the ridge pulls the second formant down a little as it flaps
                fr[1] *= 1.0 - 0.08 * (0.5 - 0.5 * dmath::cos(TAU * 26.0 * tb));
            }
            for f in fr.iter_mut() {
                *f *= p.tract;
            }
            // the ring: the third to fifth gather near 3 kHz, narrower
            if tech != Technique::Hum {
                let r = (p.ring * fo.ring).clamp(0.0, 1.0);
                for j in 0..3 {
                    fr[2 + j] += (RING[j] - fr[2 + j]) * 0.6 * r;
                    bw[2 + j] *= 1.0 - 0.3 * r;
                }
                // formant tuning: the mouth opens to keep the first formant over the pitch (a belter tunes it to the
                // second overtone); a high voice's folds damp the first formant more
                fr[0] = fr[0].max(f0 * 1.25);
                if tech == Technique::Belt && 2.0 * f0 < 1100.0 {
                    fr[0] = fr[0].max(2.0 * f0 * 0.97);
                }
                bw[0] = bw[0].max(0.15 * f0);
            }
            if let Some(k) = overtone {
                // overtone singing: the tongue pinches the second and third formants into one narrow peak on the
                // harmonic, the first closed low
                let h = (k * f0).clamp(400.0, 3600.0);
                fr[0] = fr[0].min(420.0).max(f0 * 1.25);
                fr[1] = h;
                bw[1] = 60.0;
                fr[2] = fr[2].max(h + 400.0);
            }
            let breathy = (p.air + fo.air).max(0.0);
            for b in bw.iter_mut() {
                *b *= 1.0 + 0.5 * breathy;
                if whisper {
                    *b *= 1.6;
                }
            }
            if whisper {
                fr[0] *= 1.1;
            }
            for (j, r) in res.iter_mut().enumerate() {
                r.set(fr[j], bw[j], fs);
            }
            // the overtones: the folds' weight times the tract's response
            let bright = (2400.0 + 7000.0 * dmath::pow(s, 1.2)) * fo.bright * if head { 0.85 } else { 1.0 };
            let bright = bright * (1.0 + 0.8 * accent * dmath::exp(-tb / 0.06));
            let open = fo.open + if head { 0.4 } else { 0.0 };
            let k_top = ((TOP.min(0.45 * fs) / (f0 * 1.04)) as usize).max(1);
            std::mem::swap(&mut w0, &mut w1);
            w1.clear();
            let mut power = 0.0;
            for k in 1..=k_top {
                let kf = k as f64;
                let fk = kf * f0;
                let roll = 1.0 / (1.0 + (fk / bright) * (fk / bright)).sqrt();
                let mut g = roll * dmath::pow(kf, -SLOPE) * if k == 1 { open } else { 1.0 };
                for j in 0..5 {
                    g *= res_gain(fk, fr[j], bw[j]);
                }
                for (fc, b) in HIGH {
                    g *= res_gain(fk, fc * p.tract, b);
                }
                if tech == Technique::Hum {
                    // the nose: the higher overtones damped
                    g /= (1.0 + (fk / 1200.0) * (fk / 1200.0)).sqrt();
                }
                power += 0.5 * g * g;
                w1.push(g);
            }
            // the level held steady across pitches and vowels (slowly, so a vibrato's own swell stays)
            let want = 1.0 / power.sqrt().max(1e-9);
            norm = if i == 0 { want } else { norm + (want - norm) * norm_a };
            let gain = norm * fo.level * lift;
            w1.iter_mut().for_each(|g| *g *= gain);
            if i == 0 {
                w0 = w1.clone();
            }
            air_now = (p.air + fo.air + if head { 0.05 } else { 0.0 }).max(0.0);
        }

        // the folds: the buzz's overtones summed by the angle-addition recurrence, their weights eased across the
        // block
        ph += TAU * f0 / fs;
        half += PI * f0 / fs;
        if ph >= TAU {
            ph -= TAU;
            // a new period: its own small difference in pitch and strength
            jit = 0.0035 * rng.next();
            shim = 0.03 * rng.next();
        }
        if half >= TAU {
            half -= TAU;
        }
        let (sn, cs) = (dmath::sin(ph), dmath::cos(ph));
        let kk = w0.len().min(w1.len()).min(((TOP.min(0.45 * fs) / f0) as usize).max(1));
        let mut buzz = 0.0;
        let (mut s0, mut s1) = (0.0, sn);
        for k in 0..kk {
            if k > 0 {
                let s2 = 2.0 * cs * s1 - s0;
                s0 = s1;
                s1 = s2;
            }
            buzz += (w0[k] + (w1[k] - w0[k]) * u) * s1;
        }
        buzz *= 1.0 + shim;
        // the breath through the folds, strongest as they open
        let wn = rng.next();
        hp_y = hp_a * (hp_y + wn - hp_x);
        hp_x = wn;
        let opening = 0.3 + 0.7 * (0.5 - 0.5 * cs);
        let mut noise = air_now * hp_y * opening;
        match tech {
            Technique::AirTone => {
                buzz = 0.0;
                noise = 1.4 * hp_y;
            }
            Technique::Growl => {
                // the false folds join in at half the pitch, rough and uneven
                rough = rough_a * rough + (1.0 - rough_a) * rng.next();
                buzz *= 1.0 + 0.5 * dmath::cos(half) + 2.5 * rough;
                noise += 0.3 * hp_y * opening;
            }
            Technique::Flutter => {
                // the tongue's tip taps the ridge about 26 times a second
                let u = (26.0 * t).fract();
                let tap = 1.0 - 0.75 * if u < 0.35 { dmath::sin(PI * u / 0.35) } else { 0.0 };
                buzz *= tap;
                noise *= tap;
            }
            Technique::Fry if t < FRY + 0.04 => {
                // the creak: slack folds clapping slowly and unevenly, then the voice taking over
                if t >= fry_next && t < FRY {
                    noise += if fry_alt { 14.0 } else { 22.0 };
                    fry_alt = !fry_alt;
                    fry_next = t + 1.0 / (60.0 + 20.0 * rng.next());
                }
                buzz *= smooth((t - FRY + 0.03) / 0.07);
            }
            _ => {}
        }

        // the onsets
        let mut env = 1.0;
        match tech {
            Technique::Breath => {
                // an "h": the breath through the open vowel, then the voice comes in
                let v = smooth((t - H_PRE) / 0.04);
                buzz *= v;
                noise += (1.0 - v) * 0.9 * hp_y * smooth(t / 0.015);
            }
            Technique::BackTongue => {
                // a "g": shut, a burst, then the voice from the pinched shape
                if t < G_SHUT {
                    env = 0.0;
                } else if t < G_SHUT + G_BURST {
                    buzz *= 0.3;
                    noise += 2.0 * hp_y * (1.0 - (t - G_SHUT) / G_BURST);
                } else {
                    env = 0.55 + 0.45 * smooth((t - G_SHUT - G_BURST) / 0.04);
                }
            }
            Technique::SoftTongue => env = 0.5 + 0.5 * smooth(t / 0.06),
            _ => {}
        }
        if slur.is_none() {
            // a balanced start (the breath and the folds together); a glottal attack is quicker, with a click
            let rise = if accent > 0.0 { 0.006 } else { 0.03 };
            if !matches!(tech, Technique::Breath | Technique::BackTongue | Technique::Fry) {
                env *= smooth(t / rise);
            }
            if accent > 0.0 && t < 0.004 {
                noise += 3.0 * accent * hp_y;
            }
        }
        // the end: the folds let go, or a glottal stop
        if !play.tie && t > d {
            env *= if play.mute == Mute::Choked {
                (1.0 - (t - d) / CHOKED).max(0.0)
            } else {
                dmath::exp(-(t - d) / (p.rel * 0.25))
            };
        }

        // the breath and the bursts through the tract, with the air's own hiss over it
        let mut y = noise;
        for r in res.iter_mut() {
            y = r.run(y);
        }
        let loud = 0.12 + 0.88 * s;
        let v = (buzz + NOISE * (y + 0.15 * noise)) * loud * env;
        // the room's floor: nothing under the voice
        out_y = out_a * (out_y + v - out_x);
        out_x = v;
        *slot = out_y * p.gain;
    }
    knee(&mut out, p.full);
    joins(&mut out, play, fs);
    out
}

/// The breath's level beside the buzz's.
const NOISE: f64 = 0.35;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SRF;

    fn rms(x: &[f64]) -> f64 {
        (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt()
    }

    /// A plain note sings: finite, heard, under the limiter's top, and the same note is the same.
    #[test]
    fn a_plain_note_sings() {
        let p = SungParts::VO1;
        for m in [55.0, 62.0, 67.0, 74.0, 79.0] {
            let x = note(&p, &Play::plain(m, 0.5, 0.7), (0.8 * SRF) as usize, 0, SRF);
            assert!(x.iter().all(|v| v.is_finite()), "{m}");
            let peak = x.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            assert!(peak > 0.05 && peak < 0.97, "{m}: {peak}");
            assert_eq!(x, note(&p, &Play::plain(m, 0.5, 0.7), (0.8 * SRF) as usize, 0, SRF));
            assert_ne!(x, note(&p, &Play::plain(m, 0.5, 0.7), (0.8 * SRF) as usize, 1, SRF));
        }
    }

    /// Louder is louder, and the note stops after its release.
    #[test]
    fn strength_and_release() {
        let p = SungParts::VO1;
        let len = (1.0 * SRF) as usize;
        let soft = note(&p, &Play::plain(64.0, 0.4, 0.3), len, 0, SRF);
        let loud = note(&p, &Play::plain(64.0, 0.4, 0.9), len, 0, SRF);
        assert!(rms(&loud) > 1.6 * rms(&soft));
        let tail = &loud[(0.65 * SRF) as usize..];
        assert!(rms(tail) < 1e-3 * rms(&loud[..(0.4 * SRF) as usize]));
    }
}
