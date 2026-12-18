//! The PICCOLO's second form (`bf_sim::brain::piccolo`), heard: every move is the piccolo's own sound, a shrill note,
//! a trill, its glass, in the fight's key.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, noise_seed};
use bf_sound::synth::{self, FILTER_O};
use bf_sound::traits::Played;

use super::{H, PiccoloSound};

#[path = "sound_form2_sp.rs"]
mod sound_form2_sp;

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
    fn mine_form2<'c>(&self, ctx: &'c MusicCtx) -> impl Iterator<Item = &'c Event> + 'c {
        let k = self.k;
        let t_ko = ctx.show.t_ko + 0.01;
        ctx.rec.events.iter().filter(move |e| e.who() == Some(k) && e.t <= t_ko)
    }

    /// The second form's sounds: the bank shot here, the specials in `sound_form2_sp.rs`.
    #[allow(clippy::too_many_lines)]
    pub(super) fn form2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        if !self.mine_form2(ctx).any(|e| e.kind == "pc_pose") {
            return Ok(());
        }
        let beat = ctx.show.grid.beat;
        let s16 = beat / 4.0;
        let top = self.top(ctx);
        let mut last = top - 12;
        let fx = |mix: &mut Mix, x: Vec<f64>, t: f64, g: f64| mix.place("fx", &Sig::Mono(x), t, g, 0.0);
        for e in self.mine_form2(ctx) {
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
                // the bank shot: a trill while it lines up, a tick as it locks, the note that pierces
                "pc_ready" => {
                    let up = self.step_up(ctx, m, 1, tq)?;
                    let n = ((e.f(4) / (s16 / 2.0)).round() as i32).clamp(2, 16);
                    for i in 0..n {
                        let ti = tq + f64::from(i) * s16 / 2.0;
                        note(mix, if i % 2 == 0 { m } else { up }, 0.04, 0.45, ti, 0.07)?;
                    }
                }
                "pc_proj" => {
                    note(mix, top, 0.35 * beat, 1.0, tq, 0.3)?;
                    fx(mix, synth::thud(0.12, 400.0, 160.0, seed), t, 0.14);
                    fx(mix, whoosh(0.25, 5000.0, seed), t, 0.08);
                }
                "pc_bounce" => {
                    let b = 3 - e.i(8).clamp(0, 3);
                    note(mix, self.step_up(ctx, m, b + 2, t)?, 0.03, 0.5, t, 0.07)?;
                }
                "pc_hit" => {
                    fx(mix, synth::thud(0.35, 140.0, 55.0, seed), t, 0.3);
                    note(mix, self.step_up(ctx, m, 4, tq)?, 0.2, 1.0, tq, 0.18)?;
                }
                "pc_rope_hit" => fx(mix, synth::thud(0.3, 110.0, 45.0, seed), t, 0.26),
                _ => {}
            }
        }
        self.form2_sp(ctx, mix)
    }
}
