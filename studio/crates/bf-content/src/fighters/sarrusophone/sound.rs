//! SARRUSOPHONE's part: STOMP STOMP CHOMP (`bf_sim::brain::sarrus`) as the stadium clap it is. Each stomp is a low
//! tongued root of its own voice under the weight of a foot; the CHOMP growls a fifth or an octave higher and its teeth
//! clack; the tail comes round with a rush of air and knocks. Bones are a xylophone, as they have been since the Danse
//! macabre: every bone on its tail is a step of the scale, up when it gains one and down when one is knocked off, so
//! the score of the fight can be heard. A lost skull chatters; a bitten rope stretches and twangs.
//!
//! BABY TEETH (`sx_egg`, `sx_crack`...): a pop, an egg that ticks faster and cracks, running feet and squeaks an octave
//! and more above any sarrusophone, tiny teeth on every beat, a tug of war that creaks left and right, POP. STUCK IN
//! AMBER: a drip, a splat that sets with a ring of glass, two small pats, the crack of a bat, a curling stone's rumble, a
//! burst of glass. METEOR SNACK: a bomb's whistle, the catch, the plough through the floor, the CRUNCH, the gulp, a
//! heart that beats, and a ROAR on the lowest note it has.

use bf_core::dmath::{self, TAU};
use bf_core::harmony::HarmonyError;
use bf_core::py::py_max;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Play, Swell, Technique};

use super::hatch::LAST;

/// The name the part's errors carry.
const H: &str = "SARRUSOPHONE";
/// The lowest root of its stomps, and the root its bones ring from.
const LOW: i32 = 27;
const XYLO: i32 = 75;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// A tone sliding from `f0` to `f1` over `secs`, shaped by `env` (0 to 1 of its length to its strength).
fn slide(f0: f64, f1: f64, secs: f64, env: impl Fn(f64) -> f64) -> Vec<f64> {
    let n = (secs * SRF) as usize;
    let mut ph = 0.0;
    (0..n)
        .map(|j| {
            let u = j as f64 / n as f64;
            ph += f0 * dmath::pow(f1 / f0, u) / SRF;
            (dmath::sin(ph * TAU) + 0.18 * dmath::sin(2.0 * ph * TAU)) * env(u)
        })
        .collect()
}

/// Bone on bone at `f` Hz: a dry knock with the overtones of a wooden bar.
fn clack(f: f64, secs: f64) -> Vec<f64> {
    let n = (secs * SRF) as usize;
    (0..n)
        .map(|j| {
            let t = j as f64 / SRF;
            let e = |k: f64| dmath::exp(-t * k / secs);
            let bar = dmath::sin(TAU * f * t) * e(5.5)
                + 0.45 * dmath::sin(TAU * 3.9 * f * t) * e(11.0)
                + 0.2 * dmath::sin(TAU * 9.2 * f * t) * e(20.0);
            bar * (1.0 - dmath::exp(-t * 4000.0))
        })
        .collect()
}

/// Something heavy sliding: noise between `lo` and `hi` for `secs`.
fn grind(secs: f64, lo: f64, hi: f64, seed: u64) -> Vec<f64> {
    let n = (secs * SRF) as usize;
    let x = synth::bp(&synth::noise(seed, n), lo, hi, 2);
    let peak = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    x.iter()
        .enumerate()
        .map(|(j, v)| {
            let u = j as f64 / n as f64;
            v / peak * synth::clip(u * 25.0, 0.0, 1.0) * (1.0 - u * u)
        })
        .collect()
}

/// A throat the size of a door: rough saw teeth sliding down, with breath in them.
fn roar(secs: f64, seed: u64) -> Vec<f64> {
    let n = (secs * SRF) as usize;
    let breath = synth::bp(&synth::noise(seed, n), 180.0, 1500.0, 2);
    let peak = breath.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    let mut ph = 0.0;
    let raw: Vec<f64> = (0..n)
        .map(|j| {
            let u = j as f64 / n as f64;
            let t = j as f64 / SRF;
            let f = 118.0 * dmath::pow(0.42, u) * (1.0 + 0.05 * dmath::sin(TAU * 23.0 * t));
            ph += f / SRF;
            let saw = 2.0 * (ph - ph.floor()) - 1.0;
            let flap = 0.55 + 0.45 * dmath::sin(TAU * 31.0 * t);
            let env = synth::clip(u * 14.0, 0.0, 1.0) * dmath::pow(1.0 - u, 0.7);
            (0.7 * saw * flap + 0.5 * breath[j] / peak) * env
        })
        .collect();
    let y = synth::lp(&raw, 1900.0, 2);
    let peak = y.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    y.iter().map(|v| v / peak).collect()
}

