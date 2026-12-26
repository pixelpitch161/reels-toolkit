//! BASS DRUM's second form (`bf_sim::brain::bdrum`, drawn in `kick`), heard. Two hands play all of it, as in Mozart's day: a big beater and a bundle of
//! twigs. The beater plays the player: "tip-tap" the touches, "DOOM" the planted foot, a tick, and the KICK; the drum gets deeper with every
//! goal ([`Drum::note`]). The twigs play the stands: they clap the score. A dive bends (the skin goes slack, and tears rain on the canvas), the referee whistles, a
//! card is one dead flat smack.
//!
//! SUDDEN DEATH is that same groove in slow motion: tip-tap ... DOOM ... tick, then nothing at all for a beat ([`BassDrumSound::hold_breath`] keeps
//! the whole band quiet), and all its drums at once. When it is really hurt it makes no sound.
//!
//! A bass drum has nothing a phone could play: every stroke has a slap of felt and a knock at 200 Hz over it ([`slap`]).

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, clank, noise_seed, roar};
use bf_sound::synth::{self, FILTER_O};
use bf_sound::traits::{Played, Sound};

use super::super::kick::ends;
use super::{BassDrumSound, H, bad};

/// A stroke with a hand on the skin: it does not ring at all.
const TAP: f64 = 0.0;
/// A stroke nobody chokes.
const FREE: f64 = 9.0;

fn samples(seconds: f64) -> usize {
    (seconds.max(0.001) * SRF) as usize
}

/// What of every stroke a phone can play: the felt's slap, and a knock.
fn slap(w: f64, seed: u64) -> Vec<f64> {
    let n = samples(0.14);
    let felt = synth::bp(&synth::noise(seed, n), 1100.0, 4200.0, FILTER_O);
    synth::tt(n)
        .iter()
        .zip(&felt)
        .map(|(&t, v)| {
            let knock = dmath::sin(2.0 * PI * (210.0 + 90.0 * dmath::exp(-t / 0.012)) * t) * dmath::exp(-t / 0.03);
            (1.3 * w * v * dmath::exp(-t / 0.009) + 0.6 * knock) * (t / 0.0008).min(1.0)
        })
        .collect()
}

/// A stud on the canvas, a stick on the hoop: a dry tick.
fn tick(f: f64, seed: u64) -> Vec<f64> {
    let n = samples(0.05);
    let click = synth::bp(&synth::noise(seed, n), 2200.0, 7000.0, FILTER_O);
    synth::tt(n)
        .iter()
        .zip(&click)
        .map(|(&t, v)| v * dmath::exp(-t / 0.004) + 0.5 * dmath::sin(2.0 * PI * f * t) * dmath::exp(-t / 0.011))
        .collect()
}

/// The twigs dragged over the skin, `dur` long: the net, a slide, the grass rolling out. It rustles `rate` times a second.
fn drag(dur: f64, rate: f64, seed: u64) -> Vec<f64> {
    let n = samples(dur);
    let x = synth::bp(&synth::noise(seed, n), 1500.0, 6500.0, FILTER_O);
    synth::tt(n)
        .iter()
        .zip(&x)
        .map(|(&t, v)| {
            let u = t / dur;
            let twig = 0.55 + 0.45 * dmath::sin(2.0 * PI * rate * t * (1.2 - 0.4 * u));
            v * twig * (u * 14.0).min(1.0) * (1.0 - u)
        })
        .collect()
}

/// A skin that is struck and let go slack at once: its note bends from `hi` Hz down to `lo`, wobbling. (Nothing in it is a voice.)
fn bend(dur: f64, hi: f64, lo: f64, seed: u64) -> Vec<f64> {
    /// A round skin's first modes, how loud each is and how much sooner than the first it is gone.
    const MODES: [(f64, f64, f64); 5] = [
        (1.0, 1.0, 1.0),
        (1.594, 0.75, 1.5),
        (2.136, 0.5, 2.1),
        (2.653, 0.32, 2.8),
        (3.156, 0.2, 3.6),
    ];
    let n = samples(dur);
    let slap = synth::bp(&synth::noise(seed, n), 700.0, 4200.0, FILTER_O);
    let mut ph = 0.0;
    synth::tt(n)
        .iter()
        .zip(&slap)
        .map(|(&t, v)| {
            let u = t / dur;
            let slide = (1.0 - dmath::exp(-u * 3.4)) / (1.0 - dmath::exp(-3.4));
            let f = hi * dmath::pow(lo / hi, slide) * (1.0 + 0.03 * dmath::sin(2.0 * PI * 7.0 * t) * u);
            ph += 2.0 * PI * f / SRF;
            let x: f64 = MODES
                .iter()
                .map(|&(r, a, q)| a * dmath::exp(-2.6 * q * u) * dmath::sin(ph * r))
                .sum();
            (0.42 * x + 0.9 * v * dmath::exp(-t / 0.012)) * (t / 0.002).min(1.0) * ((1.0 - u) / 0.2).min(1.0)
        })
        .collect()
}

