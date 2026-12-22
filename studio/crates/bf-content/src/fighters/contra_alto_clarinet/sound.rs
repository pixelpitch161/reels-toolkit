//! CONTRA-ALTO CLARINET's part: the office (`bf_sim::brain::contralto`) as music, on the techniques its real players
//! have.
//!
//! SEE ATTACHED (`ca_*`): every flick is a slap-tongued low note and the ping of a wire. Its closed tube sounds the odd
//! overtones, so the clips do: the first clip on the enemy holds the root, the second the fifth over its octave, the
//! third the third above that, the fourth the flat seventh, an unfinished chord that grows clip by clip. When the chain
//! is tight the whole chord swells; the yank is a slide up the tube, and the slam lands on the low root and finishes it.
//! The chain's rattle is the instrument's own key clatter.
//!
//! TAKE A NUMBER (`cs_*`): the ticket slaps on; before each blow the keys tick like a machine taking its number; No. 1 is
//! the low root, No. 3 the fifth, DENIED a growled slap at the bottom of the instrument. The refused attack crumples.
//!
//! PULLED INTO A MEETING (`cm_*`): the box pours out in pings; the magnet hums, a growl that swells while the chain
//! points; the flight is a rip up the tube; CLANG. Then almost nothing: a few tiptoed soft notes, a dragged slide down,
//! and a small, late CLONK.
//!
//! NO PAPERCLIPS (`cp_*`): the motor is a flutter tongue that climbs with the paper; the strips come out up the odd
//! overtones; the machine chokes on a growl that dies; it coughs air through the horn; and the strips slap together.

use bf_core::harmony::HarmonyError;
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Play, Swell, Technique};
use bf_sound::voice::pp;

use super::finale;
use super::voice;

/// The name the part's errors carry.
const H: &str = "CONTRA-ALTO CLARINET";
/// The lowest root of its part: its lowest note, G flat 1.
const LOW: i32 = 30;
/// The odd overtones over the root, in semitones: 1, 3, 5, 7.
const ODD: [i32; 4] = [0, 19, 28, 34];

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// CONTRA-ALTO CLARINET's part.
#[derive(Clone, Copy, Debug)]
pub struct ContraAltoSound {
    k: usize,
}