/// A small creature's squeak from `f0` to `f1` Hz.
fn squeak(f0: f64, f1: f64, secs: f64) -> Vec<f64> {
    slide(f0, f1, secs, |u| dmath::sin(u * dmath::PI) * (1.0 - 0.4 * u))
}

/// A note that starts `cents` off its pitch and climbs into it: a growl's run-up.
fn scoop(cents: f64) -> Option<Bend> {
    Some(Bend {
        cents,
        at: 0.02,
        over: 0.12,
    })
}

/// SARRUSOPHONE's part.
#[derive(Clone, Copy, Debug)]
pub struct SarrusophoneSound {
    k: usize,
}

impl SarrusophoneSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> SarrusophoneSound {
        SarrusophoneSound { k }
    }

    fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
    }

    /// A note of its voice: `m` for `secs`, played the way `how` says, changed by `with`.
    fn play_note(
        &self,
        ctx: &MusicCtx,
        m: i32,
        secs: f64,
        vel: f64,
        how: Technique,
        with: impl Fn(&mut Play),
    ) -> Result<Vec<f64>, MusicError> {
        let mut p = Play::plain(f64::from(m), py_max(0.1, secs), vel);
        p.technique = how;
        with(&mut p);
        Ok(ctx.note_played(&ctx.cfg[self.k].pp, &p, secs + 0.3)?.to_vec())
    }

    /// The root of the chord at `t` from [`LOW`] up.
    fn root(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        ctx.harmony.root_above(ctx.harmony.chord_at(t), LOW).map_err(bad)
    }

    /// What `n` tail bones ring as: a step of the chord's own scale of thirds for each.
    fn bone(&self, ctx: &MusicCtx, t: f64, n: i64) -> Result<f64, MusicError> {
        let ch = ctx.harmony.chord_at(t);
        let r = ctx.harmony.root_above(ch, XYLO).map_err(bad)?;
        let tones = ctx.harmony.chord_tones(r, r + 26, ch).map_err(bad)?;
        let i = (n.clamp(2, 8) - 2) as usize;
        Ok(f64::from(tones.get(i).copied().unwrap_or(r + 4 * i as i32)))
    }
}

/// Lays `x` on the effects bus.
fn fx(mix: &mut Mix, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
    mix.place("fx", &Sig::Mono(x), t, gain, pan);
}