/// Tears that rain on the canvas: `n` drops, each a tiny blip that goes up.
fn drops(dur: f64, n: usize, seed: u64) -> Vec<f64> {
    let mut out = vec![0.0; samples(dur + 0.06)];
    let long = samples(0.045);
    for i in 0..n {
        // (scattered without dice: the same drops in every render)
        let q = (0.618 * (i as f64 + 1.0) + 0.137 * seed as f64).fract();
        let from = samples(dur * (i as f64 + 0.7 * q) / n as f64);
        let f = 1250.0 + 1500.0 * q;
        for (j, &t) in synth::tt(long).iter().enumerate() {
            let u = t / 0.045;
            let blip = dmath::sin(2.0 * PI * f * t * (1.0 + 0.5 * u)) * dmath::exp(-u * 4.0) * (u * 12.0).min(1.0);
            if let Some(x) = out.get_mut(from + j) {
                *x += blip * (0.5 + 0.5 * (1.0 - q));
            }
        }
    }
    out
}

/// The referee's whistle: a pea in it.
fn whistle(dur: f64, seed: u64) -> Vec<f64> {
    let n = samples(dur);
    let air = synth::bp(&synth::noise(seed, n), 1800.0, 5200.0, FILTER_O);
    let mut ph = 0.0;
    synth::tt(n)
        .iter()
        .zip(&air)
        .map(|(&t, v)| {
            let pea = 0.5 + 0.5 * dmath::sin(2.0 * PI * 36.0 * t);
            let f = 2240.0 + 190.0 * pea;
            ph += 2.0 * PI * f / SRF;
            let env = (t / 0.008).min(1.0) * ((dur - t) / 0.03).clamp(0.0, 1.0);
            (dmath::sin(ph) + 0.25 * dmath::sin(2.02 * ph) + 0.5 * v) * (0.35 + 0.65 * pea) * env * 0.6
        })
        .collect()
}

/// Something wet and flat hits a pane of glass, and the pane cracks.
fn splat(seed: u64) -> Vec<f64> {
    let n = samples(0.7);
    let wet = synth::lp(&synth::noise(seed, n), 900.0, FILTER_O);
    let bright = synth::bp(&synth::noise(seed + 1, n), 3000.0, 9500.0, FILTER_O);
    synth::tt(n)
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            let flat = 2.6 * wet[i] * dmath::exp(-t / 0.03);
            let mut x = flat;
            // three cracks run through it, each a click and a few high rings
            for (j, at) in [0.004, 0.075, 0.135].into_iter().enumerate() {
                let s = t - at;
                if s > 0.0 {
                    x += 0.7 * bright[i] * dmath::exp(-s / 0.012);
                    for (r, d) in [(1.0, 0.09), (1.47, 0.07), (2.09, 0.05)] {
                        let f = (2650.0 + 410.0 * j as f64) * r;
                        x += 0.16 * dmath::sin(2.0 * PI * f * s) * dmath::exp(-s / d);
                    }
                }
            }
            x
        })
        .collect()
}

/// It is pulled down a pane of glass, and that squeaks.
fn squeak(dur: f64) -> Vec<f64> {
    let n = samples(dur);
    let mut ph = 0.0;
    synth::tt(n)
        .iter()
        .map(|&t| {
            let u = t / dur;
            // it sticks and slips, twice
            let slip = dmath::sin(2.0 * PI * 2.0 * u);
            let f = 1500.0 - 520.0 * u + 160.0 * slip;
            ph += 2.0 * PI * f / SRF;
            let grain = 0.6 + 0.4 * dmath::sin(2.0 * PI * 58.0 * t);
            let env = (t / 0.02).min(1.0) * ((dur - t) / 0.05).clamp(0.0, 1.0) * (0.55 + 0.45 * slip.abs());
            (dmath::sin(ph) + 0.35 * dmath::sin(2.0 * ph)) * grain * env
        })
        .collect()
}

/// A skin torn off its hoop.
fn rip(dur: f64, seed: u64) -> Vec<f64> {
    let n = samples(dur);
    let x = synth::bp(&synth::noise(seed, n), 900.0, 6000.0, FILTER_O);
    synth::tt(n)
        .iter()
        .zip(&x)
        .map(|(&t, v)| {
            let u = t / dur;
            // lug after lug, faster and faster
            let lug = (dmath::sin(2.0 * PI * (24.0 * t + 90.0 * t * t)) * 3.0).clamp(-1.0, 1.0);
            v * (0.55 + 0.45 * lug) * (0.5 + 0.5 * u) * ((1.0 - u) / 0.08).min(1.0)
        })
        .collect()
}

/// Where a spot of the ring sounds.
fn pan_of(x: f64, z: f64) -> f64 {
    ((x - z) * std::f64::consts::FRAC_1_SQRT_2 / 2.9).clamp(-1.0, 1.0) * 0.4
}

/// A stretch in which the hall is quiet.
struct Dip {
    from: f64,
    to: f64,
    /// How loud it stays.
    left: f64,
    /// The drum too: nobody makes a sound.
    all: bool,
}

