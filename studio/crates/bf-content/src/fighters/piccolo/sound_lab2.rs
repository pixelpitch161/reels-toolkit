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
            let mine = [
                "pt_", "po_", "pg_", "pb_", "pk_", "pe_", "pch_", "pec_", "pst_", "pfl_", "psp_", "pgf_",
            ]
            .iter()
            .any(|p| kind.starts_with(p))
                && kind != "pch_at";
            let shot = (kind == "pc_proj" || kind == "pc_hit") && (3..=8).contains(&e.i(4));
            if !(mine || shot) || kind == "pt_lines" || kind == "pgf_path" {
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
                        note(
                            mix,
                            mi.min(top),
                            0.04,
                            0.4 + 0.05 * f64::from(i),
                            tq + f64::from(i) * s16 / 2.0,
                            0.08,
                        )?;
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
                // ---- take two
                // PT4 birdsong: bird calls, quick grace notes and little trills up high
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
                // PT5 the key ring: keys clicking out, a whirr, the clack of each cut
                "pk_ring" => {
                    for i in 0..6 {
                        fx(
                            mix,
                            ping(1900.0 + 150.0 * f64::from(i), 0.05),
                            t + f64::from(i) * 0.025,
                            0.05,
                        );
                    }
                    fx(mix, whoosh(e.f(3), 2200.0, seed), t, 0.04);
                    note(mix, self.step_up(ctx, m, 3, tq)?, 0.08, 0.6, tq, 0.1)?;
                }
                "pk_cut" => {
                    fx(mix, ping(2100.0, 0.07), t, 0.07);
                    fx(mix, synth::thud(0.12, 260.0, 110.0, seed), t, 0.12);
                    note(mix, self.step_up(ctx, m, 2 + e.i(3) % 3, tq)?, 0.05, 0.7, t, 0.08)?;
                }
                "pk_back" => {
                    for i in 0..6 {
                        fx(
                            mix,
                            ping(2600.0 - 150.0 * f64::from(i), 0.04),
                            t + f64::from(i) * 0.02,
                            0.04,
                        );
                    }
                }
                // PT6 out of earshot: a run climbing past the top, then only a thin whine
                "pe_note" => {
                    let wind = e.f(5);
                    let n = ((wind / (s16 / 2.0)).round() as i32).clamp(2, 12);
                    for i in 0..n {
                        let mi = self.step_up(ctx, top - 12, i64::from(i) + 1, tq)?;
                        let fade = 1.0 - f64::from(i) / f64::from(n);
                        note(
                            mix,
                            mi.min(top),
                            0.04,
                            0.5,
                            tq + f64::from(i) * s16 / 2.0,
                            0.09 * fade + 0.02,
                        )?;
                    }
                    fx(mix, ping(9500.0, 0.9), t + wind, 0.03);
                }
                "pe_lost" => {
                    fx(mix, ping(7800.0, 1.2), t, 0.04);
                    fx(mix, ping(7950.0, 1.2), t, 0.035);
                    fx(mix, synth::thud(0.2, 150.0, 70.0, seed), t, 0.12);
                }
                // PO4 the chandelier: crystal tinkling as it hangs, the note climbing, the crash
                "pch_hang" => {
                    let dur = e.f(5);
                    fx(mix, crash(14, dur, seed), t, 0.05);
                    let n = 4;
                    for i in 0..n {
                        let ti = tq + dur * f64::from(i) / f64::from(n);
                        note(
                            mix,
                            self.step_up(ctx, top - 12, 2 * i64::from(i) + 1, ti)?,
                            dur / f64::from(n),
                            0.7,
                            ti,
                            0.16,
                        )?;
                    }
                }
                "pch_fall" => {
                    fx(mix, whoosh(0.12, 2500.0, seed), t, 0.1);
                    fx(mix, crash(60, 0.5, seed + 1), t + 0.12, 0.34);
                    note(mix, top, 0.5, 1.0, t + 0.12, 0.28)?;
                    if e.i(5) == 1 {
                        fx(mix, synth::thud(0.4, 120.0, 45.0, seed), t + 0.12, 0.3);
                    }
                }
                // PO5 echo canon: four notes, and each rope plays each one back, quieter, when its ring arrives
                "pec_note" => {
                    let n = e.i(3);
                    let mm = self.step_up(ctx, top - 12, [1, 3, 5, 8][(n.clamp(0, 3)) as usize], tq)?;
                    note(mix, mm, 0.7 * beat, 0.9, tq, 0.22)?;
                    let c = [e.f(4), e.f(5)];
                    let a = 3.0;
                    for d in [a - c[0], a + c[0], a - c[1], a + c[1]] {
                        let back = 2.0 * d.max(0.1) / e.f(6);
                        note(mix, mm, 0.5 * beat, 0.55, t + back, 0.08)?;
                    }
                }
                "pec_hit" => fx(mix, synth::thud(0.08, 280.0, 120.0, seed), t, 0.06),
                // PO6 the glass statue: frost gathering, a held note, the crack of the glass closing; the break
                "pst_note" => {
                    fx(mix, crash(10, e.f(5), seed), t, 0.05);
                    note(mix, top, e.f(5) + 0.3, 0.9, tq, 0.24)?;
                }
                "pst_glass" => {
                    fx(mix, crash(20, 0.15, seed), t, 0.18);
                    fx(mix, synth::thud(0.2, 200.0, 90.0, seed), t, 0.14);
                }
                "pst_break" => {
                    let big = if e.i(5) == 1 { 1.0 } else { 0.5 };
                    fx(mix, crash(40, 0.3, seed), t, 0.3 * big);
                    if e.i(5) == 1 {
                        note(mix, self.step_up(ctx, m, 5, tq)?, 0.3, 1.0, t, 0.22)?;
                        fx(mix, synth::thud(0.35, 130.0, 50.0, seed), t, 0.28);
                    }
                }
                // PG4 the glass floor: creaks and cracks under a climbing note, then it gives
                "pfl_glass" => {
                    let dur = e.f(5);
                    fx(mix, crash(24, dur, seed), t, 0.07);
                    for i in 0..3 {
                        let ti = tq + dur * f64::from(i) / 3.0;
                        note(
                            mix,
                            self.step_up(ctx, top - 12, 3 * i64::from(i) + 2, ti)?,
                            dur / 3.0,
                            0.75,
                            ti,
                            0.18,
                        )?;
                    }
                }
                "pfl_break" => {
                    fx(mix, crash(55, 0.45, seed), t, 0.34);
                    note(mix, top, 0.45, 1.0, tq, 0.28)?;
                    if e.i(6) == 1 {
                        fx(mix, synth::thud(0.5, 100.0, 38.0, seed), t, 0.34);
                    }
                }
                // PG5 crystal spires: a chime for each spire, climbing, and the crash when they all go
                "psp_call" => note(mix, self.step_up(ctx, m, 2, tq)?, 0.1, 0.7, tq, 0.12)?,
                "psp_spire" => {
                    let li = e.i(3);
                    fx(
                        mix,
                        ping(3000.0 + 500.0 * li as f64 + 30.0 * ((t * 40.0) as i64 % 12) as f64, 0.1),
                        t,
                        0.025,
                    );
                }
                "psp_hit" => {
                    fx(mix, synth::thud(0.3, 160.0, 60.0, seed), t, 0.26);
                    note(mix, self.step_up(ctx, m, 4, tq)?, 0.2, 1.0, t, 0.18)?;
                }
                "psp_shatter" => {
                    fx(mix, crash(50, 0.35, seed), t, 0.3);
                    note(mix, top, 0.35, 1.0, tq, 0.24)?;
                }
                // PG6 the shattered floor: three blows on the glass, crackling as it glazes, a run climbing as the light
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
                    note(
                        mix,
                        self.step_up(ctx, top - 12, 2 * e.i(3) as i64, tq)?,
                        0.12,
                        0.9,
                        t,
                        0.14,
                    )?;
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
                        let up = if h == 0 {
                            top
                        } else {
                            self.step_up(ctx, top - 12, 2 * h, t)?
                        };
                        note(
                            mix,
                            up,
                            if h == 0 { 0.3 * beat } else { 0.08 },
                            0.9 - 0.1 * h as f64,
                            t,
                            0.24 - 0.04 * h as f64,
                        )?;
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
