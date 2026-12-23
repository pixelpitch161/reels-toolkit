//! HARP's second form (`bf_sim::brain::harp`: the harp seal), heard.
//!
//! GLISSANDO: the slide is a sweep up the strings over the hiss of the ice, the toss one note pulled up to the next, the tail a
//! fat wet smack, the catch a harmonic (*tink*), the fish a gulp. Every catch is also the strong note of "Over the Waves" (Juventino
//! Rosas, 1888), re-barred to four: the three quick notes before it lead into the catch, and the tune goes on from bar to bar
//! until a HIC! makes it begin again. The better the catch, the more of the chord is rolled under its note; a fatter seal plays the
//! same notes with more low strings under them, never higher ones.
//!
//! HARP SEAL: a thick low string wound tight, five of them snapping in, plucks, TWANG, and the clang of the corner post.
//!
//! SEALED: the tail on the canvas, four flaps of paper, each on a lower note, the drop of wax, SPLAT, the letter twanged away;
//! then nothing but a few notes far under the ice, until the letter whistles down and bursts.
//!
//! ORCA-STRA: one low string goes round the seal with the fin and stops; the fish drop on the ice; the gulp; a silence; the ice
//! cracks, and the orca comes up through the whole harp. The orca's taps are the seal's *tink* two octaves down, its tail the
//! seal's smack, grown up.
//!
//! The band makes room for the letter's journey and for the fin ([`give_way`]).

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_core::py::round_nd;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, bend};
use bf_sound::synth::{self, FILTER_O};
use bf_sound::traits::{Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Technique};

use super::{HarpSound, bad, snap};

/// The lowest root of the tune, of the middle strings and of the thick ones.
const TUNE: i32 = 60;
const MIDDLE: i32 = 48;
const THICK: i32 = 36;
/// The strings the slide sweeps over: the same ones however fat the seal is.
const SWEEP: (i32, i32) = (50, 77);
/// How far to the side a place at the ropes is heard.
const WIDE: f64 = 0.55;
/// A broken-off move's strings are stopped this long after it, s.
const DAMP: f64 = 0.25;

// ------------------------------------------------------------------------------------------------------------- the tune

/// A step of the tune over the chord of the moment, counted from its root (0); `Under` is a semitone below it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    On(usize),
    Under(usize),
}
use Step::{On, Under};

/// One catch of the tune: the quick notes that lead to it, the note it falls on, the quick notes after it.
type Bar = (&'static [Step], usize, &'static [Step]);

/// "Over the Waves", its first eight bars, a catch each time it holds a note: mi, | re# mi sol DO, | do ti do RE do ti | do mi sol TI;
/// then the same a step lower, as the answer, home to do.
const WAVES: [Bar; 8] = [
    (&[], 2, &[]),
    (&[Under(2), On(2), On(4)], 7, &[]),
    (&[On(7), On(6), On(7)], 8, &[On(7), On(6)]),
    (&[On(7), On(2), On(4)], 6, &[]),
    (&[], 1, &[]),
    (&[Under(1), On(1), On(4)], 6, &[]),
    (&[On(6), On(5), On(6)], 7, &[On(6), On(5)]),
    (&[On(6), On(1), On(4)], 7, &[]),
];

/// What is heard under the ice, in the manner of Saint-Saens' "Aquarium" (1886): a line that sinks step by step, in eighths.
const DEEP: [usize; 8] = [4, 3, 4, 2, 3, 2, 3, 1];

// ---------------------------------------------------------------------------------------------------------- the noises

fn samples(secs: f64) -> usize {
    (secs.max(0.002) * SRF) as usize
}

/// A seed from a time, so that two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (t.max(0.0) * 1000.0) as u64 % 9973
}

/// Where a place of the ring is heard.
fn pan_of(x: f64, z: f64) -> f64 {
    let side = (x - z) * std::f64::consts::FRAC_1_SQRT_2 / 2.9;
    if side.is_finite() {
        side.clamp(-1.0, 1.0) * WIDE
    } else {
        0.0
    }
}

/// [`synth::whoosh`], never too short for it.
fn whoosh(secs: f64, lo: f64, hi: f64, rise: bool, seed: u64) -> Vec<f64> {
    synth::whoosh(secs.clamp(0.03, 4.0), lo, hi, rise, seed)
}

/// A tone whose pitch goes from `from` to `to` Hz over `secs`, faded in over `rise` s and out over the last quarter.
fn slide_tone(from: f64, to: f64, secs: f64, rise: f64) -> Vec<f64> {
    let n = samples(secs);
    let mut ph = 0.0;
    (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += from * dmath::pow(to / from, u) / SRF;
            let t = i as f64 / SRF;
            dmath::sin(2.0 * PI * ph) * (t / rise).min(1.0) * ((1.0 - u) / 0.25).min(1.0)
        })
        .collect()
}

/// The tail: a wet slap (two flat hands, a few ms apart), the squelch after it, and the weight behind it. `fat` 0 to 1; the
/// orca's is `big`.
fn smack(fat: f64, big: f64, seed: u64) -> Vec<f64> {
    let n = samples(0.34 + 0.30 * (big - 1.0));
    let skin = synth::bp(&synth::noise(seed, n), 700.0 / big, 5200.0, FILTER_O);
    let wet = synth::bp(&synth::noise(seed + 1, n), 260.0 / big, 900.0, FILTER_O);
    let body = synth::thud(
        0.34 + 0.30 * (big - 1.0),
        (210.0 - 60.0 * fat) / big,
        (74.0 - 20.0 * fat) / big,
        seed + 2,
    );
    let hit = |t: f64, at: f64, dies: f64| if t < at { 0.0 } else { dmath::exp(-(t - at) / dies) };
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let slap = hit(t, 0.0, 0.009 * big) + 0.8 * hit(t, 0.011 * big, 0.022 * big);
            // the squelch comes and goes twice, slower when there is more of it
            let suck = dmath::sin(2.0 * PI * t * 13.0 / big).abs() * dmath::exp(-t / (0.055 * big));
            0.9 * skin[i] * slap + (0.5 + 0.5 * fat) * wet[i] * suck + 0.65 * body.get(i).copied().unwrap_or(0.0)
        })
        .collect()
}

/// Gulp: the throat closes and opens again; `big` 1 the seal's.
fn gulp(big: f64, seed: u64) -> Vec<f64> {
    let mut x = slide_tone(430.0 / big, 150.0 / big, 0.075 * big, 0.004);
    x.extend(vec![0.0; samples(0.012 * big)]);
    x.extend(
        slide_tone(170.0 / big, 330.0 / big, 0.085 * big, 0.006)
            .iter()
            .map(|v| 0.8 * v),
    );
    let n = x.len();
    let wet = synth::bp(&synth::noise(seed, n), 500.0 / big, 1600.0 / big, FILTER_O);
    x.iter().zip(&wet).map(|(v, w)| v + 0.5 * w * v.abs()).collect()
}

/// Something wet falls on the ice: a drop's rising blip and a slap.
fn plop(big: f64, seed: u64) -> Vec<f64> {
    let mut x = slide_tone(260.0 / big, 620.0 / big, 0.06 * big, 0.003);
    let flop = synth::thud(0.12 * big, 300.0 / big, 110.0 / big, seed);
    x.resize(flop.len().max(x.len()), 0.0);
    for (v, f) in x.iter_mut().zip(&flop) {
        *v = 0.7 * *v + 0.8 * f;
    }
    x
}

/// HIC!: a small voice that jumps up and is cut off.
fn hic() -> Vec<f64> {
    let n = samples(0.13);
    let mut ph = 0.0;
    let raw: Vec<f64> = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += (300.0 + 420.0 * u * u) / SRF;
            // a voice: a few partials, not a flute
            let s = |k: f64| dmath::sin(2.0 * PI * k * ph) / k;
            let env = (u / 0.08).min(1.0) * ((1.0 - u) / 0.05).min(1.0);
            (s(1.0) + s(2.0) + s(3.0) + s(4.0)) * env
        })
        .collect();
    synth::bp(&raw, 500.0, 2600.0, 2)
}