impl Dip {
    fn new(from: f64, to: f64, left: f64, all: bool) -> Dip {
        Dip { from, to, left, all }
    }

    /// Quickly down, and back in 8 ms.
    fn on(&self, bus: &mut [[f64; 2]]) {
        let at = |t: f64| ((t.max(0.0) * SRF) as usize).min(bus.len());
        let (i0, i1) = (at(self.from), at(self.to));
        let n = i1.saturating_sub(i0);
        for (i, s) in bus.iter_mut().skip(i0).take(n).enumerate() {
            let into = dmath::exp(-(i as f64) / SRF / 0.03);
            let back = 1.0 - (n - i) as f64 / SRF / 0.008;
            let g = self.left + (1.0 - self.left) * into.max(back.max(0.0));
            s[0] *= g;
            s[1] *= g;
        }
    }
}

/// The part's pen for one fight.
struct Drum<'a, 'c> {
    part: &'a BassDrumSound,
    ctx: &'a MusicCtx<'c>,
    mix: &'a mut Mix,
    bus: String,
    /// When each of its goals was scored.
    goals: Vec<f64>,
}

impl Drum<'_, '_> {
    /// The drum it plays at `t`: a chord tone, lower with every goal it has scored; the last is kept for SUDDEN DEATH.
    fn note(&self, t: f64) -> Result<i32, MusicError> {
        let n = self.goals.iter().filter(|&&g| g <= t + 1e-6).count();
        self.drum(t, n.min(3))
    }

    /// Drum `i` of its five, 0 the smallest: the fifth, the third, the root, the fifth under that, the root an octave down.
    fn drum(&self, t: f64, i: usize) -> Result<i32, MusicError> {
        let lo = self.part.register(self.ctx).0;
        let r = self.part.root_of(self.ctx, t)?;
        let pcs = self.ctx.harmony.chord_pcs(self.ctx.harmony.chord_at(t)).map_err(bad)?;
        // the chord's tones from an octave over the root down
        let tones: Vec<i32> = (lo..r + 12)
            .rev()
            .filter(|m| pcs.contains(&m.rem_euclid(12)) && *m < r + 10)
            .collect();
        let at = tones.iter().position(|&m| m == r).unwrap_or(0);
        let want = (at + i).saturating_sub(2).min(tones.len().saturating_sub(1));
        Ok(tones.get(want).copied().unwrap_or(r))
    }

    fn fx(&mut self, x: Vec<f64>, t: f64, g: f64, pan: f64) {
        self.mix.place("fx", &Sig::Mono(x), t, g, pan);
    }

    /// One stroke on note `m`, `w` heavy (1 is the KICK): it rings for `ring` seconds, and then a hand is laid on the skin ([`TAP`]: the hand
    /// is there from the start). So every stroke of the groove stands alone.
    fn stroke(&mut self, m: i32, t: f64, w: f64, ring: f64) -> Played {
        let open = ring > TAP;
        let vel = if open { 1.0 } else { 0.7 };
        let x = self.part.hit(self.ctx, f64::from(m), vel, open, 0.09)?;
        let (mut sig, g) = self.part.col(self.ctx, &x, t, 1.0)?;
        if open {
            let from = samples(ring);
            for (i, v) in sig.iter_mut().enumerate().skip(from) {
                *v *= dmath::exp(-((i - from) as f64) / (0.045 * SRF));
            }
        }
        let pan = self.part.pan();
        self.mix.place(&self.bus, &Sig::Mono(sig), t, 0.72 * w * g, pan);
        let seed = noise_seed(H, t * 19.0)?;
        self.fx(slap(w, seed), t, 0.30 * w, pan);
        Ok(())
    }

    /// The KICK: the beater goes through it.
    fn kick(&mut self, m: i32, t: f64, w: f64, ring: f64, pan: f64) -> Played {
        self.stroke(m, t, w, ring)?;
        let seed = noise_seed(H, t * 23.0)?;
        self.fx(synth::thud(0.35, 170.0, 42.0, seed), t, 0.30 * w, pan);
        // the crack of the boot
        let n = samples(0.09);
        let x = synth::bp(&synth::noise(seed + 3, n), 700.0, 3400.0, FILTER_O);
        let crack = synth::tt(n)
            .iter()
            .zip(&x)
            .map(|(&t, v)| v * dmath::exp(-t / 0.014))
            .collect();
        self.fx(crack, t, 0.42 * w, pan);
        Ok(())
    }

    /// The card: one dead flat smack.
    fn smack(&mut self, t: f64, w: f64, pan: f64) -> Played {
        let seed = noise_seed(H, t * 29.0)?;
        let n = samples(0.12);
        let x = synth::bp(&synth::noise(seed, n), 500.0, 5000.0, FILTER_O);
        let flat = synth::tt(n)
            .iter()
            .zip(&x)
            .map(|(&t, v)| v * dmath::exp(-t / 0.02) * 1.4)
            .collect();
        self.fx(flat, t, 2.0 * w, pan);
        self.fx(synth::thud(0.22, 210.0, 70.0, seed + 1), t, 0.34 * w, pan);
        let m = self.note(t)?;
        self.stroke(m, t, 0.6 * w, TAP)
    }

