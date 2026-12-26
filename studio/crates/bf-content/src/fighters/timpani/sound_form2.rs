//! TIMPANI's second form heard: THE FLYING SAUCER. Four drums tuned to the chord that runs: root, fifth, octave and the
//! tenth. ABDUCTION is one bar: BOM (the root, hard felt), a dart (two dry clicks of the sticks, t-tok), bom (the ram,
//! the fifth), and the light, a soft roll that slides from the root up to the fifth, with a breath of nothing before the
//! drop. The cow moos: it lies in the kettles' own range.
//!
//! HOLY COW: two gulps, the knocks inside, and a moo on the enemy's own instrument, on a cow's curve; hoofs. CROP CIRCLE: the
//! pen is a roll whose note goes up and down as the enemy does on the picture. MOTHERSHIP: the timpani solo from the
//! start of Strauss's *Also sprach Zarathustra*, root, fifth, octave, da-DAAA, and the four great strokes. What it wins
//! with is that too; when it loses, a dropped lid spins down, and one last tap: tik.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Played, Sound};

use super::super::saucer::beats::{crop, finish, holy, mother};
use super::TimpaniSound;

/// The mallets roll this many strokes a second (the picture's own rate).
const ROLL: f64 = 13.0;

/// How loud its noises stand beside its drums and the band.
const FX: f64 = 3.2;

fn samples(secs: f64) -> usize {
    (secs.max(0.0) * SRF) as usize
}

/// A seed for the noise of something at `t`.
fn seed(t: f64) -> u64 {
    (t * 1000.0).round().max(0.0) as u64 % 100_000 + 7
}

/// `x` with its ends brought to nothing, so that nothing clicks.
fn soft(mut x: Vec<f64>, on: f64, off: f64) -> Vec<f64> {
    let n = x.len();
    let (a, z) = (samples(on).max(1), samples(off).max(1));
    for (i, v) in x.iter_mut().enumerate() {
        *v *= (i as f64 / a as f64).min(1.0) * ((n - 1 - i) as f64 / z as f64).min(1.0);
    }
    x
}

/// A cow: a buzz at MIDI `m` that follows `tune` (seconds, semitones) through a mouth that opens from *mm* to *oo*.
fn moo(m: f64, secs: f64, tune: &[(f64, f64)]) -> Vec<f64> {
    let n = samples(secs);
    let along = |at: f64, of: &[(f64, f64)]| -> f64 {
        let mut last = of[0];
        for &q in of {
            if at < q.0 {
                return last.1 + (q.1 - last.1) * (at - last.0) / (q.0 - last.0).max(1e-9);
            }
            last = q;
        }
        last.1
    };
    // a mouth's two resonances as it opens and closes, and how loud she is
    let first = [(0.0, 230.0), (0.18, 300.0), (0.40, 440.0), (0.75, 400.0), (1.0, 280.0)];
    let second = [(0.0, 700.0), (0.18, 760.0), (0.40, 900.0), (0.75, 820.0), (1.0, 700.0)];
    let loud = [
        (0.0, 0.0),
        (0.06, 0.45),
        (0.22, 0.75),
        (0.40, 1.0),
        (0.78, 0.8),
        (1.0, 0.0),
    ];
    let mut ph = 0.0f64;
    let mut out = Vec::with_capacity(n);
    let hall = |f: f64, c: f64, w: f64| 1.0 / (1.0 + ((f - c) / w) * ((f - c) / w));
    let mut amp = [0.0f64; 26];
    for i in 0..n {
        let t = i as f64 / SRF;
        let u = t / secs;
        // a throat is never quite steady
        let f0 = synth::mtof(m + along(t, tune) + 0.16 * dmath::sin(TAU * 5.3 * t) + 0.10 * dmath::sin(TAU * 13.7 * t));
        if i % 64 == 0 {
            let (a, b) = (along(u, &first), along(u, &second));
            for (h, q) in amp.iter_mut().enumerate() {
                let f = f0 * (h as f64 + 1.0);
                *q = (hall(f, a, 90.0) + 0.45 * hall(f, b, 120.0) + 0.10 * hall(f, 2300.0, 260.0))
                    / dmath::pow(h as f64 + 1.0, 0.35);
            }
        }
        ph += TAU * f0 / SRF;
        let x: f64 = amp
            .iter()
            .enumerate()
            .map(|(h, a)| a * dmath::sin(ph * (h as f64 + 1.0)))
            .sum();
        // the rasp of a big throat
        let rasp = 1.0 + 0.22 * dmath::sin(TAU * 31.0 * t) * (1.0 - u);
        out.push(x * rasp * along(u, &loud) * 0.55);
    }
    let x: Vec<f64> = out.iter().map(|v| v / (1.0 + 0.7 * v.abs())).collect();
    soft(x, 0.01, 0.05)
}