/// Ice (or paper) that cracks: ticks that come `more` and more often (or, backwards, fewer and fewer), over `secs`.
fn crackle(secs: f64, lo: f64, hi: f64, more: bool, seed: u64) -> Vec<f64> {
    let n = samples(secs);
    let hiss = synth::bp(&synth::noise(seed, n), lo, hi, FILTER_O);
    let dice = synth::noise(seed + 7, 400);
    let mut env = vec![0.0f64; n];
    for d in dice.as_chunks::<2>().0 {
        // (its two numbers are around 0: where the tick is, and how loud)
        let u = d[0].abs() / 2.2;
        if u >= 1.0 {
            continue;
        }
        let at = ((if more { 1.0 - u } else { u }) * n as f64) as usize;
        for (j, e) in env.iter_mut().skip(at).take(480).enumerate() {
            *e = e.max((0.25 + 0.4 * d[1].abs()).min(1.0) * dmath::exp(-(j as f64) / 70.0));
        }
    }
    hiss.iter().zip(&env).map(|(h, e)| h * e).collect()
}

/// A flap of paper: it swishes over for `secs` and lies down flat.
fn flap(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = whoosh(secs, 500.0, 2600.0, false, seed);
    let rustle = crackle(secs, 1800.0, 7000.0, true, seed + 3);
    for (v, r) in x.iter_mut().zip(&rustle) {
        *v += 0.35 * r;
    }
    let down = x.len();
    let pat = synth::thud(0.14, 190.0, 80.0, seed + 1);
    let slap = synth::bp(&synth::noise(seed + 2, samples(0.09)), 600.0, 4200.0, FILTER_O);
    x.resize(down + pat.len(), 0.0);
    for (i, v) in x[down..].iter_mut().enumerate() {
        let s = slap.get(i).map_or(0.0, |s| s * dmath::exp(-(i as f64) / SRF / 0.018));
        *v += 0.8 * pat[i] + 1.1 * s;
    }
    x
}

/// A steel post hit by a ball: partials that belong to no chord, over a knock.
fn clang(secs: f64, seed: u64) -> Vec<f64> {
    const PARTIALS: [(f64, f64); 6] = [
        (1.0, 1.0),
        (1.52, 0.7),
        (2.41, 0.6),
        (3.17, 0.45),
        (4.63, 0.3),
        (6.29, 0.2),
    ];
    let n = samples(secs);
    let knock = synth::thud(secs, 260.0, 96.0, seed);
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let ring: f64 = PARTIALS
                .iter()
                .map(|(r, a)| a * dmath::sin(2.0 * PI * 311.0 * r * t) * dmath::exp(-t * (3.0 + 2.2 * r) / secs))
                .sum();
            0.45 * ring * (t / 0.0008).min(1.0) + 0.9 * knock.get(i).copied().unwrap_or(0.0)
        })
        .collect()
}

/// Something under strain: a creak in fits and starts, `from` to `to` jerks a second, louder and louder.
fn creak(secs: f64, from: f64, to: f64, seed: u64) -> Vec<f64> {
    let n = samples(secs);
    let wood = synth::bp(&synth::noise(seed, n), 180.0, 900.0, 2);
    let mut ph = 0.0;
    (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += (from + (to - from) * u) / SRF;
            let jerk = dmath::exp(-6.0 * ph.rem_euclid(1.0));
            2.0 * wood[i] * jerk * (0.3 + 0.7 * u) * ((1.0 - u) / 0.04).min(1.0)
        })
        .collect()
}

/// Water thrown up: a rush that breaks and falls back, `big` 1 the orca's.
fn splash(big: f64, seed: u64) -> Vec<f64> {
    let n = samples(0.5 + 1.0 * big);
    let foam = synth::bp(&synth::noise(seed, n), 350.0, 5000.0, FILTER_O);
    let deep = synth::lp(&synth::noise(seed + 1, n), 260.0, FILTER_O);
    let dies = 0.12 + 0.24 * big;
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let up = (t / 0.012).min(1.0);
            (1.1 * foam[i] * dmath::exp(-t / dies) + 2.2 * deep[i] * dmath::exp(-t / (0.6 * dies))) * up
        })
        .collect()
}

// ------------------------------------------------------------------------------------------------------------- the pen

/// What the moves are written with: the fighter's strings, the shared effects, and the time after which nothing starts any more.
struct Pen<'a, 'c> {
    part: &'a HarpSound,
    ctx: &'a MusicCtx<'c>,
    mix: &'a mut Mix,
    /// Where its strings are heard.
    bus: String,
    beat: f64,
    until: f64,
}

impl Pen<'_, '_> {
    /// `t` on the sixteenth it is as good as on, else `t` itself.
    fn at(&self, t: f64) -> f64 {
        let q = self.ctx.q16(t);
        if (q - t).abs() < 0.03 { q } else { t }
    }

    /// Step `deg` of the scale over the chord at `t`, its root the first from `lo` up.
    fn step(&self, lo: i32, deg: usize, t: f64) -> Result<i32, MusicError> {
        let h = &self.ctx.harmony;
        let ch = h.chord_at(t);
        let r = h.root_above(ch, lo).map_err(bad)?;
        let scale = h.scale_notes(r, r + 30, Some(ch)).map_err(bad)?;
        Ok(scale.get(deg).copied().unwrap_or(r + 2 * deg as i32))
    }

    /// The tones of the chord at `t` from `lo` to `hi`.
    fn tones(&self, lo: i32, hi: i32, t: f64) -> Result<Vec<i32>, MusicError> {
        self.part.tones(self.ctx, self.ctx.harmony.chord_at(t), lo, hi)
    }

    /// The first tone of the chord at `t` that is over `m`.
    fn above(&self, m: i32, t: f64) -> Result<i32, MusicError> {
        Ok(self.tones(m + 1, m + 12, t)?[0])
    }

    /// A note of the tune: beside the written part's own note of the moment it gives way to the nearest tone of the chord.
    fn tuned(&self, s: Step, t: f64) -> Result<i32, MusicError> {
        let m = match s {
            On(deg) => self.step(TUNE, deg, t)?,
            Under(deg) => self.step(TUNE, deg, t)? - 1,
        };
        let written = self.ctx.written_at(self.part.name(self.ctx), t);
        if written.is_some_and(|w| matches!((m - w).rem_euclid(12), 1 | 11)) {
            let near = self.tones(m - 6, m + 6, t)?;
            return Ok(near.into_iter().min_by_key(|n| (n - m).abs()).unwrap_or(m));
        }
        Ok(m)
    }

    /// `play` on its strings at `t`, at most `ring` seconds of it.
    fn string(&mut self, play: &Play, t: f64, ring: f64, gain: f64, pan: f64) -> Played {
        if t > self.until || t < 0.0 {
            return Ok(());
        }
        let ctx = self.ctx;
        // (a move that is broken off lays its hand on the strings)
        let cap = round_nd(ring.min(self.until + DAMP - t).max(0.06), 2);
        let mut x = ctx.note_played(&ctx.cfg[self.part.k].pp, play, cap)?.to_vec();
        let (n, out) = (x.len(), samples(0.05));
        for (i, v) in x.iter_mut().rev().take(out).enumerate() {
            *v *= i as f64 / out.min(n) as f64;
        }
        let (sig, g, _) = self.part.tone(ctx, &x, t, 1.0)?;
        let soft = ctx.soften(self.part.name(ctx), play.midi.round() as i32);
        self.mix.place(&self.bus, &Sig::Mono(sig), t, gain * g * soft, pan);
        Ok(())
    }

    /// One string plucked and let ring.
    fn pluck(&mut self, m: i32, vel: f64, t: f64, gain: f64, pan: f64) -> Played {
        self.string(&Play::plain(f64::from(m), 0.3, vel), t, 1.1, gain, pan)
    }

    /// One string plucked near the board: thin and hard.
    fn hard(&mut self, m: i32, vel: f64, t: f64, gain: f64, pan: f64) -> Played {
        let play = Play {
            position: Some(0.09),
            accent: 0.6,
            ..Play::plain(f64::from(m), 0.3, vel)
        };
        self.string(&play, t, 1.3, gain, pan)
    }