    /// The stands clap `n` times.
    fn claps(&mut self, t: f64, n: usize, step: f64) {
        for i in 0..n {
            for (dt, pan) in [(0.0, -0.45), (0.012, 0.4), (0.021, 0.0)] {
                self.fx(synth::clap(), t + step * i as f64 + dt, 0.34, pan);
            }
        }
    }

    /// The stands: they cheer, or they gasp (`cut`: it stops short).
    fn stands(&mut self, t: f64, dur: f64, g: f64, cut: Option<f64>) -> Played {
        let mut x = roar(dur, noise_seed(H, t * 31.0)?)?;
        if let Some(c) = cut {
            for (i, v) in x.iter_mut().enumerate() {
                let s = i as f64 / SRF - c;
                if s > 0.0 {
                    *v *= dmath::exp(-s / 0.03);
                }
            }
        }
        self.fx(x, t, g, 0.0);
        Ok(())
    }

    /// It makes a scene, `loud` of three: its skin goes slack with a wobble, and the tears rain.
    fn wails(&mut self, t: f64, loud: usize, pan: f64) {
        let i = loud.min(3) as f64;
        self.fx(
            bend(0.40 + 0.07 * i, 330.0 + 45.0 * i, 105.0, 101 + loud as u64),
            t,
            0.46 + 0.10 * i,
            pan,
        );
        self.fx(
            drops(0.42, 5 + 3 * loud.min(3), 7 + loud as u64),
            t + 0.06,
            0.10 + 0.03 * i,
            pan,
        );
    }

    /// "Tip-tap": two touches of the ball; under a slide the twigs.
    fn touch(&mut self, e: &Event, sliding: bool) -> Played {
        let (t, beat) = (self.ctx.q16(e.t), self.ctx.show.grid.beat);
        let m = self.drum(t, 0)?;
        if sliding {
            self.fx(
                drag(1.4 * beat, 26.0, noise_seed(H, t * 7.0)?),
                t,
                0.36,
                self.part.pan(),
            );
        } else {
            self.stroke(m, t, 0.38, TAP)?;
            self.stroke(m, t + 0.5 * beat, 0.42, TAP)?;
        }
        Ok(())
    }