impl ContraAltoSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> ContraAltoSound {
        ContraAltoSound { k }
    }

    fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
    }

    /// The four odd overtones over the chord at `t`, from the chord's root in the instrument's bottom octave: the fifth
    /// and the third are the chord's own, the seventh the song's nearest scale note to it.
    fn odd(&self, ctx: &MusicCtx, t: f64) -> Result<[f64; 4], MusicError> {
        let ch = ctx.harmony.chord_at(t);
        let r = ctx.harmony.root_above(ch, LOW).map_err(bad)?;
        let chord = ctx.harmony.chord_tones(r + 12, r + 32, ch).map_err(bad)?;
        let scale = ctx.harmony.scale_notes(r + 31, r + 37, Some(ch)).map_err(bad)?;
        let near = |of: &[i32], m: i32| of.iter().copied().min_by_key(|x| ((x - m).abs(), *x)).unwrap_or(m);
        Ok([
            f64::from(r),
            f64::from(near(&chord, r + ODD[1])),
            f64::from(near(&chord, r + ODD[2])),
            f64::from(near(&scale, r + ODD[3])),
        ])
    }

    /// `play` on the built instrument under Composed, on the plain reed under Classic; its first quarter second at the
    /// level `rms`.
    fn blow(&self, ctx: &MusicCtx, play: &Play, rms: f64) -> Result<Vec<f64>, MusicError> {
        let play = Play {
            dur: round_nd(play.dur, 3),
            vel: round_nd(play.vel, 2),
            ..play.clone()
        };
        let pp_name = &ctx.cfg[self.k].pp;
        let cap = round_nd(play.dur + 0.35, 2);
        let level = Some((0.25, rms));
        if let Some(x) = crate::fighters::clarinet::sound::built_reed(ctx, pp_name, &play, cap, level)? {
            return Ok(x.to_vec());
        }
        let off = play.scoop.unwrap_or(Bend {
            cents: 0.0,
            at: 0.0,
            over: 0.0,
        });
        let f = pp::midi_hz(play.midi);
        let x = pp::to_48k(&voice::cane(
            f,
            play.dur,
            play.vel.clamp(0.1, 1.0),
            off.cents,
            off.at + off.over,
        ));
        let head = x.len().min((0.25 * SRF) as usize).max(1);
        let level = (x[..head].iter().map(|v| v * v).sum::<f64>() / head as f64).sqrt() + 1e-9;
        Ok(x.iter().map(|v| v * rms / level).collect())
    }

    /// A slap-tongued note: the reed's pop and a short, dry note under it.
    fn slap(&self, ctx: &MusicCtx, m: f64, dur: f64, rms: f64) -> Result<Vec<f64>, MusicError> {
        let play = Play {
            technique: Technique::Slap,
            accent: 0.5,
            ..Play::plain(m, dur, 0.95)
        };
        self.blow(ctx, &play, rms)
    }

    /// A clatter of its keys: `n` clicks over `secs`, at `m` and round it, like a chain shaken.
    fn clatter(&self, ctx: &MusicCtx, mix: &mut Mix, at: (f64, f64), n: usize, m: f64, gain: f64) -> Played {
        let (t, secs) = at;
        let bus = self.bus(ctx);
        for j in 0..n {
            let up = [0.0, 7.0, 3.0, 10.0][j % 4];
            let play = Play {
                technique: Technique::KeyClick,
                ..Play::plain(m + up, 0.06, 0.9)
            };
            let x = self.blow(ctx, &play, 0.07)?;
            let tj = t + secs * j as f64 / n.max(1) as f64;
            mix.place(&bus, &Sig::Mono(x), tj, gain, self.pan());
            mix.place(
                "fx",
                &Sig::Mono(synth::hat(0.02, false)),
                tj,
                0.5 * gain * 0.1,
                self.pan(),
            );
        }
        Ok(())
    }

    /// The ping of a steel wire.
    fn ping(&self, mix: &mut Mix, t: f64, m: f64, gain: f64) {
        let x = synth::chime(m, 0.16);
        mix.place("fx", &Sig::Mono(x), t, gain, self.pan());
        mix.place("fx", &Sig::Mono(synth::hat(0.018, false)), t, 0.6 * gain, self.pan());
    }

    /// Paper: a rustle of `secs`.
    fn paper(&self, mix: &mut Mix, t: f64, secs: f64, gain: f64) {
        let x = synth::whoosh(secs, 2600.0, 7800.0, false, seed_at(t));
        mix.place("fx", &Sig::Mono(x), t, gain, self.pan());
    }

    /// SEE ATTACHED's sounds.
    fn attached(&self, ctx: &MusicCtx, mix: &mut Mix, e: &bf_core::event::Event, next_end: f64) -> Played {
        let (bus, pan, beat) = (self.bus(ctx), self.pan(), ctx.show.grid.beat);
        let t = e.t;
        match e.kind.as_str() {
            // the flick: a dry slap on the low root as it lets go
            "ca_wind" => {
                let go = e.f(3);
                let tq = ctx.q16(go);
                let m = self.odd(ctx, tq)?;
                let x = self.slap(ctx, m[0], 0.16, 0.13)?;
                mix.place(&bus, &Sig::Mono(x), tq, 0.33, pan);
                self.ping(mix, go, 98.0, 0.035);
            }
            // clip after clip the odd overtones pile up, each held until the chain is gone
            "ca_bite" => {
                let (first, n) = (e.i(5).clamp(0, 3) as usize, e.i(6).max(1) as usize);
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                for (j, i) in (first..(first + n).min(4)).enumerate() {
                    let at = tq + 0.09 * j as f64;
                    let held = (next_end - at).clamp(0.3, 2.6 * beat);
                    let up = if i == 0 { 12.0 } else { 0.0 };
                    let play = Play {
                        swell: Some(Swell {
                            from: 0.9,
                            to: 0.45,
                            over: 0.35,
                        }),
                        accent: 0.2,
                        ..Play::plain(m[i] + up, held, 0.6)
                    };
                    let x = self.blow(ctx, &play, 0.1)?;
                    mix.place(&bus, &Sig::Mono(x), at, 0.27, pan + 0.08 * i as f64);
                    self.ping(mix, at, 88.0 + 3.0 * i as f64, 0.06);
                }
            }
            "ca_loose" => self.ping(mix, t, 91.0 + (e.i(3) % 4) as f64, 0.02),
            // a clip the teeth spit out, and one that leaps at the enemy
            "ca_pick" if e.i(4) == 3 => {
                self.ping(mix, t, 97.0 + (e.i(3) % 3) as f64, 0.05);
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.05, 900.0, 400.0, seed_at(t))),
                    t,
                    0.06,
                    pan,
                );
            }
            "ca_pick" if e.i(4) == 4 => {
                mix.place(
                    "fx",
                    &Sig::Mono(synth::whoosh(0.2, 900.0, 3600.0, true, seed_at(t))),
                    t,
                    0.05,
                    pan,
                );
            }
            // it lands on the chain's end
            "ca_stomp" => {
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.16, 150.0, 60.0, seed_at(t))),
                    t,
                    0.12,
                    pan,
                );
                self.clatter(ctx, mix, (t, 0.16), 4, 60.0, 0.5)?;
            }
            "ca_reel" => self.clatter(ctx, mix, (t, 0.12), 3, 64.0, 0.45)?,
            // the chain is tight: the whole unfinished chord swells into the yank, the wire creaking
            "ca_taut" => {
                let t1 = e.f(3);
                let m = self.odd(ctx, ctx.q16(t1))?;
                let len = (t1 - t).max(0.15);
                for (i, mi) in m.iter().enumerate().skip(1) {
                    let play = Play {
                        swell: Some(Swell {
                            from: 0.25,
                            to: 1.0,
                            over: round_nd(len, 3),
                        }),
                        technique: Technique::Breath,
                        ..Play::plain(*mi, len, 0.9)
                    };
                    let x = self.blow(ctx, &play, 0.07)?;
                    mix.place(&bus, &Sig::Mono(x), t, 0.33, pan + 0.08 * i as f64);
                }
                let x = synth::whoosh(len, 900.0, 4200.0, true, seed_at(t));
                mix.place("fx", &Sig::Mono(x), t, 0.05, pan);
            }
            // snatched: a rip up the tube, over the top and down
            "ca_yank" => {
                let t2 = e.f(3);
                let m = self.odd(ctx, ctx.q16(t))?;
                let play = Play {
                    accent: 0.8,
                    scoop: Some(Bend {
                        cents: -1200.0,
                        at: 0.0,
                        over: 0.16,
                    }),
                    bend: Some(Bend {
                        cents: -900.0,
                        at: round_nd(0.55 * (t2 - t), 3),
                        over: round_nd((0.45 * (t2 - t)).max(0.05), 3),
                    }),
                    ..Play::plain(m[1], (t2 - t).max(0.2), 1.0)
                };
                let x = self.blow(ctx, &play, 0.14)?;
                mix.place(&bus, &Sig::Mono(x), t, 0.39, pan);
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.1, 420.0, 160.0, seed_at(t))),
                    t,
                    0.12,
                    pan,
                );
                self.ping(mix, t, 86.0, 0.1);
                let x = synth::whoosh((t2 - t).max(0.2), 500.0, 2200.0, true, seed_at(t) + 1);
                mix.place("fx", &Sig::Mono(x), t, 0.08, pan);
            }
            // slammed: the low root finishes the chord, the clips fly off
            "ca_land" => {
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                let x = self.slap(ctx, m[0], 0.5, 0.2)?;
                mix.place(&bus, &Sig::Mono(x), tq, 0.48, pan);
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.55, 92.0, 30.0, seed_at(t))),
                    t,
                    0.28,
                    pan,
                );
                mix.place("fx", &Sig::Mono(synth::crash(0.9)), t, 0.07, pan);
                for j in 0..e.i(5).clamp(1, 4) {
                    self.ping(mix, t + 0.06 + 0.05 * j as f64, 90.0 + 4.0 * j as f64, 0.05);
                }
            }
            "ca_break" => self.clatter(ctx, mix, (t, 0.2), 4, 62.0, 0.5)?,
            _ => {}
        }
        Ok(())
    }

    /// TAKE A NUMBER's sounds.
    fn number(&self, ctx: &MusicCtx, mix: &mut Mix, e: &bf_core::event::Event) -> Played {
        let (bus, pan, beat) = (self.bus(ctx), self.pan(), ctx.show.grid.beat);
        let t = e.t;
        match e.kind.as_str() {
            // the ticket slaps on; the machine ticks its way to each blow
            "cs_start" => {
                self.paper(mix, t, 0.12, 0.09);
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.05, 520.0, 260.0, seed_at(t))),
                    t + 0.1,
                    0.08,
                    pan,
                );
                for j in 0..12 {
                    let at = t + 0.5 * beat * f64::from(j);
                    // it holds its breath on the blows
                    if j % 4 != 0 {
                        let play = Play {
                            technique: Technique::KeyClick,
                            ..Play::plain(66.0 + f64::from(j % 2) * 5.0, 0.05, 0.9)
                        };
                        let x = self.blow(ctx, &play, 0.07)?;
                        mix.place(&bus, &Sig::Mono(x), at, 0.35, pan);
                    }
                }
            }
            "cs_lock" => {
                let x = synth::whoosh(0.24, 400.0, 1500.0, true, seed_at(t));
                mix.place("fx", &Sig::Mono(x), t, 0.05, pan);
            }
            "cs_stamp" => {
                let i = e.i(3).clamp(0, 2) as usize;
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                let (x, g) = if i == 2 {
                    let play = Play {
                        technique: Technique::Growl,
                        accent: 1.0,
                        ..Play::plain(m[0], 0.8 * beat, 1.0)
                    };
                    (self.blow(ctx, &play, 0.2)?, 0.7)
                } else {
                    // No. 1 the root, No. 3 the third overtone
                    (self.slap(ctx, [m[0] + 12.0, m[1]][i], 0.28, 0.17)?, 0.6)
                };
                mix.place(&bus, &Sig::Mono(x), tq, g, pan);
                if i == 2 {
                    let x = self.slap(ctx, m[0], 0.3, 0.2)?;
                    mix.place(&bus, &Sig::Mono(x), tq, 0.6, pan);
                    mix.place("fx", &Sig::Mono(synth::crash(1.0)), t, 0.07, pan);
                }
                let big = if i == 2 { 1.0 } else { 0.62 };
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.5, 100.0, 34.0, seed_at(t))),
                    t,
                    0.3 * big,
                    pan,
                );
                // the wooden block's knock and the wet ink
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.07, 640.0, 300.0, seed_at(t) + 1)),
                    t,
                    0.16 * big,
                    pan,
                );
                self.paper(mix, t + 0.02, 0.1, 0.05);
            }
            // the refused attack crumples: paper, and a note that gives up
            "cs_refuse" => {
                for j in 0..3 {
                    self.paper(mix, t + 0.07 * f64::from(j), 0.09, 0.07);
                }
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                let play = Play {
                    bend: Some(Bend {
                        cents: -700.0,
                        at: 0.05,
                        over: 0.3,
                    }),
                    ..Play::plain(m[1], 0.36, 0.5)
                };
                let x = self.blow(ctx, &play, 0.1)?;
                mix.place(&bus, &Sig::Mono(x), tq, 0.4, -pan);
            }
            _ => {}
        }
        Ok(())
    }

    /// PULLED INTO A MEETING's sounds.
    fn meeting(&self, ctx: &MusicCtx, mix: &mut Mix, e: &bf_core::event::Event) -> Played {
        let (bus, pan, beat) = (self.bus(ctx), self.pan(), ctx.show.grid.beat);
        let t = e.t;
        match e.kind.as_str() {
            // the magnet stands up and hums: a growl under everything that swells until the enemy flies
            "cm_start" => {
                let t0 = t + 2.0 * beat;
                let m = self.odd(ctx, ctx.q16(t0))?;
                let len = 2.0 * beat;
                let play = Play {
                    technique: Technique::Growl,
                    swell: Some(Swell {
                        from: 0.2,
                        to: 1.0,
                        over: round_nd(len, 3),
                    }),
                    ..Play::plain(m[0], len, 0.9)
                };
                let x = self.blow(ctx, &play, 0.09)?;
                mix.place(&bus, &Sig::Mono(x), t0, 0.55, 0.0);
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.35, 110.0, 44.0, seed_at(t0))),
                    t0,
                    0.16,
                    0.0,
                );
                self.paper(mix, t, 0.2, 0.05);
            }
            // the box pours out
            "cm_box" => {
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                for j in 0..9 {
                    let at = t + 0.035 * f64::from(j);
                    self.ping(mix, at, 84.0 + f64::from((j * 5) % 13), 0.05);
                }
                for (j, mi) in m.iter().enumerate().skip(1).take(e.i(5).clamp(1, 3) as usize) {
                    let x = self.slap(ctx, *mi, 0.14, 0.12)?;
                    mix.place(&bus, &Sig::Mono(x), tq + 0.08 * j as f64, 0.4, pan);
                }
            }
            // the chain lifts and points: a thin high note, held, trembling
            "cm_point" if e.i(3) != 0 => {
                let m = self.odd(ctx, ctx.q16(t))?;
                let play = Play {
                    technique: Technique::Flutter,
                    ..Play::plain(m[3], beat, 0.5)
                };
                let x = self.blow(ctx, &play, 0.06)?;
                mix.place(&bus, &Sig::Mono(x), t, 0.4, -pan);
                self.clatter(ctx, mix, (t, 0.9 * beat), 8, 62.0, 0.35)?;
            }
            // the flight: a rip up the whole tube
            "cm_fly" => {
                let m = self.odd(ctx, ctx.q16(t))?;
                let len = 0.75 * beat;
                let play = Play {
                    accent: 0.6,
                    scoop: Some(Bend {
                        cents: -1900.0,
                        at: 0.0,
                        over: round_nd(len, 3),
                    }),
                    ..Play::plain(m[2], len, 1.0)
                };
                let x = self.blow(ctx, &play, 0.13)?;
                mix.place(&bus, &Sig::Mono(x), t, 0.5, 0.0);
                let x = synth::whoosh(len, 500.0, 3200.0, true, seed_at(t));
                mix.place("fx", &Sig::Mono(x), t, 0.09, 0.0);
            }
            "cm_clang" => {
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                if e.i(7) != 0 {
                    let x = self.slap(ctx, m[0], 0.45, 0.2)?;
                    mix.place(&bus, &Sig::Mono(x), tq, 0.62, 0.0);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::thud(0.5, 110.0, 36.0, seed_at(t))),
                        t,
                        0.28,
                        0.0,
                    );
                }
                // struck steel: a bell with a sour overtone
                for (up, g) in [(55.0, 0.12), (61.3, 0.09), (74.6, 0.06)] {
                    mix.place("fx", &Sig::Mono(synth::chime(up, 1.0)), t, g, 0.0);
                }
                mix.place("fx", &Sig::Mono(synth::crash(0.8)), t, 0.05, 0.0);
                // it peels off and sneaks away: three soft steps, each a little further up
                if e.i(7) != 0 {
                    for (j, up) in [m[1], m[2], m[3]].iter().enumerate() {
                        let x = self.slap(ctx, *up, 0.07, 0.07)?;
                        mix.place(&bus, &Sig::Mono(x), tq + (0.25 + 0.25 * j as f64) * beat, 0.4, -pan);
                    }
                }
            }
            // then it is dragged back, its feet squeaking
            "cm_drag" => {
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                let len = 1.25 * beat;
                let play = Play {
                    technique: Technique::Flutter,
                    bend: Some(Bend {
                        cents: -1200.0,
                        at: 0.0,
                        over: round_nd(len, 3),
                    }),
                    ..Play::plain(m[2], len, 0.6)
                };
                let x = self.blow(ctx, &play, 0.08)?;
                mix.place(&bus, &Sig::Mono(x), t, 0.42, pan);
                let x = synth::whoosh(len, 1400.0, 3000.0, true, seed_at(t));
                mix.place("fx", &Sig::Mono(x), t, 0.035, pan);
            }
            "cm_clonk" => {
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                let x = self.slap(ctx, m[1], 0.12, 0.14)?;
                mix.place(&bus, &Sig::Mono(x), tq, 0.55, pan);
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.09, 330.0, 170.0, seed_at(t))),
                    t,
                    0.18,
                    pan,
                );
                mix.place("fx", &Sig::Mono(synth::chime(67.0, 0.35)), t, 0.08, pan);
            }
            // the magnet lets go: everything drops in a heap
            "cm_end" => {
                for j in 0..5 {
                    self.ping(mix, t + 0.05 * f64::from(j), 95.0 - 3.0 * f64::from(j), 0.04);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// NO PAPERCLIPS' sounds.
    fn shredder(&self, ctx: &MusicCtx, mix: &mut Mix, e: &bf_core::event::Event) -> Played {
        let (bus, pan, beat) = (self.bus(ctx), self.pan(), ctx.show.grid.beat);
        let t = e.t;
        match e.kind.as_str() {
            // the motor: a flutter tongue that climbs with the paper's speed
            "cp_start" => {
                let t0 = t + beat;
                let m = self.odd(ctx, ctx.q16(t0))?;
                let len = 3.4 * beat;
                let play = Play {
                    technique: Technique::Flutter,
                    swell: Some(Swell {
                        from: 0.35,
                        to: 1.0,
                        over: round_nd(len, 3),
                    }),
                    scoop: Some(Bend {
                        cents: -1200.0,
                        at: 0.2,
                        over: round_nd(len - 0.2, 3),
                    }),
                    ..Play::plain(m[0] + 12.0, len, 0.9)
                };
                let x = self.blow(ctx, &play, 0.1)?;
                mix.place(&bus, &Sig::Mono(x), t0, 0.5, pan);
                mix.place("fx", &Sig::Mono(synth::thud(0.4, 90.0, 40.0, seed_at(t))), t, 0.16, pan);
                for j in 0..7 {
                    self.paper(
                        mix,
                        t0 + 0.5 * beat * f64::from(j),
                        0.45 * beat,
                        0.025 + 0.006 * f64::from(j),
                    );
                }
            }
            "cp_in" => {
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.3, 130.0, 48.0, seed_at(t))),
                    t,
                    0.24,
                    pan,
                );
                self.paper(mix, t, 0.25, 0.1);
            }
            // strip by strip, up the odd overtones and on
            "cp_strip" => {
                let i = e.i(3).clamp(0, 5) as usize;
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                let up = [m[0], m[0] + 12.0, m[1], m[0] + 24.0, m[2], m[3]][i];
                let x = self.slap(ctx, up, 0.09, 0.13)?;
                mix.place(&bus, &Sig::Mono(x), tq, 0.5, pan);
                self.paper(mix, t, 0.07, 0.09);
            }
            "cp_ride" => {
                let x = synth::whoosh(1.2 * beat, 900.0, 2600.0, true, seed_at(t));
                mix.place("fx", &Sig::Mono(x), t, 0.05, pan);
            }
            // CRUNK: the motor chokes, a growl that dies
            "cp_jam" => {
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                let play = Play {
                    technique: Technique::Growl,
                    accent: 1.0,
                    bend: Some(Bend {
                        cents: -500.0,
                        at: 0.15,
                        over: 0.4,
                    }),
                    ..Play::plain(m[0] + 5.0, 0.6, 1.0)
                };
                let x = self.blow(ctx, &play, 0.18)?;
                mix.place(&bus, &Sig::Mono(x), tq, 0.6, pan);
                mix.place(
                    "fx",
                    &Sig::Mono(synth::thud(0.35, 180.0, 60.0, seed_at(t))),
                    t,
                    0.28,
                    pan,
                );
                self.clatter(ctx, mix, (t, 0.45), 9, 58.0, 0.55)?;
            }
            // a cough: a burst of air through the horn
            "cp_cough" => {
                let m = self.odd(ctx, ctx.q16(t))?;
                let play = Play {
                    technique: Technique::AirTone,
                    accent: 1.0,
                    ..Play::plain(m[0] + 12.0, 0.3, 1.0)
                };
                let x = self.blow(ctx, &play, 0.12)?;
                mix.place(&bus, &Sig::Mono(x), t, 0.6, pan);
                let x = synth::whoosh(0.4 * beat, 600.0, 3000.0, false, seed_at(t));
                mix.place("fx", &Sig::Mono(x), t, 0.12, pan);
            }
            // the strips slap together: six flat claps in a rush, and the low root
            "cp_slap" => {
                let tq = ctx.q16(t);
                let m = self.odd(ctx, tq)?;
                for j in 0..6 {
                    let at = tq - 0.018 * f64::from(5 - j);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::thud(0.04, 760.0 - 60.0 * f64::from(j), 300.0, 11)),
                        at,
                        0.06,
                        pan,
                    );
                }
                let x = self.slap(ctx, m[0], 0.6, 0.21)?;
                mix.place(&bus, &Sig::Mono(x), tq, 0.66, pan);
                mix.place("fx", &Sig::Mono(synth::thud(0.6, 88.0, 28.0, seed_at(t))), t, 0.3, pan);
                mix.place("fx", &Sig::Mono(synth::crash(1.0)), t, 0.08, pan);
            }
            _ => {}
        }
        Ok(())
    }
}