    /// One string plucked and stopped by the hand.
    fn dead(&mut self, m: i32, vel: f64, t: f64, gain: f64, pan: f64) -> Played {
        let play = Play {
            mute: Mute::Muted,
            ..Play::plain(f64::from(m), 0.12, vel)
        };
        self.string(&play, t, 0.4, gain, pan)
    }

    /// The harmonic that sounds `m`: *tink*.
    fn tink(&mut self, m: i32, vel: f64, t: f64, gain: f64, pan: f64) -> Played {
        // (Classic's harp has no harmonics: it plucks the note itself. A harmonic is softer than a plucked note.)
        if !self.ctx.composed_on() {
            return self.string(&Play::plain(f64::from(m), 0.4, vel), t, 1.5, gain, pan);
        }
        let play = Play {
            technique: Technique::Harmonic(2),
            ..Play::plain(f64::from(m - 12), 0.4, vel)
        };
        self.string(&play, t, 1.5, 1.4 * gain, pan)
    }

    /// One string pulled from `m` to `to` while it rings.
    #[allow(clippy::too_many_arguments)]
    fn pulled(&mut self, m: i32, to: i32, over: f64, vel: f64, t: f64, gain: f64, pan: f64) -> Played {
        let play = Play {
            bend: Some(Bend {
                cents: 100.0 * f64::from(to - m),
                at: 0.02,
                over: over.max(0.03),
            }),
            ..Play::plain(f64::from(m), 0.3, vel)
        };
        self.string(&play, t, over + 0.5, gain, pan)
    }

    /// The thickest string let go: TWANG. It starts sharp and settles, buzzes against the board, and rings.
    fn twang(&mut self, t: f64, w: f64, pan: f64) -> Played {
        let low = self.step(THICK, 0, t)?;
        for (m, g) in [(low, 0.62), (low + 12, 0.40), (low + 19, 0.22)] {
            let play = Play {
                position: Some(0.12),
                accent: 1.0,
                bend: Some(Bend {
                    cents: -60.0,
                    at: 0.0,
                    over: 0.16,
                }),
                ..Play::plain(f64::from(m), 0.5, 1.0)
            };
            self.string(&play, t, 1.4, g * w, 0.5 * pan)?;
        }
        self.fx(bend(&snap(f64::from(low + 24), 1.0), -2.0, 0.0, 0.3)?, t, 0.16 * w, pan);
        self.fx(synth::thud(0.26, 150.0, 58.0, seed_at(t)), t, 0.34 * w, pan);
        Ok(())
    }

    /// The strings in `ms` one after the other, the last one `secs` after the first, from `from` to `to` across the picture.
    #[allow(clippy::too_many_arguments)]
    fn sweep(&mut self, ms: &[i32], t: f64, secs: f64, vel: (f64, f64), gain: f64, from: f64, to: f64) -> Played {
        let last = ms.len().saturating_sub(1).max(1) as f64;
        for (j, &m) in ms.iter().enumerate() {
            let u = j as f64 / last;
            let v = vel.0 + (vel.1 - vel.0) * u;
            self.string(
                &Play::plain(f64::from(m), 0.2, v),
                t + secs * u,
                0.9,
                gain,
                from + (to - from) * u,
            )?;
        }
        Ok(())
    }

    /// A noise on the shared bus.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        if t <= self.until && t >= 0.0 {
            self.mix.place("fx", &Sig::Mono(x), t, gain, pan);
        }
    }

    /// A noise that lasts: it is let down when the move is broken off.
    fn long(&mut self, mut x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        let left = ((self.until + 0.05 - t).max(0.0) * SRF) as usize;
        if left < x.len() {
            x.truncate(left);
            let out = samples(0.05);
            for (i, v) in x.iter_mut().rev().take(out).enumerate() {
                *v *= i as f64 / out as f64;
            }
        }
        self.fx(x, t, gain, pan);
    }
}

// ----------------------------------------------------------------------------------------------------------- the moves

/// Every note and noise of the second form, from the fight's events.
pub(super) fn play(part: &HarpSound, ctx: &MusicCtx, mix: &mut Mix) -> Played {
    let mine = part.mine(ctx);
    let whole = ctx.show.t_ko;
    let mut pen = Pen {
        part,
        ctx,
        mix,
        bus: part.bus(ctx),
        beat: ctx.show.grid.beat,
        until: whole,
    };
    let (mut fish, mut bar) = (0, 0);
    // (a HIC! before a catch: no quick notes lead to it)
    let mut hiccup = false;
    for (i, e) in mine.iter().enumerate() {
        let rest = &mine[i + 1..];
        let ends = |kinds: &[&str]| {
            rest.iter()
                .find(|n| kinds.contains(&n.kind.as_str()))
                .map_or(whole, |n| (n.t + 0.012).min(whole))
        };
        let t = pen.at(e.t);
        match e.kind.as_str() {
            "hp_slide" | "hp_toss" | "hp_slap" | "hp_fly" | "hp_tink" | "hp_hic" | "hp_bow" => {
                pen.until = ends(&["hp_stop", "hpb_bend", "hpc_start", "hpd_start"]);
                match e.kind.as_str() {
                    "hp_slide" => slide(&mut pen, e, fish)?,
                    "hp_toss" => toss(&mut pen, e)?,
                    "hp_slap" => {
                        fish = e.i(9);
                        slap(&mut pen, e, t)?;
                    }
                    "hp_fly" => fly(&mut pen, e),
                    "hp_tink" => {
                        fish = e.i(4);
                        catch(&mut pen, WAVES[bar % WAVES.len()], e.i(3), fish, t, hiccup)?;
                        (bar, hiccup) = (bar + 1, false);
                    }
                    "hp_hic" => {
                        fish = e.i(4);
                        hic_up(&mut pen, e, t)?;
                        // it has lost its place in the tune, too
                        (bar, hiccup) = (0, true);
                    }
                    _ => bow(&mut pen, e)?,
                }
            }
            "hp_fish" => fed(&mut pen, e, rest),
            "hpb_bend" => {
                pen.until = ends(&["hpb_end"]);
                strings(&mut pen, e, rest)?;
            }
            "hpc_start" => {
                pen.until = ends(&["hpc_end"]);
                sealed(&mut pen, e, rest)?;
            }
            "hpd_start" => {
                pen.until = ends(&["hpd_end"]);
                orca(&mut pen, e, rest)?;
                fish = 4;
            }
            _ => {}
        }
        pen.until = whole;
    }
    Ok(())
}

/// How fat `fish` in its belly make it, 0 to 1.
fn fat(fish: i64) -> f64 {
    fish.clamp(0, 8) as f64 / 8.0
}

/// It slides: up the strings of its back, one by one, over the ice. A fat one has low strings under them.
fn slide(pen: &mut Pen, e: &Event, fish: i64) -> Played {
    let (t0, t1) = (pen.at(e.f(3)), e.f(4));
    let secs = (t1 - t0).clamp(0.1, 4.0 * pen.beat);
    let (from, to) = (pan_of(e.f(5), e.f(6)), pan_of(e.f(7), e.f(8)));
    let ch = pen.ctx.harmony.chord_at(t0).to_string();
    let ms = pen.ctx.harmony.scale_notes(SWEEP.0, SWEEP.1, Some(&ch)).map_err(bad)?;
    // (the last string is out of the way before the toss is heard)
    pen.sweep(&ms, t0, (0.55 * secs).min(0.94 * pen.beat), (0.45, 0.8), 0.13, from, to)?;
    for j in 0..(fish.clamp(0, 8) + 1) / 2 {
        let m = pen.step(MIDDLE - 12, [0, 4, 7, 4][j as usize % 4], t0)?;
        pen.pluck(m, 0.6, t0 + 0.25 * pen.beat * j as f64, 0.16, from)?;
    }
    let seed = seed_at(t0);
    pen.long(whoosh(secs, 900.0, 3400.0, true, seed), t0, 0.10, 0.5 * (from + to));
    pen.long(crackle(secs, 2500.0, 8000.0, false, seed + 1), t0, 0.05, to);
    Ok(())
}

