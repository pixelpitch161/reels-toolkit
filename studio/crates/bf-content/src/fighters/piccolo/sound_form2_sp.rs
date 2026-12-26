//! The PICCOLO's three specials in its second form (`bf_sim::brain::piccolo::specials`), heard: every special plays
//! the piccolo's own notes in the fight's key: bird calls, a canon the ropes sing back, glass; glass is bright pings,
//! never words.

use super::*;

/// A crash of glass: `n` bright pings at scattered pitches, spread over `spread` seconds, and a hiss of fine noise.
fn crash(n: u64, spread: f64, seed: u64) -> Vec<f64> {
    let len = samples(spread + 0.5);
    let mut out = vec![0.0; len];
    let mut s = seed | 1;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s % 10_000) as f64 / 10_000.0
    };
    for _ in 0..n {
        let at = samples(spread * next() * next());
        let f = 2600.0 + 6000.0 * next();
        let x = ping(f, 0.12 + 0.25 * next());
        let g = 0.4 + 0.6 * next();
        for (i, v) in x.iter().enumerate() {
            if let Some(o) = out.get_mut(at + i) {
                *o += v * g / (n as f64).sqrt();
            }
        }
    }
    let hiss = whoosh(spread + 0.3, 7000.0, seed + 5);
    for (o, h) in out.iter_mut().zip(&hiss) {
        *o += 0.6 * h;
    }
    out
}