impl ContraAltoSound {
    /// It has won: the gold frame thumps down round it, a pen strikes out the name on it, a note is slapped on
    /// (`finale.rs`).
    fn award(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let t = ctx.show.t_hs + finale::LANDS;
        if !finale::has_time(ctx.show.t_hs, ctx.show.grid.t_glide) {
            return Ok(());
        }
        let x = synth::whoosh(finale::FALLS, 400.0, 1800.0, true, seed_at(t));
        mix.place("fx", &Sig::Mono(x), t - finale::FALLS, 0.05, 0.0);
        mix.place(
            "fx",
            &Sig::Mono(synth::thud(0.35, 120.0, 46.0, seed_at(t))),
            t,
            0.22,
            0.0,
        );
        self.ping(mix, t, 84.0, 0.05);
        for j in 0..2 {
            let x = synth::whoosh(0.09, 1800.0, 5200.0, true, seed_at(t) + 1 + j);
            mix.place("fx", &Sig::Mono(x), t + finale::STRIKE + 0.1 * j as f64, 0.06, 0.0);
        }
        for (i, tn) in finale::notes(ctx.show.t_hs, ctx.show.grid.t_glide, ctx.show.grid.beat).enumerate() {
            let at = tn + 0.1;
            self.paper(mix, at - 0.06, 0.1, 0.08);
            mix.place(
                "fx",
                &Sig::Mono(synth::thud(0.05, 520.0, 260.0, seed_at(at))),
                at,
                0.12,
                0.0,
            );
            self.ping(mix, at + 0.08, 93.0 - 2.0 * i as f64, 0.03);
        }
        Ok(())
    }
}

