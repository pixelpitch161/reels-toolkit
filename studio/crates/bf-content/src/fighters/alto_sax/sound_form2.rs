//! ALTO SAX's second form (`bf_sim::brain::alto`), heard. AFTERGLOW: every light's run is a scale run up the alto,
//! each side of the box a step higher than the last, so the box builds like a riff; a touch on a stripe is a short
//! growled stab and a hiss; the sweep catching them a squeal; the seal a held growl over a boom.
//!
//! LAST DANCE, the light columns: the floor wakes with a run up the chord; each beat's columns are a stabbed chord
//! on a line that climbs and turns back, the rise that catches them growled, with a thud and a rush of air under
//! it; a hop is a quick scoop; the last beat's columns hold the top note over a boom.
//!
//! CONSTELLATION: every star is a note, up the scale down one side of the figure and back down the other; the
//! joining light is a long held note; the shooting star a glide up and a whoosh; its landing the top note over a
//! boom.
//!
//! SATELLITE: each beat's thump down the column is a line that circles round the chord, accented when it lands;
//! the column's burn a hiss; its landing the top note held over a boom.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, gliss, noise_seed};
use bf_sound::synth::{self, FILTER_O};
use bf_sound::traits::{Played, Sound};

use super::{AltoSaxSound, H, bad};

fn samples(seconds: f64) -> usize {
    (seconds.max(0.0) * SRF) as usize
}

/// A hiss: bright noise that bites and dies, `dur` long.
fn hiss(dur: f64, seed: u64) -> Vec<f64> {
    let n = samples(dur);
    let x = synth::bp(&synth::noise(seed, n), 2600.0, 8000.0, FILTER_O);
    synth::tt(n)
        .iter()
        .zip(&x)
        .map(|(&t, v)| v * dmath::exp(-t / (dur * 0.35)))
        .collect()
}

/// A rush of air that swells in and dies.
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

