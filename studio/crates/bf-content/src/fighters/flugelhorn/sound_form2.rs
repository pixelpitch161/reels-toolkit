//! FLUGELHORN's second form, THE MOTH (`docs/studio/2026-12-23-flugelhorn-rework-design.md`), heard, from the fight's own events.
//!
//! The tune is "Pop Goes the Weasel" (in print by 1853), swung, one line of it to every attack, on its own soft horn. **The horn
//! leaves the last note of a line out: the enemy's glass has it**, because that is where the moth's head is by then. Amber has the
//! first line, yellow the second, white the third, and the POP is the POP. LOOSE THREAD pulls a whole verse apart and its POP is
//! the last stitch; in GLOW UP it is the BZZT; BIG LAMP takes its time over it, and there it is the lamp.
//!
//! What the moth does makes small dry sounds: a switch, wings, wool, silk ([`things`]); metal and glass are the plumber's
//! (`contrabassoon/sound/plumbing.rs`). The band stops for whatever nobody expects ([`Dip`]).

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::loudest;
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Played, Sound};

use super::super::ending::{lost, won};
use super::{FlugelSound, bad};

#[path = "../contrabassoon/sound/plumbing.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod plumbing;

/// The form this file plays.
const FORM: i64 = 2;
/// 1 is the chord's root from here up: the low 5 under it is still a note the horn has.
const HOME: i32 = 57;
/// How loud a note of its tune is on its bus over its loudest stretch of [`EAR`] seconds: 1 as a gain here.
const NOTE: f64 = 0.105;
const EAR: f64 = 0.15;
/// The most one of its own notes may peak at on its bus.
const PEAK: f64 = 0.8;
/// The level of everything that is not a note of its horn.
const FX: f64 = 1.15;

/// The steps of the scale, and the 5 below the 1.
const LOW5: usize = 0;
/// A line of the tune: `(beats into its bar, the step)`; the note on the fourth beat is not here: the glass has it.
type Line = &'static [(f64, usize)];
const LINES: [Line; 3] = [
    &[(0.0, 1), (0.64, 1), (1.0, 2), (1.64, 2), (2.0, 3), (2.34, 5), (2.67, 3)],
    &[(0.0, 1), (0.64, 1), (1.0, 2), (1.64, 2), (2.0, 3)],
    &[(0.0, 1), (0.64, 1), (1.0, 2), (1.64, 2), (2.0, 3), (2.34, 5), (2.67, 3)],
];
/// "... goes the weasel": beats after the POP, which has the 6.
const WEASEL: Line = &[(1.0, 2), (1.64, 4), (2.0, 3), (2.64, 1)];
/// A verse in six beats: what the first two specials sing until their POP.
const VERSE: Line = &[
    (0.0, 1),
    (0.64, 1),
    (1.0, 2),
    (1.64, 2),
    (2.0, 3),
    (2.34, 5),
    (2.67, 3),
    (3.0, 1),
    (3.64, LOW5),
    (4.0, 1),
    (4.34, 1),
    (4.67, 2),
    (5.0, 3),
    (5.34, 5),
    (5.67, 3),
];
/// BIG LAMP's, in long notes, up to the slabs, which have the rest.
const SLOW: Line = &[(0.0, 1), (1.0, 1), (2.0, 2), (3.0, 2), (4.0, 3), (4.67, 5), (5.34, 3)];

/// Everything gives way from `a` to `z`, down to `to`: all but itself, or with `all` itself too.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
    all: bool,
}

/// How long that takes to go and to come back (seconds).
const GO: f64 = 0.06;
const BACK: f64 = 0.03;

impl Dip {
    fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a) / GO).clamp(0.0, 1.0);
        let up = ((t - self.z) / BACK).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// A seed from an event's time.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// How a place in the ring sounds from the front: left to right.
fn pan_of(x: f64, z: f64) -> f64 {
    ((x - z) / 7.0).clamp(-0.6, 0.6)
}

/// What only the moth makes; every one peaks at 0.9 and starts and ends in silence.
mod things {
    use super::{SRF, TAU, dmath, plumbing, synth};

    fn made(secs: f64, f: impl Fn(f64) -> f64) -> Vec<f64> {
        let n = ((secs.clamp(0.01, 6.0) * SRF) as usize).max(16);
        full((0..n).map(|i| f(i as f64 / SRF)).collect())
    }

    /// `x` peaking at 0.9, its two ends faded.
    fn full(mut x: Vec<f64>) -> Vec<f64> {
        let n = x.len();
        let ends = (0.002 * SRF) as usize;
        for i in 0..ends.min(n / 2) {
            let g = i as f64 / ends as f64;
            x[i] *= g;
            x[n - 1 - i] *= g;
        }
        let peak = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
        x.iter_mut().for_each(|v| *v *= 0.9 / peak);
        x
    }

    /// Noise between `lo` and `hi` Hz under `env` (of the time, s).
    fn air(secs: f64, lo: f64, hi: f64, seed: u64, env: impl Fn(f64) -> f64) -> Vec<f64> {
        let n = ((secs.clamp(0.01, 6.0) * SRF) as usize).max(64);
        let x = synth::bp(&synth::noise(seed, n), lo, hi, 2);
        full(x.iter().enumerate().map(|(i, v)| v * env(i as f64 / SRF)).collect())
    }