/// The curve of a moo: up a fifth, held, and it sags.
const MOO: [(f64, f64); 5] = [(0.0, 0.0), (0.30, 7.0), (0.70, 7.0), (1.20, 3.5), (3.0, 2.0)];

/// Her bell: a sheet of brass with a stone in it.
fn bell(secs: f64, pitch: f64) -> Vec<f64> {
    let n = samples(secs);
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let part = |f: f64, a: f64, d: f64| a * dmath::sin(TAU * f * pitch * t) * dmath::exp(-t / d);
            part(562.0, 1.0, 0.09) + part(845.0, 0.8, 0.07) + part(1370.0, 0.35, 0.04) + part(2210.0, 0.2, 0.02)
        })
        .collect();
    soft(x, 0.0008, 0.02)
}

/// A stick on a stick, or on the rim: a dry knock at `f`.
fn knock(f: f64, secs: f64, s: u64) -> Vec<f64> {
    let n = samples(secs);
    let hiss = synth::bp(&synth::noise(s, n), f * 0.7, f * 2.2, 2);
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            (dmath::sin(TAU * f * t) + 0.5 * dmath::sin(TAU * f * 2.71 * t)) * dmath::exp(-t / (secs * 0.18))
                + 1.4 * hiss[i] * dmath::exp(-t / 0.006)
        })
        .collect();
    soft(x, 0.0006, 0.01)
}

/// Dry stalks, cloth, skin: a rustle of noise between `lo` and `hi` whose grains come `rate` a second.
fn rustle(secs: f64, lo: f64, hi: f64, rate: f64, s: u64) -> Vec<f64> {
    let n = samples(secs);
    let x = synth::bp(&synth::noise(s, n), lo, hi, 2);
    let x = x
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let t = i as f64 / SRF;
            let g = (t * rate).fract();
            v * (0.25 + 0.75 * dmath::exp(-g * 5.0)) * dmath::sin(PI * (t / secs).min(1.0)).max(0.0).sqrt()
        })
        .collect();
    soft(x, 0.004, 0.02)
}

/// The ropes give and spring back: a low twang that wobbles.
fn boing(m: f64, secs: f64) -> Vec<f64> {
    let n = samples(secs);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let f = synth::mtof(m) * (1.0 + 0.16 * dmath::sin(TAU * 11.0 * t) * dmath::exp(-t * 4.0));
            ph += TAU * f / SRF;
            (dmath::sin(ph) + 0.4 * dmath::sin(2.0 * ph) + 0.2 * dmath::sin(3.0 * ph)) * dmath::exp(-t / (secs * 0.35))
        })
        .collect();
    soft(x, 0.002, 0.03)
}

/// Something falls out of the sky: a whistle that sinks.
fn whistle(secs: f64, from: f64, to: f64) -> Vec<f64> {
    let n = samples(secs);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n.max(1) as f64;
            let f = from * dmath::pow(to / from, u);
            ph += TAU * f / SRF;
            (dmath::sin(ph) + 0.12 * dmath::sin(2.0 * ph)) * (0.25 + 0.75 * u)
        })
        .collect();
    soft(x, 0.05, 0.012)
}

/// `x` played along a curve of semitones (from the sample's own pitch), `secs` long.
fn curved(x: &[f64], tune: &[(f64, f64)], secs: f64) -> Vec<f64> {
    let n = samples(secs);
    let mut at = 0.0f64;
    let mut out = Vec::with_capacity(n);
    let mut j = 0;
    for i in 0..n {
        let t = i as f64 / SRF;
        while j + 2 < tune.len() && t >= tune[j + 1].0 {
            j += 1;
        }
        let (a, b) = (tune[j], tune[(j + 1).min(tune.len() - 1)]);
        let v = ((t - a.0) / (b.0 - a.0).max(1e-9)).clamp(0.0, 1.0);
        let k = at as usize;
        let f = at.fract();
        let s = |k: usize| x.get(k).copied().unwrap_or(0.0);
        out.push(s(k) * (1.0 - f) + s(k + 1) * f);
        at += dmath::exp((a.1 + (b.1 - a.1) * v) * std::f64::consts::LN_2 / 12.0);
    }
    soft(out, 0.01, 0.08)
}

/// The band gives way from `a` to `z` seconds, all but gone.
struct Dip {
    a: f64,
    z: f64,
    to: f64,
}

/// One frame's worth of drums: the part, the song and the mix.
struct Kit<'a, 'b> {
    part: &'a TimpaniSound,
    ctx: &'a MusicCtx<'b>,
    mix: &'a mut Mix,
    end: f64,
}

