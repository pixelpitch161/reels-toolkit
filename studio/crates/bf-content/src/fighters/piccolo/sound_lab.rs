//! The rework's round-1 try-outs (`bf_sim::brain::piccolo`), heard: every move is the piccolo's own sound, a shrill
//! note, a trill, a flutter of the tongue, a breath, the overtones it climbs, in the fight's key.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, noise_seed};
use bf_sound::synth::{self, FILTER_O};
use bf_sound::traits::Played;

use super::{H, PiccoloSound};

#[path = "sound_lab2.rs"]
mod sound_lab2;

fn samples(seconds: f64) -> usize {
    (seconds.max(0.0) * SRF) as usize
}

/// A rush of air: band-passed noise that swells in and dies, `dur` long, centred near `f` Hz.
fn whoosh(dur: f64, f: f64, seed: u64) -> Vec<f64> {
    let n = samples(dur);
    let x = synth::bp(&synth::noise(seed, n), f * 0.5, f * 1.6, FILTER_O);
    synth::tt(n)
        .iter()
        .zip(&x)
        .map(|(&t, v)| {
            let u = (t / dur).min(1.0);
            v * dmath::sin(PI * u) * dmath::sin(PI * u)
        })
        .collect()
}

/// A breath drawn in: noise that rises in pitch and level, and stops.
fn inhale(dur: f64, seed: u64) -> Vec<f64> {
    let n = samples(dur);
    let lo = synth::bp(&synth::noise(seed, n), 500.0, 1500.0, FILTER_O);
    let hi = synth::bp(&synth::noise(seed + 1, n), 1800.0, 5000.0, FILTER_O);
    synth::tt(n)
        .iter()
        .zip(lo.iter().zip(&hi))
        .map(|(&t, (a, b))| {
            let u = (t / dur).min(1.0);
            (a * (1.0 - u) + b * u) * u * u
        })
        .collect()
}

/// A bright metal tick.
fn ping(f: f64, dur: f64) -> Vec<f64> {
    let n = samples(dur);
    synth::tt(n)
        .iter()
        .map(|&t| {
            (dmath::sin(2.0 * PI * f * t) + 0.5 * dmath::sin(2.0 * PI * f * 2.71 * t) * dmath::exp(-t / 0.03))
                * dmath::exp(-t / (dur * 0.3))
        })
        .collect()
}