    /// A switch: the lamp is on (or off: the same, lower). Tic-tac.
    pub(super) fn switch(on: bool, seed: u64) -> Vec<f64> {
        let k = if on { 1.0 } else { 0.72 };
        let mut x = made(0.09, |t| {
            dmath::sin(TAU * 1900.0 * k * t) * dmath::exp(-t / 0.004)
                + 0.7 * dmath::sin(TAU * 740.0 * k * t) * dmath::exp(-t / 0.009)
        });
        let y = made(0.07, |t| {
            dmath::sin(TAU * 2600.0 * k * t) * dmath::exp(-t / 0.003)
                + 0.9 * dmath::sin(TAU * 1130.0 * k * t) * dmath::exp(-t / 0.011)
        });
        plumbing::add(&mut x, &y, 0.026, 1.0);
        let z = air(0.03, 2500.0, 9000.0, seed, |t| dmath::exp(-t / 0.003));
        plumbing::add(&mut x, &z, 0.0, 0.5);
        full(x)
    }

    /// Wings: `rate` beats a second, from `from` to `to` loud.
    pub(super) fn flutter(secs: f64, rate: f64, from: f64, to: f64, seed: u64) -> Vec<f64> {
        air(secs, 260.0, 2400.0, seed, |t| {
            let u = t / secs;
            let beat = (0.5 - 0.5 * dmath::cos(TAU * rate * t)).max(0.0);
            beat * beat * (from + (to - from) * u) * (1.0 - ((u - 0.92) / 0.08).max(0.0))
        })
    }

    /// Something soft lands on something: a head on a bulb, a hug.
    pub(super) fn fwump(seed: u64) -> Vec<f64> {
        let mut x = air(0.24, 120.0, 900.0, seed, |t| {
            (t / 0.012).min(1.0) * dmath::exp(-t / 0.05)
        });
        let y = made(0.24, |t| {
            dmath::sin(TAU * (74.0 + 60.0 * dmath::exp(-t / 0.02)) * t) * dmath::exp(-t / 0.06)
        });
        plumbing::add(&mut x, &y, 0.0, 0.9);
        full(x)
    }

    /// Broken glass, a little of it: `n` splinters.
    pub(super) fn splinters(n: u64, seed: u64) -> Vec<f64> {
        let mut x = air(0.16, 3000.0, 12000.0, seed, |t| dmath::exp(-t / 0.02));
        for i in 0..n {
            let r = |q: u64| {
                let v = dmath::sin((seed + 31 * i) as f64 * 12.9898 + q as f64 * 78.233) * 43758.5453;
                v - v.floor()
            };
            let f = 2300.0 + 3900.0 * r(1);
            let d = 0.02 + 0.05 * r(2);
            let y = made(0.22, |t| dmath::sin(TAU * f * t) * dmath::exp(-t / d));
            plumbing::add(&mut x, &y, 0.02 + 0.42 * r(3) * r(3), 0.14 + 0.2 * r(4));
        }
        full(x)
    }

    /// Dust clapped out of two wings: pof.
    pub(super) fn pof(seed: u64) -> Vec<f64> {
        let mut x = air(0.5, 300.0, 3200.0, seed, |t| {
            (t / 0.003).min(1.0) * (0.75 * dmath::exp(-t / 0.028) + 0.25 * dmath::exp(-t / 0.16))
        });
        let y = made(0.3, |t| {
            dmath::sin(TAU * (60.0 + 90.0 * dmath::exp(-t / 0.03)) * t) * dmath::exp(-t / 0.07)
        });
        plumbing::add(&mut x, &y, 0.0, 0.8);
        full(x)
    }

    /// A row of knitting comes undone: a zip of a dozen stitches.
    pub(super) fn unknit(secs: f64, seed: u64) -> Vec<f64> {
        air(secs, 700.0, 3800.0, seed, |t| {
            let saw = 1.0 - (t * 110.0).fract();
            saw * saw * dmath::sin(0.5 * TAU * (t / secs).min(1.0)).max(0.0)
        })
    }

    /// A thread of wool as tight as it goes, plucked: `f` Hz.
    pub(super) fn thread(f: f64, secs: f64) -> Vec<f64> {
        made(secs, |t| {
            let f = f * (1.0 + 0.05 * dmath::exp(-t / 0.03));
            (1..7)
                .map(|n| dmath::sin(TAU * f * f64::from(n) * t) * dmath::exp(-t * f64::from(n) / 0.12) / f64::from(n))
                .sum()
        })
    }

    /// Silk goes round and round: `laps` of a soft swish.
    pub(super) fn silk(secs: f64, laps: f64, seed: u64) -> Vec<f64> {
        air(secs, 1800.0, 7000.0, seed, |t| {
            let v = 0.5 - 0.5 * dmath::cos(TAU * laps * t / secs);
            v * v
        })
    }

    /// BZZT: the mains, `secs` long.
    pub(super) fn bzzt(secs: f64, seed: u64) -> Vec<f64> {
        let n = synth::noise(seed, (6.0 * SRF) as usize);
        made(secs, |t| {
            let i = ((t * SRF) as usize).min(n.len() - 1);
            let gate = if dmath::sin(TAU * 31.0 * t + 2.0 * dmath::sin(TAU * 7.0 * t)) > -0.35 {
                1.0
            } else {
                0.25
            };
            let saw = |f: f64| 2.0 * (t * f).fract() - 1.0;
            let v = saw(100.0) + 0.7 * saw(201.0) + 0.5 * saw(1203.0) + 0.55 * n[i];
            gate * (v * 1.6).clamp(-1.0, 1.0) * (1.0 - (t / secs) * (t / secs) * (t / secs))
        })
    }

