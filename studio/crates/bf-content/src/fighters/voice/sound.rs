//! VOICE's part while it is on the try-out workbench: karaoke (`bf_sim::brain::voice`) as music. It sings a syllable
//! on every word it lands on (`sing.rs`), the line's tune stepping through the chord; the word before the big jump
//! is held while it flies, and the big word rings out when it comes down. Each theme adds its own touch: the
//! karaoke machine's echo (neon), a hand clap and a falsetto "woo" (disco), a chorus and a gated drum (80s), bubble
//! pops and a boing (bubblegum). Burns sizzle; the slam booms.
//!
//! DOO-WOP (`vd_*`): each word its singer fires is sung as it leaves, DOO and WOP, the three singers on three notes
//! of the chord (low, middle, high), so the stream rolls up the chord; SH-BOOM! is sung by all three, its BOOM
//! landing with the word, and booms. Each theme adds its touch: the karaoke machine's echo (neon), a bass singer's
//! BOM on every beat (doo-wop), finger snaps on two and four (street corner), a backbeat and the diner's bell (diner).
//!
//! WORD STEPS (`vw_*`): it sings up the scale, DO RE MI FA SO LA TI one a beat, from the root of the chord it starts
//! on (each step taken from the song's own scale, bent to the chord it falls on), and holds the high DO an octave
//! up, with the karaoke machine's echo; each landing on a block knocks a little higher, the blocks burst with a
//! crash and a shimmer, and the fall lands with a boom.
//!
//! EARTHQUAKE (`vq_*`): the mic leaves the ball with a rising whoosh; as it falls a bomb's whistle drops in pitch;
//! the drop lands with a deep boom, a crash and a rumble that dies away with the shaking; each bounce is a thud; it
//! flies home with a falling whoosh.

use bf_core::dmath::{self, TAU};
use bf_core::harmony::HarmonyError;
use bf_core::py::py_max;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};

use super::sing::sing;

/// The name the part's errors carry.
const H: &str = "VOICE";

/// The lowest root of its tune.
const LOW: i32 = 57;
/// Words in a line (the engine's).
const WORDS: usize = 7;
/// Each lyric line's tune: the chord tone each word is sung on (0 the root, then up through the chord).
const TUNES: [[usize; WORDS]; 3] = [[0, 0, 1, 1, 2, 1, 3], [2, 1, 0, 1, 2, 3, 4], [0, 1, 2, 3, 2, 1, 3]];

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// `x` scaled.
fn gained(x: &[f64], g: f64) -> Vec<f64> {
    x.iter().map(|v| v * g).collect()
}

/// A bubble's pop: a short sine sweeping up.
fn pop(f0: f64, f1: f64, secs: f64) -> Vec<f64> {
    let n = (secs * SRF) as usize;
    let mut ph = 0.0;
    (0..n)
        .map(|j| {
            let u = j as f64 / n as f64;
            ph += (f0 + (f1 - f0) * u) / SRF;
            dmath::sin(ph * TAU) * (1.0 - u) * (1.0 - u)
        })
        .collect()
}

/// A cartoon boing: a wobbling sine falling.
fn boing(secs: f64) -> Vec<f64> {
    let n = (secs * SRF) as usize;
    let mut ph = 0.0;
    (0..n)
        .map(|j| {
            let t = j as f64 / SRF;
            let u = t / secs;
            let f = 420.0 * (1.0 - 0.45 * u) * (1.0 + 0.12 * dmath::sin(TAU * 14.0 * t));
            ph += f / SRF;
            dmath::sin(ph * TAU) * (1.0 - u)
        })
        .collect()
}

/// A falling bomb's whistle: a sine sliding down from `f0` to `f1` over `secs`, swelling.
fn whistle(f0: f64, f1: f64, secs: f64) -> Vec<f64> {
    let n = (secs * SRF) as usize;
    let mut ph = 0.0;
    (0..n)
        .map(|j| {
            let u = j as f64 / n as f64;
            ph += f0 * dmath::pow(f1 / f0, u) / SRF;
            dmath::sin(ph * TAU) * (0.25 + 0.75 * u)
        })
        .collect()
}

/// The ground's rumble: low noise for `secs`, dying away.
fn rumble(secs: f64, seed: u64) -> Vec<f64> {
    let n = (secs * SRF) as usize;
    let x = synth::lp(&synth::noise(seed, n), 110.0, 2);
    let peak = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    x.iter()
        .enumerate()
        .map(|(j, v)| {
            let u = j as f64 / n as f64;
            v / peak * (1.0 - u) * (1.0 - u) * synth::clip(u * 40.0, 0.0, 1.0)
        })
        .collect()
}