/// A jerk of the head, and its ball is up: a string pulled up to the next.
fn toss(pen: &mut Pen, e: &Event) -> Played {
    let t = pen.at(e.f(3));
    // (in the rally the catch before it is on the same beat: only the air)
    if e.i(5) == 0 {
        let m = pen.step(TUNE, 0, t)?;
        let to = pen.above(m, t)?;
        pen.pulled(m, to, 0.4 * pen.beat, 0.75, t, 0.22, 0.0)?;
    }
    pen.fx(whoosh(0.22, 500.0, 1700.0, true, seed_at(t)), t, 0.09, 0.0);
    Ok(())
}

/// The tail comes round.
fn slap(pen: &mut Pen, e: &Event, t: f64) -> Played {
    let (pan, fat, seed) = (pan_of(e.f(3), e.f(4)), fat(e.i(9)), seed_at(t));
    // it is heard to come
    pen.fx(whoosh(0.16, 400.0, 1500.0, true, seed + 5), t - 0.15, 0.12, pan);
    if e.i(7) == 0 {
        // the bare canvas
        pen.fx(smack(0.0, 1.0, seed), t, 0.24, pan);
        return pen.dead(pen.step(MIDDLE, 1, t)?, 0.6, t, 0.2, pan);
    }
    pen.fx(smack(fat, 1.0 + 0.25 * fat, seed), t, 0.62 + 0.16 * fat, pan);
    let low = pen.step(THICK, 0, t)?;
    pen.dead(low + 12, 1.0, t, 0.34, pan)?;
    if fat >= 0.5 {
        pen.dead(low, 1.0, t, 0.40, pan)?;
    }
    Ok(())
}

/// The enemy into the ropes, and back down the ice.
fn fly(pen: &mut Pen, e: &Event) {
    let (t0, t1) = (e.f(7), e.f(8));
    let secs = (t1 - t0).clamp(0.05, 4.0 * pen.beat);
    let (from, to, seed) = (pan_of(e.f(3), e.f(4)), pan_of(e.f(5), e.f(6)), seed_at(t0));
    if e.i(9) == 0 {
        pen.long(whoosh(secs, 500.0, 1900.0, true, seed), t0, 0.16, from);
        // the ropes give, and throw
        pen.fx(synth::thud(0.22, 170.0, 70.0, seed + 1), t0 + secs, 0.24, to);
        pen.fx(creak(0.16, 90.0, 40.0, seed + 2), t0 + secs, 0.10, to);
    } else {
        pen.long(whoosh(secs, 900.0, 3000.0, false, seed), t0, 0.13, 0.5 * (from + to));
        pen.long(crackle(secs, 2500.0, 8000.0, true, seed + 1), t0, 0.05, to);
    }
}

/// The ball is back on its nose: the tune's next strong note, `how` well.
fn catch(pen: &mut Pen, (before, note, after): Bar, how: i64, fish: i64, t: f64, hiccup: bool) -> Played {
    // the written part has the tune of the fight: this one stays behind it, all but the catch
    let back = if pen.ctx.writes(pen.part.name(pen.ctx)) {
        0.65
    } else {
        1.0
    };
    let quick = 0.25 * pen.beat;
    if !hiccup {
        for (j, &s) in before.iter().enumerate() {
            let tj = t - quick * (before.len() - j) as f64;
            let m = pen.tuned(s, tj)?;
            pen.pluck(m, 0.7 + 0.05 * j as f64, tj, 0.22 * back, 0.1)?;
        }
    }
    let m = pen.tuned(On(note), t)?;
    // up the ladder: more and more of the chord rolled under the note
    let roll = if how == 5 { 0 } else { how.clamp(0, 4) as usize };
    let under = pen.tones(m - 17, m - 1, t)?;
    for (j, &n) in under.iter().rev().take(roll).rev().enumerate() {
        pen.pluck(n, 0.7, t - 0.028 * (roll - j) as f64, 0.17, -0.1)?;
    }
    pen.tink(m, 0.95, t, 0.44, 0.05)?;
    // the glass itself
    pen.fx(synth::chime(f64::from(m + 12), 0.35), t, 0.045, 0.05);
    if fish >= 4 {
        pen.pluck(pen.step(MIDDLE - 12, 0, t)?, 0.6, t, 0.22, 0.0)?;
    }
    if how == 1 {
        // it claps: ARF!
        pen.fx(synth::clap(), t + 0.5 * quick, 0.10, 0.0);
    }
    if how == 3 {
        // on the tail first, then over the back
        pen.tink(pen.above(m - 13, t)?, 0.7, t - quick, 0.24, -0.15)?;
    }
    for (j, &s) in after.iter().enumerate() {
        let tj = t + quick * (2 + j) as f64;
        let m = pen.tuned(s, tj)?;
        pen.pluck(m, 0.6, tj, 0.18 * back, 0.1)?;
    }
    Ok(())
}

/// The ball bonks off its head, a fish pops out, and it shuffles after the ball.
fn hic_up(pen: &mut Pen, e: &Event, t: f64) -> Played {
    pen.fx(synth::thud(0.07, 820.0, 380.0, 31), t, 0.30, 0.0);
    pen.fx(synth::chime(80.0, 0.12), t, 0.05, 0.0);
    pen.fx(hic(), t + 0.09, 0.30, 0.0);
    // the wrong string, stopped
    let m = pen.step(TUNE, 0, t)?;
    pen.dead(m - 1, 0.8, t + 0.09, 0.22, 0.0)?;
    let end = e.f(3).min(t + 2.0 * pen.beat);
    let steps = ((end - t - 0.2) / 0.07).clamp(0.0, 12.0) as usize;
    for j in 0..steps {
        pen.fx(
            synth::thud(0.05, 340.0, 170.0, 40 + j as u64),
            t + 0.2 + 0.07 * j as f64,
            0.07,
            0.0,
        );
    }
    Ok(())
}

/// A bow to the stands: the chord rolled up, ta-daa, and down again as it bends.
fn bow(pen: &mut Pen, e: &Event) -> Played {
    let t = pen.at(e.f(3));
    let half = 0.5 * pen.beat;
    let ms = pen.tones(MIDDLE, 76, t)?;
    let top = ms.len().saturating_sub(4);
    pen.sweep(&ms[top..], t, 0.05, (0.8, 0.9), 0.20, -0.1, 0.1)?;
    pen.sweep(&ms, t + half, 0.14, (0.75, 1.0), 0.20, -0.2, 0.2)?;
    let down: Vec<i32> = ms.iter().rev().copied().take(5).collect();
    let secs = (e.f(4) - t - 2.2 * half).clamp(0.1, 2.0 * pen.beat);
    pen.sweep(&down, t + 2.2 * half, secs, (0.6, 0.35), 0.13, 0.1, -0.1)
}

/// A fish: it is thrown and it is eaten; and when the stands throw everything they have, that rains.
fn fed(pen: &mut Pen, e: &Event, rest: &[&Event]) {
    let (t0, t1, after) = (e.f(3), e.f(4), e.i(5));
    let seed = seed_at(t0);
    // the end of an ORCA-STRA
    if rest
        .iter()
        .find(|n| n.kind != "hp_pose")
        .is_some_and(|n| n.kind == "hpd_end")
    {
        for j in 0..7 {
            let t = t0 + 0.13 * pen.beat * j as f64;
            pen.fx(plop(1.0, seed + j), t, 0.20, 0.35 * dmath::sin(2.4 * j as f64));
        }
        pen.fx(gulp(1.25, seed), t1, 0.24, 0.0);
        return;
    }
    pen.fx(whoosh(0.2, 700.0, 1600.0, false, seed), t0, 0.05, 0.3);
    pen.fx(gulp(1.0 + 0.35 * fat(after), seed + 1), t1, 0.21, 0.0);
}

/// The end of a scene: its events before `kind`.
fn before<'a, 'e>(rest: &'a [&'e Event], kind: &str) -> &'a [&'e Event] {
    let end = rest.iter().position(|n| n.kind == kind).unwrap_or(rest.len());
    &rest[..end]
}

