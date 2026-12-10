//! The rework's round-2 specials (`bf_sim::brain::piccolo::sp`), heard: every special plays the piccolo's own notes in
//! the fight's key: a real trill, a held top note, notes climbing as glass rings; glass is bright pings, never words.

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
    /// The round-2 specials' sounds.
    #[allow(clippy::too_many_lines)]
    pub(super) fn lab2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let beat = ctx.show.grid.beat;
        let s16 = beat / 4.0;
        let top = self.top(ctx);
        let mut last = top - 12;
        let fx = |mix: &mut Mix, x: Vec<f64>, t: f64, g: f64| mix.place("fx", &Sig::Mono(x), t, g, 0.0);
        for e in self.mine_lab(ctx) {
            let kind = e.kind.as_str();
            let mine = kind.starts_with("pt_") || kind.starts_with("po_") || kind.starts_with("pg_");
            let shot = (kind == "pc_proj" || kind == "pc_hit") && (3..=8).contains(&e.i(4));
            if !(mine || shot) || kind == "pt_lines" {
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
                // ---- TRILL
                "pt_trill" => {
                    // a real trill under the shots: the two notes in 32nds the whole way
                    let n = ((e.f(3) / (s16 / 2.0)).round() as i32).clamp(4, 48);
                    for i in 0..n {
                        let ti = tq + f64::from(i) * s16 / 2.0;
                        note(mix, if i % 2 == 0 { top - 12 } else { under - 12 }, 0.05, 0.5, ti, 0.07)?;
                    }
                }
                "pt_wind" => {
                    fx(mix, whoosh(e.f(3), 3000.0, seed), t, 0.06);
                    note(mix, self.step_up(ctx, m, 2, tq)?, 0.05, 0.5, tq, 0.08)?;
                }
                "pt_pull" => {
                    fx(mix, synth::thud(0.3, 180.0, 60.0, seed), t + 0.14, 0.24);
                    fx(mix, ping(4800.0, 0.18), t + 0.14, 0.08);
                    note(mix, top, 0.25, 1.0, t + 0.14, 0.22)?;
                    fx(mix, whoosh(0.16, 3800.0, seed + 2), t, 0.1);
                }
                "pt_loop" => fx(mix, whoosh(e.f(7), 2400.0, seed), t, 0.05),
                // ---- OVER THE BAND
                "po_lob" => {
                    // up and over: a note that climbs, and a whistle of air as it falls
                    let up = self.step_up(ctx, m, 2 + e.i(8), tq)?;
                    note(mix, up, 0.3 * beat, 0.8, tq, 0.18)?;
                    fx(mix, whoosh(e.f(7), 4200.0, seed), t + 0.4 * e.f(7), 0.07);
                }
                "po_land" => {
                    let g = if e.i(5) == 1 { 1.0 } else { 0.55 };
                    fx(mix, synth::thud(0.35, 140.0, 50.0, seed), t, 0.3 * g);
                    fx(mix, ping(3600.0, 0.15), t, 0.06 * g);
                    note(mix, top, 0.12, 0.9, tq, 0.18 * g)?;
                }
                "po_top" => {
                    let wind = e.f(5);
                    let n = ((wind / (s16 / 2.0)).round() as i32).clamp(2, 12);
                    for i in 0..n {
                        let mi = self.step_up(ctx, top - 12, i64::from(i) + 1, tq)?;
                        note(mix, mi.min(top), 0.04, 0.4 + 0.05 * f64::from(i), tq + f64::from(i) * s16 / 2.0, 0.08)?;
                    }
                    // the top note itself, held and piercing
                    note(mix, top, 0.9, 1.0, tq + wind, 0.34)?;
                    fx(mix, whoosh(0.6, 6500.0, seed), t + wind, 0.1);
                }
                "po_daze" => {
                    fx(mix, ping(5200.0, 0.7), t, 0.06);
                    fx(mix, ping(5330.0, 0.7), t, 0.05);
                    fx(mix, synth::thud(0.2, 160.0, 70.0, seed), t, 0.16);
                }
                "po_split" => note(mix, self.step_up(ctx, m, 3, tq)?, 0.06, 0.6, tq, 0.1)?,
                // ---- GLASS SHATTER
                "pg_frost" => {
                    let dur = e.f(3);
                    // the held top note, and the glass crackling as it frosts
                    note(mix, top, dur, 0.85, tq, 0.26)?;
                    fx(mix, crash(18, dur, seed), t, 0.05);
                }
                "pg_burst" => {
                    fx(mix, crash(40, 0.35, seed), t, 0.3);
                    fx(mix, synth::thud(0.4, 120.0, 45.0, seed), t, 0.26);
                }
                "pg_ready" => {
                    let n = ((e.f(4) / (s16 / 2.0)).round() as i32).clamp(2, 16);
                    for i in 0..n {
                        let ti = tq + f64::from(i) * s16 / 2.0;
                        fx(mix, ping(4200.0 + 300.0 * f64::from(i % 3), 0.06), ti, 0.035);
                    }
                }
                "pg_shatter" => {
                    fx(mix, crash(24, 0.2, seed), t, 0.24);
                    note(mix, self.step_up(ctx, m, 5, tq)?, 0.2, 1.0, tq, 0.2)?;
                }
                "pg_box" => fx(mix, crash(6, 0.12, seed), t, 0.08),
                "pg_pane" => {
                    // each pane rings to the next note up
                    let n = e.i(3);
                    let up = self.step_up(ctx, top - 12, 2 * n + 1, tq)?;
                    note(mix, up, 0.8 * beat, 0.7 + 0.08 * n as f64, tq, 0.2)?;
                    fx(mix, ping(3000.0 + 700.0 * n as f64, 0.4), t, 0.06);
                }
                "pg_knock" => fx(mix, ping(3400.0, 0.12), t, 0.05),
                "pg_break" => {
                    fx(mix, crash(50, 0.4, seed), t, 0.34);
                    note(mix, top, 0.4, 1.0, tq, 0.3)?;
                    if e.i(6) == 1 {
                        fx(mix, synth::thud(0.45, 120.0, 40.0, seed), t, 0.32);
                    }
                }
                // ---- the shots
                "pc_proj" => match e.i(4) {
                    3 => {
                        note(mix, if e.i(5) == 0 { top } else { under }, 0.12, 0.9, t, 0.2)?;
                        fx(mix, whoosh(0.12, 5000.0, seed), t, 0.05);
                    }
                    4 => {
                        note(mix, top, 1.2, 0.9, tq, 0.22)?;
                        fx(mix, whoosh(0.3, 5200.0, seed), t, 0.08);
                    }
                    5 => {
                        let up = self.step_up(ctx, top - 12, if e.i(5) == 0 { 2 } else { 4 }, t)?;
                        note(mix, up, 0.06, 0.6, t, 0.11)?;
                    }
                    6 => {
                        let h = e.i(5);
                        let up = if h == 0 { top } else { self.step_up(ctx, top - 12, 2 * h, t)? };
                        note(mix, up, if h == 0 { 0.3 * beat } else { 0.08 }, 0.9 - 0.1 * h as f64, t, 0.24 - 0.04 * h as f64)?;
                    }
                    7 => {
                        note(mix, top, 0.4 * beat, 1.0, tq, 0.3)?;
                        fx(mix, ping(5600.0, 0.3), t, 0.06);
                        fx(mix, synth::thud(0.12, 400.0, 160.0, seed), t, 0.12);
                    }
                    _ => {}
                },
                "pc_hit" => match e.i(4) {
                    3 | 6 => fx(mix, synth::thud(0.2, 170.0, 70.0, seed), t, 0.16),
                    4 => fx(mix, synth::thud(0.15, 220.0, 90.0, seed), t, 0.12),
                    5 => fx(mix, synth::thud(0.1, 240.0, 100.0, seed), t, 0.08),
                    7 => fx(mix, synth::thud(0.4, 130.0, 50.0, seed), t, 0.3),
                    _ => fx(mix, ping(4400.0 + 900.0 * ((e.i(3) % 5) as f64), 0.08), t, 0.025),
                },
                _ => {}
            }
        }
        Ok(())
    }
}