/// VOICE's part.
#[derive(Clone, Copy, Debug)]
pub struct VoiceSound {
    k: usize,
}

impl VoiceSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> VoiceSound {
        VoiceSound { k }
    }

    fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
    }

    /// The tune's notes at `t`: the chord's root from [`LOW`] up and the chord tones above it.
    fn tones(&self, ctx: &MusicCtx, t: f64) -> Result<Vec<i32>, MusicError> {
        let ch = ctx.harmony.chord_at(t);
        let r = ctx.harmony.root_above(ch, LOW).map_err(bad)?;
        let tones = ctx.harmony.chord_tones(r, r + 17, ch).map_err(bad)?;
        Ok(if tones.len() >= 5 {
            tones
        } else {
            vec![r, r + 4, r + 7, r + 12, r + 16]
        })
    }
}

impl VoiceSound {
    /// DOO-WOP's theme under its singers, from when they are in place (`doo`: theme, that time, the beat): a bass
    /// singer's BOM on every beat (doo-wop), finger snaps on two and four (street corner), a backbeat (diner).
    fn doo_bed(&self, ctx: &MusicCtx, mix: &mut Mix, doo: (i64, f64, f64), seed: u64) -> Played {
        let (theme, t0, b) = doo;
        let (bus, pan) = (self.bus(ctx), self.pan());
        match theme {
            1 => {
                for n in 0..7 {
                    let tq = ctx.q16(t0 + f64::from(n) * b);
                    let tones = self.tones(ctx, tq)?;
                    let m = f64::from(tones[0] - 12);
                    let x = sing(m, 0.55 * b, "BOM", 0.5, seed + n as u64);
                    mix.place(&bus, &Sig::Mono(x), tq, 0.5, pan);
                }
            }
            2 => {
                for n in [1.0, 3.0, 5.0, 7.0] {
                    mix.place("fx", &Sig::Mono(synth::hat(0.035, false)), t0 + n * b, 0.06, pan + 0.2);
                }
            }
            3 => {
                for n in [1.0, 3.0, 5.0] {
                    mix.place("fx", &Sig::Mono(synth::snare(0.12)), t0 + n * b, 0.06, pan);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl Sound for VoiceSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.3
    }

    fn send(&self) -> f64 {
        0.3
    }

    fn band(&self) -> (f64, f64) {
        (150.0, 6000.0)
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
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
        let mut which = 0usize;
        // DOO-WOP under way: its theme, when its singers are in place, its beat
        let mut doo = (0i64, 0.0f64, beat);
        // WORD STEPS under way: the root its scale starts on
        let mut steps_root = LOW;
        for e in mine {
            let t = e.t;
            let seed = seed_at(t);
            match e.kind.as_str() {
                "vk_line" => which = e.i(4).clamp(0, 2) as usize,
                // a word sung where it lands: the word before the big jump held while it flies, the big word long
                "vk_land" => {
                    let i = (e.i(3).clamp(0, 6)) as usize;
                    let theme = e.i(6);
                    let word = e.s(8);
                    let tq = ctx.q16(t);
                    let tones = self.tones(ctx, tq)?;
                    let m = f64::from(tones[TUNES[which][i].min(tones.len() - 1)]);
                    let (secs, vel) = match i {
                        5 => (1.6 * beat, 0.62),
                        6 => (1.9 * beat, 0.8),
                        _ => (0.8 * beat, 0.55),
                    };
                    let x = sing(m, secs, word, vel, seed);
                    mix.place(&bus, &Sig::Mono(x.clone()), tq, 0.5, pan);
                    match theme {
                        // the karaoke machine's echo
                        0 => {
                            mix.place(&bus, &Sig::Mono(gained(&x, 0.3)), tq + 0.19, 0.5, -pan);
                            mix.place(&bus, &Sig::Mono(gained(&x, 0.13)), tq + 0.38, 0.5, pan);
                            mix.place("fx", &Sig::Mono(synth::thud(0.08, 130.0, 60.0, seed)), t, 0.05, pan);
                        }
                        // a clap on every word, a falsetto "woo" over the big one
                        1 => {
                            mix.place("fx", &Sig::Mono(synth::clap()), t, 0.05, pan);
                            if i == 6 {
                                let w = sing(m + 12.0, 1.2 * beat, "WOO", 0.35, seed + 1);
                                mix.place(&bus, &Sig::Mono(w), tq + 0.5 * beat, 0.5, -pan);
                            }
                        }
                        // a chorus (two copies a little out of tune and late), a gated drum on every word
                        2 => {
                            let a = sing(m + 0.12, secs, word, vel * 0.5, seed + 2);
                            let b = sing(m - 0.12, secs, word, vel * 0.5, seed + 3);
                            mix.place(&bus, &Sig::Mono(a), tq + 0.018, 0.5, -0.4);
                            mix.place(&bus, &Sig::Mono(b), tq + 0.027, 0.5, 0.4);
                            let d = if i == 6 { synth::snare(0.3) } else { synth::snare(0.09) };
                            mix.place("fx", &Sig::Mono(d), t, if i == 6 { 0.09 } else { 0.04 }, pan);
                        }
                        // a bubble pops on every word, a boing on the big one
                        _ => {
                            let f0 = 500.0 + 60.0 * i as f64;
                            mix.place("fx", &Sig::Mono(pop(f0, f0 * 3.2, 0.05)), t, 0.06, pan);
                            if i == 6 {
                                mix.place("fx", &Sig::Mono(boing(0.5)), t + 0.03, 0.07, pan);
                            }
                        }
                    }
                }
                // a lit word burns: a sizzle
                "vk_burn" => {
                    let x = synth::whoosh(0.16, 3000.0, 9000.0, false, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.035, pan);
                }
                // the big jump comes down
                "vk_slam" => {
                    let hit = e.i(7) != 0;
                    mix.place("fx", &Sig::Mono(synth::thud(0.45, 95.0, 34.0, seed)), t, 0.22, pan);
                    if hit {
                        mix.place("fx", &Sig::Mono(synth::crash(0.9)), t, 0.06, pan);
                    }
                }
                // thrown off its line: a squeak of a broken note (not when it only rests for DOO-WOP)
                "vk_break" => {
                    if e.i(4) == 0 {
                        let x = synth::whoosh(0.2, 1800.0, 600.0, false, seed);
                        mix.place("fx", &Sig::Mono(x), t, 0.04, pan);
                    }
                }
                "vd_start" => {
                    doo = (e.i(3), e.f(5), e.f(6).max(0.1));
                    self.doo_bed(ctx, mix, doo, seed)?;
                }
                "vd_shot" => {
                    let (theme, _, b) = doo;
                    let i = e.i(4).clamp(0, 2) as usize;
                    let side = [-0.3, 0.0, 0.3];
                    if e.i(5) == 2 {
                        // SH-BOOM!: all three, the BOOM on the word's landing
                        let tq = ctx.q16(e.f(8));
                        let tones = self.tones(ctx, tq)?;
                        for (j, sd) in side.iter().enumerate() {
                            let m = f64::from(tones[(j + 1).min(tones.len() - 1)]);
                            let x = sing(m, 1.3 * b, "SH-BOOM!", 0.5, seed + j as u64);
                            mix.place(&bus, &Sig::Mono(x), tq - 0.06, 0.5, pan + sd);
                        }
                    } else {
                        let tq = ctx.q16(t);
                        let tones = self.tones(ctx, tq)?;
                        let m = f64::from(tones[(i + 1).min(tones.len() - 1)]);
                        let word = if e.i(5) == 0 { "DOO" } else { "WOP" };
                        let x = sing(m, 0.42 * b, word, 0.45, seed);
                        mix.place(&bus, &Sig::Mono(x.clone()), tq, 0.5, pan + side[i]);
                        if theme == 0 {
                            mix.place(&bus, &Sig::Mono(gained(&x, 0.2)), tq + 0.19, 0.5, -pan - side[i]);
                        }
                    }
                }
                "vw_start" => {
                    let tq = ctx.q16(e.f(4));
                    let ch = ctx.harmony.chord_at(tq);
                    steps_root = ctx.harmony.root_above(ch, LOW).map_err(bad)?;
                }
                // a note of the scale, sung as its block rises; the high DO held
                "vw_note" => {
                    let i = e.i(3).clamp(0, 7) as usize;
                    let tq = ctx.q16(t);
                    let m = if i == 7 {
                        steps_root + 12
                    } else {
                        let ch = ctx.harmony.chord_at(tq);
                        let up = ctx
                            .harmony
                            .scale_notes(steps_root, steps_root + 13, Some(ch))
                            .map_err(bad)?;
                        up.get(i).or(up.last()).copied().unwrap_or(steps_root + 2 * i as i32)
                    };
                    let (secs, vel) = if i == 7 {
                        (1.9 * beat, 0.8)
                    } else {
                        (0.85 * beat, 0.5 + 0.025 * i as f64)
                    };
                    let word = ["DO", "RE", "MI", "FA", "SO", "LA", "TI", "DO"][i];
                    let x = sing(f64::from(m), secs, word, vel, seed);
                    mix.place(&bus, &Sig::Mono(x.clone()), tq, 0.5, pan);
                    mix.place(&bus, &Sig::Mono(gained(&x, 0.28)), tq + 0.19, 0.5, -pan);
                    mix.place(&bus, &Sig::Mono(gained(&x, 0.12)), tq + 0.38, 0.5, pan);
                }
                // the enemy lands on a block: a knock, a little higher each step
                "vw_land" => {
                    let i = e.i(3).clamp(0, 7) as f64;
                    let x = synth::thud(0.08, 140.0 + 20.0 * i, 70.0 + 10.0 * i, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.06, -pan);
                }
                // the blocks burst into letters
                "vw_burst" => {
                    mix.place("fx", &Sig::Mono(synth::crash(0.8)), t, 0.05, -pan);
                    let x = synth::whoosh(0.35, 2000.0, 8000.0, false, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.04, -pan);
                    mix.place("fx", &Sig::Mono(synth::chime(96.0, 1.0)), t, 0.04, -pan);
                }
                // it falls through to the floor
                "vw_drop" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.5, 90.0, 32.0, seed)), t, 0.24, -pan);
                    if e.i(5) != 0 {
                        mix.place("fx", &Sig::Mono(synth::crash(1.0)), t, 0.07, -pan);
                    }
                }
                // broken off: a squeak of a broken note
                "vw_break" => {
                    let x = synth::whoosh(0.2, 1800.0, 600.0, false, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.04, pan);
                }
                // EARTHQUAKE: the mic leaves with a whoosh up; the whistle of its fall ends on the drop; home again
                "vq_start" => {
                    let b = e.f(4).max(0.1);
                    let x = synth::whoosh(0.35, 700.0, 3200.0, true, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.05, pan);
                    let fall = 0.75 * b;
                    let w = whistle(2200.0, 420.0, fall);
                    mix.place("fx", &Sig::Mono(w), t + 4.0 * b - fall, 0.05, -pan);
                    let back = synth::whoosh(0.45, 2600.0, 600.0, false, seed + 1);
                    mix.place("fx", &Sig::Mono(back), t + 6.9 * b, 0.04, pan);
                }
                "vq_drop" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.9, 75.0, 24.0, seed)), t, 0.32, -pan);
                    mix.place("fx", &Sig::Mono(synth::crash(1.3)), t, 0.08, -pan);
                    mix.place("fx", &Sig::Mono(rumble(2.4 * beat + 0.5, seed)), t, 0.22, 0.0);
                }
                "vq_bounce" => {
                    let x = synth::thud(0.14, 120.0, 55.0, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.12, -pan);
                }
                "vd_hit" => {
                    if e.i(7) != 0 {
                        mix.place("fx", &Sig::Mono(synth::thud(0.5, 90.0, 32.0, seed)), t, 0.24, pan);
                        mix.place("fx", &Sig::Mono(synth::crash(1.0)), t, 0.07, pan);
                        if doo.0 == 3 {
                            mix.place("fx", &Sig::Mono(synth::chime(96.0, 1.2)), t, 0.06, pan);
                        }
                    } else if e.i(8) != 0 {
                        mix.place("fx", &Sig::Mono(synth::thud(0.05, 240.0, 120.0, seed)), t, 0.03, pan);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let t_hs = ctx.show.t_hs;
        let tones = self.tones(ctx, t_hs)?;
        // a last "oh", falling down the chord
        for (j, &m) in tones.iter().rev().take(3).enumerate() {
            let x = sing(f64::from(m), 0.22, "OH", 0.5, 31 + j as u64);
            mix.place(&bus, &Sig::Mono(x), t_hs + 0.15 * j as f64, 0.5, self.pan());
        }
        Ok(())
    }
}