    /// What hums as long as it is on.
    pub(super) fn hum(secs: f64) -> Vec<f64> {
        made(secs, |t| {
            let e = (t / 0.03).min(1.0) * ((secs - t) / 0.05).clamp(0.0, 1.0);
            e * (dmath::sin(TAU * 200.0 * t) + 0.6 * dmath::sin(TAU * 400.0 * t) + 0.35 * dmath::sin(TAU * 800.0 * t))
        })
    }

    /// A wing as big as the ring comes down flat.
    pub(super) fn slab(seed: u64) -> Vec<f64> {
        let mut x = made(0.9, |t| {
            dmath::sin(TAU * (41.0 * t + 1.9 * (1.0 - dmath::exp(-t / 0.035)))) * dmath::exp(-t / 0.2)
        });
        let y = air(0.7, 160.0, 2600.0, seed, |t| {
            (t / 0.002).min(1.0) * (dmath::exp(-t / 0.03) + 0.3 * dmath::exp(-t / 0.2))
        });
        plumbing::add(&mut x, &y, 0.0, 0.8);
        full(x)
    }

    /// Something big comes down from far up: its whistle sinks.
    pub(super) fn whistle(secs: f64) -> Vec<f64> {
        made(secs, |t| {
            let u = t / secs;
            // (the phase of a tone that sinks from 1250 to 420 Hz)
            let p = secs * (1250.0 * u - 415.0 * u * u);
            (dmath::sin(TAU * p) + 0.25 * dmath::sin(2.0 * TAU * p)) * (0.2 + 0.8 * u)
        })
    }
}

/// The notes on a chord: `at(1)` is home, `at(0)` the 5 under it.
#[derive(Clone, Copy, Debug)]
struct Scale([i32; 7]);

impl Scale {
    fn at(&self, step: usize) -> i32 {
        if step == LOW5 {
            self.0[4] - 12
        } else {
            self.0[step.min(7) - 1]
        }
    }
}

/// Where its sounds go.
struct Desk<'a, 'b> {
    ctx: &'a MusicCtx<'b>,
    mix: &'a mut Mix,
    bus: String,
    pp: String,
    pan: f64,
    beat: f64,
    /// Nothing new starts after this.
    end: f64,
}

impl Desk<'_, '_> {
    /// The scale on the chord at `t`.
    fn scale(&self, t: f64) -> Result<Scale, MusicError> {
        let h = &self.ctx.harmony;
        let ch = h.chord_at(t.max(0.0));
        let r = h.root_above(ch, HOME).map_err(bad)?;
        let mut s = [r, r + 2, r + 4, r + 5, r + 7, r + 9, r + 11];
        let up = h.scale_notes(r, r + 11, Some(ch)).map_err(bad)?;
        if up.len() == 7 {
            s.copy_from_slice(&up);
        }
        Ok(Scale(s))
    }

    /// A note of its horn, `dur` seconds long.
    fn horn(&self, m: i32, dur: f64, vel: f64) -> Result<Vec<f64>, MusicError> {
        let dur = round_nd(dur.clamp(0.05, 4.0), 2);
        Ok(self
            .ctx
            .note(&self.pp, f64::from(m), dur, round_nd(dur + 0.2, 2), round_nd(vel, 1))?
            .to_vec())
    }

    /// `x` on its own bus at `t`, `gain` times as loud as a note of its tune.
    fn say(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        let loud = loudest(&x, EAR);
        if t > self.end || loud < 1e-9 {
            return;
        }
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        let g = (gain * NOTE / loud).min(PEAK / peak);
        let bus = self.bus.clone();
        self.mix.place(&bus, &Sig::Mono(x), t, g, self.pan);
    }

    fn note(&mut self, m: i32, t: f64, dur: f64, gain: f64) -> Played {
        if t <= self.end {
            let x = self.horn(m, dur, 0.8)?;
            self.say(x, t, gain);
        }
        Ok(())
    }