/// HARP SEAL.
fn strings(pen: &mut Pen, start: &Event, rest: &[&Event]) -> Played {
    let t0 = pen.at(start.f(3));
    let beat = pen.beat;
    let seed = seed_at(t0);
    // it bends: a slack string is wound up to its note
    let low = pen.step(THICK, 0, t0)?;
    pen.pulled(low, low + 5, 0.8 * beat, 0.7, t0, 0.42, 0.0)?;
    pen.long(creak(0.85 * beat, 12.0, 34.0, seed), t0, 0.16, 0.0);
    // five strings snap in, from the nose to the tail
    for (j, deg) in [0, 4, 7, 9, 11].into_iter().enumerate() {
        let t = t0 + beat + 0.05 * j as f64;
        let m = pen.step(THICK, deg, t0 + beat)?;
        let pan = -0.2 + 0.1 * j as f64;
        pen.hard(m, 0.95, t, 0.32, pan)?;
        pen.fx(snap(f64::from(m + 12), 1.0), t, 0.10, pan);
    }
    for e in before(rest, "hpb_end") {
        let t = pen.at(e.t);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "hpb_scoop" => {
                let secs = (e.f(8) - e.f(7)).clamp(0.05, 2.0 * beat);
                let (from, to) = (pan_of(e.f(3), e.f(4)), pan_of(e.f(5), e.f(6)));
                pen.long(
                    whoosh(secs + 0.1, 700.0, 2600.0, true, seed),
                    t,
                    0.22,
                    0.5 * (from + to),
                );
            }
            "hpb_catch" => {
                let pan = pan_of(e.f(4), e.f(5));
                if e.i(3) == 1 {
                    // into the strings: all of them at once
                    let ms = pen.tones(MIDDLE - 5, 67, t)?;
                    pen.sweep(&ms, t, 0.09, (0.9, 0.7), 0.17, pan, pan)?;
                    pen.fx(synth::thud(0.16, 240.0, 95.0, seed), t, 0.34, pan);
                    let secs = (e.f(8) - t).clamp(0.05, 2.0 * beat);
                    pen.long(whoosh(secs, 800.0, 2400.0, false, seed + 1), t + 0.05, 0.12, 0.6 * pan);
                } else {
                    pen.dead(pen.step(MIDDLE, 1, t)?, 0.7, t, 0.24, pan)?;
                }
            }
            "hpb_pluck" => {
                let deg = if e.i(3) == 0 { 0 } else { 4 };
                let m = pen.step(MIDDLE - 5, deg, t)?;
                pen.hard(m, 1.0, t, 0.42, 0.0)?;
                // the one in the strings rattles
                for j in 0..5 {
                    let tj = t + 0.03 + 0.032 * j as f64;
                    pen.fx(
                        synth::thud(0.03, 700.0, 420.0, seed + j),
                        tj,
                        0.10 - 0.015 * j as f64,
                        0.1,
                    );
                }
            }
            "hpb_twang" => {
                let (from, to) = (pan_of(e.f(4), e.f(5)), pan_of(e.f(6), e.f(7)));
                if e.i(3) >= 2 {
                    // nobody in it: a slack string
                    let m = pen.step(THICK, 0, t)? + 12;
                    pen.pulled(m, m - 7, 0.5, 0.8, t, 0.44, 0.0)?;
                    pen.fx(creak(0.4, 40.0, 14.0, seed), t, 0.10, 0.0);
                } else {
                    pen.twang(t, 1.0, from)?;
                    let secs = (e.f(8) - t).clamp(0.05, 2.0 * beat);
                    pen.long(
                        whoosh(secs, 600.0, 2600.0, true, seed + 1),
                        t + 0.02,
                        0.24,
                        0.5 * (from + to),
                    );
                }
            }
            "hpb_post" => {
                let pan = pan_of(e.f(4), e.f(5));
                let last = e.i(3) >= 2;
                let (secs, g) = if last { (1.1, 0.44) } else { (0.6, 0.38) };
                pen.fx(clang(secs, seed), t, g, pan);
                if last {
                    pen.fx(synth::thud(0.4, 110.0, 42.0, seed + 1), t, 0.42, pan);
                    pen.fx(synth::crash(0.7), t, 0.10, pan);
                }
            }
            "hpb_past" => {
                // over nothing, right past its nose
                let secs = (e.f(7) - t).clamp(0.05, 3.0 * beat);
                pen.long(whoosh(secs, 400.0, 2200.0, true, seed), t, 0.26, 0.0);
            }
            _ => {}
        }
    }
    Ok(())
}

/// SEALED: when a flap that comes over lies flat, in beats; when the wax drops, the seal jumps, the letter is twanged off; when it
/// is heard coming back; and when the floor falls open (after `letter.rs`, the picture).
const FLAT: f64 = 0.72;
const WAX: f64 = 6.2;
const JUMPS: f64 = 6.4;
const AWAY: f64 = 8.5;
const BACK: f64 = 10.3;
const OPENS: f64 = 11.75;