    /// The groove: what `mine` says it does, up to the K.O.
    #[allow(clippy::too_many_lines)]
    fn groove(&mut self, mine: &[&Event]) -> Played {
        let beat = self.ctx.show.grid.beat;
        let s16 = self.ctx.show.grid.s16;
        let me = self.part.pan();
        for (i, e) in mine.iter().enumerate() {
            let t = self.ctx.q16(e.t);
            let at = |i: usize| pan_of(e.f(i), e.f(i + 1));
            match e.kind.as_str() {
                "bd_tap" => self.touch(e, false)?,
                "bd_slide" => self.touch(e, true)?,
                "bd_play" => {
                    // DOOM: the foot beside the ball; then a tick, just before the blow (not when it is broken off before)
                    let (plant, kick) = (self.ctx.q16(e.f(9)), self.ctx.q16(e.f(10)));
                    let on = mine[i..]
                        .iter()
                        .take_while(|q| q.t < e.f(10) + 0.2)
                        .any(|q| matches!(q.kind.as_str(), "bd_kick" | "bd_air"));
                    if on {
                        let m = self.note(plant)?;
                        self.stroke(m, plant, 0.62, 0.6 * beat)?;
                        self.fx(tick(900.0, 11), kick - s16, 0.40, me);
                    }
                }
                "bd_kick" => {
                    let m = self.note(t)?;
                    self.kick(m, t, 1.0, 0.8 * beat, at(3))?;
                    let seed = noise_seed(H, t * 3.0)?;
                    self.fx(synth::whoosh(0.30, 500.0, 2600.0, false, seed), t + 0.09, 0.10, at(3));
                }
                "bd_air" => {
                    // the KICK everybody waits for is not there: a hole, and it lands on its seat
                    self.fx(
                        synth::whoosh(0.32, 400.0, 1500.0, false, noise_seed(H, t)?),
                        t,
                        0.13,
                        me,
                    );
                    let m = self.drum(t, 0)?;
                    self.stroke(m, t + beat, 0.5, TAP)?;
                    self.fx(tick(620.0, 5), t + 1.5 * beat, 0.2, me);
                }
                "bd_in" => {
                    self.fx(drag(0.42, 34.0, noise_seed(H, t * 5.0)?), t, 0.48, at(3));
                    self.fx(synth::thud(0.16, 190.0, 80.0, 21), t, 0.16, at(3));
                    self.stands(t, 1.5, 0.30, None)?;
                }
                "bd_score" => {
                    // one clap for one goal, two for two: on the 8ths, and closer when there are many
                    let n = e.i(3).clamp(1, 6) as usize;
                    let step = if n <= 3 { 2.0 * s16 } else { s16 };
                    self.claps(t, n, step);
                }
                "bd_post" => {
                    let tang = clank(
                        62.0,
                        noise_seed(H, t)?,
                        1.1,
                        &[(1.0, 0.45), (2.76, 0.35), (5.4, 0.22), (8.93, 0.1)],
                    )?;
                    self.fx(tang, t, 0.30, at(3));
                    self.stands(t + 0.04, 0.8, 0.24, Some(0.36))?;
                }
                "bd_wide" => {
                    let m = self.drum(t, 0)?;
                    self.stroke(m, t, 0.4, TAP)?;
                    // and its skin sags
                    self.fx(bend(0.6, 260.0, 110.0, 111), t + 0.05, 0.30, 0.0);
                    self.stands(t, 0.9, 0.18, Some(0.6))?;
                }
                "bd_bonk" => {
                    // the ball comes back, on its head: a bucket
                    self.fx(tick(410.0, 6), t, 0.42, me);
                    self.fx(synth::thud(0.12, 420.0, 250.0, 31), t, 0.34, me);
                    for j in 0..3 {
                        self.fx(
                            tick(1500.0 + 260.0 * f64::from(j), 7),
                            t + s16 * f64::from(j + 2),
                            0.10,
                            me,
                        );
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// FOUL PLAY: a scene on every beat, each louder; trrrt; the smack; and it is up, perfectly fine.
    fn foul(&mut self, mine: &[&Event]) -> Played {
        let beat = self.ctx.show.grid.beat;
        let me = self.part.pan();
        let until = |t: f64, kinds: &[&str]| {
            mine.iter()
                .find(|q| q.t > t + 1e-6 && kinds.contains(&q.kind.as_str()))
                .map(|q| q.t)
        };
        for e in mine {
            let t = self.ctx.q16(e.t);
            match e.kind.as_str() {
                "bdf_start" => {
                    // the softest touch of the fight
                    self.fx(tick(1100.0, 9), t, 0.14, me);
                    let first = usize::from(e.i(5) == 0);
                    let broken = until(e.t, &["bd_break"]).unwrap_or(f64::INFINITY);
                    for i in 0..3 {
                        let at = e.f(6) + i as f64 * beat;
                        if at <= e.f(7) - 0.3 * beat && at < broken && at <= self.ctx.show.t_ko {
                            self.wails(at, i + first, me);
                            // and it thumps over the canvas, over and over
                            let m = self.drum(at, 1)?;
                            self.stroke(m, at + 0.5 * beat, 0.3, TAP)?;
                        }
                    }
                }
                "bdf_whistle" => {
                    let pan = pan_of(e.f(3), e.f(4));
                    let red = e.i(9) != 0;
                    self.fx(synth::thud(0.14, 150.0, 60.0, 41), e.t - 0.03, 0.18, pan);
                    self.fx(whistle(0.17, 42), t, 0.62, pan);
                    self.fx(whistle(if red { 0.42 } else { 0.24 }, 43), t + 0.21, 0.68, pan);
                    // the card comes up: two ticks
                    if until(e.t, &["bdf_slap", "bd_break"]).is_some_and(|q| q > e.f(7)) {
                        self.fx(tick(1300.0, 12), e.f(7) - 0.06, 0.16, pan);
                        self.fx(tick(1750.0, 13), e.f(7), 0.2, pan);
                    }
                }
                "bdf_slap" => {
                    let red = e.i(5) != 0;
                    let pan = pan_of(e.f(3), e.f(4));
                    if e.i(6) != 0 {
                        self.smack(t, if red { 1.35 } else { 1.0 }, pan)?;
                        if red {
                            let m = self.drum(t, 3)?;
                            self.kick(m, t, 0.8, FREE, pan)?;
                        }
                        self.claps(t + beat, if red { 3 } else { 1 }, 0.5 * beat);
                    } else {
                        self.fx(synth::whoosh(0.2, 500.0, 1800.0, false, 44), t, 0.14, pan);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// DRUM HEAD: the chip, two taps of its foot, a roll out of nothing, BOOM; and the glass.
    fn head(&mut self, mine: &[&Event]) -> Played {
        let beat = self.ctx.show.grid.beat;
        let me = self.part.pan();
        for (i, e) in mine.iter().enumerate() {
            let t = self.ctx.q16(e.t);
            match e.kind.as_str() {
                "bdh_chip" => {
                    let m = self.drum(t, 0)?;
                    self.stroke(m, t, 0.55, TAP)?;
                    // they go up, and stay away: a whistle that gets thinner
                    let n = samples(1.2);
                    let mut ph = 0.0;
                    let up = synth::tt(n)
                        .iter()
                        .map(|&s| {
                            ph += 2.0 * PI * (520.0 + 900.0 * s) / SRF;
                            dmath::sin(ph) * (s / 0.03).min(1.0) * dmath::exp(-s / 0.35)
                        })
                        .collect();
                    self.fx(up, t + 0.02, 0.10, me);
                    // the roll that grows under its waiting (when it comes to the blow)
                    let boom = e.f(7);
                    let comes = mine[i..]
                        .iter()
                        .any(|q| q.kind == "bdh_boom" && (q.t - boom).abs() < 0.2);
                    let from = boom - 2.0 * beat;
                    if comes && from > t {
                        let m = self.drum(from, 2)?;
                        let mut x = self.part.roll(self.ctx, f64::from(m), 1.9 * beat, 0.62)?.to_vec();
                        // (its last stroke is a BOOM of its own: left to the head's)
                        let end = samples(1.78 * beat);
                        for (j, v) in x.iter_mut().enumerate() {
                            *v *= if j >= end { 0.0 } else { j as f64 / end as f64 };
                        }
                        self.mix.place(&self.bus, &Sig::Mono(x), from, 0.42, me);
                    }
                }
                "bdh_tok" => {
                    self.fx(tick(760.0, 14), t, 0.6, me);
                    self.fx(tick(760.0, 14), t + 0.25 * beat, 0.3, me);
                }
                "bdh_boom" => {
                    // the only stroke of the fight that nobody chokes
                    let (a, b) = (self.drum(t, 3)?, self.drum(t, 1)?);
                    self.kick(a, t, 1.25, FREE, me)?;
                    self.stroke(b, t + 0.006, 0.6, FREE)?;
                    self.fx(
                        synth::whoosh((e.f(5) - e.t).clamp(0.08, 0.5), 400.0, 2400.0, true, 51),
                        e.t,
                        0.2,
                        0.0,
                    );
                    if e.f(5) <= self.ctx.show.t_ko + 0.01 {
                        self.fx(splat(52), e.f(5), 0.62, 0.0);
                        self.fx(synth::thud(0.3, 240.0, 60.0, 53), e.f(5), 0.36, 0.0);
                    }
                    if e.f(6) <= self.ctx.show.t_ko {
                        self.fx(squeak((e.f(7) - e.f(6)).clamp(0.1, 1.5)), e.f(6), 0.15, 0.0);
                    }
                }
                "bdh_land" => {
                    let m = self.drum(t, 0)?;
                    self.stroke(m, t, 0.6, TAP)?;
                    self.fx(synth::thud(0.3, 200.0, 60.0, 54), t, 0.3, pan_of(e.f(3), e.f(4)));
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// SUDDEN DEATH: the groove in slow motion.
    fn penalty(&mut self, mine: &[&Event]) -> Played {
        let s16 = self.ctx.show.grid.s16;
        let beat = self.ctx.show.grid.beat;
        let me = self.part.pan();
        let t_ko = self.ctx.show.t_ko;
        for e in mine {
            let t = self.ctx.q16(e.t);
            match e.kind.as_str() {
                "bds_start" => {
                    let m = self.drum(t, 3)?;
                    self.stroke(m, t, 0.8, TAP)?;
                }
                "bds_whistle" => {
                    for (i, dur) in [0.13, 0.13, 0.42].into_iter().enumerate() {
                        self.fx(whistle(dur, 61 + i as u64), t + s16 * i as f64 * 1.5, 0.6, 0.3);
                    }
                }
                "bds_grass" => {
                    let long = (e.f(4) - e.f(3)).clamp(0.2, 2.5);
                    self.fx(drag(1.1 * long, 17.0, 64), e.f(3), 0.40, 0.0);
                    self.fx(synth::thud(0.25, 130.0, 50.0, 65), e.f(4), 0.24, -0.2);
                }
                "bds_grow" => {
                    // a bigger boot is a bigger drum
                    let i = e.i(3).clamp(1, 3) as usize;
                    let m = self.drum(t, i + 1)?;
                    self.stroke(m, t, 0.62 + 0.12 * i as f64, 1.1 * beat)?;
                    let m = self.drum(t, i)?;
                    self.stroke(m, t - 0.5 * s16, 0.3, TAP)?;
                    self.fx(
                        clank(74.0 + 5.0 * i as f64, 66, 0.5, &[(1.0, 0.2), (2.76, 0.12), (5.4, 0.06)])?,
                        t,
                        0.09,
                        me,
                    );
                }
                // tip-tap ... and DOOM
                "bds_plant" => {
                    let small = self.drum(t, 0)?;
                    self.stroke(small, t - 2.0 * s16, 0.4, TAP)?;
                    self.stroke(small, t - s16, 0.46, TAP)?;
                    let m = self.drum(t, 4)?;
                    self.stroke(m, t, 1.0, 0.8 * beat)?;
                }
                // only a tick: the boot is there, and nothing happens
                "bds_kick" => self.fx(tick(900.0, 11), t, 0.7, 0.0),
                "bds_gone" => {
                    for i in 0..5 {
                        let m = self.drum(t, i)?;
                        self.stroke(m, t + 0.004 * i as f64, if i == 4 { 1.2 } else { 0.42 }, 0.5 * beat)?;
                    }
                    let m = self.drum(t, 4)?;
                    self.kick(m, t, 1.3, 0.5 * beat, 0.0)?;
                    self.fx(synth::whoosh(0.7, 300.0, 4200.0, true, 67), t + 0.05, 0.16, 0.3);
                    self.fx(rip(0.16, 68), t + 0.12, 0.3, 0.3);
                    self.fx(synth::chime(100.0, 0.7), t + 0.95 * beat, 0.05, 0.5);
                }
                "bds_word" => {
                    // G, O, O, O, A, L: down the whole drumline, as the letters stamp themselves down
                    let (a, b) = (e.f(3), e.f(4));
                    for i in 0..6 {
                        let at = a + (b - a) * 0.16 * i as f64;
                        if at <= t_ko {
                            let m = self.drum(at, i * 4 / 5)?;
                            self.stroke(m, at, 0.62, 0.12 * (b - a))?;
                            self.claps(at, 1, 0.1);
                        }
                    }
                    if b <= t_ko + 0.01 {
                        self.fx(synth::whoosh(0.5, 3200.0, 500.0, false, 69), b - 0.5, 0.14, 0.0);
                    }
                }
                "bds_o" => {
                    let m = self.drum(t, 4)?;
                    self.kick(m, t, 1.3, FREE, 0.0)?;
                    let m = self.drum(t, 2)?;
                    self.stroke(m, t, 0.6, FREE)?;
                    self.stands(t, 2.6, 0.32, None)?;
                    self.claps(t + 2.0 * s16, 10, s16);
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// A fall nobody had a part in: the bump, and the scene it makes.
    fn falls(&mut self, f: &ends::Fall, loud: usize, pan: f64) -> Played {
        let m = self.drum(f.down, 1)?;
        self.wails(f.down + 0.05, loud, pan);
        self.stroke(m, f.down + 0.26, 0.55, TAP)?;
        // one eye opens: tick
        self.fx(tick(1900.0, 15), f.peek, 0.12, pan);
        self.fx(tick(2300.0, 16), f.peek + 0.07, 0.14, pan);
        Ok(())
    }
}

impl BassDrumSound {
    /// Whether it fights in its second form here.
    pub(super) fn kicks(&self, ctx: &MusicCtx) -> bool {
        ctx.rec
            .events
            .iter()
            .any(|e| e.kind == "bd_goal" && e.who() == Some(self.k))
    }

    fn form2_pen<'a, 'c>(&'a self, ctx: &'a MusicCtx<'c>, mix: &'a mut Mix) -> Drum<'a, 'c> {
        let goals = ctx
            .rec
            .events
            .iter()
            .filter(|e| e.kind == "bd_score" && e.who() == Some(self.k))
            .map(|e| e.t)
            .collect();
        Drum {
            part: self,
            bus: self.bus(ctx),
            ctx,
            mix,
            goals,
        }
    }

    /// Its events to the K.O.
    fn form2_mine<'e>(&self, ctx: &MusicCtx<'e>) -> Vec<&'e Event> {
        let t_ko = ctx.show.t_ko + 0.01;
        ctx.rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko)
            .filter(|e| e.who() == Some(self.k) && e.kind.starts_with("bd"))
            .collect()
    }

    /// The fight.
    pub(super) fn form2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine = self.form2_mine(ctx);
        let mut d = self.form2_pen(ctx, mix);
        d.groove(&mine)?;
        d.foul(&mine)?;
        d.head(&mine)?;
        d.penalty(&mine)
    }

    /// The boot on the VS card.
    pub(super) fn form2_card(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let t = ctx.show.grid.title[1];
        let mut d = self.form2_pen(ctx, mix);
        d.fx(synth::whoosh(0.22, 400.0, 2600.0, true, 71), t - 0.21, 0.14, 0.0);
        let m = d.drum(t, 2)?;
        d.kick(m, t, 0.9, FREE, 0.0)
    }

    /// The count: 3, the goal is there; 2, it falls over; 1, it lies there; and up it gets into the FIGHT!
    pub(super) fn form2_count(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let count = ctx.show.grid.count.map(|c| c.0);
        let mut d = self.form2_pen(ctx, mix);
        let me = self.pan();
        let m = d.drum(count[0], 2)?;
        d.stroke(m, count[0], 0.75, 0.6 * ctx.show.grid.beat)?;
        d.fx(
            clank(55.0, 72, 0.9, &[(1.0, 0.3), (2.76, 0.25), (5.4, 0.15), (8.9, 0.07)])?,
            count[0],
            0.11,
            0.3,
        );
        let f = ends::count_in(&count);
        d.falls(&f, 1, me)?;
        let m = d.drum(count[2], 1)?;
        d.stroke(m, count[2], 0.55, 0.6 * ctx.show.grid.beat)?;
        // it is up again: tip-tap
        let s16 = ctx.show.grid.s16;
        let m = d.drum(count[3], 0)?;
        d.stroke(m, count[3] - 2.0 * s16, 0.45, TAP)?;
        d.stroke(m, count[3] - s16, 0.5, TAP)
    }

    /// The others make room: nobody in the hall breathes in the beat in which the giant boot is at the ball, nor while they hang in the air over
    /// DRUM HEAD, nor when the card is up; and the band plays under the scenes it makes, the grass and the KICK.
    pub(super) fn hold_breath(&self, ctx: &MusicCtx, mix: &mut Mix) {
        let beat = ctx.show.grid.beat;
        let mine = self.form2_mine(ctx);
        let next = |t: f64, kinds: &[&str]| {
            mine.iter()
                .find(|q| q.t > t && kinds.contains(&q.kind.as_str()))
                .map(|q| q.t)
        };
        let own = self.bus(ctx);
        let mut dips = Vec::new();
        for e in &mine {
            match e.kind.as_str() {
                "bds_kick" => {
                    if let Some(z) = next(e.t, &["bds_gone", "bd_break"]) {
                        dips.push(Dip::new(e.t + 0.06, z - 0.012, 0.03, true));
                    }
                }
                "bds_start" => {
                    if let Some(z) = next(e.t, &["bds_plant", "bd_break"]) {
                        dips.push(Dip::new(e.t, z, 0.55, false));
                    }
                }
                "bdh_chip" => {
                    // (the last half beat of the roll: only the roll)
                    if let Some(z) = next(e.t, &["bdh_boom"]) {
                        dips.push(Dip::new(z - 0.75 * beat, z - 0.012, 0.12, false));
                    }
                }
                "bdf_start" => {
                    let z = next(e.t, &["bdf_slap", "bd_break"]).unwrap_or(e.t);
                    dips.push(Dip::new(e.t, z - 0.5 * beat, 0.5, false));
                    if next(e.t, &["bdf_slap"]) == Some(z) {
                        dips.push(Dip::new(z - 0.5 * beat, z - 0.012, 0.06, false));
                    }
                }
                "bd_kick" => dips.push(Dip::new(e.t, e.t + 0.15, 0.6, false)),
                _ => {}
            }
        }
        let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in names {
            let us = name == own || name == "fx";
            let b = mix.gives_way(&name);
            for d in dips.iter().filter(|d| d.all || !us) {
                d.on(b);
            }
        }
    }

    /// It has won: its skin comes off, goes round, lands on it again; and it falls over, with a louder scene each time.
    pub(super) fn form2_won(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let grid = &ctx.show.grid;
        let w = ends::won(ctx.show.t_hs, grid.beat, grid.t_glide);
        let mut d = self.form2_pen(ctx, mix);
        if let Some([off, toss, back]) = w.shirt {
            d.fx(rip(0.5 * grid.beat, 81), off - 0.42 * grid.beat, 0.34, 0.0);
            // POP: a drum without a skin
            d.fx(synth::thud(0.09, 520.0, 330.0, 82), off, 0.42, 0.0);
            let turns = ((toss - off) / grid.beat).round() as i32;
            for i in 0..turns {
                let t = off + f64::from(i) * grid.beat;
                let pan = if i % 2 == 0 { 0.35 } else { -0.35 };
                d.fx(
                    synth::whoosh(0.8 * grid.beat, 350.0, 1300.0, i % 2 == 0, 83 + i as u64),
                    t,
                    0.12,
                    pan,
                );
                // it sounds like a bucket now
                for (at, f) in [(0.0, 380.0), (0.5, 520.0), (0.75, 520.0)] {
                    d.fx(tick(f, 84), t + at * grid.beat, 0.2, 0.0);
                }
            }
            d.fx(
                synth::whoosh((back - toss).max(0.1), 500.0, 1900.0, true, 91),
                toss,
                0.10,
                0.0,
            );
            d.fx(synth::thud(0.1, 460.0, 260.0, 92), back, 0.42, 0.0);
            let m = d.drum(back, 2)?;
            d.stroke(m, back, 0.5, 0.3)?;
        }
        for (i, f) in w.falls.iter().enumerate() {
            d.falls(f, i + 1, 0.0)?;
        }
        Ok(())
    }

    /// It has lost: not a sound from it, for once. A bump; trrrt; the card; much later a boot.
    pub(super) fn form2_lost(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let grid = &ctx.show.grid;
        let w = ends::lost(ctx.show.t_hs, grid.beat, grid.t_glide);
        let mut d = self.form2_pen(ctx, mix);
        d.fx(synth::thud(0.3, 130.0, 45.0, 93), ctx.show.t_hs + 0.42, 0.4, 0.0);
        if let Some([t, up, slap]) = w.card {
            d.fx(whistle(0.17, 94), t, 0.12, 0.0);
            d.fx(whistle(0.26, 95), t + 0.21, 0.14, 0.0);
            d.fx(tick(1750.0, 13), up, 0.18, 0.0);
            let n = samples(0.12);
            let x = synth::bp(&synth::noise(96, n), 500.0, 5000.0, FILTER_O);
            let flat = synth::tt(n)
                .iter()
                .zip(&x)
                .map(|(&t, v)| v * dmath::exp(-t / 0.02) * 1.4)
                .collect();
            d.fx(flat, slap, 0.42, 0.0);
            d.fx(synth::thud(0.22, 210.0, 70.0, 97), slap, 0.26, 0.0);
        }
        if let Some(t) = w.boot {
            d.fx(synth::thud(0.12, 260.0, 110.0, 98), t + 0.42, 0.24, 0.0);
            d.fx(tick(700.0, 14), t + 0.58, 0.2, 0.0);
        }
        Ok(())
    }
}