    /// `x` on the shared effects at `t`, `gain` loud.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        self.fx_at(x, t, gain, self.pan);
    }

    fn fx_at(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        if t <= self.end {
            self.mix.place("fx", &Sig::Mono(x), t, FX * gain, pan);
        }
    }

    /// The same, stopped at `end` or when the fight is.
    fn fx_until(&mut self, x: Vec<f64>, t: f64, gain: f64, end: f64) {
        let x = plumbing::upto(x, end.min(self.end) - t, 0.04);
        if !x.is_empty() {
            self.fx(x, t, gain);
        }
    }

    /// The enemy's glass has the note `m`: something soft against a bulb.
    fn glass(&mut self, m: i32, t: f64, gain: f64, pan: f64) {
        let seed = seed_at(t);
        self.fx_at(plumbing::ting(f64::from(m + 12), 0.15), t, 0.62 * gain, pan);
        self.fx_at(plumbing::knock(f64::from(m), 0.22, seed), t, 0.5 * gain, pan);
        self.fx_at(things::fwump(seed), t, 0.5 * gain, pan);
    }

    /// A line of the tune from `t0` on, on `s`: what lies between `from` and `stop`.
    fn sing(&mut self, line: Line, s: Scale, (t0, beat): (f64, f64), (from, stop): (f64, f64), gain: f64) -> Played {
        for (i, &(b, step)) in line.iter().enumerate() {
            let t = t0 + b * beat;
            if t < from - 0.03 || t > stop - 0.05 {
                continue;
            }
            let next = line.get(i + 1).map_or(b + 0.8, |n| n.0);
            // short and long: it hops
            let long = if next - b > 0.5 { 0.86 } else { 0.7 };
            let dur = ((next - b) * beat * long).min(stop - t);
            self.note(s.at(step), t, dur, gain * if b.fract() == 0.0 { 1.0 } else { 0.82 })?;
        }
        Ok(())
    }

    /// Everything gives way through `dips`.
    fn hush(&mut self, dips: &[Dip]) {
        let names: Vec<String> = self.mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in names {
            let own = name == self.bus || name == "fx";
            let b = self.mix.gives_way(&name);
            for d in dips.iter().filter(|d| d.all || !own) {
                let i0 = (d.a.max(0.0) * SRF) as usize;
                let i1 = ((((d.z + BACK) * SRF).max(0.0)) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let g = d.gain(i as f64 / SRF);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
    }
}

/// When the first event after `from` of one of `kinds` comes.
fn next(of: &[&Event], from: usize, kinds: &[&str]) -> Option<f64> {
    of[from + 1..]
        .iter()
        .find(|e| kinds.contains(&e.kind.as_str()))
        .map(|e| e.t)
}

impl FlugelSound {
    /// Whether this fight's flugelhorn is the moth.
    pub(super) fn moth(&self, ctx: &MusicCtx) -> bool {
        ctx.rec.form(self.k) == FORM && self.mine(ctx).next().is_some()
    }

    /// What it did up to the K.O.
    fn mine<'a>(&self, ctx: &'a MusicCtx) -> impl Iterator<Item = &'a Event> {
        let (k, t) = (self.k, ctx.show.t_ko + 0.01);
        ctx.rec.events.iter().take_while(move |e| e.t <= t).filter(move |e| {
            e.who() == Some(k)
                && ["fh_", "fha_", "fhb_", "fhc_"].iter().any(|p| e.kind.starts_with(p))
                && e.kind != "fh_pose"
        })
    }

    fn desk<'a, 'b>(&self, ctx: &'a MusicCtx<'b>, mix: &'a mut Mix) -> Desk<'a, 'b> {
        Desk {
            ctx,
            mix,
            bus: self.bus(ctx),
            pp: ctx.cfg[self.k].pp.clone(),
            pan: self.pan(),
            beat: ctx.show.grid.beat,
            end: ctx.show.t_ko + 0.01,
        }
    }

    /// Its name on the card: POP, goes the weasel.
    pub(super) fn moth_named(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        // (a frame late: a click on the video's first sample is a step in its loop)
        let t = t + 0.03;
        let mut d = self.desk(ctx, mix);
        let s = d.scale(t)?;
        let beat = d.beat;
        d.fx(plumbing::cork(420.0, 5), t, 0.5);
        d.fx(things::flutter(0.7, 11.0, 1.0, 0.3, 6), t, 0.3);
        d.note(s.at(6), t, 0.5 * beat, 1.2)?;
        d.sing(WEASEL, s, (t, beat), (t, f64::MAX), 1.1)
    }

    /// The count: it knocks at the light, three times, and the light goes on.
    pub(super) fn moth_counts(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let grid = &ctx.show.grid;
        let mut d = self.desk(ctx, mix);
        for (i, (tc, _)) in grid.count.iter().take(3).enumerate() {
            let s = d.scale(*tc)?;
            d.glass(s.at([1, 2, 3][i]), *tc, 0.6, 0.0);
        }
        d.fx(things::flutter(0.4, 12.0, 0.3, 1.0, 8), grid.t_fight - 0.42, 0.22);
        Ok(())
    }

    /// The fight.
    pub(super) fn moth_fights(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine: Vec<&Event> = self.mine(ctx).collect();
        let mut d = self.desk(ctx, mix);
        let beat = d.beat;
        // the line it is at: what the hit has, and what it is on
        let mut home = d.scale(ctx.show.grid.t_fight)?;
        let mut rung = 1;
        for (j, e) in mine.iter().enumerate() {
            let t = e.t;
            let seed = seed_at(t);
            let pan = |i: usize| pan_of(e.f(i), e.f(i + 1));
            let until = |kinds: &[&str], or: f64| next(&mine, j, kinds).unwrap_or(or);
            match e.kind.as_str() {
                // ---- LAMP
                "fh_click" => {
                    d.fx_at(things::switch(true, seed), t, 0.75, pan(6));
                    d.fx_at(things::hum(0.2), t + 0.03, 0.1, pan(6));
                    if e.i(8) == 3 {
                        // (the same lamp again: the line goes on)
                        continue;
                    }
                    rung = e.i(3).clamp(1, 3);
                    home = d.scale(e.f(4))?;
                    let stop = until(
                        &[
                            "fh_loose",
                            "fh_off",
                            "fh_bonk",
                            "fh_miss",
                            "fha_start",
                            "fhb_start",
                            "fhc_start",
                        ],
                        e.f(5),
                    );
                    d.sing(
                        LINES[rung as usize - 1],
                        home,
                        (e.f(4), beat),
                        (t, stop.min(e.f(5))),
                        1.0,
                    )?;
                }
                "fh_loose" => {
                    // off. It hangs there: two beats of nothing but its wings
                    d.fx(things::switch(false, seed), t, 0.6);
                    let back = e.f(3);
                    d.fx_until(
                        things::flutter((back - t).clamp(0.1, 2.0), 9.0, 0.8, 0.8, seed),
                        t + 0.05,
                        0.2,
                        back,
                    );
                }
                "fh_go" => {
                    let secs = (e.f(7) - t).clamp(0.08, 0.8);
                    d.fx_at(things::flutter(secs, 24.0, 0.4, 1.0, seed), t, 0.34, pan(3));
                }
                "fh_slap" => {
                    d.fx_at(plumbing::knock(f64::from(home.at(3)), 0.14, seed), t, 0.32, pan(3));
                    d.fx_at(things::fwump(seed), t, 0.26, pan(3));
                }
                "fh_bonk" => {
                    let step = if rung == 2 { 1 } else { 1 + 2 * usize::from(e.i(7) == 0) };
                    let big = [0.75, 1.0, 1.15][e.i(7).clamp(0, 2) as usize];
                    d.glass(home.at(step), t, big, pan(3));
                    if e.i(7) > 0 && rung < 3 && t + 0.64 * beat < d.end {
                        // the low 5, as it shakes its head
                        d.note(home.at(LOW5), t + 0.64 * beat, 0.24 * beat, 0.8)?;
                    }
                }
                "fh_hug" => {
                    // it squeezes; the bulb does not like it
                    let secs = (e.f(3) - t).clamp(0.1, 2.0);
                    d.fx(things::fwump(seed + 1), t, 0.4);
                    d.fx_until(plumbing::creak(secs, 14.0, 44.0, true, seed), t + 0.05, 0.36, e.f(3));
                }
                "fh_pop" => {
                    let s = d.scale(t)?;
                    d.fx_at(plumbing::cork(330.0, seed), t, 0.95, pan(3));
                    d.fx_at(things::splinters(16, seed), t, 0.6, pan(3));
                    d.fx_at(synth::thud(0.4, 150.0, 48.0, seed), t, 0.5, pan(3));
                    d.note(s.at(6), t, 0.6 * beat, 1.35)?;
                    // (it finds the rest in the dark, softly; the clap has the 1)
                    let clap = until(&["fh_clap", "fh_off"], t + 2.5 * beat);
                    for (b, step) in [(1.0, 2), (1.5, 4), (2.0, 3)] {
                        if t + b * beat < clap - 0.08 {
                            d.note(s.at(step), t + b * beat, 0.3 * beat, 0.6)?;
                        }
                    }
                }
                "fh_dark" => d.fx(things::switch(false, seed), t, 0.4),
                "fh_clap" => {
                    let s = d.scale(t)?;
                    let hit = e.i(5) == 1;
                    d.fx_at(things::pof(seed), t, if hit { 0.95 } else { 0.55 }, pan(3));
                    d.note(s.at(1), t, 0.5 * beat, if hit { 1.2 } else { 0.7 })?;
                }
                "fh_miss" => d.fx_at(synth::whoosh(0.26, 300.0, 1700.0, false, seed), t, 0.3, pan(3)),
                "fh_post" => {
                    d.fx_at(things::switch(true, seed), t, 0.5, pan(3));
                    d.fx_at(plumbing::clang(620.0, 0.4, seed), t, 0.5, pan(3));
                    d.fx_at(things::fwump(seed), t, 0.5, pan(3));
                    d.note(home.at(LOW5), t, 0.4 * beat, 0.8)?;
                }
                "fh_slam" => d.fx_at(synth::thud(0.22, 160.0, 60.0, seed), t, 0.3, pan(3)),
                "fh_land" => d.fx_at(synth::thud(0.14, 130.0, 70.0, seed), t, 0.18, pan(3)),

                // ---- LOOSE THREAD
                "fha_start" => {
                    let s = d.scale(t)?;
                    let stop = until(&["fha_ping", "fha_post", "fha_end"], t + 6.0 * beat);
                    d.sing(VERSE, s, (e.f(3), e.f(4)), (t, stop), 1.0)?;
                    d.fx(synth::whoosh(beat, 300.0, 1500.0, false, seed), t, 0.26);
                }
                "fha_on" | "fha_post" => {
                    d.fx_at(things::fwump(seed), t, 0.6, pan(3));
                    d.fx_at(things::pof(seed), t, 0.26, pan(3));
                }
                "fha_thread" => d.fx(things::thread(440.0, 0.25), t, 0.36),
                "fha_row" => {
                    let secs = 0.25 * beat;
                    d.fx(things::unknit(secs, seed), t, 0.3 + 0.012 * e.i(3) as f64);
                }
                "fha_sleeve" => {
                    d.fx_at(plumbing::clap(seed), t, 0.42, pan(3));
                    d.fx_at(things::fwump(seed), t, 0.24, pan(3));
                }
                "fha_last" => {
                    // the last stitch holds
                    let ping = e.f(3);
                    d.fx_until(
                        plumbing::creak((ping - t).clamp(0.1, 1.0), 26.0, 70.0, true, seed),
                        t,
                        0.42,
                        ping,
                    );
                    d.fx_until(things::thread(196.0, 0.4), t, 0.4, ping);
                }
                "fha_ping" => {
                    let s = d.scale(t)?;
                    d.fx_at(plumbing::cork(300.0, seed), t, 0.9, pan(3));
                    d.fx_at(
                        things::thread(synth::mtof(f64::from(s.at(6) - 12)), 0.7),
                        t,
                        0.8,
                        pan(3),
                    );
                    d.fx_at(synth::thud(0.3, 170.0, 52.0, seed), t, 0.4, pan(3));
                    d.note(s.at(6), t, 0.6 * beat, 1.35)?;
                    d.sing(WEASEL, s, (t, beat), (t, until(&["fh_click"], f64::MAX)), 1.0)?;
                }

                // ---- GLOW UP
                "fhb_start" => {
                    let s = d.scale(t)?;
                    let t6 = until(&["fhb_bzzt", "fhb_post", "fhb_end"], t + 6.0 * beat);
                    // (without the cocoon it starts in the middle of the verse)
                    let t0 = next(&mine, j, &["fhb_hatch"]).map_or(e.f(3), |h| h - 3.0 * beat);
                    d.sing(VERSE, s, (t0, beat), (t, t6), 0.95)?;
                    let hatch = until(&["fhb_cocoon", "fhb_hatch", "fhb_end"], t + 2.0 * beat);
                    d.fx_until(things::silk((hatch - t).clamp(0.2, 2.0), 5.0, seed), t, 0.34, hatch);
                }
                "fhb_cocoon" => {
                    // it is quiet in there; then it knocks
                    for i in 0..3 {
                        let at = t + (0.35 + 0.2 * f64::from(i)) * beat;
                        d.fx_at(plumbing::knock(62.0, 0.12, seed + i as u64), at, 0.3, pan(3));
                    }
                }
                "fhb_hatch" => {
                    let s = d.scale(t)?;
                    d.fx_at(plumbing::cork(520.0, seed), t, 0.5, pan(3));
                    d.fx_at(things::unknit(0.2, seed), t, 0.4, pan(3));
                    for (i, step) in [1, 3, 5].into_iter().enumerate() {
                        let m = f64::from(s.at(step) + 12);
                        d.fx_at(plumbing::ting(m, 0.0), t + 0.07 * i as f64, 0.36, pan(3));
                    }
                }
                "fhb_lamp" => {
                    let bzzt = until(&["fhb_bzzt", "fhb_post", "fhb_end"], t + 2.5 * beat);
                    d.fx_at(things::switch(true, seed), t, 0.5, pan(3));
                    d.fx_until(things::hum((bzzt - t).clamp(0.1, 4.0)), t + 0.03, 0.26, bzzt);
                    d.fx_until(
                        things::flutter((bzzt - t).clamp(0.1, 4.0), 7.0, 0.7, 1.0, seed),
                        t,
                        0.24,
                        bzzt,
                    );
                }
                "fhb_bzzt" => {
                    let s = d.scale(t)?;
                    d.fx_at(things::bzzt((e.f(5) - t).clamp(0.15, 1.0), seed), t, 0.8, pan(3));
                    d.fx_at(plumbing::cork(260.0, seed), t, 0.6, pan(3));
                    d.note(s.at(6), t, 0.5 * beat, 1.35)?;
                    d.sing(&WEASEL[..1], s, (t, beat), (t, f64::MAX), 1.0)?;
                }
                "fhb_thud" => {
                    d.fx_at(synth::thud(0.4, 140.0, 44.0, seed), t, 0.6, pan(3));
                    d.fx_at(things::fwump(seed), t, 0.4, pan(3));
                }
                "fhb_too" => {
                    // it could have known
                    let s = d.scale(t)?;
                    d.fx_at(things::bzzt(0.22, seed), t, 0.6, pan(3));
                    d.note(s.at(3), t, 0.3 * beat, 0.9)?;
                    d.note(s.at(1), t + 0.64 * beat, 0.5 * beat, 1.0)?;
                }
                "fhb_post" => {
                    let s = d.scale(t)?;
                    d.fx_at(plumbing::cork(520.0, seed), t, 0.5, pan(3));
                    d.fx_at(plumbing::ting(f64::from(s.at(5) + 12), 0.0), t, 0.4, pan(3));
                }

                // ---- BIG LAMP
                "fhc_start" => {
                    let s = d.scale(t)?;
                    let stop = until(&["fhc_slab", "fhc_clap", "fhc_end"], t + 6.0 * beat);
                    d.fx(things::switch(false, seed), t, 0.6);
                    d.sing(SLOW, s, (e.f(3), e.f(4)), (t, stop), 1.15)?;
                    // the night under it
                    let up = until(&["fhc_tilt", "fhc_end"], t + 12.0 * beat);
                    for (i, m) in [s.at(1) - 24, s.at(5) - 24].into_iter().enumerate() {
                        let secs = (up - t).clamp(0.5, 8.0);
                        let x = synth::pad(&[f64::from(m), f64::from(m + 12)], secs, 700.0, 0.6);
                        d.fx_until(x, t, 0.3 - 0.08 * i as f64, up);
                    }
                    d.fx(things::flutter(2.4 * beat, 6.0, 0.9, 0.15, seed), t + 1.5 * beat, 0.24);
                }
                "fhc_tonk" => {
                    // its head against the moon, far up
                    let s = d.scale(t)?;
                    let m = s.at([3, 1, 2][(e.i(3) - 1).rem_euclid(3) as usize]);
                    d.fx_at(plumbing::ting(f64::from(m), 0.5), t, 0.6, 0.0);
                    d.fx_at(plumbing::knock(f64::from(m - 12), 0.4, seed), t, 0.4, 0.0);
                    let down = until(&["fhc_slab", "fhc_clap", "fhc_end"], t + beat);
                    let secs = (down - t).clamp(0.1, 1.2);
                    d.fx_until(synth::whoosh(secs, 90.0, 700.0, true, seed), t, 0.34, down);
                }
                "fhc_slab" => {
                    let s = d.scale(t)?;
                    let hit = e.i(5) == 1;
                    d.fx_at(things::slab(seed), t, if hit { 1.0 } else { 0.7 }, 0.4 * e.f(6));
                    d.note(s.at(1), t, 0.6 * beat, if hit { 1.3 } else { 0.8 })?;
                }
                "fhc_clap" => {
                    let s = d.scale(t)?;
                    let hit = e.i(5) == 1;
                    d.fx(things::slab(seed), t, 1.0);
                    d.fx(things::pof(seed), t, if hit { 1.0 } else { 0.7 });
                    d.note(s.at(LOW5), t, 0.7 * beat, if hit { 1.4 } else { 0.9 })?;
                }
                "fhc_tilt" => {
                    // a screw. It creaks; and then
                    let (falls, crash) = (e.f(3), e.f(4));
                    d.fx(plumbing::clang(1150.0, 0.14, seed), t, 0.4);
                    d.fx_until(
                        plumbing::creak((falls - t).clamp(0.1, 1.0), 16.0, 34.0, false, seed),
                        t + 0.05,
                        0.5,
                        falls,
                    );
                    d.fx_until(things::whistle((crash - falls).clamp(0.1, 1.0)), falls, 0.4, crash);
                }
                "fhc_crash" => {
                    let s = d.scale(t)?;
                    d.fx_at(plumbing::cork(240.0, seed), t, 0.8, pan(3));
                    d.fx_at(things::slab(seed), t, 1.1, pan(3));
                    d.fx_at(things::splinters(40, seed), t, 1.0, pan(3));
                    d.fx_at(plumbing::clang(410.0, 0.7, seed), t, 0.5, pan(3));
                    d.note(s.at(6), t, 0.7 * beat, 1.5)?;
                    d.sing(WEASEL, s, (t, beat), (t, until(&["fh_click"], f64::MAX)), 1.1)?;
                }
                "fhc_hug" => d.fx(things::fwump(seed), t, 0.5),
                "fhc_end" => d.fx(things::switch(false, seed), t, 0.4),
                _ => {}
            }
        }
        Ok(())
    }

    /// Where the band stops.
    fn dips(mine: &[&Event], t_ko: f64) -> Vec<Dip> {
        let mut out: Vec<Dip> = Vec::new();
        let mut add = |a: f64, z: f64, to: f64, all: bool| {
            let z = z.min(t_ko) - 0.004;
            if z > a + 0.05 {
                out.push(Dip { a, z, to, all });
            }
        };
        for (j, e) in mine.iter().enumerate() {
            let t = e.t;
            let until = |kinds: &[&str], or: f64| next(mine, j, kinds).unwrap_or(or);
            match e.kind.as_str() {
                "fh_loose" => add(t, until(&["fh_click", "fh_off", "fh_bonk"], e.f(3)), 0.16, false),
                "fh_hug" => add(t + 0.1, until(&["fh_pop", "fh_off"], e.f(3)), 0.3, false),
                "fh_dark" => add(t, until(&["fh_clap", "fh_off"], e.f(3)), 0.3, false),
                "fha_last" => add(t, until(&["fha_ping", "fha_end"], e.f(3)), 0.12, false),
                "fhb_cocoon" => add(t, until(&["fhb_hatch", "fhb_end"], t + 0.4), 0.3, false),
                "fhc_tilt" => add(t, until(&["fhc_crash", "fhc_end"], e.f(4)), 0.08, false),
                _ => {}
            }
        }
        out
    }

    pub(super) fn moth_hushes(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine: Vec<&Event> = self.mine(ctx).collect();
        let dips = Self::dips(&mine, ctx.show.t_ko);
        self.desk(ctx, mix).hush(&dips);
        Ok(())
    }

    /// It lost: down like a leaf, a glass over it, a card under it, and out.
    pub(super) fn moth_beaten(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let l = lost(ctx.show.t_hs, ctx.show.grid.t_reassemble);
        let mut d = self.desk(ctx, mix);
        d.end = f64::MAX;
        let s = d.scale(ctx.show.t_hs)?;
        d.fx(things::splinters(18, 41), ctx.show.t_hs, 0.6);
        // from side to side: a rustle each way, and the end of the line, sinking
        let each = (l.lies - l.falls) / 4.0;
        for (i, step) in [5, 3, 2, 1].into_iter().enumerate() {
            let t = l.falls + each * i as f64;
            let x = synth::whoosh(0.9 * each, 260.0, 1500.0, i % 2 == 0, 50 + i as u64);
            d.fx_at(x, t, 0.26, if i % 2 == 0 { 0.3 } else { -0.3 });
            d.note(s.at(step), t, 0.8 * each, 0.9 - 0.12 * i as f64)?;
        }
        d.fx(things::fwump(57), l.lies, 0.4);
        // the glass
        d.fx(plumbing::ting(f64::from(s.at(1) + 12), 0.4), l.glass + 0.26, 0.6);
        d.fx(plumbing::knock(60.0, 0.24, 58), l.glass + 0.26, 0.5);
        d.fx(plumbing::paper(0.4, 59), l.card, 0.5);
        d.fx(plumbing::knock(66.0, 0.12, 60), l.card + 0.42, 0.3);
        d.fx(synth::whoosh(1.2, 200.0, 900.0, true, 61), l.lifts, 0.2);
        // it has seen the moon on the card: the first line, from inside the glass
        let beat = d.beat;
        for &(b, step) in LINES[0] {
            let t = l.card + 0.5 + b * beat;
            if t < l.gone + 0.4 {
                let x = synth::lp(&d.horn(s.at(step), 0.24 * beat, 0.7)?, 620.0, 2);
                d.say(x, t, 0.5);
            }
        }
        Ok(())
    }

    /// It won: its lamp is out. There is another light; that one is behind glass.
    pub(super) fn moth_wins(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let w = won(ctx.show.t_hs, ctx.show.grid.t_reassemble);
        let mut d = self.desk(ctx, mix);
        d.end = f64::MAX;
        d.fx(synth::thud(0.24, 150.0, 60.0, 70), w.drops + 0.4, 0.4);
        d.fx(plumbing::clang(700.0, 0.16, 71), w.drops + 0.4, 0.26);
        for (i, f) in w.flights().iter().enumerate() {
            let seed = 72 + 7 * i as u64;
            d.fx(things::switch(false, seed), f.out, 0.7);
            let secs = (f.tink[0] - f.flies).max(0.1);
            d.fx_at(things::flutter(secs, 13.0, 0.2, 1.0, seed), f.flies, 0.5, 0.0);
            for (j, t) in f.tink.into_iter().enumerate() {
                let s = d.scale(t)?;
                // on the inside of your screen
                d.fx_at(plumbing::ting(f64::from(s.at(5) + 24), 0.1), t, 0.7, 0.0);
                d.fx_at(plumbing::knock(74.0, 0.1, seed + j as u64), t, 0.6, 0.0);
            }
            d.fx(things::switch(true, seed), f.click, 0.95);
            let secs = (f.hugs - f.click).max(0.1);
            d.fx(things::flutter(secs, 11.0, 1.0, 0.2, seed + 3), f.click + 0.1, 0.3);
            d.fx(things::fwump(seed), f.hugs, 0.5);
            let s = d.scale(f.hugs)?;
            d.note(s.at(1), f.hugs, 0.5, 0.8)?;
        }
        Ok(())
    }

    /// When all the music of the end is there: it stops while it is dark.
    pub(super) fn moth_ends(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        if ctx.show.win != self.k {
            return Ok(());
        }
        let w = won(ctx.show.t_hs, ctx.show.grid.t_reassemble);
        let dips: Vec<Dip> = w
            .flights()
            .iter()
            .enumerate()
            .map(|(i, f)| Dip {
                a: f.out,
                z: f.click,
                to: if i == 0 { 0.2 } else { 0.4 },
                all: false,
            })
            .collect();
        self.desk(ctx, mix).hush(&dips);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_leaves_the_hit_to_the_glass() {
        for l in LINES {
            assert!(l.iter().all(|n| n.0 < 3.0));
            assert!(l.windows(2).all(|w| w[0].0 < w[1].0));
        }
        assert!(VERSE.iter().chain(SLOW).all(|n| n.0 < 6.0));
    }

    #[test]
    fn its_things_are_whole_and_not_too_loud() {
        for (i, x) in [
            things::switch(true, 1),
            things::switch(false, 2),
            things::flutter(0.5, 12.0, 0.2, 1.0, 3),
            things::fwump(4),
            things::splinters(12, 5),
            things::pof(6),
            things::unknit(0.1, 7),
            things::thread(440.0, 0.4),
            things::silk(0.8, 5.0, 8),
            things::bzzt(0.3, 9),
            things::hum(0.4),
            things::slab(10),
            things::whistle(0.42),
        ]
        .into_iter()
        .enumerate()
        {
            let peak = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!((peak - 0.9).abs() < 1e-6, "{i}: {peak}");
            assert!(x[0].abs() < 1e-6 && x[x.len() - 1].abs() < 0.02, "{i}");
        }
    }

    #[test]
    fn the_band_comes_back() {
        let d = Dip {
            a: 1.0,
            z: 2.0,
            to: 0.1,
            all: false,
        };
        assert!(
            (d.gain(0.9) - 1.0).abs() < 1e-9 && (d.gain(1.5) - 0.1).abs() < 1e-9 && (d.gain(2.1) - 1.0).abs() < 1e-9
        );
    }
}