impl PiccoloSound {
    /// The specials' sounds.
    #[allow(clippy::too_many_lines)]
    pub(super) fn form2_sp(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let beat = ctx.show.grid.beat;
        let s16 = beat / 4.0;
        let top = self.top(ctx);
        let mut last = top - 12;
        let fx = |mix: &mut Mix, x: Vec<f64>, t: f64, g: f64| mix.place("fx", &Sig::Mono(x), t, g, 0.0);
        for e in self.mine_form2(ctx) {
            let kind = e.kind.as_str();
            let mine = ["pb_", "pec_", "pgf_"].iter().any(|p| kind.starts_with(p));
            if !mine || kind == "pgf_path" {
                continue;
            }
            let (t, tq) = (e.t, ctx.q16(e.t));
            let seed = noise_seed(H, t * 23.0)?;
            let m = self.line(ctx, tq, last)?;
            last = m;
            let note = |mix: &mut Mix, m: i32, dur: f64, vel: f64, at: f64, g: f64| -> Played {
                let x = self.played(ctx, f64::from(m), dur, vel)?;
                self.put(ctx, mix, &x, at, g)
            };
            // the trill's two notes: the top, and the scale note just under it
            let under = self.step_up(ctx, top - 3, 1, tq)?.min(top - 1);
            match kind {
                // TRILL, birdsong: bird calls, quick grace notes and little trills up high
                "pb_flock" => {
                    for i in 0..6 {
                        let ti = tq + f64::from(i) * s16 / 2.0;
                        let up = self.step_up(ctx, top - 12, i64::from(i % 3) * 2 + 3, ti)?;
                        note(mix, up, 0.04, 0.6, ti, 0.08)?;
                    }
                    fx(mix, whoosh(0.4, 3200.0, seed), t, 0.06);
                }
                "pb_dive" => {
                    // a call: a grace note flicked up to a short note
                    let i = e.i(3);
                    let hi = self.step_up(ctx, top - 12, 4 + (i % 3), tq)?;
                    note(mix, hi - 2, 0.03, 0.5, t, 0.06)?;
                    note(mix, hi, 0.07, 0.75, t + 0.04, 0.1)?;
                }
                "pb_peck" if e.i(6) == 1 => {
                    fx(mix, synth::thud(0.1, 300.0, 140.0, seed), t, 0.12);
                    fx(mix, ping(5200.0, 0.06), t, 0.03);
                }
                "pb_gone" => {
                    for i in 0..4 {
                        let ti = t + f64::from(i) * 0.06;
                        note(
                            mix,
                            self.step_up(ctx, top - 12, 3 + 2 * i64::from(i), tq)?,
                            0.04,
                            0.5,
                            ti,
                            0.06,
                        )?;
                    }
                }
                // OVER THE BAND, the echo canon: four notes, and each rope plays each one back, quieter, when its ring
                // arrives
                "pec_note" => {
                    let n = e.i(3);
                    let mm = self.step_up(ctx, top - 12, [1, 3, 5, 8][(n.clamp(0, 3)) as usize], tq)?;
                    note(mix, mm, 0.7 * beat, 0.9, tq, 0.22)?;
                    let c = [e.f(4), e.f(5)];
                    let a: f64 = 3.0;
                    for d in [a - c[0], a + c[0], a - c[1], a + c[1]] {
                        let back = 2.0 * d.max(0.1) / e.f(6);
                        note(mix, mm, 0.5 * beat, 0.55, t + back, 0.08)?;
                    }
                }
                "pec_hit" => fx(mix, synth::thud(0.08, 280.0, 120.0, seed), t, 0.06),
                // GLASS SHATTER, the shattered floor: three blows on the glass, crackling as it glazes, a run climbing
                // as the light
                // runs corner to corner, the top note held, then the whole floor gives way
                "pgf_glass" => {
                    // the glass crackling as it breaks, a run climbing as the light races corner to corner, then the
                    // top and the note under it trilled, louder and louder, until it goes
                    let b = e.f(3);
                    fx(mix, crash(70, 1.5 * b, seed), t + 0.05, 0.14);
                    let t1 = tq + 1.5 * b;
                    for i in 0..8 {
                        let ti = t1 + f64::from(i) * b / 8.0;
                        note(
                            mix,
                            self.step_up(ctx, top - 12, i64::from(i), ti)?,
                            b / 8.0,
                            0.7 + 0.04 * f64::from(i),
                            ti,
                            0.2,
                        )?;
                    }
                    fx(mix, whoosh(b, 6000.0, seed + 9), t1, 0.1);
                    let th = t1 + b;
                    let n = ((0.5 * b) / (s16 / 2.0)).round().max(2.0) as i32;
                    for i in 0..n {
                        let g = f64::from(i) / f64::from(n);
                        let ti = th + f64::from(i) * s16 / 2.0;
                        note(
                            mix,
                            if i % 2 == 0 { top } else { under },
                            0.06,
                            0.7 + 0.3 * g,
                            ti,
                            0.1 + 0.14 * g,
                        )?;
                    }
                    fx(mix, whoosh(0.5 * b, 4000.0, seed + 11), th, 0.12);
                }
                "pgf_blow" => {
                    fx(mix, synth::thud(0.4, 110.0, 38.0, seed), t, 0.34);
                    fx(mix, crash(30, 0.25, seed + 1), t, 0.24);
                    fx(mix, ping(5600.0 + 600.0 * e.i(3) as f64, 0.3), t, 0.08);
                    note(mix, self.step_up(ctx, top - 12, 2 * e.i(3), tq)?, 0.12, 0.9, t, 0.14)?;
                }
                "pgf_rumble" => fx(mix, synth::thud(0.12, 70.0, 40.0, seed), t, 0.06 + 0.12 * e.f(3)),
                "pgf_zap" => {
                    fx(mix, whoosh(0.1, 7500.0, seed), t, 0.06);
                    fx(mix, ping(6400.0, 0.08), t, 0.05);
                    fx(mix, synth::thud(0.12, 260.0, 110.0, seed), t, 0.1);
                }
                "pgf_break" => {
                    fx(mix, crash(160, 0.9, seed), t, 0.55);
                    fx(mix, crash(60, 0.25, seed + 7), t, 0.3);
                    fx(mix, synth::thud(0.8, 90.0, 28.0, seed + 3), t, 0.5);
                    fx(mix, synth::thud(0.2, 300.0, 120.0, seed + 4), t, 0.22);
                    note(mix, top, 0.7, 1.0, tq, 0.3)?;
                    note(mix, top - 12, 0.7, 1.0, tq, 0.22)?;
                    if e.i(5) == 1 {
                        note(mix, self.step_up(ctx, top - 12, 4, tq)?, 0.4, 0.9, tq, 0.18)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}