impl AltoSaxSound {
    fn mine_lab<'c>(&self, ctx: &'c MusicCtx) -> impl Iterator<Item = &'c Event> + 'c {
        let k = self.k;
        let t_ko = ctx.show.t_ko + 0.01;
        ctx.rec.events.iter().filter(move |e| e.who() == Some(k) && e.t <= t_ko)
    }

    /// Its line's note at `t` in its register, or `last` where the line rests.
    fn form2_line(&self, ctx: &MusicCtx, t: f64, last: i32) -> Result<i32, MusicError> {
        let (lo, hi) = self.register(ctx);
        Ok(ctx
            .line_at(self.name(ctx), t)?
            .map_or(last, |m| Self::fit_reg(m, lo, hi)))
    }

    /// The `b`th note of the scale above `m`, held in its register (an octave down past the top).
    fn form2_up(&self, ctx: &MusicCtx, m: i32, b: i64, t: f64) -> Result<i32, MusicError> {
        let hi = self.register(ctx).1 + 5;
        if b <= 0 {
            return Ok(m);
        }
        let up = ctx
            .harmony
            .scale_notes(m + 1, m + 40, Some(ctx.harmony.chord_at(t)))
            .map_err(bad)?;
        let mut n = up.get((b - 1) as usize).copied().unwrap_or(m + 12);
        while n > hi {
            n -= 12;
        }
        Ok(n)
    }

    /// The second form's sounds.
    pub(super) fn form2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        if !self.mine_lab(ctx).any(|e| e.kind == "al_pose") {
            return Ok(());
        }
        let bus = self.bus(ctx);
        let one = ctx.one_voice(self.name(ctx));
        let pan = if self.k == 0 { -0.18 } else { 0.18 };
        let beat = ctx.show.grid.beat;
        let s16 = beat / 4.0;
        let (lo, _) = self.register(ctx);
        let mut last = lo + 12;
        let mut root = last;
        let mut last_sizzle = -9.0;
        let mut sky_root = last;
        let mut sat_root = last;
        let mut pulse_n = 0_i64;
        let mut cols_root = last;
        let fx = |mix: &mut Mix, x: Vec<f64>, t: f64, g: f64, p: f64| mix.place("fx", &Sig::Mono(x), t, g, p);
        for e in self.mine_lab(ctx) {
            let kind = e.kind.as_str();
            if !(kind.starts_with("al_")
                || kind.starts_with("an_")
                || kind.starts_with("au_")
                || kind.starts_with("af_"))
                || kind == "al_pose"
                || kind == "au_col"
                || kind == "af_beat"
            {
                continue;
            }
            let (t, tq) = (e.t, ctx.q16(e.t));
            let seed = noise_seed(H, t * 17.0)?;
            let m = self.form2_line(ctx, tq, last)?;
            last = m;
            let put = |mix: &mut Mix, m: i32, dur: f64, vel: f64, growl: Option<f64>, at: f64, g: f64| -> Played {
                let x = self.tone(ctx, f64::from(m), dur, vel, growl)?;
                let (sig, gg) = self.coloured(ctx, &x, at)?;
                mix.note(&bus, &Sig::Mono(sig), at, g * gg, pan, one);
                Ok(())
            };
            match kind {
                // a new box: a scoop up into its first note
                "al_box" => {
                    root = m;
                    let x = gliss(&self.tone(ctx, f64::from(m), beat * 0.5, 0.8, None)?, 3.0, 0.1)?;
                    let (sig, gg) = self.coloured(ctx, &x, tq)?;
                    mix.note(&bus, &Sig::Mono(sig), tq, 0.3 * gg, pan, one);
                }
                // each light's run: a run up the scale in 16ths, each side starting two steps above the last
                "al_sweep" => {
                    let i = e.i(3).max(0);
                    let run = e.f(11);
                    let n = ((run / s16).round() as i64).clamp(2, 12);
                    for j in 0..n {
                        let tj = tq + j as f64 * s16;
                        let mj = self.form2_up(ctx, root, 2 * i + j, tj)?;
                        let acc = if j == 0 {
                            0.95
                        } else {
                            0.7 + 0.2 * (j as f64 / n as f64)
                        };
                        put(mix, mj, s16 * 0.9, acc, None, tj, 0.34)?;
                    }
                    fx(mix, whoosh(run, 1800.0, seed), tq, 0.05, pan);
                }
                // the light catches them: a squeal a fifth above the run
                "al_burn" => {
                    let hi = self.form2_up(ctx, m, 4, tq)?;
                    let x = gliss(
                        &self.tone(ctx, f64::from(hi + 12), s16 * 2.0, 1.0, Some(0.12))?,
                        2.0,
                        0.04,
                    )?;
                    let (sig, gg) = self.coloured(ctx, &x, tq)?;
                    mix.place(&bus, &Sig::Mono(sig), tq, 0.36 * gg, pan * 0.6);
                    fx(mix, hiss(0.35, seed), tq, 0.12, pan);
                    fx(mix, synth::thud(0.2, 160.0, 70.0, seed), tq, 0.16, 0.0);
                }
                // a touch on a stripe: a low growled stab and a hiss (at most one an 8th)
                "al_sizzle" => {
                    if tq - last_sizzle >= beat / 2.0 - 1e-6 {
                        last_sizzle = tq;
                        put(
                            mix,
                            root - 12 + 7 * i32::from(e.i(5) == 1),
                            s16 * 1.2,
                            0.85,
                            Some(0.35),
                            tq,
                            0.22,
                        )?;
                    }
                    fx(mix, hiss(0.2, seed), t, 0.07, pan);
                }
                // the seal: a held growl on top of the run, a boom under it
                "al_seal" => {
                    let inside = e.i(6) == 1;
                    let top = self.form2_up(ctx, root, 7, tq)?;
                    put(
                        mix,
                        top,
                        beat * 1.4,
                        1.0,
                        Some(0.3),
                        tq,
                        if inside { 0.5 } else { 0.34 },
                    )?;
                    let x = self.tone(ctx, f64::from(top - 7), beat * 1.4, 0.8, None)?;
                    let (sig, gg) = self.coloured(ctx, &x, tq)?;
                    mix.place(&bus, &Sig::Mono(sig), tq, 0.22 * gg, -pan);
                    fx(
                        mix,
                        synth::thud(0.6, 110.0, 40.0, seed),
                        tq,
                        if inside { 0.5 } else { 0.3 },
                        0.0,
                    );
                    fx(mix, whoosh(0.7, 900.0, seed + 3), tq - 0.05, 0.14, 0.0);
                    if inside {
                        fx(mix, hiss(0.8, seed + 7), tq, 0.16, 0.0);
                    }
                }
                // the constellation: its root, and the long note under the joining light
                "an_sky" => {
                    sky_root = m;
                    let (tl, run) = (ctx.q16(e.f(9)), e.f(10));
                    let top = self.form2_up(ctx, sky_root, 9, tl)?;
                    put(mix, top, run * 0.95, 0.8, None, tl, 0.3)?;
                    fx(mix, whoosh(run, 3200.0, seed + 5), tl, 0.05, pan);
                }
                // a star: up the scale down one side, back down the other
                "an_star" => {
                    let i = e.i(3).max(0);
                    let j = if i < 10 { i } else { 19 - i };
                    let mj = self.form2_up(ctx, sky_root, j, tq)?;
                    let hit = e.i(6) == 1;
                    put(
                        mix,
                        mj,
                        s16 * 0.85,
                        if hit { 0.95 } else { 0.7 },
                        None,
                        tq,
                        if hit { 0.34 } else { 0.26 },
                    )?;
                    if hit {
                        fx(mix, hiss(0.18, seed), tq, 0.08, pan);
                    }
                }
                // the joining light ran over them: a squeal
                "an_draw" => {
                    let hi = self.form2_up(ctx, sky_root, 11, tq)?;
                    let x = gliss(&self.tone(ctx, f64::from(hi), s16 * 2.0, 1.0, Some(0.12))?, 2.0, 0.04)?;
                    let (sig, gg) = self.coloured(ctx, &x, tq)?;
                    mix.place(&bus, &Sig::Mono(sig), tq, 0.34 * gg, pan * 0.6);
                    fx(mix, hiss(0.3, seed), tq, 0.1, pan);
                }
                // a touch on a line: a low stab and a hiss (at most one an 8th)
                "an_fence" => {
                    if tq - last_sizzle >= beat / 2.0 - 1e-6 {
                        last_sizzle = tq;
                        put(mix, sky_root - 12, s16 * 1.2, 0.85, Some(0.35), tq, 0.22)?;
                    }
                    fx(mix, hiss(0.2, seed), t, 0.07, pan);
                }
                // the shooting star: a glide up into the top and a rush of air
                "an_shot" => {
                    let fl = e.f(9);
                    let top = self.form2_up(ctx, sky_root, 11, tq)?;
                    let x = gliss(&self.tone(ctx, f64::from(top), fl * 1.1, 0.95, None)?, 7.0, fl * 0.8)?;
                    let (sig, gg) = self.coloured(ctx, &x, tq)?;
                    mix.place(&bus, &Sig::Mono(sig), tq, 0.32 * gg, pan * 0.5);
                    fx(mix, whoosh(fl * 1.2, 2600.0, seed), tq, 0.16, 0.0);
                }
                // it lands: the top note held over a boom
                "an_land" => {
                    let hit = e.i(5) == 1;
                    let top = self.form2_up(ctx, sky_root, 14, tq)?;
                    put(mix, top, beat * 1.2, 1.0, Some(0.25), tq, if hit { 0.48 } else { 0.32 })?;
                    let x = self.tone(ctx, f64::from(top - 12), beat * 1.2, 0.8, None)?;
                    let (sig, gg) = self.coloured(ctx, &x, tq)?;
                    mix.place(&bus, &Sig::Mono(sig), tq, 0.2 * gg, -pan);
                    fx(
                        mix,
                        synth::thud(0.6, 120.0, 42.0, seed),
                        tq,
                        if hit { 0.5 } else { 0.3 },
                        0.0,
                    );
                    fx(mix, hiss(0.7, seed + 7), tq, 0.14, 0.0);
                }
                // the satellite rises: a glide up into a high note held as it climbs, a rush of air
                "au_sat" => {
                    sat_root = m;
                    pulse_n = 0;
                    let rise = (e.f(4) - t).max(beat * 0.5);
                    let top = self.form2_up(ctx, sat_root, 7, tq)?;
                    let x = gliss(
                        &self.tone(ctx, f64::from(top), rise * 1.2, 0.9, None)?,
                        12.0,
                        rise * 0.8,
                    )?;
                    let (sig, gg) = self.coloured(ctx, &x, tq)?;
                    mix.place(&bus, &Sig::Mono(sig), tq, 0.3 * gg, pan * 0.5);
                    fx(mix, whoosh(rise * 1.3, 1400.0, seed), tq, 0.12, 0.0);
                }
                // each beat's thump down the column: a line that circles round the chord, an accent when it lands
                "au_pulse" => {
                    const STEPS: [i64; 8] = [4, 6, 5, 7, 6, 8, 7, 9];
                    let hit = e.i(5) == 1;
                    let mj = self.form2_up(ctx, sat_root, STEPS[(pulse_n % 8) as usize], tq)?;
                    pulse_n += 1;
                    put(
                        mix,
                        mj,
                        beat * 0.45,
                        if hit { 1.0 } else { 0.75 },
                        if hit { Some(0.15) } else { None },
                        tq,
                        if hit { 0.4 } else { 0.28 },
                    )?;
                    fx(
                        mix,
                        synth::thud(0.25, 140.0, 60.0, seed),
                        tq,
                        if hit { 0.22 } else { 0.1 },
                        0.0,
                    );
                    if hit {
                        fx(mix, hiss(0.25, seed + 3), tq, 0.1, pan);
                    }
                }
                // the column's burn: a hiss
                "au_burn" => {
                    fx(mix, hiss(0.12, seed), t, 0.05, pan);
                }
                // it lands: the top note held over a boom
                "au_land" => {
                    let hit = e.i(5) == 1;
                    let top = self.form2_up(ctx, sat_root, 11, tq)?;
                    put(mix, top, beat * 1.2, 1.0, Some(0.25), tq, if hit { 0.48 } else { 0.32 })?;
                    let x = self.tone(ctx, f64::from(top - 12), beat * 1.2, 0.8, None)?;
                    let (sig, gg) = self.coloured(ctx, &x, tq)?;
                    mix.place(&bus, &Sig::Mono(sig), tq, 0.2 * gg, -pan);
                    fx(
                        mix,
                        synth::thud(0.7, 110.0, 38.0, seed),
                        tq,
                        if hit { 0.55 } else { 0.32 },
                        0.0,
                    );
                    fx(mix, hiss(0.7, seed + 7), tq, 0.14, 0.0);
                }
                // the dance floor wakes: a run up the chord in 16ths, a rush of air
                "af_floor" => {
                    cols_root = m;
                    for (j, st) in [0_i64, 2, 4, 7].into_iter().enumerate() {
                        let tj = tq + j as f64 * s16;
                        let mj = self.form2_up(ctx, cols_root, st, tj)?;
                        put(mix, mj, s16 * 0.95, 0.7 + 0.08 * j as f64, None, tj, 0.3)?;
                    }
                    fx(mix, whoosh(beat, 2000.0, seed), tq, 0.08, 0.0);
                }
                // a hop: a quick scoop
                "af_hop" => {
                    fx(mix, whoosh(0.22, 2600.0, seed), tq, 0.05, pan);
                }
                // each beat's columns: a stabbed chord on a line that climbs and turns back; the last holds on
                "af_rise" => {
                    const STEPS: [i64; 8] = [4, 6, 5, 7, 6, 8, 7, 9];
                    let b = e.i(3).clamp(0, 7);
                    let hit = e.i(4) == 1;
                    let last_beat = b == 7;
                    let mj = self.form2_up(ctx, cols_root, STEPS[b as usize], tq)?;
                    let under = self.form2_up(ctx, cols_root, STEPS[b as usize] - 2, tq)?;
                    let dur = if last_beat { beat * 1.3 } else { beat * 0.4 };
                    put(
                        mix,
                        mj,
                        dur,
                        if hit { 1.0 } else { 0.78 },
                        if hit { Some(0.18) } else { None },
                        tq,
                        if hit { 0.42 } else { 0.3 },
                    )?;
                    let x = self.tone(ctx, f64::from(under), dur, 0.7, None)?;
                    let (sig, gg) = self.coloured(ctx, &x, tq)?;
                    mix.place(&bus, &Sig::Mono(sig), tq, 0.18 * gg, -pan);
                    fx(
                        mix,
                        synth::thud(if last_beat { 0.6 } else { 0.25 }, 150.0, 55.0, seed),
                        tq,
                        if hit { 0.24 } else { 0.12 } + if last_beat { 0.2 } else { 0.0 },
                        0.0,
                    );
                    fx(mix, whoosh(0.3, 2400.0, seed + 5), tq - 0.04, 0.07, 0.0);
                    if hit {
                        fx(mix, hiss(0.3, seed + 3), tq, 0.1, pan);
                    }
                }
                // the burn: a hiss
                "af_burn" => {
                    fx(mix, hiss(0.12, seed), t, 0.05, pan);
                }
                _ => {}
            }
        }
        Ok(())
    }
}