/// SEALED.
fn sealed(pen: &mut Pen, start: &Event, rest: &[&Event]) -> Played {
    let t0 = pen.at(start.f(3));
    let beat = pen.beat;
    let on = |b: f64| t0 + b * beat;
    let spot = pan_of(start.f(4), start.f(5));
    let seed = seed_at(t0);
    // to the corner, and the tail on the canvas: all four corners twitch
    let ms = pen.tones(MIDDLE, 74, t0)?;
    pen.sweep(&ms, t0, 0.8 * beat, (0.5, 0.8), 0.13, 0.0, spot)?;
    pen.long(whoosh(0.9 * beat, 800.0, 2800.0, true, seed), t0, 0.12, 0.5 * spot);
    pen.fx(smack(0.6, 1.2, seed + 1), on(1.0), 0.50, spot);
    pen.dead(pen.step(THICK, 0, on(1.0))?, 1.0, on(1.0), 0.42, spot)?;
    for (j, pan) in [-0.5, 0.5, 0.1, -0.1].into_iter().enumerate() {
        let x = crackle(0.09, 1500.0, 6000.0, false, seed + 10 + j as u64);
        pen.fx(x, on(1.12) + 0.05 * j as f64, 0.12, pan);
    }
    // left, right, bottom, top: each lower
    for (j, (deg, pan)) in [(7, -0.5), (4, 0.5), (2, 0.0), (0, 0.0)].into_iter().enumerate() {
        let t = on(2.0 + j as f64);
        pen.fx(
            flap(FLAT * beat, seed + 20 + 5 * j as u64),
            t,
            0.34 + 0.03 * j as f64,
            pan,
        );
        let m = pen.step(MIDDLE - 5, deg, t)?;
        pen.pluck(m, 0.8, t, 0.30, 0.6 * pan)?;
        pen.dead(m - 12, 0.9, t + FLAT * beat, 0.34, 0.6 * pan)?;
    }
    // a drop of golden wax: *blop*, and a string that glows after it; and it jumps
    pen.fx(plop(1.7, seed + 50), on(WAX), 0.42, 0.0);
    pen.tink(pen.step(MIDDLE, 4, on(WAX))?, 0.8, on(WAX), 0.30, 0.0)?;
    let jump = whoosh((7.0 - JUMPS) * beat, 300.0, 1300.0, true, seed + 51);
    pen.long(jump, on(JUMPS), 0.16, 0.5 * spot);
    let has = before(rest, "hpc_end")
        .iter()
        .any(|n| n.kind == "hpc_in" && n.i(3) == 1);
    for e in before(rest, "hpc_end") {
        let t = pen.at(e.t);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "hpc_in" if e.i(3) == 1 => {
                // somebody runs about in the envelope
                for (j, b) in [5.85, 6.0, 6.2, 6.35, 6.55, 6.7].into_iter().enumerate() {
                    let pan = 0.35 * dmath::sin(2.1 * j as f64);
                    pen.fx(
                        synth::thud(0.07, 210.0, 105.0, seed + j as u64),
                        on(b).max(t),
                        0.16,
                        pan,
                    );
                }
            }
            "hpc_splat" => {
                pen.fx(smack(1.0, 1.7, seed), t, 0.85, 0.0);
                pen.fx(synth::thud(0.5, 95.0, 36.0, seed + 1), t, 0.45, 0.0);
                for (m, g) in [(0, 0.44), (4, 0.30), (7, 0.30)] {
                    pen.hard(pen.step(THICK, m, t)?, 1.0, t, g, 0.0)?;
                }
                // it slides off, and in the wax is a harp
                for (j, deg) in [0, 2, 4, 7].into_iter().enumerate() {
                    let tj = t + (0.55 + 0.12 * j as f64) * beat;
                    pen.tink(pen.step(TUNE, deg, t)?, 0.7, tj, 0.26, 0.0)?;
                }
                if has {
                    let away = on(AWAY);
                    pen.long(creak(0.5 * beat, 20.0, 60.0, seed + 2), away - 0.5 * beat, 0.14, 0.0);
                    pen.twang(away, 0.9, 0.0)?;
                    pen.long(whoosh(1.0 * beat, 500.0, 3200.0, true, seed + 3), away, 0.34, 0.2);
                }
            }
            "hpc_burst" => {
                let whole = e.i(7) == 1;
                let (w, way) = (if whole { 1.0 } else { 0.6 }, pan_of(3.0 * e.f(5), 3.0 * e.f(6)));
                pen.fx(crackle(0.45, 900.0, 7000.0, false, seed), t, 0.55 * w, 0.0);
                pen.fx(synth::thud(0.5, 130.0, 40.0, seed + 1), t, 0.72 * w, 0.0);
                pen.fx(synth::crash(0.9), t, 0.24 * w, 0.0);
                pen.fx(whoosh(0.35, 700.0, 2600.0, false, seed + 2), t + 0.03, 0.22 * w, way);
                let mut ms = pen.tones(THICK, 72, t)?;
                ms.truncate(9);
                pen.sweep(&ms, t, 0.07, (1.0, 0.9), 0.24 * w, -0.2, 0.2)?;
                if whole {
                    // the floor falls open again, four corners
                    for (j, pan) in [0.0, 0.1, 0.5, -0.5].into_iter().enumerate() {
                        let x = flap(0.16, seed + 30 + 5 * j as u64);
                        pen.fx(x, on(OPENS) + 0.09 * j as f64 * beat, 0.16, pan);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// ORCA-STRA: when the fin sets out, stops, and cuts its straight line; when the fish are in the orca (after `orca.rs`, the
/// picture); the taps; when it tosses the enemy.
const FIN: f64 = 1.0;
const STOPS: f64 = 4.0;
const BITE: f64 = 7.0;
const POINTS: f64 = 8.0;
const LINE: f64 = 8.15;
const TAPS: [f64; 2] = [11.0, 12.0];
const TOSS: f64 = 13.0;

/// When fish `i` of `n` leaves the seal's mouth, in beats, and how long it falls (as the picture has it).
fn coughed(i: usize, n: usize) -> f64 {
    5.05 + 1.5 * i as f64 / n.max(1) as f64
}
const FALLS: f64 = 0.4;

/// ORCA-STRA.
fn orca(pen: &mut Pen, start: &Event, rest: &[&Event]) -> Played {
    let t0 = pen.at(start.f(3));
    let beat = pen.beat;
    let on = |b: f64| t0 + b * beat;
    let me = pan_of(start.f(4), start.f(5));
    let seed = seed_at(t0);
    let scene = before(rest, "hpd_end");
    // the ice runs out over the ring
    pen.long(crackle(1.1 * beat, 2200.0, 8000.0, false, seed), t0, 0.26, 0.0);
    pen.long(whoosh(1.0 * beat, 1200.0, 3600.0, false, seed + 1), t0, 0.08, 0.0);
    let ice = pen.tones(MIDDLE, 72, t0)?;
    let ice: Vec<i32> = ice.into_iter().rev().collect();
    pen.sweep(&ice, t0, 0.9 * beat, (0.6, 0.3), 0.13, 0.3, -0.3)?;
    // the fin goes round: one string, low, and the water after it; it stops, and there is nothing
    for (j, deg) in DEEP.into_iter().enumerate() {
        let b = FIN + 0.5 * j as f64;
        if b >= STOPS - 0.1 {
            break;
        }
        let u = j as f64 / 6.0;
        let round = me + 0.35 * dmath::sin(2.0 * PI * u);
        let play = Play {
            technique: Technique::Thumb,
            ..Play::plain(f64::from(pen.step(THICK, deg, on(b))?), 0.5, 0.6 + 0.35 * u)
        };
        pen.string(&play, on(b), (on(STOPS) - on(b)).min(1.1), 0.46 + 0.14 * u, round)?;
    }
    pen.long(
        whoosh((STOPS - FIN) * beat, 260.0, 800.0, true, seed + 2),
        on(FIN),
        0.22,
        me,
    );
    // everything it has eaten, on the ice, down the strings
    let fish = start.i(6).clamp(1, 8) as usize;
    for i in 0..fish {
        let b = coughed(i, fish);
        let pan = me + 0.1;
        pen.fx(gulp(0.8, seed + 30 + i as u64), on(b) - 0.05, 0.16, me);
        pen.fx(plop(1.0, seed + 40 + i as u64), on(b + FALLS), 0.34, pan);
        let m = pen.step(MIDDLE, 7 - i.min(7), on(b))?;
        pen.dead(m, 0.8, on(b + FALLS), 0.26, pan)?;
    }
    // one bite, and it is gone
    pen.fx(splash(0.35, seed + 3), on(BITE), 0.30, me);
    pen.fx(gulp(2.4, seed + 4), on(BITE + 0.5), 0.70, me);
    pen.dead(pen.step(THICK, 0, on(BITE))?, 1.0, on(BITE + 0.5), 0.5, me)?;
    // that one!
    pen.hard(pen.step(MIDDLE, 4, on(POINTS))?, 0.9, on(POINTS), 0.36, me)?;
    let hole = scene.iter().find(|n| n.kind == "hpd_hole");
    let there = hole.map_or(me, |h| pan_of(h.f(3), h.f(4)));
    pen.long(
        whoosh((9.0 - LINE) * beat, 300.0, 1500.0, true, seed + 5),
        on(LINE),
        0.30,
        0.5 * (me + there),
    );
    for (j, deg) in DEEP.into_iter().take(4).enumerate() {
        let t = on(LINE + 0.1 + 0.2 * j as f64);
        for (lo, g) in [(THICK, 0.40), (MIDDLE, 0.24)] {
            pen.pluck(
                pen.step(lo, deg, t)?,
                0.7 + 0.07 * j as f64,
                t,
                g,
                me + (there - me) * j as f64 / 3.0,
            )?;
        }
    }
    for e in scene {
        let t = pen.at(e.t);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "hpd_hole" => {
                // the ice bulges, groans, and cracks
                let t = pen.at(e.f(5));
                pen.long(creak(0.95 * beat, 8.0, 46.0, seed), t, 0.34, there);
                pen.long(crackle(0.95 * beat, 1200.0, 7000.0, true, seed + 1), t, 0.42, there);
                for (dt, g) in [(0.0, 0.34), (0.5, 0.40), (0.8, 0.5)] {
                    pen.fx(synth::thud(0.09, 900.0, 240.0, seed + 2), t + dt * beat, g, there);
                }
                // a low string rolled from nothing
                let low = pen.step(THICK, 0, t)?;
                for j in 0..8 {
                    let u = j as f64 / 8.0;
                    pen.pluck(low + 12 * (j % 2), 0.4 + 0.6 * u, t + u * beat, 0.16 + 0.22 * u, there)?;
                }
            }
            "hpd_breach" => {
                let has = e.i(5) == 1;
                let w = if has { 1.0 } else { 0.75 };
                pen.fx(splash(1.0, seed), t, 0.60 * w, there);
                pen.fx(synth::thud(0.7, 105.0, 30.0, seed + 1), t, 0.70 * w, 0.5 * there);
                pen.fx(synth::thud(0.16, 420.0, 130.0, seed + 2), t, 0.34 * w, there);
                pen.fx(synth::crash(1.4), t, 0.24 * w, there);
                // every string it has
                let ch = pen.ctx.harmony.chord_at(t).to_string();
                let all = pen.ctx.harmony.scale_notes(THICK, 84, Some(&ch)).map_err(bad)?;
                pen.sweep(&all, t, 0.85 * beat, (1.0, 0.7), 0.20, -0.4, 0.4)?;
                for (deg, g) in [(0, 0.60), (4, 0.42), (7, 0.42), (9, 0.30)] {
                    pen.hard(pen.step(THICK, deg, t)?, 1.0, t, g, 0.0)?;
                }
                if has {
                    // two noses, two balls: the big one's tink, and the little one's
                    for (j, b) in TAPS.into_iter().enumerate() {
                        let t = on(b);
                        let deg = [4, 7][j];
                        pen.tink(pen.step(THICK, deg, t)?, 1.0, t, 0.62, there)?;
                        pen.fx(synth::thud(0.2, 230.0, 110.0, seed + 10 + j as u64), t, 0.34, there);
                        pen.tink(pen.step(TUNE, deg, t)?, 0.7, t + 0.25 * beat, 0.30, me)?;
                    }
                    let (m, t) = (pen.step(MIDDLE - 5, 0, on(TOSS))?, on(TOSS));
                    pen.pulled(m, pen.above(m, t)?, 0.4 * beat, 0.9, t, 0.40, there)?;
                    pen.fx(whoosh(0.5 * beat, 300.0, 1500.0, true, seed + 13), t, 0.22, there);
                    pen.fx(splash(0.4, seed + 14), t + 0.35 * beat, 0.26, there);
                }
            }
            "hpd_tail" => {
                // the seal's own slap, grown up
                let (from, to) = (pan_of(e.f(3), e.f(4)), pan_of(e.f(5), e.f(6)));
                pen.fx(whoosh(0.3, 160.0, 900.0, true, seed + 4), t - 0.28, 0.30, from);
                pen.fx(smack(1.0, 2.2, seed), t, 0.82, from);
                pen.fx(synth::thud(0.7, 88.0, 28.0, seed + 1), t, 0.46, 0.5 * from);
                pen.fx(splash(0.5, seed + 2), t + 0.02, 0.30, from);
                let low = pen.step(THICK, 0, t)?;
                pen.dead(low, 1.0, t, 0.60, from)?;
                pen.hard(low + 12, 1.0, t, 0.44, from)?;
                let secs = (e.f(7) - t).clamp(0.05, 2.0 * beat);
                pen.fx(synth::thud(0.3, 150.0, 60.0, seed + 3), t + secs, 0.36, to);
                // and the wave it leaves goes over the ropes, down the strings
                let wave = t + beat;
                pen.long(splash(0.8, seed + 5), wave, 0.34, -0.2);
                let down: Vec<i32> = pen.tones(MIDDLE - 5, 74, wave)?.into_iter().rev().collect();
                pen.sweep(&down, wave, 0.6 * beat, (0.7, 0.5), 0.15, 0.3, -0.3)?;
            }
            _ => {}
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------ the silences, the end

/// How loud the band is at some times: (when, gain), a straight line from each to the next; before the first and after the last it
/// is as it was.
type Hush = Vec<(f64, f64)>;

/// The gain `hush` has at `t`.
fn gain_at(hush: &Hush, t: f64) -> f64 {
    let i = hush.partition_point(|p| p.0 <= t);
    if i == 0 || i == hush.len() {
        return 1.0;
    }
    let ((t0, g0), (t1, g1)) = (hush[i - 1], hush[i]);
    g0 + (g1 - g0) * (t - t0) / (t1 - t0).max(1e-9)
}

/// The band's silences of the special that starts with `start`: beats and gains, up to its `end` (when the band is back at once).
fn hush(t0: f64, beat: f64, points: &[(f64, f64)], end: f64) -> Hush {
    let mut out: Hush = vec![(t0 + points[0].0 * beat - 0.06, 1.0)];
    out.extend(points.iter().map(|(b, g)| (t0 + b * beat, *g)));
    let last = out.last().map_or(1.0, |p| p.1);
    out.push((end, last));
    // (broken off before it was through)
    let cut = gain_at(&out, end - 1e-6);
    out.retain(|p| p.0 < end);
    out.push((end, cut));
    out
}

/// All the silences, and the letter's journeys: from when to when nothing is heard but the ice.
fn silences(mine: &[&Event], beat: f64, t_ko: f64) -> (Vec<Hush>, Vec<(f64, f64)>) {
    let (mut out, mut away) = (Vec::new(), Vec::new());
    for (i, e) in mine.iter().enumerate() {
        let next = |kinds: [&str; 2]| {
            let n = mine[i + 1..].iter().find(|n| kinds.contains(&n.kind.as_str()));
            n.map_or(t_ko, |n| n.t).min(t_ko) - 0.004
        };
        match e.kind.as_str() {
            // the ring holds its breath before the first TWANG
            "hpb_twang" if e.i(3) == 0 => out.push(hush(e.t - beat, beat, &[(0.65, 0.35), (0.95, 0.35)], e.t - 0.004)),
            "hpc_start" => {
                let end = next(["hpc_burst", "hpc_end"]);
                let t0 = e.f(3);
                if end > t0 + 9.0 * beat {
                    out.push(hush(
                        t0,
                        beat,
                        &[(8.8, 0.7), (9.2, 0.04), (10.6, 0.04), (10.95, 0.12)],
                        end,
                    ));
                    away.push((t0 + 9.0 * beat, end));
                }
            }
            "hpd_start" => {
                let end = next(["hpd_breach", "hpd_end"]);
                let points = [
                    (0.9, 0.55),
                    (3.9, 0.35),
                    (4.0, 0.02),
                    (4.95, 0.02),
                    (5.1, 0.30),
                    (7.0, 0.30),
                    (7.6, 0.03),
                    (8.1, 0.03),
                    (8.9, 0.25),
                    (9.1, 0.10),
                    (9.9, 0.22),
                ];
                out.push(hush(e.f(3), beat, &points, end));
            }
            _ => {}
        }
    }
    out.retain(|h| h.windows(2).all(|w| w[0].0.is_finite() && w[0].0 <= w[1].0));
    (out, away)
}

/// Every bus but the harp's own and the effects falls away in its silences; then what is heard in the longest of them, far away
/// under the ice: a shape swims past, the way the letter went, and the letter comes down again.
pub(super) fn give_way(part: &HarpSound, ctx: &MusicCtx, mix: &mut Mix) -> Played {
    let mine = part.mine(ctx);
    let beat = ctx.show.grid.beat;
    let (quiet, away) = silences(&mine, beat, ctx.show.t_ko);
    if quiet.is_empty() {
        return Ok(());
    }
    let own = part.bus(ctx);
    let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
    for name in names.iter().filter(|n| **n != own && *n != "fx") {
        let bus = mix.bus_mut(name);
        for h in &quiet {
            let at = |t: f64| (t.max(0.0) * SRF) as usize;
            let (from, to) = (at(h[0].0), at(h[h.len() - 1].0).min(bus.len()));
            for (i, f) in bus.iter_mut().enumerate().take(to).skip(from) {
                let g = gain_at(h, i as f64 / SRF);
                f[0] *= g;
                f[1] *= g;
            }
        }
    }
    let mut pen = Pen {
        part,
        ctx,
        mix,
        bus: own,
        beat,
        until: ctx.show.t_ko,
    };
    for (t0, end) in away {
        pen.until = end;
        let seed = seed_at(t0);
        pen.long(whoosh(2.0 * beat, 90.0, 320.0, true, seed), t0, 0.40, 0.0);
        for (j, deg) in DEEP.into_iter().take(4).enumerate() {
            let t = t0 + 0.5 * beat * j as f64;
            let pan = -0.3 + 0.2 * j as f64;
            pen.tink(pen.step(MIDDLE, deg, t)?, 0.45, t, 0.16, pan)?;
            for (d, under) in [(1, 4), (2, 2)] {
                let m = pen.step(MIDDLE - 12, under, t)?;
                pen.pluck(m, 0.35, t + 0.125 * d as f64 * beat, 0.09, pan)?;
            }
        }
        // the letter comes back: a whistle, down and down
        let t = t0 + (BACK - 9.0) * beat;
        let secs = (end - t).max(0.05);
        let mut x = slide_tone(1500.0, 420.0, secs, 0.7 * secs);
        for v in &mut x {
            *v *= 0.8;
        }
        pen.long(x, t, 0.16, 0.2);
        pen.long(whoosh(1.4 * secs, 500.0, 1800.0, false, seed + 1), t, 0.14, 0.2);
    }
    Ok(())
}

/// It has lost: its last string rings alone where its ball was; it falls on its back, all strings loose; a look whether we look
/// (a question), dead again, and out under the ropes, down the strings. (Beats from the end of the hit-stop, as the picture has
/// them.)
pub(super) fn loss(part: &HarpSound, ctx: &MusicCtx, mix: &mut Mix) -> Played {
    let beat = ctx.show.grid.beat;
    let t0 = ctx.show.t_hs;
    let on = |b: f64| t0 + b * beat;
    let mut pen = Pen {
        part,
        ctx,
        mix,
        bus: part.bus(ctx),
        beat,
        until: f64::MAX,
    };
    let seed = seed_at(t0);
    pen.fx(snap(74.0, 1.0), t0, 0.12, 0.0);
    pen.tink(pen.step(TUNE, 2, t0)?, 0.8, t0 + 0.02, 0.34, 0.0)?;
    pen.fx(smack(0.6, 1.3, seed), on(3.1), 0.40, 0.0);
    for (j, deg) in [4, 2, 1, 0].into_iter().enumerate() {
        let m = pen.step(MIDDLE - 5, deg, on(3.1))?;
        pen.pulled(m, m - 3, 0.4, 0.8, on(3.1) + 0.045 * j as f64, 0.24, 0.0)?;
    }
    let m = pen.step(TUNE, 0, on(4.35))?;
    pen.pulled(m, pen.above(m, on(4.35))?, 0.3 * beat, 0.6, on(4.35), 0.22, 0.0)?;
    pen.fx(synth::thud(0.14, 200.0, 80.0, seed + 1), on(5.05), 0.30, 0.0);
    pen.dead(pen.step(THICK, 0, on(5.05))?, 0.9, on(5.05), 0.34, 0.0)?;
    let ms: Vec<i32> = pen.tones(MIDDLE - 5, 72, on(5.7))?.into_iter().rev().collect();
    pen.sweep(&ms, on(5.7), 1.2 * beat, (0.7, 0.3), 0.15, 0.0, 0.4)?;
    pen.fx(whoosh(1.3 * beat, 700.0, 2600.0, true, seed + 2), on(5.7), 0.10, 0.3);
    Ok(())
}

/// It has won, on "(WINNER) WINS" at `tw`: the end of its tune, and a bow, lower and lower, down the strings; its ball rolls off its
/// nose and the tail has it, a hand over the floor; nothing; a squeak to the left, one to the right; a flick, *tink*, as if
/// nothing had been. (Beats from `tw`, as the picture has them. The bed plays on under it.)
pub(super) fn win(part: &HarpSound, ctx: &MusicCtx, mix: &mut Mix, tw: f64) -> Played {
    let beat = ctx.show.grid.beat;
    let on = |b: f64| tw + b * beat;
    let mut pen = Pen {
        part,
        ctx,
        mix,
        bus: "solo".to_string(),
        beat,
        until: f64::MAX,
    };
    let seed = seed_at(tw);
    let ms = pen.tones(MIDDLE, 76, tw)?;
    pen.sweep(&ms, tw, 0.16, (0.8, 1.0), 0.24, -0.2, 0.2)?;
    pen.tink(pen.step(TUNE, 7, tw)?, 0.9, tw + 0.5 * beat, 0.36, 0.0)?;
    let down: Vec<i32> = pen.tones(MIDDLE - 5, 72, on(1.0))?.into_iter().rev().collect();
    pen.sweep(&down, on(1.0), 1.6 * beat, (0.8, 0.4), 0.20, 0.2, -0.2)?;
    // it rolls: a glass marble on a table, slower at first
    for j in 0..9 {
        let u = j as f64 / 9.0;
        let t = on(2.8 + 1.15 * (1.0 - (1.0 - u) * (1.0 - u)));
        pen.fx(synth::chime(84.0 - 1.0 * j as f64, 0.10), t, 0.035 + 0.02 * u, 0.0);
    }
    pen.fx(whoosh(0.14, 500.0, 1500.0, true, seed), on(3.95) - 0.12, 0.16, 0.0);
    pen.fx(synth::thud(0.09, 330.0, 170.0, seed + 1), on(3.95), 0.30, 0.0);
    pen.tink(pen.step(MIDDLE, 4, on(4.0))?, 0.8, on(3.95), 0.30, 0.0)?;
    for (b, from, to, pan) in [(5.05, 620.0, 760.0, -0.3), (5.8, 760.0, 600.0, 0.3)] {
        pen.fx(slide_tone(from, to, 0.10, 0.02), on(b), 0.06, pan);
    }
    pen.fx(whoosh(0.16, 500.0, 1700.0, true, seed + 2), on(7.05), 0.12, 0.0);
    pen.tink(pen.step(TUNE, 7, on(7.45))?, 1.0, on(7.45), 0.44, 0.0)
}

impl HarpSound {
    /// Whether this is the harp seal.
    pub(super) fn seal(&self, ctx: &MusicCtx) -> bool {
        ctx.rec.form(self.k) >= 2
    }

    /// Its own events, up to the K.O.
    fn mine<'c>(&self, ctx: &'c MusicCtx) -> Vec<&'c Event> {
        let (k, t_ko) = (self.k, ctx.show.t_ko);
        ctx.rec
            .events
            .iter()
            .filter(|e| e.who() == Some(k) && e.t <= t_ko && e.kind.starts_with("hp"))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_noises_are_whole() {
        let all = [
            smack(0.0, 1.0, 1),
            smack(1.0, 2.2, 2),
            gulp(2.4, 3),
            plop(1.7, 4),
            hic(),
            crackle(0.5, 1200.0, 7000.0, true, 5),
            flap(0.3, 6),
            clang(1.1, 7),
            creak(0.4, 8.0, 46.0, 8),
            splash(1.0, 9),
            slide_tone(1500.0, 420.0, 0.3, 0.2),
        ];
        for (i, x) in all.iter().enumerate() {
            let top = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()), "noise {i}");
            assert!((0.2..3.0).contains(&top), "noise {i} peaks at {top}");
        }
    }

    #[test]
    fn a_silence_is_a_line_from_point_to_point_and_ends_at_once() {
        let h = hush(10.0, 0.5, &[(4.0, 0.0), (5.0, 0.0), (6.0, 0.5)], 14.0);
        assert_eq!(gain_at(&h, 11.0), 1.0);
        assert_eq!(gain_at(&h, 12.2), 0.0);
        assert!((gain_at(&h, 12.75) - 0.25).abs() < 1e-9);
        assert!((gain_at(&h, 13.9) - 0.5).abs() < 1e-9);
        assert_eq!(gain_at(&h, 14.0), 1.0);
        // broken off in the middle of it
        let h = hush(10.0, 0.5, &[(4.0, 0.0), (5.0, 0.0), (6.0, 0.5)], 12.2);
        assert_eq!(gain_at(&h, 12.1), 0.0);
        assert_eq!(gain_at(&h, 12.3), 1.0);
    }

    #[test]
    fn the_answer_is_the_tune_a_step_lower_until_it_comes_home() {
        for i in 1..4 {
            assert_eq!(WAVES[i].0.len(), 3);
            assert_eq!(WAVES[i].2.len(), WAVES[i + 4].2.len());
        }
        assert_eq!(WAVES[7].1, 7);
    }
}