impl Sound for SarrusophoneSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.4
    }

    fn send(&self) -> f64 {
        0.2
    }

    fn band(&self) -> (f64, f64) {
        (40.0, 2200.0)
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        use Technique::{Breath, Flutter, Growl, Normal, Slap};
        let k = self.k;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let (beat, t_ko) = (ctx.show.grid.beat, ctx.show.t_ko);
        let mine: Vec<_> = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(k))
            .collect();
        let say = |mix: &mut Mix, x: Vec<f64>, t: f64, gain: f64| {
            mix.place(&bus, &Sig::Mono(x), ctx.q16(t), gain, pan);
        };
        let mut had = 3i64;
        let mut alive = false;
        for e in mine {
            let t = e.t;
            let seed = seed_at(t);
            let r = self.root(ctx, t)?;
            match e.kind.as_str() {
                // ---- STOMP STOMP CHOMP
                "sx_stomp" => {
                    let g = if alive { 1.25 } else { 1.0 };
                    fx(mix, synth::thud(0.22, 92.0, 36.0, seed), t, 0.17 * g, pan);
                    fx(mix, synth::thud(0.05, 300.0, 120.0, seed + 1), t, 0.06 * g, pan);
                    if !alive {
                        // the skeleton rattles
                        fx(mix, clack(620.0, 0.05), t + 0.03, 0.035, pan);
                        fx(mix, clack(810.0, 0.04), t + 0.06, 0.025, pan);
                    }
                    let x = self.play_note(ctx, r, 0.32 * beat, 0.85, Slap, |_| {})?;
                    say(mix, x, t, 0.19);
                }
                "sx_wind" => {
                    let x = synth::whoosh(0.5 * beat, 180.0, 900.0, true, seed);
                    fx(mix, x, t + 0.1, 0.05, pan);
                }
                "sx_chomp" => {
                    let what = e.i(3);
                    let g = if what == 0 { 0.7 } else { 1.0 };
                    fx(mix, clack(1050.0, 0.10), t, 0.20 * g, pan);
                    fx(mix, clack(700.0, 0.12), t + 0.012, 0.14 * g, pan);
                    fx(mix, synth::hat(0.03, false), t, 0.08 * g, pan);
                    if what != 0 {
                        fx(mix, synth::thud(0.24, 150.0, 48.0, seed), t, 0.23, pan);
                    }
                    let up = if alive { 12 } else { 7 };
                    let x = self.play_note(ctx, r + up, 0.8 * beat, 1.0, Growl, |p| p.scoop = scoop(-220.0))?;
                    say(mix, x, t, if what == 0 { 0.13 } else { 0.27 });
                }
                "sx_spin" => {
                    let x = synth::whoosh((e.f(4) - t).max(0.15), 300.0, 2200.0, true, seed);
                    fx(mix, x, t, 0.10, pan);
                }
                "sx_swat" if e.i(3) != 0 => {
                    let n = e.i(6) as f64;
                    fx(mix, synth::thud(0.2, 210.0, 70.0, seed), t, 0.14 + 0.014 * n, pan);
                    fx(mix, clack(480.0, 0.14), t, 0.14, pan);
                    fx(mix, synth::hat(0.05, false), t, 0.06, pan);
                    let x = self.play_note(ctx, r, 0.5 * beat, 0.9, Slap, |_| {})?;
                    say(mix, x, t, 0.16);
                }
                // its bones are a xylophone
                "sx_bones" => {
                    let n = e.i(3);
                    let m = self.bone(ctx, t, n)?;
                    let at = if n > had { t + 0.5 * beat } else { t };
                    fx(mix, clack(synth::mtof(m), 0.42), at, 0.13, pan);
                    if n < had {
                        // down it goes, and rattles on the floor
                        for (j, dt) in [0.30, 0.42, 0.50].into_iter().enumerate() {
                            let f = synth::mtof(m - 5.0 - 3.0 * j as f64);
                            fx(mix, clack(f, 0.09), t + dt, 0.05 - 0.012 * j as f64, pan);
                        }
                    }
                    had = n;
                }
                "sx_take" => fx(mix, clack(1900.0, 0.06), t, 0.08, pan),
                "sx_stumble" if e.i(3) != 0 => {
                    fx(mix, synth::thud(0.25, 120.0, 45.0, seed), t + 0.2, 0.18, pan);
                    fx(mix, clack(560.0, 0.12), t + 0.22, 0.12, pan);
                }
                "sx_rope" => {
                    // the rope stretches: three heaves
                    let secs = (e.f(7) - t).max(0.2);
                    for j in 0..3 {
                        let at = t + secs * f64::from(j) / 3.0;
                        let f = 180.0 + 55.0 * f64::from(j);
                        let x = slide(f, f * 1.35, secs / 3.2, |u| u * (1.0 - u) * 3.0);
                        fx(mix, x, at, 0.05, pan);
                    }
                }
                "sx_twang" => {
                    let x = slide(240.0, 92.0, 0.5, |u| {
                        dmath::exp(-u * 4.0) * (0.6 + 0.4 * dmath::sin(u * 90.0))
                    });
                    fx(mix, x, t, 0.22, pan);
                    fx(mix, synth::whoosh(0.4, 400.0, 2600.0, false, seed), t, 0.1, pan);
                    let x = self.play_note(ctx, r + 12, 0.6 * beat, 0.9, Normal, |p| {
                        p.bend = Some(Bend {
                            cents: -700.0,
                            at: 0.06,
                            over: 0.3,
                        });
                    })?;
                    say(mix, x, t, 0.22);
                }
                "sx_ram" => fx(mix, synth::thud(0.3, 140.0, 45.0, seed), t, 0.26, pan),
                "sx_skull_off" => {
                    fx(mix, clack(520.0, 0.2), t, 0.2, pan);
                    fx(
                        mix,
                        slide(420.0, 900.0, 0.3, |u| u * (1.0 - u) * 3.0),
                        t + 0.03,
                        0.05,
                        pan,
                    );
                    fx(mix, clack(430.0, 0.16), e.f(7), 0.14, pan);
                    fx(mix, clack(380.0, 0.12), e.f(7) + 0.12, 0.08, pan);
                }
                "sx_skull_snap" => {
                    fx(mix, clack(980.0, 0.06), t, 0.13, pan);
                    fx(mix, clack(1240.0, 0.04), t + 0.045, 0.06, pan);
                }
                "sx_skull_on" => fx(mix, clack(760.0, 0.1), t, 0.16, pan),
                "sx_skull_right" => {
                    for j in 0..4 {
                        fx(
                            mix,
                            clack(700.0 + 130.0 * f64::from(j), 0.04),
                            t + 0.05 * f64::from(j),
                            0.07,
                            pan,
                        );
                    }
                }
                // ---- BABY TEETH
                "sx_egg" => {
                    let crack = e.f(5);
                    fx(
                        mix,
                        slide(260.0, 620.0, 0.12, |u| (1.0 - u) * synth::clip(u * 30.0, 0.0, 1.0)),
                        t + 0.55 * beat,
                        0.16,
                        pan,
                    );
                    // it ticks, faster and faster
                    let (mut at, mut gap) = (t + 1.15 * beat, 0.36 * beat);
                    while at < crack - 0.03 {
                        fx(mix, clack(1500.0 + 500.0 * (at - t), 0.03), at, 0.07, pan);
                        at += gap;
                        gap = (gap * 0.8).max(0.05);
                    }
                    let x = self.play_note(ctx, r + 12, 1.1 * beat, 0.6, Flutter, |p| {
                        p.swell = Some(Swell {
                            from: 0.2,
                            to: 1.0,
                            over: 1.0 * beat,
                        });
                    })?;
                    say(mix, x, t, 0.26);
                }
                "sx_crack" => {
                    fx(mix, synth::hat(0.08, true), t, 0.10, pan);
                    fx(mix, clack(2100.0, 0.06), t, 0.12, pan);
                    fx(mix, squeak(900.0, 2100.0, 0.16), t + 0.05, 0.10, pan);
                    fx(mix, squeak(2100.0, 1500.0, 0.12), t + 0.22, 0.08, pan);
                }
                "sx_pat" => {
                    // feet the size of thimbles
                    fx(
                        mix,
                        clack(1300.0 + 220.0 * f64::from((seed % 3) as u32), 0.03),
                        t,
                        0.05,
                        pan,
                    );
                }
                "sx_trip" => {
                    fx(mix, squeak(1700.0, 700.0, 0.2), t, 0.10, pan);
                    fx(mix, synth::thud(0.08, 420.0, 180.0, seed), t + 0.1, 0.10, pan);
                }
                "sx_leap" => fx(mix, squeak(800.0, 2300.0, 0.24), t, 0.10, pan),
                "sx_nip" => {
                    fx(mix, clack(2300.0, 0.05), t, 0.11, pan);
                    fx(mix, clack(1700.0, 0.05), t + 0.02, 0.06, pan);
                }
                "sx_tug" => {
                    // it creaks one way and the other
                    for (j, f) in [330.0, 440.0].into_iter().enumerate() {
                        let at = t + (0.05 + 0.5 * j as f64) * beat;
                        let x = slide(f, f * 1.5, 0.45 * beat, |u| {
                            dmath::sin(u * dmath::PI) * (0.7 + 0.3 * dmath::sin(u * 160.0))
                        });
                        fx(mix, x, at, 0.07, pan);
                    }
                    let x = self.play_note(ctx, r + 7, 1.4 * beat, 0.9, Growl, |p| {
                        p.bend = Some(Bend {
                            cents: 500.0,
                            at: 0.1,
                            over: 1.2 * beat,
                        });
                    })?;
                    say(mix, x, t, 0.34);
                }
                "sx_pop" => {
                    fx(mix, slide(300.0, 1500.0, 0.07, |u| 1.0 - u), t, 0.34, pan);
                    fx(mix, synth::thud(0.35, 130.0, 40.0, seed), t, 0.28, pan);
                    fx(mix, synth::whoosh(0.4, 500.0, 3000.0, false, seed), t, 0.12, pan);
                    let x = self.play_note(ctx, r, 0.6 * beat, 1.0, Slap, |_| {})?;
                    say(mix, x, t, 0.39);
                }
                "sx_shaken" => {
                    fx(mix, squeak(2200.0, 600.0, 0.3), t, 0.09, pan);
                    fx(mix, clack(1200.0, 0.06), t + 0.34, 0.08, pan);
                }
                "sx_in" => {
                    fx(mix, clack(900.0, 0.08), t + 0.2, 0.10, pan);
                    if e.i(3) != 0 {
                        fx(mix, squeak(1200.0, 1900.0, 0.12), t + 0.28, 0.08, pan);
                    }
                }
                // ---- STUCK IN AMBER
                "sx_drool" => {
                    for j in 0..3 {
                        let f = 190.0 + 60.0 * f64::from(j);
                        let x = slide(f, f * 2.3, 0.09, |u| dmath::sin(u * dmath::PI));
                        fx(mix, x, t + (0.45 + 0.27 * f64::from(j)) * beat, 0.12, pan);
                    }
                    let x = self.play_note(ctx, r + 5, 1.2 * beat, 0.7, Growl, |_| {})?;
                    say(mix, x, t, 0.26);
                }
                "sx_sling" => {
                    let secs = (e.f(5) - t).max(0.1);
                    fx(mix, synth::whoosh(secs, 400.0, 2000.0, true, seed), t, 0.12, pan);
                }
                "sx_amber" => {
                    fx(mix, synth::thud(0.2, 240.0, 80.0, seed), t, 0.24, pan);
                    fx(mix, grind(0.22, 300.0, 1400.0, seed), t, 0.16, pan);
                    // it sets: a glass rings
                    fx(
                        mix,
                        synth::chime(self.bone(ctx, t, 4)? + 12.0, 1.0),
                        t + 0.16,
                        0.08,
                        pan,
                    );
                    let x = self.play_note(ctx, r, 0.7 * beat, 1.0, Normal, |p| {
                        p.bend = Some(Bend {
                            cents: -500.0,
                            at: 0.05,
                            over: 0.4,
                        });
                    })?;
                    say(mix, x, t, 0.34);
                }
                "sx_push" => match e.i(3) {
                    0 => {
                        let x = slide(520.0, 610.0, 0.55 * beat, |u| {
                            dmath::sin(u * dmath::PI) * (0.6 + 0.4 * dmath::sin(u * 120.0))
                        });
                        fx(mix, x, t, 0.05, pan);
                        let x = self.play_note(ctx, r + 12, 0.7 * beat, 0.6, Breath, |_| {})?;
                        say(mix, x, t, 0.26);
                    }
                    // pat. pat.
                    i => fx(mix, clack(1100.0 + 160.0 * i as f64, 0.05), t, 0.10, pan),
                },
                "sx_turn" => {
                    let secs = (e.f(3) - t).max(0.2);
                    fx(
                        mix,
                        synth::whoosh(0.5 * secs, 250.0, 1100.0, true, seed),
                        t + 0.45 * secs,
                        0.07,
                        pan,
                    );
                    let x = self.play_note(ctx, r + 7, secs, 0.8, Flutter, |p| {
                        p.swell = Some(Swell {
                            from: 0.1,
                            to: 1.0,
                            over: secs,
                        });
                    })?;
                    say(mix, x, t, 0.31);
                }
                "sx_whack" => {
                    fx(mix, clack(640.0, 0.16), t, 0.34, pan);
                    fx(mix, synth::thud(0.3, 170.0, 50.0, seed), t, 0.30, pan);
                    fx(mix, synth::hat(0.06, false), t, 0.10, pan);
                    let secs = (e.f(7) - t).max(0.2);
                    if e.i(9) == 0 {
                        // away it slides over the floor
                        fx(mix, grind(secs, 120.0, 620.0, seed), t + 0.02, 0.13, pan);
                    }
                    let x = self.play_note(ctx, r, 0.6 * beat, 1.0, Slap, |_| {})?;
                    say(mix, x, t, 0.42);
                }
                "sx_rebound" | "sx_scoop" => {
                    let secs = (e.f(7) - t).max(0.2);
                    fx(mix, synth::thud(0.24, 150.0, 52.0, seed), t, 0.24, pan);
                    for j in 0..6 {
                        let at = t + 0.02 + 0.035 * f64::from(j);
                        fx(mix, synth::chime(92.0 + 3.0 * f64::from(j % 4), 0.08), at, 0.05, pan);
                    }
                    fx(mix, grind(secs, 140.0, 760.0, seed + 3), t + 0.05, 0.13, pan);
                    if e.kind == "sx_scoop" {
                        let x = self.play_note(ctx, r + 19, 0.9 * beat, 0.9, Flutter, |p| {
                            p.bend = Some(Bend {
                                cents: -900.0,
                                at: 0.1,
                                over: 0.8 * beat,
                            });
                        })?;
                        say(mix, x, t, 0.31);
                    }
                }
                "sx_burst" => {
                    fx(mix, synth::thud(0.4, 120.0, 36.0, seed), t, 0.34, pan);
                    fx(mix, synth::crash(0.9), t, 0.10, pan);
                    for j in 0..10 {
                        let at = t + 0.012 * f64::from(j * j) / 2.0;
                        let m = 84.0 + f64::from((j * 7) % 24);
                        fx(mix, synth::chime(m, 0.3), at, 0.05, pan);
                    }
                    let x = self.play_note(ctx, r, 0.9 * beat, 1.0, Growl, |p| p.scoop = scoop(-300.0))?;
                    say(mix, x, t, 0.42);
                }
                // ---- METEOR SNACK
                "sx_whistle" => {
                    let secs = (e.f(7) - t).max(0.3);
                    fx(mix, slide(1900.0, 340.0, secs, |u| 0.15 + 0.85 * u), t, 0.10, pan);
                    fx(mix, grind(0.5 * secs, 60.0, 400.0, seed), t + 0.5 * secs, 0.10, pan);
                }
                "sx_plant" => {
                    let x = self.play_note(ctx, r, 1.0 * beat, 0.9, Growl, |p| {
                        p.swell = Some(Swell {
                            from: 0.2,
                            to: 1.0,
                            over: 0.9 * beat,
                        });
                    })?;
                    say(mix, x, t, 0.34);
                }
                "sx_catch" => {
                    fx(mix, synth::thud(0.7, 78.0, 24.0, seed), t, 0.42, pan);
                    fx(mix, clack(300.0, 0.3), t, 0.30, pan);
                    fx(mix, synth::hat(0.25, true), t, 0.10, pan);
                    let secs = (e.f(7) - t).max(0.2);
                    fx(mix, grind(secs + 0.2, 50.0, 520.0, seed + 1), t + 0.12, 0.26, pan);
                    // the fire goes on burning in its teeth
                    fx(mix, grind(4.6 * beat, 900.0, 5000.0, seed + 2), t + 0.1, 0.035, pan);
                }
                "sx_sweep" => fx(mix, synth::thud(0.35, 130.0, 42.0, seed), t, 0.28, pan),
                "sx_crunch" => {
                    for (j, dt) in [0.0, 0.22, 0.47, 0.72].into_iter().enumerate() {
                        let g = 1.0 - 0.2 * j as f64;
                        let at = t + dt * beat;
                        fx(mix, grind(0.12, 700.0, 4200.0, seed + j as u64), at, 0.26 * g, pan);
                        fx(mix, clack(420.0, 0.12), at, 0.22 * g, pan);
                    }
                    fx(mix, synth::thud(0.35, 140.0, 40.0, seed), t, 0.34, pan);
                    fx(mix, synth::whoosh(0.5, 2600.0, 9000.0, false, seed), t, 0.10, pan);
                    let x = self.play_note(ctx, r + 7, 0.7 * beat, 1.0, Growl, |p| p.scoop = scoop(-250.0))?;
                    say(mix, x, t, 0.42);
                }
                "sx_gulp" => {
                    fx(
                        mix,
                        slide(520.0, 120.0, 0.34, |u| dmath::sin(u * dmath::PI)),
                        t + 0.12,
                        0.24,
                        pan,
                    );
                    fx(
                        mix,
                        slide(180.0, 260.0, 0.12, |u| dmath::sin(u * dmath::PI)),
                        t + 0.5,
                        0.12,
                        pan,
                    );
                }
                "sx_thump" => {
                    // lub, dub: louder and higher each time
                    let i = e.i(3).clamp(0, 3) as f64;
                    let g = 0.30 + 0.05 * i;
                    fx(mix, synth::thud(0.22, 74.0 + 6.0 * i, 34.0, seed), t, g, 0.0);
                    fx(
                        mix,
                        synth::thud(0.18, 96.0 + 6.0 * i, 40.0, seed + 1),
                        t + 0.28 * beat,
                        0.7 * g,
                        0.0,
                    );
                    let step = [0, 3, 7, 12][e.i(3).clamp(0, 3) as usize];
                    let x = self.play_note(ctx, r + step, 0.8 * beat, 0.6 + 0.12 * i, Normal, |p| {
                        p.swell = Some(Swell {
                            from: 0.3,
                            to: 1.0,
                            over: 0.6 * beat,
                        });
                    })?;
                    say(mix, x, t, 0.31);
                }
                "sx_eye" => fx(mix, synth::chime(self.bone(ctx, t, 8)?, 0.9), t, 0.09, pan),
                "sx_roar" => {
                    alive = true;
                    fx(mix, roar(2.6 * beat, seed), t, 0.40, pan);
                    fx(mix, synth::thud(0.6, 80.0, 26.0, seed), t, 0.3, pan);
                    let x = self.play_note(ctx, r, 2.0 * beat, 1.0, Growl, |p| {
                        p.scoop = scoop(-300.0);
                    })?;
                    say(mix, x, t, 0.47);
                }
                _ => {}
            }
        }
        let (t0, crack) = (ctx.show.t_hs + LAST[0], ctx.show.t_hs + LAST[1]);
        if ctx.show.win == k && crack + 2.0 < ctx.show.grid.t_glide {
            // it has won, and lays one more egg: this one ROARS as well as it can
            let pop = slide(260.0, 620.0, 0.12, |u| (1.0 - u) * synth::clip(u * 30.0, 0.0, 1.0));
            fx(mix, pop, t0 + 0.3, 0.12, pan);
            for dt in [0.9, 0.62, 0.42, 0.28, 0.18, 0.1] {
                fx(mix, clack(1700.0, 0.03), crack - dt, 0.05, pan);
            }
            fx(mix, synth::hat(0.08, true), crack, 0.08, pan);
            fx(mix, clack(2100.0, 0.06), crack, 0.09, pan);
            for (dt, g) in [(0.1, 0.12), (2.0 * beat, 0.08)] {
                let cry = slide(1150.0, 640.0, 0.42, |u| {
                    synth::clip(u * 12.0, 0.0, 1.0) * (1.0 - u) * (0.7 + 0.3 * dmath::sin(u * 95.0))
                });
                fx(mix, cry, crack + dt, g, pan);
            }
        }
        Ok(())
    }

    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        // the bones come down one after another, a xylophone falling down the stairs
        let t = ctx.show.t_hs;
        for j in 0..9 {
            let n = 8 - i64::from(j) % 7;
            let m = self.bone(ctx, t, n)? - if j > 6 { 12.0 } else { 0.0 };
            let at = t + 0.075 * f64::from(j) + 0.01 * f64::from((j * 5) % 4);
            fx(mix, clack(synth::mtof(m), 0.3), at, 0.13, self.pan());
        }
        let bus = self.bus(ctx);
        let r = self.root(ctx, t)?;
        let x = self.play_note(ctx, r + 7, 0.7, 0.8, Technique::Normal, |p| {
            p.bend = Some(Bend {
                cents: -900.0,
                at: 0.1,
                over: 0.55,
            });
        })?;
        mix.place(&bus, &Sig::Mono(x), t, 0.24, self.pan());
        Ok(())
    }
}