impl Kit<'_, '_> {
    /// The chord's root at `t`, low.
    fn root(&self, t: f64) -> Result<f64, MusicError> {
        Ok(f64::from(self.part.low(self.ctx, t)?))
    }

    /// The tenth over it: major or minor as the chord is.
    fn tenth(&self, t: f64) -> Result<f64, MusicError> {
        let r = self.part.low(self.ctx, t)?;
        let tones = self
            .ctx
            .harmony
            .chord_tones(r + 14, r + 17, self.ctx.harmony.chord_at(t))
            .map_err(super::bad)?;
        Ok(f64::from(tones.first().copied().unwrap_or(r + 16)))
    }

    /// A stroke of MIDI note `m` at `t`: `vel` how hard, let ring `dur`, the pedal sliding it `gliss`.
    fn drum(&mut self, m: f64, t: f64, dur: f64, vel: f64, gliss: f64, gain: f64) -> Played {
        if t > self.end {
            return Ok(());
        }
        let x = self.part.played(self.ctx, m, dur, vel, gliss)?;
        self.part.put(self.ctx, self.mix, &x, t, gain)
    }

    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        if t <= self.end && t >= 0.0 {
            let pan = if self.part.k == 0 { -0.12 } else { 0.12 };
            self.mix.place("fx", &Sig::Mono(x), t, FX * gain, pan);
        }
    }

    /// A great stroke: the drum, its octave, and the floor.
    fn bom(&mut self, m: f64, t: f64, ring: f64, size: f64) -> Played {
        self.drum(m, t, ring, 1.0, 0.0, 0.62 * size)?;
        self.drum(m + 12.0, t, 0.5 * ring, 0.95, 0.0, 0.20 * size)?;
        self.fx(synth::thud(0.20, 130.0, 42.0, seed(t)), t, 0.20 * size);
        self.fx(synth::thud(0.05, 900.0, 260.0, seed(t) + 1), t, 0.05 * size);
        Ok(())
    }

    /// A roll from `a` to `z`: a stroke for each time a mallet of the picture is down, its note and strength by how far
    /// it has got.
    fn roll(&mut self, a: f64, z: f64, note: impl Fn(f64) -> f64, vel: (f64, f64), gain: f64) -> Played {
        let mut n = (a * ROLL).ceil();
        while n / ROLL < z - 0.03 {
            let t = n / ROLL;
            let u = ((t - a) / (z - a).max(1e-6)).clamp(0.0, 1.0);
            // (to a sixth of a tone, so that the cache keeps them)
            let m = (note(u) * 3.0).round() / 3.0;
            let v = ((vel.0 + (vel.1 - vel.0) * u) * 10.0).round() / 10.0;
            self.drum(m, t, 0.12, v, 0.0, gain * (0.8 + 0.2 * (n % 2.0)))?;
            n += 1.0;
        }
        Ok(())
    }

    /// The loop: one event of it.
    fn flies(&mut self, mine: &[&Event], j: usize, beat: f64) -> Played {
        let e = mine[j];
        let t = e.t;
        match e.kind.as_str() {
            "tk_bom" => {
                let (how, hit) = (e.i(5), e.i(6) != 0);
                let r = self.root(t)?;
                self.bom(r, t, 1.3 * beat, if hit { 1.0 } else { 0.6 })?;
                if how == 1 {
                    // into the ropes: wood, and they give
                    self.fx(knock(720.0, 0.10, seed(t)), t, 0.16);
                    self.fx(boing(r + 12.0, 0.55), t + 0.03, 0.12);
                }
            }
            "tk_ram" => {
                let hit = e.i(7) != 0;
                let r = self.root(t)?;
                self.drum(r + 7.0, t, 0.9 * beat, 0.9, 0.0, if hit { 0.46 } else { 0.30 })?;
                if hit {
                    // copper
                    self.fx(synth::thud(0.09, 520.0, 180.0, seed(t)), t, 0.11);
                }
            }
            "tk_dart" => {
                let secs = e.f(7);
                self.fx(knock(1250.0, 0.05, 31), t, 0.055);
                self.fx(knock(940.0, 0.06, 32), t + secs, 0.075);
            }
            "tk_light" if e.i(3) != 0 => {
                let off = mine[j + 1..]
                    .iter()
                    .find(|q| q.kind == "tk_light" || q.kind == "tkc_pen")
                    .map_or(t + beat, |q| q.t);
                if off - t > 0.1 {
                    let r = self.root(t)?;
                    // (it ends a breath before the drop)
                    self.roll(t, off - 0.05, |u| r + 7.0 * u, (0.3, 0.6), 0.17)?;
                }
            }
            "tk_catch" => {
                // up it goes
                let r = self.root(t)?;
                self.drum(r + 12.0, t, 0.25, 0.7, 12.0, 0.20)?;
            }
            "tk_miss" => {
                let r = self.root(t)?;
                self.drum(r + 7.0, t, 0.35, 0.8, -9.0, 0.28)?;
            }
            "tk_thud" => {
                self.fx(synth::thud(0.14, 170.0, 60.0, seed(t)), t, 0.13);
                self.fx(bell(0.30, 1.0), t + 0.01, 0.07);
            }
            "tk_skid" => {
                self.fx(bell(0.22, 1.05), t, 0.06);
                self.fx(synth::thud(0.10, 240.0, 90.0, seed(t)), t, 0.10);
            }
            "tk_sling" => self.fx(synth::whoosh(0.28, 300.0, 1500.0, true, seed(t)), t, 0.10),
            "tk_moo" => {
                let busy = mine[..j]
                    .iter()
                    .rev()
                    .any(|q| t - q.t < 1.1 && matches!(q.kind.as_str(), "tk_moo" | "tkb_moo") && q.t < t);
                if !busy {
                    // (she has a few ways to say it)
                    let up = (seed(t) % 4) as f64;
                    self.fx(moo(43.0 + up, 0.95, &MOO), t, 0.36);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// HOLY COW: one event of it.
    fn holy(&mut self, mine: &[&Event], j: usize, beat: f64, enemy: &dyn Sound) -> Played {
        let e = mine[j];
        let t = e.t;
        let broke = mine[j + 1..]
            .iter()
            .find(|q| q.kind == "tk_slip")
            .map_or(f64::MAX, |q| q.t);
        match e.kind.as_str() {
            "tkb_gulp" => {
                let r = self.root(t)?;
                let deep = if e.i(3) == 0 { 12.0 } else { 7.0 };
                self.drum(r + deep, t, 0.22, 0.95, -11.0, 0.40)?;
                self.fx(synth::thud(0.10, 420.0, 120.0, seed(t)), t, 0.12);
                if e.i(3) != 0 {
                    // what goes on inside: knocks, her bell, for two beats
                    for i in 0..7 {
                        let at = t + (0.25 + 0.25 * f64::from(i)) * beat;
                        if at < broke && i % 4 != 1 {
                            self.fx(
                                synth::thud(0.07, 330.0 + 40.0 * f64::from(i % 3), 130.0, seed(at)),
                                at,
                                0.10,
                            );
                            self.fx(bell(0.14, 0.92 + 0.07 * f64::from(i % 3)), at + 0.03, 0.035);
                        }
                    }
                }
            }
            "tkb_bulge" => {
                let r = self.root(t)?;
                let big = e.i(5) != 0;
                self.drum(r + if big { 7.0 } else { 12.0 }, t, 0.5 * beat, 1.0, 0.0, 0.42)?;
                self.fx(synth::thud(0.13, 620.0, 170.0, seed(t)), t, 0.17);
            }
            "tkb_out" => {
                let r = self.root(t)?;
                self.bom(r, t, beat, 0.8)?;
                self.fx(bell(0.35, 0.9), t + 0.02, 0.09);
            }
            "tkb_moo" => {
                // its one line, in its own voice
                let (lo, hi) = self.ctx.cfg[1 - self.part.k].register;
                let m = f64::from(lo + ((hi - lo) / 3).min(9));
                let x = enemy.voice(self.ctx, m, 1.9, 0.8)?;
                let peak = x.iter().fold(1e-6f64, |a, v| a.max(v.abs()));
                let y = curved(&x, &MOO, 1.05 * beat.max(0.45) * 1.25);
                self.fx(y, t, 0.34 / peak);
                // and the bell that frightens it
                let ring = t + (5.5 - holy::MOO) * beat;
                for i in 0..5 {
                    let at = ring + 0.075 * f64::from(i);
                    if at < broke {
                        self.fx(bell(0.16, 1.0 + 0.04 * f64::from(i % 2)), at, 0.12);
                    }
                }
            }
            "tkb_run" => {
                // a gallop: three and a rest
                let secs = e.f(7);
                let r = self.root(t)?;
                let step = beat / 6.0;
                let mut i = 0;
                while f64::from(i) * step < secs - 0.04 {
                    let at = t + f64::from(i) * step;
                    if i % 3 != 2 || i % 6 == 5 {
                        if at < broke {
                            self.fx(
                                knock(if i % 3 == 0 { 430.0 } else { 520.0 }, 0.07, 40 + i as u64),
                                at,
                                0.15,
                            );
                            self.drum(r + 12.0, at, 0.1, 0.5, 0.0, 0.16)?;
                        }
                    } else if at < broke {
                        self.fx(bell(0.12, 1.0), at, 0.05);
                    }
                    i += 1;
                }
            }
            "tkb_slam" => {
                let last = e.i(7) != 0;
                let r = self.root(t)?;
                self.bom(
                    if last { r } else { r + 7.0 },
                    t,
                    1.2 * beat,
                    if last { 1.1 } else { 0.75 },
                )?;
                self.fx(boing(r + 12.0, 0.6), t + 0.02, 0.14);
                if last {
                    // the zip, and the cloth
                    self.fx(rustle(0.30, 1800.0, 7000.0, 55.0, seed(t)), t + 0.02, 0.22);
                    self.fx(bell(0.4, 0.95), t + 0.08, 0.10);
                    self.fx(moo(41.0, 0.8, &MOO), t + 0.75 * beat, 0.30);
                } else {
                    self.fx(moo(48.0, 0.45, &[(0.0, 3.0), (0.12, 9.0), (0.45, 5.0)]), t, 0.26);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// CROP CIRCLE: one event of it.
    fn crop(&mut self, mine: &[&Event], j: usize, beat: f64) -> Played {
        let e = mine[j];
        let t = e.t;
        match e.kind.as_str() {
            "tkc_start" => {
                // the wheat comes up
                self.fx(rustle(0.9 * beat, 1400.0, 6000.0, 26.0, seed(t)), t, 0.34);
                self.fx(synth::whoosh(0.7 * beat, 250.0, 1400.0, true, seed(t)), t, 0.08);
                let r = self.root(t)?;
                self.roll(t, t + 0.95 * beat, |u| r + 5.0 * (1.0 - u), (0.4, 0.8), 0.26)?;
            }
            "tkc_pen" if e.i(5) != 0 => {
                // the pen: as high as the enemy is on the picture
                let before = mine[..j]
                    .iter()
                    .rev()
                    .find(|q| q.kind == "tkc_pen")
                    .map_or(0.0, |q| q.t);
                if (t * ROLL).floor() > (before * ROLL).floor() {
                    let down = (e.f(3) + e.f(4)) * std::f64::consts::FRAC_1_SQRT_2;
                    let r = self.root(t)?;
                    let m = ((r + 7.0 - 5.0 * down / crop::R) * 3.0).round() / 3.0;
                    self.drum(m, t, 0.16, 0.6, 0.0, 0.30)?;
                    self.fx(rustle(0.09, 1700.0, 6500.0, 40.0, seed(t)), t, 0.10);
                }
            }
            "tkc_stamp" => {
                let r = self.root(t)?;
                self.bom(r, t, beat, 0.95)?;
                self.drum(r + 7.0, t, beat, 1.0, 0.0, 0.40)?;
                self.fx(rustle(0.16, 1200.0, 6000.0, 60.0, seed(t)), t, 0.20);
                if e.i(3) != 0 {
                    // it backs up: beep, beep, beep
                    for i in 0..3 {
                        let x = soft(synth::square(1040.0, samples(0.13), 0.5), 0.004, 0.01);
                        let x = synth::lp(&x, 3200.0, 2);
                        self.fx(x, t + (1.0 + 0.33 * f64::from(i)) * beat, 0.055);
                    }
                }
            }
            "tkc_fling" => {
                self.fx(synth::whoosh(0.5 * beat, 300.0, 1800.0, true, seed(t)), t, 0.16);
                let r = self.root(t)?;
                self.drum(r, t, 0.4 * beat, 0.8, 7.0, 0.30)?;
            }
            "tkc_slam" | "tkc_park" => {
                let r = self.root(t)?;
                self.bom(r, t, 1.6 * beat, 1.15)?;
                self.fx(rustle(0.22, 1000.0, 5200.0, 60.0, seed(t)), t, 0.20);
                if e.kind == "tkc_slam" {
                    self.fx(boing(r + 12.0, 0.6), t + 0.02, 0.14);
                } else {
                    // copper settles on glass
                    self.fx(synth::thud(0.25, 380.0, 90.0, seed(t)), t + 0.05, 0.16);
                }
            }
            "tkc_lift" => {
                let r = self.root(t)?;
                self.drum(r, t, 0.4, 0.8, 12.0, 0.28)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// MOTHERSHIP: one event of it.
    fn mother(&mut self, mine: &[&Event], j: usize, beat: f64) -> Played {
        let e = mine[j];
        let t = e.t;
        match e.kind.as_str() {
            "tkd_start" => {
                let broke = mine[j + 1..]
                    .iter()
                    .find(|q| q.kind == "tk_slip")
                    .map_or(f64::MAX, |q| q.t);
                let stay = self.end;
                self.end = self.end.min(broke);
                let r = self.root(t)?;
                // root, fifth, octave, each a roll that grows
                for (i, up) in [0.0, 7.0, 12.0].into_iter().enumerate() {
                    let a = t + i as f64 * beat;
                    let z = a + if i == 2 { 0.70 } else { 1.0 } * beat;
                    self.drum(r + up, a, 0.9 * beat, 0.9, 0.0, 0.40)?;
                    self.roll(a + 0.05, z, |_| r + up, (0.4, 0.7), 0.19 + 0.03 * i as f64)?;
                }
                // da-DAAA: the third slips a semitone
                let ten = self.tenth(t + mother::TIP * beat)?;
                self.drum(ten + 1.0, t + 2.75 * beat, 0.2 * beat, 1.0, 0.0, 0.42)?;
                self.end = stay;
            }
            "tkd_tip" => {
                let r = self.root(t)?;
                let ten = self.tenth(t)?;
                self.bom(r, t, 1.0 * beat, 0.9)?;
                self.drum(ten, t, 1.1 * beat, 1.0, 0.0, 0.44)?;
                self.fx(synth::thud(0.35, 90.0, 36.0, seed(t)), t, 0.20);
            }
            "tkd_stroke" => {
                let n = e.i(3);
                let r = self.root(t)?;
                let m = if n % 2 == 0 { r + 12.0 } else { r + 7.0 };
                self.drum(m, t, 1.0 * beat, 1.0, 0.0, 0.52)?;
                self.bom(m - 12.0, t, 1.0 * beat, 0.8 + 0.1 * n as f64)?;
                self.fx(synth::thud(0.30, 100.0, 34.0, seed(t)), t, 0.22);
            }
            "tkd_through" => {
                self.fx(rustle(0.26, 700.0, 4200.0, 70.0, seed(t)), t + 0.01, 0.30);
            }
            "tkd_tug" => {
                // rubber and skin: it does not come out
                let r = self.root(t)?;
                self.drum(r + 7.0 + 2.0 * e.i(3) as f64, t, 0.14, 0.7, 4.0, 0.28)?;
                self.fx(rustle(0.11, 500.0, 2600.0, 90.0, seed(t)), t, 0.16);
            }
            "tkd_rip" => {
                self.fx(rustle(0.45, 900.0, 7000.0, 48.0, seed(t)), t, 0.36);
                self.fx(synth::whoosh(0.7, 220.0, 2200.0, true, seed(t)), t + 0.10, 0.18);
            }
            "tkd_shadow" => {
                let secs = e.f(5);
                // (the last of it is silence)
                self.fx(whistle((secs - 0.14).max(0.2), 1500.0, 420.0), t, 0.05);
            }
            "tkd_crash" => {
                let r = self.root(t)?;
                let low = if r - 12.0 >= 28.0 { r - 12.0 } else { r };
                self.bom(low, t, 2.4 * beat, 1.35)?;
                self.bom(r, t, 2.0 * beat, 0.8)?;
                self.fx(synth::thud(0.5, 84.0, 26.0, seed(t)), t, 0.34);
                self.fx(synth::crash(0.9), t, 0.05);
                for i in 0..4 {
                    // boards
                    let at = t + 0.10 + 0.07 * f64::from(i);
                    self.fx(knock(300.0 + 70.0 * f64::from(i % 3), 0.09, seed(at)), at, 0.12);
                }
                // and here she comes
                self.fx(
                    moo(47.0, 0.85 * beat, &[(0.0, 9.0), (0.6, 0.0), (1.2, -3.0)]),
                    t + 0.15 * beat,
                    0.32,
                );
            }
            "tkd_cow" => {
                self.fx(synth::thud(0.18, 150.0, 50.0, seed(t)), t, 0.18);
                self.fx(bell(0.4, 1.0), t, 0.12);
            }
            _ => {}
        }
        Ok(())
    }

    /// Everything but the drums and the effects gives way through `dips`.
    fn hush(&mut self, own: &str, dips: &[Dip]) {
        let names: Vec<String> = self.mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in names.iter().filter(|n| *n != own && *n != "fx") {
            let b = self.mix.gives_way(name);
            for d in dips {
                let i0 = (d.a.max(0.0) * SRF) as usize;
                let i1 = (((d.z + 0.04) * SRF) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let t = i as f64 / SRF;
                    let down = ((t - d.a) / 0.05).clamp(0.0, 1.0);
                    let up = ((t - d.z) / 0.04).clamp(0.0, 1.0);
                    let g = 1.0 - (1.0 - d.to) * (down - up).max(0.0);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
    }
}

impl TimpaniSound {
    /// Whether it fights in its second form.
    pub(super) fn flies(&self, ctx: &MusicCtx) -> bool {
        ctx.rec
            .events
            .iter()
            .any(|e| e.kind == "tk_pose" && e.who() == Some(self.k))
    }

    fn saucer_events<'a>(&self, ctx: &'a MusicCtx) -> Vec<&'a Event> {
        ctx.rec
            .events
            .iter()
            .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
            .filter(|e| e.who() == Some(self.k) && e.kind.starts_with("tk") && e.kind != "tk_pose")
            .collect()
    }

    /// The fight.
    pub(super) fn form2(&self, ctx: &MusicCtx, mix: &mut Mix, enemy: &dyn Sound) -> Played {
        let beat = ctx.show.grid.beat;
        let mine = self.saucer_events(ctx);
        let mut kit = Kit {
            part: self,
            ctx,
            mix,
            end: ctx.show.t_ko + 0.01,
        };
        for j in 0..mine.len() {
            let kind = mine[j].kind.as_str();
            match &kind[..3] {
                "tk_" => kit.flies(&mine, j, beat)?,
                "tkb" => kit.holy(&mine, j, beat, enemy)?,
                "tkc" => kit.crop(&mine, j, beat)?,
                "tkd" => kit.mother(&mine, j, beat)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// The silences: before the enemy's moo, the beat the legs hang still, and before the great fall.
    pub(super) fn form2_hush(&self, ctx: &MusicCtx, mix: &mut Mix) {
        let beat = ctx.show.grid.beat;
        let mine = self.saucer_events(ctx);
        let mut dips = Vec::new();
        for (j, e) in mine.iter().enumerate() {
            let broke = mine[j + 1..]
                .iter()
                .find(|q| q.kind == "tk_slip")
                .map_or(f64::MAX, |q| q.t);
            let mut dip = |a: f64, z: f64, to: f64| {
                let (a, z) = (e.t + a * beat, (e.t + z * beat - 0.04).min(broke));
                if z > a && a < ctx.show.t_ko {
                    dips.push(Dip { a, z, to });
                }
            };
            match e.kind.as_str() {
                "tkb_start" => dip(4.6, holy::RUN, 0.12),
                "tkd_start" => {
                    dip(mother::THROUGH + 1.0, mother::TUG, 0.0);
                    dip(mother::CRASH - 0.6, mother::CRASH, 0.0);
                }
                _ => {}
            }
        }
        let own = self.bus(ctx);
        Kit {
            part: self,
            ctx,
            mix,
            end: 0.0,
        }
        .hush(&own, &dips);
    }

    /// It lost: what is left of it spins down like a dropped lid. Silence. The cow eats. Tik.
    pub(super) fn form2_lost(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let g = &ctx.show.grid;
        let q = finish::loss(ctx.show.t_hs, g.t_reassemble, g.beat);
        let home = f64::from(self.home(ctx));
        let mut kit = Kit {
            part: self,
            ctx,
            mix,
            end: f64::MAX,
        };
        kit.drum(home + 12.0, ctx.show.t_hs, 0.4, 0.8, -14.0, 0.30)?;
        let taps = q.taps();
        for (n, &t) in taps.iter().enumerate() {
            let left = 1.0 - (t - q.land) / q.spin;
            // copper on canvas: a stopped stroke, higher as it flattens
            kit.drum(home + 5.0 + 7.0 * (1.0 - left), t, 0.05, 0.75, 0.0, 0.10 + 0.32 * left)?;
            kit.fx(
                synth::thud(0.05, 420.0 + 300.0 * (1.0 - left), 160.0, n as u64 + 3),
                t,
                0.03 + 0.10 * left,
            );
        }
        // her bell as she comes, and four bites
        for i in 0..4 {
            let t = q.land + (0.6 + 0.14 * f64::from(i)) * q.spin;
            kit.fx(bell(0.14, 1.0), t, 0.07);
        }
        for i in 0..4 {
            let t = q.bite + 1.1 * q.beat * f64::from(i);
            kit.fx(rustle(0.09, 900.0, 4200.0, 80.0, 60 + i as u64), t, 0.40);
            kit.fx(knock(520.0, 0.05, 70 + i as u64), t, 0.10);
        }
        kit.drum(home + 19.0, q.tik, 0.25, 0.55, 0.0, 0.26)?;
        kit.drum(home + 19.0, q.tik + 0.21, 0.1, 0.3, 0.0, 0.10)?;
        Ok(())
    }

    /// It won: the solo, with a cow in it.
    pub(super) fn form2_won(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let g = &ctx.show.grid;
        let (t0, beat) = finish::win(ctx.show.t_hs, g.t_glide, g.beat);
        let mut kit = Kit {
            part: self,
            ctx,
            mix,
            end: g.t_glide,
        };
        let r = f64::from(self.home(ctx));
        kit.roll(t0, t0 + beat, |_| r, (0.3, 0.6), 0.16)?;
        for (i, (b, up)) in finish::STEPS.into_iter().zip([0.0, 7.0, 12.0]).enumerate() {
            let t = t0 + b * beat;
            kit.drum(r + up, t, 0.9 * beat, 0.95, 0.0, 0.50)?;
            kit.roll(t + 0.06, t + 0.7 * beat, |_| r + up, (0.4, 0.6), 0.17)?;
            // a moo for every step, each higher
            let m = 41.0 + [0.0, 3.0, 7.0][i];
            kit.fx(moo(m, 0.85 * beat.max(0.4), &MOO), t + 0.08, 0.34);
        }
        kit.drum(r + 16.0, t0 + 3.75 * beat, 0.2 * beat, 1.0, 0.0, 0.40)?;
        let t = t0 + finish::SHUT * beat;
        kit.bom(r, t, beat, 0.95)?;
        kit.drum(r + 15.0, t, beat, 1.0, 0.0, 0.44)?;
        kit.fx(knock(300.0, 0.16, 5), t, 0.22);
        for (n, (b, both)) in finish::SOLO.into_iter().enumerate() {
            let t = t0 + b * beat;
            if both {
                kit.bom(r, t, 1.4 * beat, 0.9)?;
            } else {
                kit.drum(
                    if n % 2 == 1 { r + 12.0 } else { r + 7.0 },
                    t,
                    0.45 * beat,
                    1.0,
                    0.0,
                    0.46,
                )?;
            }
        }
        // a cow meets a window: a smack, a squeak, and then she chews
        let t = t0 + finish::FACE * beat;
        kit.fx(synth::thud(0.10, 700.0, 190.0, 9), t, 0.24);
        kit.fx(whistle(0.16, 900.0, 1500.0), t + 0.09, 0.035);
        let calls = synth::lp(&moo(43.0, 0.9, &MOO), 420.0, 2);
        kit.fx(calls, t + 1.0 * beat, 0.32);
        let mut n = 0;
        while t + (2.5 + f64::from(n)) * g.beat < g.t_glide - 0.2 {
            kit.fx(
                rustle(0.13, 400.0, 1500.0, 30.0, 90 + n as u64 % 3),
                t + (2.5 + f64::from(n)) * g.beat,
                0.24,
            );
            n += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A moo goes up a fifth and sags, starts and ends at nothing, and is as loud as it should be.
    #[test]
    fn a_moo_is_a_moo() {
        let x = moo(43.0, 1.0, &MOO);
        let peak = x.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        assert!((0.2..1.0).contains(&peak), "{peak}");
        assert!(x[0].abs() < 1e-3 && x[x.len() - 1].abs() < 1e-3);
        // its pitch: how far it must be moved to lie on itself again
        let pitch = |a: f64| {
            let y = &x[samples(a)..samples(a + 0.06)];
            let like = |lag: usize| y.iter().zip(&y[lag..]).map(|(p, q)| p * q).sum::<f64>() / (y.len() - lag) as f64;
            let (lo, hi) = (samples(1.0 / 240.0), samples(1.0 / 75.0));
            let best = (lo..hi).max_by(|&p, &q| like(p).total_cmp(&like(q))).unwrap();
            SRF / best as f64
        };
        let (low, high) = (pitch(0.03), pitch(0.45));
        assert!(
            (95.0..125.0).contains(&low) && (138.0..156.0).contains(&high),
            "{low} {high}"
        );
    }

    /// Its noises have no edge to click.
    #[test]
    fn its_noises_begin_and_end_at_nothing() {
        for x in [
            bell(0.3, 1.0),
            knock(700.0, 0.1, 3),
            rustle(0.3, 900.0, 5000.0, 40.0, 4),
            boing(50.0, 0.5),
            whistle(0.4, 1400.0, 400.0),
            curved(&bell(0.5, 1.0), &MOO, 0.4),
        ] {
            assert!(x.iter().all(|v| v.is_finite()) && x.iter().any(|v| v.abs() > 0.02));
            assert!(x[0].abs() < 1e-3 && x[x.len() - 1].abs() < 1e-3);
        }
    }

    /// The taps of the spinning wreck come faster and faster, and end when it lies.
    #[test]
    fn a_dropped_lid_taps_faster_and_faster() {
        let q = finish::loss(50.0, 57.0, 0.45);
        let taps = q.taps();
        assert!(taps.len() > 6 && taps.windows(2).all(|w| w[1] > w[0]));
        assert!(taps[2] - taps[1] > 3.0 * (taps[taps.len() - 1] - taps[taps.len() - 2]));
        assert!(taps[taps.len() - 1] <= q.land + q.spin + 1e-9 && q.bite > q.land + q.spin && q.tik > q.bite);
        assert!(q.tik < 57.0, "{}", q.tik);
    }
}