impl PiccoloSound {
    fn mine_lab<'c>(&self, ctx: &'c MusicCtx) -> impl Iterator<Item = &'c Event> + 'c {
        let k = self.k;
        let t_ko = ctx.show.t_ko + 0.01;
        ctx.rec.events.iter().filter(move |e| e.who() == Some(k) && e.t <= t_ko)
    }

    /// The try-outs' sounds.
    #[allow(clippy::too_many_lines)]
    pub(super) fn lab(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        if !self.mine_lab(ctx).any(|e| e.kind == "pc_pose") {
            return Ok(());
        }
        let beat = ctx.show.grid.beat;
        let s16 = beat / 4.0;
        let top = self.top(ctx);
        let mut last = top - 12;
        let fx = |mix: &mut Mix, x: Vec<f64>, t: f64, g: f64| mix.place("fx", &Sig::Mono(x), t, g, 0.0);
        for e in self.mine_lab(ctx) {
            let kind = e.kind.as_str();
            if !kind.starts_with("pc_") || kind == "pc_pose" || kind == "pc_aim" {
                continue;
            }
            let (t, tq) = (e.t, ctx.q16(e.t));
            let seed = noise_seed(H, t * 17.0)?;
            let m = self.line(ctx, tq, last)?;
            last = m;
            let note = |mix: &mut Mix, m: i32, dur: f64, vel: f64, at: f64, g: f64| -> Played {
                let x = self.played(ctx, f64::from(m), dur, vel)?;
                self.put(ctx, mix, &x, at, g)
            };
            match kind {
                // ---- PA1 the hummingbird: a grace note as it cocks, a whistle as it darts, a stab on the jab
                "pc_cock" => note(mix, self.step_up(ctx, m, 2, tq)?, 0.04, 0.5, t, 0.08)?,
                "pc_dart" => {
                    let up = self.step_up(ctx, m, 1, tq)?;
                    note(mix, up, 0.05, 0.6, t, 0.1)?;
                    fx(mix, whoosh(0.16, 3600.0, seed), t, 0.1);
                }
                "pc_jab" => {
                    let i = e.i(5).max(0);
                    let hi = self.step_up(ctx, m, 2 + 2 * i, tq)?;
                    note(mix, hi, 0.09, 1.0, t, 0.26)?;
                    fx(mix, synth::thud(0.18, 220.0, 90.0, seed), t, 0.22);
                    fx(mix, ping(3800.0, 0.12), t, 0.05);
                }
                "pc_dart_end" => fx(mix, whoosh(0.12, 2400.0, seed), t, 0.06),
                // ---- PA2 the bank shot: a trill while it lines up, a tick as it locks, the note that pierces
                "pc_ready" => {
                    let up = self.step_up(ctx, m, 1, tq)?;
                    let n = ((e.f(4) / (s16 / 2.0)).round() as i32).clamp(2, 16);
                    for i in 0..n {
                        let ti = tq + f64::from(i) * s16 / 2.0;
                        note(mix, if i % 2 == 0 { m } else { up }, 0.04, 0.45, ti, 0.07)?;
                    }
                }
                "pc_proj" => {
                    let (pk, h) = (e.i(4), e.i(5));
                    match pk {
                        0 => {
                            note(mix, top, 0.35 * beat, 1.0, tq, 0.3)?;
                            fx(mix, synth::thud(0.12, 400.0, 160.0, seed), t, 0.14);
                            fx(mix, whoosh(0.25, 5000.0, seed), t, 0.08);
                        }
                        1 => {
                            // flutter-tongue: the same note, rolled
                            let x = self.played(ctx, f64::from(m), 0.04, 0.55)?;
                            self.put(ctx, mix, &x, t, 0.11)?;
                            fx(mix, whoosh(0.05, 2600.0, seed), t, 0.03);
                        }
                        2 => {
                            // the ladder: harmonics 1 2 3 4 over the line's note two octaves down
                            let base = top - 24;
                            let up = [0, 12, 19, 24][(h.clamp(1, 4) - 1) as usize];
                            let mm = base + up;
                            let dur = [1.0, 0.75, 0.5, 0.3][(h.clamp(1, 4) - 1) as usize] * beat;
                            note(mix, mm, dur, 0.7 + 0.08 * h as f64, tq, 0.22)?;
                            if h == 4 {
                                fx(mix, whoosh(0.2, 5200.0, seed), t, 0.07);
                            }
                        }
                        _ => {}
                    }
                }
                "pc_bounce" => {
                    let b = 3 - e.i(8).clamp(0, 3);
                    note(mix, self.step_up(ctx, m, b + 2, t)?, 0.03, 0.5, t, 0.07)?;
                }
                "pc_hit" => {
                    let (pk, h) = (e.i(4), e.i(5));
                    match pk {
                        0 => {
                            fx(mix, synth::thud(0.35, 140.0, 55.0, seed), t, 0.3);
                            note(mix, self.step_up(ctx, m, 4, tq)?, 0.2, 1.0, tq, 0.18)?;
                        }
                        1 => fx(mix, synth::thud(0.1, 260.0, 110.0, seed), t, 0.1),
                        2 => {
                            let g = 0.12 + 0.04 * (5 - h) as f64;
                            fx(
                                mix,
                                synth::thud(0.2 + 0.05 * (5 - h) as f64, 120.0 + 40.0 * h as f64, 60.0, seed),
                                t,
                                g,
                            );
                            fx(mix, ping(2400.0 + 600.0 * h as f64, 0.15), t, 0.04);
                        }
                        _ => {}
                    }
                }
                "pc_rope_hit" => fx(mix, synth::thud(0.3, 110.0, 45.0, seed), t, 0.26),
                // ---- PA3 the razor note: a note that climbs to the top, then a held shriek as the beam sweeps
                "pc_razor" => {
                    let wind = e.f(7);
                    let n = ((wind / (s16 / 2.0)).round() as i32).clamp(2, 12);
                    for i in 0..n {
                        let mi = self.step_up(ctx, top - 12, i64::from(i) + 1, tq)?;
                        note(
                            mix,
                            mi.min(top),
                            0.04,
                            0.4 + 0.04 * f64::from(i),
                            tq + f64::from(i) * s16 / 2.0,
                            0.07,
                        )?;
                    }
                    let sweep = e.f(8) - wind;
                    note(mix, top, sweep + 0.1, 1.0, tq + wind, 0.26)?;
                    fx(mix, whoosh(sweep + 0.1, 6000.0, seed), t + wind, 0.12);
                }
                "pc_cut" => {
                    fx(mix, synth::thud(0.3, 160.0, 60.0, seed), t, 0.28);
                    fx(mix, ping(4200.0, 0.2), t, 0.07);
                }
                // ---- PA4 flutter-tongue: a breath before, a flick of noise to finish
                "pc_burst_end" => fx(mix, whoosh(0.2, 1800.0, seed), t, 0.06),
                // ---- PA5 the gust: the breath in, then the blast of air with a low breathy note in it
                "pc_inhale" => fx(mix, inhale(e.f(6), seed), t, 0.2),
                "pc_gust" => {
                    let dur = e.f(6);
                    fx(mix, whoosh(dur + 0.25, 1400.0, seed), t, 0.32);
                    fx(mix, whoosh(dur + 0.15, 4200.0, seed + 3), t, 0.12);
                    note(mix, top - 24, dur, 0.9, tq, 0.16)?;
                }
                "pc_gust_hit" => fx(mix, synth::thud(0.25, 150.0, 60.0, seed), t, 0.2),
                _ => {}
            }
        }
        self.lab2(ctx, mix)
    }
}