impl Sound for ContraAltoSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.8
    }

    fn send(&self) -> f64 {
        0.2
    }

    /// The low reeds, their pops and their odd overtones over them.
    fn band(&self) -> (f64, f64) {
        (45.0, 900.0)
    }

    /// Under the VS card: the odd overtones snapped on one by one like clips, onto a long low note.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let m = self.odd(ctx, 0.0)?;
        for (j, up) in [m[1], m[2], m[3]].iter().enumerate() {
            let at = t - 0.09 * (3 - j) as f64;
            let x = self.slap(ctx, *up, 0.1, 0.13)?;
            mix.place(&bus, &Sig::Mono(x), at.max(0.0), 0.45, pan);
            self.ping(mix, at.max(0.0), 92.0 + 3.0 * j as f64, 0.05);
        }
        let play = Play {
            accent: 1.0,
            ..Play::plain(m[0], 0.9, 1.0)
        };
        let x = self.blow(ctx, &play, 0.19)?;
        mix.place(&bus, &Sig::Mono(x), t, 0.6, pan);
        mix.place("fx", &Sig::Mono(synth::thud(0.4, 100.0, 36.0, 5)), t, 0.16, pan);
        Ok(())
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let k = self.k;
        let t_ko = ctx.show.t_ko;
        let mine: Vec<_> = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(k))
            .collect();
        for (j, e) in mine.iter().enumerate() {
            // when the chain the clip hangs in is gone: the yank, or a special that takes it
            let gone = || {
                mine[j..]
                    .iter()
                    .find(|n| {
                        matches!(
                            n.kind.as_str(),
                            "ca_taut" | "ca_yank" | "cm_fly" | "cs_start" | "cp_start"
                        )
                    })
                    .map_or(t_ko, |n| n.t)
            };
            match e.kind.as_bytes() {
                [b'c', b'a', b'_', ..] => self.attached(ctx, mix, e, gone())?,
                [b'c', b's', b'_', ..] => self.number(ctx, mix, e)?,
                [b'c', b'm', b'_', ..] => self.meeting(ctx, mix, e)?,
                [b'c', b'p', b'_', ..] => self.shredder(ctx, mix, e)?,
                _ => {}
            }
        }
        if ctx.show.win == k {
            self.award(ctx, mix)?;
        }
        Ok(())
    }

    /// The K.O.: the unfinished chord comes apart from the top, clip by clip, and the last one is never finished.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let t = ctx.show.t_hs;
        let m = self.odd(ctx, t)?;
        for (j, up) in [m[3], m[2], m[1]].iter().enumerate() {
            let at = t + 0.16 * j as f64;
            let play = Play {
                bend: Some(Bend {
                    cents: -400.0,
                    at: 0.06,
                    over: 0.16,
                }),
                ..Play::plain(*up, 0.24, 0.6)
            };
            let x = self.blow(ctx, &play, 0.12)?;
            mix.place(&bus, &Sig::Mono(x), at, 0.45, pan);
            self.ping(mix, at, 94.0 - 4.0 * j as f64, 0.05);
        }
        // the pink slip comes down after it, a rustle each time it swings
        for j in 0..3 {
            self.paper(mix, t + 0.5 + 0.71 * f64::from(j), 0.3, 0.05 - 0.01 * f64::from(j));
        }
        Ok(())
    }
}
